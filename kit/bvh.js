// BVH2 (binned SAH) -> 8-wide compressed BVH (Ylitie, Karras, Laine 2017; 80-byte nodes, at most 3 triangles per leaf child).
// buildCWBVH(tri: Float32Array, 9 floats per triangle) -> { nodes: Uint32Array (20 u32 per node), order: Uint32Array, bounds, stats }
// `order[i]` is the source triangle stored at position i. Used by the cook step (node) and by the page.
const PMAX = 3, CPRIM = 0.3, CNODE = 1.0;
export function buildCWBVH(tri) {
  const n = tri.length / 9, F = Float32Array; const mn = new F(n * 3), mx = new F(n * 3), ce = new F(n * 3), ids = new Uint32Array(n);
  for (let i = 0; i < n; i++) { ids[i] = i; for (let k = 0; k < 3; k++) { const a = tri[i * 9 + k], b = tri[i * 9 + 3 + k], c = tri[i * 9 + 6 + k]; const lo = Math.min(a, b, c), hi = Math.max(a, b, c); mn[i * 3 + k] = lo; mx[i * 3 + k] = hi; ce[i * 3 + k] = (lo + hi) * 0.5; } }
  // --- BVH2, one triangle per leaf. node: box in B (6 floats), L[left or first], C[count or 0 for inner]; right = left + 1
  const cap = 2 * n, B = new F(cap * 6), L = new Uint32Array(cap), C = new Uint32Array(cap); let used = 1; const NB = 24;
  const setBox = (node, s, e) => { let a = 1e30, b = 1e30, c = 1e30, d = -1e30, f = -1e30, g = -1e30; for (let i = s; i < e; i++) { const t = ids[i] * 3; if (mn[t] < a) a = mn[t]; if (mn[t + 1] < b) b = mn[t + 1]; if (mn[t + 2] < c) c = mn[t + 2]; if (mx[t] > d) d = mx[t]; if (mx[t + 1] > f) f = mx[t + 1]; if (mx[t + 2] > g) g = mx[t + 2]; } const o = node * 6; B[o] = a; B[o + 1] = b; B[o + 2] = c; B[o + 3] = d; B[o + 4] = f; B[o + 5] = g; };
  const cnt = new Uint32Array(NB), bb = new F(NB * 6), rA = new F(NB), rN = new Uint32Array(NB); const stack = [[0, 0, n]]; setBox(0, 0, n);
  while (stack.length) {
    const [node, s, e] = stack.pop(); const m = e - s; if (m === 1) { L[node] = s; C[node] = 1; continue; }
    const lo = [1e30, 1e30, 1e30], hi = [-1e30, -1e30, -1e30]; for (let i = s; i < e; i++) for (let k = 0; k < 3; k++) { const v = ce[ids[i] * 3 + k]; if (v < lo[k]) lo[k] = v; if (v > hi[k]) hi[k] = v; }
    let best = 1e30, bax = -1, bpos = 0;
    for (let k = 0; k < 3; k++) { const w = hi[k] - lo[k]; if (w < 1e-9) continue; const sc = NB * 0.99999 / w; cnt.fill(0); for (let i = 0; i < NB; i++) { const o = i * 6; bb[o] = bb[o + 1] = bb[o + 2] = 1e30; bb[o + 3] = bb[o + 4] = bb[o + 5] = -1e30; }
      for (let i = s; i < e; i++) { const t = ids[i] * 3, b = ((ce[t + k] - lo[k]) * sc) | 0, o = b * 6; cnt[b]++; if (mn[t] < bb[o]) bb[o] = mn[t]; if (mn[t + 1] < bb[o + 1]) bb[o + 1] = mn[t + 1]; if (mn[t + 2] < bb[o + 2]) bb[o + 2] = mn[t + 2]; if (mx[t] > bb[o + 3]) bb[o + 3] = mx[t]; if (mx[t + 1] > bb[o + 4]) bb[o + 4] = mx[t + 1]; if (mx[t + 2] > bb[o + 5]) bb[o + 5] = mx[t + 2]; }
      let a = 1e30, b = 1e30, c = 1e30, d = -1e30, f = -1e30, g = -1e30, N = 0; const grow = (o) => { if (bb[o] < a) a = bb[o]; if (bb[o + 1] < b) b = bb[o + 1]; if (bb[o + 2] < c) c = bb[o + 2]; if (bb[o + 3] > d) d = bb[o + 3]; if (bb[o + 4] > f) f = bb[o + 4]; if (bb[o + 5] > g) g = bb[o + 5]; }; const area = () => { const x = d - a, y = f - b, z = g - c; return x * y + y * z + z * x; };
      for (let i = NB - 1; i > 0; i--) { N += cnt[i]; if (cnt[i]) grow(i * 6); rN[i] = N; rA[i] = N ? area() : 0; }
      a = b = c = 1e30; d = f = g = -1e30; N = 0;
      for (let i = 0; i < NB - 1; i++) { N += cnt[i]; if (cnt[i]) grow(i * 6); if (!N || !rN[i + 1]) continue; const cost = area() * N + rA[i + 1] * rN[i + 1]; if (cost < best) { best = cost; bax = k; bpos = lo[k] + (i + 1) / sc; } } }
    let mid = s; if (bax >= 0) { const lok = lo[bax], sc = NB * 0.99999 / (hi[bax] - lok), cut = Math.round((bpos - lok) * sc); let j = e - 1; while (mid <= j) { if ((((ce[ids[mid] * 3 + bax] - lok) * sc) | 0) < cut) mid++; else { const t = ids[mid]; ids[mid] = ids[j]; ids[j] = t; j--; } } }
    if (mid === s || mid === e) mid = (s + e) >> 1;
    const l = used; used += 2; L[node] = l; C[node] = 0; setBox(l, s, mid); setBox(l + 1, mid, e); stack.push([l + 1, mid, e], [l, s, mid]);
  }
  // --- subtree triangle counts + first triangle; children always have larger indices than their parent
  const num = new Uint32Array(used), first = new Uint32Array(used), area = new F(used);
  for (let i = used - 1; i >= 0; i--) { const o = i * 6, x = B[o + 3] - B[o], y = B[o + 4] - B[o + 1], z = B[o + 5] - B[o + 2]; area[i] = x * y + y * z + z * x; if (C[i]) { num[i] = 1; first[i] = L[i]; } else { num[i] = num[L[i]] + num[L[i] + 1]; first[i] = first[L[i]]; } }
  // --- optimal collapse: cost[i][j] = cheapest forest of at most j+1 roots for subtree i
  const cost = new F(used * 7), dec = new Uint8Array(used * 8); // dec[j] = split k for distribute(j+1 roots), 0 = use fewer roots; dec[0]: 1 = leaf, 2 = inner; dec[7] = split for the 8-wide node
  for (let i = used - 1; i >= 0; i--) { const o = i * 7, d = i * 8; const leaf = num[i] <= PMAX ? area[i] * num[i] * CPRIM : 1e30;
    if (C[i]) { for (let j = 0; j < 7; j++) cost[o + j] = leaf; dec[d] = 1; continue; }
    const l = L[i] * 7, r = (L[i] + 1) * 7; const dist = (j) => { let b = 1e30, bk = 1; for (let k = 1; k < j; k++) { if (k > 7 || j - k > 7) continue; const c = cost[l + k - 1] + cost[r + j - k - 1]; if (c < b) { b = c; bk = k; } } return [b, bk]; };
    const [c8, k8] = dist(8); const inner = c8 + area[i] * CNODE; dec[d + 7] = k8; if (leaf <= inner) { cost[o] = leaf; dec[d] = 1; } else { cost[o] = inner; dec[d] = 2; }
    for (let j = 2; j <= 7; j++) { const [c, k] = dist(j); if (c < cost[o + j - 2]) { cost[o + j - 1] = c; dec[d + j - 1] = k; } else { cost[o + j - 1] = cost[o + j - 2]; dec[d + j - 1] = 0; } } }
  const roots = (i, j, out) => { // forest of at most j roots
    while (j > 1 && dec[i * 8 + j - 1] === 0) j--; if (j === 1) { out.push(i); return; } const k = dec[i * 8 + j - 1]; roots(L[i], k, out); roots(L[i] + 1, j - k, out); };
  const kids = (i) => { const out = [], k = dec[i * 8 + 7]; if (C[i] || dec[i * 8] === 1) return [i]; roots(L[i], k, out); roots(L[i] + 1, 8 - k, out); return out; };
  // --- emit
  let nodes = new Uint32Array(Math.max(64, n) * 20), nn = 1; const order = new Uint32Array(n); let no = 0; const q = [[0, 0]]; const f32 = new Float32Array(1), u32 = new Uint32Array(f32.buffer); const bits = (v) => { f32[0] = v; return u32[0]; };
  let depth = 0, leafTris = 0, children = 0;
  for (let h = 0; h < q.length; h++) {
    const [src, dst] = q[h]; const ch = kids(src); const o = src * 6, p = [B[o], B[o + 1], B[o + 2]]; const ext = [B[o + 3] - p[0], B[o + 4] - p[1], B[o + 5] - p[2]];
    const ex = ext.map((x) => Math.max(-100, Math.ceil(Math.log2(Math.max(x, 1e-20) / 255)))), sc = ex.map((x) => 2 ** x); for (let k = 0; k < 3; k++) while (sc[k] * 255 < ext[k] * 1.0000002) { ex[k]++; sc[k] *= 2; }
    // slot assignment: greedy on cost = dot(child centroid - node centroid, slot direction)
    const c0 = [0, 1, 2].map((k) => (B[o + k] + B[o + 3 + k]) * 0.5); const slot = new Array(8).fill(-1), done = new Array(ch.length).fill(false); const cst = ch.map((c) => { const u = c * 6, v = [0, 1, 2].map((k) => (B[u + k] + B[u + 3 + k]) * 0.5 - c0[k]); return Array.from({ length: 8 }, (_, s) => v[0] * (s & 4 ? -1 : 1) + v[1] * (s & 2 ? -1 : 1) + v[2] * (s & 1 ? -1 : 1)); });
    for (let r = 0; r < ch.length; r++) { let b = 1e30, bc = 0, bs = 0; for (let c = 0; c < ch.length; c++) if (!done[c]) for (let s = 0; s < 8; s++) if (slot[s] < 0 && cst[c][s] < b) { b = cst[c][s]; bc = c; bs = s; } done[bc] = true; slot[bs] = ch[bc]; }
    let imask = 0, triBase = no, off = 0; const childBase = nn; const bytes = new Uint8Array(80), dv = new DataView(bytes.buffer);
    for (let s = 0; s < 8; s++) { const c = slot[s]; if (c < 0) continue; children++; const u = c * 6;
      for (let k = 0; k < 3; k++) { bytes[32 + k * 8 + s] = Math.max(0, Math.min(255, Math.floor((B[u + k] - p[k]) / sc[k]))); bytes[56 + k * 8 + s] = Math.max(0, Math.min(255, Math.ceil((B[u + 3 + k] - p[k]) / sc[k]))); }
      if (C[c] || dec[c * 8] === 1) { const N = num[c]; for (let t = 0; t < N; t++) order[no++] = ids[first[c] + t]; bytes[24 + s] = ((N === 1 ? 1 : N === 2 ? 3 : 7) << 5) | off; off += N; leafTris += N; }
      else { imask |= 1 << s; bytes[24 + s] = 0x20 | (24 + s); q.push([c, nn++]); } }
    dv.setFloat32(0, p[0], true); dv.setFloat32(4, p[1], true); dv.setFloat32(8, p[2], true); bytes[12] = ex[0] & 255; bytes[13] = ex[1] & 255; bytes[14] = ex[2] & 255; bytes[15] = imask; dv.setUint32(16, childBase, true); dv.setUint32(20, triBase, true);
    if ((nn + 8) * 20 > nodes.length) { const g = new Uint32Array(nodes.length * 2); g.set(nodes); nodes = g; } nodes.set(new Uint32Array(bytes.buffer), dst * 20);
  }
  if (leafTris !== n) throw new Error(`cwbvh: ${leafTris} of ${n} triangles emitted`);
  return { nodes: nodes.slice(0, nn * 20), order, bounds: Array.from(B.subarray(0, 6)), stats: { tris: n, bvh2: used, nodes: nn, childrenPerNode: +(children / nn).toFixed(2), sah: +(cost[0] / area[0]).toFixed(1) } };
}
