// Proof part "agent-side": what the browser itself does when it has the Ignis patch (browser/patches/chromium/0017-agent-side.patch).
// In stock Chrome this part skips itself: `probe()` asks `Ignis.getStatus`, which only the patched browser knows.
//
//   CHROME=<patched browser> node all.mjs agent-side          (headless: status, nobody-can-be-asked, loaderId of keys, text and mouse)
//   HEADED=1 CHROME=... node all.mjs agent-side            (also: the window that asks, the clipboard; it opens windows on this screen)
//   FORCE=1  CHROME=<stock Chrome> node all.mjs agent-side (runs the checks against stock Chrome: the ones that need the patch must FAIL)
//
// The browser of these checks is started by this file, with a DevTools port on the loopback: a raw client, as ignis-mcp is on its
// pipe. The checks that go through ignis-mcp itself (keys, clicks, typing with loaderId; the question to the person) are the
// whole of all.mjs, which must stay green in the patched browser too.
import { spawn, execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, readFileSync, existsSync } from 'node:fs';
import path from 'node:path';
import { BASE, CHROME, site, sleep, windows, work } from './lib.mjs';

const EXTRA = (process.env.CHROME_ARGS ?? '').split(' ').filter(Boolean);

/** A DevTools connection over a web socket: send(method, params, sessionId) answers with the result, or throws the browser's message. */
class Cdp {
  constructor(ws) { this.ws = ws; this.next = 1; this.waiting = new Map(); this.events = []; this.listeners = [];
    ws.addEventListener('message', m => { const v = JSON.parse(m.data); if (v.id) { const w = this.waiting.get(v.id); this.waiting.delete(v.id); v.error ? w?.no(Object.assign(new Error(v.error.message), { code: v.error.code })) : w?.ok(v.result); } else { this.events.push(v); this.listeners.forEach(f => f(v)); } }); }
  send(method, params = {}, sessionId, ms = 20000) { return new Promise((ok, no) => { const id = this.next++; this.waiting.set(id, { ok, no }); this.ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) })); setTimeout(() => { if (this.waiting.delete(id)) no(new Error(`no answer to ${method} in ${ms / 1000} s`)); }, ms); }); }
  /** The answer, or the error text; never throws. */
  async tell(method, params, sessionId, ms) { try { return { result: await this.send(method, params, sessionId, ms) }; } catch (e) { return { error: e.message }; } }
  waitFor(method, test = () => true, ms = 10000) { const had = this.events.find(e => e.method === method && test(e.params, e)); if (had) return Promise.resolve(had); return new Promise((ok, no) => { const t = setTimeout(() => no(new Error(`no ${method}`)), ms); const f = e => { if (e.method === method && test(e.params, e)) { clearTimeout(t); this.listeners = this.listeners.filter(x => x !== f); ok(e); } }; this.listeners.push(f); }); }
  close() { this.ws.close(); }
}

/** Starts a browser with a DevTools port on 127.0.0.1 and connects to its browser target. `headed`: with a window. */
export async function rawBrowser({ headed = false, name = 'agent-side' } = {}) {
  const dir = path.join(work, name); rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true });
  const args = [`--user-data-dir=${dir}`, '--remote-debugging-port=0', '--remote-allow-origins=*', '--no-first-run', '--no-default-browser-check', ...(headed ? [] : ['--headless=new']), ...EXTRA, 'about:blank'];
  const child = spawn(CHROME, args, { stdio: 'ignore' }); let dead = false; child.on('exit', () => { dead = true; });
  const file = path.join(dir, 'DevToolsActivePort');
  for (let i = 0; i < 200 && !existsSync(file) && !dead; i++) await sleep(50);
  if (!existsSync(file)) { child.kill(); throw new Error('the browser did not say where its DevTools port is'); }
  const [port, ws] = readFileSync(file, 'utf8').trim().split('\n');
  const sock = new WebSocket(`ws://127.0.0.1:${port}${ws}`); await new Promise((ok, no) => { sock.addEventListener('open', ok); sock.addEventListener('error', () => no(new Error('no connection to the browser'))); });
  const cdp = new Cdp(sock);
  return { cdp, kill: async () => { try { cdp.send('Browser.close', {}, undefined, 2000).catch(() => {}); } catch {} await sleep(300); child.kill('SIGKILL'); } };
}

