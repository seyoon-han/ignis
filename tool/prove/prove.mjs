// Shows in a real Chromium that packages of `ignis build` install, run, keep saves over an update, and
// are refused after any change. Stock Chrome 159 is enough. Exit code 0: every line is ok.
//
//   node prove.mjs --browser <program> --ignis <ignis> --work <empty folder> [--hidden] [-- <switches>]
//
// --hidden: opens the game without its window, for a session in which macOS cannot start app windows.
// The profile, the keys and the servers are throw-away ones inside the work folder.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import http from 'node:http';
import https from 'node:https';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';
import { Browser, sleep } from './browser.mjs';

const { values: o, positionals: extra } = parseArgs({ allowPositionals: true, options: { browser: { type: 'string' }, ignis: { type: 'string' }, work: { type: 'string' }, hidden: { type: 'boolean' } } });
const work = path.resolve(o.work), example = path.join(import.meta.dirname, '../example'), RUNTIME = '159.0.8154.113';
if (fs.existsSync(work) && fs.readdirSync(work).length) throw Error('the work folder is not empty');
const at = (...p) => path.join(work, ...p);
const put = (file, data) => { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, data); };

let bad = 0;
async function check(what, act) {
  try { const note = await act(); console.log(`ok    ${what}${typeof note === 'string' ? `: ${note}` : ''}`); } catch (e) { bad++; console.log(`FAIL  ${what}: ${e.message}`); }
}
const same = (got, want) => { const [g, w] = [got, want].map((v) => JSON.stringify(v)); if (g !== w) throw Error(`${g} instead of ${w}`); };
async function refused(act, text) {
  const e = await act().then(() => null, (e) => e.message);
  if (e === null) throw Error('was accepted');
  if (!e.includes(text)) throw Error(`refused for another reason: ${e}`);
  return e.replaceAll(pathToFileURL(work).href, '').replace(/.*?\.swbn: /s, '');
}

// ---------- packages ----------
const ODD = 'files/용 #1 100% [a]+\'b\'&{c}^`d~.txt';
put(at('runtimes', RUNTIME, 'windows/files/runtime.exe'), 'placeholder');
put(at('runtimes', RUNTIME, 'windows/runtime.json'), JSON.stringify({ version: RUNTIME, platform: 'windows', program: 'runtime.exe', released: '2026-12-17', min_os: '10.0', placeholder: true }));
function build(game, version, { change = {}, files = {} } = {}) {
  const dir = at(game), out = at(`${game}-${version}`);
  fs.cpSync(path.join(example, 'web'), path.join(dir, 'web'), { recursive: true });
  fs.copyFileSync(path.join(example, 'icon.png'), path.join(dir, 'icon.png'));
  for (const [name, text] of Object.entries({ [ODD]: 'odd', 'sub/index.html': '<p id="text">sub</p>', 'version.txt': String(version), 'thread.js': "import('./answer.js').then((m) => postMessage(m.answer))", 'answer.js': 'export const answer = 42;', 'big.txt': 'one line of the game\n'.repeat(200_000), ...files })) put(path.join(dir, 'web', name), text);
  const manifest = JSON.parse(fs.readFileSync(path.join(example, 'ignis.game.json')));
  put(path.join(dir, 'ignis.game.json'), JSON.stringify({ ...manifest, version, ...change }));
  const args = ['build', '--web', path.join(dir, 'web'), '--game', path.join(dir, 'ignis.game.json'), '--runtimes', at('runtimes'), '--skip-advisories', '--target', 'windows', '--out', out];
  execFileSync(o.ignis, args, { stdio: 'pipe' });
  const file = path.join(out, 'windows/game/game.swbn');
  return { file, version: String(version), id: JSON.parse(fs.readFileSync(path.join(out, 'build-report.json'))).app_id };
}

