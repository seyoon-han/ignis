//! Streamable HTTP on 127.0.0.1. Every request must name the right host, come from no web page, and carry an agent's token.

use crate::config::{Agent, random};
use crate::mcp::{Era, Fault, LEGACY, MODERN, Server, Wire, fault, lock, meta_version, valid_id};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_HEAD: usize = 32 << 10;
const MAX_BODY: usize = 8 << 20;
/// Connections that have not yet shown a token. A local program can open them for free, so they are few and they get seconds: when all
/// places are taken, a newcomer pushes out the oldest one that has had a second (an agent's own head takes milliseconds), and if
/// there is none, is told to try again. A program that connects faster than this can still make newcomers wait: only a socket that
/// belongs to one user (a Unix socket, a named pipe) would stop that.
const MAX_ANON: usize = 32;
const GRACE: Duration = Duration::from_secs(1);
/// Connections one agent may hold at the same time (a stream of subscriptions/listen holds one for as long as it is open).
const MAX_PER_AGENT: usize = 16;
const HEAD_TIME: Duration = Duration::from_secs(10);
const BODY_TIME: Duration = Duration::from_secs(60);
const IDLE_TIME: Duration = Duration::from_secs(120);

/// Who holds a connection.
#[derive(Default)]
struct Holders {
    anon: Mutex<std::collections::VecDeque<(u64, TcpStream, Instant)>>,
    agents: Mutex<HashMap<String, usize>>,
    next: AtomicUsize,
}

struct Session {
    agent: String,
    era: Era,
    used: Instant,
}
type Sessions = Mutex<HashMap<String, Session>>;

struct Request {
    method: String,
    path: String,
    heads: HashMap<String, String>,
    body: Vec<u8>,
}

pub fn serve(server: Arc<Server>, port: u16) -> Result<(), String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| format!("cannot listen on 127.0.0.1:{port}: {e}"))?;
    eprintln!("ignis-mcp listens on http://127.0.0.1:{port}/mcp");
    let sessions: Arc<Sessions> = Arc::default();
    let holders: Arc<Holders> = Arc::default();
    for stream in listener.incoming().flatten() {
        let id = holders.next.fetch_add(1, Ordering::Relaxed) as u64;
        {
            let Ok(mine) = stream.try_clone() else { continue };
            let mut anon = lock(&holders.anon);
            if anon.len() >= MAX_ANON {
                if anon.front().is_some_and(|(_, _, since)| since.elapsed() > GRACE) {
                    if let Some((_, old, _)) = anon.pop_front() {
                        let _ = old.shutdown(std::net::Shutdown::Both);
                    }
                } else {
                    drop(anon);
                    // Not read away like elsewhere: this is the thread that accepts, and it must not wait for anybody.
                    let _ = respond(&stream, 503, "Connection: close\r\nRetry-After: 1\r\n", &json!({"error": "too many connections without a token"}));
                    let _ = stream.shutdown(std::net::Shutdown::Write);
                    continue;
                }
            }
            anon.push_back((id, mine, Instant::now()));
        }
        let (server, sessions, holders) = (server.clone(), sessions.clone(), holders.clone());
        std::thread::spawn(move || {
            let _ = stream.set_nodelay(true);
            let mut rest = Vec::new();
            let mut agent: Option<String> = None; // the agent of this connection, once it has shown its token
            loop {
                let idle = if agent.is_some() { IDLE_TIME } else { HEAD_TIME };
                let Some(head) = read_head(&stream, &mut rest, idle) else { break };
                let mut request = match head {
                    Ok(r) => r,
                    Err(status) => {
                        let _ = respond(&stream, status, "Connection: close\r\n", &json!({"error": "bad request"}));
                        linger(&stream);
                        break;
                    }
                };
                // Host, Origin and token are judged on the head alone: nobody without a token gets a body read, or an answer that costs.
                let who = match check(&server, port, &request.heads) {
                    Ok(a) => a,
                    Err((status, heads, why)) => {
                        let _ = respond(&stream, status, &format!("{heads}Connection: close\r\n"), &json!({"jsonrpc": "2.0", "error": {"code": -32600, "message": why}}));
                        linger(&stream);
                        break;
                    }
                };
                // A connection counts for the agent that uses it now (a client library may share one connection between agents).
                if agent.as_ref() != Some(&who.name) {
                    let mut all = lock(&holders.agents);
                    if all.get(&who.name).copied().unwrap_or(0) >= MAX_PER_AGENT {
                        let _ = respond(&stream, 503, "Connection: close\r\n", &json!({"error": "too many connections of this agent"}));
                        linger(&stream);
                        break;
                    }
                    *all.entry(who.name.clone()).or_default() += 1;
                    if let Some(n) = agent.as_ref().and_then(|old| all.get_mut(old)) {
                        *n -= 1;
                    }
                    lock(&holders.anon).retain(|(i, _, _)| *i != id);
                    agent = Some(who.name.clone());
                }
                if !read_body(&stream, &mut rest, &mut request) {
                    break;
                }
                if !handle(&server, &sessions, &stream, request, &who) {
                    break;
                }
            }
            match agent {
                Some(name) => {
                    if let Some(n) = lock(&holders.agents).get_mut(&name) {
                        *n -= 1;
                    }
                }
                None => lock(&holders.anon).retain(|(i, _, _)| *i != id),
            }
        });
    }
    Ok(())
}

