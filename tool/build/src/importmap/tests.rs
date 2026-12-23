use super::*;

const PAGE: &str = "/examples/index.html";

fn map() -> ImportMap {
    ImportMap::parse(
        r#"{
          "imports": { "three": "../build/three.module.js", "three/addons/": "./jsm/", "./old.js": "./new.js", "cdn": "https://unpkg.com/x@1/x.js", "no": null },
          "scopes": { "./vendor/": { "three": "./vendor/three.js" } }
        }"#,
        PAGE,
    )
    .unwrap()
}

#[test]
fn addresses_resolve_as_in_the_browser() {
    assert_eq!(resolve_url("../../a/./b.js?x=1", "/d/e/f.js").unwrap(), "/a/b.js?x=1");
    assert_eq!(resolve_url("./", "/d/e/f.js").unwrap(), "/d/e/");
    assert_eq!(resolve_url("..", "/d/e/f.js"), None);
    assert_eq!(resolve_url("./c.js", "https://h.test/a/b.js").unwrap(), "https://h.test/a/c.js");
    assert_eq!(resolve_url("/c.js", "https://h.test/a/b.js").unwrap(), "https://h.test/c.js");
    assert_eq!(resolve_url("//h.test/c.js", PAGE).unwrap(), "https://h.test/c.js");
    assert_eq!(resolve_url("three", PAGE), None);
}

#[test]
fn names_prefixes_and_scopes() {
    let m = map();
    let to = |spec: &str, from: &str| m.resolve(spec, from).unwrap();
    assert_eq!(to("three", PAGE), "/build/three.module.js");
    assert_eq!(to("three/addons/loaders/GLTFLoader.js", PAGE), "/examples/jsm/loaders/GLTFLoader.js");
    assert_eq!(to("three", "/examples/vendor/a.js"), "/examples/vendor/three.js");
    assert_eq!(to("three/addons/x.js", "/examples/vendor/a.js"), "/examples/jsm/x.js");
    assert_eq!(to("./old.js", PAGE), "/examples/new.js");
    assert_eq!(to("../old.js", "/examples/jsm/a.js"), "/examples/new.js");
    assert_eq!(to("./other.js", "/examples/jsm/a.js"), "/examples/jsm/other.js");
    assert_eq!(to("cdn", PAGE), "https://unpkg.com/x@1/x.js");
    assert!(m.resolve("lodash", PAGE).unwrap_err().contains("bare name"));
    assert!(m.resolve("no", PAGE).unwrap_err().contains("blocks"));
    assert!(m.resolve("three/addons/../../x.js", PAGE).unwrap_err().contains("leaves"));
    assert!(ImportMap::parse("{ // a comment\n}", PAGE).unwrap_err().contains("JSON"));
}

#[test]
fn imports_are_found_by_reading_the_script_not_its_letters() {
    let source = r#"
import * as THREE from 'three';
import './side.js';
export { a } from "./a.js";
export * from './b.js';
// import 'in-a-comment';
const s = "import 'in-a-string'", t = `export * from 'in-a-template' ${await import('three/addons/x.js')}`;
const r = /import 'in-a-pattern'/;
const x = await import(`./c.js`), y = await import('./levels/' + n + '.js'), z = import(name, { with: { type: 'json' } });
class K { import() { return this.import('method'); } }
"#;
    let found: Vec<(Option<String>, &str)> = imports(source)
        .unwrap()
        .into_iter()
        .map(|i| (i.name, &source[i.at.start as usize..i.at.end as usize]))
        .collect();
    let names: Vec<Option<&str>> = found.iter().map(|(n, _)| n.as_deref()).collect();
    assert_eq!(
        names,
        [
            Some("three"),
            Some("./side.js"),
            Some("./a.js"),
            Some("./b.js"),
            Some("three/addons/x.js"),
            Some("./c.js"),
            None,
            None
        ]
    );
    assert_eq!(found[0].1, "'three'");
    assert_eq!(found[6].1, "'./levels/' + n + '.js'");
    assert_eq!(imports("var a = 1; with (a) {}").unwrap().len(), 0, "a classic script");
    assert!(imports("this is not a script {").is_none());
}
