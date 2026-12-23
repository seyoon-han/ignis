//! The browser and the spaces in it: every agent has its own browser context and sees only its own tabs.
//! This file keeps the state up to date from events; the tools read it.

use crate::cdp::{Cdp, Res};
use crate::config::{private_dir, random};
use crate::{mark, trace};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const SEALED: &str = "This browser has its DevTools closed, as a sealed game has: ignis-mcp does not work on it and will not look for another way in.";
const GPU_JS: &str = include_str!("js/gpu.js");
const MAX_TABS: usize = 20;
/// Counts on when the browser is started again: an old tab name must never mean a new tab.
static NEXT_TAB: AtomicU32 = AtomicU32::new(1);

pub struct Options {
    pub home: PathBuf,
    pub browser: PathBuf,
    pub headless: bool,
    pub args: Vec<String>,
}

pub struct Browser {
    pub cdp: Cdp,
    pub home: PathBuf,
    /// What this browser can do beyond stock Chrome (the Ignis patch, `Ignis.getStatus`); set once, right after the start.
    caps: std::sync::OnceLock<Caps>,
    state: Mutex<State>,
    bell: Condvar,
    child: Mutex<Child>,
    guard: Mutex<Option<Child>>,
    /// Only one trace at a time: the browser has one recorder.
    pub tracing: Mutex<()>,
    /// Our own empty page, where strips of pictures are put together.
    pub desk: Mutex<Option<String>>,
}

/// What the browser says about itself. A stock Chrome has no `Ignis.getStatus`: everything is false, and the ways that need only
/// stock Chrome are used.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Caps {
    /// The browser has the Ignis domain.
    pub ignis: bool,
    /// A person can be asked in a window of the browser (it has a screen).
    pub can_ask: bool,
    /// `Input.dispatchKeyEvent`, `Input.insertText` and `Input.dispatchMouseEvent` take `loaderId`.
    pub loader_id: bool,
    /// Pages in the spaces of agents do not touch the system's clipboard.
    pub private_clipboard: bool,
    /// Tabs and windows of a sealed game are not listed, attached or reached through this pipe.
    pub sealed_hidden: bool,
}

impl Caps {
    pub fn from_status(v: &Value) -> Caps {
        let flag = |k: &str| v[k].as_bool() == Some(true);
        Caps {
            ignis: v["version"].as_u64().is_some_and(|n| n >= 1),
            can_ask: flag("canAsk"),
            loader_id: flag("inputLoaderId"),
            private_clipboard: flag("privateClipboard"),
            sealed_hidden: flag("sealedGamesHidden"),
        }
    }
}

#[derive(Default)]
pub struct State {
    pub tabs: HashMap<String, Tab>,
    pub sessions: HashMap<String, Session>,
    pub spaces: HashMap<String, Space>,
    claims: HashMap<String, String>, // tab we made in the person's profile -> agent, or "" for our own desk
    /// Downloads that were stopped but may have been saved before the stop reached the browser: guid -> where they would be.
    discard: HashMap<String, PathBuf>,
    pub trace: Option<trace::Collector>,
}

impl State {
    /// The agent a tab belongs to: by its browser context, or because a tab of the agent opened it.
    fn owner(&self, context: &str, opener: &str) -> Option<String> {
        let by_context = self.spaces.iter().find(|(_, x)| !x.context.is_empty() && x.context == context).map(|(n, _)| n.clone());
        by_context.or_else(|| self.tabs.values().find(|t| t.target == opener).map(|t| t.agent.clone()))
    }
}

/// What belongs to one agent.
#[derive(Default)]
pub struct Space {
    pub context: String,
    pub allowed: HashSet<String>,
    pub refused: HashMap<String, Instant>,
    pub asked: VecDeque<Instant>,
    pub download: Option<Download>,
    /// The only sites the agent may be on (from its settings); empty: any.
    pub sites: Vec<String>,
}

pub struct Download {
    /// The tab the person was asked about: another tab of the same agent has no part in this download.
    pub tab: String,
    pub origin: String,
    pub guid: Option<String>,
    pub name: String,
    pub bytes: f64,
    pub state: String,
    pub stray: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Page,
    Frame,
    Worker,
}

/// A DevTools session: the page, a frame in another process, or a worker.
pub struct Session {
    pub tab: String,
    pub kind: Kind,
    pub parent: String,
    /// frame id -> unique id of the page's own script world ("" for a worker)
    pub worlds: HashMap<String, String>,
}