// ---------- browser ----------
// The browser reads only the last switch of a name.
const OFF = '--disable-features=';
const off = ['LocalNetworkAccessChecks', ...extra.filter((s) => s.startsWith(OFF)).map((s) => s.slice(OFF.length))];
const switches = ['--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1', ...extra.filter((s) => !s.startsWith(OFF)), OFF + off.join()];
const start = (profile, more = []) => Browser.start(o.browser, at(profile), [...switches, ...more]);
const home = (id) => `isolated-app://${id}/`;
async function play(browser, id) {
  if (o.hidden) return browser.attach((await browser.send('Target.createTarget', { url: `${home(id)}index.html`, hidden: true })).targetId);
  // The answer names the tab, which runs no script; the page in it is a target of its own.
  await browser.send('PWA.launch', { manifestId: home(id) });
  for (let i = 0; i < 100; i++, await sleep(100)) {
    const page = (await browser.send('Target.getTargets')).targetInfos.find((t) => !/tab|worker/.test(t.type) && t.url.startsWith(home(id)));
    if (page) return browser.attach(page.targetId);
  }
  throw Error('the game opened no page');
}
const install = (browser, id, file) => browser.send('PWA.install', { manifestId: home(id), installUrlOrBundleUrl: pathToFileURL(file).href });
const text = (page) => page.until('document.querySelector("#text")?.textContent', 'the text of the game');
const thread = (page) => page.run(`new Promise((done, fail) => { const w = new Worker(trustedTypes.createPolicy('test', { createScriptURL: (u) => u }).createScriptURL('/thread.js')); w.onmessage = (e) => done(e.data); w.onerror = () => fail(Error('the worker does not start')); })`);
const load = (page, url) => page.run(`fetch(${JSON.stringify(url)}).then(async (r) => [r.status, r.headers.get('content-type'), await r.text()])`);

// ---------- the example game: install, save, update ----------
// Version 2 names its start files as a list: the page, then what the game needs at once.
const v1 = build('game', 1), v2 = build('game', 2, { change: { start: ['index.html', 'answer.js', 'big.txt'] } });
let published = [v1];
const site = http.createServer((q, a) => {
  const v = published.find((v) => q.url === `/${v.version}.swbn`);
  if (v) return a.end(fs.readFileSync(v.file));
  a.setHeader('content-type', 'application/json').end(JSON.stringify({ versions: published.map((v) => ({ version: v.version, src: `/${v.version}.swbn` })) }));
}).listen(0, '127.0.0.1');
await new Promise((r) => site.once('listening', r));
const url = (p) => JSON.stringify(`http://127.0.0.1:${site.address().port}/${p}`);
// chrome://iwa-dev is the page for developers; its buttons call the same functions.
const developer = async (browser, call) => {
  const page = await browser.page('chrome://iwa-dev');
  await page.until('document.title && location.protocol === "chrome:"', 'chrome://iwa-dev');
  return page.run(`import('chrome://iwa-dev/iwa_dev.mojom-webui.js').then(async (m) => { const h = m.browserProxyFactory.getInstance().handler; ${call} })`);
};

