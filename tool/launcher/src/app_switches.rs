// The same list as ../app-switches.json and as components/ignis/lockdown/app_switches.h in the runtime.

/// the one package, absolute path
pub const IGNIS_APP: &str = "ignis-app";
/// web bundle id of the publisher key; names the profile folder before the package can be read; the browser refuses a package with another id
pub const IGNIS_APP_ID: &str = "ignis-app-id";
/// first window size
pub const WINDOW_SIZE: &str = "window-size";
/// first window state
pub const START_FULLSCREEN: &str = "start-fullscreen";
/// no border to pull and no maximize; full screen stays possible (browser patch 0044)
pub const IGNIS_FIXED_WINDOW: &str = "ignis-fixed-window";
/// only for a start as administrator: the game keeps these rights; otherwise the runtime restarts itself without them, and adds this so that the restart cannot loop
pub const DO_NOT_DE_ELEVATE: &str = "do-not-de-elevate";
/// The runtime sets these itself; any other name from outside is dropped there too.
pub const WINDOWS_SYSTEM_ENV: &[&str] = &["SystemRoot", "windir", "SystemDrive", "PATH", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "ProgramData", "TEMP", "TMP"];
/// The runtime sets these itself; any other name from outside is dropped there too.
pub const MACOS_SYSTEM_ENV: &[&str] = &["HOME", "USER", "LOGNAME", "PATH", "TMPDIR"];
pub const LANGUAGE_ENV: &[&str] = &["LANG", "LC_ALL", "LC_CTYPE", "LC_MESSAGES"];
pub const NUMBER_ENV: &[&str] = &["SteamAppId", "SteamGameId", "SteamOverlayGameId"];
pub const ZERO_ONE_ENV: &[&str] = &["SteamClientLaunch", "SteamEnv", "SteamDeck"];
