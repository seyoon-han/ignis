// A town square from a glTF file: day and night, smoke from a chimney, a lantern that hangs in the air.
// Drag to look round, wheel to come nearer, 1 2 3 to choose how the light is made, space to stop the time.
import { createKit } from '../../kit/index.js';

const info = document.getElementById('info');
try { await main(); } catch (e) { info.textContent = `This example could not start.\n${e.message}`; throw e; }

async function main() {
  const kit = await createKit({ canvas: document.getElementById('view'), quality: 'auto' });
  const [square, lantern] = await Promise.all([kit.load('../lamplighter/square.glb'), kit.load('../lamplighter/lantern.glb', { asTemplates: true })]);
  const lamp = lantern.add(lantern.names[0], { position: [1.2, 2.6, 3.4], scale: 1.6 });
  const sparks = kit.particles('sparks', { on: lamp, position: [0, -0.16, 0], rate: 6, max: 200 });
  kit.particles('smoke', { position: [-6.56, 9.3, -9.55], warm: 8, rate: 14, wind: [0.5, 0.5, 0.15] });

  // The kit can draw at once, in flat colours, while the pictures of the surfaces come in. Here we wait for them.
  await Promise.all([square.textures.done(), lantern.textures.done()]);

  const view = { turn: 0.35, height: 0.12, away: 11 }, canvas = kit.canvas;
  let held = false, stopped = false;
  canvas.addEventListener('pointerdown', () => { held = true; });
  addEventListener('pointerup', () => { held = false; });
  addEventListener('pointermove', (e) => {
    if (!held) return;
    view.turn -= e.movementX * 0.005;
    view.height = Math.max(0.02, Math.min(1.2, view.height + e.movementY * 0.004));
  });
  canvas.addEventListener('wheel', (e) => { view.away = Math.max(2.5, Math.min(11.5, view.away + e.deltaY * 0.01)); }, { passive: true });
  addEventListener('keydown', (e) => {
    const route = { Digit1: 'plain', Digit2: 'field', Digit3: 'rays' }[e.code];
    if (route) kit.useRoute(route);
    if (e.code === 'Space') stopped = !stopped;
  });

  // One day in two minutes, from the middle of the morning. The night has a moon and goes by faster.
  let hour = Number(new URLSearchParams(location.search).get('hour') ?? 10), last = performance.now(), pictures = 0;
  requestAnimationFrame(function tick(now) {
    const dt = Math.min(0.05, Math.max(0, now - last) / 1000);
    last = now;
    const night = hour < 6 || hour > 19;
    if (!stopped) hour = (hour + dt * (night ? 0.5 : 0.2)) % 24;
    const a = night ? Math.PI * (((hour + 5) % 24) / 11) : Math.PI * ((hour - 6) / 13);
    const up = Math.max(0.08, Math.sin(a)), low = 1 - Math.min(1, Math.sin(a) * 2);
    kit.sky = {
      sun: { direction: [-Math.cos(a), -up, -0.45], strength: night ? 0.02 : 1, color: night ? [0.6, 0.75, 1] : [1, 1 - 0.35 * low, 1 - 0.65 * low] },
      intensity: night ? 0.02 : 0.25 + 0.55 * Math.min(1, Math.sin(a) * 1.5),
    };
    lamp.glow = night ? 1 : 0.4;
    sparks.rate = night ? 12 : 0;
    if (!held && !stopped) view.turn += dt * 0.03;
    const { turn, height, away } = view;
    kit.camera.set({ position: [Math.sin(turn) * away, 1.6 + height * away * 0.5, Math.cos(turn) * away], target: [0, 1.9, 0], fov: 55 });
    if (kit.frame(dt) && pictures++ % 30 === 0) {
      const s = kit.stats, clock = `${String(Math.floor(hour)).padStart(2, '0')}:${String(Math.floor(hour % 1 * 60)).padStart(2, '0')}`;
      info.textContent = `${clock}   light: ${s.route}   ${s.size.join('x')}   graphics card ${s.gpuMs.toFixed(1)} ms   ${(s.triangles / 1e6).toFixed(2)} million triangles`;
    }
    requestAnimationFrame(tick);
  });
}