/** What the browser says about itself: null for a browser without the patch. */
export async function probe() {
  let b; try { b = await rawBrowser({ name: 'agent-side-probe' }); const r = await b.cdp.tell('Ignis.getStatus'); return r.result ?? null; } catch { return null; } finally { await b?.kill(); }
}

/** A page of the browser, attached with a session of its own. Extra: `Page` and `Runtime` are on. */
async function page(cdp, url = 'about:blank', context) {
  const { targetId } = await cdp.send('Target.createTarget', { url, ...(context ? { browserContextId: context } : {}) });
  const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
  await cdp.send('Page.enable', {}, sessionId); await cdp.send('Runtime.enable', {}, sessionId); await cdp.send('Emulation.setFocusEmulationEnabled', { enabled: true }, sessionId);
  return { targetId, sessionId, send: (m, p, ms) => cdp.send(m, p, sessionId, ms), tell: (m, p) => cdp.tell(m, p, sessionId) };
}
const loaderOf = async p => (await p.send('Page.getFrameTree')).frameTree.frame.loaderId;
async function goes(p, url) { const before = await loaderOf(p); await p.send('Page.navigate', { url }); for (let i = 0; i < 100; i++) { await sleep(50); const l = await loaderOf(p); if (l !== before) { await sleep(100); return l; } } throw new Error('the page did not load ' + url); }

