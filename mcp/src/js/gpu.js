// Runs in the page (and its workers) before the page's own scripts, only while a tool watches the tab.
// It keeps a list of what the page makes with WebGPU. It has no power the page does not have, so a page
// that finds it gains nothing; a page can lie to it, so the server treats all of it as data from the page.
// Cost: calls that make things are wrapped always; draw calls only during a capture; setPipeline and
// setBindGroup only while a shader is replaced.
(key => {
  const G = globalThis;
  if (G[key] || typeof GPUDevice === 'undefined') return;
  const raf = G.requestAnimationFrame?.bind(G), now = () => performance.now();
  const rec = new WeakMap();            // page object -> our record
  const counts = {}, buffers = new Map(), textures = new Map(), shaders = [], pipelines = [], devices = [], errors = [];
  let next = 1, buildErrors = 0;
  const label = o => String(o?.label ?? '').slice(0, 80);
  const orig = {};                      // 'GPUDevice.createBuffer' -> the browser's own function
  const wrap = (cls, name, make) => {
    const p = G[cls]?.prototype; if (!p?.[name]) return;
    const o = orig[cls + '.' + name] ??= p[name];
    Object.defineProperty(p, name, { value: make(o), configurable: true, writable: true, enumerable: true });
  };
  const unwrap = (cls, name) => { const o = orig[cls + '.' + name]; if (o) Object.defineProperty(G[cls].prototype, name, { value: o, configurable: true, writable: true, enumerable: true }); };

  // Memory: a thing is held until it is destroyed, or until neither the page nor a live bind group names it.
  const drop = r => { if (--r.refs <= 0) (r.kind === 'buffer' ? buffers : textures).delete(r.id); };
  const gone = new FinalizationRegistry(held => { for (const r of held) drop(r); });
  const hold = (obj, list) => { for (const r of list) r.refs++; if (list.length) gone.register(obj, list); };
  const track = (obj, r) => { rec.set(obj, r); (r.kind === 'buffer' ? buffers : textures).set(r.id, r); r.refs = 0; hold(obj, [r]); };
  const texel = f => { // bytes per texel; block formats per texel
    if (/^(bc[14]|etc2-rgb8|eac-r11)/.test(f)) return 0.5;
    const a = /^astc-(\d+)x(\d+)/.exec(f); if (a) return 16 / (a[1] * a[2]);
    if (/^(bc|etc2|eac)/.test(f)) return 1;
    if (/^(rgb10a2|rg11b10|rgb9e5|depth24plus$)/.test(f)) return 4;
    if (f === 'depth24plus-stencil8') return 4; if (f === 'depth32float-stencil8') return 5; if (f === 'stencil8') return 1;
    const m = /^(rgba|bgra|rg|r|depth)(\d+)/.exec(f); if (!m) return 4;
    return ({ rgba: 4, bgra: 4, rg: 2, r: 1, depth: 1 })[m[1]] * m[2] / 8;
  };
  const texBytes = t => { let b = 0; for (let i = 0; i < t.mipLevelCount; i++) b += Math.max(1, t.width >> i) * Math.max(1, t.height >> i) * (t.dimension === '3d' ? Math.max(1, t.depthOrArrayLayers >> i) : t.depthOrArrayLayers); return Math.round(b * texel(t.format) * t.sampleCount); };

  wrap('GPUAdapter', 'requestDevice', o => async function (desc) {
    let d = desc;                       // ask for timestamps too, so that a capture can time each pass
    if (this.features.has('timestamp-query')) { const f = new Set(desc?.requiredFeatures ?? []); f.add('timestamp-query'); d = Object.create(desc ?? null, { requiredFeatures: { value: [...f], enumerable: true } }); }
    const dev = await o.call(this, d);
    devices.push(new WeakRef(dev));
    dev.addEventListener('uncapturederror', e => { if (errors.length < 50) errors.push({ at: Math.round(now()), text: String(e.error?.message).slice(0, 600) }); });
    return dev;
  });
  wrap('GPUDevice', 'createBuffer', o => function (d) { const b = o.call(this, d); counts.buffers = (counts.buffers ?? 0) + 1; track(b, { kind: 'buffer', id: next++, label: label(b), bytes: b.size, usage: b.usage }); return b; });
  wrap('GPUDevice', 'createTexture', o => function (d) { const t = o.call(this, d); counts.textures = (counts.textures ?? 0) + 1; track(t, { kind: 'texture', id: next++, label: label(t), bytes: texBytes(t), size: [t.width, t.height, t.depthOrArrayLayers], format: t.format, mips: t.mipLevelCount, samples: t.sampleCount, usage: t.usage }); return t; });
  for (const c of ['GPUBuffer', 'GPUTexture']) wrap(c, 'destroy', o => function () { const r = rec.get(this); if (r) (r.kind === 'buffer' ? buffers : textures).delete(r.id); return o.call(this); });
  wrap('GPUTexture', 'createView', o => function (d) { const v = o.call(this, d), r = rec.get(this); if (r) { rec.set(v, { kind: 'view', of: r }); hold(v, [r]); } return v; });

  // Shaders and pipelines.
  const live = new Map();               // shader id -> replacement module
  const swapped = new WeakMap();        // the page's pipeline -> ours
  const layouts = new WeakMap();        // automatic layout -> { pipeline, index }
  const groups = new WeakMap(), made = new WeakMap(), allGroups = [];
  const call = (dev, name, ...a) => orig['GPUDevice.' + name].call(dev, ...a);
  wrap('GPUDevice', 'createShaderModule', o => function (d) {
    const m = o.call(this, d), s = { id: 's' + (shaders.length + 1), label: label(m), code: String(d.code), dev: this };
    shaders.push(s); rec.set(m, s); return m;
  });
  const stages = ['vertex', 'fragment', 'compute'];
  const usesOf = d => [...new Set(stages.map(k => rec.get(d[k]?.module)?.id).filter(Boolean))];
  const redirect = d => { // the page's descriptor with replaced modules in it
    const over = {}; for (const k of stages) { const s = rec.get(d[k]?.module); if (s && live.has(s.id)) over[k] = { value: Object.create(d[k], { module: { value: live.get(s.id), enumerable: true } }), enumerable: true }; }
    return Object.keys(over).length ? Object.create(d, over) : null;
  };
  const note = (dev, kind, p, d, t0, ms) => {
    const r = { id: 'p' + (pipelines.length + 1), kind, label: label(p), at: Math.round(t0), ms, uses: usesOf(d), ref: new WeakRef(p), dev };
    pipelines.push(r); rec.set(p, { ...r, desc: d, auto: d.layout === 'auto' });
    const n = redirect(d); if (n) swapped.set(p, call(dev, kind === 'render' ? 'createRenderPipeline' : 'createComputePipeline', n));
    return r;
  };
  for (const [name, kind] of [['createRenderPipeline', 'render'], ['createComputePipeline', 'compute']]) {
    wrap('GPUDevice', name, o => function (d) {
      const t0 = now(); call(this, 'pushErrorScope', 'out-of-memory'); // answers when the graphics process has done this call; does not hide validation errors
      let p; try { p = o.call(this, d); } finally { var done = call(this, 'popErrorScope'); }
      const r = note(this, kind, p, d, t0, null); done.then(e => { r.ms = now() - t0; if (e) errors.push({ at: Math.round(now()), text: 'out of memory: ' + e.message }); }, () => {});
      return p;
    });
    wrap('GPUDevice', name + 'Async', o => function (d) { const t0 = now(); return o.call(this, d).then(p => { note(this, kind, p, d, t0, now() - t0); return p; }, e => { buildErrors++; throw e; }); });
  }
  for (const n of ['pushErrorScope', 'popErrorScope']) orig['GPUDevice.' + n] = GPUDevice.prototype[n];
  for (const c of ['GPURenderPipeline', 'GPUComputePipeline']) wrap(c, 'getBindGroupLayout', o => function (i) { const l = o.call(this, i); if (rec.get(this)?.auto) layouts.set(l, { pipeline: this, index: i }); return l; });
  wrap('GPUDevice', 'createBindGroup', o => function (d) {
    const g = o.call(this, d), held = [];
    for (const e of d.entries) { const r = e.resource, k = rec.get(r?.buffer ?? r); if (k?.kind === 'view') held.push(k.of); else if (k?.kind === 'buffer' || k?.kind === 'texture') held.push(k); }
    hold(g, held);
    const from = layouts.get(d.layout); if (from) { groups.set(g, { d, from, dev: this }); if (allGroups.length < 20000) allGroups.push(new WeakRef(g)); }
    return g;
  });
  const regroup = (g, info, pipe) => { let m = made.get(g); if (m?.pipe !== pipe) { m = { pipe, g: call(info.dev, 'createBindGroup', Object.create(info.d, { layout: { value: orig[pipe.constructor.name + '.getBindGroupLayout'].call(pipe, info.from.index), enumerable: true } })) }; made.set(g, m); } return m.g; };
  const passes = ['GPURenderPassEncoder', 'GPUComputePassEncoder', 'GPURenderBundleEncoder'];
  const steer = on => { for (const c of passes) if (on) {
      wrap(c, 'setPipeline', o => function (p) { return o.call(this, swapped.get(p) ?? p); });
      wrap(c, 'setBindGroup', o => function (i, g, ...rest) { const info = g && groups.get(g), pipe = info && swapped.get(info.from.pipeline); return o.call(this, i, pipe ? regroup(g, info, pipe) : g, ...rest); });
    } else { unwrap(c, 'setPipeline'); unwrap(c, 'setBindGroup'); } };
  const talk = async m => (await m.getCompilationInfo()).messages.slice(0, 30).map(x => ({ type: x.type, line: x.lineNum, column: x.linePos, text: x.message.slice(0, 500) }));

  async function replace(id, code) {
    const s = shaders.find(x => x.id === id); if (!s) return { ok: false, why: 'no shader ' + id };
    call(s.dev, 'pushErrorScope', 'validation'); const m = call(s.dev, 'createShaderModule', { label: s.label, code }); const bad = call(s.dev, 'popErrorScope');
    const messages = await talk(m), e = await bad;
    if (e || messages.some(x => x.type === 'error')) return { ok: false, why: 'the shader does not compile; nothing was changed', messages, error: messages.length ? undefined : e?.message.slice(0, 600) };
    const before = live.get(id); live.set(id, m);
    const back = why => { before ? live.set(id, before) : live.delete(id); return { ok: false, why: why + '; nothing was changed', messages }; };
    const pairs = [];
    for (const r of pipelines) if (r.uses.includes(id)) { const p = r.ref.deref(); if (!p) continue; const t0 = now();
      try { pairs.push([p, await call(s.dev, r.kind === 'render' ? 'createRenderPipelineAsync' : 'createComputePipelineAsync', redirect(rec.get(p).desc)), now() - t0]); } catch (x) { return back(`pipeline ${r.id} does not accept it: ${String(x.message).slice(0, 600)}`); } }
    const mine = new Map(pairs);
    for (const w of allGroups) { const g = w.deref(), info = g && groups.get(g), pipe = info && mine.get(info.from.pipeline); if (!pipe) continue;
      call(info.dev, 'pushErrorScope', 'validation'); const was = made.get(g); made.delete(g); regroup(g, info, pipe); const x = await call(info.dev, 'popErrorScope');
      if (x) { was ? made.set(g, was) : made.delete(g); return back('it does not use the same bindings as the old one: ' + x.message.slice(0, 400)); } }
    for (const [p, n] of pairs) swapped.set(p, n);
    steer(true); const seen = errors.length; await frames(3);
    return { ok: true, messages, pipelines: pairs.length, build_ms: pairs.map(p => +p[2].toFixed(1)), errors_after: errors.slice(seen) };
  }
  function undo(id) {
    if (!live.has(id)) return { ok: false, why: id + ' is not replaced' };
    live.delete(id);
    for (const r of pipelines) if (r.uses.includes(id)) { const p = r.ref.deref(); if (!p) continue; const n = redirect(rec.get(p).desc); n ? swapped.set(p, call(r.dev, r.kind === 'render' ? 'createRenderPipeline' : 'createComputePipeline', n)) : swapped.delete(p); }
    if (!live.size) steer(false); return { ok: true };
  }
  const frames = n => new Promise(r => { const t = setTimeout(r, 1000); const f = () => n-- > 0 ? raf(f) : (clearTimeout(t), r()); raf ? f() : r(); });

  Object.defineProperty(G, key, { enumerable: false, value: {
    frames, replace, undo,
    shaders: () => shaders.map(s => ({ id: s.id, label: s.label, bytes: s.code.length, replaced: live.has(s.id), used_by: pipelines.filter(p => p.uses.includes(s.id)).map(p => p.id).slice(0, 20) })),
    code: id => shaders.find(s => s.id === id)?.code ?? null,
    state: () => {
      const top = (m, n) => [...m.values()].sort((a, b) => b.bytes - a.bytes).slice(0, n).map(({ refs, id, kind, ...r }) => r), sum = m => [...m.values()].reduce((a, b) => a + b.bytes, 0);
      return { made: counts, buffers: { held: buffers.size, bytes: sum(buffers), largest: top(buffers, 12) }, textures: { held: textures.size, bytes: sum(textures), largest: top(textures, 12) },
        pipelines: { made: pipelines.length, failed: buildErrors, total_ms: +pipelines.reduce((a, p) => a + (p.ms ?? 0), 0).toFixed(1), slowest: [...pipelines].sort((a, b) => (b.ms ?? 0) - (a.ms ?? 0)).slice(0, 15).map(p => ({ id: p.id, kind: p.kind, label: p.label, ms: p.ms == null ? null : +p.ms.toFixed(2), at_ms: p.at, shaders: p.uses })) },
        shaders: shaders.length, errors: errors.slice(-10), devices: devices.filter(d => d.deref()).length };
    } } });
})(KEY)
