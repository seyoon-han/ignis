//! Epic: the few functions of the EOS SDK that a game needs here. They are declared by hand from the public headers of
//! SDK 1.14.1. Every structure carries the version number of its layout, and newer libraries take the old numbers.
//! They were compared with Epic's own headers.
//!
//! The Epic launcher gives the game a code that works once. It becomes a login; from that comes the ID token that the
//! studio's server checks, and a second login that achievements and invitations need.

use super::{Fault, Shop};
use super::library::{Library, functions, text};
use super::words::{Code, Problem, Say, is_room};
use ignis_record::game::{Epic as Ids, EpicLogin};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::{CString, OsString, c_char, c_void};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

type Ptr = *mut c_void;
type Callback<T> = unsafe extern "C" fn(*const T);

functions! { Api {
    init = c"EOS_Initialize": fn(*const Initialize) -> i32;
    shutdown = c"EOS_Shutdown": fn() -> i32;
    create = c"EOS_Platform_Create": fn(*const Platform) -> Ptr;
    release = c"EOS_Platform_Release": fn(Ptr);
    tick = c"EOS_Platform_Tick": fn(Ptr);
    auth = c"EOS_Platform_GetAuthInterface": fn(Ptr) -> Ptr;
    connect = c"EOS_Platform_GetConnectInterface": fn(Ptr) -> Ptr;
    achievements = c"EOS_Platform_GetAchievementsInterface": fn(Ptr) -> Ptr;
    invites = c"EOS_Platform_GetCustomInvitesInterface": fn(Ptr) -> Ptr;
    login = c"EOS_Auth_Login": fn(Ptr, *const AuthLogin, Ptr, Callback<LoggedIn>);
    copy_token = c"EOS_Auth_CopyIdToken": fn(Ptr, *const OfUser, *mut *const IdToken) -> i32;
    free_token = c"EOS_Auth_IdToken_Release": fn(*const IdToken);
    connect_login = c"EOS_Connect_Login": fn(Ptr, *const ConnectLogin, Ptr, Callback<Connected>);
    create_user = c"EOS_Connect_CreateUser": fn(Ptr, *const OfUser, Ptr, Callback<Created>);
    unlock = c"EOS_Achievements_UnlockAchievements": fn(Ptr, *const Unlock, Ptr, Callback<Unlocked>);
    set_invite = c"EOS_CustomInvites_SetCustomInvite": fn(Ptr, *const SetInvite) -> i32;
    on_accepted = c"EOS_CustomInvites_AddNotifyCustomInviteAccepted": fn(Ptr, *const i32, Ptr, Callback<Accepted>) -> u64;
    finish_invite = c"EOS_CustomInvites_FinalizeInvite": fn(Ptr, *const FinishInvite) -> i32;
} }

#[repr(C)]
struct Initialize {
    version: i32,
    memory: [Ptr; 3],
    product: *const c_char,
    product_version: *const c_char,
    reserved: Ptr,
    system: Ptr,
    affinity: Ptr,
}

#[repr(C)]
struct Platform {
    version: i32,
    reserved: Ptr,
    product: *const c_char,
    sandbox: *const c_char,
    client: *const c_char,
    client_secret: *const c_char,
    server: i32,
    encryption_key: *const c_char,
    country: *const c_char,
    locale: *const c_char,
    deployment: *const c_char,
    flags: u64,
    cache: *const c_char,
    tick_budget: u32,
    voice: *const c_void,
}

#[repr(C)]
struct AuthCredentials {
    version: i32,
    id: *const c_char,
    token: *const c_char,
    kind: i32,
    system: Ptr,
    external: i32,
}

#[repr(C)]
struct AuthLogin {
    version: i32,
    credentials: *const AuthCredentials,
    scopes: i32,
}

/// Two different structures with the same layout: a version and one handle.
#[repr(C)]
struct OfUser {
    version: i32,
    user: Ptr,
}

#[repr(C)]
struct IdToken {
    version: i32,
    account: Ptr,
    token: *const c_char,
}

#[repr(C)]
struct ConnectCredentials {
    version: i32,
    token: *const c_char,
    kind: i32,
}

#[repr(C)]
struct ConnectLogin {
    version: i32,
    credentials: *const ConnectCredentials,
    user_info: *const c_void,
}

#[repr(C)]
struct Unlock {
    version: i32,
    user: Ptr,
    names: *const *const c_char,
    count: u32,
}

#[repr(C)]
struct SetInvite {
    version: i32,
    user: Ptr,
    payload: *const c_char,
}

