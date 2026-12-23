// Records one frame: every pass, draw and dispatch between two animation frame callbacks.
// It wraps the methods only for that time, on the prototypes, so it also works on a page that is already running.
async () => {
  const G = globalThis; if (typeof GPUDevice === 'undefined') return null;
  const raf = G.requestAnimationFrame?.bind(G); if (!raf) return { error: 'no animation frames here' };
  const undo = [], list = [], open = new WeakMap(), queue = { submits: 0, command_buffers: 0, writes: 0, write_bytes: 0 };
  const views = new WeakMap(); let on = false, stamps = null, used = 0, dev = null, cut = 0;
  const patch = (cls, name, make) => { const p = G[cls]?.prototype, o = p?.[name]; if (!o) return; p[name] = make(o); undo.push(() => { p[name] = o; }); };
  const L = o => String(o?.label ?? '').slice(0, 60);
  const start = (kind, desc) => { const r = { kind, label: L(desc) }; if (list.length < 400) list.push(r); else cut++; return r; };
  const time = (enc, desc, r) => { // two timestamps around the pass, unless the page takes its own
    if (!stamps || desc?.timestampWrites || used + 2 > 512) return desc; r.q = used; used += 2;
    return Object.create(desc ?? null, { timestampWrites: { value: { querySet: stamps, beginningOfPassWriteIndex: r.q, endOfPassWriteIndex: r.q + 1 }, enumerable: true } });
  };
  patch('GPUTexture', 'createView', o => function (d) { const v = o.call(this, d); if (on) views.set(v, `${this.format} ${this.width}x${this.height}${this.sampleCount > 1 ? ' x' + this.sampleCount : ''}`); return v; });
  const target = v => views.get(v) ?? (v instanceof G.GPUTexture ? `${v.format} ${v.width}x${v.height}` : 'made before the capture');
  patch('GPUCommandEncoder', 'beginRenderPass', o => function (d) {
    if (!on) return o.call(this, d); const r = start('render', d); Object.assign(r, { draws: 0, vertices: 0, instances: 0, indirect: 0, pipelines: [] });
    r.color = [...d.colorAttachments].filter(Boolean).map(a => `${target(a.view)} ${a.loadOp}/${a.storeOp}`); if (d.depthStencilAttachment) r.depth = `${target(d.depthStencilAttachment.view)} ${d.depthStencilAttachment.depthLoadOp ?? '-'}/${d.depthStencilAttachment.depthStoreOp ?? '-'}`;
    const p = o.call(this, time(this, d, r)); open.set(p, r); return p; });
  patch('GPUCommandEncoder', 'beginComputePass', o => function (d) { if (!on) return o.call(this, d); const r = start('compute', d); Object.assign(r, { dispatches: 0, groups: [], indirect: 0, pipelines: [] }); const p = o.call(this, time(this, d, r)); open.set(p, r); return p; });
  for (const c of ['GPURenderPassEncoder', 'GPUComputePassEncoder']) patch(c, 'setPipeline', o => function (p) { const r = open.get(this); if (r) { r.switches = (r.switches ?? 0) + 1; const l = L(p) || '(no label)'; if (r.pipelines.length < 12 && !r.pipelines.includes(l)) r.pipelines.push(l); } return o.call(this, p); });
  const R = 'GPURenderPassEncoder', C = 'GPUComputePassEncoder', E = 'GPUCommandEncoder', Q = 'GPUQueue';
  for (const n of ['draw', 'drawIndexed']) patch(R, n, o => function (count, inst = 1, ...a) { const r = open.get(this); if (r) { r.draws++; r.vertices += count * inst; r.instances += inst; } return o.call(this, count, inst, ...a); });
  for (const n of ['drawIndirect', 'drawIndexedIndirect', 'multiDrawIndirect', 'multiDrawIndexedIndirect']) patch(R, n, o => function (...a) { const r = open.get(this); if (r) { r.draws++; r.indirect++; } return o.apply(this, a); });
  patch(R, 'executeBundles', o => function (b) { const r = open.get(this); if (r) r.bundles = (r.bundles ?? 0) + [...b].length; return o.call(this, b); });
  patch(C, 'dispatchWorkgroups', o => function (x, y = 1, z = 1) { const r = open.get(this); if (r) { r.dispatches++; if (r.groups.length < 8) r.groups.push([x, y, z].join('x')); } return o.call(this, x, y, z); });
  patch(C, 'dispatchWorkgroupsIndirect', o => function (...a) { const r = open.get(this); if (r) { r.dispatches++; r.indirect++; } return o.apply(this, a); });
  for (const n of ['copyBufferToBuffer', 'copyBufferToTexture', 'copyTextureToBuffer', 'copyTextureToTexture', 'clearBuffer', 'resolveQuerySet']) patch(E, n, o => function (...a) { if (on) { const last = list.at(-1); if (last?.kind === n) last.times++; else start(n, null).times = 1; } return o.apply(this, a); });
  patch(Q, 'submit', o => function (b) { if (on) { queue.submits++; queue.command_buffers += [...b].length; } return o.call(this, b); });
  patch(Q, 'writeBuffer', o => function (b, off, data, dOff, size) { if (on) { queue.writes++; const e = ArrayBuffer.isView(data) && !(data instanceof DataView) ? data.BYTES_PER_ELEMENT : 1; queue.write_bytes += size != null ? size * e : data.byteLength - (dOff ?? 0) * e; } return size != null ? o.call(this, b, off, data, dOff, size) : dOff != null ? o.call(this, b, off, data, dOff) : o.call(this, b, off, data); });
  for (const n of ['writeTexture', 'copyExternalImageToTexture']) patch(Q, n, o => function (...a) { if (on) queue[n] = (queue[n] ?? 0) + 1; return o.apply(this, a); });
  // The device is found when the page makes its command encoder.
  patch('GPUDevice', 'createCommandEncoder', o => function (d) { if (on && !dev) { dev = this; if (this.features.has('timestamp-query')) try { stamps = this.createQuerySet({ type: 'timestamp', count: 512 }); } catch {} } return o.call(this, d); });
  const tick = () => new Promise((ok, no) => { const t = setTimeout(() => no(new Error('the page draws no frames (hidden tab?)')), 3000); raf(() => { clearTimeout(t); ok(); }); });
  try {
    await tick(); on = true; const t0 = performance.now(); await tick(); on = false; const ms = performance.now() - t0;
    let gpu; if (stamps && used) { const e = dev.createCommandEncoder(), size = used * 8, a = dev.createBuffer({ size, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }), b = dev.createBuffer({ size, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
      e.resolveQuerySet(stamps, 0, used, a, 0); e.copyBufferToBuffer(a, 0, b, 0, size); dev.queue.submit([e.finish()]); await b.mapAsync(GPUMapMode.READ); const v = new BigUint64Array(b.getMappedRange());
      let lo = null, hi = null; for (const r of list) if (r.q != null) { const x = v[r.q], y = v[r.q + 1]; if (y >= x && y) { r.gpu_ms = Number(y - x) / 1e6; lo = lo == null || x < lo ? x : lo; hi = hi == null || y > hi ? y : hi; } }
      gpu = { passes_ms: +list.reduce((s, r) => s + (r.gpu_ms ?? 0), 0).toFixed(3), first_to_last_ms: lo == null ? null : Number(hi - lo) / 1e6 }; a.destroy(); b.destroy(); stamps.destroy(); }
    for (const r of list) { delete r.q; if (r.gpu_ms != null) r.gpu_ms = +r.gpu_ms.toFixed(3); }
    return { between_callbacks_ms: +ms.toFixed(2), gpu_time: gpu ?? 'not known: the page\'s device was made without timestamp-query (gpu with watch: true adds it)', queue, passes: list, passes_not_listed: cut };
  } catch (e) { return { error: String(e.message) }; } finally { on = false; for (const f of undo.reverse()) f(); }
}