await check('the packages carry the block table, which stock Chromium ignores', () => same([v1, v2].map((v) => fs.readFileSync(v.file).subarray(0, 1 << 20).includes('ignisBlocks')), [true, true]));
// Files bigger than a group begin at a group border, with items in the responses array that no address
// points to; `ignis verify` reads the bundle as Chromium does and says where the files lie.
await check('the packages have the layout for a fast start: big.txt at a group border, with padding', () => {
  const layout = [v1, v2].map((v) => execFileSync(o.ignis, ['verify', v.file], { encoding: 'utf8' }).match(/layout: .*/)[0]);
  for (const l of layout) if (!/border: 1 of 1; padding [1-9]/.test(l)) throw Error(l);
  return layout[1];
});
let b = await start('player');
await check('the example game installs', () => developer(b, `await h.installAppFromUpdateManifest(${url('1.swbn')}, { updateManifestUrl: ${url('updates.json')}, updateChannel: 'default' })`));
let page = await play(b, v1.id);
await check('it starts', async () => same(await text(page), 'Start number 1'));
if (!o.hidden) await check('its window stays open', async () => { await sleep(3000); same(await text(page), 'Start number 1'); });
await check('it is cross-origin isolated and may use threads, WebAssembly and a gamepad', async () => same(await page.run(`[crossOriginIsolated, typeof SharedArrayBuffer, WebAssembly.validate(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0])), document.featurePolicy.allowsFeature('gamepad'), document.featurePolicy.allowsFeature('camera')]`), [true, 'function', true, true, false]));
await check('every file name works, a folder is its index.html, a wrong name is not found', async () => {
  same(await load(page, `/${ODD.split('/').map(encodeURIComponent).join('/')}`), [200, 'text/plain; charset=utf-8', 'odd']);
  same(await load(page, `/${ODD.replaceAll('%', '%25').replaceAll('#', '%23')}`), [200, 'text/plain; charset=utf-8', 'odd']);
  same((await load(page, '/sub/'))[2], '<p id="text">sub</p>');
  same((await load(page, '/wrong.txt'))[0], 404);
});
await check('a worker starts and loads a module', async () => same(await thread(page), 42));
await check('only the listed servers can be asked', async () => {
  const blocked = (u) => page.run(`new Promise((done) => { document.addEventListener('securitypolicyviolation', (e) => done(e.effectiveDirective), { once: true }); fetch('${u}').catch(() => setTimeout(done, 500, 'not blocked')); })`);
  same([await blocked('https://match.example.com/'), await blocked('https://other.example.com/')], ['not blocked', 'connect-src']);
});
const read = `(async () => {
  const db = await new Promise((done) => { const q = indexedDB.open('save', 1); q.onupgradeneeded = () => q.result.createObjectStore('s'); q.onsuccess = () => done(q.result); });
  const get = await new Promise((done) => { const q = db.transaction('s').objectStore('s').get('level'); q.onsuccess = () => done(q.result); });
  const root = await navigator.storage.getDirectory();
  return [get ?? null, await root.getFileHandle('save.bin').then(async (f) => (await f.getFile()).text(), () => null)];
})()`;
await page.run(`(async () => { await ${read};
  await new Promise((done) => { const q = indexedDB.open('save', 1); q.onsuccess = () => { const t = q.result.transaction('s', 'readwrite'); t.objectStore('s').put(7, 'level'); t.oncomplete = done; }; });
  const f = await (await (await navigator.storage.getDirectory()).getFileHandle('save.bin', { create: true })).createWritable(); await f.write('level seven'); await f.close(); })()`);
await b.stop();
b = await start('player');
page = await play(b, v1.id);
await check('the save is there after a new start', async () => { same(await text(page), 'Start number 2'); same(await page.run(read), [7, 'level seven']); });
await b.send('Target.closeTarget', { targetId: page.target });
published = [v1, v2];
await check('version 2 with the same key installs as an update', async () => {
  const one = `const app = (await h.getInstalledAppsInfo()).apps.find((a) => a.webBundleId === '${v1.id}');`;
  await developer(b, `${one} await h.updateManifestInstalledApp(app.appId, { allowDowngrades: false, pinnedVersion: null })`);
  for (let i = 0; i < 50 && (await developer(b, `${one} return app.installedVersion`)) !== '2'; i++) await sleep(200);
  same(await developer(b, `${one} return app.installedVersion`), '2');
});
page = await play(b, v1.id);
await check('the save is there after the update', async () => {
  same(await text(page), 'Start number 3'); same(await page.run(read), [7, 'level seven']); same((await load(page, '/version.txt'))[2], '2');
  same((await load(page, '/big.txt'))[2] === 'one line of the game\n'.repeat(200_000), true);
});
await b.stop();

