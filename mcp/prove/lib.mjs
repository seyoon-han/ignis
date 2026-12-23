// Shared by the proofs: starts ignis-mcp with stock Chrome, serves test pages, connects the official clients.
import { spawn, spawnSync, execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, readFileSync } from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Client, StreamableHTTPClientTransport } from '@modelcontextprotocol/client';
import { StdioClientTransport } from '@modelcontextprotocol/client/stdio';
import { Client as OldClient } from 'sdk-2025-06-18/client/index.js';
import { StreamableHTTPClientTransport as OldHttp } from 'sdk-2025-06-18/client/streamableHttp.js';
import { StdioClientTransport as OldStdio } from 'sdk-2025-06-18/client/stdio.js';
import { ElicitRequestSchema } from 'sdk-2025-06-18/types.js';

export const here = path.dirname(fileURLToPath(import.meta.url));
export const BASE = +(process.env.PORT_BASE ?? 20040);
export const PROGRAM = process.env.IGNIS_MCP ?? path.join(here, '../target/release/ignis-mcp');
export const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
// For a machine whose jobs already run in a sandbox: CHROME_ARGS="--no-sandbox --use-mock-keychain" (Chrome cannot build a sandbox
// inside another, and has no key store there). Only our own local pages are opened. Leave it unset everywhere else.
const EXTRA = (process.env.CHROME_ARGS ?? '').split(' ').filter(Boolean).flatMap(a => ['--browser-arg', a]);
export const sleep = ms => new Promise(r => setTimeout(r, ms));
export const sites = { game: `http://localhost:${BASE + 1}`, evil: `http://127.0.0.1:${BASE + 2}`, other: `http://localhost:${BASE + 3}` };
export const work = path.join(process.env.TMPDIR ?? '/tmp', 'ignis-prove');
export const windows = process.platform === 'win32';
/** Numbers of the running programs with `text` in their command line. */
export function running(text) {
  const o = windows ? spawnSync('powershell', ['-NoProfile', '-Command', `Get-CimInstance Win32_Process -Filter "Name<>'powershell.exe'" | Where-Object { $_.CommandLine -like '*${text}*' } | ForEach-Object ProcessId`]) : spawnSync('/usr/bin/pgrep', ['-f', text]);
  return o.stdout.toString().split(/\s+/).filter(Boolean).map(Number);
}

export function cli(home, ...args) { return execFileSync(PROGRAM, [...args, '--home', home], { stdio: ['ignore', 'pipe', 'ignore'] }).toString().trim(); }

export function site(port, routes = {}) {
  const kinds = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.txt': 'text/plain' }, log = [];
  const s = http.createServer((q, r) => {
    const u = new URL(q.url, 'http://x'); log.push(q.method + ' ' + q.url);
    if (routes[u.pathname]) return routes[u.pathname](q, r, u);
    const f = path.join(here, 'pages', path.posix.normalize(u.pathname).replace(/\/$/, '/index.html'));
    try { const b = readFileSync(f); r.setHeader('content-type', kinds[path.extname(f)] ?? 'application/octet-stream'); r.end(b); } catch { r.statusCode = 404; r.end('not here'); }
  });
  return new Promise(ok => s.listen(port, '127.0.0.1', () => ok({ log, close: () => { s.closeAllConnections(); s.close(); } })));
}

export function freshHome(name) { const h = path.join(work, name); rmSync(h, { recursive: true, force: true }); mkdirSync(h, { recursive: true }); return h; }
export const browserArgs = ['--browser', CHROME, '--headless', ...EXTRA];

export async function startHttp(home, port = BASE) {
  const p = spawn(PROGRAM, ['http', '--home', home, '--port', String(port), ...browserArgs], { stdio: ['ignore', 'ignore', 'pipe'] });
  let err = ''; await new Promise((ok, no) => { p.stderr.on('data', d => { err += d; if (/listens/.test(err)) ok(); }); p.on('exit', c => no(new Error(`server ended (${c}): ${err}`))); });
  return { pid: p.pid, url: `http://127.0.0.1:${port}/mcp`, stop: () => new Promise(r => { p.removeAllListeners('exit'); p.on('exit', r); p.kill(); }) };
}

/** One face for both client libraries: call(name, args) gives { text, bad, images, data }. `person` answers questions. */
export async function connect({ old = false, url, token, stdio, person = () => true, asks = true, pin = true }) {
  const asked = [], answer = q => { asked.push(q.params.message); const y = person(q.params.message); return y ? { action: 'accept', content: { allow: true } } : { action: 'decline' }; };
  const who = { name: old ? 'prove-2025' : 'prove-2026', version: '1' }, capabilities = asks ? { elicitation: {} } : {};
  const c = old ? new OldClient(who, { capabilities }) : new Client(who, { capabilities, versionNegotiation: { mode: pin ? { pin: '2026-07-28' } : 'auto' } });
  if (asks) c.setRequestHandler(old ? ElicitRequestSchema : 'elicitation/create', async q => answer(q));
  const init = { requestInit: { headers: { Authorization: `Bearer ${token}` } } };
  const T = stdio ? (old ? OldStdio : StdioClientTransport) : (old ? OldHttp : StreamableHTTPClientTransport);
  const t = stdio ? new T({ command: PROGRAM, args: stdio, env: process.env, stderr: 'ignore' }) : new T(new URL(url), init);
  await c.connect(t);
  const call = async (name, args = {}) => {
    const r = old ? await c.callTool({ name, arguments: args }, undefined, { timeout: 60000 }) : await c.callTool({ name, arguments: args }, { timeout: 60000 });
    return { text: r.content.filter(x => x.type === 'text').map(x => x.text).join('\n'), images: r.content.filter(x => x.type === 'image'), bad: !!r.isError, data: r.structuredContent };
  };
  return { raw: c, call, asked, version: old ? c.transport?._protocolVersion : c.getNegotiatedProtocolVersion?.(), close: () => c.close() };
}

/** The element name in front of a line of a snapshot. */
export const element = (text, line) => { const l = text.split('\n').find(x => x.includes(line)); return l?.trim().match(/^e\d+/)?.[0]; };
/** What is inside the marks, parsed as JSON. */
export const inside = text => JSON.parse(text.match(/<<page \S+ from [^\n]*>>\n([\s\S]*?)\n<<end/)[1]);

/** Memory of a process in MB as macOS counts it: [now, highest]. */
export function memory(pid) { try { const t = execFileSync('/usr/bin/footprint', [String(pid)], { stdio: ['ignore', 'pipe', 'ignore'] }).toString(), n = re => { const m = t.match(re); return m ? +m[1] / (m[2] === 'KB' ? 1000 : 1) : null; }; return [n(/Footprint: ([\d.]+) (KB|MB)/), n(/phys_footprint_peak: ([\d.]+) (KB|MB)/)]; } catch { return [null, null]; } }
export const quantile = (list, p) => [...list].sort((a, b) => a - b)[Math.ceil(list.length * p) - 1];

/** Highest resident memory (MB) of a process while it is sampled every 40 ms; `stop()` gives it. */
export function peak(pid) { let top = 0, on = true; const rss = () => { try { return +execFileSync('/bin/ps', ['-o', 'rss=', '-p', String(pid)]).toString().trim() / 1024; } catch { return 0; } }; const f = () => { top = Math.max(top, rss()); if (on) setTimeout(f, 40); }; f(); return { now: rss, stop: () => { on = false; return Math.round(top); } }; }
export const html = s => (q, r) => { r.setHeader('content-type', 'text/html; charset=utf-8'); r.end(s); };