pub struct Element {
    pub session: String,
    pub node: i64,
    pub frame: String,
}

pub struct Request {
    pub id: String,
    pub method: String,
    pub url: String,
    pub kind: String,
    pub status: String,
    pub bytes: f64,
    pub start: f64,
    pub ms: Option<f64>,
}

#[derive(Clone)]
pub struct PageTool {
    pub session: String,
    pub id: String,
    pub frame: String,
    pub def: Value,
}

pub struct Tab {
    pub agent: String,
    pub target: String,
    pub session: String,
    pub in_profile: bool,
    pub loading: bool,
    pub loads: u64,
    pub crashed: bool,
    awake: bool,
    pub elements: HashMap<u32, Element>,
    names: HashMap<(String, i64), u32>,
    next_element: u32,
    pub console: VecDeque<(u64, String, String)>, // number, level, text
    pub logged: u64,
    pub requests: VecDeque<Request>,
    pub tools: Vec<PageTool>,
    pub answers: HashMap<String, Value>, // page tool calls that came back
    /// Things that happened by themselves; shown with the next answer, page text inside a mark.
    pub notes: Vec<(String, String)>,
    pub watch: Option<String>,
    /// Where js/gpu.js was put in: session and script id.
    pub watch_in: Vec<(String, String)>,
    pub input_key: Option<String>,
    /// The sites this tab may be on (the agent's `--site`); empty: any. Document requests of the main frame are checked against them.
    pub sites: Vec<String>,
    pub cast: Option<Vec<(f64, String)>>,
    pub drag: Option<Value>,
    pub mouse: (f64, f64),
    pub busy: Arc<Mutex<()>>,
}

impl Tab {
    fn new(agent: &str, target: &str, session: &str, in_profile: bool, sites: Vec<String>) -> Tab {
        Tab {
            agent: agent.into(),
            target: target.into(),
            session: session.into(),
            in_profile,
            loading: true,
            loads: 0,
            crashed: false,
            awake: false,
            elements: HashMap::new(),
            names: HashMap::new(),
            next_element: 1,
            console: VecDeque::new(),
            logged: 0,
            requests: VecDeque::new(),
            tools: vec![],
            answers: HashMap::new(),
            notes: vec![],
            watch: None,
            watch_in: vec![],
            input_key: None,
            sites,
            cast: None,
            drag: None,
            mouse: (0.0, 0.0),
            busy: Arc::default(),
        }
    }
    /// The lasting name of an element. A number is never used twice in a tab.
    pub fn name_of(&mut self, session: &str, node: i64, frame: &str) -> u32 {
        let next = &mut self.next_element;
        let n = *self.names.entry((session.to_string(), node)).or_insert_with(|| {
            *next += 1;
            *next - 1
        });
        self.elements.entry(n).or_insert_with(|| Element { session: session.into(), node, frame: frame.into() });
        n
    }
    fn forget(&mut self, gone: impl Fn(&Element) -> bool) {
        self.elements.retain(|_, e| !gone(e));
        let left = &self.elements;
        self.names.retain(|_, n| left.contains_key(n));
    }
    fn note(&mut self, ours: &str, theirs: &str) {
        if self.notes.len() < 20 {
            self.notes.push((ours.into(), mark::line(theirs, 200)));
        }
    }
    fn log(&mut self, level: &str, text: &str) {
        self.logged += 1;
        self.console.push_back((self.logged, level.into(), mark::cut(text, 1000)));
        if self.console.len() > 300 {
            self.console.pop_front();
        }
    }
}

/// A copy of a page's data that cannot be as large as the page likes: strings are cut to `max` characters, lists to 50 entries, depth to `depth`.
/// What we keep of a page's tools, answers and drags goes through this.
fn small(v: &Value, max: usize, depth: usize) -> Value {
    match v {
        Value::String(x) => Value::String(mark::cut(x, max)),
        Value::Array(a) if depth > 0 => Value::Array(a.iter().take(50).map(|x| small(x, max, depth - 1)).collect()),
        Value::Object(o) if depth > 0 => Value::Object(o.iter().take(50).map(|(k, x)| (k.chars().take(200).collect(), small(x, max, depth - 1))).collect()),
        Value::Array(_) | Value::Object(_) => Value::Null,
        x => x.clone(),
    }
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}

