//! three.js loaders that decode in workers (DRACOLoader, KTX2Loader) put the worker's text together while the game runs and start it
//! from a blob: address, which a sealed game refuses. The same workers are written as files of the game: the decoder's script as it is
//! in the package, and the function that the loader's own source gives the worker. A script on the page hands a loader its file when
//! it assembles exactly those two. No rule of the seal changes: nothing is made from text while the game runs.

use crate::importmap::functions_holding;

pub const WORKERS_FILE: &str = "ignis-workers.js";

struct Loader {
    name: &'static str,
    /// Words that only the worker's function holds: names of the decoder's globals, which a bundler keeps.
    marks: [&'static str; 2],
    /// How the decoder's script files begin.
    decoders: &'static [&'static str],
    /// The loader hands the worker constants as text in front of it; the file gets them in a message instead.
    constants: bool,
}

const LOADERS: [Loader; 2] = [
    Loader {
        name: "DRACOLoader",
        marks: ["DracoDecoderModule", "onmessage"],
        decoders: &["draco_wasm_wrapper", "draco_decoder"],
        constants: false,
    },
    Loader {
        name: "KTX2Loader",
        marks: ["_TranscoderFormat", "message"],
        decoders: &["basis_transcoder"],
        constants: true,
    },
];

pub struct Worker {
    pub loader: &'static str,
    pub file: String,
    pub text: String,
    body: String,
    head: String,
    length: usize,
    hash: u32,
}

pub struct Made {
    pub workers: Vec<Worker>,
    /// Loaders whose code is in the game while their decoder is not.
    pub without_decoder: Vec<&'static str>,
}

/// FNV-1a over the UTF-16 units, as the page computes it.
fn hash(text: &str) -> u32 {
    text.encode_utf16().fold(2_166_136_261, |h, u| (h ^ u32::from(u)).wrapping_mul(16_777_619))
}

/// The first 200 UTF-16 units, at a character's end.
fn head(text: &str) -> String {
    let mut units = 0;
    text.chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= 200
        })
        .collect()
}

/// The workers that the game's scripts (name, text) need as files.
pub fn workers(scripts: &[(String, String)]) -> Made {
    let mut made = Made { workers: vec![], without_decoder: vec![] };
    for loader in &LOADERS {
        // What the loader puts into the worker: `fn.substring(fn.indexOf('{') + 1, fn.lastIndexOf('}'))`.
        let mut bodies: Vec<&str> = scripts
            .iter()
            .flat_map(|(_, text)| functions_holding(text, &loader.marks))
            .filter_map(|f| f.get(f.find('{')? + 1..f.rfind('}')?))
            .collect();
        bodies.sort_unstable();
        bodies.dedup();
        if bodies.is_empty() {
            continue;
        }
        let mut decoders: Vec<&str> = scripts
            .iter()
            .filter(|(name, _)| {
                let file = name.rsplit('/').next().unwrap_or(name);
                file.ends_with(".js") && loader.decoders.iter().any(|d| file.starts_with(d))
            })
            .map(|(_, text)| text.strip_prefix('\u{feff}').unwrap_or(text))
            .collect();
        decoders.sort_unstable();
        decoders.dedup();
        if decoders.is_empty() {
            made.without_decoder.push(loader.name);
        }
        for body in &bodies {
            for decoder in &decoders {
                let number = made.workers.len() + 1;
                let start = if loader.constants {
                    format!(
                        "self.addEventListener('message', function start(event) {{\n  if (!event.data || !event.data.ignisConstants) return;\n  self.removeEventListener('message', start);\n  event.stopImmediatePropagation();\n  Object.assign(self, event.data.ignisConstants);\n  (function () {{{body}\n  }})();\n}});\n"
                    )
                } else {
                    format!("{body}\n")
                };
                made.workers.push(Worker {
                    loader: loader.name,
                    file: format!("ignis-worker-{number}.js"),
                    text: format!(
                        "// Added by ignis: the worker of three.js {} as a file of the game.\n{decoder}\n{start}",
                        loader.name
                    ),
                    body: (*body).to_string(),
                    head: head(decoder),
                    length: decoder.encode_utf16().count(),
                    hash: hash(decoder),
                });
            }
        }
    }
    made
}

