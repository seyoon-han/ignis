// How much light follows from light that falls into a room with named openings, per colour (wgsl/room_colour.wgsl). The path pass ends its paths early with it.
import { shader, pipeline, buf } from './gpu.js';
export class RoomColour {
  constructor(pipe) { this.pipe = pipe; this.pl = new Map(); this.wait = new Map(); }
  get buffer() { return this.b ||= buf(this.pipe.gpu, 1292 * 16, GPUBufferUsage.STORAGE | GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_SRC, 'colour of rooms', 'picture'); }
  // Until the shader is there the buffer holds nothing, and the paths keep their length.
  record(enc, sc) {
    const P = this.pipe, S = P.S, rooms = S.portals.slice(0, 4).filter((p) => p.room); if (!rooms.length || P.light !== 'rays') return; const k = P.tlasVariant ? 1 : 0;
    if (!this.pl.has(k)) { if (!this.wait.has(k)) this.wait.set(k, (async () => { const g = P.gpu, d = g.device; this.layout ||= d.createBindGroupLayout({ label: 'colour of rooms', entries: [{ binding: 0, visibility: 4, buffer: { type: 'storage' } }] }); this.bg ||= d.createBindGroup({ layout: this.layout, entries: [{ binding: 0, resource: { buffer: this.buffer } }] });
      const m = await shader(g, [...P.base, 'room_colour.wgsl'], P.head), of = (entry) => pipeline(g, m, entry, [S.gl, this.layout], { USE_TLAS: k }); this.pl.set(k, await Promise.all([of('main'), of('sum')])); })().catch((e) => { console.error('colour of rooms', e); })); return; }
    const key = JSON.stringify(rooms.map((p) => p.room)) + S.inst.length, all = P.n === 0 || key !== this.key; this.key = key; const [main, sum] = this.pl.get(k); P.pass(enc, 'colour of rooms', main, [sc, this.bg], all ? 64 : 1, 1); P.pass(enc, 'colour of rooms, sum', sum, [sc, this.bg], 1, 1);
  }
}