/// Closes after an answer without a reset: what the client has already sent is read away first (a little of it), or the client may
/// lose the answer, and see a broken connection where there is a 401.
fn linger(mut stream: &TcpStream) {
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
    let (mut sink, mut n) = ([0u8; 8192], 0usize);
    while n < (256 << 10) {
        match stream.read(&mut sink) {
            Ok(k) if k > 0 => n += k,
            _ => break,
        }
    }
}

/// The head of one request, strictly: no chunks, no header twice that matters. None: the client has gone or took too long.
/// Waiting for the first byte may take `idle`; the rest of the head must come within HEAD_TIME, however slowly it is sent.
fn read_head(mut stream: &TcpStream, rest: &mut Vec<u8>, idle: Duration) -> Option<Result<Request, u16>> {
    let mut buf = [0u8; 16 << 10];
    let mut deadline = Instant::now() + idle;
    let (mut request, head_len) = loop {
        let mut heads = [httparse::EMPTY_HEADER; 64];
        let mut parsed = httparse::Request::new(&mut heads);
        match parsed.parse(rest) {
            Err(_) => return Some(Err(400)),
            Ok(httparse::Status::Complete(n)) => {
                let mut map = HashMap::new();
                for h in parsed.headers.iter() {
                    let name = h.name.to_ascii_lowercase();
                    let Ok(value) = std::str::from_utf8(h.value) else { return Some(Err(400)) };
                    if map.insert(name.clone(), value.trim().to_string()).is_some()
                        && matches!(name.as_str(), "host" | "origin" | "authorization" | "content-length" | "transfer-encoding" | "mcp-method" | "mcp-name" | "mcp-protocol-version" | "mcp-session-id")
                    {
                        return Some(Err(400));
                    }
                }
                break (Request { method: parsed.method?.into(), path: parsed.path?.into(), heads: map, body: vec![] }, n);
            }
            Ok(httparse::Status::Partial) if rest.len() > MAX_HEAD => return Some(Err(431)),
            Ok(httparse::Status::Partial) => {
                let left = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
                stream.set_read_timeout(Some(left)).ok()?;
                match stream.read(&mut buf) {
                    Ok(n) if n > 0 => {
                        if rest.is_empty() {
                            deadline = deadline.min(Instant::now() + HEAD_TIME); // the first byte has come: the rest of the head, now
                        }
                        rest.extend_from_slice(&buf[..n]);
                    }
                    _ => return None,
                }
            }
        }
    };
    rest.drain(..head_len);
    if request.heads.contains_key("transfer-encoding") {
        return Some(Err(411));
    }
    let len = match request.heads.get("content-length").map(|v| if v.bytes().all(|b| b.is_ascii_digit()) { v.parse().ok() } else { None }) {
        None => 0,
        Some(Some(n)) => n,
        Some(None) => return Some(Err(400)),
    };
    if len > MAX_BODY {
        return Some(Err(413));
    }
    request.body = Vec::with_capacity(0);
    request.heads.insert("\0length".into(), len.to_string()); // for read_body
    Some(Ok(request))
}

/// The body of a request whose head has been accepted. false: the client has gone or took too long.
fn read_body(mut stream: &TcpStream, rest: &mut Vec<u8>, request: &mut Request) -> bool {
    let len: usize = request.heads.get("\0length").and_then(|n| n.parse().ok()).unwrap_or(0);
    if request.heads.get("expect").is_some_and(|e| e.eq_ignore_ascii_case("100-continue")) && stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").is_err() {
        return false;
    }
    let deadline = Instant::now() + BODY_TIME;
    let mut buf = [0u8; 16 << 10];
    while rest.len() < len {
        let Some(left) = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) else { return false };
        if stream.set_read_timeout(Some(left)).is_err() {
            return false;
        }
        match stream.read(&mut buf) {
            Ok(n) if n > 0 => rest.extend_from_slice(&buf[..n]),
            _ => return false,
        }
    }
    request.body = rest.drain(..len).collect();
    true
}

