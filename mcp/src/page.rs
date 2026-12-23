//! What the tools share: one call, its arguments, the questions to the person, frames, elements and scripts in a page.

use crate::ask::Question;
use crate::cdp::Res;
use crate::config::{Agent, Scope, origin_of};
use crate::mark;
use crate::space::{Browser, Kind, SEALED};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// Why a tool did not finish: something to tell the agent, or a question for the person.
pub enum Stop {
    Say(String),
    Ask { key: String, text: String },
}
impl From<String> for Stop {
    fn from(s: String) -> Stop {
        Stop::Say(s)
    }
}
impl From<&str> for Stop {
    fn from(s: &str) -> Stop {
        Stop::Say(s.into())
    }
}
pub type Out<T> = Result<T, Stop>;

#[derive(Default)]
pub struct Answer {
    pub text: String,
    pub pictures: Vec<(&'static str, String)>,
    /// Only numbers and words made by this server, never page text: clients may show it without the mark.
    pub data: Option<Value>,
}
impl From<String> for Answer {
    fn from(text: String) -> Answer {
        Answer { text, ..Answer::default() }
    }
}

pub enum Asked {
    /// Yes. For a question that is asked once per site, the site is kept as allowed.
    Yes,
    /// Yes, this time only (the person chose "once" in the browser's own window).
    Once,
    No,
    /// Closed without an answer, or nobody there. Not a no that is remembered.
    Nobody,
    /// The client asks the person and sends the call again (2026-07-28).
    Later,
    /// The client cannot ask.
    NoWay,
    /// Not now: the sentence is for the agent. Nothing is remembered.
    Try(String),
}

pub struct Call<'a> {
    pub b: &'a Browser,
    pub agent: &'a Agent,
    pub args: &'a Value,
    /// Questions already answered with yes for this call.
    pub yes: Vec<String>,
    /// Asks the person: the question, and the id of the tab it is about (the browser's own window is shown on that tab's window).
    pub ask: &'a dyn Fn(&Question, Option<&str>) -> Asked,
    /// A tab that this call opened itself to be able to ask about an address; closed again if the answer is no.
    pub opened: RefCell<Option<String>>,
    pub gone: &'a dyn Fn() -> bool,
    /// Things to tell besides the answer.
    pub aside: RefCell<Vec<String>>,
}

#[derive(Clone)]
pub struct Frame {
    pub session: String,
    pub id: String,
    pub parent: Option<String>,
    /// From the browser. None: the frame has an opaque origin (about:blank, data:, sandbox).
    pub origin: Option<String>,
    pub url: String,
    /// The document that is in the frame now: a new one has a new number, even at the same address.
    pub loader: String,
}

impl Frame {
    pub fn site(&self) -> String {
        self.origin.clone().unwrap_or_else(|| "a page without a site (opaque origin)".into())
    }
}

/// A tab of the calling agent, with its frames as they are now; the first is the main frame.
pub struct Page {
    pub tab: String,
    pub session: String,
    pub frames: Vec<Frame>,
}

pub struct Target {
    pub name: u32,
    pub frame: Frame,
    pub node: i64,
}

fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}

