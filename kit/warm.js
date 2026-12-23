// warm.js: make every pipeline before play, without a frozen picture, and catch the ones that were missed.
//
//   import { record, warm, guard, saveList, loadList } from './kit/warm.js';
//   const rec = record(device);                 // development: remembers every pipeline the game makes
//   ... play every level once ...  download(JSON.stringify(rec.list()));
//
//   const list = await loadList('game') ?? shippedList;          // a player's start
//   const set = await warm(device, list, { onProgress: (p) => bar(p.done / p.total) });
//   guard(device, set, { onMiss: (m) => console.warn('pipeline made during play', m.label) });
//   ... play: createRenderPipeline(desc) with a known descriptor returns the ready pipeline at once ...
//   await saveList('game', set.list());       // the misses are warmed next time
//
// Why: in Chromium a new pipeline is compiled in the GPU process. createRenderPipeline compiles on the GPU main thread,
// which also composites every tab, so every page's picture stops (50 new pipelines froze the screen for hundreds of
// ms). createRenderPipelineAsync compiles on worker threads. createShaderModule always parses on the GPU main thread, so
// warm() makes modules a few per frame. The browser's own cache (Dawn blob cache) keeps only the translated shader text
// on Metal and is 6 MB per profile, shared with every site: a cached pipeline is cheaper, not free. A pipeline that is
// already made costs nothing; that is what this module gives the game.
//
// The list holds descriptors and WGSL source only, never compiled code; it is the same format the browser's pipeline
// pack would read.

const VERSION = 1;
const meta = new WeakMap();   // GPU object -> { kind, desc (serializable), key }

// ---- keys -------------------------------------------------------------------------------------------------------
function fnv(s) {             // FNV-1a 64 as hex; enough to name WGSL sources
  let h = 0xcbf29ce484222325n;
  for (let i = 0; i < s.length; i++) { h ^= BigInt(s.charCodeAt(i)); h = (h * 0x100000001b3n) & 0xffffffffffffffffn; }
  return h.toString(16).padStart(16, '0');
}
const canon = (v) => (v === undefined ? undefined : JSON.stringify(v, (k, x) => (x && typeof x === 'object' && !Array.isArray(x) ? Object.fromEntries(Object.keys(x).sort().map((k2) => [k2, x[k2]])) : x)));

// Plain-data form of a descriptor: GPU objects become { $: kind, key }; their descriptors go into `defs`.
function plain(v, defs) {
  if (v === null || v === undefined || typeof v !== 'object') return v;
  if (Array.isArray(v)) return v.map((x) => plain(x, defs));
  const m = meta.get(v);
  if (m) { defs[m.key] = { kind: m.kind, desc: m.desc }; return { $: m.kind, key: m.key }; }
  if (typeof GPUShaderModule !== 'undefined' && (v instanceof GPUShaderModule || v instanceof GPUPipelineLayout || v instanceof GPUBindGroupLayout)) {
    throw new Error('warm.js: descriptor uses an object made before record()/warm()/guard() was installed: ' + (v.label || v.constructor.name));
  }
  const o = {};
  for (const k of Object.keys(v)) { const x = plain(v[k], defs); if (x !== undefined) o[k] = x; }
  return o;
}
const pipelineKey = (kind, p) => kind + ':' + fnv(canon(p));

// ---- wrapping the device ----------------------------------------------------------------------------------------
// Both record() and guard() need to know the descriptors behind modules and layouts; wrap once per device.
const wrapped = new WeakSet();
const madeModules = new WeakMap();   // device -> Map(module key -> module) made by warm(); reused for equal code after guard()
const guarded = new WeakSet();
function wrapFactories(device) {
  if (wrapped.has(device)) return;
  wrapped.add(device);
  const sm = device.createShaderModule.bind(device);
  device.createShaderModule = (d) => {
    // a module with the same code is immutable and can be shared: no second parse on the GPU main thread
    const had = guarded.has(device) && madeModules.get(device)?.get('module:' + fnv(d.code));
    if (had && meta.get(had)?.desc.code === d.code) return had;
    const m = sm(d);
    const desc = { code: d.code, ...(d.label ? { label: d.label } : {}) };   // compilationHints refer to layouts: dropped
    meta.set(m, { kind: 'module', desc, key: 'module:' + fnv(d.code) });
    return m;
  };
  const bgl = device.createBindGroupLayout.bind(device);
  device.createBindGroupLayout = (d) => {
    const o = bgl(d);
    const desc = plain(d, {}); delete desc.label;
    meta.set(o, { kind: 'bgl', desc, key: 'bgl:' + fnv(canon(desc)) });
    return o;
  };
  const pl = device.createPipelineLayout.bind(device);
  device.createPipelineLayout = (d) => {
    const o = pl(d);
    const defs = {}; const desc = plain({ bindGroupLayouts: d.bindGroupLayouts }, defs);
    meta.set(o, { kind: 'layout', desc: { ...desc, defs }, key: 'layout:' + fnv(canon(desc)) });
    return o;
  };
}

