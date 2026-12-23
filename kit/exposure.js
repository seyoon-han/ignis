// Automatic exposure (kit.post.exposure = 'auto'): meters every picture on the card and lets the eye follow in time. The tone curve reads the result from the same buffer, so there is no delay; the CPU gets a copy a few pictures later for kit.exposure and kit.stats.
import { shader, pipeline, buf } from './gpu.js';
const BU = GPUBufferUsage;
export class Exposure {
  constructor(gpu, timer) { this.gpu = gpu; this.timer = timer; this.value = null; this.info = null; this.busy = false; this.bg = new Map(); }
  async init() { const g = this.gpu, m = await shader(g, ['exposure.wgsl']), d = g.device; const e = (binding, x) => ({ binding, visibility: 4, ...x }); this.layout = d.createBindGroupLayout({ entries: [e(0, { buffer: {} }), e(1, { buffer: { type: 'storage' } }), e(2, { buffer: { type: 'storage' } }), e(3, { texture: { sampleType: 'unfilterable-float' } }), e(4, { texture: { sampleType: 'uint' } })] });
    [this.pCount, this.pAdapt] = await Promise.all([pipeline(g, m, 'count', [this.layout]), pipeline(g, m, 'adapt', [this.layout])]); this.ub = buf(g, 48, BU.UNIFORM | BU.COPY_DST, 'exposure', 'picture'); this.hist = buf(g, 1024, BU.STORAGE, 'histogram', 'picture'); this.state = buf(g, 32, BU.STORAGE | BU.COPY_SRC | BU.COPY_DST, 'exposure state', 'picture'); return this; }
  // goes on from an exposure that was measured before (after a lost device)
  resume(ev) { this.value = ev; this.gpu.device.queue.writeBuffer(this.state, 0, new Float32Array([ev, ev, 0, 0, 0, 0, 0, 0])); }
  forget() { this.bg.clear(); }
  // src: linear picture before exposure, its used part w x h; gA: guide image of the same size
  record(enc, src, gA, w, h, { exposure, bias = 0, range = [-6, 9], adapt = [0.35, 1.1], dt, reset }) { const auto = exposure === 'auto', b = new ArrayBuffer(48), f = new Float32Array(b), u = new Uint32Array(b); u.set([w, h, reset ? 1 : 0]); f.set([Math.min(Math.max(dt, 0), 0.25), auto ? bias : exposure + bias, range[0], range[1], auto ? 0 : 1, adapt[0], adapt[1]], 3); this.gpu.device.queue.writeBuffer(this.ub, 0, b);
    let m = this.bg.get(src); if (!m) this.bg.set(src, m = new Map()); let bg = m.get(gA); if (!bg) m.set(gA, bg = this.gpu.device.createBindGroup({ layout: this.layout, entries: [{ buffer: this.ub }, { buffer: this.hist }, { buffer: this.state }, src.createView(), gA.createView()].map((resource, binding) => ({ binding, resource })) }));
    const p = enc.beginComputePass({ label: 'exposure', timestampWrites: this.timer.tw('exposure') }); p.setBindGroup(0, bg); if (auto) { p.setPipeline(this.pCount); p.dispatchWorkgroups(32, 18); } p.setPipeline(this.pAdapt); p.dispatchWorkgroups(1); p.end();
    if (!auto) { this.value = exposure + bias; this.info = null; return; } if (this.busy) return; const rb = this.rb ||= buf(this.gpu, 32, BU.MAP_READ | BU.COPY_DST, 'exposure read', 'picture'); enc.copyBufferToBuffer(this.state, 0, rb, 0, 32); this.busy = true;
    return async () => { try { await rb.mapAsync(GPUMapMode.READ); const a = new Float32Array(rb.getMappedRange()); this.value = a[0]; this.info = { stops: a[0], goal: a[1], world: a[2], sky: a[3], worldShare: a[4] }; rb.unmap(); } catch { /* the device is gone */ } this.busy = false; }; }
}
