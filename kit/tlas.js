// Software top level: a BVH2 over the instance boxes, rebuilt on the CPU when instances move (median split on the widest axis; thousands of instances take about a millisecond).
// 8 floats per node: lo.xyz, u32 (left child, or instance of a leaf), hi.xyz, u32 (1 = leaf). The children of an inner node are consecutive.
export function buildTlas(box, ids) { // box: Float32Array 6 per slot (lo, hi); ids: live slots
  const n = ids.length; if (!n) return { nodes: new Float32Array(8), count: 0 }; const cap = 2 * n, buf = new ArrayBuffer(cap * 32), f = new Float32Array(buf), u = new Uint32Array(buf), order = Uint32Array.from(ids), cen = new Float32Array(box.length / 2 * 3);
  for (const i of ids) for (let k = 0; k < 3; k++) cen[i * 3 + k] = 0.5 * (box[i * 6 + k] + box[i * 6 + 3 + k]);
  let used = 1; const stack = [[0, 0, n]]; const setBox = (node, s, e) => { let a = 1e30, b = 1e30, c = 1e30, d = -1e30, g = -1e30, h = -1e30; for (let i = s; i < e; i++) { const t = order[i] * 6; if (box[t] < a) a = box[t]; if (box[t + 1] < b) b = box[t + 1]; if (box[t + 2] < c) c = box[t + 2]; if (box[t + 3] > d) d = box[t + 3]; if (box[t + 4] > g) g = box[t + 4]; if (box[t + 5] > h) h = box[t + 5]; } const o = node * 8; f[o] = a; f[o + 1] = b; f[o + 2] = c; f[o + 4] = d; f[o + 5] = g; f[o + 6] = h; };
  setBox(0, 0, n);
  while (stack.length) { const [node, s, e] = stack.pop(), o = node * 8; if (e - s === 1) { u[o + 3] = order[s]; u[o + 7] = 1; continue; }
    const lo = [1e30, 1e30, 1e30], hi = [-1e30, -1e30, -1e30]; for (let i = s; i < e; i++) for (let k = 0; k < 3; k++) { const v = cen[order[i] * 3 + k]; if (v < lo[k]) lo[k] = v; if (v > hi[k]) hi[k] = v; }
    let ax = 0; if (hi[1] - lo[1] > hi[ax] - lo[ax]) ax = 1; if (hi[2] - lo[2] > hi[ax] - lo[ax]) ax = 2; order.subarray(s, e).sort((a, b) => cen[a * 3 + ax] - cen[b * 3 + ax]); const mid = (s + e) >> 1;
    const l = used; used += 2; u[o + 3] = l; u[o + 7] = 0; setBox(l, s, mid); setBox(l + 1, mid, e); stack.push([l + 1, mid, e], [l, s, mid]); }
  return { nodes: f.subarray(0, used * 8), count: used };
}
