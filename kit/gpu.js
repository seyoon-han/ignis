// Device setup, shader loading, GPU timers, read-back. Feature-detects everything; ray-query, temporal-upscale and temporal-denoise exist only in our own browser.
import { KitError, fmtBytes } from './errors.js';
export const RQ = 'chromium-experimental-ray-query', UPSCALE = 'temporal-upscale', DENOISE = 'temporal-denoise';
const OPT = ['timestamp-query', 'texture-compression-bc', 'float32-filterable', 'shader-f16', 'subgroups', 'indirect-first-instance', 'primitive-index', 'chromium-experimental-multi-draw-indirect', 'multi-draw-indirect', 'rg11b10ufloat-renderable', 'bgra8unorm-storage', 'texture-compression-astc' /* KTX2 files with ASTC blocks */, RQ, UPSCALE, DENOISE];
const LIMS = ['maxBufferSize', 'maxStorageBufferBindingSize', 'maxStorageBuffersPerShaderStage', 'maxStorageTexturesPerShaderStage', 'maxSampledTexturesPerShaderStage', 'maxTextureArrayLayers', 'maxComputeInvocationsPerWorkgroup', 'maxComputeWorkgroupStorageSize', 'maxTextureDimension2D', 'maxTextureDimension3D', 'maxUniformBufferBindingSize', 'maxColorAttachmentBytesPerSample'];
// opts.adapter: use this adapter (tests); opts.off: feature names to leave out even if present
export async function initGPU({ adapter = null, off = [], power = 'high-performance', onLost } = {}) {
  if (!navigator.gpu) throw new KitError('no-webgpu', 'This browser has no WebGPU', 'use Chrome, Edge or Safari from the last year; on Linux start Chrome with --enable-unsafe-webgpu');
  for (let i = 0; i < 4 && !adapter; i++) { if (i) await new Promise((r) => setTimeout(r, 500)); adapter = await navigator.gpu.requestAdapter({ powerPreference: power }); }
  if (!adapter) throw new KitError('no-adapter', 'WebGPU is there but gives no graphics card', 'update the graphics driver, or turn on "hardware acceleration" in the browser settings');
  const features = OPT.filter((f) => adapter.features.has(f) && !off.includes(f)), requiredLimits = {}; for (const k of LIMS) if (adapter.limits[k] !== undefined) requiredLimits[k] = adapter.limits[k];
  const device = await adapter.requestDevice({ requiredFeatures: features, requiredLimits }); const errors = [], i = adapter.info || {};
  const gpu = { adapter, device, errors, features: new Set(features), limits: adapter.limits, hw: features.includes(RQ), upscale: features.includes(UPSCALE), denoise: features.includes(DENOISE), mem: { total: 0, by: {} }, lost: null, info: { vendor: i.vendor, architecture: i.architecture, device: i.device, description: i.description, ua: navigator.userAgent } };
  device.addEventListener('uncapturederror', (e) => { if (errors.length < 50) errors.push(e.error.message); console.error(e.error.message); });
  device.lost.then((x) => { gpu.lost = x; errors.push('device lost: ' + x.message); onLost?.(x); }); return gpu;
}
// allocation with a running total per label, for kit.stats.memory
const TB = { rgba32uint: 16, rgba32float: 16, rgba16float: 8, rgba8unorm: 4, 'rgba8unorm-srgb': 4, bgra8unorm: 4, r32float: 4, r32uint: 4, rg16float: 4, rg32float: 8, depth32float: 4, rgba8snorm: 4, 'bc7-rgba-unorm-srgb': 1, 'bc5-rg-unorm': 1, r16float: 2, rg8unorm: 2, r8unorm: 1, rgb10a2unorm: 4 };
export const texBytes = (t) => { const b = TB[t.format] ?? 4; let n = 0; for (let l = 0; l < t.mipLevelCount; l++) n += Math.max(1, t.width >> l) * Math.max(1, t.height >> l) * (t.dimension === '3d' ? Math.max(1, t.depthOrArrayLayers >> l) : t.depthOrArrayLayers) * b; return n; };
export function buf(gpu, size, usage, label = 'buf', tag = label) { const b = gpu.device.createBuffer({ size: Math.max(16, Math.ceil(size / 4) * 4), usage, label }); count(gpu, b, b.size, tag); return b; }
export function tex(gpu, desc, tag = desc.label || 'tex') { const t = gpu.device.createTexture(desc); count(gpu, t, texBytes(t), tag); return t; }
const count = (gpu, o, n, tag) => { gpu.mem.total += n; gpu.mem.by[tag] = (gpu.mem.by[tag] || 0) + n; const d = o.destroy.bind(o); let done = false; o.destroy = () => { if (!done) { done = true; gpu.mem.total -= n; gpu.mem.by[tag] -= n; } d(); }; };
const src = new Map(); const base = new URL('./wgsl/', import.meta.url);
const load = (f) => { if (!src.has(f)) src.set(f, fetch(new URL(f, base)).then((r) => { if (!r.ok) throw new KitError('file-missing', `shader file ${f} not found (${r.status})`, 'serve the whole kit/ folder, including kit/wgsl'); return r.text(); })); return src.get(f); };
// asks for shader files before they are needed (while the browser looks for the graphics card)
export const preload = (files) => { for (const f of files) load(f + '.wgsl').catch(() => {}); };
const parsing = new WeakMap(); // shaders the browser has not read yet
export function shader(gpu, files, head) { const s = parsing.get(gpu) || new Set(), p = readShader(gpu, files, head), end = () => s.delete(p); parsing.set(gpu, s.add(p)); p.then(end, end); return p; }
// until every shader asked for so far is read and its pipelines are asked for
export async function shadersRead(gpu) { const s = parsing.get(gpu); while (s?.size) await Promise.allSettled([...s]); }
async function readShader(gpu, files, head = '') {
  const parts = await Promise.all(files.map(load)), code = head + parts.join('\n'), m = gpu.device.createShaderModule({ code, label: files.at(-1) }), inf = await m.getCompilationInfo(), e = inf.messages.filter((x) => x.type === 'error');
  if (e.length) { const lines = code.split('\n'); throw new KitError('shader', files.at(-1) + ': ' + e.slice(0, 4).map((x) => `${x.message} @ ${(lines[x.lineNum - 1] || '').slice(Math.max(0, x.linePos - 60), x.linePos + 80)}`).join(' || '), 'a shader did not compile on this device; please report it with the adapter info in kit.info'); } return m;
}
export const pipeline = (gpu, module, entryPoint = 'main', layouts = null, constants = undefined) => gpu.device.createComputePipelineAsync({ label: `${module.label} ${entryPoint}`, layout: layouts ? gpu.device.createPipelineLayout({ bindGroupLayouts: layouts }) : 'auto', compute: { module, entryPoint, ...(constants ? { constants } : {}) } });
// One begin/end pair per named pass, counted from the end of the pass before where the two overlap (a render pass begins its corner stage early on tile based cards); results arrive a few frames later. `res` keeps every sample per name.
export class Timer {
  constructor(gpu, max = 96) { this.gpu = gpu; this.on = gpu.features.has('timestamp-query'); this.max = max; this.res = {}; this.free = []; this.last = {}; this.keep = 4000; this.names = []; if (this.on) { this.qs = gpu.device.createQuerySet({ type: 'timestamp', count: max * 2 }); this.buf = gpu.device.createBuffer({ size: max * 16, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }); } }
  begin() { this.names = []; }
  tw(name) { if (!this.on || this.names.length >= this.max) return undefined; const i = this.names.length; this.names.push(name); return { querySet: this.qs, beginningOfPassWriteIndex: i * 2, endOfPassWriteIndex: i * 2 + 1 }; }
  // Encoder operations such as native upscaling happen between passes.
  around(enc, name, record) {
    const timing = this.tw(name);
    if (!timing) return record();
    enc.beginComputePass({ timestampWrites: { querySet: this.qs, beginningOfPassWriteIndex: timing.beginningOfPassWriteIndex } }).end();
    const result = record();
    enc.beginComputePass({ timestampWrites: { querySet: this.qs, endOfPassWriteIndex: timing.endOfPassWriteIndex } }).end();
    return result;
  }
  // call after the last pass is recorded; the returned function reads the result after submit
  resolve(enc) { if (!this.on || !this.names.length || this.busy >= 3) return null; const n = this.names.length, rb = this.free.pop() || this.gpu.device.createBuffer({ size: this.max * 16, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }); enc.resolveQuerySet(this.qs, 0, n * 2, this.buf, 0); enc.copyBufferToBuffer(this.buf, 0, rb, 0, n * 16); const names = [...this.names]; this.busy = (this.busy || 0) + 1;
    return async () => { try { await rb.mapAsync(GPUMapMode.READ); } catch { this.busy--; return; } const t = new BigUint64Array(rb.getMappedRange(0, n * 16).slice(0)); rb.unmap(); this.free.push(rb); this.busy--; const sum = {}; let past = t[0]; names.forEach((nm, i) => { const b = t[i * 2] > past ? t[i * 2] : past, v = Number(t[i * 2 + 1] - b) / 1e6; if (t[i * 2 + 1] > past) past = t[i * 2 + 1]; if (v >= 0 && v < 1e4) sum[nm] = (sum[nm] || 0) + v; }); let tot = Number(t[n * 2 - 1] - t[0]) / 1e6; if (!(tot >= 0 && tot < 1e4)) tot = Object.values(sum).reduce((a, b) => a + b, 0); sum['gpu total'] = tot; this.last = sum; { let pe = 0; const st = {}; names.forEach((nm, i) => { const b = Number(t[i * 2] - t[0]) / 1e6, e = Number(t[i * 2 + 1] - t[0]) / 1e6; if (!(b >= 0 && e >= b && e < 1e4)) return; const x = (st[nm] ||= [0, 0]); x[0] += Math.max(0, e - pe); x[1] += Math.max(0, b - pe); pe = Math.max(pe, e); }); for (const [k, v] of Object.entries(st)) { const a = ((this.stp ||= {})[k] ||= []); a.push(v); if (a.length > this.keep) a.shift(); } } /* on Apple's cards a render pass starts its clock while the pass before still runs, so the times of passes overlap. step = from the end of everything before to the end of this pass; before = time nothing listed ran (the browser's upscaler) */ for (const [k, v] of Object.entries(sum)) { const a = (this.res[k] ||= []); a.push(v); if (a.length > this.keep) a.shift(); } }; }
  steps() { const o = {}, med = (v) => +[...v].sort((a, b) => a - b)[v.length >> 1].toFixed(3); for (const [k, v] of Object.entries(this.stp || {})) o[k] = [med(v.map((x) => x[0])), med(v.map((x) => x[1]))]; return o; }
  summary() { const o = {}; for (const [k, v] of Object.entries(this.res)) { const s = [...v].sort((a, b) => a - b), q = (p) => +s[Math.min(s.length - 1, Math.floor(p * s.length))].toFixed(3); o[k] = { median: q(0.5), p95: q(0.95), min: q(0), n: s.length }; } return o; }
}
const BPP = { r8unorm: 1, rgba32uint: 16, rgba32float: 16, rgba16float: 8, rgba8unorm: 4, bgra8unorm: 4, r32float: 4, rg16float: 4, r32uint: 4 };
export async function readTexture(gpu, tex) { const d = gpu.device, b = BPP[tex.format], w = tex.width, h = tex.height, bpr = Math.ceil(w * b / 256) * 256; const rb = d.createBuffer({ size: bpr * h, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ }); const e = d.createCommandEncoder(); e.copyTextureToBuffer({ texture: tex }, { buffer: rb, bytesPerRow: bpr }, [w, h]); d.queue.submit([e.finish()]); await rb.mapAsync(GPUMapMode.READ); const s = new Uint8Array(rb.getMappedRange()), o = new Uint8Array(w * h * b); for (let y = 0; y < h; y++) o.set(s.subarray(y * bpr, y * bpr + w * b), y * w * b); rb.destroy(); return o; }
export async function readBuffer(gpu, b, size, offset = 0) { const d = gpu.device, rb = d.createBuffer({ size, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ }), e = d.createCommandEncoder(); e.copyBufferToBuffer(b, offset, rb, 0, size); d.queue.submit([e.finish()]); await rb.mapAsync(GPUMapMode.READ); const o = rb.getMappedRange().slice(0); rb.destroy(); return o; }
export { fmtBytes };
