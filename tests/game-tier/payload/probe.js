// Runs in a page, frame or worker. Reports what this context may see, what it is given, and that what it is given really works.
async function probe() {
  const MDI = 'chromium-experimental-multi-draw-indirect', TS = 'chromium-experimental-timestamp-query-inside-passes', RT = 'chromium-experimental-sampling-resource-table', ALL = [MDI, TS, RT];
  const r = { origin: self.origin, gpu: !!navigator.gpu }; if (!r.gpu) return r;
  try {
    const get = () => navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
    const a = await get(); if (!a) return { ...r, adapter: false };
    r.names = { mdi: 'multiDrawIndirect' in GPURenderPassEncoder.prototype, table: 'createResourceTable' in GPUDevice.prototype };
    r.offered = ALL.filter((f) => a.features.has(f)); r.forced = {};
    for (const f of ALL) try { const d = await (await get()).requestDevice({ requiredFeatures: [f] }); r.forced[f] = d.features.has(f) ? 'granted' : 'missing'; d.destroy(); } catch (e) { r.forced[f] = e.name; }
    const d = await a.requestDevice({ requiredFeatures: [...r.offered, ...['timestamp-query', 'indirect-first-instance'].filter((f) => a.features.has(f))] }), errs = r.errors = [];
    d.lost.then((i) => { if (i.reason !== 'destroyed') r.lost = i.message.slice(0, 400); }); d.onuncapturederror = (e) => errs.push(e.error.message.slice(0, 200)); r.works = {};
    const B = GPUBufferUsage, buf = (size, usage) => d.createBuffer({ size, usage }), tex = (w, u) => d.createTexture({ size: [w, 1], format: 'rgba8unorm', usage: u });
    const read = async (rec) => { const e = d.createCommandEncoder(), out = buf(256, B.COPY_DST | B.MAP_READ); rec(e, out); d.queue.submit([e.finish()]); await out.mapAsync(1); return out.getMappedRange().slice(0); };
    if (r.offered.includes(MDI) && r.names.mdi) { // two indirect draws, one pixel each: red then green
      const m = d.createShaderModule({ code: `struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) k: u32 }; @vertex fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> O { return O(vec4f(f32(k) - 1.0 + f32(i & 1u), f32(i >> 1u) * 2.0 - 1.0, 0.5, 1.0), k); } @fragment fn fs(v: O) -> @location(0) vec4f { return select(vec4f(1, 0, 0, 1), vec4f(0, 1, 0, 1), v.k == 1u); }` });
      const p = await d.createRenderPipelineAsync({ layout: 'auto', vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba8unorm' }] }, primitive: { topology: 'triangle-strip' } });
      const ind = buf(32, B.INDIRECT | B.COPY_DST), t = tex(2, 0x11), qs = d.createQuerySet({ type: 'timestamp', count: 2 }), qb = buf(16, B.QUERY_RESOLVE | B.COPY_SRC); d.queue.writeBuffer(ind, 0, new Uint32Array([4, 1, 0, 0, 4, 1, 0, 1]));
      const g = await read((e, out) => { const q = e.beginRenderPass({ colorAttachments: [{ view: t.createView(), loadOp: 'clear', storeOp: 'store' }] }); q.setPipeline(p); q.multiDrawIndirect(ind, 0, 2); q.end(); e.copyTextureToBuffer({ texture: t }, { buffer: out, bytesPerRow: 256 }, [2, 1]); });
      r.works.mdi = [...new Uint8Array(g, 0, 8)].join() === '255,0,0,255,0,255,0,255';
      if (r.offered.includes(TS)) { const n = errs.length; const s = await read((e, out) => { const q = e.beginRenderPass({ colorAttachments: [{ view: t.createView(), loadOp: 'clear', storeOp: 'store' }] }); q.writeTimestamp(qs, 0); q.setPipeline(p); q.multiDrawIndirect(ind, 0, 2); q.writeTimestamp(qs, 1); q.end(); e.resolveQuerySet(qs, 0, 2, qb, 0); e.copyBufferToBuffer(qb, 0, out, 0, 16); }); const [x, y] = new BigUint64Array(s, 0, 2); r.works.stamps = x > 0n && y >= x && errs.length === n; }
    }
    if (r.offered.includes(RT) && r.names.table) { // read two textures by index from one table
      const m = d.createShaderModule({ code: `enable chromium_experimental_resource_table; @group(0) @binding(0) var<storage, read_write> o: array<vec4f>; @compute @workgroup_size(2) fn main(@builtin(global_invocation_id) g: vec3u) { o[g.x] = textureLoad(getResource<texture_2d<f32>>(g.x), vec2u(0), 0); }` });
      const bgl = d.createBindGroupLayout({ entries: [{ binding: 0, visibility: 4, buffer: { type: 'storage' } }] }), p = await d.createComputePipelineAsync({ layout: d.createPipelineLayout({ bindGroupLayouts: [bgl], usesResourceTable: true }), compute: { module: m } });
      const table = d.createResourceTable({ size: 2 }), o = buf(32, B.STORAGE | B.COPY_SRC), bg = d.createBindGroup({ layout: bgl, entries: [{ binding: 0, resource: { buffer: o } }] });
      [[255, 0, 0, 255], [0, 0, 255, 255]].forEach((c, i) => { const t = tex(1, GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST); d.queue.writeTexture({ texture: t }, new Uint8Array(c), {}, [1, 1]); table.update(i, t.createView()); });
      const g = await read((e, out) => { const c = e.beginComputePass(); c.setPipeline(p); c.setBindGroup(0, bg); c.setResourceTable(table); c.dispatchWorkgroups(1); c.end(); e.copyBufferToBuffer(o, 0, out, 0, 32); });
      r.works.table = [...new Float32Array(g, 0, 8)].join() === '1,0,0,1,0,0,1,1';
    }
  } catch (e) { r.error = String(e.stack || e).slice(0, 300); await new Promise((ok) => setTimeout(ok, 100)); }
  return r;
}
