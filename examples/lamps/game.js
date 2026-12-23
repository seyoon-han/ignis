// Your game. Change it and save: `ignis run` loads it again and shows errors in its terminal.
// Move with WASD or the arrow keys and collect the lamps.
import { createKit, quat } from '../../kit/index.js';
import { box, createFigure } from './figure.js';
import { sound } from './sound.js';
import { load, store } from './save.js';

// A sealed game runs no code made from text. This lets the kit start its worker, from your own files only.
globalThis.trustedTypes?.createPolicy('default', { createScriptURL: (url) => {
  if (new URL(url, location.href).origin !== location.origin) throw Error(`not a file of this game: ${url}`);
  return url;
} });

const info = document.getElementById('info');
const save = load();
save.starts++;
store(save);

try { await main(); } catch (e) { info.textContent = `This game could not start.\n${e.message}`; throw e; }

async function main() {
  // The kit asks the graphics device what it can do (ray query, upscaler, denoiser) and uses what is
  // there. In a browser without them it lights the scene in other ways: the same files run everywhere.
  // It draws as soon as it can, at the first start on a computer with simpler light, and goes over to
  // the full picture while the game runs. A game that wants to wait for that: `await kit.full`.
  const kit = await createKit({ canvas: document.getElementById('view'), quality: 'auto' });

  // Everything at once: waiting for one thing after the other makes the start longer.
  const [floor, wall, lamp, figure] = await Promise.all([
    kit.addMesh('floor', box([24, 0.2, 24], [0, -0.1, 0], [0.55, 0.55, 0.5])),
    kit.addMesh('wall', box([0.4, 1.6, 8], [0, 0.8, 0], [0.7, 0.25, 0.15])),
    kit.addMesh('lamp', box([0.3, 0.3, 0.3], [0, 0, 0], [1, 0.8, 0.3], { emissive: [6, 4, 1] })),
    createFigure(kit),
  ]);
  floor.add('floor');
  wall.add('wall', { position: [-4, 0, -1] });
  wall.add('wall', { position: [5, 0, 2], rotation: quat.fromAxisAngle([0, 1, 0], 0.6) });
  const places = [[-2, -3], [3, -2], [2, 4], [-5, 3], [0, -6]];
  const lamps = places.map(([x, z], i) => lamp.add('lamp', { position: [x, 0.6, z] }));
  lamps.forEach((o, i) => { if (save.found.includes(i)) o.remove(); });

  kit.sky = { sun: { direction: [-0.4, -0.7, -0.5], strength: 1 }, intensity: 0.7 };

  const keys = new Set();
  addEventListener('keydown', (e) => { sound.wake(); keys.add(e.code); });
  addEventListener('keyup', (e) => keys.delete(e.code));
  addEventListener('blur', () => keys.clear());
  addEventListener('pagehide', () => store(save));
  document.addEventListener('visibilitychange', () => store(save));

  const down = (a, b) => keys.has(a) || keys.has(b) ? 1 : 0;
  let last, frames = 0, stored = 0, got = '';
  requestAnimationFrame(function tick(now) {
    const dt = Math.min(0.05, (now - (last ?? now)) / 1000);
    last = now;
    const x = down('KeyD', 'ArrowRight') - down('KeyA', 'ArrowLeft'), z = down('KeyS', 'ArrowDown') - down('KeyW', 'ArrowUp');
    const walking = x !== 0 || z !== 0;
    if (walking) {
      const n = 2.5 * dt / Math.hypot(x, z);
      save.x = Math.max(-11, Math.min(11, save.x + x * n));
      save.z = Math.max(-11, Math.min(11, save.z + z * n));
      save.facing = Math.atan2(x, z);
    }
    if (figure.update(dt, save, walking)) sound.step();
    for (let i = 0; i < places.length; i++) {
      if (save.found.includes(i) || Math.hypot(save.x - places[i][0], save.z - places[i][1]) > 0.7) continue;
      lamps[i].remove();
      save.found.push(i);
      store(save);
      sound.found();
    }
    if (walking && (stored += dt) > 1) { stored = 0; store(save); }
    kit.camera.set({ position: [save.x, 4, save.z + 6], target: [save.x, 0.8, save.z], fov: 50 });
    const drawn = kit.frame(dt); // false until there is something to draw with

    if (drawn && frames++ % 30 === 0) {
      // What this browser and this graphics card gave the game. Worth having in a bug report:
      // a sealed game has no developer tools.
      const s = kit.stats;
      const what = `light: ${kit.route}, ray query: ${kit.info.hwRayQuery ? 'yes' : 'no'}, upscaler: ${s.upscaler}, denoiser: ${s.denoiser}`;
      if (kit.isFull && what !== got) { got = what; save.graphics = what; store(save); console.log(`start ${save.starts}, lamps ${save.found.length}, ${what}`); }
      info.textContent = `lamps ${save.found.length} of ${places.length}   start ${save.starts}\n${what}`;
    }
    requestAnimationFrame(tick);
  });
}