#[repr(C)]
struct FinishInvite {
    version: i32,
    from: Ptr,
    to: Ptr,
    id: *const c_char,
    result: i32,
}

/// The answers. Only the leading fields that we read.
#[repr(C)]
struct LoggedIn {
    result: i32,
    ours: Ptr,
    account: Ptr,
}

#[repr(C)]
struct Connected {
    result: i32,
    ours: Ptr,
    user: Ptr,
    unknown_user: Ptr,
}

#[repr(C)]
struct Created {
    result: i32,
    ours: Ptr,
    user: Ptr,
}

#[repr(C)]
struct Unlocked {
    result: i32,
    ours: Ptr,
}

#[repr(C)]
struct Accepted {
    ours: Ptr,
    from: Ptr,
    to: Ptr,
    id: *const c_char,
    payload: *const c_char,
}

/// An answer of the library, copied inside its callback. "ours" is a number and never an address, so an answer
/// that comes late, twice or without a question does no harm.
enum Got {
    LoggedIn(i32, Ptr),
    Connected(i32, Ptr, Ptr),
    Created(i32, Ptr),
    Unlocked(u32, i32),
    Accepted { from: Ptr, to: Ptr, id: CString, room: Option<String> },
}

thread_local! {
    /// Callbacks run inside `EOS_Platform_Tick`, so on this thread.
    static GOT: RefCell<VecDeque<Got>> = const { RefCell::new(VecDeque::new()) };
}

/// More at once would mean a library that never stops.
const ANSWERS_A_TICK: usize = 100;

fn got(g: Got) {
    let _ = GOT.try_with(|q| {
        if let Ok(mut q) = q.try_borrow_mut()
            && q.len() < ANSWERS_A_TICK
        {
            q.push_back(g);
        }
    });
}

// SAFETY of all five: the library gives null or its structure, valid while the callback runs.
unsafe extern "C" fn on_login(d: *const LoggedIn) {
    if let Some(d) = unsafe { d.as_ref() } {
        got(Got::LoggedIn(d.result, d.account));
    }
}
unsafe extern "C" fn on_connect(d: *const Connected) {
    if let Some(d) = unsafe { d.as_ref() } {
        // The last field is only there to be read after this one result.
        let unknown = if d.result == INVALID_USER { d.unknown_user } else { null_mut() };
        got(Got::Connected(d.result, d.user, unknown));
    }
}
unsafe extern "C" fn on_created(d: *const Created) {
    if let Some(d) = unsafe { d.as_ref() } {
        got(Got::Created(d.result, d.user));
    }
}
unsafe extern "C" fn on_unlocked(d: *const Unlocked) {
    if let Some(d) = unsafe { d.as_ref() } {
        got(Got::Unlocked(d.ours as usize as u32, d.result));
    }
}
unsafe extern "C" fn on_accepted(d: *const Accepted) {
    if let Some(d) = unsafe { d.as_ref() }
        && let Some(id) = unsafe { text(d.id, 256) }
    {
        let room = unsafe { text(d.payload, 65) }.filter(|r| is_room(r));
        got(Got::Accepted { from: d.from, to: d.to, id: CString::new(id).expect("no 0 inside"), room });
    }
}

const SUCCESS: i32 = 0;
const INVALID_USER: i32 = 3;
const INVALID_PARAMETERS: i32 = 10;
/// The library goes on trying and calls again.
const WILL_RETRY: i32 = 19;

fn code(result: i32) -> Code {
    match result {
        // No connection, timed out, service failure.
        1 | 27 | 35 => Code::Offline,
        // Too many requests, already pending, request in progress.
        8 | 9 | 39 => Code::Busy,
        _ => Code::Refused,
    }
}

/// `EOS_PF_DISABLE_OVERLAY`: it could draw into no window of ours.
const NO_OVERLAY: u64 = 2;
const EXCHANGE_CODE: i32 = 1;
const EPIC_ID_TOKEN: i32 = 16;

/// The second login ends after an hour.
const CONNECT_AGAIN: Duration = Duration::from_secs(45 * 60);
/// The seconds after it failed: soon enough for the player, and seldom enough for Epic.
const AFTER_FAILURES: [u64; 4] = [30, 2 * 60, 5 * 60, 15 * 60];

/// How long until the next login after so many failures in a row.
fn pause(failures: usize) -> Duration {
    failures.checked_sub(1).and_then(|n| AFTER_FAILURES.get(n)).map_or(CONNECT_AGAIN, |s| Duration::from_secs(*s))
}

