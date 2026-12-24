// Put into the page before the game starts, the same for every browser. hx=bench: time for a fixed row of pictures. hx=seq: stops at given pictures and sends them. hx=still: a fixed frame of the film.
(() => {
  const q = new URLSearchParams(location.search), mode = q.get('hx'), id = q.get('id'); if (!mode) return; if (q.get('math') === 'fast' && window.GPUDevice) { const make = GPUDevice.prototype.createShaderModule; GPUDevice.prototype.createShaderModule = function (d) { return make.call(this, { ...d, strictMath: false }); }; }
  // own=1: the game draws into a usual texture instead of the canvas: nothing is handed to the browser.
  if (q.get('own') && window.GPUCanvasContext) { const P = GPUCanvasContext.prototype, conf = P.configure, cfg = new WeakMap(), tex = new WeakMap(); P.configure = function (c) { cfg.set(this, c); return conf.call(this, c); };
    P.getCurrentTexture = function () { const c = cfg.get(this), w = this.canvas.width, h = this.canvas.height; let t = tex.get(this); if (!t || t.width !== w || t.height !== h) { t = c.device.createTexture({ size: [w, h], format: c.format, usage: (c.usage ?? 16) | 16, viewFormats: c.viewFormats ?? [] }); tex.set(this, t); } return t; }; }
  // tl=1: keeps begin and end of every pass of the last pictures, in ms from the first begin.
  const tl = []; if (q.get('tl') && window.GPUBuffer) { const get = GPUBuffer.prototype.getMappedRange; GPUBuffer.prototype.getMappedRange = function (...a) { const r = get.apply(this, a), t = window.__R?.timer; if (t && this.size === t.max * 16 && a[1] && (this.usage & 1)) { const x = new BigInt64Array(r); let lo = x[0]; for (const v of x) if (v < lo) lo = v; tl.push([[...t.names], Array.from(x, v => Number(v - lo) / 1e6)]); if (tl.length > 120) tl.shift(); } return r; }; }
  // When the game orders pipelines (in the background, or at once) and when it gets them, ms on the clock of the page.
  const pipes = [], atOnce = []; if (window.GPUDevice) { const P = GPUDevice.prototype; for (const k of ['createRenderPipelineAsync', 'createComputePipelineAsync']) { const f = P[k]; P[k] = function (d) { const e = [performance.now(), 0]; pipes.push(e); const p = f.call(this, d); p.then(() => { e[1] = performance.now(); }, () => { e[1] = -1; }); return p; }; } for (const k of ['createRenderPipeline', 'createComputePipeline']) { const f = P[k]; P[k] = function (d) { atOnce.push(performance.now()); return f.call(this, d); }; } }
  const log = [], say = (k, a) => { if (log.length < 40) log.push(k + ' ' + a.map(x => x instanceof Error ? x.stack || x.message : String(x)).join(' ').slice(0, 600)); };
  for (const k of ['error', 'warn']) { const f = console[k].bind(console); console[k] = (...a) => { say(k, a); f(...a); }; }
  addEventListener('error', e => say('page', [e.message, e.filename + ':' + e.lineno])); addEventListener('unhandledrejection', e => say('promise', [e.reason]));
  const t0 = performance.now(), post = (kind, body, more = '') => fetch(`/result?id=${id}&kind=${kind}${more}`, { method: 'POST', body });
  const native = window.requestAnimationFrame.bind(window), loop = q.get('loop') === '1', ch = new MessageChannel(), due = []; ch.port1.onmessage = () => { const f = due.shift(); f && f(performance.now()); };
  const later = loop ? f => { due.push(f); ch.port2.postMessage(0); return 1; } : native; let frozen = false, held = [], seen = 0; const times = [];
  const info = () => ({ ua: navigator.userAgent, isolated: crossOriginIsolated, dpr: devicePixelRatio, inner: [innerWidth, innerHeight], loaded: loadedAt - t0, pipes: pipes.map(e => e.map(x => +x.toFixed(1))), atOnce: atOnce.map(x => +x.toFixed(1)), first: times[0], log, fail: window.__fail ?? null, stats: window.__stats ?? null, missing: window.__app?.scene?.missing ?? null, features: [...(window.__app?.gpu?.adapter.features ?? [])], upscaler: typeof GPUUpscaler !== 'undefined', ...(tl.length ? { tl } : {}) });
  let loadedAt = 0, over = false; const N = +(q.get('n') ?? 900), from = +(q.get('from') ?? 120), at = (q.get('at') ?? '').split(',').filter(Boolean).map(Number);
  const done = async more => { if (over) return; over = true; await post('done', JSON.stringify({ ...info(), ...more })); };
  const picture = async n => {
    const c = document.getElementById('view'), png = new Promise(r => { try { c.toBlob(b => r(b), 'image/png'); } catch (e) { say('toBlob', [e]); r(null); } }), R = window.__R, b = await png; if (b) await post('png', b, `&n=${n}`);
    for (const [k, t] of [['world', R.t.world], ['frame', R.hdr]]) { const x = await R.read(t); await post(k, x.data, `&n=${n}&w=${x.w}&h=${x.h}`); }
  };
  const after = () => {
    const A = window.__app; if (over || frozen || !A || !(A.pictures > seen)) return; seen = A.pictures; if (seen === 1) loadedAt = performance.now(); if (seen === 1 && q.get('hide')) document.getElementById('view').style.visibility = 'hidden';
    if (q.get('grab') && seen === from + (N >> 1)) post('grab', '1').catch(() => {});
    if (mode === 'bench') { if (q.get('trace')) { if (seen === from - 40) post('trace', '1'); if (seen === from + 420) post('trace', '0'); } if (seen >= from) times.push(performance.now()); if (q.get('marks')) performance.mark('pic' + seen); if (seen === from + N) { frozen = true; A.gpu.queue.onSubmittedWorkDone().then(() => { const end = performance.now(), f = window.__frames, cut = a => a.slice(a.length - N); return done({ n: N, total: end - times[0], times: times.map(t => +(t - times[0]).toFixed(3)), cpu: cut(f.cpu), gpu: cut(f.gpu), place: [f.place[f.place.length - N], f.place.at(-1)] }); }).catch(e => { say('bench', [e]); done({}); }); } }
    else if (at.includes(seen)) { frozen = true; const last = seen === Math.max(...at); picture(seen).catch(e => say('picture', [e])).then(() => { if (last) return done({ place: A.game?.car?.s }); frozen = false; const h = held; held = []; h.forEach(f => window.requestAnimationFrame(f)); }); }
  };
  // The game skips refreshes of fast displays: here every refresh is a picture, at most three on their way.
  const steady = () => { const P = window.__app?.pace; if (P && !P.__steady) { P.__steady = true; P.refresh = (now, flying = 0) => flying <= 2; } };
  window.requestAnimationFrame = cb => later(t => { steady(); if (frozen) { held.push(cb); return; } cb(t); after(); });
  setInterval(() => { if (window.__fail) done({}); }, 500); setTimeout(() => done({ late: true, seen }), +(q.get('limit') ?? 100) * 1000);
  post('hello', JSON.stringify({ ua: navigator.userAgent, gpu: !!navigator.gpu })).catch(() => {});
})();
