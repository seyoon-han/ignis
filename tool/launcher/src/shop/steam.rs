//! Steam: the few functions of `steam_api64.dll` / `libsteam_api.dylib` that a game needs here. They are declared by
//! hand from the public bindings of SDK 1.62 to 1.65, and were compared with
//! Valve's own headers. SDK 1.61 or newer, because older ones want the achievements to be asked for first.

use super::{Fault, Shop};
use super::library::{Library, functions, text};
use super::words::{Code, Problem, Say, is_room};
use std::collections::VecDeque;
use std::ffi::{CString, c_char, c_void};

functions! { Api {
    init = c"SteamAPI_InitFlat": fn(*mut [c_char; 1024]) -> i32;
    shutdown = c"SteamAPI_Shutdown": fn();
    pipe = c"SteamAPI_GetHSteamPipe": fn() -> i32;
    dispatch = c"SteamAPI_ManualDispatch_Init": fn();
    run_frame = c"SteamAPI_ManualDispatch_RunFrame": fn(i32);
    next = c"SteamAPI_ManualDispatch_GetNextCallback": fn(i32, *mut Message) -> u8;
    free = c"SteamAPI_ManualDispatch_FreeLastCallback": fn(i32);
    user = c"SteamAPI_SteamUser_v023": fn() -> *mut c_void;
    stats = c"SteamAPI_SteamUserStats_v013": fn() -> *mut c_void;
    friends = c"SteamAPI_SteamFriends_v018" | c"SteamAPI_SteamFriends_v017": fn() -> *mut c_void;
    apps = c"SteamAPI_SteamApps_v009" | c"SteamAPI_SteamApps_v008": fn() -> *mut c_void;
    logged_on = c"SteamAPI_ISteamUser_BLoggedOn": fn(*mut c_void) -> u8;
    ticket = c"SteamAPI_ISteamUser_GetAuthTicketForWebApi": fn(*mut c_void, *const c_char) -> u32;
    cancel = c"SteamAPI_ISteamUser_CancelAuthTicket": fn(*mut c_void, u32);
    unlock = c"SteamAPI_ISteamUserStats_SetAchievement": fn(*mut c_void, *const c_char) -> u8;
    store = c"SteamAPI_ISteamUserStats_StoreStats": fn(*mut c_void) -> u8;
    presence = c"SteamAPI_ISteamFriends_SetRichPresence": fn(*mut c_void, *const c_char, *const c_char) -> u8;
    language = c"SteamAPI_ISteamApps_GetCurrentGameLanguage": fn(*mut c_void) -> *const c_char;
    command_line = c"SteamAPI_ISteamApps_GetLaunchCommandLine": fn(*mut c_void, *mut c_char, i32) -> i32;
} }

/// `CallbackMsg_t`. Valve packs it to 8 on Windows and to 4 elsewhere: the fields are in the same places.
#[repr(C)]
struct Message {
    user: i32,
    kind: i32,
    data: *const u8,
    size: i32,
}

const OVERLAY: i32 = 331;
const JOIN: i32 = 337;
const TICKET: i32 = 168;
const NEW_START: i32 = 1014;

/// Whatever a server of the studio is for, it knows which tickets are meant for it.
const PURPOSE: &std::ffi::CStr = c"ignis-game";

/// The way back from Steam: our own word, then the room. Steam calls this text the "connect string".
const JOIN_WORD: &str = "+ignis_room";

/// More at once would mean a library that never stops.
const MESSAGES_A_TICK: usize = 100;

pub struct Steam {
    api: Api,
    pipe: i32,
    user: *mut c_void,
    stats: *mut c_void,
    friends: *mut c_void,
    apps: *mut c_void,
    /// Tickets of Steam, and the question that each one answers until it was answered.
    tickets: VecDeque<(u32, Option<u32>)>,
}

