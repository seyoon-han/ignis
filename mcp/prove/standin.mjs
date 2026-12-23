#!/usr/bin/env node
// A stand-in for a browser with the Ignis patch, to prove the server's side of it without that browser (macOS and Linux).
// ignis-mcp starts this program as its browser (--browser). Behind it runs the real Chrome ($CHROME, stock is fine): every
// DevTools message goes through unchanged, except
//   - the commands of the Ignis domain, which are answered here from the script in $STANDIN_CONFIG:
//       { "status": {...Ignis.getStatus...}, "answers": [ "once" | {result, remembered, reason, retryAfterSeconds, delay} ... ],
//         "refuseLoader": false, "log": "path of a file with one JSON line per event" }
//     (an empty list of answers: "nobody")
//   - Input events that carry `loaderId`: they are logged with the id that Chrome itself gives for the main frame of that page
//     (Page.getFrameTree on the same session), and with "refuseLoader" they are answered with the browser's refusal.
// It answers what the patched browser would; it does not check anything the patched browser checks.
import { spawn } from 'node:child_process';
import fs from 'node:fs';

// The script is read again whenever its "version" changes (the proof writes a new one between its checks).
let cfg = {}, version = null, answers = [];
const load = () => { const c = JSON.parse(fs.readFileSync(process.env.STANDIN_CONFIG, 'utf8')); if (c.version !== version) { cfg = c; version = c.version; answers = [...(c.answers ?? [])]; } };
load();
const log = line => fs.appendFileSync(cfg.log, JSON.stringify(line) + '\n');
const args = process.argv.slice(2).filter(a => a !== '--remote-debugging-pipe');
const chrome = spawn(process.env.CHROME, ['--remote-debugging-pipe', ...args], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });
const toChrome = chrome.stdio[3], fromChrome = chrome.stdio[4];
const fromServer = fs.createReadStream(null, { fd: 3, autoClose: false }), toServer = fs.createWriteStream(null, { fd: 4, autoClose: false });
const send = (stream, v) => stream.write(Buffer.concat([Buffer.from(typeof v === 'string' ? v : JSON.stringify(v)), Buffer.from([0])]));
const mine = new Map(); // our own questions to Chrome: id -> callback
let ours = 9_000_000;

const ask = (session, method, params) => new Promise(ok => { const id = ours++; mine.set(id, ok); send(toChrome, { id, method, params, ...(session ? { sessionId: session } : {}) }); });
const INPUT = new Set(['Input.dispatchKeyEvent', 'Input.insertText', 'Input.dispatchMouseEvent']);

async function fromTheServer(text) {
  load();
  let m; try { m = JSON.parse(text); } catch { return send(toChrome, text); }
  if (m.method?.startsWith('Ignis.')) {
    if (m.method === 'Ignis.getStatus') return send(toServer, { id: m.id, result: cfg.status ?? { version: 1, canAsk: true, inputLoaderId: true, privateClipboard: true, sealedGamesHidden: true } });
    if (m.method === 'Ignis.ask') {
      const a = answers.shift() ?? 'nobody', r = typeof a === 'string' ? { result: a } : { ...a };
      const delay = r.delay ?? 0; delete r.delay;
      // The real browser makes the dialog from the fields and nothing else: so does this log, with the target checked to be real.
      const targets = await ask('', 'Target.getTargets', {});
      log({ ask: m.params, tabIsATarget: !!targets.result?.targetInfos?.some(t => t.targetId === m.params.tab) });
      setTimeout(() => send(toServer, { id: m.id, result: r }), delay);
      return;
    }
    return send(toServer, { id: m.id, error: { code: -32601, message: `'${m.method}' wasn't found` } });
  }
  if (INPUT.has(m.method) && m.params?.loaderId !== undefined) {
    const tree = await ask(m.sessionId, 'Page.getFrameTree', {});
    log({ input: m.method, sent: m.params.loaderId, main: tree.result?.frameTree?.frame?.loaderId, type: m.params.type, x: m.params.x, y: m.params.y });
    if (cfg.refuseLoader) return send(toServer, { id: m.id, ...(m.sessionId ? { sessionId: m.sessionId } : {}), error: { code: -32000, message: 'loaderId mismatch: the document that gets this input is not the one the caller named (or the browser cannot tell which it is); nothing was sent' } });
  } else if (INPUT.has(m.method)) {
    log({ input: m.method, sent: null, type: m.params?.type });
  }
  send(toChrome, text);
}

function pump(stream, handle) { let rest = Buffer.alloc(0); stream.on('data', d => { rest = Buffer.concat([rest, d]); for (let i; (i = rest.indexOf(0)) >= 0;) { const one = rest.subarray(0, i).toString(); rest = rest.subarray(i + 1); handle(one); } }); }
pump(fromServer, one => { fromTheServer(one).catch(e => log({ error: String(e) })); });
pump(fromChrome, one => {
  if (one.startsWith('{"id":')) { const id = +one.slice(6, one.indexOf(',', 6)); if (mine.has(id)) { const f = mine.get(id); mine.delete(id); let v; try { v = JSON.parse(one); } catch { v = {}; } return f(v); } }
  send(toServer, one);
});
const end = () => { try { chrome.kill('SIGKILL'); } catch {} process.exit(0); };
fromServer.on('end', end); fromServer.on('close', end); chrome.on('exit', () => process.exit(0));
process.on('SIGTERM', () => { try { chrome.kill('SIGTERM'); } catch {} setTimeout(end, 500); });
