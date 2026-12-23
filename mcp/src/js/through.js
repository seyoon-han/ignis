function (x, y) {
  const r = this.getBoundingClientRect(), s = getComputedStyle(this);
  const X = r.left + this.clientLeft + parseFloat(s.paddingLeft) + x, Y = r.top + this.clientTop + parseFloat(s.paddingTop) + y;
  let hit = document.elementFromPoint(X, Y);
  while (hit?.shadowRoot) { const h = hit.shadowRoot.elementFromPoint(X, Y); if (!h || h === hit) break; hit = h; }
  return { x: X, y: Y, hit: hit === this };
}
