// node run.mjs <browser program> [--stock] [--upscale pass|skip] [--only NAME] [--port N] [-- more start options]
// Every page of webgpu-game and the five ways of game-tier, each in its own browser with its own profile. See README.md.
// Two browsers at a time, so that a slow start of one is no failure of another. It ends only the browsers that it started.
import { spawn, spawnSync } from 'node:child_process'; import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url)), args = process.argv.slice(2), dash = args.indexOf('--'), more = dash < 0 ? [] : args.splice(dash).slice(1);
const take = (name, usual) => { const i = args.indexOf(name); return i < 0 ? usual : args.splice(i, 2)[1]; }, flag = (name) => { const i = args.indexOf(name); return i >= 0 && !!args.splice(i, 1); };
const upscale = take('--upscale', 'pass'), only = take('--only', ''), first = +take('--port', process.env.PORT_BASE ?? 21700), stock = flag('--stock'), [browser] = args;
if (!browser || !fs.existsSync(browser)) { console.error('node run.mjs <browser program> [--stock] [--upscale pass|skip] [--only NAME] [--port N] [-- more start options]'); process.exit(2); }

const pages = path.join(here, 'webgpu-game'), tier = path.join(here, 'game-tier/payload'), out = path.join(here, 'out'), profiles = fs.mkdtempSync(path.join(os.tmpdir(), 'pages-'));
fs.rmSync(out, { recursive: true, force: true }); fs.mkdirSync(out, { recursive: true });
const usual = ['--no-first-run', '--no-default-browser-check', '--disable-extensions', '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-features=DialMediaRouteProvider,CalculateNativeWinOcclusion',
  ...(process.platform === 'darwin' ? ['--use-mock-keychain'] : []), ...(process.platform === 'win32' ? ['--force_high_performance_gpu'] : []), ...more];
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

let ports = 0;
async function visit(name, folder, address, options) {
  const port = first + ports++, to = path.join(out, name), fill = (s) => s.replace('PORT', port); fs.mkdirSync(to);
  const server = spawn(process.execPath, [path.join(tier, 'server.mjs'), folder, port, to], { stdio: 'ignore' }); await sleep(400);
  const log = fs.openSync(path.join(to, 'browser.log'), 'w'), start = Date.now();
  const child = spawn(browser, [`--user-data-dir=${path.join(profiles, name)}`, '--enable-logging=stderr', ...usual, ...options.map(fill), fill(address)], { stdio: ['ignore', log, log] });
  let ended = null, file; child.on('exit', (code, signal) => { ended = code ?? signal; });
  while (!(file = fs.readdirSync(to).find((f) => /^r-.*\.json$/.test(f))) && ended === null && Date.now() - start < 90000) await sleep(250);
  await sleep(300);
  if (process.platform === 'win32') spawnSync('taskkill', ['/pid', String(child.pid), '/t', '/f'], { stdio: 'ignore' }); else child.kill('SIGTERM');
  for (let i = 0; i < 20 && ended === null; i++) await sleep(250);
  if (ended === null) child.kill('SIGKILL');
  server.kill();
  if (file) fs.copyFileSync(path.join(to, file), path.join(out, `r-${name}.json`));
  return { answer: file ? JSON.parse(fs.readFileSync(path.join(to, file))) : null, seconds: ((Date.now() - start) / 1000).toFixed(1) };
}

const game = '--ignis-game-origins=http://127.0.0.1:PORT', home = 'http://127.0.0.1:PORT/', jobs = [];
const page = (name, wanted, options) => jobs.push({ name, wanted, go: () => visit(name, pages, `${home}${name}.html?post`, options) });
const way = (name, host, options) => jobs.push({ name, tier: true, go: () => visit(name, tier, `http://${host}:PORT/index.html?label=${name}`, options) });
if (!stock) { for (const n of ['rayquery', 'hostile', 'hostile-upscaler', 'shader-math']) page(n, 'pass', [game]); page('upscale', upscale, [game]); }
page('absent', 'pass', []);
way('listed', '127.0.0.1', [game]); way('unlisted', 'localhost', [game]); way('noswitch', '127.0.0.1', []);
way('forged', '127.0.0.1', ['--enable-blink-features=WebGPUExperimentalFeatures,WebGPUExperimentalResourceTable']); way('global', '127.0.0.1', ['--enable-unsafe-webgpu']);

let wrong = 0; const todo = jobs.filter((j) => j.name.includes(only) || (j.tier && 'game-tier'.includes(only))), ways = todo.filter((j) => j.tier).length, count = todo.length;
await Promise.all([0, 1].map(async () => { for (let j; (j = todo.shift());) {
  const { answer: a, seconds } = await j.go(), ok = j.tier ? !!a : a?.status === j.wanted; if (!ok) wrong++;
  console.log(`${ok ? 'ok ' : 'BAD'} ${j.name.padEnd(18)} ${seconds.padStart(5)} s  ${a ? j.tier ? 'answered' : `${a.status}, passed ${a.passed}, failed ${JSON.stringify(a.failed ?? 0).slice(0, 200)} ${a.reason ?? ''}` : 'no answer'}${ok || j.tier ? '' : `, expected ${j.wanted}`}`);
} }));
fs.rmSync(profiles, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
if (ways === 5) {
  const check = spawnSync(process.execPath, [path.join(here, 'game-tier/check.mjs'), out, stock ? 'stock' : 'patched'], { encoding: 'utf8' });
  const lines = check.stdout.trim().split('\n'); console.log([...lines.filter((l) => l.startsWith('BAD')), `game tier: ${lines.at(-1)}`].join('\n')); if (check.status) wrong++;
}
console.log(wrong ? `${wrong} of ${count} wrong; answers and logs in ${out}` : `all ${count} as wanted`); process.exit(wrong ? 1 : 0);
