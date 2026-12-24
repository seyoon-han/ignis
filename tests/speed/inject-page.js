// The same measuring as inject.js for a page that knows nothing of it (three.js example). Put in before the page's own scripts, the same for every browser.
// Size: the page is told a window of w x h points with one pixel each. Time: performance.now() goes on by 1/60 s with every picture, so that every browser draws the same pictures.
// At most three pictures on their way to the graphics card. Time of the card: from the first to the last command of a picture, by two time stamps.
(() => {
  const q = new URLSearchParams(location.search), id = q.get('id'), mode = q.get('hx') ?? 'bench', N = +(q.get('n') ?? 759), W = +q.get('w'), H = +q.get('h'), at = +(q.get('at') ?? 0); if (!id) return;
  const real = performance.now.bind(performance), t0 = real(), post = (kind, body, more = '') => fetch(`/result?id=${id}&kind=${kind}${more}`, { method: 'POST', body }), log = [], say = (k, a) => { if (log.length < 40) log.push(k + ' ' + a.map(x => x instanceof Error ? x.stack || x.message : String(x)).join(' ').slice(0, 600)); };
  for (const k of ['error', 'warn']) { const f = console[k].bind(console); console[k] = (...a) => { say(k, a); f(...a); }; } addEventListener('error', e => say('page', [e.message])); addEventListener('unhandledrejection', e => say('promise', [e.reason]));
  for (const [k, v] of [['innerWidth', W], ['innerHeight', H], ['devicePixelRatio', 1]]) Object.defineProperty(window, k, { get: () => v, set() {}, configurable: true });
  let seen = 0, base = 0, flying = 0, dev = null, over = false, first = 0, drew = false, inTurn = false; const times = [], gpu = [];
  performance.now = () => seen ? base + seen * 1000 / 60 : real(); Date.now = (o => () => seen ? Math.round(performance.timeOrigin + performance.now()) : o())(Date.now.bind(Date));
  // time stamps
  let slots = [], cur = null, inner = false; const mark = (s, i) => { const e = dev.createCommandEncoder(), p = e.beginComputePass({ timestampWrites: { querySet: s.q, [i ? 'endOfPassWriteIndex' : 'beginningOfPassWriteIndex']: i } }); p.end(); if (i) { e.resolveQuerySet(s.q, 0, 2, s.r, 0); e.copyBufferToBuffer(s.r, 0, s.b, 0, 16); } inner = true; dev.queue.submit([e.finish()]); inner = false; };
  const ask = GPUAdapter.prototype.requestDevice; GPUAdapter.prototype.requestDevice = async function (d = {}) { const f = new Set(d.requiredFeatures ?? []); if (this.features.has('timestamp-query')) f.add('timestamp-query'); dev = await ask.call(this, { ...d, requiredFeatures: [...f] }); window.__adapter = { vendor: this.info?.vendor, architecture: this.info?.architecture, description: this.info?.description };
    if (dev.features.has('timestamp-query')) slots = Array.from({ length: 8 }, () => ({ q: dev.createQuerySet({ type: 'timestamp', count: 2 }), r: dev.createBuffer({ size: 16, usage: 0x200 | 4 }), b: dev.createBuffer({ size: 16, usage: 1 | 8 }), free: true })); return dev; };
  const send = GPUQueue.prototype.submit; GPUQueue.prototype.submit = function (l) { if (inTurn && !inner && dev && this === dev.queue) { if (!drew) { drew = true; cur = slots.find(s => s.free) ?? null; if (cur) { cur.free = false; mark(cur, 0); } } } return send.call(this, l); };
  const ch = new MessageChannel(); let due = []; ch.port1.onmessage = () => turn(); const native = window.requestAnimationFrame.bind(window); let frozen = false;
  const done = async more => { if (over) return; over = true; await post('done', JSON.stringify({ ua: navigator.userAgent, isolated: crossOriginIsolated, loaded: first - t0, log, adapter: window.__adapter, size: (c => c && [c.width, c.height])(document.querySelector('canvas')), ...more })); };
  const turn = () => {
    if (over || frozen) return; if (flying > 2) { wait = true; return; }
    const l = due; due = []; drew = false; cur = null; const t = seen ? performance.now() : real(); inTurn = true; try { for (const f of l) f(t); } finally { inTurn = false; }
    if (!drew) return;
    if (cur) { const s = cur; mark(s, 1); s.b.mapAsync(1).then(() => { const x = new BigInt64Array(s.b.getMappedRange()); gpu.push(Number(x[1] - x[0]) / 1e6); s.b.unmap(); s.free = true; }); } else gpu.push(null);
    seen++; if (seen === 1) { first = real(); base = first; } times.push(real()); flying++; dev.queue.onSubmittedWorkDone().then(() => { flying--; if (wait) { wait = false; ch.port2.postMessage(0); } });
    if (mode === 'seq' && seen === at) { frozen = true; document.querySelector('canvas').toBlob(async b => { await post('png', b, `&n=${at}`); done({}); }, 'image/png'); return; }
    if (mode === 'bench' && seen === N + 1) { frozen = true; dev.queue.onSubmittedWorkDone().then(async () => { const end = real(); await new Promise(r => setTimeout(r, 200)); done({ n: N, total: end - times[0], times: times.map(t => +(t - times[0]).toFixed(3)), gpu, cpu: [0] }); }); }
  };
  let wait = false; window.requestAnimationFrame = cb => { due.push(cb); if (due.length === 1) ch.port2.postMessage(0); return due.length; };
  setTimeout(() => done({ late: true, seen }), +(q.get('limit') ?? 80) * 1000); post('hello', '{}').catch(() => {});
})();