/// Chrome's exit code when another browser holds the same profile (CHROME_RESULT_CODE_PROFILE_IN_USE).
const PROFILE_IN_USE: i32 = 21;

impl Browser {
    pub fn start(o: &Options) -> Res<Arc<Browser>> {
        let profile = o.home.join("profile");
        private_dir(&profile)?;
        let mut args = vec![
            format!("--user-data-dir={}", profile.display()),
            "--no-first-run".into(),
            "--no-default-browser-check".into(),
            "--enable-automation".into(),      // the browser itself shows the person that it is being driven
            "--enable-features=WebMCP".into(), // stock 159 shows a page's own tools only with this
        ];
        if o.headless {
            args.extend(["--headless=new".into(), "--no-startup-window".into(), "--window-size=1280,800".into()]);
        }
        args.extend(o.args.iter().cloned());
        // A browser that has just been killed holds its profile until the system has cleared it away. The next one then ends
        // at once with "profile in use", so that answer is worth another try for a while.
        let patience = Instant::now() + Duration::from_secs(15);
        let (cdp, from, child) = loop {
            let (cdp, from, mut child) = Cdp::launch(&o.browser, &args)?;
            // The first answer decides: a sealed game closes the pipe, exits, or stays silent.
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || tx.send(first_answer(from)));
            cdp.send("", "Browser.getVersion", json!({}));
            if let Ok(Some(from)) = rx.recv_timeout(Duration::from_secs(20)) {
                break (cdp, from, child);
            }
            std::thread::sleep(Duration::from_millis(100));
            let ended = child.try_wait().ok().flatten();
            let _ = child.kill();
            let _ = child.wait();
            match ended {
                Some(how) if how.code() == Some(PROFILE_IN_USE) => {
                    if Instant::now() > patience {
                        return Err(format!("Another browser is using the profile {}. Close it, or start this ignis-mcp with another --home.", profile.display()));
                    }
                    std::thread::sleep(Duration::from_millis(300));
                }
                Some(how) => {
                    return Err(format!(
                        "The browser stopped before it answered ({how}); a sealed game does this because its DevTools are closed, and ignis-mcp does not work on one and will not look for another way in."
                    ));
                }
                None => return Err(SEALED.into()),
            }
        };
        let b = Arc::new(Browser {
            cdp,
            home: o.home.clone(),
            caps: std::sync::OnceLock::new(),
            state: Mutex::default(),
            bell: Condvar::new(),
            guard: Mutex::new(guard(child.id())),
            child: Mutex::new(child),
            tracing: Mutex::default(),
            desk: Mutex::default(),
        });
        let reader = b.clone();
        std::thread::spawn(move || {
            reader.cdp.read(from, |session, method, p| {
                reader.on_event(session, method, p);
                reader.bell.notify_all();
            });
            reader.bell.notify_all();
            if let Some(mut g) = reader.guard.lock().unwrap_or_else(|e| e.into_inner()).take() {
                let _ = g.kill(); // the browser has ended by itself; its number may soon belong to another program
                let _ = g.wait();
            }
        });
        // We are told of new tabs and attach only to those of agents. The person's own tabs are never touched.
        b.cdp.call("", "Target.setDiscoverTargets", json!({"discover": true, "filter": [{"type": "page"}]}))?;
        b.cdp.call("", "Browser.setDownloadBehavior", json!({"behavior": "default", "eventsEnabled": true}))?;
        // A stock Chrome answers "'Ignis.getStatus' wasn't found": it keeps the ways of stock Chrome.
        let caps = b.cdp.call("", "Ignis.getStatus", json!({})).map(|v| Caps::from_status(&v)).unwrap_or_default();
        let _ = b.caps.set(caps);
        Ok(b)
    }

    pub fn stop(&self) {
        self.cdp.send("", "Browser.close", json!({}));
        let mut child = self.child.lock().unwrap_or_else(|e| e.into_inner());
        for _ in 0..100 {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = child.kill();
        let _ = child.wait();
    }

    pub fn caps(&self) -> Caps {
        self.caps.get().copied().unwrap_or_default()
    }

    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Waits until `done` returns something, the time is over (None), or `stop` says so.
    pub fn wait_until<T>(&self, limit: Duration, stop: &dyn Fn() -> bool, mut done: impl FnMut(&mut State) -> Option<T>) -> Option<T> {
        let end = Instant::now() + limit;
        let mut st = self.state();
        loop {
            if let Some(x) = done(&mut st) {
                return Some(x);
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() || self.cdp.is_closed() || stop() {
                return None;
            }
            st = self.bell.wait_timeout(st, left.min(Duration::from_millis(200))).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    /// The agent's own browser context, made at its first use.
    pub fn context(&self, agent: &str) -> Res<String> {
        if let Some(sp) = self.state().spaces.get(agent).filter(|s| !s.context.is_empty()) {
            return Ok(sp.context.clone());
        }
        let made = self.cdp.call("", "Target.createBrowserContext", json!({"disposeOnDetach": true}))?;
        let context = s(&made, "browserContextId").to_string();
        self.cdp.call("", "Browser.setDownloadBehavior", json!({"behavior": "deny", "browserContextId": context, "eventsEnabled": true}))?;
        // The clipboard is the person's, not the agent's space: no page of an agent may ask to read it. (Writing after a click cannot be
        // stopped from here: Chrome grants it with the user gesture whatever this says. That one needs the browser.)
        let _ = self.cdp.call("", "Browser.setPermission", json!({"permission": {"name": "clipboard-read"}, "setting": "denied", "browserContextId": context}));
        let mut st = self.state();
        let sp = st.spaces.entry(agent.into()).or_default(); // may be there already with answers of the person
        if sp.context.is_empty() {
            sp.context = context;
        }
        Ok(sp.context.clone())
    }

    /// Opens an empty tab and returns its name.
    pub fn open_tab(&self, agent: &str, in_profile: bool) -> Res<String> {
        let context = self.context(agent)?;
        if self.state().tabs.values().filter(|t| t.agent == agent).count() >= MAX_TABS {
            return Err(format!("you have {MAX_TABS} tabs, which is the limit: close one"));
        }
        let mut p = json!({"url": "about:blank"});
        if !in_profile {
            p["browserContextId"] = context.into();
        }
        let made = self.cdp.call("", "Target.createTarget", p)?;
        let target = s(&made, "targetId").to_string();
        if in_profile {
            self.state().claims.insert(target.clone(), agent.into());
            self.cdp.call("", "Target.attachToTarget", json!({"targetId": target, "flatten": true}))?;
        }
        let find = |st: &mut State| st.tabs.iter().find(|(_, t)| t.target == target).map(|(n, t)| (n.clone(), t.session.clone()));
        let (name, session) = self.wait_until(Duration::from_secs(10), &|| false, find).ok_or("the browser did not open the tab")?;
        // An answer from the page itself: everything we switched on is on before the first address is opened.
        self.cdp.call(&session, "Runtime.evaluate", json!({"expression": "0"}))?;
        Ok(name)
    }

    fn on_event(&self, session: &str, method: &str, p: &mut Value) {
        let mut st = self.state();
        let st = &mut *st;
        let send = |sid: &str, m: &str, v: Value| self.cdp.send(sid, m, v);
        match method {
            "Target.targetCreated" => {
                let i = &p["targetInfo"];
                if s(i, "type") == "page" && st.owner(s(i, "browserContextId"), s(i, "openerId")).is_some() {
                    send("", "Target.attachToTarget", json!({"targetId": i["targetId"], "flatten": true}));
                }
                return;
            }
            "Target.attachedToTarget" => return self.attached(st, session, p),
            "Target.detachedFromTarget" => {
                let sid = s(p, "sessionId");
                if let Some(gone) = st.sessions.remove(sid) {
                    if gone.kind == Kind::Page {
                        st.tabs.remove(&gone.tab);
                        st.sessions.retain(|_, x| x.tab != gone.tab);
                    } else if let Some(t) = st.tabs.get_mut(&gone.tab) {
                        t.forget(|e| e.session == sid);
                        t.tools.retain(|x| x.session != sid);
                    }
                }
                return;
            }
            "Tracing.dataCollected" => {
                if let (Some(c), Some(list)) = (st.trace.as_mut(), p["value"].as_array()) {
                    list.iter().for_each(|e| c.add(e));
                }
                return;
            }
            "Tracing.tracingComplete" => {
                if let Some(c) = st.trace.as_mut() {
                    c.complete = true;
                    c.lost = p["dataLossOccurred"].as_bool().unwrap_or(false);
                }
                return;
            }
            "Browser.downloadWillBegin" => {
                let (guid, frame, url) = (s(p, "guid").to_string(), s(p, "frameId"), s(p, "url"));
                let name = mark::file_name(s(p, "suggestedFilename"));
                let tab = st.sessions.values().find(|x| x.worlds.contains_key(frame)).map(|x| x.tab.clone());
                let tab = tab.or_else(|| st.tabs.iter().find(|(_, t)| t.target == frame).map(|(n, _)| n.clone()));
                let Some((tab_name, t)) = tab.and_then(|n| st.tabs.get_mut(&n).map(|t| (n, t))) else { return }; // not an agent's tab: the person's own business
                let origin = crate::config::origin_of(url.strip_prefix("blob:").unwrap_or(url)).unwrap_or_else(|| "a site without a name".into());
                if let Some(d) = st.spaces.get_mut(&t.agent).and_then(|x| x.download.as_mut()).filter(|d| d.guid.is_none() && d.tab == tab_name) {
                    if d.origin == origin {
                        (d.guid, d.name) = (Some(guid), name);
                        return;
                    }
                    d.stray = Some(origin.clone());
                }
                // Stopped. A small file may be complete before the stop arrives: then it is deleted when we hear that it is.
                st.discard.insert(guid.clone(), self.home.join("downloads").join(&t.agent).join(&guid));
                send("", "Browser.cancelDownload", json!({"guid": guid}));
                t.note(&format!("a download from {origin} was stopped; file_download asks the person for it. Its name:"), &name);
                return;
            }
            "Browser.downloadProgress" => {
                if matches!(s(p, "state"), "completed" | "canceled")
                    && let Some(path) = st.discard.remove(s(p, "guid"))
                {
                    let _ = std::fs::remove_file(path);
                }
                if let Some(d) = st.spaces.values_mut().filter_map(|x| x.download.as_mut()).find(|d| d.guid.as_deref() == Some(s(p, "guid"))) {
                    d.bytes = p["receivedBytes"].as_f64().unwrap_or(0.0);
                    d.state = s(p, "state").into();
                }
                return;
            }
            _ => {}
        }
        let Some(from) = st.sessions.get_mut(session) else { return };
        let (kind, tab_name) = (from.kind, from.tab.clone());
        if method == "Runtime.executionContextCreated" {
            let c = &p["context"];
            if c["auxData"]["isDefault"].as_bool() == Some(true) || kind == Kind::Worker {
                from.worlds.insert(s(&c["auxData"], "frameId").to_string(), s(c, "uniqueId").to_string());
            }
            return;
        }
        let Some(t) = st.tabs.get_mut(&tab_name) else { return };
        match method {
            "Page.frameStartedNavigating" if kind == Kind::Page && s(p, "frameId") == t.target && !s(p, "navigationType").contains("ameDocument") => t.loading = true,
            "Page.frameStoppedLoading" if s(p, "frameId") == t.target => t.loading = false,
            "Page.loadEventFired" if kind == Kind::Page => {
                t.loading = false;
                if t.loads > 0 && !t.awake {
                    // Keeps the page drawing while another tab is in front, as if it had the focus. Not earlier: before the
                    // first real page has loaded, this makes the page process of stock 159 crash now and then.
                    t.awake = true;
                    send(session, "Emulation.setFocusEmulationEnabled", json!({"enabled": true}));
                }
            }
            "Page.frameNavigated" => {
                let id = s(&p["frame"], "id").to_string();
                if kind == Kind::Page && id == t.target {
                    // A page that came back whole (the back button) asks for no document, so the check of Fetch did not see it.
                    let url = s(&p["frame"], "url");
                    let at = crate::config::origin_of(s(&p["frame"], "securityOrigin"));
                    if url != "about:blank" && at.as_ref().is_some_and(|o| !t.sites.is_empty() && !t.sites.contains(o)) {
                        send(session, "Page.navigate", json!({"url": "about:blank"}));
                        t.note(&format!("the tab went to {}, which is not one of the sites the person gave you; it was sent to an empty page", at.unwrap_or_default()), "");
                    }
                    t.loads += 1;
                    t.crashed = false;
                    t.loading = s(p, "type") != "BackForwardCacheRestore"; // comes back whole, without a load event
                    t.input_key = None;
                    t.forget(|_| true);
                    t.tools.clear();
                } else {
                    t.forget(|e| e.frame == id);
                    t.tools.retain(|x| x.frame != id);
                }
            }
            "Fetch.requestPaused" => {
                let (id, url) = (p["requestId"].clone(), s(&p["request"], "url"));
                let origin = crate::config::origin_of(url);
                let fine = s(p, "frameId") != t.target || t.sites.is_empty() || origin.as_ref().is_none_or(|o| t.sites.contains(o));
                if fine {
                    send(session, "Fetch.continueRequest", json!({"requestId": id}));
                } else {
                    send(session, "Fetch.failRequest", json!({"requestId": id, "errorReason": "BlockedByClient"}));
                    t.note(
                        &format!(
                            "the page tried to go to {}, which is not one of the sites the person gave you ({}); it was stopped before anything was sent",
                            origin.unwrap_or_default(),
                            t.sites.join(", ")
                        ),
                        "",
                    );
                }
            }
            "Page.javascriptDialogOpening" => {
                let leave = s(p, "type") == "beforeunload";
                send(session, "Page.handleJavaScriptDialog", json!({"accept": leave}));
                if !leave {
                    t.note(&format!("the page showed a {} box; it was closed with \"no\". It said:", s(p, "type")), s(p, "message"));
                }
            }
            "Page.fileChooserOpened" => {
                if let Some(node) = p["backendNodeId"].as_i64() {
                    let n = t.name_of(session, node, s(p, "frameId"));
                    t.note(&format!("the page asks for a file: file_upload with element e{n}"), "");
                }
            }
            "Page.screencastFrame" => {
                send(session, "Page.screencastFrameAck", json!({"sessionId": p["sessionId"]}));
                if let Some(list) = t.cast.as_mut().filter(|l| l.len() < 700) {
                    let at = p["metadata"]["timestamp"].as_f64().unwrap_or(0.0);
                    if let Value::String(data) = p["data"].take() {
                        list.push((at, data));
                    }
                }
            }
            "Inspector.targetCrashed" => t.crashed = true,
            "Debugger.paused" => {
                if let Some(key) = t.watch.as_ref().filter(|_| kind == Kind::Worker) {
                    send(session, "Runtime.evaluate", json!({"expression": gpu_script(key)}));
                }
                send(session, "Debugger.resume", json!({}));
                send(session, "Debugger.disable", json!({}));
            }
            "Input.dragIntercepted" => t.drag = Some(small(&p["data"], 1 << 20, 6)),
            "Runtime.consoleAPICalled" => {
                let words: Vec<String> = p["args"].as_array().into_iter().flatten().take(20).map(remote).collect();
                t.log(s(p, "type"), &words.join(" "));
            }
            "Runtime.exceptionThrown" => {
                let d = &p["exceptionDetails"];
                let text = d["exception"]["description"].as_str().unwrap_or(s(d, "text"));
                t.log("error", text);
            }
            "Log.entryAdded" => t.log(s(&p["entry"], "level"), &format!("{} {}", mark::cut(s(&p["entry"], "text"), 1000), mark::cut(s(&p["entry"], "url"), 200))),
            "Network.requestWillBeSent" => {
                let r = &p["request"];
                let id = format!("{}|{}", session, s(p, "requestId"));
                t.requests.retain(|x| x.id != id); // a redirect uses the number again
                t.requests.push_back(Request {
                    id,
                    method: s(r, "method").into(),
                    url: s(r, "url").chars().take(2000).collect(),
                    kind: s(p, "type").to_lowercase(),
                    status: "open".into(),
                    bytes: 0.0,
                    start: p["timestamp"].as_f64().unwrap_or(0.0),
                    ms: None,
                });
                if t.requests.len() > 500 {
                    t.requests.pop_front();
                }
            }
            "Network.responseReceived" | "Network.loadingFinished" | "Network.loadingFailed" => {
                let id = format!("{}|{}", session, s(p, "requestId"));
                if let Some(r) = t.requests.iter_mut().rev().find(|r| r.id == id) {
                    if method == "Network.responseReceived" {
                        r.status = p["response"]["status"].to_string();
                        return;
                    }
                    r.ms = p["timestamp"].as_f64().map(|x| (x - r.start) * 1000.0);
                    if method == "Network.loadingFinished" {
                        r.bytes = p["encodedDataLength"].as_f64().unwrap_or(0.0);
                    } else {
                        let why = if s(p, "blockedReason").is_empty() { s(p, "errorText") } else { s(p, "blockedReason") };
                        r.status = format!("failed: {why}");
                    }
                }
            }
            "WebMCP.toolsAdded" => {
                for def in p["tools"].as_array().into_iter().flatten() {
                    if t.tools.len() < 200 {
                        t.tools.push(PageTool { session: session.into(), id: s(def, "toolId").into(), frame: s(def, "frameId").into(), def: small(def, 1500, 8) });
                    }
                }
            }
            "WebMCP.toolsRemoved" => {
                let gone: Vec<&str> = p["tools"].as_array().into_iter().flatten().map(|x| s(x, "toolId")).collect();
                t.tools.retain(|x| !gone.contains(&x.id.as_str()));
            }
            "WebMCP.toolResponded" => {
                let id = s(p, "invocationId").to_string();
                if t.answers.contains_key(&id) || t.answers.len() < 50 {
                    t.answers.insert(id, small(p, 6000, 6));
                }
            }
            _ => {}
        }
    }

    /// A new page, frame or worker. Frames and workers stand still until we let them run.
    fn attached(&self, st: &mut State, session: &str, p: &Value) {
        let (sid, info) = (s(p, "sessionId"), &p["targetInfo"]);
        let (target, context) = (s(info, "targetId"), s(info, "browserContextId"));
        let send = |m: &str, v: Value| self.cdp.send(sid, m, v);
        let (tab, kind) = match (s(info, "type"), st.sessions.get(session)) {
            ("page", None) => {
                let claim = st.claims.remove(target);
                let Some(agent) = claim.or_else(|| st.owner(context, s(info, "openerId"))).filter(|a| !a.is_empty()) else { return }; // our desk
                if st.tabs.values().any(|t| t.target == target) {
                    self.cdp.send("", "Target.detachFromTarget", json!({"sessionId": sid})); // one session is enough
                    return;
                }
                let in_profile = st.spaces.get(&agent).is_none_or(|x| x.context != context);
                if st.tabs.values().filter(|t| t.agent == agent).count() >= MAX_TABS {
                    self.cdp.send("", "Target.closeTarget", json!({"targetId": target}));
                    if let Some(t) = st.tabs.values_mut().find(|t| t.agent == agent) {
                        t.note(&format!("a page tried to open more than {MAX_TABS} tabs; the rest were closed"), "");
                    }
                    return;
                }
                let name = format!("t{}", NEXT_TAB.fetch_add(1, Ordering::Relaxed));
                let sites = st.spaces.get(&agent).map(|x| x.sites.clone()).unwrap_or_default();
                st.tabs.insert(name.clone(), Tab::new(&agent, target, sid, in_profile, sites));
                (name, Kind::Page)
            }
            ("iframe", Some(up)) => (up.tab.clone(), Kind::Frame),
            ("worker", Some(up)) => (up.tab.clone(), Kind::Worker),
            _ => {
                // Shared and other workers: not used by our tools.
                send("Runtime.runIfWaitingForDebugger", json!({}));
                self.cdp.send(session, "Target.detachFromTarget", json!({"sessionId": sid}));
                return;
            }
        };
        let watch = st.tabs.get(&tab).and_then(|t| t.watch.clone());
        let held_to_sites = st.tabs.get(&tab).is_some_and(|t| !t.sites.is_empty());
        st.sessions.insert(sid.into(), Session { tab, kind, parent: session.into(), worlds: HashMap::new() });
        send("Runtime.enable", json!({}));
        send("Network.enable", json!({"maxTotalBufferSize": 100_000, "maxResourceBufferSize": 50_000, "maxPostDataSize": 0}));
        send("Target.setAutoAttach", json!({"autoAttach": true, "waitForDebuggerOnStart": true, "flatten": true}));
        if kind != Kind::Worker {
            send("Page.enable", json!({}));
            send("Log.enable", json!({}));
            send("WebMCP.enable", json!({}));
            send("Page.setInterceptFileChooserDialog", json!({"enabled": true}));
        }
        // An agent that is held to some sites: every document the main frame asks for, redirects included, is looked at before it is fetched.
        if kind == Kind::Page && held_to_sites {
            send("Fetch.enable", json!({"patterns": [{"urlPattern": "*", "resourceType": "Document", "requestStage": "Request"}]}));
        }
        if let Some(key) = watch {
            match kind {
                // A new worker has no WebGPU yet when it waits for us: stop it once more, right before its first line.
                Kind::Worker => {
                    send("Debugger.enable", json!({}));
                    send("Debugger.setInstrumentationBreakpoint", json!({"instrumentation": "beforeScriptExecution"}));
                }
                _ => send("Page.addScriptToEvaluateOnNewDocument", json!({"source": gpu_script(&key), "runImmediately": true})),
            }
        }
        send("Runtime.runIfWaitingForDebugger", json!({}));
    }

    /// Our own page for putting pictures together; no agent and no web page can reach it.
    pub fn desk(&self) -> Res<String> {
        let mut desk = self.desk.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(sid) = &*desk {
            return Ok(sid.clone());
        }
        let made = self.cdp.call("", "Target.createBrowserContext", json!({"disposeOnDetach": true}))?;
        let made = self.cdp.call("", "Target.createTarget", json!({"url": "about:blank", "browserContextId": made["browserContextId"]}))?;
        self.state().claims.insert(s(&made, "targetId").to_string(), String::new());
        let got = self.cdp.call("", "Target.attachToTarget", json!({"targetId": made["targetId"], "flatten": true}))?;
        let sid = s(&got, "sessionId").to_string();
        *desk = Some(sid.clone());
        Ok(sid)
    }
}

pub fn gpu_script(key: &str) -> String {
    GPU_JS.replace("(KEY)", &format!("({})", json!(key)))
}

pub fn new_key() -> String {
    format!("_{}", random(1))
}

/// Chrome 159 stays when its DevTools pipe closes. So that no browser is left behind when this program is killed,
/// a shell waits on a pipe that only we hold open, and ends the browser when the pipe closes.
fn guard(browser: u32) -> Option<Child> {
    if !cfg!(unix) {
        return None; // Windows: `cdp::tie_to_us`
    }
    use std::process::{Command, Stdio};
    let script = "read _; kill $0; sleep 3; kill -9 $0";
    Command::new("/bin/sh").args(["-c", script, &browser.to_string()]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()
}

/// Short text for a value the page gave to the console.
fn remote(v: &Value) -> String {
    match (&v["value"], &v["unserializableValue"], &v["description"]) {
        (Value::String(x), _, _) => mark::cut(x, 1000),
        (Value::Null, Value::String(x), _) | (Value::Null, Value::Null, Value::String(x)) => x.clone(),
        (Value::Null, Value::Null, _) => s(v, "type").to_string(),
        (x, _, _) => x.to_string(),
    }
}

/// Reads up to the answer to our first command. Gives the pipe back only if there was one.
fn first_answer(mut from: std::io::PipeReader) -> Option<std::io::PipeReader> {
    use std::io::Read;
    let (mut msg, mut byte) = (Vec::new(), [0u8]);
    while matches!(from.read(&mut byte), Ok(1)) {
        if byte[0] != 0 {
            msg.push(byte[0]);
            continue;
        }
        let v: Value = serde_json::from_slice(&msg).unwrap_or_default();
        if v["result"]["product"].is_string() {
            return Some(from);
        }
        if v["id"].is_u64() {
            break; // it answered, but refused
        }
        msg.clear();
    }
    None
}

pub fn default_browser() -> Option<PathBuf> {
    let places: &[&str] = if cfg!(target_os = "macos") {
        &["/Applications/Ignis.app/Contents/MacOS/Ignis", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"]
    } else {
        &["C:\\Program Files\\Ignis\\Application\\ignis.exe", "C:\\Program Files\\Ignis\\Application\\chrome.exe", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"]
    };
    places.iter().map(Path::new).find(|p| p.is_file()).map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_says_what_it_can_do() {
        assert_eq!(Caps::from_status(&json!({})), Caps::default(), "stock Chrome: nothing");
        let all = Caps::from_status(&json!({"version": 1, "canAsk": true, "inputLoaderId": true, "privateClipboard": true, "sealedGamesHidden": true}));
        assert_eq!(all, Caps { ignis: true, can_ask: true, loader_id: true, private_clipboard: true, sealed_hidden: true });
        // Headless: the domain is there, nobody can be asked.
        let headless = Caps::from_status(&json!({"version": 1, "canAsk": false, "inputLoaderId": true}));
        assert!(headless.ignis && !headless.can_ask && headless.loader_id && !headless.private_clipboard);
        // Words that are not true are not true.
        assert!(!Caps::from_status(&json!({"version": 1, "canAsk": "yes"})).can_ask);
    }
}
