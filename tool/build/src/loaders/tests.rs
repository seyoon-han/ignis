use super::*;

fn script(name: &str, text: &str) -> (String, String) {
    (name.into(), text.into())
}

const DRACO: &str = "class DRACOLoader { init() { const fn = DRACOWorker.toString(); } }\n\
function DRACOWorker() {\n  onmessage = function (e) { DracoDecoderModule(e.data); };\n}\n";

#[test]
fn a_loader_and_its_decoder_make_a_worker_file() {
    let made = workers(&[
        script("jsm/loaders/DRACOLoader.js", DRACO),
        script("jsm/libs/draco/draco_wasm_wrapper.js", "var DracoDecoderModule = 1; // é😀"),
        script("jsm/libs/draco/draco_encoder.js", "var DracoEncoderModule = 1;"),
        script(
            "assets/index.js",
            "var x=1;x.BasisWorker=function(){self.addEventListener('message',e=>_TranscoderFormat)};",
        ),
        script("basis/basis_transcoder.js", "var BASIS = 2;"),
    ]);
    assert_eq!(made.workers.len(), 2);
    let draco = &made.workers[0];
    assert_eq!(draco.body, "\n  onmessage = function (e) { DracoDecoderModule(e.data); };\n");
    assert!(
        draco.text.contains("var DracoDecoderModule = 1;") && draco.text.contains("onmessage = function")
    );
    assert_eq!(draco.length, "var DracoDecoderModule = 1; // é😀".encode_utf16().count());
    let basis = &made.workers[1];
    assert_eq!(basis.body, "self.addEventListener('message',e=>_TranscoderFormat)", "from a bundle");
    assert!(basis.text.contains("ignisConstants") && basis.text.contains("var BASIS = 2;"));
    let page = page_script(&made.workers);
    assert!(
        page.contains("ignis-worker-1.js")
            && page.contains("ignis-worker-2.js")
            && !page.contains("= WORKERS;")
    );
    assert_eq!(hash("a"), 0xe40c_292c);
}

#[test]
fn a_loader_without_its_decoder_is_told() {
    let made = workers(&[script("jsm/loaders/DRACOLoader.js", DRACO)]);
    assert!(made.workers.is_empty());
    assert_eq!(made.without_decoder, ["DRACOLoader"]);
    assert!(workers(&[script("game.js", "onmessage = () => {};")]).without_decoder.is_empty());
}

#[test]
fn functions_that_a_decoder_makes_from_text_become_closures() {
    let glue = "function craft(){var invokerFn=newFunc(Function,args)(...closureArgs);return invokerFn}\nvar c=newFunc(Function, params)(...args);";
    let new = without_text_code(glue).unwrap();
    assert!(new.starts_with("function craft(){var invokerFn=ignisInvoker(argTypes,"), "{new}");
    assert!(
        new.contains("var c=ignisCaller(retType,")
            && new.contains("function ignisInvoker(")
            && !new.contains("newFunc(")
    );
    assert!(without_text_code(&new).is_none() && without_text_code("new Function('x')").is_none());
}