/// The room in a start like `game.exe +ignis_room K7QF-2M`. Another player wrote it, so nothing else is taken.
pub fn room_of<'a>(mut words: impl Iterator<Item = &'a str>) -> Option<String> {
    words.find(|w| *w == JOIN_WORD)?;
    let room = words.next().filter(|r| is_room(r))?;
    (!words.any(|w| w == JOIN_WORD)).then(|| room.to_string())
}

impl Steam {
    pub fn start(library: &Library) -> Result<Self, Fault> {
        let api = Api::of(library).map_err(|e| (Problem::Library, e))?;
        let mut why = [0; 1024];
        // SAFETY: the signatures are Valve's; everything is called on this one thread.
        unsafe {
            let result = (api.init)(&mut why);
            if result != 0 {
                let why = text(why.as_ptr(), why.len()).unwrap_or_default();
                // 1: some other failure, also when Steam is not installed or nobody is logged in. 2: Steam does not
                // run. 3: this Steam is older than the library.
                let problem = if result == 3 { Problem::NoAnswer } else { Problem::NotRunning };
                return Err((problem, format!("Steam does not answer ({result}): {why}")));
            }
            (api.dispatch)();
            let (user, stats, friends, apps) = ((api.user)(), (api.stats)(), (api.friends)(), (api.apps)());
            if [user, stats, friends, apps].iter().any(|p| p.is_null()) {
                return Err((Problem::NoAnswer, "Steam has none of the interfaces".into()));
            }
            Ok(Self { pipe: (api.pipe)(), api, user, stats, friends, apps, tickets: VecDeque::new() })
        }
    }

    /// The room in the start line that Steam keeps for itself, if the game's settings there say so.
    fn command_line(&self) -> Option<String> {
        let mut line = [0; 512];
        // SAFETY: writes at most the stated number of bytes.
        let line = unsafe {
            (self.api.command_line)(self.apps, line.as_mut_ptr(), line.len() as i32);
            text(line.as_ptr(), line.len())
        }?;
        room_of(line.split(' '))
    }

    fn message(&mut self, kind: i32, data: &[u8], say: &mut dyn FnMut(Say)) {
        match kind {
            // The other fields differ between versions of the SDK.
            OVERLAY => data.first().into_iter().for_each(|b| say(Say::Overlay(*b != 0))),
            JOIN => {
                let line = data.get(8..).and_then(|d| d.split(|b| *b == 0).next());
                let line = line.and_then(|l| std::str::from_utf8(l).ok());
                line.and_then(|l| room_of(l.split(' '))).into_iter().for_each(|r| say(Say::Join(r)));
            }
            NEW_START => self.command_line().into_iter().for_each(|r| say(Say::Join(r))),
            TICKET => {
                let number = |at: usize| Some(u32::from_ne_bytes(data.get(at..at + 4)?.try_into().ok()?));
                let (Some(handle), Some(result), Some(size)) = (number(0), number(4), number(8)) else { return };
                let Some(id) = self.tickets.iter_mut().find(|t| t.0 == handle).and_then(|t| t.1.take()) else {
                    return;
                };
                let ticket = data.get(12..).and_then(|d| d.get(..size as usize)).filter(|t| !t.is_empty());
                say(Say::Ticket(
                    id,
                    match (result, ticket) {
                        (1, Some(t)) => Ok(hex::encode(t)),
                        // No connection, timeout, service unavailable; also a ticket that cannot be one.
                        (3 | 16 | 20, _) | (1, None) => Err(Code::Offline),
                        (10 | 84, _) => Err(Code::Busy),
                        _ => Err(Code::Refused),
                    },
                ));
            }
            _ => {}
        }
    }
}

