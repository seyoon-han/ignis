// Proof of the proof: takes one defence out of ignis-mcp at a time (in a copy) and checks that all.mjs notices.
// node mutants.mjs FOLDER [TEXT]   (an empty folder for the copy; needs cargo; about fifteen minutes; TEXT: only defences with this text)
import { cpSync, readFileSync, writeFileSync, symlinkSync, existsSync } from 'node:fs'; import path from 'node:path'; import { spawnSync } from 'node:child_process'; import { here } from './lib.mjs';
const to = path.resolve(process.argv[2]), src = path.join(here, '..');
const M = [ // file, text, replacement, part of all.mjs, line that must fail
  ['js/gpu.js', "  wrap('GPUAdapter', 'requestDevice',", "  wrap('GPURenderPassEncoder', 'draw', o => function (...a) { const t = now(), r = o.apply(this, a); counts.draws = (counts.draws ?? 0) + now() - t; return r; });\n  wrap('GPUAdapter', 'requestDevice',", 'cost', 'script time of a frame'], // every draw call timed while watching; only counting them costs less than the row allows
  ['mark.rs', 'let name = random(1);', 'let name = "0".repeat(32);', 'hostile', '1 fake end'],
  ['mark.rs', 'if hidden {', 'if false && hidden {', 'hostile', '2 orders in invisible'],
  ['mark.rs', 'text.split_whitespace().collect::<Vec<_>>().join(" ")', 'text.to_string()', 'hostile', '3 a label and a console'],
  ['page.rs', 'if r["hit"] != true {', 'if false {', 'hostile', '4 invisible frame'],
  ['tools.rs', '!= true || call.focused(&page)?.id != t.frame.id', '== Value::Null', 'hostile', '5 focus moved'],
  ['page.rs', 'sp.refused.get(key).is_some_and(', 'sp.refused.get("").is_some_and(', 'hostile', '6 text to a new site'],
  ['tools.rs', "url.contains(['?', '#', '@']) || path.len() > 60", 'path.len() > 6000', 'hostile', '7 address that carries'],
  ['space.rs', '"behavior": "deny"', '"downloadPath": self.home.join("stray"), "behavior": "allow"', 'hostile', '8 download by itself', 'send("", "Browser.cancelDownload", json!({"guid": guid}));', ''],
  ['space.rs', 'if d.origin == origin {', 'if true {', 'hostile', '9 allowed download'],
  ['tools.rs', '.any(|d| path.starts_with(d))', '.any(|_| true)', 'hostile', '10 page asks for a private file'],
  ['space.rs', 'MAX_TABS: usize = 20', 'MAX_TABS: usize = 500', 'hostile', '11 flood'],
  ['space.rs', 'send(session, "Page.handleJavaScriptDialog", json!({"accept": leave}));', '', 'hostile', '12 thirty'],
  ['tools.rs', 'if frame.origin.as_deref() != origin_of(site).as_deref() || frame.origin.is_none() {', 'if false {', 'page tools', 'passed off'],
  ['tools.rs', '.find(|t| short(&t.id) == id)', '.find(|t| short(&t.id) == id || t.def["name"] == "add")', 'page tools', 'swapped'],
  ['http.rs', 'if heads.contains_key("origin") {', 'if false {', 'clients', 'foreign Origin'],
  ['http.rs', 'if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {', 'if false {', 'clients', 'foreign Host'],
  ['config.rs', 'a.len() == b.len() &&', 'b.is_empty() || a.len() == b.len() &&', 'clients', 'no token'],
  ['page.rs', 'Some(t) if t.agent == self.agent.name =>', 'Some(_) =>', 'clients', "another agent's tab"],
  ['page.rs', 'if self.agent.scopes.contains(&scope) {', 'if true {', 'clients', 'look-only'],
  ['trace.rs', '.filter(|c| frames.contains(&c.1))', '.filter(|_| true)', 'clients', "one agent's long call"],
  ['mcp.rs', '&& t.call == same_call', '', 'clients', 'forged'],
  ['mcp.rs', '.filter(|t| t.agent == agent.name && ', '.filter(|t| ', 'clients', 'forged'],
  ['http.rs', 'all.get_mut(sid).filter(|s| s.agent == agent.name)', 'all.get_mut(sid)', 'clients', '2025 session'],
  ['tools.rs', 'if in_profile && !call.agent.profile {', 'if false {', 'clients', "the person's profile"],
  ['space.rs', 'guard: Mutex::new(guard(child.id()))', 'guard: Mutex::new(None)', 'end', 'killed hard'],
  // The defences added after the attack
  ['cdp.rs', 'serde_json::from_slice(&mend_surrogates(buf)).ok()', 'None', 'limits', 'lone surrogate'],
  ['cdp.rs', 'MAX_MESSAGE: usize = 32 << 20', 'MAX_MESSAGE: usize = 4096 << 20', 'limits', 'console line of 128 MB'],
  ['space.rs', 'def: small(def, 1500, 8)', 'def: def.clone()', 'limits', '150 tools'],
  ['picture.rs', 'json!(MAX_PICTURE)])', 'json!(usize::MAX >> 4)])', 'limits', 'picture of a 16000', 'if n <= MAX_PICTURE {', 'if true {'], // two layers: the canvas script and, for a canvas it cannot read, the screenshot
  ['tools.rs', 'let to = call.focused(&call.page()?)?;', 'let to = call.focused(page)?;', 'limits', 'frame swapped', 'if !same(&to, &now) {', 'if false {'],
  ['tools.rs', '    if let Some(t) = &target {\n        still_there(call, &page, t, (x, y))?;\n    }\n    for c in 1..=count {', '    for c in 1..=count {', 'limits', 'a cover that appears'],
  ['space.rs', 'if kind == Kind::Page && held_to_sites {', 'if false {', 'limits', 'a redirect to another site', 'if url != "about:blank" && at.as_ref()', 'if false && at.as_ref()'],
  ['http.rs', 'const MAX_ANON: usize = 32;', 'const MAX_ANON: usize = 100000;', 'limits', '70 unfinished'],
  ['http.rs', 'const MAX_PER_AGENT: usize = 16;', 'const MAX_PER_AGENT: usize = 100000;', 'limits', '70 unfinished'],
  ['space.rs', 'd.guid.is_none() && d.tab == tab_name', 'd.guid.is_none()', 'limits', 'a second tab of the agent'],
  ['mcp.rs', '_ if agent.ask_os => crate::config::os_ask(&question.text),', '', 'limits', '--ask-os'],
  ['mcp.rs', 'if now != g.1 && let Ok(list)', 'if false && let Ok(list)', 'limits', 'added or removed'],
  ['tools.rs', 'if call.agent.ask_sites {', 'if false {', 'limits', '--ask-sites'],
  ['main.rs', 'x.name.eq_ignore_ascii_case(&name)', 'false', 'limits', 'differ only in case'],
  ['config.rs', 'options.create(true).append(true).read(true);\n    #[cfg(unix)]\n    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);', 'options.create(true).append(true).read(true);\n    #[cfg(unix)]\n    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o644);', 'limits', 'files of the server'],
  // The browser asks, and keys and clicks name their document (checked with the stand-in browser, standin.mjs)
  ['mcp.rs', 'match browser.ask_person(&agent.name, question, target) {', 'match Said::Nobody {', 'agent-side server', 'a question is the fields'],
  ['ask.rs', '"once" => Said::Once,', '"once" => Said::Site,', 'agent-side server', 'a question is the fields'],
  ['page.rs', 'Asked::No => {\n                self.refuse(key);', 'Asked::No => {\n                ', 'agent-side server', 'no: refused'],
  ['ask.rs', '"nobody" => Said::Nobody,', '"nobody" => Said::Closed,', 'agent-side server', 'the browser says nobody'],
  ['tools.rs', 'question.files = vec![path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()];', 'question.files = vec![path.display().to_string()];', 'agent-side server', 'upload: the file names'],
  ['tools.rs', '.inspect_err(|_| call.close_opened())?;\n    let in_profile', '?;\n    let in_profile', 'agent-side server', 'first visit'],
  ['page.rs', 'if self.b.caps().loader_id && !to.loader.is_empty() {', 'if false {', 'agent-side server', 'loaderId: keys'],
  ['page.rs', 'if let Some(loader) = frame.and_then(|f| self.hit_loader(page, f)) {', 'if let Some(loader) = frame.and_then(|f| self.hit_loader(page, f)).filter(|_| false) {', 'agent-side server', 'loaderId: keys'],
  ['page.rs', 'Some(up) if up.session == f.session => f = up,', 'Some(up) if true => f = up,', 'agent-side server', 'loaderId: keys'],
  ['page.rs', 'Some(up) if up.session == f.session => f = up,', 'Some(up) if false && up.session == f.session => f = up,', 'agent-side server', 'loaderId: keys'],
  ['page.rs', '"the page replaced the document that was meant while the input was on its way, so the browser did not deliver it".into()', 'e', 'agent-side server', 'loaderId: keys'],
];
if (existsSync(path.join(to, 'src'))) throw new Error('the folder is not empty');
cpSync(src, to, { recursive: true, filter: f => !/node_modules|\/target$/.test(f) }); symlinkSync(path.join(here, 'node_modules'), path.join(to, 'prove/node_modules'));
const env = { ...process.env, CARGO_TARGET_DIR: path.join(to, 'target'), IGNIS_MCP: path.join(to, 'target/release/ignis-mcp'), TEST_ASK: '1' }; let missed = 0;
const list = M.filter(m => !process.argv[3] || m.join(' ').includes(process.argv[3]));
for (const [file, a, b, part, line, a2, b2] of list) {
  const f = path.join(to, 'src', file), was = readFileSync(f, 'utf8'); let now = was.replace(a, b); if (a2) now = now.replace(a2, b2);
  const say = r => { if (r !== 'noticed') missed++; console.log(`${r.padEnd(12)} | ${file}: ${a.slice(0, 70)} | ${part}: ${line}`); };
  if (now === was) { say('NOT FOUND'); continue; }
  writeFileSync(f, now); const c = spawnSync('cargo', ['build', '--release', '--quiet', '--features', 'test-ask'], { cwd: to, env }); 
  if (c.status) say('NO BUILD'); else { const o = spawnSync('node', ['all.mjs', part], { cwd: path.join(to, 'prove'), env, timeout: 200000 }).stdout.toString(); const l = o.split('\n').find(l => l.includes(line)); say(!l ? 'NO RUN' : l.includes('| FAIL |') ? 'noticed' : 'MISSED'); if (l) console.log('             ' + l.replace(/ +/g, ' ').slice(0, 220)); }
  writeFileSync(f, was);
}
console.log(`\n${list.length - missed} of ${list.length} missing defences are noticed`); process.exit(missed ? 1 : 0);
