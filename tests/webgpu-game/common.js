// Shared by the pages and by run-node.mjs. Plain script: also works with importScripts().
// A page calls runPage(name, fn). The result is one object:
//   { page, status: 'pass' | 'fail' | 'skip', reason?, passed, failed: [names], checks: [{ name, ok, got }], ms }
// It goes to document.title as JSON (without `checks`), to window.result, and in full to parent and opener with
// postMessage. With ?post in the URL it is also sent to /result, like the pages in tests/game-tier.
'use strict';
const RAY_QUERY = 'chromium-experimental-ray-query', UPSCALE = 'temporal-upscale', DENOISE = 'temporal-denoise';
class Skip extends Error {}

class Report {
  constructor(page) { this.page = page; this.checks = []; this.start = performance.now(); }
  check(name, ok, got) { this.checks.push({ name, ok: !!ok, got: got === undefined ? null : got }); return !!ok; }
  finish(error) {
    const failed = this.checks.filter((c) => !c.ok).map((c) => c.name);
    const r = { page: this.page, status: 'pass', passed: this.checks.length - failed.length, failed, checks: this.checks, ms: Math.round(performance.now() - this.start) };
    if (error instanceof Skip) { r.status = 'skip'; r.reason = error.message; } else if (error) { r.reason = String(error.stack || error).slice(0, 500); }
    if (failed.length || (error && r.status !== 'skip')) r.status = 'fail'; // a skip never hides a failure
    if (!failed.length && !this.checks.length && !error) { r.status = 'fail'; r.reason = 'no checks ran'; }
    return r;
  }
}

async function runTest(page, fn, limit = 60000) {
  const report = new Report(page); let timer;
  const late = new Promise((_, no) => { timer = setTimeout(() => no(new Error(`no result after ${limit} ms`)), limit); });
  try { await Promise.race([fn(report), late]); return report.finish(); } catch (e) { return report.finish(e); } finally { clearTimeout(timer); }
}

async function runPage(page, fn) {
  const r = await runTest(page, fn), { checks, ...short } = r;
  window.result = r; document.title = JSON.stringify(short); document.body.innerText = JSON.stringify(r, null, 1);
  for (const w of [window.parent, window.opener]) if (w && w !== window) w.postMessage(r, '*');
  if (new URLSearchParams(location.search).has('post')) await fetch('/result', { method: 'POST', body: JSON.stringify({ label: page, ...r }) });
}

// `gpu` is navigator.gpu in a page. Skips the test when a feature is missing.
async function openDevice(gpu, features = []) {
  if (!gpu) throw new Skip('no WebGPU');
  const adapter = await gpu.requestAdapter({ powerPreference: 'high-performance' });
  if (!adapter) throw new Skip('no adapter');
  for (const f of features) if (!adapter.features.has(f)) throw new Skip(`adapter without ${f}`);
  const device = await adapter.requestDevice({ requiredFeatures: features });
  device.problems = []; device.addEventListener?.('uncapturederror', (e) => device.problems.push(e.error.message.slice(0, 300)));
  device.lost.then((i) => device.gone = `${i.reason}: ${i.message}`.slice(0, 300));
  return device;
}

async function readBuffer(device, source, size) {
  const out = device.createBuffer({ size, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
  const e = device.createCommandEncoder(); e.copyBufferToBuffer(source, 0, out, 0, size); device.queue.submit([e.finish()]);
  await out.mapAsync(GPUMapMode.READ); const data = out.getMappedRange().slice(0); out.destroy(); return data;
}

function bufferWith(device, data, usage) {
  const b = device.createBuffer({ size: data.byteLength, usage: usage | GPUBufferUsage.COPY_DST }); device.queue.writeBuffer(b, 0, data); return b;
}
