// Proof 2: plays a game only through ignis-mcp, as an agent would: look, walk to a place, take pictures, read frame times, change a shader.
// The game is our small page pages/game (a yard of boxes). Before it, tool/example/web: a page that counts its starts, without graphics.
// Pictures go to the folder given as argument (default: the work folder).
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'; import path from 'node:path'; import http from 'node:http';
import { BASE, cli, connect, freshHome, here, inside, memory, quantile, site, sites, startHttp, work } from './lib.mjs';
const out = path.resolve(process.argv[2] ?? work), home = freshHome('play'); mkdirSync(out, { recursive: true });
const token = cli(home, 'agent', 'add', 'player', '--scopes', 'look,act,debug', '--type-ok', sites.game);
const pages = await site(BASE + 1, Object.fromEntries(['index.html', 'js/main.js'].map(f => ['/example/' + f, (q, r) => { const p = path.join(here, '../../tool/example/web', f); r.setHeader('content-type', f.endsWith('js') ? 'text/javascript' : 'text/html'); r.end(existsSync(p) ? readFileSync(p) : ''); }])));
const srv = await startHttp(home), me = await connect({ url: srv.url, token }), before = memory(srv.pid), times = {}; let calls = 0;
const use = async (name, args) => { const t = performance.now(), r = await me.call(name, args); (times[name] ??= []).push(performance.now() - t); calls++; if (r.bad) throw new Error(`${name}: ${r.text}`); return r; };
const save = (r, name) => { const f = path.join(out, name); writeFileSync(f, Buffer.from(r.images[0].data, 'base64')); return f; };
const say = (a, b) => console.log(`${a.padEnd(26)} | ${b}`);
let ok = true; const want = (yes, what) => { if (!yes) { ok = false; say('FAIL', what); } };

const ex = (await use('navigate', { url: `${sites.game}/example/index.html` })).text.match(/^t\d+/)[0];
const hello = (await use('snapshot', { tab: ex })).text; want(hello.includes('Start number'), hello); const none = await me.call('gpu', { tab: ex });
say('tool/example/', `opens and counts its start; gpu answers: ${none.text}`); await use('tab_close', { tab: ex });

const tab = (await use('navigate', { url: sites.game + '/game/' })).text.match(/^t\d+/)[0]; await use('wait', { tab, text: 'yaw' });
const where = async () => { await use('wait', { tab, ms: 120 }); const m = (await use('snapshot', { tab })).text.match(/x (\S+) z (\S+) yaw (\S+)/); return { x: +m[1], z: +m[2], yaw: +m[3] }; };
const g = inside((await use('gpu', { tab, watch: true })).text); say('graphics', `${g.devices[0].card.vendor} ${g.devices[0].card.architecture}; pipelines ${g.followed_since_start.pipelines.slowest.map(p => `${p.label} ${p.ms} ms`).join(', ')}`);
save(await use('picture', { tab, of: 'canvas' }), 'play-1-start.jpg');

// Walk to a place: turn towards it, walk, look where we are, correct.
const goal = { x: 25, z: -10 }; let at = await where(), steps = 0; const from = at, far = () => Math.hypot(goal.x - at.x, goal.z - at.z);
while (far() > 0.5 && steps < 12) {
  const turn = Math.atan2(goal.x - at.x, at.z - goal.z) - at.yaw, short = Math.atan2(Math.sin(turn), Math.cos(turn));
  await use('game_input', { tab, ms: 250, look_x: Math.round(short / 0.002) });
  await use('game_input', { tab, ms: Math.max(30, Math.min(3000, Math.round(far() / 8 * 1000))), keys: ['KeyW'] }); at = await where(); steps++;
}
want(far() <= 0.5, `did not arrive: ${JSON.stringify(at)}`); say('walk', `from ${from.x},${from.z} to ${at.x},${at.z} (goal ${goal.x},${goal.z}) in ${steps} step(s) of turning and walking`);
save(await use('picture', { tab, of: 'canvas' }), 'play-2-there.jpg');

const f = (await use('frame_times', { tab, ms: 3000 })).data; want(f.frames > 60, f); say('frame times', `median ${f.frame_ms.median}, p95 ${f.frame_ms.p95}, p99 ${f.frame_ms.p99}, longest ${f.frame_ms.longest} ms; late ${f.late_frames} of ${f.frames}; script ${f.average_frame.thread_ms.script} ms, graphics process ${f.average_frame.graphics_process_ms} ms a frame`);
const one = inside((await use('gpu_frame', { tab })).text); say('one frame', one.passes.map(p => p.kind === 'compute' ? `${p.label}: ${p.dispatches} dispatch ${p.groups[0]}` : `${p.label}: ${p.draws} draws, ${p.instances} instances`).join('; ') + `; ${one.queue.submits} submit`);

const code = (await use('shader', { tab, do: 'read', shader: 's1' })).text.match(/instructions>>\n([\s\S]*)\n<<end/)[1];
const wrong = await me.call('shader', { tab, do: 'replace', shader: 's1', code: code.replace('let light', 'let lite') }); want(wrong.bad && /line/.test(wrong.text), wrong.text); const m = inside(wrong.text).messages[0]; say('shader with a mistake', `refused, line ${m.line}: ${m.text}`);
await use('shader', { tab, do: 'replace', shader: 's1', code: code.replace(/return vec4f\(mix.*;/, 'let grid = step(vec3f(0.92), fract(v.p.xyx * vec3f(0.02, 0.02, 0)));\n  return vec4f(mix(vec3f(0.1, 0.9, 0.5), vec3f(0.9, 0.2, 0.7), v.tint) * light + grid.x * 0.3, 1);') });
save(await use('picture', { tab, of: 'canvas' }), 'play-3-new-shader.jpg'); say('new shader', 'in place while the game runs');
const strip = use('picture', { tab, of: 'canvas', strip: 8, ms: 1200 }); save(await strip, 'play-4-strip.jpg'); await use('shader', { tab, do: 'undo', shader: 's1' }); const back = await use('picture', { tab, of: 'canvas' }); save(back, 'play-5-undone.jpg'); say('undo', "the game's own shader is back");

for (let i = 0; i < 60; i++) { await use('tabs', {}); await use('snapshot', { tab }); } for (let i = 0; i < 20; i++) await use('game_input', { tab, ms: 20, keys: ['KeyA'] });
const all = Object.values(times).flat(); console.log('\ntool          calls  median ms  p95 ms'); for (const [n, l] of Object.entries(times).sort()) console.log(`${n.padEnd(13)} ${String(l.length).padStart(5)} ${quantile(l, 0.5).toFixed(1).padStart(10)} ${quantile(l, 0.95).toFixed(1).padStart(7)}`);
const after = memory(srv.pid); console.log(`\n${calls} calls. Memory of the server: ${before[0]} MB before the browser started, ${after[0]} MB now, highest ${after[1]} MB. Pictures: ${out}`);
await me.close(); await srv.stop(); pages.close(); console.log(ok ? 'ok' : 'FAILED'); process.exit(ok ? 0 : 1);