impl Call<'_> {
    // ---- arguments ----
    pub fn opt(&self, k: &str) -> Res<Option<&str>> {
        match &self.args[k] {
            Value::Null => Ok(None),
            Value::String(s) => Ok(Some(s)),
            _ => Err(format!("{k} must be a string")),
        }
    }
    pub fn str(&self, k: &str) -> Res<&str> {
        self.opt(k)?.ok_or(format!("{k} is missing"))
    }
    pub fn flag(&self, k: &str) -> Res<bool> {
        match &self.args[k] {
            Value::Null => Ok(false),
            Value::Bool(b) => Ok(*b),
            _ => Err(format!("{k} must be true or false")),
        }
    }
    pub fn num(&self, k: &str, usual: f64, min: f64, max: f64) -> Res<f64> {
        match &self.args[k] {
            Value::Null => Ok(usual),
            v => v.as_f64().filter(|x| (min..=max).contains(x)).ok_or(format!("{k} must be a number from {min} to {max}")),
        }
    }
    pub fn need(&self, scope: Scope) -> Res<()> {
        if self.agent.scopes.contains(&scope) { Ok(()) } else { Err(format!("this needs the scope \"{}\", which the person has not given you", scope.name())) }
    }

    // ---- the person ----
    /// Goes on only if the person said yes. `lasting`: ask once per run of the server; else every time.
    pub fn person(&self, key: &str, question: &Question, lasting: bool) -> Out<()> {
        let agent = &self.agent.name;
        {
            let mut st = self.b.state();
            let sp = st.spaces.entry(agent.clone()).or_default();
            if sp.allowed.contains(key) {
                return Ok(());
            }
            if self.yes.iter().any(|k| k == key) {
                if lasting {
                    sp.allowed.insert(key.into());
                }
                return Ok(());
            }
            if sp.refused.get(key).is_some_and(|t| t.elapsed() < Duration::from_secs(300)) {
                return Err("The person said no to this a moment ago; do not ask again.".into());
            }
            while sp.asked.front().is_some_and(|t| t.elapsed() > Duration::from_secs(300)) {
                sp.asked.pop_front();
            }
            if sp.asked.len() >= 20 {
                return Err("The person was asked 20 times in 5 minutes, which is the limit; wait.".into());
            }
            sp.asked.push_back(Instant::now());
        }
        // Only a browser that can show the question itself needs a tab for it.
        let target = if self.b.caps().can_ask { self.target().or_else(|| self.open_for_question().and_then(|_| self.target())) } else { None };
        match (self.ask)(question, target.as_deref()) {
            Asked::Yes => {
                if lasting {
                    self.b.state().spaces.entry(agent.clone()).or_default().allowed.insert(key.into());
                }
                Ok(())
            }
            Asked::Once => Ok(()),
            Asked::Try(why) => Err(why.into()),
            Asked::No => {
                self.refuse(key);
                Err("The person said no.".into())
            }
            Asked::Nobody => Err("The person did not answer.".into()),
            Asked::Later => Err(Stop::Ask { key: key.into(), text: question.text.clone() }),
            Asked::NoWay => {
                Err("The person must allow this first, and your client cannot ask them (it has no elicitation). They can allow sites beforehand with: ignis-mcp agent add NAME --type-ok SITE".into())
            }
        }
    }
    /// A tab for a question about an address, when the call has none yet: an empty one of the agent's own space, which navigate uses
    /// if the answer is yes and closes if it is not.
    fn open_for_question(&self) -> Option<String> {
        if !self.args["tab"].is_null() || self.args["url"].is_null() || self.opened.borrow().is_some() {
            return None;
        }
        let name = self.b.open_tab(&self.agent.name, false).ok()?;
        *self.opened.borrow_mut() = Some(name.clone());
        Some(name)
    }
    pub fn close_opened(&self) {
        if let Some(name) = self.opened.borrow_mut().take() {
            self.close_tab_named(&name);
        }
    }
    pub fn close_tab_named(&self, name: &str) {
        let target = self.b.state().tabs.get(name).map(|t| t.target.clone());
        if let Some(target) = target {
            self.b.cdp.send("", "Target.closeTarget", json!({"targetId": target}));
        }
    }

    /// The id of the tab that a question is about: the tab of this call, or the one it opened for it.
    fn target(&self) -> Option<String> {
        let st = self.b.state();
        let name = self.args["tab"].as_str().map(str::to_string).or_else(|| self.opened.borrow().clone())?;
        st.tabs.get(&name).filter(|t| t.agent == self.agent.name).map(|t| t.target.clone())
    }
    pub fn refuse(&self, key: &str) {
        self.b.state().spaces.entry(self.agent.name.clone()).or_default().refused.insert(key.into(), Instant::now());
    }

    /// A site gets words from the agent (typed, in an address, to a page tool): the person decides once per site.
    pub fn may_send(&self, f: &Frame, how: &str) -> Out<()> {
        let Some(origin) = &f.origin else {
            if !self.agent.sites.is_empty() {
                return Err("this frame has no site of its own, so it is not one of the sites the person gave you".into());
            }
            let text = format!("Agent \"{}\" wants to {how} a page that has no site of its own (opaque origin). Allow it?", self.agent.name);
            return self.person(&format!("text|{}", f.id), &Question::new("type", "null", text), true);
        };
        self.may_send_to(origin, how)
    }
    /// An agent that is held to some sites goes to no other and sends nothing there.
    pub fn on_sites(&self, origin: &str) -> Res<()> {
        let fine = self.agent.sites.is_empty() || self.agent.sites.iter().any(|o| o == origin);
        if fine { Ok(()) } else { Err(format!("{origin} is not one of the sites the person gave you: {}", self.agent.sites.join(", "))) }
    }
    pub fn may_send_to(&self, origin: &str, how: &str) -> Out<()> {
        self.on_sites(origin)?;
        if self.agent.type_ok.iter().any(|o| o == origin) {
            return Ok(());
        }
        // Going to a site is asked as a visit; every other way to give it text (typing, a script, an address with words in it) as text.
        let kind = if how == "visit" { "visit" } else { "type" };
        let text = format!("Agent \"{}\" wants to {how} {origin} for the first time. This site then gets text from the agent. Allow it for this site?", self.agent.name);
        self.person(&format!("text|{origin}"), &Question::new(kind, origin, text), true)
    }

    // ---- tabs and frames ----
    pub fn own_tab(&self) -> Res<String> {
        let name = self.str("tab")?;
        let st = self.b.state();
        match st.tabs.get(name) {
            Some(t) if t.agent == self.agent.name => Ok(name.to_string()),
            _ => Err(format!("you have no tab {}; the tool tabs lists yours", mark::line(name, 20))),
        }
    }

    pub fn page(&self) -> Res<Page> {
        let page = self.page_anywhere()?;
        self.on_allowed_site(&page.frames[0])?;
        Ok(page)
    }

    fn on_allowed_site(&self, f: &Frame) -> Res<()> {
        let fine = self.agent.sites.is_empty() || f.url == "about:blank" || f.origin.as_ref().is_some_and(|o| self.agent.sites.contains(o));
        if fine { Ok(()) } else { Err(format!("the tab is on {}, which is not one of the sites the person gave you ({}); navigate back to one of them", f.site(), self.agent.sites.join(", "))) }
    }

    pub fn page_anywhere(&self) -> Res<Page> {
        let tab = self.own_tab()?;
        let (session, target, others) = {
            let st = self.b.state();
            let t = st.tabs.get(&tab).ok_or("the tab was closed")?;
            if t.crashed {
                return Err(format!("the page in {tab} crashed: navigate to it again or close the tab"));
            }
            let mut others: Vec<String> = st.sessions.iter().filter(|(_, x)| x.tab == tab && x.kind == Kind::Frame).map(|(s, _)| s.clone()).collect();
            others.sort();
            (t.session.clone(), t.target.clone(), others)
        };
        let mut frames = vec![];
        let tree = self.b.cdp.call(&session, "Page.getFrameTree", json!({}))?;
        collect(&tree["frameTree"], &session, &mut frames);
        for sid in others {
            if let Ok(tree) = self.b.cdp.call(&sid, "Page.getFrameTree", json!({})) {
                collect(&tree["frameTree"], &sid, &mut frames);
            }
        }
        // A frame that moved to another process can be listed by its old parent too: the session that holds it wins.
        let mut seen = HashSet::new();
        frames.reverse();
        frames.retain(|f: &Frame| seen.insert(f.id.clone()));
        frames.reverse();
        let main = frames.iter().position(|f| f.id == target).ok_or("the tab has no page")?;
        frames.swap(0, main);
        if frames[0].url.starts_with("isolated-app:") {
            return Err(SEALED.into());
        }
        Ok(Page { tab, session, frames })
    }

    /// Runs `func` in our own script world of the frame: it sees the page's document, not the page's scripts.
    pub fn own(&self, f: &Frame, func: &str, args: &[Value]) -> Res<Value> {
        let r = self.b.cdp.call(
            &f.session,
            "Runtime.callFunctionOn",
            json!({"functionDeclaration": func, "executionContextId": self.world(f)?, "arguments": values(args), "returnByValue": true, "awaitPromise": true}),
        )?;
        result(r).map_err(|e| format!("the page did not let us look: {}", mark::line(&e, 120)))
    }
    fn world(&self, f: &Frame) -> Res<Value> {
        Ok(self.b.cdp.call(&f.session, "Page.createIsolatedWorld", json!({"frameId": f.id, "worldName": "ignis-mcp"}))?["executionContextId"].take())
    }

    /// Runs `func` in the page's own world. The inner error is page text.
    pub fn main(&self, session: &str, world: &str, func: &str, args: &[Value], limit: Duration) -> Res<Result<Value, String>> {
        let r = self.b.cdp.call_for(
            session,
            "Runtime.callFunctionOn",
            json!({"functionDeclaration": func, "uniqueContextId": world, "arguments": values(args), "returnByValue": true, "awaitPromise": true, "userGesture": true}),
            limit,
        )?;
        Ok(result(r))
    }

    /// Runs `func` on an element, in our own world.
    pub fn on(&self, t: &Target, func: &str, args: &[Value]) -> Res<Value> {
        let gone = |_| format!("e{} is not on the page any more: take a new snapshot", t.name);
        let world = self.world(&t.frame)?;
        let node = self.b.cdp.call(&t.frame.session, "DOM.resolveNode", json!({"backendNodeId": t.node, "executionContextId": world})).map_err(gone)?;
        let r = self.b.cdp.call(
            &t.frame.session,
            "Runtime.callFunctionOn",
            json!({"functionDeclaration": func, "objectId": node["object"]["objectId"], "arguments": values(args), "returnByValue": true, "awaitPromise": true}),
        )?;
        result(r).map_err(|e| format!("e{}: {}", t.name, mark::line(&e, 120)))
    }

    /// The element an argument names.
    pub fn element(&self, page: &Page, name: &str) -> Res<Target> {
        let n: u32 = name.strip_prefix('e').and_then(|x| x.parse().ok()).ok_or(format!("{} is not an element name; snapshot gives names such as e5", mark::line(name, 20)))?;
        let st = self.b.state();
        let e = st.tabs.get(&page.tab).and_then(|t| t.elements.get(&n)).ok_or(format!("e{n} is not on the page (any more): take a new snapshot"))?;
        let frame = page.frames.iter().find(|f| f.id == e.frame && f.session == e.session).ok_or(format!("e{n} was in a frame that is gone: take a new snapshot"))?;
        Ok(Target { name: n, frame: frame.clone(), node: e.node })
    }

    /// Scrolls the element into view and gives its middle in the tab's view, after checking that a click there really reaches it.
    pub fn spot(&self, page: &Page, t: &Target) -> Res<(f64, f64)> {
        self.b.cdp.call(&t.frame.session, "DOM.scrollIntoViewIfNeeded", json!({"backendNodeId": t.node})).map_err(|_| format!("e{} cannot be seen or is gone: take a new snapshot", t.name))?;
        let r = self.on(t, include_str!("js/spot.js"), &[])?;
        let (Some(mut x), Some(mut y)) = (r["x"].as_f64(), r["y"].as_f64()) else { return Err(format!("e{} has no visible part", t.name)) };
        let covered = |what: String| format!("something else lies over {what} at its middle, so a click would not reach it; use x and y to click what is there");
        if r["hit"] != true {
            return Err(covered(format!("e{}", t.name)));
        }
        // Outward through the frames: at each step the frame's own box must be what lies there.
        let mut f = &t.frame;
        while let Some(up) = f.parent.as_ref().and_then(|p| page.frames.iter().find(|x| &x.id == p)) {
            let owner = self.b.cdp.call(&up.session, "DOM.getFrameOwner", json!({"frameId": f.id}))?["backendNodeId"].as_i64().ok_or("the frame is gone")?;
            let r = self.on(&Target { name: t.name, frame: up.clone(), node: owner }, include_str!("js/through.js"), &[json!(x), json!(y)])?;
            if r["hit"] != true {
                return Err(covered(format!("the frame of e{}", t.name)));
            }
            (x, y) = (r["x"].as_f64().unwrap_or(0.0), r["y"].as_f64().unwrap_or(0.0));
            f = up;
        }
        Ok((x, y))
    }

    /// The frame that gets keys now.
    pub fn focused(&self, page: &Page) -> Res<Frame> {
        let mut f = &page.frames[0];
        for _ in 0..20 {
            let r = self.b.cdp.call(
                &f.session,
                "Runtime.callFunctionOn",
                json!({"executionContextId": self.world(f)?, "functionDeclaration":
                "() => { let a = document.activeElement; while (a?.shadowRoot?.activeElement) a = a.shadowRoot.activeElement; return a && /^I?FRAME$/.test(a.tagName) ? a : null; }"}),
            )?;
            let Some(object) = r["result"]["objectId"].as_str() else { break };
            let node = self.b.cdp.call(&f.session, "DOM.describeNode", json!({"objectId": object}))?;
            let inner = text(&node["node"], "frameId");
            match page.frames.iter().find(|x| x.id == inner) {
                Some(x) => f = x,
                None => return Err("the focus is in a frame that cannot be seen; click where the keys should go".into()),
            }
        }
        Ok(f.clone())
    }

    /// A mouse event at a place that the caller has not tied to a document.
    pub fn mouse(&self, page: &Page, kind: &str, x: f64, y: f64, more: Value) -> Res<()> {
        self.mouse_at(page, None, kind, x, y, more)
    }

    /// A mouse event at a place in `frame`. A browser that takes `loaderId` (the Ignis patch) is told which document is meant and
    /// compares it, in the process that makes the hit test, at the moment the event is handed on: the check and the click in one step.
    pub fn mouse_at(&self, page: &Page, frame: Option<&Frame>, kind: &str, x: f64, y: f64, more: Value) -> Res<()> {
        let mut p = json!({"type": kind, "x": x, "y": y});
        if let (Some(p), Value::Object(more)) = (p.as_object_mut(), more) {
            p.extend(more);
        }
        if let Some(loader) = frame.and_then(|f| self.hit_loader(page, f)) {
            p["loaderId"] = loader.into();
        }
        self.b.cdp.call(&page.session, "Input.dispatchMouseEvent", p).map_err(refusal)?;
        if let Some(t) = self.b.state().tabs.get_mut(&page.tab) {
            t.mouse = (x, y);
        }
        Ok(())
    }

    /// The document to name for an event aimed at a point of `f`: the browser tells frames apart only as far as processes, so it is the
    /// document of the top frame of f's process (f itself if it has a process of its own). None for a browser that does not take it.
    fn hit_loader(&self, page: &Page, f: &Frame) -> Option<String> {
        if !self.b.caps().loader_id {
            return None;
        }
        let top = top_of_process(&page.frames, f);
        (!top.loader.is_empty()).then(|| top.loader.clone())
    }

    /// One key event for the frame `to`, which has the focus and was just checked. A browser that takes `loaderId` compares the
    /// document of the focused frame with `to.loader` when the key is handed on, and refuses if the page has swapped it.
    pub fn key(&self, page: &Page, to: &Frame, mut event: Value) -> Res<()> {
        if self.b.caps().loader_id && !to.loader.is_empty() {
            event["loaderId"] = to.loader.clone().into();
        }
        self.b.cdp.call(&page.session, "Input.dispatchKeyEvent", event).map(drop).map_err(refusal)
    }

    /// Gives a navigation that an action started the time to begin and to finish.
    pub fn settle(&self, tab: &str, loads: u64) -> String {
        let began = self.b.wait_until(Duration::from_millis(40), self.gone, |st| st.tabs.get(tab).is_none_or(|t| t.loading || t.loads > loads).then_some(()));
        if began.is_none() {
            return String::new();
        }
        self.loaded(tab)
    }
    pub fn loaded(&self, tab: &str) -> String {
        let done = self.b.wait_until(Duration::from_secs(15), self.gone, |st| st.tabs.get(tab).is_none_or(|t| !t.loading).then_some(()));
        let late = if done.is_none() { " (still loading after 15 s)" } else { "" };
        match self.page_anywhere_of(tab) {
            Some(site) => format!(" {tab} is now on {site}{late}."),
            None => format!(" {tab} was closed."),
        }
    }
    fn page_anywhere_of(&self, tab: &str) -> Option<String> {
        let session = self.b.state().tabs.get(tab)?.session.clone();
        let tree = self.b.cdp.call(&session, "Page.getFrameTree", json!({})).ok()?;
        Some(origin_of(&text(&tree["frameTree"]["frame"], "securityOrigin")).unwrap_or_else(|| "a page without a site".into()))
    }
    pub fn loads(&self, tab: &str) -> u64 {
        self.b.state().tabs.get(tab).map_or(0, |t| t.loads)
    }

    /// Sleeps, but wakes up when the client has gone.
    pub fn pause(&self, ms: u64) -> Res<()> {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            if (self.gone)() {
                return Err("cancelled".into());
            }
            std::thread::sleep((end - Instant::now()).min(Duration::from_millis(50)));
        }
        Ok(())
    }
}

