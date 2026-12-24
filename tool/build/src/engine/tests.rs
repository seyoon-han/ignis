use super::*;
use std::io::Write;

fn put(dir: &Path, name: &str, data: &[u8]) {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap()
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::GzEncoder::new(vec![], flate2::Compression::default());
    e.write_all(data).unwrap();
    e.finish().unwrap()
}

/// Brotli of "var unityFramework = 1; // the framework".
const FRAMEWORK_BR: &str = "1b2700f81d076eec32c4e52bd2c512c42eaf5e627aa7274c4e3e22ca2da90a3e2955730770050b12";

/// The page of Unity's default template, cut down to what matters here.
fn unity_page(end: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en-us"><head><meta charset="utf-8"><title>Unity WebGL Player | Sky Ball</title></head>
<body><canvas id="unity-canvas"></canvas>
<script>
  var buildUrl = "Build";
  var config = {{ dataUrl: buildUrl + "/g.data{end}", frameworkUrl: buildUrl + "/g.framework.js{end}", codeUrl: buildUrl + "/g.wasm{end}" }};
  var script = document.createElement("script");
  script.src = buildUrl + "/g.loader.js";
  document.body.appendChild(script);
</script></body></html>
"#
    )
}

/// The two ways a loader starts the framework, as they stand in Unity's minified loaders.
const LOADER_BLOB: &str = r#"function createUnityInstance(t,c){function R(){Promise.all([T("frameworkUrl").then(function(e){var s=URL.createObjectURL(new Blob([e],{type:"application/javascript"}));return new Promise(function(i){var a=document.createElement("script");a.src=s,a.onload=function(){if(c.frameworkUrl.endsWith(".br"))return}})})])}}"#;
const LOADER_PLAIN: &str = r#"function createUnityInstance(t,c){function p(){new Promise(function(i){var a=document.createElement("script");a.src=c.frameworkUrl,a.onload=function(){if(c.frameworkUrl.endsWith(".gz"))return}})}}"#;

fn unity(dir: &Path, end: &str, loader: &str) {
    put(dir, "index.html", unity_page(end).as_bytes());
    put(dir, "Build/g.loader.js", loader.as_bytes());
    let pack = |text: &str, brotli: bool| match end {
        "" => text.as_bytes().to_vec(),
        _ if brotli => hex::decode(FRAMEWORK_BR).unwrap(),
        _ => gzip(text.as_bytes()),
    };
    put(dir, &format!("Build/g.data{end}"), &pack("UnityWebData1.0", end == ".br"));
    put(dir, &format!("Build/g.framework.js{end}"), &pack("var unityFramework = 1;", end == ".br"));
    put(dir, &format!("Build/g.wasm{end}"), &pack("\0asm", end == ".br"));
}

#[test]
fn unity_exports_of_every_compression_are_fitted() {
    for (end, loader) in [
        (".unityweb", LOADER_BLOB),
        (".gz", LOADER_PLAIN),
        (".br", LOADER_PLAIN),
        ("", LOADER_PLAIN),
        ("", LOADER_BLOB),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("export"), dir.path().join("to"));
        unity(&from, end, loader);
        let (kind, changes) = fit(&from, &to).unwrap();
        let said = changes.join("\n");
        assert_eq!(kind, Kind::Unity);
        let page = read(&to, "index.html");
        for file in ["g.data", "g.framework.js", "g.wasm"] {
            assert!(to.join("Build").join(file).is_file(), "{end}: {file}");
            let script = read(&to, "ignis-index-1.js");
            assert!(script.contains(&format!("\"/{file}\"")), "{end}: {script}");
        }
        if !end.is_empty() {
            assert!(!to.join(format!("Build/g.data{end}")).exists());
            assert!(said.contains("unpacked 3"), "{said}");
        }
        if end == ".br" {
            assert_eq!(read(&to, "Build/g.framework.js"), "var unityFramework = 1; // the framework");
        }
        let js = read(&to, "Build/g.loader.js");
        assert_eq!(js.contains("var s=c.frameworkUrl;return"), loader == LOADER_BLOB, "{end}: {js}");
        assert!(!js.contains("new Blob([e]"), "{js}");
        // The page's inline script is a file now, and the policy comes before every other script.
        assert!(!page.contains("var buildUrl"), "{page}");
        assert!(read(&to, "ignis-index-1.js").contains("var buildUrl"));
        let (policy, own) = (page.find(POLICY_FILE).unwrap(), page.find("ignis-index-1.js").unwrap());
        assert!(policy < own, "{page}");
        // The developer's folder is as it was.
        assert_eq!(read(&from, "Build/g.loader.js"), loader);
        assert_eq!(read(&from, "index.html"), unity_page(end));
        assert!(!from.join("ignis-index-1.js").exists());
    }
}

