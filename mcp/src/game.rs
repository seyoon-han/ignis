//! Tools for games: frame times, WebGPU, one frame's passes, live shaders, held input.
//! WebGPU is seen from two sides: the browser's list of live objects costs nothing and needs no preparation;
//! the script js/gpu.js knows sizes, times and shaders, but only from the moment the page starts with it.

use crate::cdp::Res;
use crate::config::Scope;
use crate::keys;
use crate::mark;
use crate::page::{Answer, Call, Frame, Out, Page};
use crate::picture::largest_canvas;
use crate::space::{Kind, gpu_script, new_key};
use crate::tools::names;
use crate::trace::{CATEGORIES, Collector};
use serde_json::{Value, json};
use std::time::Duration;

/// A place where the page's scripts run: a frame or a worker.
struct Realm {
    session: String,
    world: String,
    worker: bool,
    site: String,
}

fn realms(call: &Call, page: &Page) -> Vec<Realm> {
    let st = call.b.state();
    let mut out: Vec<Realm> = page
        .frames
        .iter()
        .filter_map(|f| {
            let world = st.sessions.get(&f.session)?.worlds.get(&f.id)?.clone();
            Some(Realm { session: f.session.clone(), world, worker: false, site: f.site() })
        })
        .collect();
    let mut workers: Vec<_> = st.sessions.iter().filter(|(_, s)| s.tab == page.tab && s.kind == Kind::Worker).collect();
    workers.sort_by_key(|(sid, _)| *sid);
    for (sid, s) in workers {
        // A worker belongs to the site of the page or worker that started it.
        let site = page.frames.iter().find(|f| f.session == s.parent).unwrap_or(&page.frames[0]).site();
        out.extend(s.worlds.values().next().map(|w| Realm { session: sid.clone(), world: w.clone(), worker: true, site }));
    }
    out
}