/// The top frame of the process that `f` is in: the frame itself if its parent is in another process (or it has none). Frames that
/// belong to one DevTools session share a process; a frame with a process of its own has a session of its own.
fn top_of_process<'a>(frames: &'a [Frame], f: &'a Frame) -> &'a Frame {
    let mut f = f;
    // The tree is finite, but a page cannot make it a loop through DevTools; the bound is for the reader.
    for _ in 0..frames.len() {
        match f.parent.as_ref().and_then(|p| frames.iter().find(|x| &x.id == p)) {
            Some(up) if up.session == f.session => f = up,
            _ => break,
        }
    }
    f
}

/// The browser's refusal to deliver input to another document than the one named, in words for the agent.
fn refusal(e: String) -> String {
    if e.contains("loaderId mismatch") { "the page replaced the document that was meant while the input was on its way, so the browser did not deliver it".into() } else { e }
}

fn collect(tree: &Value, session: &str, out: &mut Vec<Frame>) {
    let mut open = vec![tree];
    while let Some(t) = open.pop() {
        let f = &t["frame"];
        out.push(Frame {
            session: session.into(),
            id: text(f, "id"),
            parent: f["parentId"].as_str().map(str::to_string),
            origin: origin_of(&text(f, "securityOrigin")),
            url: text(f, "url"),
            loader: text(f, "loaderId"),
        });
        open.extend(t["childFrames"].as_array().into_iter().flatten().rev());
    }
}