#[test]
fn a_unity_loader_that_is_not_known_stops_with_advice() {
    for loader in [
        // The blob: address made some other way.
        r#"function createUnityInstance(t,c){var u=URL.createObjectURL(makeBlob(c.frameworkUrl));var a=document.createElement("script");a.src=u}"#,
        // Twice the known place.
        &LOADER_BLOB.repeat(2),
    ] {
        let dir = tempfile::tempdir().unwrap();
        unity(&dir.path().join("e"), "", loader);
        let said = fit(&dir.path().join("e"), &dir.path().join("to")).unwrap_err().to_string();
        assert!(
            said.contains("g.loader.js") && said.contains("does not know") && said.contains("Build with"),
            "{said}"
        );
    }
    let dir = tempfile::tempdir().unwrap();
    put(dir.path(), "e/index.html", b"<html></html>");
    put(dir.path(), "e/Build/UnityLoader.js", b"");
    let said = fit(&dir.path().join("e"), &dir.path().join("to")).unwrap_err().to_string();
    assert!(said.contains("2019 or older"), "{said}");
}

#[test]
fn a_godot_export_loses_its_service_worker_and_its_inline_script() {
    let dir = tempfile::tempdir().unwrap();
    let (from, to) = (dir.path().join("e"), dir.path().join("to"));
    let page = "<!DOCTYPE html>\n<html><head><title>Dodge</title></head><body>\n<!-- <script>old()</script> -->\n\
        <script src=\"index.js\"></script>\n<script defer>\nconst GODOT_CONFIG = {\"a\":1,\"serviceWorker\":\"index.service.worker.js\"};\n</script>\n\
        <script type=\"x-shader/x-fragment\">void main(){}</script></body></html>";
    put(&from, "index.html", page.as_bytes());
    put(&from, "index.pck", b"GDPC");
    put(&from, "index.js", b"install(){if(this.config.serviceWorker){return navigator.serviceWorker.register(this.config.serviceWorker);}}\nime.innerHTML=\"\";");
    let (kind, changes) = fit(&from, &to).unwrap();
    assert_eq!(kind, Kind::Godot, "{changes:?}");
    assert!(!read(&to, "index.js").contains("serviceWorker.register"));
    assert!(read(&to, "ignis-index-1.js").contains("{\"a\":1,\"serviceWorker\":\"\"}"));
    let new = read(&to, "index.html");
    assert!(new.contains("<!-- <script>old()</script> -->"), "{new}");
    assert!(new.contains("<script src=\"ignis-index-1.js\"></script>"), "no defer on the file: {new}");
    assert!(new.contains("<script type=\"x-shader/x-fragment\">void main(){}</script>"), "data stays: {new}");
    assert!(new.contains(&format!("<head><script src=\"{POLICY_FILE}\"></script>")), "{new}");
    let again = fit(&to, &dir.path().join("again")).unwrap().1;
    assert_eq!(again, Vec::<String>::new(), "a fitted export needs nothing more");
}

#[test]
fn a_page_with_its_own_policy_gets_none() {
    let dir = tempfile::tempdir().unwrap();
    put(
        dir.path(),
        "e/index.html",
        b"<html><head></head><script type=\"module\" src=\"a.js\"></script></html>",
    );
    put(
        dir.path(),
        "e/a.js",
        b"trustedTypes.createPolicy('default', {}); new Worker('w.js'); el.innerHTML = x;",
    );
    let (_, changes) = fit(&dir.path().join("e"), &dir.path().join("to")).unwrap();
    assert_eq!(changes, Vec::<String>::new());
    assert!(!dir.path().join("to").join(POLICY_FILE).exists());
}

#[test]
fn an_export_folder_gets_a_folder_beside_it_and_a_project_source_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let export = dir.path().join("dist");
    put(
        &export,
        "index.html",
        b"<html><head></head><body><script>document.body.innerHTML='x'</script></body></html>",
    );
    let project = open(&export).unwrap();
    assert!(project.export);
    assert_eq!(project.dir, dir.path().join("dist-ignis"));
    assert_eq!(project.web, dir.path().join("dist-ignis/.ignis/web"));
    assert!(project.web.join("ignis-index-1.js").is_file());
    assert!(!export.join("ignis-index-1.js").exists() && !export.join(".ignis").exists());
    // A second time the copy is written anew.
    put(&export, "new.txt", b"x");
    assert!(open(&export).unwrap().web.join("new.txt").is_file());
    let said = open(&dir.path().join("dist-ignis")).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(said.contains("give that folder"), "{said}");
    put(&export, "package.json", b"{}");
    let said = open(&export).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(said.contains("npm run build"), "{said}");
    // A game folder with code of the developer's own is not touched.
    let game = dir.path().join("g");
    put(&game, "web/index.html", b"<html><script>x()</script></html>");
    let project = open(&game).unwrap();
    assert!(!project.export && project.fitted.is_none() && project.web == game.join("web"));
}

