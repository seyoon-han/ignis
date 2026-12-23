//! MCP over standard input and output. The client started this program as the same user, which is the check of who it is;
//! which agent it is stands in the command line.

use crate::config::Agent;
use crate::mcp::{Era, Server, Wire, fault, lock, meta_version, valid_id};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

struct Out;
impl Wire for Out {
    fn send(&self, msg: &Value) -> bool {
        let mut o = std::io::stdout().lock();
        writeln!(o, "{msg}").and_then(|_| o.flush()).is_ok()
    }
    fn gone(&self) -> bool {
        false // the end of the input ends the program
    }
}

pub fn serve(server: Arc<Server>, agent: Agent) {
    let agreed: Mutex<Option<Era>> = Mutex::new(None);
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(msg) = serde_json::from_str::<Value>(&line) else {
            Out.send(&json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error"}}));
            continue;
        };
        let (id, method) = (msg["id"].clone(), msg["method"].as_str().unwrap_or(""));
        if method.is_empty() {
            server.answered(&msg);
        } else if method == "notifications/cancelled" {
            server.cancel("stdio", &msg["params"]["requestId"]);
        } else if id.is_null() {
            // another notification: nothing to do
        } else if !valid_id(&id) {
            Out.send(&fault(-32600, 400, "id must be a string or an integer").json(&Value::Null));
        } else if method == "initialize" && meta_version(&msg).is_none() {
            let (result, era) = server.initialize(&msg["params"]);
            *lock(&agreed) = Some(era);
            Out.send(&json!({"jsonrpc": "2.0", "id": id, "result": result}));
        } else {
            // A request that carries its version is served by it; the rest follow the handshake, if there was one.
            let era = if meta_version(&msg).is_some() { Era::Modern } else { lock(&agreed).clone().unwrap_or(Era::Modern) };
            let (server, agent) = (server.clone(), agent.clone());
            std::thread::spawn(move || match server.answer(&agent, &era, "stdio", &msg, &Out) {
                Some(Ok(r)) => drop(Out.send(&json!({"jsonrpc": "2.0", "id": id, "result": r}))),
                Some(Err(f)) => drop(Out.send(&f.json(&id))),
                None => {}
            });
        }
    }
    server.stop();
}
