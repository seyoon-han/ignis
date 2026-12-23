// Added by `ignis run` only; a package does not have it. It tells the terminal what the page says and
// what went wrong, and loads the page again after a change.
(() => {
  const text = (p) => {
    if (p instanceof Error) return p.stack || `${p.name}: ${p.message}`;
    if (typeof p !== 'object' || p === null) return String(p);
    try { return JSON.stringify(p); } catch { return String(p); }
  };
  const say = (kind, ...parts) => navigator.sendBeacon('/.ignis/log', `${kind}\n${parts.map(text).join(' ').slice(0, 4000)}`);
  for (const kind of ['log', 'info', 'warn', 'error']) {
    const was = console[kind].bind(console);
    console[kind] = (...parts) => { was(...parts); say(kind, ...parts); };
  }
  addEventListener('error', (e) => {
    if (e.target && e.target !== window) say('error', `could not load ${e.target.src || e.target.href}`);
    else say('error', e.error ?? `${e.message} (${e.filename}:${e.lineno})`);
  }, true);
  addEventListener('unhandledrejection', (e) => say('error', e.reason));
  addEventListener('securitypolicyviolation', (e) => say('refused',
    `${e.violatedDirective}: ${e.blockedURI || 'code in the page'} (${e.sourceFile || location.pathname}:${e.lineNumber}). A sealed game refuses this too.`));
  // Graphics errors and a lost device are otherwise only in the developer tools.
  const request = globalThis.GPUAdapter?.prototype.requestDevice;
  if (request) GPUAdapter.prototype.requestDevice = async function (...args) {
    const device = await request.apply(this, args);
    device.addEventListener('uncapturederror', (e) => say('graphics', e.error.message));
    device.lost.then((l) => l.reason !== 'destroyed' && say('graphics', `device lost: ${l.message}`));
    return device;
  };
  if (globalThis.Worker) globalThis.Worker = class extends Worker {
    constructor(url, options) {
      super(url, options);
      this.addEventListener('error', (e) => say('error', `worker ${url}: ${e.message || 'did not load'}`));
    }
  };
  new EventSource('/.ignis/events').onmessage = () => location.reload();
})();