// Serializable entry for one pipeline descriptor. Group-equivalent bind group layouts are interchangeable in WebGPU,
// so a pipeline made from the list can stand in for the game's own one with an equal descriptor.
function entry(kind, d) {
  const defs = {};
  const p = plain(d, defs);
  const label = p.label; delete p.label;
  // nested layout defs (pipeline layout -> bgl) are flattened into defs
  for (const v of Object.values(defs)) if (v.kind === 'layout' && v.desc.defs) { Object.assign(defs, v.desc.defs); }
  return { kind, key: pipelineKey(kind, p), label, desc: p, defs };
}

// Call right after requestDevice() when warm()/guard() come later: from here on, modules and layouts the game makes
// are known by their descriptors, so guard() can match pipelines made from them.
export function install(device) { wrapFactories(device); }

// ---- record ------------------------------------------------------------------------------------------------------
export function record(device) {
  wrapFactories(device);
  const items = new Map();
  const add = (kind, d) => { try { const e = entry(kind, d); if (!items.has(e.key)) items.set(e.key, e); } catch (err) { console.warn(String(err)); } };
  const orig = {};
  for (const [name, kind] of [['createRenderPipeline', 'render'], ['createRenderPipelineAsync', 'render'], ['createComputePipeline', 'compute'], ['createComputePipelineAsync', 'compute']]) {
    orig[name] = device[name];
    device[name] = function (d) { add(kind, d); return orig[name].call(device, d); };
  }
  return {
    list: () => toList([...items.values()]),
    stop: () => { for (const k of Object.keys(orig)) device[k] = orig[k]; },
    get size() { return items.size; },
  };
}
function toList(entries) {
  const modules = {}, defs = {}, pipelines = [];
  for (const e of entries) {
    for (const [k, v] of Object.entries(e.defs)) {
      if (v.kind === 'module') modules[k] = v.desc; else { const { defs: _, ...desc } = v.desc; defs[k] = { kind: v.kind, desc }; }
    }
    pipelines.push({ kind: e.kind, key: e.key, ...(e.label ? { label: e.label } : {}), desc: e.desc });
  }
  return { format: 'ignis-pipelines', version: VERSION, modules, defs, pipelines };
}

// ---- warm --------------------------------------------------------------------------------------------------------
const nextFrame = () => new Promise((r) => (typeof requestAnimationFrame === 'function' ? requestAnimationFrame(() => r()) : setTimeout(r, 16)));
const nowMs = () => (typeof performance !== 'undefined' ? performance.now() : Date.now());

// Builds every pipeline of `list`. Shader modules: a few per frame (they parse synchronously in the GPU process);
// pipelines: the async calls, at most `concurrency` at a time (compiled on worker threads). Never throws for one bad
// entry: it is reported in set.failed. Returns a set for guard().
export async function warm(device, list, { onProgress = () => {}, concurrency = 6, frameBudgetMs = 3, signal } = {}) {
  wrapFactories(device);
  if (!list || list.format !== 'ignis-pipelines' || list.version !== VERSION) throw new Error('warm.js: not a pipeline list of version ' + VERSION);
  const objs = new Map();
  const total = Object.keys(list.modules).length + list.pipelines.length;
  let done = 0;
  const t0 = nowMs();
  const tick = (phase, label) => onProgress({ phase, done, total, label, ms: nowMs() - t0 });
  // 1. modules, spread over frames
  let frameStart = nowMs();
  for (const [key, d] of Object.entries(list.modules)) {
    if (signal?.aborted) throw new DOMException('aborted', 'AbortError');
    const m = device.createShaderModule(d);
    objs.set(key, m);
    if (!madeModules.has(device)) madeModules.set(device, new Map());
    madeModules.get(device).set(key, m);
    done++; tick('shaders', d.label);
    if (nowMs() - frameStart > frameBudgetMs) { await nextFrame(); frameStart = nowMs(); }
  }
  // 2. layouts
  const build = (v) => {
    if (v === null || typeof v !== 'object') return v;
    if (Array.isArray(v)) return v.map(build);
    if (v.$) {
      if (!objs.has(v.key)) {
        const def = list.defs[v.key];
        if (!def) throw new Error('warm.js: missing definition ' + v.key);
        objs.set(v.key, def.kind === 'bgl' ? device.createBindGroupLayout(build(def.desc)) : device.createPipelineLayout(build(def.desc)));
      }
      return objs.get(v.key);
    }
    const o = {}; for (const k of Object.keys(v)) o[k] = build(v[k]); return o;
  };
  // 3. pipelines, async, bounded
  const set = new WarmSet(list);
  const queue = list.pipelines.slice();
  const worker = async () => {
    while (queue.length) {
      if (signal?.aborted) return;
      const p = queue.shift();
      try {
        const d = build(p.desc);
        if (p.label) d.label = p.label;
        const made = await (p.kind === 'render' ? device.createRenderPipelineAsync(d) : device.createComputePipelineAsync(d));
        set.ready.set(p.key, made);
      } catch (e) { set.failed.push({ key: p.key, label: p.label, error: String(e.message || e) }); }
      done++; tick('pipelines', p.label);
    }
  };
  await Promise.all(Array.from({ length: Math.max(1, concurrency) }, worker));
  set.ms = nowMs() - t0;
  return set;
}