impl Shop for Steam {
    fn language(&self) -> Option<&'static str> {
        // SAFETY: a string that ends with 0, or null.
        let name = unsafe { text((self.api.language)(self.apps), 32) }?;
        LANGUAGES.iter().find(|(steam, _)| *steam == name).map(|(_, ours)| *ours)
    }

    fn begin(&mut self, say: &mut dyn FnMut(Say)) {
        self.command_line().into_iter().for_each(|r| say(Say::Join(r)));
    }

    fn ticket(&mut self, id: u32, say: &mut dyn FnMut(Say)) {
        // SAFETY: as in `start`.
        let handle = unsafe {
            if (self.api.logged_on)(self.user) == 0 { 0 } else { (self.api.ticket)(self.user, PURPOSE.as_ptr()) }
        };
        if handle == 0 {
            return say(Say::Ticket(id, Err(Code::Offline)));
        }
        self.tickets.push_back((handle, Some(id)));
        if self.tickets.len() > 16 {
            let (old, _) = self.tickets.pop_front().expect("not empty");
            // SAFETY: as in `start`.
            unsafe { (self.api.cancel)(self.user, old) };
        }
    }

    fn unlock(&mut self, id: u32, name: &str, say: &mut dyn FnMut(Say)) {
        let name = CString::new(name).expect("an achievement has a plain name");
        // Steam keeps what it cannot send now and sends it later, so this works without a network as well.
        // SAFETY: as in `start`.
        let ok = unsafe { (self.api.unlock)(self.stats, name.as_ptr()) != 0 && (self.api.store)(self.stats) != 0 };
        say(Say::Unlock(id, if ok { Ok(()) } else { Err(Code::Refused) }));
    }

    fn room(&mut self, room: Option<&str>) {
        let line = room.map(|r| format!("{JOIN_WORD} {r}")).unwrap_or_default();
        let line = CString::new(line).expect("a room is a plain word");
        // An empty text takes the entry away.
        // SAFETY: as in `start`.
        unsafe { (self.api.presence)(self.friends, c"connect".as_ptr(), line.as_ptr()) };
    }

    fn tick(&mut self, say: &mut dyn FnMut(Say)) {
        // SAFETY: as in `start`. A message and its data are valid until it is freed.
        unsafe {
            (self.api.run_frame)(self.pipe);
            for _ in 0..MESSAGES_A_TICK {
                let mut m = Message { user: 0, kind: 0, data: std::ptr::null(), size: 0 };
                if (self.api.next)(self.pipe, &mut m) == 0 {
                    break;
                }
                if !m.data.is_null() && (1..=1 << 16).contains(&m.size) {
                    let data = std::slice::from_raw_parts(m.data, m.size as usize).to_vec();
                    self.message(m.kind, &data, say);
                }
                (self.api.free)(self.pipe);
            }
        }
    }

    fn end(&mut self) {
        // SAFETY: the last call into the library.
        unsafe { (self.api.shutdown)() };
    }
}

/// Valve's names and ours. Both shops give the same words for the same language.
/// https://partner.steamgames.com/doc/store/localization/languages, read 23 December 2026.
const LANGUAGES: [(&str, &str); 31] = [
    ("arabic", "ar"),
    ("brazilian", "pt-BR"),
    ("bulgarian", "bg"),
    ("czech", "cs"),
    ("danish", "da"),
    ("dutch", "nl"),
    ("english", "en"),
    ("finnish", "fi"),
    ("french", "fr"),
    ("german", "de"),
    ("greek", "el"),
    ("hungarian", "hu"),
    ("indonesian", "id"),
    ("italian", "it"),
    ("japanese", "ja"),
    ("koreana", "ko"),
    ("latam", "es-419"),
    ("malay", "ms"),
    ("norwegian", "no"),
    ("polish", "pl"),
    ("portuguese", "pt"),
    ("romanian", "ro"),
    ("russian", "ru"),
    ("schinese", "zh-Hans"),
    ("spanish", "es"),
    ("swedish", "sv"),
    ("tchinese", "zh-Hant"),
    ("thai", "th"),
    ("turkish", "tr"),
    ("ukrainian", "uk"),
    ("vietnamese", "vi"),
];