#[test]
fn pauses_between_logins() {
    assert_eq!([0, 1, 2, 3, 4, 5, 99].map(|n| pause(n).as_secs()), [2700, 30, 120, 300, 900, 2700, 2700]);
}

/// What the Epic launcher says at the start.
#[derive(Debug, Default, PartialEq)]
pub struct Start {
    pub code: Option<String>,
    /// Place of the sandbox in the signed record.
    pub sandbox: Option<usize>,
    pub language: Option<&'static str>,
}

/// Epic's names and ours. Both shops give the same words for the same language.
const LANGUAGES: [(&str, &str); 16] = [
    ("ar", "ar"),
    ("de", "de"),
    ("en-US", "en"),
    ("es-ES", "es"),
    ("es-MX", "es-419"),
    ("fr", "fr"),
    ("it", "it"),
    ("ja", "ja"),
    ("ko", "ko"),
    ("pl", "pl"),
    ("pt-BR", "pt-BR"),
    ("ru", "ru"),
    ("th", "th"),
    ("tr", "tr"),
    ("zh-Hans", "zh-Hans"),
    ("zh-Hant", "zh-Hant"),
];

impl Start {
    /// Reads the start of the Epic launcher, and how many arguments of it count. Each argument counts only as written
    /// here and only once; anything else is dropped. Nothing of it goes to the browser.
    pub fn of(args: &[OsString], login: &EpicLogin) -> (Self, usize) {
        let get = |name: &str| {
            let mut all = args.iter().filter_map(|a| a.to_str()?.strip_prefix('-')?.strip_prefix(name)?.strip_prefix('='));
            all.next().filter(|_| all.next().is_none())
        };
        let mut used = 0;
        let mut count = |found: bool, n: usize| used += if found { n } else { 0 };

        let language = get("epiclocale").and_then(|l| LANGUAGES.iter().find(|(epic, _)| *epic == l)).map(|(_, o)| *o);
        count(language.is_some(), 1);

        let (sandbox, deployment) = (get("epicsandboxid"), get("epicdeploymentid"));
        let named_deployment = args.iter().any(|a| a.to_string_lossy().starts_with("-epicdeploymentid"));
        let sandbox = login.sandboxes.iter().position(|s| {
            Some(s.sandbox.as_str()) == sandbox && (!named_deployment || Some(s.deployment.as_str()) == deployment)
        });
        count(sandbox.is_some(), 1 + named_deployment as usize);

        let plain = |c: &&str| {
            (1..=256).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        };
        let code = get("AUTH_PASSWORD").filter(plain);
        let code = code.filter(|_| get("AUTH_TYPE") == Some("exchangecode") && get("AUTH_LOGIN") == Some("unused"));
        let code = code.filter(|_| sandbox.is_some());
        count(code.is_some(), 3);
        (Self { code: code.map(String::from), sandbox, language }, used)
    }
}

enum Login {
    /// The library was asked and has not answered.
    Waiting,
    Done(Ptr),
    Failed(Code),
}

pub struct Epic {
    api: Api,
    platform: Ptr,
    auth: Ptr,
    connect: Ptr,
    achievements: Ptr,
    invites: Ptr,
    language: Option<&'static str>,
    account: Login,
    user: Login,
    /// The next time for the second login, and how often it failed in a row.
    again: Instant,
    failures: usize,
    /// Questions that came before the login they need.
    tickets: Vec<u32>,
    unlocks: Vec<(u32, String)>,
    room: Option<String>,
}

