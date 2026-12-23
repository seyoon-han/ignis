//! Stands in for the browser. Prints as JSON what it was started with and ends with code 7, or with the
//! code in a file `exit-code` beside the runtime.

use std::collections::BTreeMap;

fn main() {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let env: BTreeMap<String, String> = std::env::vars_os()
        .map(|(k, v)| (k.to_string_lossy().into_owned(), v.to_string_lossy().into_owned()))
        .collect();
    let cwd = std::env::current_dir().expect("has a working folder").display().to_string();
    println!("{}", serde_json::json!({ "args": args, "env": env, "cwd": cwd }));
    let code = std::fs::read_to_string("exit-code").ok().and_then(|c| c.trim().parse().ok());
    std::process::exit(code.unwrap_or(7));
}