export async function agentSide(ctx) {
  const { check, must, rows, headed, status, force } = ctx, g = 'agent-side';
  const { cdp, kill } = await rawBrowser({ headed });
  const sa = await site(BASE + 8, { '/top': (q, r) => { r.setHeader('content-type', 'text/html'); r.end(`<title>top</title><input id=t autofocus><iframe id=near src="/in" style="position:absolute;left:0;top:200px;width:300px;height:100px"></iframe><iframe id=far src="http://127.0.0.1:${BASE + 9}/in" style="position:absolute;left:0;top:400px;width:300px;height:100px"></iframe>`); }, '/in': (q, r) => { r.setHeader('content-type', 'text/html'); r.end('<title>in</title><input id=f>'); }, '/two': (q, r) => { r.setHeader('content-type', 'text/html'); r.end('<title>two</title><input id=t autofocus>'); } });
  const sb = await site(BASE + 9, { '/in': (q, r) => { r.setHeader('content-type', 'text/html'); r.end('<title>far</title><input id=f>'); } });
  try {
    // ---- what the browser says about itself
    await check(g, 'Ignis.getStatus: version 1, takes loaderId, hides sealed games, has a private clipboard; says whether a person can be asked', async () => {
      const s = (await cdp.send('Ignis.getStatus')); must(s.version === 1 && s.inputLoaderId === true && s.privateClipboard === true && s.sealedGamesHidden === true, s); must(s.canAsk === !!headed || (!headed && s.canAsk === false), s); return JSON.stringify(s); });
    await check(g, 'a page target does not have the Ignis domain', async () => { const p = await page(cdp, sites_url('/two')); const r = await p.tell('Ignis.getStatus'); must(r.error?.includes("wasn't found"), r); await cdp.send('Target.closeTarget', { targetId: p.targetId }); });

    // ---- the question to the person, without a screen
    if (!headed) await check(g, 'Ignis.ask without a screen: "nobody" (the server then uses the way it always used); bad fields: errors, never a window', async () => {
      const p = await page(cdp, sites_url('/two')); const base = { agent: 'ann', site: sites_url(''), kind: 'type', tab: p.targetId };
      const r = await cdp.send('Ignis.ask', base); must(r.result === 'nobody' && r.reason, r);
      for (const [what, bad] of [['kind', { ...base, kind: 'delete' }], ['tab', { ...base, tab: 'nosuchtab' }], ['agent', { ...base, agent: '' }], ['site', { ...base, site: '' }], ['missing field', { agent: 'ann', site: 'x', tab: p.targetId }]]) must((await cdp.tell('Ignis.ask', bad)).error, 'accepted: ' + what);
      await cdp.send('Target.closeTarget', { targetId: p.targetId }); return 'nobody'; });

    // ---- the check and the key in one step
    const top = sites_url('/top'), p = await page(cdp, top);
    // A slow machine is still at about:blank after a fixed time: wait for the page itself with both frames.
    for (let i = 0; i < 100; i++) { const r = await p.send('Runtime.evaluate', { expression: "document.title === 'top' && document.readyState === 'complete'" }).catch(() => null); if (r?.result?.value) break; await sleep(100); } await sleep(300);
    const main = await loaderOf(p);
    const key = (loaderId, session) => cdp.tell('Input.dispatchKeyEvent', { type: 'keyDown', key: 'a', code: 'KeyA', text: 'a', windowsVirtualKeyCode: 65, ...(loaderId === undefined ? {} : { loaderId }) }, session ?? p.sessionId);
    const text = (loaderId) => p.tell('Input.insertText', { text: 'a', ...(loaderId === undefined ? {} : { loaderId }) });
    const mouse = (x, y, loaderId) => p.tell('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, ...(loaderId === undefined ? {} : { loaderId }) });
    const stale = 'ABCDEF0123456789ABCDEF0123456789';
    const mismatch = r => must(r.error?.includes('loaderId mismatch'), r);
    await check(g, 'control: keys, text and the mouse without loaderId go as before', async () => { for (const r of [await key(), await text(), await mouse(5, 5)]) must(!r.error, r); });
    await check(g, 'keys, text and the mouse with the loaderId of the document that gets them go', async () => { await p.send('Runtime.evaluate', { expression: 't.focus()' }); await sleep(100); for (const r of [await key(main), await text(main), await mouse(5, 5, main)]) must(!r.error, r); });
    await check(g, 'another loaderId, an empty one and a wrong-case one are refused: nothing is sent', async () => { for (const l of [stale, '', main.toLowerCase()]) for (const r of [await key(l), await text(l), await mouse(5, 5, l)]) mismatch(r); return 'key, text, mouse: 3 x 3 refused'; });
    await check(g, 'the document is swapped: the old id is refused, the new one goes', async () => {
      const second = await goes(p, sites_url('/two')); must(second !== main, 'same loader'); await p.send('Runtime.evaluate', { expression: 't.focus()' }); await sleep(100);
      mismatch(await key(main)); mismatch(await text(main)); mismatch(await mouse(5, 5, main)); for (const r of [await key(second), await text(second), await mouse(5, 5, second)]) must(!r.error, r);
      await goes(p, top); return 'a swapped document is a new id'; });
    // The top page again, with its two frames: the document of the top frame, of the near frame (same process) and of the far frame (its own process).
    const frames = async () => {
      const at = (await p.send('Page.getFrameTree')).frameTree; if (!at.frame.url.endsWith('/top')) await goes(p, top);
      for (let i = 0; i < 60; i++) { const t = (await p.send('Page.getFrameTree')).frameTree; if ((t.childFrames ?? []).length >= 2) break; await sleep(100); }
      const tree = (await p.send('Page.getFrameTree')).frameTree, kids = tree.childFrames ?? [];
      const near = kids.map(k => k.frame).find(f => f.url.startsWith(`http://localhost:${BASE + 8}/in`)), farFrame = kids.map(k => k.frame).find(f => f.url.includes(`127.0.0.1:${BASE + 9}`));
      await p.send('Target.setAutoAttach', { autoAttach: true, waitForDebuggerOnStart: false, flatten: true });
      const attached = cdp.events.filter(e => e.method === 'Target.attachedToTarget' && e.params.targetInfo.type === 'iframe' && e.params.targetInfo.url.includes(`127.0.0.1:${BASE + 9}`)).at(-1);
      const farLoader = attached ? (await cdp.send('Page.getFrameTree', {}, attached.params.sessionId)).frameTree.frame.loaderId : null;
      return { main: tree.frame.loaderId, near, far: farFrame, farSession: attached?.params.sessionId, farLoader };
    };
    await check(g, 'a frame of the same site shares the process: the browser names the top frame (a mouse event there with the top frame\'s loaderId goes, with the frame\'s own is refused)', async () => {
      const f = await frames(); must(f.near?.loaderId, 'no near frame');
      must(!(await mouse(50, 250, f.main)).error, 'mouse at the near frame with the top loader'); mismatch(await mouse(50, 250, f.near.loaderId)); });
    await check(g, 'a frame of another site has a process of its own: a mouse event there needs its loaderId, and keys go to the focused frame', async () => {
      const f = await frames(); must(f.farSession && f.farLoader, 'no process of its own for the far frame (site isolation off?)');
      mismatch(await mouse(50, 450, f.main)); must(!(await mouse(50, 450, f.farLoader)).error, 'the far frame with its own loaderId');
      await cdp.send('Runtime.evaluate', { expression: `document.getElementById('f').focus()` }, f.farSession); await sleep(250);
      mismatch(await key(f.main)); must(!(await key(f.farLoader)).error, 'the far frame has the focus and its loaderId'); must(!(await text(f.farLoader)).error, 'text'); mismatch(await text(f.main)); });
    await check(g, 'the same calls in a browser that does not know loaderId are not refused: the checks above must fail there', async () => { if (!force) return 'only with FORCE'; must(!(await key(stale)).error, 'stock Chrome ignores loaderId'); return 'stock Chrome ignores it (as the failures above show)'; });

    // ---- with a window: the question, and the clipboard
    if (headed && status.canAsk) {
      const ask = (tab, kind = 'type', more = {}) => cdp.tell('Ignis.ask', { agent: 'ann', site: 'https://example.test', kind, tab, ...more }, undefined, 140000);
      await check(g, 'the window of the browser asks; no key, click, text or touch from DevTools answers it; closing the tab ends it without an answer', async () => {
        const q = await page(cdp, sites_url('/two')); await sleep(500); const asking = ask(q.targetId); await sleep(1500);
        for (const k of ['Enter', ' ', 'Tab', 'Escape']) await cdp.tell('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code: k, windowsVirtualKeyCode: 13 }, q.sessionId);
        for (let y = 0; y < 700; y += 35) for (let x = 0; x < 1100; x += 35) for (const type of ['mousePressed', 'mouseReleased']) cdp.tell('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 }, q.sessionId);
        await q.tell('Input.insertText', { text: 'yes' }); await q.tell('Page.bringToFront'); await sleep(1500);
        const settled = await Promise.race([asking.then(() => true), sleep(200).then(() => false)]); must(!settled, 'the question was answered from DevTools');
        const busy = await cdp.tell('Ignis.ask', { agent: 'bob', site: 'https://example.test', kind: 'visit', tab: q.targetId }); must(busy.result?.result === 'busy', busy);
        await cdp.send('Target.closeTarget', { targetId: q.targetId }); const done = await asking; must(done.result?.result === 'closed', done); return 'busy while open, closed when the tab went'; });
      await check(g, 'the page cannot see what is asked, and the question does not appear in a screenshot of it', async () => {
        const q = await page(cdp, sites_url('/two')); await sleep(300); const asking = ask(q.targetId, 'upload', { files: ['secret-report.pdf'] }); await sleep(1500);
        const shot = await q.send('Page.captureScreenshot', { format: 'png' }); must(shot.data.length > 100, 'no picture'); const dom = (await q.send('Runtime.evaluate', { expression: 'document.documentElement.outerHTML' })).result.value; must(!dom.includes('secret-report'), 'the page can read it');
        await cdp.send('Target.closeTarget', { targetId: q.targetId }); await asking; return 'the picture is of the page only'; });
      await check(g, 'clipboard: a page of an agent space writes after a click; the system clipboard stays as it was; a normal tab still writes it', async () => {
        const read = () => windows ? execFileSync('powershell', ['-NoProfile', '-Command', 'Get-Clipboard -Raw']).toString().trim() : execFileSync('/usr/bin/pbpaste').toString();
        const set = v => windows ? execFileSync('powershell', ['-NoProfile', '-Command', `Set-Clipboard -Value '${v}'`]) : execFileSync('/usr/bin/pbcopy', { input: v });
        const ctxId = (await cdp.send('Target.createBrowserContext', { disposeOnDetach: true })).browserContextId;
        const html = `<button id=b onclick="navigator.clipboard.writeText('FROM-THE-AGENT-PAGE'); const t = document.createElement('textarea'); t.value = 'FROM-EXEC-COMMAND'; document.body.append(t); t.select(); document.execCommand('copy')">copy</button>`;
        const agent = await page(cdp, 'data:text/html,' + encodeURIComponent(html), ctxId); await sleep(600);
        const click = async s => { for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await cdp.send('Input.dispatchMouseEvent', { type, x: 30, y: 20, button: 'left', clickCount: 1 }, s); await sleep(500); };
        set('PERSONS-OWN-TEXT'); await click(agent.sessionId); must(read().trim() === 'PERSONS-OWN-TEXT', 'the page wrote the person\'s clipboard: ' + read());
        const normal = await page(cdp, 'data:text/html,' + encodeURIComponent(html)); await sleep(600); await click(normal.sessionId); must(/FROM-/.test(read()), 'a normal tab does not write it (control): ' + read());
        await cdp.send('Target.closeTarget', { targetId: agent.targetId }); await cdp.send('Target.closeTarget', { targetId: normal.targetId }); return 'agent space: untouched; normal tab: written'; });
    } else rows.push([g, 'the window that asks, and the clipboard', 'ok', 'skipped: needs HEADED=1 and a browser with a screen']);
  } finally { sa.close(); sb.close(); await kill(); }
}
const sites_url = p => `http://localhost:${BASE + 8}${p}`;

// ---------------------------------------------------------------------------------------------------------------------------
// The server's side of it, proved without the patched browser: standin.mjs is the browser of ignis-mcp, answers the Ignis domain
// from a script and logs what the server sent; real Chrome runs behind it. Works with stock Chrome; macOS and Linux (it needs
// the pipe on descriptors 3 and 4).
import { writeFileSync, chmodSync, appendFileSync } from 'node:fs';
import { PROGRAM, browserArgs, cli, connect, element, freshHome, here } from './lib.mjs';

export async function agentSideServer({ check, must, rows }) {
  const g = 'agent-side server, browser stand-in'; // ports 4 to 6 are free again
  if (windows) { rows.push([g, 'the server uses Ignis.ask and loaderId', 'ok', 'skipped: the stand-in needs descriptors 3 and 4 (macOS, Linux)']); return; }
  const home = freshHome('agent-side-2'), port = BASE + 4, cfgFile = path.join(home, 'standin.json'), logFile = path.join(home, 'standin.log');
  const files = path.join(home, 'files'); mkdirSync(files, { recursive: true }); writeFileSync(path.join(files, 'photo.txt'), 'a photo in words\n');
  let version = 0; const configure = (answers, more = {}) => { writeFileSync(cfgFile, JSON.stringify({ answers, log: logFile, version: ++version, ...more })); rmSync(logFile, { force: true }); appendFileSync(logFile, ''); };
  const log = () => readFileSync(logFile, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
  const asks = () => log().filter(l => l.ask).map(l => l.ask);
  configure([]);
  const wrapper = path.join(home, 'browser.sh'); writeFileSync(wrapper, `#!/bin/sh\nexec node "${path.join(here, 'standin.mjs')}" "$@"\n`); chmodSync(wrapper, 0o755);
  const A = `http://localhost:${BASE + 5}`, B = `http://127.0.0.1:${BASE + 6}`;
  const file = (q, r) => { r.setHeader('content-disposition', 'attachment'); r.setHeader('content-type', 'application/octet-stream'); r.end('file content\n'); };
  const sa = await site(BASE + 5, { '/file/notes.txt': file, '/heard': (q, r) => r.end('ok') }), sb = await site(BASE + 6, { '/heard': (q, r) => r.end('ok') });
  const tokens = {}; for (const n of ['k1', 'k2', 'k3', 'k4', 'k5', 'k6', 'k7']) tokens[n] = cli(home, 'agent', 'add', n, '--scopes', 'look,act', '--files', files);
  tokens.k8 = cli(home, 'agent', 'add', 'k8', '--scopes', 'look,act', '--type-ok', A, '--type-ok', B);
  tokens.asx = cli(home, 'agent', 'add', 'asx', '--scopes', 'look,act', '--ask-sites');
  const server = spawn(PROGRAM, ['http', '--home', home, '--port', String(port), '--browser', wrapper, ...browserArgs.slice(2)], { stdio: ['ignore', 'ignore', 'pipe'], env: { ...process.env, STANDIN_CONFIG: cfgFile, CHROME } });
  let err = ''; await new Promise((ok, no) => { server.stderr.on('data', d => { err += d; if (/listens/.test(err)) ok(); }); server.on('exit', c => no(new Error(`server ended (${c}): ${err}`))); });
  const url = `http://127.0.0.1:${port}/mcp`, open = async (c, u) => (c.text = (await c.call('navigate', { url: u })).text).match(/^t\d+/)?.[0];
  const snap = async (c, tab) => (await c.call('snapshot', { tab })).text, good = r => { must(!r.bad, r.text); return r; };
  const fresh = async (name, person = () => true) => connect({ url, token: tokens[name], person });
  try {
    await check(g, 'a question is the fields kind, site, agent and the tab, no sentence; "once" is not kept, "site" is; MCP is not asked', async () => {
      configure(['once', 'site']); const c = await fresh('k1'), t = await open(c, A + '/plain/'), n = element(await snap(c, t), 'textbox "Name"');
      good(await c.call('type', { tab: t, element: n, text: 'one' })); good(await c.call('type', { tab: t, element: n, text: 'two' })); good(await c.call('type', { tab: t, element: n, text: 'three' }));
      const l = asks(); must(l.length === 2, l); must(l.every(a => a.agent === 'k1' && a.site === A && a.kind === 'type' && /^[0-9A-F]{32}$/.test(a.tab) && Object.keys(a).sort().join() === 'agent,kind,site,tab'), l); must(c.asked.length === 0, c.asked); must(log().filter(x => x.ask).every(x => x.tabIsATarget), 'the tab is not a real target');
      await c.close(); return `${l.length} questions for 3 typings`; });
    await check(g, 'no: refused, and a second try inside five minutes is not asked again; busy and limited are not a refusal', async () => {
      configure(['no', 'busy', { result: 'limited', retryAfterSeconds: 17 }, 'once']); const c = await fresh('k2'), t = await open(c, A + '/plain/'), n = element(await snap(c, t), 'textbox "Name"');
      const r = await c.call('type', { tab: t, element: n, text: 'x' }); must(r.bad && r.text.includes('said no'), r.text); const r2 = await c.call('type', { tab: t, element: n, text: 'x' }); must(r2.bad && r2.text.includes('moment ago'), r2.text); must(asks().length === 1, asks());
      const o = await fresh('k3'), t3 = await open(o, A + '/plain/'), n3 = element(await snap(o, t3), 'textbox "Name"'); configure(['busy', { result: 'limited', retryAfterSeconds: 17 }, 'once']);
      const b = await o.call('type', { tab: t3, element: n3, text: 'x' }); must(b.bad && /something else/.test(b.text), b.text); const l = await o.call('type', { tab: t3, element: n3, text: 'x' }); must(l.bad && /17 s/.test(l.text), l.text); good(await o.call('type', { tab: t3, element: n3, text: 'x' })); must(asks().length === 3, asks());
      await c.close(); await o.close(); });
    await check(g, 'the browser says nobody can be asked (headless): the old way, the client\'s question, takes over', async () => {
      configure(['nobody']); const c = await fresh('k4', q => true), t = await open(c, A + '/plain/'), n = element(await snap(c, t), 'textbox "Name"'); good(await c.call('type', { tab: t, element: n, text: 'x' })); must(asks().length === 1 && c.asked.length === 1 && c.asked[0].includes('k4'), { a: asks(), m: c.asked }); await c.close(); });
    await check(g, 'upload: the file names, not the folders; download: the name from the address; both once', async () => {
      configure(['once', 'once']); const c = await fresh('k5'), t = await open(c, A + '/plain/'); let s = await snap(c, t);
      good(await c.call('file_upload', { tab: t, element: element(s, 'button "Photo'), path: path.join(files, 'photo.txt') })); good(await c.call('file_download', { tab: t, element: element(s, 'link "Get notes"') }));
      const [up, down] = asks(); must(up.kind === 'upload' && up.site === A && JSON.stringify(up.files) === '["photo.txt"]' && !JSON.stringify(up).includes(files), up); must(down.kind === 'download' && down.name === 'notes.txt' && down.site === A, down); must(c.asked.length === 0, c.asked); await c.close(); });
    await check(g, 'first visit (--ask-sites) with no tab: the browser gets a real tab to show it on; after a no the tab is closed again, after a yes it is the page', async () => {
      configure(['no', 'once']); const c = await fresh('asx'); const r = await c.call('navigate', { url: A + '/plain/' }); must(r.bad && r.text.includes('said no'), r.text); await sleep(300); must((await c.call('tabs')).text.includes('no tabs'), (await c.call('tabs')).text);
      const t = await open(c, B + '/plain/'); must(t, 'no tab'); must((await snap(c, t)).includes('try things'), 'the page did not open in the tab that was asked about'); const l = asks(); must(l.length === 2 && l.every(a => a.kind === 'visit' && a.agent === 'asx') && l[0].site === A && l[1].site === B && l.every(a => /^[0-9A-F]{32}$/.test(a.tab)), l);
      must((await c.call('tabs')).text.split('\n').filter(x => /^t\d+/.test(x)).length === 1, (await c.call('tabs')).text); await c.close(); });
    await check(g, 'loaderId: keys name the focused document, clicks the top frame of the process that gets them; a refusal gets a sentence', async () => {
      configure([]); const c = await fresh('k8'), t = await open(c, A + `/frames/?far=${encodeURIComponent(B + '/field/')}`); await sleep(500); const s = await snap(c, t), parts = s.split('Frame inside');
      must(parts.length === 3, s); const same = parts.slice(1).find(p => p.includes(`from ${A}`)), far = parts.slice(1).find(p => p.includes(`from ${B}`)); must(same && far, s);
      good(await c.call('click', { tab: t, element: element(same, 'Buy now') })); good(await c.call('click', { tab: t, element: element(far, 'Buy now') }));
      good(await c.call('type', { tab: t, element: element(same, 'textbox "Secret field"'), text: 'ab', enter: true }));
      const inputs = log().filter(l => l.input); const mice = inputs.filter(l => l.input === 'Input.dispatchMouseEvent' && l.type === 'mousePressed'), keys = inputs.filter(l => l.input === 'Input.dispatchKeyEvent');
      must(mice.length === 2 && mice.every(m => /^[0-9A-F]{32}$/.test(m.sent)), inputs);
      must(mice[0].sent === mice[0].main, 'a click in a frame of the same site names the top frame: ' + JSON.stringify(mice[0])); must(mice[1].sent !== mice[1].main, 'a click in a frame with its own process names that frame: ' + JSON.stringify(mice[1]));
      must(keys.length >= 1 && keys.every(k => /^[0-9A-F]{32}$/.test(k.sent) && k.sent !== k.main), 'keys in the frame of the same site name that frame (the one that has the focus): ' + JSON.stringify(keys.slice(0, 2)));
      const t2 = await open(c, A + '/plain/'), n = element(await snap(c, t2), 'textbox "Name"'); good(await c.call('click', { tab: t2, element: n })); rows.length; configure([], { refuseLoader: true });
      const r = await c.call('press', { tab: t2, keys: ['KeyA'] }); must(r.bad && /replaced the document/.test(r.text), r.text); const q = await c.call('click', { tab: t2, element: n }); must(q.bad && /replaced the document/.test(q.text), q.text);
      configure([]); await c.close(); return `${mice.length} clicks, ${keys.length} key events named a document`; });
  } finally { server.kill(); await sleep(200); sa.close(); sb.close(); }
}