const PAGE: &str = "\
// Added by ignis. three.js loaders start their decoder workers from text (a blob: address), and a sealed game runs no script from one.
// The same workers are files of the game: a loader that puts one of these texts together is given the file. Nothing is made from text.
(() => {
  const workers = WORKERS;
  const root = document.currentScript.src, texts = new WeakMap(), constants = new Map();
  globalThis.Blob = new Proxy(Blob, {
    construct(target, args, by) {
      const blob = Reflect.construct(target, args, by), parts = args[0];
      if (Array.isArray(parts) && parts.every((part) => typeof part === 'string')) {
        const text = parts.join('');
        if (text.includes('/* worker */')) texts.set(blob, text);
      }
      return blob;
    },
  });
  const hash = (s) => { let h = 2166136261; for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619); return h >>> 0; };
  const holds = (text, w) => {
    const at = text.indexOf(w.head);
    return at >= 0 && text.includes(w.body) && hash(text.slice(at, at + w.length)) === w.hash;
  };
  const make = URL.createObjectURL;
  let number = 0;
  URL.createObjectURL = (object) => {
    const text = texts.get(object);
    const worker = text && workers.find((w) => holds(text, w));
    if (!worker) return make.call(URL, object);
    const url = new URL(`${worker.file}#${++number}`, root).href;
    constants.set(url, Object.fromEntries([...text.matchAll(/^let (_\\w+) = (.*)$/gm)].map(([, name, value]) => [name, JSON.parse(value)])));
    return url;
  };
  globalThis.Worker = new Proxy(Worker, {
    construct(target, args, by) {
      const worker = Reflect.construct(target, args, by), given = constants.get(String(args[0]));
      if (given && Object.keys(given).length) worker.postMessage({ ignisConstants: given });
      return worker;
    },
  });
  // What is made is still `constructor === Blob` and `constructor === Worker`.
  Blob.prototype.constructor = Blob;
  Worker.prototype.constructor = Worker;
})();
";

/// The script that goes first on every page.
pub fn page_script(workers: &[Worker]) -> String {
    let list: Vec<_> = workers
        .iter()
        .map(|w| serde_json::json!({ "file": w.file, "body": w.body, "head": w.head, "length": w.length, "hash": w.hash }))
        .collect();
    PAGE.replace("WORKERS", &serde_json::Value::from(list).to_string())
}

/// The glue of a decoder made with Emscripten's embind (three.js: `basis_transcoder.js`) builds two kinds of function from text,
/// which a sealed game refuses, without a word inside a worker. The texts follow fixed patterns, so the same two are written here as
/// closures. `None` when the script has neither.
pub fn without_text_code(script: &str) -> Option<String> {
    const INVOKER: [&str; 2] = [
        r"newFunc\(\s*Function\s*,\s*args\s*\)\(\s*\.\.\.closureArgs\s*\)",
        "ignisInvoker(argTypes,isClassMethodFunc,returns,humanName,throwBindingError,cppInvokerFunc,cppTargetFunc,runDestructors)",
    ];
    const CALLER: [&str; 2] = [
        r"newFunc\(\s*Function\s*,\s*params\s*\)\(\s*\.\.\.args\s*\)",
        "ignisCaller(retType,types.slice(0,argCount),kind,emval_returnValue)",
    ];
    if !script.contains("newFunc(") {
        return None;
    }
    let mut new = script.to_string();
    for [from, to] in [INVOKER, CALLER] {
        new = regex::Regex::new(from).expect("pattern").replace_all(&new, to).into_owned();
    }
    (new != script).then(|| new + CLOSURES)
}

const CLOSURES: &str = "
// Added by ignis: what embind would make from text (a sealed game refuses that), as closures that do the same.
function ignisInvoker(argTypes, isMethod, returns, humanName, throwBindingError, invoker, target, runDestructors) {
  const result = argTypes[0], types = isMethod ? argTypes.slice(1) : argTypes.slice(2), expected = argTypes.length - 2;
  const stacked = argTypes.slice(1).some((type) => type !== null && type.destructorFunction === undefined);
  return function (...args) {
    if (args.length !== expected) throwBindingError(`function ${humanName} called with ${args.length} arguments, expected ${expected}`);
    const destructors = stacked ? [] : null;
    const values = isMethod ? [this, ...args] : args;
    const wired = types.map((type, i) => type.toWireType(destructors, values[i]));
    const rv = invoker(target, ...wired);
    if (stacked) runDestructors(destructors);
    else types.forEach((type, i) => { if (type.destructorFunction !== null) type.destructorFunction(wired[i]); });
    if (returns) return result.fromWireType(rv);
  };
}
function ignisCaller(retType, types, kind, returnValue) {
  return function (obj, func, destructorsRef, args) {
    let at = args;
    const values = types.map((type) => { const value = type.readValueFromPointer(at); at += type.argPackAdvance; return value; });
    const rv = kind === 1 ? new func(...values) : func.call(...(kind === 0 ? [obj] : []), ...values);
    if (!retType.isVoid) return returnValue(retType, destructorsRef, rv);
  };
}
";

#[cfg(test)]
mod tests;