impl Epic {
    pub fn start(
        library: &Library,
        game: &str,
        version: &str,
        files: &Path,
        ids: &Ids,
        start: &Start,
    ) -> Result<Self, Fault> {
        let useless = |e: String| (Problem::Library, e);
        let elsewhere = |e: &str| (Problem::NotRunning, e.to_string());
        let api = Api::of(library).map_err(useless)?;
        let login = ids.login.as_ref().ok_or_else(|| useless("the build has no client for Epic".into()))?;
        // Without the Epic launcher there is no sandbox and no code: no login, and nothing to start.
        let sandbox = &login.sandboxes[start.sandbox.ok_or_else(|| elsewhere("the game was not started by the Epic launcher"))?];
        let code = start.code.as_deref().ok_or_else(|| elsewhere("the Epic launcher gave no code"))?;
        let c = |s: &str| CString::new(s).expect("checked: a plain word");
        let (game, version) = (c(&game[..game.len().min(64)]), c(version));
        let (product, client, secret) = (c(&ids.product), c(&login.client), c(&login.client_secret));
        let (sandbox, deployment, code) = (c(&sandbox.sandbox), c(&sandbox.deployment), c(code));
        let files = files.to_str().ok_or((Problem::Library, "its folder has a name that is no text".to_string()))?;
        let files = CString::new(files).expect("a folder that exists");
        // SAFETY: the signatures are Epic's; all text lives until the end of this function, and the library copies
        // it; everything is called on this one thread.
        unsafe {
            let r = (api.init)(&Initialize {
                version: 4,
                memory: [null_mut(); 3],
                product: game.as_ptr(),
                product_version: version.as_ptr(),
                reserved: null_mut(),
                system: null_mut(),
                affinity: null_mut(),
            });
            if r != SUCCESS {
                return Err(useless(format!("EOS_Initialize: {r}")));
            }
            let platform = (api.create)(&Platform {
                version: 11,
                reserved: null_mut(),
                product: product.as_ptr(),
                sandbox: sandbox.as_ptr(),
                client: client.as_ptr(),
                client_secret: secret.as_ptr(),
                server: 0,
                encryption_key: null(),
                country: null(),
                locale: null(),
                deployment: deployment.as_ptr(),
                flags: NO_OVERLAY,
                cache: files.as_ptr(),
                tick_budget: 0,
                voice: null(),
            });
            if platform.is_null() {
                return Err(useless("EOS_Platform_Create gives nothing".into()));
            }
            let (auth, connect) = ((api.auth)(platform), (api.connect)(platform));
            let (achievements, invites) = ((api.achievements)(platform), (api.invites)(platform));
            if [auth, connect, achievements, invites].iter().any(|p| p.is_null()) {
                return Err(useless("the EOS SDK has none of the interfaces".into()));
            }
            (api.on_accepted)(invites, &1, null_mut(), on_accepted);
            let credentials = AuthCredentials {
                version: 3,
                id: null(),
                token: code.as_ptr(),
                kind: EXCHANGE_CODE,
                system: null_mut(),
                external: 0,
            };
            // No scope: a game that wants more than to know who plays needs the player's consent first.
            let options = AuthLogin { version: 2, credentials: &credentials, scopes: 0 };
            (api.login)(auth, &options, null_mut(), on_login);
            Ok(Self {
                api,
                platform,
                auth,
                connect,
                achievements,
                invites,
                language: start.language,
                account: Login::Waiting,
                user: Login::Waiting,
                again: Instant::now(),
                failures: 0,
                tickets: vec![],
                unlocks: vec![],
                room: None,
            })
        }
    }

    /// The library renews it by itself, so it is asked for each time.
    fn id_token(&self, account: Ptr) -> Result<CString, Code> {
        let mut token = null();
        // SAFETY: the library fills `token` in or leaves it null; we give it back after the copy.
        unsafe {
            let r = (self.api.copy_token)(self.auth, &OfUser { version: 1, user: account }, &mut token);
            let copy = token.as_ref().and_then(|t: &IdToken| text(t.token, super::words::MAX_LINE));
            if !token.is_null() {
                (self.api.free_token)(token);
            }
            match copy.filter(|t| !t.is_empty()) {
                Some(t) if r == SUCCESS => Ok(CString::new(t).expect("no 0 inside")),
                // It said yes and gave nothing that can be a token.
                _ if r == SUCCESS => Err(Code::Offline),
                _ => Err(code(r)),
            }
        }
    }

    fn connect(&mut self, account: Ptr) {
        // Also if no answer ever comes.
        self.again = Instant::now() + CONNECT_AGAIN;
        match self.id_token(account) {
            Err(c) => self.connected_as(Login::Failed(c), &mut |_| {}),
            Ok(token) => {
                let credentials = ConnectCredentials { version: 1, token: token.as_ptr(), kind: EPIC_ID_TOKEN };
                let options = ConnectLogin { version: 2, credentials: &credentials, user_info: null() };
                // SAFETY: as in `start`.
                unsafe { (self.api.connect_login)(self.connect, &options, null_mut(), on_connect) }
            }
        }
    }

    fn connected_as(&mut self, user: Login, say: &mut dyn FnMut(Say)) {
        self.failures = if matches!(user, Login::Done(_)) { 0 } else { self.failures + 1 };
        self.again = Instant::now() + pause(self.failures);
        // A login that only failed to be renewed is still good for some minutes.
        if !matches!((&self.user, &user), (Login::Done(_), Login::Failed(_))) {
            self.user = user;
        }
        for (id, name) in std::mem::take(&mut self.unlocks) {
            self.unlock(id, &name, say);
        }
        self.send_room();
    }