// ---------- the installed copy is changed on disk ----------
const installed = fs.readdirSync(at('player'), { recursive: true }).map((f) => at('player', f)).filter((f) => f.endsWith('.swbn') && fs.readFileSync(f).equals(fs.readFileSync(v2.file)));
const flip = (file, offset) => { const d = fs.readFileSync(file); d[offset < 0 ? d.length + offset : offset] ^= 1; fs.writeFileSync(file, d); };
const marker = fs.readFileSync(v2.file).indexOf('one line of the game') + 5000;
const open = async () => {
  b = await start('player');
  const page = await b.attach((await b.send('Target.createTarget', { url: 'about:blank', hidden: true })).targetId);
  const { errorText } = await b.send('Page.navigate', { url: `${home(v2.id)}index.html` }, page.session);
  const shown = errorText ?? await text(page); await b.stop(); return shown;
};
await check('a changed byte in the installed copy stops the game', async () => {
  same(installed.length, 1); flip(installed[0], marker);
  const shown = await open(); flip(installed[0], marker);
  if (!shown.startsWith('net::ERR_')) throw Error(shown); return shown;
});
await check('with the byte put back it starts again', async () => same(await open(), 'Start number 4'));

// ---------- changed packages ----------
b = await start('attacker');
const changed = (name, act) => { const f = at(`${name}.swbn`); fs.copyFileSync(v1.file, f); act(f); return f; };
const whole = fs.readFileSync(v1.file), block = whole.indexOf('🌐📦') - 2;
for (const [name, offset] of Object.entries({ content: marker, 'list of files': whole.indexOf('/version.txt') + 1, signature: block - 5, key: whole.indexOf('ed25519PublicKey') + 30, 'last byte': -1 })) {
  await check(`a changed byte is refused (${name})`, () => refused(() => install(b, v1.id, changed(`changed ${name}`.replaceAll(' ', '-'), (f) => flip(f, offset))), ''));
}
await check('a cut package is refused', () => refused(() => install(b, v1.id, changed('cut', (f) => fs.truncateSync(f, whole.length - 1))), ''));
const other = build('other', 9, { change: { id: 'com.example.other' } });
await check('the package of another key is refused under this id', () => refused(() => install(b, v1.id, other.file), 'Web bundle id mismatch').then(() => undefined));
await check('the unchanged package installs in the same browser', () => install(b, v1.id, v1.file).then(() => undefined));
await check('the package of another key is another app without the save', async () => {
  if (other.id === v1.id) throw Error('same id'); await install(b, other.id, other.file); same(await text(await play(b, other.id)), 'Start number 1');
});
await b.stop();

