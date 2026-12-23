// Drives a Chromium browser over its debugging pipe. No packages needed.
import { spawn } from 'node:child_process';

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export class Browser {
  #next = 1; #open = new Map(); #text = '';

  static async start(exe, profile, extra = []) {
    const b = new Browser(), win = process.platform === 'win32';
    b.process = spawn(exe, [`--user-data-dir=${profile}`, '--remote-debugging-pipe', '--no-first-run', '--no-default-browser-check',
      ...(win ? ['--do-not-de-elevate'] : ['--use-mock-keychain']), '--disable-gpu', '--enable-features=IsolatedWebApps,IsolatedWebAppDevMode', ...extra, 'about:blank'],
    { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });
    b.ended = new Promise((done) => b.process.on('exit', done));
    b.ended.then((code) => { for (const { fail } of b.#open.values()) fail(Error(`the browser ended with ${code}`)); });
    b.process.stdio[3].on('error', () => {});
    b.process.stdio[4].on('data', (d) => b.#read(d));
    await b.send('Browser.getVersion');
    return b;
  }

  #read(data) {
    const parts = (this.#text + data).split('\0');
    this.#text = parts.pop();
    for (const { id, result, error } of parts.map((p) => JSON.parse(p))) {
      const call = this.#open.get(id);
      this.#open.delete(id);
      if (call) error ? call.fail(Error(error.message)) : call.done(result);
    }
  }

  send(method, params = {}, sessionId) {
    const id = this.#next++;
    this.process.stdio[3].write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
    return new Promise((done, fail) => this.#open.set(id, { done, fail }));
  }

  async attach(targetId) {
    const { sessionId } = await this.send('Target.attachToTarget', { targetId, flatten: true });
    return new Page(this, sessionId, targetId);
  }

  async page(url) { return this.attach((await this.send('Target.createTarget', { url })).targetId); }

  /// A clean end, so that everything the pages saved is on disk.
  async stop() {
    const t = performance.now(); let forced = '';
    this.send('Browser.close').catch(() => {});
    await Promise.race([this.ended, sleep(10_000).then(() => { forced = ', by force'; this.process.kill('SIGKILL'); })]);
    if (process.env.SAY_STOP || forced) console.log(`      browser closed after ${Math.round(performance.now() - t)} ms${forced}`);
  }
}

export class Page {
  constructor(browser, session, target) { Object.assign(this, { browser, session, target }); }

  /// Runs an expression in the page and waits for its promise.
  async run(expression) {
    const { result, exceptionDetails: e } = await this.browser.send('Runtime.evaluate',
      { expression, awaitPromise: true, returnByValue: true, userGesture: true }, this.session);
    if (e) throw Error(e.exception?.description ?? e.exception?.value ?? e.text);
    return result.value;
  }

  /// Tries until the expression gives something true, across page changes.
  async until(expression, what, limit = 45_000) {
    const t0 = Date.now(), log = [];
    for (; Date.now() - t0 < limit; await sleep(200)) {
      // A question asked while the page changes may never be answered.
      const t = Date.now(), v = await Promise.race([this.run(expression).catch((e) => ({ failed: e.message })), sleep(3000).then(() => ({ failed: 'no answer in 3 s' }))]);
      if (v && !v.failed) { if (Date.now() - t0 > 3000) console.log(`      (${what ?? expression}: after ${Date.now() - t0} ms; ${[...new Set(log)].join(', ')})`); return v; }
      log.push(v?.failed ?? 'nothing yet');
    }
    throw Error(`${what ?? expression}: not after ${limit / 1000} s (${[...new Set(log)].join(', ')}); the page shows ${await this.run('location.href + " " + document.body?.innerText').catch((e) => e.message)}`);
  }
}