export class WarmSet {
  constructor(list) { this.base = list; this.ready = new Map(); this.failed = []; this.missed = new Map(); this.ms = 0; }
  // The list for next time: everything warmed plus every miss.
  list() {
    const l = toList([...this.missed.values()]);
    return { ...this.base, modules: { ...this.base.modules, ...l.modules }, defs: { ...this.base.defs, ...l.defs }, pipelines: [...this.base.pipelines, ...l.pipelines.filter((p) => !this.base.pipelines.some((q) => q.key === p.key))] };
  }
  // Pipeline for `desc` if it is ready, else null; starts an async build so a later frame has it (skip a draw, not a frame).
  get(device, kind, desc) {
    const e = entry(kind, desc);
    if (this.ready.has(e.key)) return this.ready.get(e.key);
    if (!this.missed.has(e.key)) {
      this.missed.set(e.key, e);
      (kind === 'render' ? device.createRenderPipelineAsync(desc) : device.createComputePipelineAsync(desc)).then((p) => this.ready.set(e.key, p), () => {});
    }
    return null;
  }
}

// ---- guard -------------------------------------------------------------------------------------------------------
// After warm(): a create call whose descriptor is in the set returns the made pipeline (no compile at all). Others are
// "misses": they are passed through (the sync call still compiles on the GPU main thread and freezes the picture, as
// without warm.js), reported to onMiss with a stack, and added to set.list() for the next start.
export function guard(device, set, { onMiss = () => {} } = {}) {
  wrapFactories(device);
  guarded.add(device);
  const orig = {};
  for (const [name, kind, async] of [['createRenderPipeline', 'render', false], ['createRenderPipelineAsync', 'render', true], ['createComputePipeline', 'compute', false], ['createComputePipelineAsync', 'compute', true]]) {
    orig[name] = device[name];
    device[name] = function (d) {
      let e = null;
      try { e = entry(kind, d); } catch { /* made from objects warm.js never saw: pass through */ }
      if (e && set.ready.has(e.key)) { const p = set.ready.get(e.key); return async ? Promise.resolve(p) : p; }
      if (e && !set.missed.has(e.key)) {
        set.missed.set(e.key, e);
        onMiss({ kind, key: e.key, label: d.label, sync: !async, stack: new Error().stack });
      }
      const r = orig[name].call(device, d);
      if (e) (async ? r : Promise.resolve(r)).then((p) => set.ready.set(e.key, p), () => {});
      return r;
    };
  }
  return () => { guarded.delete(device); for (const k of Object.keys(orig)) device[k] = orig[k]; };
}

// ---- a list from source, without a device ----------------------------------------------------------------------
// items: [{ kind: 'render' | 'compute', label, layout: 'auto' | { bindGroupLayouts: [bindGroupLayoutDescriptor, ...] },
//           vertex / fragment / compute: { code, entryPoint, constants, ... } (code instead of module), ...rest }]
// Gives the same keys as the descriptors the game will pass, so guard() finds them.
export function fromSource(items) {
  const modules = {}, defs = {}, pipelines = [];
  const mod = (code) => { const key = 'module:' + fnv(code); modules[key] = { code }; return { $: 'module', key }; };
  const bgl = (d) => { const desc = JSON.parse(JSON.stringify(d)); delete desc.label; const key = 'bgl:' + fnv(canon(desc)); defs[key] = { kind: 'bgl', desc }; return { $: 'bgl', key }; };
  const layout = (l) => { if (l === 'auto') return 'auto'; const desc = { bindGroupLayouts: l.bindGroupLayouts.map(bgl) }; const key = 'layout:' + fnv(canon(desc)); defs[key] = { kind: 'layout', desc }; return { $: 'layout', key }; };
  for (const it of items) {
    const { kind, label, layout: l, ...rest } = it;
    const p = { layout: layout(l) };
    for (const [k, v] of Object.entries(rest)) p[k] = v && typeof v === 'object' && 'code' in v ? (({ code, ...o }) => ({ module: mod(code), ...o }))(v) : JSON.parse(JSON.stringify(v));
    pipelines.push({ kind, key: pipelineKey(kind, p), ...(label ? { label } : {}), desc: p });
  }
  return { format: 'ignis-pipelines', version: VERSION, modules, defs, pipelines };
}

// ---- keeping the list between starts (origin-private file system, falls back to localStorage) -------------------
export async function saveList(name, list) {
  const text = JSON.stringify(list);
  try { const dir = await navigator.storage.getDirectory(); const f = await dir.getFileHandle(`pipelines-${name}.json`, { create: true }); const w = await f.createWritable(); await w.write(text); await w.close(); return; } catch {}
  try { localStorage.setItem('pipelines-' + name, text); } catch {}
}
export async function loadList(name) {
  try { const dir = await navigator.storage.getDirectory(); const f = await (await dir.getFileHandle(`pipelines-${name}.json`)).getFile(); return JSON.parse(await f.text()); } catch {}
  try { const t = localStorage.getItem('pipelines-' + name); return t ? JSON.parse(t) : null; } catch { return null; }
}