    fn send_room(&self) {
        let Login::Done(user) = self.user else { return };
        let payload = CString::new(self.room.as_deref().unwrap_or("")).expect("a room is a plain word");
        // SAFETY: as in `start`.
        unsafe { (self.api.set_invite)(self.invites, &SetInvite { version: 1, user, payload: payload.as_ptr() }) };
    }

    fn answer(&mut self, g: Got, say: &mut dyn FnMut(Say)) {
        match g {
            Got::LoggedIn(WILL_RETRY, _) | Got::Connected(WILL_RETRY, ..) | Got::Created(WILL_RETRY, _) => {}
            Got::Unlocked(_, WILL_RETRY) => {}
            Got::LoggedIn(result, account) => {
                // Only the first answer counts.
                if !matches!(self.account, Login::Waiting) {
                    return;
                }
                let ok = result == SUCCESS && !account.is_null();
                self.account = if ok { Login::Done(account) } else { Login::Failed(code(result)) };
                for id in std::mem::take(&mut self.tickets) {
                    self.ticket(id, say);
                }
                match self.account {
                    Login::Done(account) => self.connect(account),
                    _ => self.connected_as(Login::Failed(code(result)), say),
                }
            }
            Got::Connected(INVALID_USER, _, unknown) if !unknown.is_null() => {
                // The first start of this game by this player.
                // SAFETY: as in `start`.
                unsafe {
                    let options = OfUser { version: 1, user: unknown };
                    (self.api.create_user)(self.connect, &options, null_mut(), on_created)
                }
            }
            Got::Connected(result, user, _) | Got::Created(result, user) => {
                let ok = result == SUCCESS && !user.is_null();
                self.connected_as(if ok { Login::Done(user) } else { Login::Failed(code(result)) }, say);
            }
            Got::Unlocked(id, result) => {
                say(Say::Unlock(id, if result == SUCCESS { Ok(()) } else { Err(code(result)) }));
            }
            Got::Accepted { from, to, id, room } => {
                let result = if room.is_some() { SUCCESS } else { INVALID_PARAMETERS };
                let done = FinishInvite { version: 1, from, to, id: id.as_ptr(), result };
                // SAFETY: as in `start`.
                unsafe { (self.api.finish_invite)(self.invites, &done) };
                room.into_iter().for_each(|r| say(Say::Join(r)));
            }
        }
    }
}

impl Shop for Epic {
    fn language(&self) -> Option<&'static str> {
        self.language
    }

    fn begin(&mut self, _: &mut dyn FnMut(Say)) {}

    fn ticket(&mut self, id: u32, say: &mut dyn FnMut(Say)) {
        let ticket = match self.account {
            Login::Waiting => return self.tickets.push(id),
            Login::Failed(c) => Err(c),
            Login::Done(account) => {
                self.id_token(account).map(|t: CString| t.into_string().expect("checked: plain ASCII"))
            }
        };
        say(Say::Ticket(id, ticket));
    }

    fn unlock(&mut self, id: u32, name: &str, say: &mut dyn FnMut(Say)) {
        match self.user {
            Login::Waiting => self.unlocks.push((id, name.into())),
            Login::Failed(c) => say(Say::Unlock(id, Err(c))),
            Login::Done(user) => {
                let name = CString::new(name).expect("an achievement has a plain name");
                let names = [name.as_ptr()];
                let options = Unlock { version: 1, user, names: names.as_ptr(), count: 1 };
                // SAFETY: as in `start`.
                unsafe { (self.api.unlock)(self.achievements, &options, id as usize as Ptr, on_unlocked) }
            }
        }
    }

    fn room(&mut self, room: Option<&str>) {
        self.room = room.map(String::from);
        self.send_room();
    }

    fn tick(&mut self, say: &mut dyn FnMut(Say)) {
        // SAFETY: as in `start`.
        unsafe { (self.api.tick)(self.platform) };
        for g in GOT.with(|q| std::mem::take(&mut *q.borrow_mut())) {
            self.answer(g, say);
        }
        if let Login::Done(account) = self.account
            && Instant::now() >= self.again
        {
            self.connect(account);
        }
    }

    /// Only for a player who is logged in. Without a network the library takes 5 s for its goodbye (SDK 1.20.1), and there
    /// is nothing to say goodbye to: the process ends right after this.
    fn end(&mut self) {
        if !matches!(self.account, Login::Done(_)) {
            return;
        }
        // SAFETY: the last calls into the library.
        unsafe {
            (self.api.release)(self.platform);
            (self.api.shutdown)();
        }
    }
}