// ---------- pictures, music, data and a socket from a server of the list ----------
const tls = path.join(import.meta.dirname, 'tls'); // a certificate made elsewhere, for a computer without openssl
if (fs.existsSync(tls)) for (const f of ['tls.key', 'tls.crt']) fs.copyFileSync(path.join(tls, f), at(f));
else execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2', '-subj', '/CN=match.example.com', '-keyout', at('tls.key'), '-out', at('tls.crt')], { stdio: 'ignore' });
const online = build('online', 1, { change: { servers: ['https://match.example.com', 'wss://match.example.com'] } });
const picture = fs.readFileSync(path.join(example, 'icon.png'));
const tone = Buffer.alloc(44 + 16000); // one second of silence, 8 kHz, 16 bit
tone.write('RIFF', 0); tone.writeUInt32LE(36 + 16000, 4); tone.write('WAVEfmt ', 8); tone.writeUInt32LE(16, 16); tone.writeUInt16LE(1, 20); tone.writeUInt16LE(1, 22); tone.writeUInt32LE(8000, 24); tone.writeUInt32LE(16000, 28); tone.writeUInt16LE(2, 32); tone.writeUInt16LE(16, 34); tone.write('data', 36); tone.writeUInt32LE(16000, 40);
const media = https.createServer({ key: fs.readFileSync(at('tls.key')), cert: fs.readFileSync(at('tls.crt')) }, (q, a) => {
  const name = q.url.slice(1);
  if (name.startsWith('cors')) a.setHeader('access-control-allow-origin', '*');
  if (name.startsWith('corp')) a.setHeader('cross-origin-resource-policy', 'cross-origin');
  a.setHeader('content-type', name.endsWith('.png') ? 'image/png' : name.endsWith('.wav') ? 'audio/wav' : 'application/json');
  a.end(name.endsWith('.png') ? picture : name.endsWith('.wav') ? tone : '{"level":7}');
}).on('upgrade', (q, socket) => {
  const key = createHash('sha1').update(q.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
  socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${key}\r\n\r\n`);
  socket.write(Buffer.concat([Buffer.from([0x81, 5]), Buffer.from('hello')])); socket.on('error', () => {});
}).listen(0, '127.0.0.1');
await new Promise((r) => media.once('listening', r));
b = await start('online-player', [`--host-resolver-rules=MAP match.example.com:443 127.0.0.1:${media.address().port}, MAP other.example.com:443 127.0.0.1:${media.address().port}`, '--ignore-certificate-errors']);
await install(b, online.id, online.file); page = await play(b, online.id); await text(page);
const image = (u, more = '') => page.run(`new Promise((done) => { const i = new Image(); ${more} i.onload = () => { try { const c = new OffscreenCanvas(1, 1).getContext('2d'); c.drawImage(i, 0, 0); c.getImageData(0, 0, 1, 1); done('drawn and readable'); } catch { done('drawn'); } }; i.onerror = () => done('refused'); i.src = '${u}'; })`);
const sound = (u, more = '') => page.run(`new Promise((done) => { const a = new Audio(); ${more} a.oncanplaythrough = () => done('plays'); a.onerror = () => done('refused'); a.src = '${u}'; a.load(); })`);
const M = 'https://match.example.com', ANON = "%.crossOrigin = 'anonymous';";
await check('a picture comes from a listed server that allows it', async () => same([await image(`${M}/cors.png`, ANON.replace('%', 'i')), await image(`${M}/corp.png`)], ['drawn and readable', 'drawn']));
await check('music comes from a listed server that allows it', async () => same([await sound(`${M}/cors.wav`, ANON.replace('%', 'a')), await sound(`${M}/corp.wav`)], ['plays', 'plays']));
await check('data come from a listed server that allows it', async () => same(await page.run(`fetch('${M}/cors.json').then((r) => r.json()).then((d) => d.level)`), 7));
await check('a WebSocket to a listed server works', async () => same(await page.run(`new Promise((done) => { const s = new WebSocket('wss://match.example.com/'); s.onmessage = (e) => done(e.data); s.onerror = () => done('refused'); })`), 'hello'));
await check('a listed server that says nothing (no CORS, no CORP) is refused by the browser', async () => { const got = [await image(`${M}/plain.png`), await sound(`${M}/plain.wav`), await page.run(`fetch('${M}/plain.json').then(() => 'read', () => 'refused')`)]; same(got, ['refused', 'refused', 'refused']); });
await check('a server that is not listed gives no picture, no music, no socket', async () => same([await image('https://other.example.com/cors.png', ANON.replace('%', 'i')), await sound('https://other.example.com/cors.wav', ANON.replace('%', 'a')), await page.run(`new Promise((done) => { const s = new WebSocket('wss://other.example.com/'); s.onmessage = (e) => done(e.data); s.onerror = () => done('refused'); })`)], ['refused', 'refused', 'refused']));
await b.stop(); media.close(); media.closeAllConnections();

site.close(); site.closeAllConnections();
console.log(bad ? `${bad} FAILED` : 'ALL AS WANTED');
process.exit(bad ? 1 : 0);
