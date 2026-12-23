// Lamplighter: the evening comes to a small square and five lanterns are dark. Walk to each of them.
// WASD or the arrow keys to walk, hold the mouse button to look round, H to wave.
import { createKit, quat } from '../../kit/index.js';

// A sealed game runs no code made from text. This lets the kit start its worker, from your own files only.
globalThis.trustedTypes?.createPolicy('default', { createScriptURL: (url) => {
  if (new URL(url, location.href).origin !== location.origin) throw Error(`not a file of this game: ${url}`);
  return url;
} });

const count = document.getElementById('count'), help = document.getElementById('help');
try { await main(); } catch (e) { count.textContent = `This game could not start.\n${e.message}`; throw e; }

async function main() {
  const kit = await createKit({ canvas: document.getElementById('view'), quality: 'auto' });
  const files = ['square', 'lantern', 'person', 'person-a', 'person-b', 'person-c'];
  const loaded = await Promise.all(files.map((f) => kit.load(`${f}.glb`, { asTemplates: f !== 'square' })));
  await Promise.all(loaded.map((f) => f.textures.done())); // the pictures of the surfaces too, before the first frame
  const [, lantern, ...people] = loaded;
  const post = await kit.addMesh('post', boxes([[0, 0.85, 0, 0.022, 0.85, 0.022], [0.13, 1.68, 0, 0.15, 0.014, 0.014], [0, 0.05, 0, 0.09, 0.05, 0.09]]));
  const turn = (a) => quat.fromAxisAngle([0, 1, 0], a);
  const someone = (i, at) => people[i % 4].add(people[i % 4].names[0], at);

  // The player, with a lantern in the right hand.
  const me = { x: 1.1, z: 9.4, facing: Math.PI, walking: false, body: someone(0, {}) };
  me.body.play('Idle');
  lantern.add(lantern.names[0], { on: me.body.bone('hand.R') });

  // Five lanterns on posts. A lit one stays lit when the game is started again.
  const lit = new Set(JSON.parse(localStorage.getItem('lit') ?? '[]'));
  const lamps = [[-2.6, 6.6, 0.3], [-7.4, 1.2, 1.2], [-3.4, -5.2, 2.4], [3.6, -5.4, 3.6], [3.2, 5.6, 5.4]].map(([x, z, a], i) => {
    post.add('post', { position: [x, 0, z], rotation: turn(a) });
    const at = [x + Math.cos(a) * 0.25, 1.66, z - Math.sin(a) * 0.25];
    return { x, z, light: lantern.add(lantern.names[0], { position: at, scale: 1.5, glow: lit.has(i) ? 1.6 : 0 }), sparks: kit.particles('sparks', { position: at, rate: 0, max: 200 }) };
  });

  // Eight people walk round the fountain, two on each ring, and wait when the player is in their way. Two are talking.
  const walkers = Array.from({ length: 8 }, (_, i) => {
    const ring = i >> 1, way = ring % 2 ? 1 : -1, w = { r: 2.5 + ring * 0.6, a: ring * 1.9 + (i % 2) * 2.7, way, speed: 1.25 - ring * 0.1, goes: true, body: someone(i + 1 + ring, { scale: 0.95 + (i * 3 % 7) * 0.015 }) };
    w.body.play('Walk', { speed: w.speed / 1.35, time: i * 0.37 });
    return w;
  });
  someone(1, { position: [-6.4, 0, 5.6], rotation: turn(1.9) }).play('Talk');
  someone(3, { position: [-5.2, 0, 5.2], rotation: turn(-1.25) }).play('Idle');
  kit.particles('smoke', { position: [-6.56, 9.3, -9.55], warm: 8, rate: 14, wind: [0.5, 0.5, 0.15] });

  const keys = new Set(), look = { turn: 0.1, up: 0.2, held: false };
  addEventListener('keydown', (e) => { keys.add(e.code); if (e.code === 'KeyH') me.body.play('Wave', { loop: false, from: 'spine' }); });
  addEventListener('keyup', (e) => keys.delete(e.code));
  addEventListener('blur', () => keys.clear());
  kit.canvas.addEventListener('pointerdown', () => { look.held = true; });
  addEventListener('pointerup', () => { look.held = false; });
  addEventListener('pointermove', (e) => {
    if (!look.held) return;
    look.turn -= e.movementX * 0.005;
    look.up = Math.max(-0.05, Math.min(0.9, look.up + e.movementY * 0.004));
  });
  const down = (a, b) => (keys.has(a) || keys.has(b) ? 1 : 0);
  const show = () => { count.textContent = lit.size < 5 ? `${lit.size} of 5 lanterns` : 'The square is lit. Good night.'; };
  help.textContent = 'WASD to walk, hold the mouse to look round';
  show();

  kit.sky = { hdr: 'sky.hdr', sun: { direction: [0.86, -0.34, -0.38], strength: 1, color: [1, 0.7, 0.42] }, intensity: 0.9, tint: [1, 0.84, 0.76] };
  await kit.skyReady;

  // Things nobody walks through: the fountain, the street lamp, the tree with its fence.
  const solid = [[0, 0, 2], [-4.7, 3.7, 0.5], [6.3, 3.3, 2.6], ...lamps.map((l) => [l.x, l.z, 0.35])];
  let last = performance.now(), evening = Number(new URLSearchParams(location.search).get('evening') ?? 0.4); // 0: late afternoon, 1: night
  requestAnimationFrame(function tick(now) {
    const dt = Math.min(0.05, Math.max(0, now - last) / 1000);
    last = now;

    const x = down('KeyD', 'ArrowRight') - down('KeyA', 'ArrowLeft'), z = down('KeyS', 'ArrowDown') - down('KeyW', 'ArrowUp');
    const walking = x !== 0 || z !== 0;
    if (walking) {
      const way = look.turn + Math.atan2(x, z);
      me.x += Math.sin(way) * 2.2 * dt;
      me.z += Math.cos(way) * 2.2 * dt;
      me.facing += Math.atan2(Math.sin(way - me.facing), Math.cos(way - me.facing)) * Math.min(1, dt * 10);
      for (const [sx, sz, r] of solid) {
        const d = Math.hypot(me.x - sx, me.z - sz);
        if (d < r) { me.x = sx + (me.x - sx) * r / d; me.z = sz + (me.z - sz) * r / d; }
      }
      me.x = Math.max(-7.2, Math.min(9, me.x));
      me.z = Math.max(-6, Math.min(10.6, me.z));
    }
    if (walking !== me.walking) me.body.play((me.walking = walking) ? 'Walk' : 'Idle', { speed: walking ? 1.5 : 1 });
    me.body.position = [me.x, 0, me.z];
    me.body.rotation = turn(me.facing);

    for (const [i, l] of lamps.entries()) {
      if (lit.has(i) || Math.hypot(me.x - l.x, me.z - l.z) > 1.1) continue;
      lit.add(i);
      l.light.glow = 1.6;
      l.sparks.burst(80);
      localStorage.setItem('lit', JSON.stringify([...lit]));
      show();
    }

    for (const w of walkers) {
      const px = Math.sin(w.a) * w.r, pz = Math.cos(w.a) * w.r, ahead = w.a + w.way * 0.7 / w.r;
      const goes = Math.hypot(me.x - Math.sin(ahead) * w.r, me.z - Math.cos(ahead) * w.r) > 0.8;
      if (goes !== w.goes) w.body.play((w.goes = goes) ? 'Walk' : 'Idle', { speed: goes ? w.speed / 1.35 : 1 });
      if (goes) w.a += w.way * w.speed * dt / w.r;
      w.body.position = [px, 0, pz];
      w.body.rotation = turn(w.a + w.way * Math.PI / 2);
    }

    // The sun is down after two and a half minutes.
    evening = Math.min(1, evening + dt / 240);
    kit.sky.intensity = 0.9 - 0.82 * evening;
    kit.sky.sun.strength = 1 - evening;

    const away = 3.3, side = 0.55; // over the right shoulder
    const cx = me.x + Math.sin(look.turn) * away + Math.cos(look.turn) * side, cz = me.z + Math.cos(look.turn) * away - Math.sin(look.turn) * side;
    kit.camera.set({ position: [cx, 1.75 + look.up * away * 0.6, cz], target: [cx - Math.sin(look.turn) * 5, 1.65, cz - Math.cos(look.turn) * 5], fov: 55 });
    kit.frame(dt);
    requestAnimationFrame(tick);
  });
}

// Boxes of dark iron in one mesh: [middle x, y, z, half the size x, y, z].
function boxes(list) {
  const positions = [], normals = [], indices = [];
  for (const [x, y, z, a, b, c] of list) for (const axis of [0, 1, 2]) for (const s of [-1, 1]) {
    const n = positions.length / 3, half = [a, b, c], u = (axis + 1) % 3, v = (axis + 2) % 3;
    for (const [i, j] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
      const p = [x, y, z];
      p[axis] += s * half[axis]; p[u] += i * half[u]; p[v] += j * half[v];
      positions.push(...p);
      normals.push(...[0, 1, 2].map((k) => (k === axis ? s : 0)));
    }
    indices.push(...(s > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]).map((k) => n + k));
  }
  return { positions: new Float32Array(positions), normals: new Float32Array(normals), indices: new Uint32Array(indices), material: { base: [0.03, 0.032, 0.035], roughness: 0.5, metal: 0 } };
}