fn numbers(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

// ---- frame times ----

pub fn frame_times(call: &Call) -> Out<Answer> {
    let page = call.page()?;
    let ms = call.num("ms", 2000.0, 500.0, 10000.0)? as u64;
    let _one = call.b.tracing.lock().unwrap_or_else(|e| e.into_inner());
    let all = realms(call, &page);
    let drawing: Vec<&Realm> = all.iter().filter(|r| r.worker && alive(call, r, "OffscreenCanvas").is_ok_and(|n| n > 0)).collect();
    call.b.state().trace = Some(Collector::default());
    let end = || {
        call.b.cdp.send("", "Tracing.end", json!({}));
        call.b.wait_until(Duration::from_secs(15), &|| false, |st| st.trace.as_ref()?.complete.then_some(()));
        call.b.state().trace.take()
    };
    let begin = json!({"transferMode": "ReportEvents", "traceConfig": {"includedCategories": CATEGORIES, "excludedCategories": ["*"], "recordMode": "recordUntilFull"}});
    let start = || call.b.cdp.call_for("", "Tracing.start", begin.clone(), Duration::from_secs(30));
    let started = start().or_else(|_| {
        // A busy computer can answer too late, and the recording that then began by itself stands in the way.
        call.b.cdp.call_for("", "Tracing.end", json!({}), Duration::from_secs(15))?;
        call.b.wait_until(Duration::from_secs(15), &|| false, |st| st.trace.as_ref()?.complete.then_some(()));
        call.b.state().trace = Some(Collector::default());
        start()
    });
    if let Err(e) = started {
        call.b.state().trace = None;
        return Err(e.into());
    }
    let ticks = "async ms => { const t = [], end = performance.now() + ms; if (!self.requestAnimationFrame) return t; await new Promise(r => { setTimeout(r, ms + 200); const f = () => { t.push(performance.now()); performance.now() < end ? requestAnimationFrame(f) : r(); }; requestAnimationFrame(f); }); return t; }";
    let waited = std::thread::scope(|s| {
        let jobs: Vec<_> = drawing
            .iter()
            .map(|r| {
                let (session, world) = (&r.session, &r.world);
                let cdp = &call.b.cdp;
                s.spawn(move || {
                    cdp.call_for(
                        session,
                        "Runtime.callFunctionOn",
                        json!({"functionDeclaration": ticks, "uniqueContextId": world, "arguments": [{"value": ms}], "returnByValue": true, "awaitPromise": true}),
                        Duration::from_millis(ms + 5000),
                    )
                })
            })
            .collect();
        let waited = call.pause(ms);
        let times: Vec<Vec<f64>> = jobs.into_iter().filter_map(|j| j.join().ok()?.ok()).map(|r| r["result"]["value"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect()).collect();
        waited.map(|_| times.into_iter().max_by_key(Vec::len))
    });
    let got = end();
    let ticks = waited?;
    let ids: Vec<String> = page.frames.iter().map(|f| f.id.clone()).collect();
    let mut report = got.ok_or("the trace was lost")?.report(&ids, ticks, ms as f64)?;
    report["measured_ms"] = ms.into();
    let text = format!(
        "{}\nTimes in ms. thread_ms is the thread that draws; graphics_process_ms is the browser's work for this page in its graphics process. The time on the graphics card itself is not in a trace: gpu_frame has it.",
        numbers(&report)
    );
    Ok(Answer { text, pictures: vec![], data: Some(report) })
}

// ---- WebGPU ----

/// The browser's list of living objects of a class in a realm; gives its object id.
fn living(call: &Call, r: &Realm, class: &str) -> Res<Option<String>> {
    let p = call.b.cdp.call(
        &r.session,
        "Runtime.evaluate",
        json!({"expression": format!("typeof {class} === 'undefined' ? null : {class}.prototype"), "uniqueContextId": r.world, "objectGroup": "ignis"}),
    )?;
    let Some(id) = p["result"]["objectId"].as_str() else { return Ok(None) };
    let q = call.b.cdp.call(&r.session, "Runtime.queryObjects", json!({"prototypeObjectId": id, "objectGroup": "ignis"}))?;
    Ok(q["objects"]["objectId"].as_str().map(str::to_string))
}
fn ask_living(call: &Call, r: &Realm, class: &str, func: &str) -> Res<Value> {
    let v = match living(call, r, class)? {
        Some(id) => call.b.cdp.call(&r.session, "Runtime.callFunctionOn", json!({"objectId": id, "functionDeclaration": func, "returnByValue": true})).map(|mut v| v["result"]["value"].take()),
        None => Ok(Value::Null),
    };
    call.b.cdp.send(&r.session, "Runtime.releaseObjectGroup", json!({"objectGroup": "ignis"}));
    v
}
fn alive(call: &Call, r: &Realm, class: &str) -> Res<u64> {
    Ok(ask_living(call, r, class, "function () { return this.length; }")?.as_u64().unwrap_or(0))
}

/// Silence is not a "no": a busy computer can answer too late.
fn no_answer(e: impl std::fmt::Display) -> String {
    format!("part of the page did not answer, so this is not known: {e}. Try again")
}

/// Calls a function of js/gpu.js in the first realm whose answer `fits`.
fn watched(call: &Call, page: &Page, func: &str, args: &[Value], fits: impl Fn(&Value) -> bool) -> Out<Option<(Value, String)>> {
    let key = call.b.state().tabs.get(&page.tab).and_then(|t| t.watch.clone()).ok_or("this needs the page to be watched from its start: call gpu with watch: true (it reloads the page)")?;
    let mut silent = None;
    for r in realms(call, page) {
        let mut all = vec![json!(key)];
        all.extend(args.iter().cloned());
        match call.main(&r.session, &r.world, &format!("async (key, ...a) => {{ const w = globalThis[key]; if (!w) return null; return ({func})(w, ...a); }}"), &all, Duration::from_secs(20)) {
            Ok(Ok(v)) if fits(&v) => return Ok(Some((v, r.site))),
            Ok(Err(e)) => return Err(format!("it failed in the page:\n{}", mark::page(&r.site, &mark::cut(&e, 600))).into()),
            Ok(_) => {}
            Err(e) => silent = Some(e),
        }
    }
    silent.map_or(Ok(None), |e| Err(no_answer(e).into()))
}

pub fn gpu(call: &Call) -> Out<Answer> {
    let page = call.page()?;
    let is_watched = call.b.state().tabs.get(&page.tab).is_some_and(|t| t.watch.is_some());
    if !call.args["watch"].is_null() {
        call.need(Scope::Debug)?;
        let on = call.flag("watch")?;
        if on && !is_watched {
            let key = new_key();
            let mut put = vec![];
            for s in page.frames.iter().map(|f| f.session.as_str()).collect::<std::collections::BTreeSet<_>>() {
                let r = call.b.cdp.call(s, "Page.addScriptToEvaluateOnNewDocument", json!({"source": gpu_script(&key)}))?;
                put.push((s.to_string(), r["identifier"].as_str().unwrap_or("").to_string()));
            }
            let loads = call.loads(&page.tab);
            if let Some(t) = call.b.state().tabs.get_mut(&page.tab) {
                (t.watch, t.watch_in) = (Some(key), put);
            }
            call.b.cdp.call(&page.session, "Page.reload", json!({}))?;
            call.b.wait_until(Duration::from_secs(10), call.gone, |st| st.tabs.get(&page.tab).is_none_or(|t| t.loads > loads).then_some(()));
            call.loaded(&page.tab);
            // Give the game a moment to ask for its device and build its first pipelines.
            for _ in 0..30 {
                let now = call.page()?;
                if let Ok(Some(_)) = watched(call, &now, "w => w.state()", &[], |v| v["devices"].as_u64() > Some(0) && v["pipelines"]["made"].as_u64() > Some(0)) {
                    break;
                }
                call.pause(100)?;
            }
        } else if !on && is_watched {
            let put = call.b.state().tabs.get_mut(&page.tab).map(|t| (t.watch.take(), std::mem::take(&mut t.watch_in)).1).unwrap_or_default();
            for (session, id) in put {
                let _ = call.b.cdp.call(&session, "Page.removeScriptToEvaluateOnNewDocument", json!({"identifier": id}));
            }
            return Ok("Watching has ended; the page is free of it after its next reload.".to_string().into());
        }
    }
    let page = call.page()?;
    let mut out = String::new();
    let mut silent = None;
    for r in realms(call, &page) {
        let devices = ask_living(call, &r, "GPUDevice", include_str!("js/devices.js")).unwrap_or_else(|e| {
            silent = Some(e);
            Value::Null
        });
        if devices.as_array().is_none_or(Vec::is_empty) {
            continue;
        }
        let mut v = json!({"runs_in": if r.worker { "worker" } else { "page" }, "devices": devices});
        let key = call.b.state().tabs.get(&page.tab).and_then(|t| t.watch.clone());
        let state = match key {
            Some(key) => call.main(&r.session, &r.world, "key => globalThis[key]?.state() ?? null", &[json!(key)], Duration::from_secs(10))?.unwrap_or_default(),
            None => Value::Null,
        };
        if state.is_null() {
            v["buffers"] = ask_living(call, &r, "GPUBuffer", include_str!("js/things.js"))?;
            v["textures"] = ask_living(call, &r, "GPUTexture", include_str!("js/things.js"))?;
            v["note"] =
                "Not watched: only objects the page still names are listed, not those that only a bind group uses. For memory in bytes, pipelines and their times call gpu with watch: true.".into();
        } else {
            v["followed_since_start"] = state;
        }
        out += &format!("{}\n", mark::page(&r.site, &mark::cut(&numbers(&v), 9000)));
    }
    if out.is_empty() {
        return Err(silent.map_or("no script in this tab has a WebGPU device".to_string(), no_answer).into());
    }
    Ok(out.trim_end().to_string().into())
}

pub fn gpu_frame(call: &Call) -> Out<Answer> {
    let page = call.page()?;
    let mut why = "no script in this tab uses WebGPU".to_string();
    for r in realms(call, &page) {
        let v = match call.main(&r.session, &r.world, include_str!("js/capture.js"), &[], Duration::from_secs(10)) {
            Ok(Ok(v)) => v,
            Ok(Err(e)) => {
                why = format!("it failed in the page:\n{}", mark::page(&r.site, &mark::cut(&e, 600)));
                continue;
            }
            Err(e) => {
                why = no_answer(e);
                continue;
            }
        };
        if v["queue"]["submits"].as_u64() > Some(0) {
            return Ok(mark::page(&r.site, &mark::cut(&numbers(&v), 12000)).into());
        }
        if !v.is_null() {
            why = if v["error"].is_string() { "the page drew no frame in 3 s".into() } else { "the page submitted nothing to WebGPU in this frame".into() };
        }
    }
    Err(why.into())
}

pub fn shader(call: &Call) -> Out<Answer> {
    let page = call.page()?;
    let what = call.str("do")?;
    if what == "list" {
        let (v, site) = watched(call, &page, "w => w.shaders()", &[], |v| v.as_array().is_some_and(|a| !a.is_empty()))?.ok_or("the page has made no shaders")?;
        return Ok(mark::page(&site, &mark::cut(&numbers(&v), 9000)).into());
    }
    let id = call.str("shader")?;
    let (code, site) = watched(call, &page, "(w, id) => w.code(id)", &[json!(id)], Value::is_string)?.ok_or(format!("there is no shader {}; do: list shows them", mark::line(id, 20)))?;
    match what {
        "read" => Ok(mark::page(&site, &mark::cut(code.as_str().unwrap_or(""), 30000)).into()),
        "undo" => match watched(call, &page, "(w, id) => w.undo(id)", &[json!(id)], Value::is_object)? {
            Some((v, _)) if v["ok"] == true => Ok(format!("{id} is the page's own shader again.").into()),
            _ => Err(format!("{id} is not replaced").into()),
        },
        _ => {
            let new = call.str("code")?;
            let frame = page.frames.iter().find(|f| f.site() == site).unwrap_or(&page.frames[0]);
            call.may_send(frame, "put a shader into")?;
            // Only the realm that has this shader may answer.
            let (v, site) = watched(call, &page, "async (w, id, code) => w.code(id) === null ? null : w.replace(id, code)", &[json!(id), json!(new)], Value::is_object)?.ok_or("the shader is gone")?;
            let text = format!(
                "{}\n{}",
                if v["ok"] == true { format!("{id} is replaced; do: undo brings the old one back.") } else { format!("{id} was not replaced.") },
                mark::page(&site, &mark::cut(&numbers(&v), 6000))
            );
            if v["ok"] == true { Ok(text.into()) } else { Err(text.into()) }
        }
    }
}

// ---- input ----

fn list<T>(call: &Call, k: &str, max: usize, f: impl Fn(&Value) -> Option<T>) -> Res<Vec<T>> {
    match &call.args[k] {
        Value::Null => Ok(vec![]),
        Value::Array(a) if a.len() <= max => a.iter().map(|v| f(v).ok_or(format!("{k} has a value that does not fit"))).collect(),
        _ => Err(format!("{k} must be a list of at most {max}")),
    }
}

pub fn game_input(call: &Call) -> Out<Answer> {
    let page = call.page()?;
    let ms = call.num("ms", 0.0, 20.0, 10000.0)? as u64;
    let held = names(call, "keys")?.iter().map(|k| keys::parse(k, false)).collect::<Res<Vec<_>>>()?;
    let (lx, ly) = (call.num("look_x", 0.0, -1e5, 1e5)?, call.num("look_y", 0.0, -1e5, 1e5)?);
    let look = !call.args["look_x"].is_null() || !call.args["look_y"].is_null();
    let button = call.opt("button")?;
    let axes = list(call, "axes", 4, |v| v.as_f64().filter(|x| x.abs() <= 1.0))?;
    let pad = list(call, "pad_buttons", 17, |v| v.as_u64().filter(|x| *x < 17))?;
    let use_pad = !axes.is_empty() || !pad.is_empty();
    if ms == 0 || (held.is_empty() && !look && button.is_none() && !use_pad) {
        return Err("give ms and at least one of keys, look_x, look_y, button, axes, pad_buttons".into());
    }
    let canvas = largest_canvas(call, &page);
    let frame: Frame = canvas.as_ref().map_or(page.frames[0].clone(), |c| c.frame.clone());
    let size = call.own(&page.frames[0], "() => [innerWidth, innerHeight]", &[])?;
    let (w, h) = (size[0].as_f64().unwrap_or(0.0), size[1].as_f64().unwrap_or(0.0));
    let area = canvas.map_or([0.0, 0.0, w, h], |c| c.shown);
    // The part of the canvas in view, less a border.
    let (l, t, r, u) = (area[0].max(0.0) + 8.0, area[1].max(0.0) + 8.0, (area[0] + area[2]).min(w) - 8.0, (area[1] + area[3]).min(h) - 8.0);
    if r <= l || u <= t {
        return Err("the game's canvas is not in view: scroll to it".into());
    }
    let (cx, cy) = (((l + r) / 2.0).round(), ((t + u) / 2.0).round());
    if !held.is_empty() {
        call.may_send(&frame, "press keys on")?;
    }

    let world = call.b.state().sessions.get(&frame.session).and_then(|s| s.worlds.get(&frame.id).cloned()).ok_or("the page is not ready yet")?;
    let mut key = String::new();
    let stand_in = |func: &str, args: &[Value], key: &str| -> Res<Value> {
        let mut all = vec![json!(key)];
        all.extend(args.iter().cloned());
        call.main(&frame.session, &world, func, &all, Duration::from_secs(5))?.map_err(|_| "the page does not let the mouse or gamepad stand-in work".to_string())
    };
    let mut locked = false;
    if look || use_pad {
        key = call.b.state().tabs.get_mut(&page.tab).map(|t| t.input_key.get_or_insert_with(new_key).clone()).ok_or("the tab was closed")?;
        locked = stand_in(include_str!("js/input.js"), &[], &key)?["locked"] == true;
    }
    let mut clicked = false;
    if (look && !locked) || (!held.is_empty() && call.focused(&page)?.id != frame.id) {
        call.mouse_at(&page, Some(&frame), "mouseMoved", cx, cy, json!({}))?;
        call.mouse_at(&page, Some(&frame), "mousePressed", cx, cy, json!({"button": "left", "clickCount": 1}))?;
        call.mouse_at(&page, Some(&frame), "mouseReleased", cx, cy, json!({"button": "left", "clickCount": 1}))?;
        call.pause(80)?;
        clicked = true;
        if look {
            locked = stand_in("key => globalThis[key].state()", &[], &key)?["locked"] == true;
        }
    }
    if !held.is_empty() {
        // Read the frames again: the document that was asked about must still be the one that gets the keys.
        let now = call.focused(&call.page()?)?;
        if now.id != frame.id || now.loader != frame.loader {
            return Err("the game does not take the focus, or the page replaced it, so no key was pressed".into());
        }
    }

    let at = call.b.state().tabs.get(&page.tab).map_or((cx, cy), |t| t.mouse);
    let mut pos = if at.0 >= l && at.0 <= r && at.1 >= t && at.1 <= u { at } else { (cx, cy) };
    let buttons = match button {
        Some("right") => 2,
        Some("middle") => 4,
        Some(_) => 1,
        None => 0,
    };
    let mut modifiers = 0;
    let mut work = || -> Res<(f64, f64)> {
        // Where the page's mouse coordinates begin on its screen; needed to know which event it has got.
        let mut screen = (0.0, 0.0);
        if look {
            let n = stand_in("(key, on) => globalThis[key].skip(on)", &[json!(true)], &key)?;
            call.mouse_at(&page, Some(&frame), "mouseMoved", pos.0, pos.1, json!({}))?;
            let p = stand_in("(key, n) => globalThis[key].next(n)", &[n], &key)?;
            screen = (p[0].as_f64().unwrap_or(0.0) - pos.0, p[1].as_f64().unwrap_or(0.0) - pos.1);
            stand_in("(key, on) => globalThis[key].skip(on)", &[json!(false)], &key)?;
        } else if button.is_some() {
            call.mouse_at(&page, Some(&frame), "mouseMoved", pos.0, pos.1, json!({}))?;
        }
        let got = |p: (f64, f64)| stand_in("(key, x, y) => globalThis[key].at(x, y)", &[json!(p.0 + screen.0), json!(p.1 + screen.1)], &key);
        if use_pad {
            let mut b = vec![0.0; 17];
            pad.iter().for_each(|&i| b[i as usize] = 1.0);
            stand_in("(key, a, b) => globalThis[key].pad(a, b)", &[json!(axes), json!(b)], &key)?;
        }
        for k in &held {
            modifiers |= k.modifier();
            call.key(&page, &frame, k.event(true, modifiers))?;
        }
        if let Some(b) = button {
            call.mouse_at(&page, Some(&frame), "mousePressed", pos.0, pos.1, json!({"button": b, "buttons": buttons, "clickCount": 1}))?;
        }
        let (begin, mut done) = (std::time::Instant::now(), (0.0, 0.0));
        while look && done != (lx.round(), ly.round()) {
            let part = (begin.elapsed().as_secs_f64() * 1000.0 / ms as f64).min(1.0);
            let (mut dx, mut dy) = ((lx * part).round() - done.0, (ly * part).round() - done.1);
            if (dx, dy) == (0.0, 0.0) {
                call.pause(4)?;
                continue;
            }
            dx = dx.clamp(-(r - l) / 2.0, (r - l) / 2.0).trunc();
            dy = dy.clamp(-(u - t) / 2.0, (u - t) / 2.0).trunc();
            let next = (pos.0 + dx, pos.1 + dy);
            if next.0 < l || next.0 > r || next.1 < t || next.1 > u {
                // At the edge: put the mouse back to where there is room, without the page seeing it. The page may get events
                // late (a frame in another process does), so wait for the last one before, and for this one after.
                got(pos)?;
                pos = (
                    if dx > 0.0 {
                        l.ceil()
                    } else if dx < 0.0 {
                        r.floor()
                    } else {
                        pos.0
                    },
                    if dy > 0.0 {
                        t.ceil()
                    } else if dy < 0.0 {
                        u.floor()
                    } else {
                        pos.1
                    },
                );
                stand_in("(key, on) => globalThis[key].skip(on)", &[json!(true)], &key)?;
                call.mouse_at(&page, Some(&frame), "mouseMoved", pos.0, pos.1, json!({"buttons": buttons}))?;
                got(pos)?;
                stand_in("(key, on) => globalThis[key].skip(on)", &[json!(false)], &key)?;
                continue;
            }
            pos = next;
            call.mouse_at(&page, Some(&frame), "mouseMoved", pos.0, pos.1, json!({"buttons": buttons}))?;
            done = (done.0 + dx, done.1 + dy);
        }
        if look {
            got(pos)?;
        }
        call.pause((ms as f64 - begin.elapsed().as_secs_f64() * 1000.0).max(0.0) as u64)?;
        Ok(done)
    };
    let r = work();
    // Everything is let go, whatever happened.
    if let Some(b) = button {
        call.b.cdp.send(&page.session, "Input.dispatchMouseEvent", json!({"type": "mouseReleased", "x": pos.0, "y": pos.1, "button": b, "clickCount": 1}));
    }
    for k in held.iter().rev() {
        modifiers &= !k.modifier();
        call.b.cdp.send(&page.session, "Input.dispatchKeyEvent", k.event(false, modifiers));
    }
    if use_pad {
        let _ = stand_in("key => globalThis[key].pad([], [])", &[], &key);
    }
    let done = r?;
    let mut said = vec![];
    if !held.is_empty() {
        said.push(format!("held {}", held.iter().map(|k| k.code.as_str()).collect::<Vec<_>>().join("+")));
    }
    if look {
        said.push(format!("moved the mouse by {},{}{}", done.0, done.1, if locked { " with the pointer locked" } else { "; the game did not lock the pointer" }));
    }
    if button.is_some() {
        said.push("held the mouse button".into());
    }
    if use_pad {
        said.push("held the gamepad".into());
    }
    Ok(format!("For {ms} ms: {}. All released.{}", said.join(", "), if clicked { " The canvas was clicked first." } else { "" }).into())
}