fn values(args: &[Value]) -> Value {
    args.iter().map(|v| json!({"value": v})).collect()
}

fn result(mut r: Value) -> Result<Value, String> {
    if let Some(e) = r.get("exceptionDetails") {
        return Err(e["exception"]["description"].as_str().or(e["exception"]["value"].as_str()).or(e["text"].as_str()).unwrap_or("error").to_string());
    }
    Ok(r["result"]["value"].take())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(id: &str, parent: Option<&str>, session: &str, loader: &str) -> Frame {
        Frame { session: session.into(), id: id.into(), parent: parent.map(str::to_string), origin: None, url: String::new(), loader: loader.into() }
    }

    #[test]
    fn a_click_names_the_top_frame_of_the_process() {
        // main (process 1) > same-site child > its child; main > far child (process 2) > its child (process 2)
        let all = vec![
            frame("main", None, "s1", "L-main"),
            frame("near", Some("main"), "s1", "L-near"),
            frame("deep", Some("near"), "s1", "L-deep"),
            frame("far", Some("main"), "s2", "L-far"),
            frame("farchild", Some("far"), "s2", "L-farchild"),
        ];
        let of = |id: &str| top_of_process(&all, all.iter().find(|f| f.id == id).unwrap()).loader.clone();
        assert_eq!(of("main"), "L-main");
        assert_eq!(of("near"), "L-main", "a frame that shares the process names the top frame");
        assert_eq!(of("deep"), "L-main");
        assert_eq!(of("far"), "L-far", "a frame with a process of its own names itself");
        assert_eq!(of("farchild"), "L-far");
    }

    #[test]
    fn a_frame_with_an_unknown_parent_or_a_loop_ends_the_climb() {
        let lost = vec![frame("x", Some("nowhere"), "s1", "L-x")];
        assert_eq!(top_of_process(&lost, &lost[0]).loader, "L-x");
        let looped = vec![frame("a", Some("b"), "s1", "L-a"), frame("b", Some("a"), "s1", "L-b")];
        let _ = top_of_process(&looped, &looped[0]); // ends
    }

    #[test]
    fn the_browsers_refusal_has_a_sentence() {
        assert!(refusal("loaderId mismatch: the document that gets this input is not the one the caller named".into()).starts_with("the page replaced the document"));
        assert_eq!(refusal("no such session".into()), "no such session");
    }
}
