// The sun through the openings of rooms (kit.portals), sampled from the sun's side once per picture: wgsl/sun_points.wgsl. The path pass takes the places as lamps.
import { shader, pipeline, buf } from './gpu.js';
export class SunPoints {
  constructor(pipe) { this.pipe = pipe; this.pl = new Map(); this.wait = new Map(); }
  get buffer() { return this.b ||= buf(this.pipe.gpu, 1024 * 32, GPUBufferUsage.STORAGE | GPUBufferUsage.UNIFORM, 'sun points', 'picture'); }
  // true: this picture has the pass; the path pass is told so (flag F_PATCH), else it finds the patches by chance
  want(sun) { const P = this.pipe, S = P.S; if (!P.rooms || P.light !== 'rays' || !(Math.max(...sun.irradiance) > 0)) return false; const k = P.tlasVariant ? 1 : 0; if (this.pl.has(k)) return true;
    if (!this.wait.has(k)) this.wait.set(k, (async () => { const g = P.gpu, d = g.device; this.layout ||= d.createBindGroupLayout({ label: 'sun points', entries: [{ binding: 0, visibility: 4, buffer: { type: 'storage' } }] }); this.bg ||= d.createBindGroup({ layout: this.layout, entries: [{ binding: 0, resource: { buffer: this.buffer } }] });
      this.pl.set(k, await pipeline(g, await shader(g, [...P.base, 'sun_points.wgsl'], P.head), 'main', [S.gl, this.layout], { USE_TLAS: k })); })().catch((e) => { console.error('sun points', e); })); return false; }
  record(enc, sc) { const P = this.pipe; P.pass(enc, 'sun points', this.pl.get(P.tlasVariant ? 1 : 0), [sc, this.bg], 16, 1); }
}
