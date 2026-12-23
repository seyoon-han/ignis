// Stand-ins for two things DevTools cannot do: pointer lock without window focus, and a gamepad.
// Installed only when game_input needs them. Mouse events stay the browser's own (trusted); only the lock is ours.
key => {
  const G = globalThis; if (G[key]) return G[key].state();
  let el = null, skip = false, pad = null, seen = 0, last = [0, 0], waiting = []; const fire = (t, n) => t.dispatchEvent(new Event(n, { bubbles: true }));
  const set = (n, v) => { Object.defineProperty(G[key], n, { value: v }); };
  Object.defineProperty(G, key, { value: {}, enumerable: false });
  Element.prototype.requestPointerLock = function () { if (!this.isConnected) return Promise.reject(new DOMException('The element is not in a document.', 'WrongDocumentError')); el = this; return new Promise(ok => setTimeout(() => { fire(this.ownerDocument, 'pointerlockchange'); ok(); }, 0)); };
  Document.prototype.exitPointerLock = function () { if (el) { el = null; setTimeout(() => fire(this, 'pointerlockchange'), 0); } };
  Object.defineProperty(Document.prototype, 'pointerLockElement', { configurable: true, enumerable: true, get() { return el?.isConnected && el.ownerDocument === this ? el : null; } });
  for (const t of ['pointermove', 'pointerrawupdate', 'mousemove', 'mouseover', 'mouseout', 'mouseenter', 'mouseleave', 'pointerover', 'pointerout', 'pointerenter', 'pointerleave']) addEventListener(t, e => {
    if (/move$/.test(t)) { last = [e.screenX, e.screenY]; if (t === 'mousemove' || !seen) seen++; setTimeout(() => { waiting = waiting.filter(f => !f()); }, 0); }
    if (skip) e.stopImmediatePropagation();
  }, true);
  // Resolves when the page has got the mouse event that fits, or after a moment without it; gives the last place on the screen.
  const until = fits => new Promise(ok => { const f = () => fits() && (clearTimeout(t), ok(last), true), t = setTimeout(() => ok(last), 200); if (!f()) waiting.push(f); });
  const real = Navigator.prototype.getGamepads;
  Navigator.prototype.getGamepads = function () { const l = [...real.call(this)]; if (pad) l[pad.index] = pad; return l; };
  const tell = n => { const e = new Event(n); Object.defineProperty(e, 'gamepad', { value: pad }); G.dispatchEvent(e); };
  set('state', () => ({ locked: !!el?.isConnected }));
  set('skip', v => { skip = v; return seen; });
  set('next', n => until(() => seen > n));
  set('at', (x, y) => until(() => Math.abs(last[0] - x) < 1 && Math.abs(last[1] - y) < 1));
  set('pad', (axes, buttons) => {
    const fresh = !pad, b = Array.from({ length: 17 }, (_, i) => ({ pressed: (buttons[i] ?? 0) > 0.1, touched: (buttons[i] ?? 0) > 0, value: buttons[i] ?? 0 })), a = [0, 1, 2, 3].map(i => axes[i] ?? 0);
    const index = pad?.index ?? 0; pad = Object.create(typeof Gamepad === 'undefined' ? null : Gamepad.prototype); for (const [k, v] of Object.entries({ id: 'Ignis test gamepad (STANDARD GAMEPAD)', index, connected: true, mapping: 'standard', axes: a, buttons: b, timestamp: performance.now(), vibrationActuator: null })) Object.defineProperty(pad, k, { value: v, enumerable: true });
    if (fresh) tell('gamepadconnected');
  });
  set('unplug', () => { if (pad) { const p = pad; Object.defineProperty(pad, 'connected', { value: false }); tell('gamepaddisconnected'); pad = null; } });
  return G[key].state();
}