fn respond(mut stream: &TcpStream, status: u16, heads: &str, body: &Value) -> bool {
    let word = match status {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    let body = if body.is_null() { vec![] } else { serde_json::to_vec(body).unwrap_or_default() };
    let kind = if body.is_empty() { "" } else { "Content-Type: application/json\r\n" };
    let mut out = format!("HTTP/1.1 {status} {word}\r\n{kind}{heads}Content-Length: {}\r\nCache-Control: no-store\r\n\r\n", body.len()).into_bytes();
    out.extend(body);
    stream.write_all(&out).is_ok()
}

/// The answer to one POST: plain JSON, or a stream from the moment something else must be sent first.
struct Post<'a> {
    stream: &'a TcpStream,
    streaming: Mutex<bool>,
}
impl Wire for Post<'_> {
    fn send(&self, msg: &Value) -> bool {
        let mut out = String::new();
        let mut on = lock(&self.streaming);
        if !*on {
            out += "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nX-Accel-Buffering: no\r\nConnection: close\r\n\r\n";
            *on = true;
        }
        out += &format!("event: message\ndata: {msg}\n\n");
        let mut s = self.stream;
        s.write_all(out.as_bytes()).is_ok()
    }
    fn keep(&self) {
        let mut s = self.stream;
        let _ = s.write_all(b":\n\n");
    }
    fn gone(&self) -> bool {
        let _ = self.stream.set_read_timeout(Some(Duration::from_millis(1)));
        matches!(self.stream.peek(&mut [0u8]), Ok(0))
    }
}

/// Is this request from a program that may use the server? Judged on the head alone. Err: status, extra heads, reason.
fn check(server: &Server, port: u16, heads: &HashMap<String, String>) -> Result<Arc<Agent>, (u16, &'static str, &'static str)> {
    // A web page that points its own name at 127.0.0.1 still sends its own name here, and its Origin.
    let host = heads.get("host").map_or("", String::as_str);
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return Err((403, "", "wrong Host"));
    }
    if heads.contains_key("origin") {
        return Err((403, "", "requests from web pages are not accepted (Origin)"));
    }
    let token = heads.get("authorization").and_then(|a| a.split_once(' ')).filter(|a| a.0.eq_ignore_ascii_case("bearer")).map_or("", |a| a.1.trim());
    server.agent_for(token).ok_or((401, "WWW-Authenticate: Bearer realm=\"ignis-mcp\"\r\n", "a token is needed: ignis-mcp agent add NAME makes one"))
}

/// Handles one request of an agent; false: close the connection.
fn handle(server: &Server, sessions: &Sessions, stream: &TcpStream, r: Request, agent: &Agent) -> bool {
    let head = |k: &str| r.heads.get(k).map(String::as_str);
    let refuse = |status: u16, heads: &str, why: &str| respond(stream, status, heads, &json!({"jsonrpc": "2.0", "error": {"code": -32600, "message": why}}));
    if r.path.split('?').next() != Some("/mcp") {
        return refuse(404, "", "the endpoint is /mcp");
    }
    let session = head("mcp-session-id");
    if r.method == "DELETE" {
        let mut all = lock(sessions);
        if let Some(id) = session.filter(|id| all.get(*id).is_some_and(|s| s.agent == agent.name)) {
            all.remove(id);
            return respond(stream, 200, "", &Value::Null);
        }
    }
    if r.method != "POST" {
        return refuse(405, "Allow: POST\r\n", "use POST");
    }
    if !head("content-type").is_some_and(|t| t.split(';').next().is_some_and(|t| t.trim().eq_ignore_ascii_case("application/json"))) {
        return refuse(415, "", "Content-Type must be application/json");
    }
    let Ok(msg) = serde_json::from_slice::<Value>(&r.body) else {
        return respond(stream, 400, "", &json!({"jsonrpc": "2.0", "error": {"code": -32700, "message": "Parse error"}}));
    };
    if !msg.is_object() || msg["jsonrpc"] != "2.0" {
        return refuse(400, "", "one JSON-RPC 2.0 message is expected");
    }
    let id = &msg["id"];
    let fail = |f: Fault| respond(stream, f.http, "", &f.json(id));

    // Which revision does this request speak?
    let is_request = msg["method"].is_string() && !id.is_null();
    let modern = meta_version(&msg).is_some() || (session.is_none() && msg["method"] != "initialize" && !head("mcp-protocol-version").is_some_and(|v| LEGACY.contains(&v)));
    if is_request && !valid_id(id) {
        return refuse(400, "", "id must be a string or an integer");
    }
    if modern {
        if !is_request {
            return if msg["method"].is_string() { respond(stream, 202, "", &Value::Null) } else { refuse(400, "", "a request or notification is expected") };
        }
        if let Err(f) = check_heads(&r.heads, &msg) {
            return fail(f);
        }
        return reply(server, agent, &Era::Modern, &random(1), &msg, stream);
    }
    if msg["method"] == "initialize" {
        if !is_request {
            return refuse(400, "", "initialize needs an id");
        }
        let (result, era) = server.initialize(&msg["params"]);
        let new = random(1);
        let mut all = lock(sessions);
        // At most 50 a client; its oldest goes first.
        let own: Vec<_> = all.iter().filter(|(_, s)| s.agent == agent.name).map(|(k, s)| (s.used, k.clone())).collect();
        if let Some((_, old)) = own.iter().min().filter(|_| own.len() >= 50) {
            all.remove(old);
        }
        all.insert(new.clone(), Session { agent: agent.name.clone(), era, used: Instant::now() });
        return respond(stream, 200, &format!("Mcp-Session-Id: {new}\r\n"), &json!({"jsonrpc": "2.0", "id": id, "result": result}));
    }
    let Some(sid) = session else { return refuse(400, "", "Mcp-Session-Id is missing: send initialize first") };
    let era = {
        let mut all = lock(sessions);
        // The same words for "not there" and "somebody else's".
        let Some(s) = all.get_mut(sid).filter(|s| s.agent == agent.name) else { return refuse(404, "", "no such session") };
        s.used = Instant::now();
        s.era.clone()
    };
    if let (Era::Legacy { version, .. }, Some(v)) = (&era, head("mcp-protocol-version"))
        && v != version
    {
        return refuse(400, "", "MCP-Protocol-Version is not the one agreed on");
    }
    if is_request {
        return reply(server, agent, &era, sid, &msg, stream);
    }
    if msg["method"] == "notifications/cancelled" {
        server.cancel(sid, &msg["params"]["requestId"]);
    } else if msg["method"].is_null() {
        server.answered(&msg);
    }
    respond(stream, 202, "", &Value::Null)
}

