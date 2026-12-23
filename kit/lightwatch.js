// Tells the light memories of the kit (the light cache of the distance field) how much of what they remember is still true.
// A cache that averages over seconds keeps the noon in the night: old light is scaled by the change of sun and sky, and forgotten faster while the light changes. Lamps that move or switch only touch the cells around them.
const lum = (c) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2], LONG = 24;
export class LightWatch {
  constructor() { this.last = null; this.em = new Map(); }
  // sun: { dir (towards the sun), irradiance }, sky: mean radiance rgb, emitters: iterable of instances with .emit [{ pos, I }] and .glow
  // -> { scale: rgb factor for remembered light, cap: longest memory (updates per cell), jump: the light changed at once, spheres: [[x, y, z, r, cap]] }
  tick({ sun, sky, emitters }) {
    const up = Math.max(0.15, sun.dir[1]), s = sun.irradiance.map((v) => v * up / Math.PI), T = s.map((v, i) => v + sky[i] + 1e-6), prev = this.last; this.last = { T, dir: sun.dir, s };
    const spheres = [], now = new Map(), amb = Math.max(lum(T), 1e-5); // light level that a lamp has to beat to matter
    for (const it of emitters) { if (!it.alive || !it.emit) continue; const parts = []; now.set(it, parts); for (const [k, e] of it.emit.entries()) { const I = lum(e.I) * Math.max(0, it.glow) / 4, was = this.em.get(it)?.[k]; parts.push({ pos: e.pos, I });
      const p0 = was ? was.pos : e.pos, I0 = was ? was.I : 0, big = Math.max(I, I0); if (!(big > 0)) continue; const d = Math.hypot(...e.pos.map((v, i) => v - p0[i])), dI = Math.abs(I - I0) / big; if (d < 1e-3 && dI < 0.004) continue;
      const r = Math.min(60, Math.sqrt(big / (0.3 * amb * Math.PI))), cap = dI > 0.4 ? 1 : Math.max(5, Math.min(LONG, 0.4 / Math.max(dI, d / 2))); if (r > 0.3) spheres.push([...e.pos.map((v, i) => (v + p0[i]) / 2), r + d / 2, cap]); } }
    for (const [it, parts] of this.em) for (const [k, was] of parts.entries()) if (!now.get(it)?.[k] && was.I > 0) spheres.push([...was.pos, Math.min(60, Math.sqrt(was.I / (0.3 * amb * Math.PI))), 1]);
    this.em = now; while (spheres.length > 4) { const a = spheres.pop(), b = spheres[3], d = Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]); b[3] = Math.max(b[3], a[3] + d); b[4] = Math.min(b[4], a[4]); }
    if (!prev) return { scale: [1, 1, 1], cap: LONG, jump: false, spheres };
    const turn = Math.hypot(...sun.dir.map((v, i) => v - prev.dir[i])) * lum(s) / amb, ratio = T.map((v, i) => v / prev.T[i]), change = Math.max(...ratio.map((v) => Math.abs(Math.log(v)))) + turn, jump = change > 0.35, scale = ratio.map((v) => Math.min(v, jump ? 1 : 1 + (v - 1) * 0.5)); // darker: at once; brighter: half way, the rest is measured. After a jump all of it: what was remembered may be lamp light, which the sun does not make brighter
    return { scale, cap: Math.max(1, Math.min(LONG, 0.35 / Math.max(change * 4, 1e-6))), jump, spheres }; }
}
