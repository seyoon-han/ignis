//! Frame times and where the time went, from a browser trace. The trace is reduced while it arrives:
//! only the few numbers needed are kept, and nothing about other tabs leaves this file.

use serde_json::{Value, json};
use std::collections::HashMap;

pub const CATEGORIES: [&str; 4] = ["devtools.timeline", "disabled-by-default-devtools.timeline", "disabled-by-default-devtools.timeline.frame", "__metadata"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum What {
    Script,
    Collect,
    Compile,
    Style,
    Paint,
    Task,
}

const WHATS: [(What, &str); 6] =
    [(What::Script, "script"), (What::Collect, "garbage_collection"), (What::Compile, "compile"), (What::Style, "style_and_layout"), (What::Paint, "paint_and_commit"), (What::Task, "other_tasks")];

struct Span {
    thread: (i64, i64),
    at: f64,
    len: f64,
    what: What,
}

#[derive(Default)]
pub struct Collector {
    pub complete: bool,
    pub lost: bool,
    spans: Vec<Span>,
    callbacks: Vec<((i64, i64), String, f64)>, // thread, frame id, time
    gpu: Vec<(i64, f64, f64)>,                 // renderer process, time, length
    begins: Vec<((i64, i64), f64)>,
    shown: Vec<(i64, &'static str, f64)>, // process, how a picture ended, time
    workers: Vec<(i64, i64)>,
}

/// All times in microseconds, as in the trace.
impl Collector {
    pub fn add(&mut self, e: &Value) {
        let num = |k: &str| e[k].as_f64().unwrap_or(0.0);
        let thread = (e["pid"].as_i64().unwrap_or(0), e["tid"].as_i64().unwrap_or(0));
        let name = e["name"].as_str().unwrap_or("");
        match e["ph"].as_str().unwrap_or("") {
            "X" => {
                if name == "GPUTask" {
                    self.gpu.push((e["args"]["data"]["renderer_pid"].as_i64().unwrap_or(0), num("ts"), num("dur")));
                    return;
                }
                if name == "FireAnimationFrame" {
                    self.callbacks.push((thread, e["args"]["data"]["frame"].as_str().unwrap_or("").into(), num("ts")));
                }
                let what = match name {
                    "FunctionCall" | "FireAnimationFrame" | "TimerFire" | "EvaluateScript" | "EventDispatch" | "RunMicrotasks" | "v8.callFunction" | "FireIdleCallback" | "v8.run" => What::Script,
                    "MinorGC" | "MajorGC" | "BlinkGC.AtomicPhase" | "V8.GCScavenger" | "V8.GCFinalizeMC" => What::Collect,
                    "v8.compile" | "v8.compileModule" | "V8.CompileCode" => What::Compile,
                    "UpdateLayoutTree" | "Layout" | "HitTest" | "IntersectionObserverController::computeIntersections" => What::Style,
                    "PrePaint" | "Paint" | "Layerize" | "Commit" | "RasterTask" | "ImageDecodeTask" => What::Paint,
                    "RunTask" => What::Task,
                    _ => return,
                };
                self.spans.push(Span { thread, at: num("ts"), len: num("dur"), what });
            }
            "I" if name == "BeginFrame" => self.begins.push((thread, num("ts"))),
            "b" if name == "PipelineReporter" => {
                let how = match e["args"]["frame_reporter"]["state"].as_str().unwrap_or("") {
                    "STATE_PRESENTED_ALL" => "shown",
                    "STATE_PRESENTED_PARTIAL" => "shown_without_newest_script_result",
                    "STATE_DROPPED" => "dropped",
                    _ => return,
                };
                self.shown.push((thread.0, how, num("ts")));
            }
            "M" if name == "thread_name" && e["args"]["name"].as_str().unwrap_or("").contains("DedicatedWorker") => self.workers.push(thread),
            _ => {}
        }
    }

    /// The report for the page that owns `frames`. `worker_ticks` are frame callback times (ms) from a worker that draws, if one does.
    /// Only the last `ms` of the recording count.
    pub fn report(mut self, frames: &[String], worker_ticks: Option<Vec<f64>>, ms: f64) -> Result<Value, String> {
        let mut count: HashMap<(i64, i64), u32> = HashMap::new();
        self.callbacks.iter().filter(|c| frames.contains(&c.1)).for_each(|c| *count.entry(c.0).or_default() += 1);
        let page = count.into_iter().max_by_key(|x| x.1).map(|x| x.0);
        let (thread, from) = match (&worker_ticks, page) {
            (Some(w), _) if w.len() > 2 => {
                // The trace has no frame callbacks of workers: take the page's process, and its busiest worker thread.
                let mut load: HashMap<(i64, i64), f64> = HashMap::new();
                for x in self.spans.iter().filter(|x| self.workers.contains(&x.thread) && page.is_none_or(|p| p.0 == x.thread.0)) {
                    *load.entry(x.thread).or_default() += x.len;
                }
                (load.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0), "a worker of the page")
            }
            (_, Some(t)) => (Some(t), "the page's main thread"),
            _ => return Err("the page asked for no animation frames in this time: it is standing still, hidden, or has no game".into()),
        };
        self.keep_last(thread, ms * 1000.0);
        let ticks: Vec<f64> = match worker_ticks {
            Some(w) if w.len() > 2 => w.into_iter().map(|t| t * 1000.0).collect(),
            _ => self.callbacks.iter().filter(|c| Some(c.0) == thread && frames.contains(&c.1)).map(|c| c.2).collect(),
        };
        let mut ticks: Vec<f64> = ticks;
        ticks.sort_by(f64::total_cmp);
        ticks.dedup_by(|a, b| *a - *b < 200.0); // several callbacks of one frame
        if ticks.len() < 3 {
            return Err(format!("only {} frames in this time: measure longer", ticks.len()));
        }
        let gaps: Vec<f64> = ticks.windows(2).map(|w| w[1] - w[0]).collect();
        let mut sorted = gaps.clone();
        sorted.sort_by(f64::total_cmp);
        let at = |q: f64| sorted[((sorted.len() as f64 * q).ceil() as usize).clamp(1, sorted.len()) - 1];
        let screen = self.screen(page.map(|t| t.0)).unwrap_or(1e6 / 60.0);
        let late: Vec<usize> = (0..gaps.len()).filter(|&i| gaps[i] > screen * 1.5).collect();
        let ms = |x: f64| (x / 10.0).round() / 100.0 + 0.0; // + 0.0: no "-0.0"

        let mut out = json!({
            "frames": gaps.len(), "drawn_by": from, "screen_ms": ms(screen),
            "frame_ms": {"median": ms(at(0.5)), "p95": ms(at(0.95)), "p99": ms(at(0.99)), "longest": ms(*sorted.last().unwrap())},
            "late_frames": late.len(), "late_means_over_ms": ms(screen * 1.5),
        });
        let mut pictures: HashMap<&str, u32> = HashMap::new();
        self.shown.iter().filter(|x| page.is_some_and(|t| t.0 == x.0)).for_each(|x| *pictures.entry(x.1).or_default() += 1);
        if !pictures.is_empty() {
            out["pictures"] = json!(pictures);
        }
        // Worker ticks run on the page's clock, not the trace's: there only totals per frame are possible.
        let same_clock = from != "a worker of the page";
        if let Some(t) = thread {
            let own = self.own_time(t);
            let gpu: Vec<(f64, f64)> = self.gpu.iter().filter(|g| g.0 == t.0).map(|g| (g.1, g.2)).collect();
            let within = |list: &[(f64, f64)], a: f64, b: f64| -> f64 { list.iter().map(|&(s, l)| ((s + l).min(b) - s.max(a)).max(0.0)).sum() };
            let sum = |ranges: &[(f64, f64)]| -> Value {
                let n = ranges.len().max(1) as f64;
                let mut part = serde_json::Map::new();
                let mut busy = 0.0;
                for (what, name) in WHATS {
                    let list: Vec<(f64, f64)> = own.iter().filter(|x| x.2 == what).map(|x| (x.0, x.1)).collect();
                    let total: f64 = ranges.iter().map(|r| within(&list, r.0, r.1)).sum();
                    busy += total;
                    part.insert(name.into(), json!(ms(total / n)));
                }
                let long: f64 = ranges.iter().map(|r| r.1 - r.0).sum();
                part.insert("idle_or_waiting".into(), json!(ms((long - busy).max(0.0) / n)));
                json!({"thread_ms": part, "graphics_process_ms": ms(ranges.iter().map(|r| within(&gpu, r.0, r.1)).sum::<f64>() / n)})
            };
            if same_clock {
                let all: Vec<_> = ticks.windows(2).map(|w| (w[0], w[1])).collect();
                out["average_frame"] = sum(&all);
                if !late.is_empty() {
                    let slow: Vec<_> = late.iter().map(|&i| all[i]).collect();
                    out["average_late_frame"] = sum(&slow);
                }
            } else {
                let (a, b) = own.iter().fold((f64::MAX, 0f64), |r, x| (r.0.min(x.0), r.1.max(x.0 + x.1)));
                let step = (b - a) / gaps.len() as f64;
                out["average_frame"] = sum(&(0..gaps.len()).map(|i| (a + step * i as f64, a + step * (i + 1) as f64)).collect::<Vec<_>>());
            }
        }
        if self.lost {
            out["warning"] = "the recorder lost events: measure a shorter time".into();
        }
        Ok(out)
    }

    /// A busy computer answers late that the recording has begun or ended: it can hold 12 s when 2 s were asked for.
    /// The end is the last event of the thread that draws: the browser itself may record on after the page has stopped.
    fn keep_last(&mut self, thread: Option<(i64, i64)>, long: f64) {
        let from = self.spans.iter().filter(|x| Some(x.thread) == thread).map(|x| x.at).fold(0.0, f64::max) - long;
        self.callbacks.retain(|c| c.2 >= from);
        self.gpu.retain(|g| g.1 >= from);
        self.begins.retain(|b| b.1 >= from);
        self.shown.retain(|x| x.2 >= from);
        self.spans.retain_mut(|x| {
            let end = x.at + x.len;
            x.at = x.at.max(from);
            x.len = end - x.at;
            x.len >= 0.0
        });
    }

    /// Time between two frames the compositor starts, for the process.
    fn screen(&mut self, pid: Option<i64>) -> Option<f64> {
        let mut by: HashMap<(i64, i64), Vec<f64>> = HashMap::new();
        for (t, at) in self.begins.drain(..).filter(|(t, _)| Some(t.0) == pid) {
            by.entry(t).or_default().push(at);
        }
        let mut v = by.into_values().max_by_key(Vec::len)?;
        v.sort_by(f64::total_cmp);
        let mut gaps: Vec<f64> = v.windows(2).map(|w| w[1] - w[0]).filter(|g| *g > 1000.0).collect();
        gaps.sort_by(f64::total_cmp);
        gaps.get(gaps.len() / 2).copied()
    }

    /// Pieces of time on one thread that belong to the innermost event: (start, length, what).
    fn own_time(&self, thread: (i64, i64)) -> Vec<(f64, f64, What)> {
        let mut list: Vec<&Span> = self.spans.iter().filter(|x| x.thread == thread).collect();
        list.sort_by(|a, b| a.at.total_cmp(&b.at).then(b.len.total_cmp(&a.len)));
        let mut out = vec![];
        let mut open: Vec<(f64, What)> = vec![]; // end, what
        let mut now = 0.0;
        let mut to = |upto: f64, now: &mut f64, what: What| {
            if upto > *now {
                out.push((*now, upto - *now, what));
                *now = upto;
            }
        };
        for x in list {
            while let Some(&(end, what)) = open.last().filter(|o| o.0 <= x.at) {
                to(end, &mut now, what);
                open.pop();
            }
            if let Some(&(_, what)) = open.last() {
                to(x.at, &mut now, what);
            }
            now = now.max(x.at);
            let end = open.last().map_or(x.at + x.len, |o| o.0.min(x.at + x.len));
            open.push((end, x.what));
        }
        while let Some((end, what)) = open.pop() {
            to(end, &mut now, what);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn x(name: &str, ts: f64, dur: f64) -> Value {
        json!({"ph": "X", "name": name, "pid": 1, "tid": 2, "ts": ts, "dur": dur, "args": {"data": {"frame": "F", "renderer_pid": 1}}})
    }
    #[test]
    fn numbers() {
        let mut c = Collector::default();
        // What was recorded before the time that was asked for: 100 frames of 50 ms. It must not count.
        for i in 0..100 {
            c.add(&x("RunTask", i as f64 * 50000.0, 45000.0));
            c.add(&x("FireAnimationFrame", i as f64 * 50000.0, 45000.0));
            c.add(&x("GPUTask", i as f64 * 50000.0, 45000.0));
        }
        // 10 frames of 10 ms, one of 30 ms: each with a 4 ms task, in it 3 ms of script, in that 1 ms of collection.
        let mut t = 5e6 + 1000.0;
        for i in 0..12 {
            c.add(&x("RunTask", t, 4000.0));
            c.add(&x("FireAnimationFrame", t + 500.0, 3000.0));
            c.add(&x("MinorGC", t + 1000.0, 1000.0));
            c.add(&x("GPUTask", t + 5000.0, 2000.0));
            c.add(&json!({"ph": "I", "name": "BeginFrame", "pid": 1, "tid": 9, "ts": t}));
            t += if i == 5 { 30000.0 } else { 10000.0 };
        }
        c.add(&json!({"ph": "X", "name": "RunTask", "pid": 8, "tid": 8, "ts": t + 3e6, "dur": 10.0})); // the browser records on for 3 s
        c.add(&json!({"ph": "X", "name": "FireAnimationFrame", "pid": 7, "tid": 7, "ts": 1.0, "dur": 9e9, "args": {"data": {"frame": "other tab"}}}));
        let r = c.report(&["F".into()], None, 131.0).unwrap();
        assert_eq!((r["frames"].as_i64(), r["late_frames"].as_i64()), (Some(11), Some(1)));
        assert_eq!(r["frame_ms"], json!({"median": 10.0, "p95": 30.0, "p99": 30.0, "longest": 30.0}));
        assert_eq!(r["average_frame"]["thread_ms"]["script"], json!(2.0));
        assert_eq!(r["average_frame"]["thread_ms"]["garbage_collection"], json!(1.0));
        assert_eq!(r["average_frame"]["thread_ms"]["other_tasks"], json!(1.0));
        assert_eq!(r["average_late_frame"]["thread_ms"]["idle_or_waiting"], json!(26.0));
        assert_eq!(r["average_frame"]["graphics_process_ms"], json!(2.0));

        // The same for a worker that draws: 20 frames of 10 ms with 4 ms of script, after 5 s that do not count.
        let mut c = Collector::default();
        c.add(&json!({"ph": "M", "name": "thread_name", "pid": 1, "tid": 2, "args": {"name": "DedicatedWorker thread"}}));
        for i in 0..520 {
            c.add(&x("FunctionCall", i as f64 * 10000.0, 4000.0));
        }
        c.add(&json!({"ph": "X", "name": "RunTask", "pid": 8, "tid": 8, "ts": 9e6, "dur": 10.0}));
        let r = c.report(&["F".into()], Some((0..21).map(|i| i as f64 * 10.0).collect()), 200.0).unwrap();
        assert_eq!((r["frames"].as_i64(), r["drawn_by"].as_str()), (Some(20), Some("a worker of the page")));
        assert_eq!(r["average_frame"]["thread_ms"]["script"], json!(4.2)); // 21 pieces in 20 frames
        assert!(Collector::default().report(&["F".into()], None, 2000.0).is_err());
    }
}