fn reply(server: &Server, agent: &Agent, era: &Era, from: &str, msg: &Value, stream: &TcpStream) -> bool {
    let post = Post { stream, streaming: Mutex::new(false) };
    let Some(result) = server.answer(agent, era, from, msg, &post) else { return false };
    let (status, body) = match result {
        Ok(r) => (200, json!({"jsonrpc": "2.0", "id": msg["id"], "result": r})),
        Err(f) => (if matches!(era, Era::Modern) { f.http } else { 200 }, f.json(&msg["id"])),
    };
    let streaming = *lock(&post.streaming);
    if streaming { post.send(&body) && false } else { respond(stream, status, "", &body) }
}

/// 2026-07-28: the heads repeat parts of the body and must agree with it.
fn check_heads(heads: &HashMap<String, String>, msg: &Value) -> Result<(), Fault> {
    let differ = |what: &str| fault(-32020, 400, format!("Header mismatch: {what} is missing or not the same as in the body"));
    let version = heads.get("mcp-protocol-version").ok_or_else(|| differ("MCP-Protocol-Version"))?;
    match meta_version(msg) {
        Some(v) if v != version => return Err(differ("MCP-Protocol-Version")),
        Some(v) if v != MODERN => return crate::mcp::check_meta(&msg["params"]),
        None => return crate::mcp::check_meta(&msg["params"]),
        _ => {}
    }
    if heads.get("mcp-method").map(String::as_str) != msg["method"].as_str() {
        return Err(differ("Mcp-Method"));
    }
    if msg["method"] == "tools/call" {
        let name = heads.get("mcp-name").and_then(|n| decode(n));
        if name.is_none() || name.as_deref() != msg["params"]["name"].as_str() {
            return Err(differ("Mcp-Name"));
        }
    }
    Ok(())
}

/// A head value is plain text or =?base64?...?=
fn decode(v: &str) -> Option<String> {
    let Some(b64) = v.strip_prefix("=?base64?").and_then(|x| x.strip_suffix("?=")) else { return Some(v.to_string()) };
    let (mut out, mut bits, mut n) = (vec![], 0u32, 0);
    for c in b64.trim_end_matches('=').bytes() {
        let x = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | x as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::decode;
    #[test]
    fn heads() {
        assert_eq!(decode("click").as_deref(), Some("click"));
        assert_eq!(decode("=?base64?SGVsbG8sIOS4lueVjA==?=").as_deref(), Some("Hello, 世界"));
        assert_eq!(decode("=?base64?PT9iYXNlNjQ/bGl0ZXJhbD89?=").as_deref(), Some("=?base64?literal?="));
        assert_eq!(decode("=?base64?!!?="), None);
    }
}
