function () {
  const boxes = [...this.getClientRects()].filter(r => r.width > 0 && r.height > 0), W = innerWidth, H = innerHeight;
  for (const r of boxes) {
    const l = Math.max(0, r.left), t = Math.max(0, r.top), R = Math.min(W, r.right), B = Math.min(H, r.bottom);
    if (R - l < 1 || B - t < 1) continue;
    const x = (l + R) / 2, y = (t + B) / 2;
    let hit = document.elementFromPoint(x, y);
    while (hit?.shadowRoot) { const h = hit.shadowRoot.elementFromPoint(x, y); if (!h || h === hit) break; hit = h; }
    const inside = (a, b) => { for (let n = b; n; n = n.parentNode ?? n.host) if (n === a) return true; return false; };
    const label = hit?.closest?.('label');
    return { x, y, hit: !!hit && (inside(this, hit) || (inside(hit, this) && !/^I?FRAME$/.test(hit.tagName)) || label?.control === this) };
  }
  return {};
}