#[test]
fn scripts_from_another_server_are_taken_as_recorded() {
    use sha2::Digest;
    let dir = tempfile::tempdir().unwrap();
    let export = dir.path().join("game");
    let page = "<!DOCTYPE html><html><head><script type=\"importmap\">{\"imports\": {\"three\": \"https://cdn.test/three@1/build/three.module.js\", \"three/addons/\": \"https://cdn.test/three@1/jsm/\"}}</script></head><body><script type=\"module\" src=\"main.js\"></script></body></html>";
    put(&export, "index.html", page.as_bytes());
    put(
        &export,
        "main.js",
        b"import * as THREE from 'three';\nimport { C } from 'three/addons/controls.js';\n",
    );
    let said = open(&export).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(said.contains("add --fetch"), "{said}");

    let side = dir.path().join("game-ignis");
    let mut record = serde_json::Map::new();
    for (url, text) in [
        ("https://cdn.test/three@1/build/three.module.js", "export * from './three.core.js';"),
        ("https://cdn.test/three@1/build/three.core.js", "export const A = 1;"),
        ("https://cdn.test/three@1/jsm/controls.js", "import { A } from 'three'; export const C = A;"),
    ] {
        let sha256 = hex::encode(sha2::Sha256::digest(text.as_bytes()));
        put(&side, &format!("fetched/{sha256}"), text.as_bytes());
        record.insert(url.into(), serde_json::json!({ "sha256": sha256, "from": url }));
    }
    put(&side, crate::fetch::RECORD, serde_json::Value::from(record).to_string().as_bytes());

    let project = open(&export).unwrap();
    let file = |url: &str| crate::fetch::file_of(url);
    let module = file("https://cdn.test/three@1/build/three.module.js");
    let core = file("https://cdn.test/three@1/build/three.core.js");
    let controls = file("https://cdn.test/three@1/jsm/controls.js");
    assert!(
        read(&project.web, "main.js").contains(&format!("\"./{module}\"")),
        "{}",
        read(&project.web, "main.js")
    );
    let name = |f: &str| f.trim_start_matches("ignis-cdn/").to_string();
    assert_eq!(read(&project.web, &module), format!("export * from \"./{}\";", name(&core)));
    assert!(read(&project.web, &controls).contains(&format!("from \"./{}\"", name(&module))));
    let (_, changes) = project.fitted.unwrap();
    assert!(changes.iter().any(|c| c.starts_with("took 3 scripts")), "{changes:?}");
}

#[test]
fn a_folder_with_an_import_map_says_which_of_its_files_stay_out() {
    let dir = tempfile::tempdir().unwrap();
    let web = dir.path().join("web");
    let page = "<!DOCTYPE html><html><head><script type=\"importmap\">{\"imports\": {\"lib\": \"./node_modules/lib/index.js\"}}</script>\
                <script type=\"module\" src=\"game.js\"></script></head><body></body></html>";
    put(&web, "index.html", page.as_bytes());
    put(&web, "game.js", b"import { one } from 'lib'; console.log(one);");
    put(&web, "package.json", b"{}");
    put(&web, "node_modules/lib/index.js", b"export const one = 1;");
    put(&web, "node_modules/lib/.npmignore", b"x");
    put(&web, "node_modules/other/index.js", b"export const two = 2;");
    put(&web, ".well-known/security.txt", b"Contact: mailto:a@example.com");
    put(&web, ".env", b"SECRET=1");
    put(&web, ".git/config", b"[core]");
    put(&web, "levels/.draft.json", b"{}");
    put(&web, "levels/Thumbs.db", b"x");

    let to = dir.path().join("to");
    let (_, changes) = fit(&web, &to).unwrap();
    let out: Vec<_> = changes.iter().filter_map(|c| c.strip_prefix("left out: ")).collect();
    assert_eq!(out, [".env", ".git", "levels/.draft.json", "levels/Thumbs.db"]);
    assert_eq!(read(&to, ".well-known/security.txt"), "Contact: mailto:a@example.com");
    assert_eq!(read(&to, "node_modules/lib/index.js"), "export const one = 1;");
    for gone in [".env", ".git", "levels/.draft.json", "node_modules/other", "node_modules/lib/.npmignore", "package.json"] {
        assert!(!to.join(gone).exists(), "{gone}");
    }
}
