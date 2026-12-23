//! Puts the game template and the game kit into the `ignis` program, so that `ignis new` needs nothing else.

use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    let here = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let mut out = String::new();
    for (name, dir) in [("TEMPLATE", here.join("template")), ("KIT", here.join("../../kit"))] {
        println!("cargo::rerun-if-changed={}", dir.display());
        let mut files = vec![];
        walk(&dir, "", &mut files);
        // Of the kit: the modules, their shaders and the description. Examples and test assets stay.
        files.retain(|(n, _)| name != "KIT" || n.ends_with(".js") || n.ends_with(".wgsl") || n == "README.md");
        files.retain(|(n, _)| !n.starts_with("example"));
        files.sort();
        // Scripts that copy only the tool's folder to another machine still build it; `ignis new` then says why
        // it cannot work.
        if name == "KIT" && files.is_empty() {
            println!("cargo::warning=the game kit ({}) is not there: `ignis new` will not work in this build", dir.display());
        } else {
            assert!(!files.is_empty(), "{} is empty or missing", dir.display());
        }
        out += &format!("pub static {name}: &[(&str, &[u8])] = &[\n");
        for (rel, path) in files {
            out += &format!("    ({rel:?}, include_bytes!({path:?})),\n");
        }
        out += "];\n";
    }
    let to = Path::new(&env::var("OUT_DIR").expect("set by cargo")).join("embedded.rs");
    fs::write(to, out).expect("write embedded.rs");
}

fn walk(root: &Path, below: &str, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(root.join(below)) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let full = if below.is_empty() { name } else { format!("{below}/{name}") };
        if e.path().is_dir() {
            walk(root, &full, out);
        } else if !full.ends_with(".DS_Store") {
            out.push((full, e.path()));
        }
    }
}
