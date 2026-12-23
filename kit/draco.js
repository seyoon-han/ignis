// Decoder for KHR_draco_mesh_compression (Draco bitstream 2.2, triangle meshes, sequential and edgebreaker). Plain JavaScript, works in a worker.
// decodeDraco(bytes: Uint8Array, { maxFaces, maxValues }?) -> { numPoints, index: Uint32Array, attributes: Map(unique id -> { data, n, count, type, kind, normalized }) }
// `data` holds one value per point (seams already split), `type` is the glTF component type (5126 = float), `kind` is POSITION, NORMAL, COLOR, TEXCOORD or GENERIC. Bad data throws an Error; the two limits bound memory and time.
const bad = (m) => new Error(`draco: ${m}`), f = Math.fround, KIND = ['POSITION', 'NORMAL', 'COLOR', 'TEXCOORD', 'GENERIC'], BIG = 2 ** 53;
const TYPES = { 1: [5120, Int8Array], 2: [5121, Uint8Array], 3: [5122, Int16Array], 4: [5123, Uint16Array], 5: [5124, Int32Array], 6: [5125, Uint32Array], 9: [5126, Float32Array], 11: [5121, Uint8Array] };
const nx = (c) => (c % 3 === 2 ? c - 2 : c + 1), pv = (c) => (c % 3 === 0 ? c + 2 : c - 1); // next and previous corner of a triangle; corner c belongs to face c / 3
export function decodeDraco(bytes, { maxFaces = 1 << 24, maxValues = 1 << 27 } = {}) {
  const r = new Reader(bytes); if (bytes.length < 11 || String.fromCharCode(...bytes.subarray(0, 5)) !== 'DRACO') throw bad('not a Draco file');
  r.o = 5; const major = r.u8(), minor = r.u8(), kind = r.u8(), method = r.u8(), flags = r.u8() | (r.u8() << 8); if (major !== 2 || minor !== 2) throw bad(`bitstream ${major}.${minor} is not read, only 2.2`); if (kind !== 1) throw bad('not a triangle mesh'); if (method > 1) throw bad('unknown encoding method');
  if (flags & 0x8000) skipMetadata(r); const nb = bytes.length, S = { r, maxFaces: Math.min(maxFaces, 65536 + nb * 512), left: Math.min(maxValues, (1 << 20) + nb * 4096), /* the densest real file seen, a flat grid, holds 70 faces per byte */ spend(n) { if (!((this.left -= n) >= 0)) throw bad('the mesh is larger than the limit'); } };
  const mesh = method ? edgebreaker(S) : sequential(S); return attributes(S, mesh);
}
// --- bytes and bits
class Reader {
  constructor(b) { this.b = b; this.o = 0; this.bit = 0; }
  need(n) { if (!(n <= this.b.length - this.o)) throw bad('data is cut'); }
  u8() { if (this.o >= this.b.length) throw bad('data is cut'); return this.b[this.o++]; }
  i8() { return (this.u8() << 24) >> 24; }
  i32() { this.need(4); const b = this.b, o = this.o; this.o += 4; return b[o] | (b[o + 1] << 8) | (b[o + 2] << 16) | (b[o + 3] << 24); }
  f32() { F1[0] = this.i32(); return F2[0]; }
  v32() { let v = 0, m = 1; for (let i = 0; i < 5; i++, m *= 128) { const x = this.u8(); v += (x & 127) * m; if (x < 128) { if (v > 0xffffffff) break; return v; } } throw bad('bad number'); }
  take(n) { this.need(n); const s = this.b.subarray(this.o, this.o + n); this.o += n; return s; }
}
const F1 = new Int32Array(1), F2 = new Float32Array(F1.buffer);
class Bits { // least significant bit first
  constructor(b) { this.b = b; this.p = 0; this.end = b.length * 8; }
  get(n) { let v = 0, s = 0, p = this.p; if (p + n > this.end) throw bad('data is cut'); const b = this.b; while (s < n) { const k = p & 7, t = Math.min(8 - k, n - s); v |= ((b[p >> 3] >> k) & ((1 << t) - 1)) << s; s += t; p += t; } this.p = p; return v >>> 0; }
}
class RBits { // rANS coded single bits, all with the same probability
  constructor(r) { this.p0 = r.u8(); const b = this.b = r.take(r.v32()), n = b.length; if (!n) throw bad('empty bit stream'); const x = b[n - 1] >> 6; if (x > 2 || n < x + 1) throw bad('bad bit stream'); let s = b[n - 1] & 63; for (let i = 1; i <= x; i++) s = s * 256 + b[n - 1 - i]; this.o = n - 1 - x; this.s = s + 4096; }
  get() { let s = this.s; if (s < 4096 && this.o > 0) s = s * 256 + this.b[--this.o]; const p = 256 - this.p0, q = (s >>> 8) * p, m = s & 255; if (m < p) { this.s = q + m; return 1; } this.s = s - q - p; return 0; }
}
function skipMetadata(r) { // names and values are not used
  const one = (depth) => { if (depth > 200) throw bad('metadata is nested too deeply'); for (let n = r.v32(); n > 0; n--) { r.take(r.u8()); r.take(r.v32()); } for (let n = r.v32(); n > 0; n--) { r.take(r.u8()); one(depth + 1); } };
  for (let n = r.v32(); n > 0; n--) { r.v32(); one(0); } one(0);
}
// --- entropy coded symbols: rANS over a table of probabilities, either the values themselves (raw) or their bit lengths with the bits stored apart (tagged)
let LUT = new Uint32Array(4096);
function ransTable(r, bits) {
  const prec = Math.min(20, Math.max(12, (3 * bits) >> 1)), size = 1 << prec, n = r.v32(); if (n / 64 > r.b.length - r.o) throw bad('bad symbol table'); if (n > 1 << 22) throw bad('symbol table is too large'); const prob = new Uint32Array(n), cum = new Uint32Array(n); if (LUT.length < size) LUT = new Uint32Array(size); const lut = LUT; let sum = 0;
  for (let i = 0; i < n; i++) { const x = r.u8(), t = x & 3; if (t === 3) { const k = x >> 2; if (i + k >= n) throw bad('bad symbol table'); cum.fill(sum, i, i + k + 1); i += k; continue; } let p = x >> 2; for (let j = 0; j < t; j++) p |= r.u8() << (8 * j + 6); cum[i] = sum; prob[i] = p; if (sum + p > size) throw bad('bad symbol table'); lut.fill(i, sum, sum + p); sum += p; }
  if (n && sum !== size) throw bad('bad symbol table'); return { prec, prob, cum, lut, n };
}
function symbols(r, count, nc, out) { // count values in groups of nc -> out
  if (!count) return out; const scheme = r.u8(); if (scheme > 1) throw bad('unknown symbol scheme'); let bits = 5; if (scheme === 1) { bits = r.u8(); if (bits < 1 || bits > 18) throw bad('bad symbol size'); }
  const { prec, prob, cum, lut, n } = ransTable(r, bits); if (!n) throw bad('empty symbol table'); const b = r.take(r.v32()), L = 4 << prec, mask = (1 << prec) - 1; let o = b.length; if (!o) throw bad('empty symbol stream');
  const x = b[o - 1] >> 6; if (o < x + 1) throw bad('bad symbol stream'); let s = b[o - 1] & 63; for (let i = 1; i <= x; i++) s = s * 256 + b[o - 1 - i]; o -= x + 1; s += L; if (s >= L * 256) throw bad('bad symbol stream');
  if (scheme === 1) { for (let i = 0; i < count; i++) { while (s < L && o > 0) s = s * 256 + b[--o]; const m = s & mask, y = lut[m]; s = (s >>> prec) * prob[y] + m - cum[y]; out[i] = y; } return out; }
  const B = new Bits(r.b.subarray(r.o)); for (let i = 0; i < count; i += nc) { while (s < L && o > 0) s = s * 256 + b[--o]; const m = s & mask, y = lut[m]; s = (s >>> prec) * prob[y] + m - cum[y]; if (y > 32) throw bad('bad symbol size'); if (y) for (let k = 0; k < nc; k++) out[i + k] = B.get(y); else for (let k = 0; k < nc; k++) out[i + k] = 0; }
  r.o += (B.p + 7) >> 3; return out;
}
// --- connectivity, sequential: plain or entropy coded point numbers
function sequential(S) {
  const { r } = S, nf = r.v32(), np = r.v32(), method = r.u8(), n = nf * 3; if (nf > S.maxFaces || np > S.maxFaces * 3) throw bad('the mesh is larger than the limit'); if (method > 1) throw bad('unknown index method'); let index;
  if (method === 0) { S.spend(n); index = symbols(r, n, 1, new Uint32Array(n)); let last = 0; for (let i = 0; i < n; i++) { const v = index[i]; last += v & 1 ? -(v >>> 1) : v >>> 1; if (last < 0 || last >= np) throw bad('index out of range'); index[i] = last; } }
  else { const w = np < 256 ? 1 : np < 65536 ? 2 : np < 1 << 21 ? 0 : 4; r.need(n * (w || 1)); index = new Uint32Array(n); const b = r.b; let o = r.o; if (w === 1) for (let i = 0; i < n; i++) index[i] = b[o++]; else if (w === 2) for (let i = 0; i < n; i++, o += 2) index[i] = b[o] | (b[o + 1] << 8); else if (w === 4) for (let i = 0; i < n; i++, o += 4) index[i] = b[o] | (b[o + 1] << 8) | (b[o + 2] << 16) | (b[o + 3] << 24); else { for (let i = 0; i < n; i++) index[i] = r.v32(); o = r.o; }
    r.o = o; for (let i = 0; i < n; i++) if (index[i] >= np) throw bad('index out of range'); }
  return { nf, np, index, tables: null };
}
// --- connectivity, edgebreaker. Corner table T: opp = opposite corner or -1, c2v = vertex of a corner, lmc = left-most corner of a vertex, nv = vertices
const swR = (T, c) => { const o = T.opp[pv(c)]; return o < 0 ? -1 : pv(o); }, swL = (T, c) => { const o = T.opp[nx(c)]; return o < 0 ? -1 : nx(o); };
const C = 0, SPLIT = 1, LEFT = 2, RIGHT = 3, END = 4;
function edgebreaker(S) {
  const { r } = S, mode = r.u8(); if (mode !== 0 && mode !== 2) throw bad(mode === 1 ? 'predictive edgebreaker is not part of bitstream 2.2' : 'unknown edgebreaker mode');
  const nve = r.v32(), nf = r.v32(), na = r.u8(), ns = r.v32(), nsp = r.v32(); if (nf > S.maxFaces) throw bad('the mesh is larger than the limit'); if (nf < ns || nf > ns + Math.floor(ns / 3) || nsp > ns || nve > nf * 3) throw bad('counts do not fit together');
  // split events: the symbol where a loop was left open and the symbol that closes it
  const ne = r.v32(); if (ne > nf || ne * 2 > r.b.length - r.o) throw bad('too many split events'); const eSrc = new Int32Array(ne), eSplit = new Int32Array(ne); let eEdge = null, last = 0, el = ne;
  for (let i = 0; i < ne; i++) { last += r.v32(); if (last > ns) throw bad('bad split event'); const d = r.v32(); if (d > last) throw bad('bad split event'); eSrc[i] = last; eSplit[i] = last - d; } if (ne) eEdge = r.take((ne + 7) >> 3);
  // symbols: 1 or 3 bits each, or six lists chosen by the valence of the active vertex
  let sym = null, start, ctx = null, cnt = null; const seams = [];
  if (mode === 0) { sym = r.take(r.v32()); if (ns > sym.length * 8) throw bad('data is cut'); } start = new RBits(r); for (let i = 0; i < na; i++) seams.push(new RBits(r));
  if (mode === 2) { ctx = []; cnt = new Int32Array(6); let sum = 1; for (let i = 0; i < 6; i++) { const n = r.v32(); if (n > nf) throw bad('too many symbols'); sum += n; S.spend(n); cnt[i] = n; ctx.push(symbols(r, n, 1, new Uint8Array(n))); } if (ns > sum) throw bad('data is cut'); }
  const nc = nf * 3, vm = nve + nsp; S.spend(nc * 2 + vm); const opp = new Int32Array(nc).fill(-1), c2v = new Int32Array(nc).fill(-1), lmc = new Int32Array(vm).fill(-1), hole = new Uint8Array(vm).fill(1), T = { opp, c2v, lmc, nv: 0 }, val = mode === 2 ? new Int32Array(vm) : null;
  const stack = new Int32Array(ns + ne + 1), splits = new Map(), dead = []; let sp = 0, face = 0, nv = 0, bit = 0, active = -1, steps = nc * 64 + 1e7; const link = (a, b) => { opp[a] = b; opp[b] = a; }, open = (c) => { if (c < 0 || opp[c] !== -1) throw bad('bad connectivity'); return c; };
  const left = (v) => { const c = lmc[v]; if (!(c >= 0)) throw bad('bad connectivity'); return c; }, room = (n) => { if (nv + n > vm) throw bad('too many vertices'); }, nbit = ns && sym ? sym.length * 8 : 0;
  for (let id = 0; id < ns; id++) { const c = 3 * face++; let s;
    if (sym) { if (bit >= nbit) throw bad('data is cut'); if (!((sym[bit >> 3] >> (bit & 7)) & 1)) { s = C; bit++; } else { if (bit + 3 > nbit) throw bad('data is cut'); const k = bit + 1, a = (sym[k >> 3] >> (k & 7)) & 1, b = (sym[(k + 1) >> 3] >> ((k + 1) & 7)) & 1; s = 1 + (a | (b << 1)); bit += 3; } }
    else if (active < 0) s = END; else { const k = --cnt[active]; if (k < 0) throw bad('data is cut'); s = ctx[active][k]; if (s > 4) throw bad('unknown symbol'); }
    if (s === END) { room(3); for (let k = 0; k < 3; k++) { c2v[c + k] = nv; lmc[nv++] = c + k; } stack[sp++] = c; }
    else { if (!sp) throw bad('bad connectivity'); let a = stack[sp - 1];
      if (s === C) { const x = c2v[nx(a)], b = nx(left(x)); if (a === b) throw bad('bad connectivity'); open(a); open(b); const p = c2v[pv(a)], n = c2v[nx(b)]; if (x === p || x === n) throw bad('bad connectivity'); link(a, c + 1); link(b, c + 2); c2v[c] = x; c2v[c + 1] = n; c2v[c + 2] = p; lmc[p] = c + 2; hole[x] = 0; }
      else if (s === LEFT || s === RIGHT) { open(a); room(1); const R = s === RIGHT, o = R ? c + 2 : c + 1, cl = R ? c + 1 : c, cr = R ? c : c + 2, v = c2v[pv(a)]; link(o, a); c2v[o] = nv; lmc[nv++] = o; c2v[cr] = v; lmc[v] = cr; c2v[cl] = c2v[nx(a)]; }
      else { const b = a; sp--; const t = splits.get(id); if (t !== undefined) stack[sp++] = t; if (!sp) throw bad('bad connectivity'); a = stack[sp - 1]; if (a === b) throw bad('bad connectivity'); open(a); open(b); link(a, c + 2); link(b, c + 1);
        const p = c2v[pv(a)], w = c2v[pv(b)]; c2v[c] = p; c2v[c + 1] = c2v[nx(a)]; c2v[c + 2] = w; lmc[w] = c + 2; let n = nx(b); const v = c2v[n], n0 = n; if (val) val[p] += val[v]; lmc[p] = lmc[v];
        while (n >= 0) { c2v[n] = p; n = swL(T, n); if (n === n0 || --steps < 0) throw bad('bad connectivity'); } lmc[v] = -1; if (!na) dead.push(v); }
      stack[sp - 1] = c; }
    if (val) { const u = c2v[c + 1], w = c2v[c + 2]; let x = 1, y = 1, z = 1; if (s === C || s === SPLIT) x = 0; else if (s === RIGHT) z = 2; else if (s === LEFT) y = 2; else x = y = z = 2; val[c2v[c]] += x; val[u] += y; val[w] += z; const q = val[u]; active = (q < 2 ? 2 : q > 7 ? 7 : q) - 2; }
    if (s > SPLIT) { const e = ns - id - 1; while (el > 0) { if (eSrc[el - 1] > e) throw bad('bad split event'); if (eSrc[el - 1] !== e) break; el--; splits.set(ns - eSplit[el] - 1, (eEdge[el >> 3] >> (el & 7)) & 1 ? nx(c) : pv(c)); } } }
  while (sp) { const a = stack[--sp]; if (!start.get()) continue; if (face >= nf) throw bad('too many faces'); const n = c2v[nx(a)], b = nx(left(n)), x = c2v[nx(b)], d = nx(left(x)); if (a === b || a === d || b === d) throw bad('bad connectivity'); open(a); open(b); open(d);
    const p = c2v[nx(d)], c = 3 * face++; link(c, a); link(c + 1, b); link(c + 2, d); c2v[c] = x; c2v[c + 1] = p; c2v[c + 2] = n; hole[x] = hole[p] = hole[n] = 0; }
  if (face !== nf) throw bad('faces are missing');
  for (const v of dead) { let u = nv - 1; while (u >= 0 && lmc[u] < 0) u = --nv - 1; if (u < v) continue; const c0 = lmc[u]; let c = c0, back = false; // vertices emptied by a merge are filled from the end
    while (c >= 0) { if (c2v[c] !== u || --steps < 0) throw bad('bad connectivity'); c2v[c] = v; if (back) c = swR(T, c); else { const l = swL(T, c); if (l < 0) { back = true; c = swR(T, c0); } else c = l === c0 ? -1 : l; } } lmc[v] = c0; lmc[u] = -1; hole[v] = hole[u]; hole[u] = 0; nv--; }
  T.nv = nv; const tables = [];
  if (na) { S.spend(na * nc * 2); const cuts = seams.map(() => []); // which edges are seams, per attribute
    for (let c = 0, F = 0; F < nf; F++, c += 3) for (let k = 0; k < 3; k++) { const o = opp[c + k]; if (o < 0) for (let i = 0; i < na; i++) cuts[i].push(c + k); else if (o >= c) for (let i = 0; i < na; i++) if (seams[i].get()) cuts[i].push(c + k); }
    for (let i = 0; i < na; i++) tables.push(cutTable(T, cuts[i])); }
  return points(T, tables, hole, nf);
}
// the corner table of one attribute: the same faces, opened along its seams
function cutTable(T, cuts) {
  const nc = T.opp.length, opp = T.opp.slice(), c2v = new Int32Array(nc).fill(-1), onV = new Uint8Array(T.nv), lmc = []; for (const c of cuts) { const o = T.opp[c]; onV[T.c2v[nx(c)]] = onV[T.c2v[pv(c)]] = 1; opp[c] = -1; if (o >= 0) { opp[o] = -1; onV[T.c2v[nx(o)]] = onV[T.c2v[pv(o)]] = 1; } }
  const A = { opp, c2v, lmc: null, nv: 0, onV };
  for (let v = 0; v < T.nv; v++) { const c = T.lmc[v]; if (c < 0) continue; let c0 = c; if (onV[v]) for (let l = swL(A, c); l >= 0; l = swL(A, l)) { if (l === c) throw bad('bad seams'); c0 = l; }
    let id = lmc.length; c2v[c0] = id; lmc.push(c0); for (let a = swR(T, c0); a >= 0 && a !== c0; a = swR(T, a)) { if (opp[nx(a)] < 0) { id = lmc.length; lmc.push(a); } c2v[a] = id; } }
  A.lmc = Int32Array.from(lmc); A.nv = lmc.length; return A;
}
// point numbers: a vertex becomes one point per run of corners between seams
function points(T, tables, hole, nf) {
  if (!tables.length) return { nf, np: T.nv, index: Uint32Array.from(T.c2v), tables, T }; const na = tables.length, nc = nf * 3, index = new Uint32Array(nc); let np = 0;
  for (let v = 0; v < T.nv; v++) { const c = T.lmc[v]; if (c < 0) continue; let c0 = c;
    if (!hole[v]) seek: for (let i = 0; i < na; i++) { const A = tables[i]; if (!A.onV[v]) continue; const id = A.c2v[c]; for (let a = swR(T, c); a !== c; a = swR(T, a)) { if (a < 0) throw bad('bad connectivity'); if (A.c2v[a] !== id) { c0 = a; break seek; } } }
    index[c0] = np++; let p = c0; for (let a = swR(T, c0); a >= 0 && a !== c0; a = swR(T, a)) { let cut = false; for (let i = 0; i < na; i++) if (tables[i].c2v[a] !== tables[i].c2v[p]) { cut = true; break; } index[a] = cut ? np++ : index[p]; p = a; } }
  return { nf, np, index, tables, T };
}
// --- order in which the values of an attribute were written: a walk over the faces. Returns { c: corner of every value, of: value of every vertex }
function walk(T, nf, byDegree) {
  const nv = T.nv, seen = new Uint8Array(nf), of = new Int32Array(nv).fill(-1), corner = new Int32Array(nv), { opp, c2v, lmc } = T; let n = 0; const visit = (v, c) => { if (v < 0) throw bad('bad connectivity'); if (of[v] < 0) { of[v] = n; corner[n++] = c; } }, been = (c) => c < 0 || seen[(c / 3) | 0] === 1;
  if (!byDegree) { const st = [];
    for (let F = 0; F < nf; F++) { if (seen[F]) continue; const c0 = 3 * F; st.push(c0); visit(c2v[c0 + 1], c0 + 1); visit(c2v[c0 + 2], c0 + 2);
      while (st.length) { let c = st[st.length - 1]; if (been(c)) { st.pop(); continue; }
        for (;;) { seen[(c / 3) | 0] = 1; const v = c2v[c]; if (of[v] < 0) { const edge = swL(T, lmc[v]) < 0; visit(v, c); if (!edge) { c = opp[nx(c)]; if (c < 0) throw bad('bad connectivity'); continue; } }
          const a = opp[nx(c)], b = opp[pv(c)]; if (been(a)) { if (been(b)) { st.pop(); break; } c = b; } else if (been(b)) c = a; else { st[st.length - 1] = b; st.push(a); break; } } } } }
  else { const deg = new Int32Array(nv), st = [[], [], []]; let best = 0; const pri = (c) => { const v = c2v[c]; return of[v] >= 0 ? 0 : ++deg[v] > 1 ? 1 : 2; }, add = (c, p) => { st[p].push(c); if (p < best) best = p; };
    for (let F = 0; F < nf; F++) { if (seen[F]) continue; const c0 = 3 * F; st[0].push(c0); best = 0; visit(c2v[c0 + 1], c0 + 1); visit(c2v[c0 + 2], c0 + 2); visit(c2v[c0], c0);
      for (;;) { while (best < 3 && !st[best].length) best++; if (best > 2) break; let c = st[best].pop(); if (been(c)) continue;
        for (;;) { seen[(c / 3) | 0] = 1; visit(c2v[c], c); const a = opp[nx(c)], b = opp[pv(c)], ra = been(a), rb = been(b); if (!rb) { const p = pri(b); if (ra && p <= best) { c = b; continue; } add(b, p); } if (!ra) { const p = pri(a); if (p <= best) { c = a; continue; } add(a, p); } break; } } } }
  return { c: corner.subarray(0, n), of };
}
// --- attributes: decoders (groups that share an order), each with attributes stored raw, as integers, quantized, or as octahedral normals
function attributes(S, mesh) {
  const { r } = S, { nf, np, index, tables, T } = mesh, nd = r.u8(), groups = [], out = new Map(); let pos = null, hasPos = false;
  for (let i = 0; i < nd; i++) { const g = { T: null, byDegree: false, atts: [] }; groups.push(g); if (!T) continue; const id = r.i8(), corner = r.u8(), way = r.u8(); if (id >= tables.length || id < -1 || corner > 1 || way > 1 || (corner && (way || id < 0))) throw bad('bad attribute decoder'); if (id < 0) { if (hasPos) throw bad('bad attribute decoder'); hasPos = true; } g.T = corner ? tables[id] : T; g.byDegree = way === 1; }
  for (const g of groups) { const n = r.v32(); if (!n || n > (r.b.length - r.o) / 5) throw bad('bad attribute count'); for (let i = 0; i < n; i++) { const kind = r.u8(), type = r.u8(), nc = r.u8(), normalized = r.u8() !== 0, id = r.v32(); if (kind > 4 || !nc) throw bad('bad attribute'); if (!TYPES[type]) throw bad(`attribute type ${type} is not read`); g.atts.push({ kind, type, nc, normalized, id, how: 0 }); } for (const a of g.atts) { a.how = r.u8(); if (a.how > 3) throw bad('unknown attribute coding'); if (a.how > 1 && a.type !== 9) throw bad('bad attribute coding'); if (a.how === 3 && a.nc !== 3) throw bad('a normal needs 3 components'); if (a.how === 1 && a.type === 9) throw bad('bad attribute coding'); } }
  for (const g of groups) { let n = np, map = null, order = null; // map: point -> value
    if (g.T) { S.spend(g.T.nv); order = walk(g.T, nf, g.byDegree); n = order.c.length; map = new Int32Array(np).fill(-1); const { c2v } = g.T, { of } = order; for (let c = 0; c < index.length; c++) map[index[c]] = of[c2v[c]]; }
    for (const a of g.atts) { S.spend(n * a.nc); if (a.how === 0) { const A = TYPES[a.type][1], raw = r.take(n * a.nc * A.BYTES_PER_ELEMENT); a.val = new A(raw.slice().buffer); continue; }
      const nc = a.how === 3 ? 2 : a.nc; a.val = integers(r, n, nc, a, g.T, order, pos); if (a.kind === 0 && !pos && nc === 3) pos = { val: a.val, map, index }; }
    for (const a of g.atts) { if (a.how === 2) dequantize(r, a, n); else if (a.how === 3) unpackNormals(r, a, n); else if (a.how === 1) a.val = new TYPES[a.type][1](a.val); }
    for (const a of g.atts) { const { nc, val } = a; let data = val; if (map) { S.spend(np * nc); data = new val.constructor(np * nc); for (let p = 0, o = 0; p < np; p++) { let q = map[p] * nc; if (q < 0) { o += nc; continue; } for (let k = 0; k < nc; k++) data[o++] = val[q++]; } } if (out.has(a.id)) throw bad('two attributes share an id'); out.set(a.id, { data, n: nc, count: np, type: TYPES[a.type][0], kind: KIND[a.kind], normalized: a.normalized }); } }
  return { numPoints: np, index, attributes: out };
}
function dequantize(r, a, n) { const nc = a.nc, mn = []; for (let k = 0; k < nc; k++) mn.push(r.f32()); const range = r.f32(), bits = r.u8(); if (bits < 1 || bits > 30 || !(range >= 0)) throw bad('bad quantization'); const d = f(range / f(2 ** bits - 1)), v = a.val, out = new Float32Array(n * nc); for (let i = 0, o = 0; i < n; i++) for (let k = 0; k < nc; k++, o++) out[o] = f(f(v[o]) * d) + mn[k]; a.val = out; }
function unpackNormals(r, a, n) {
  const bits = r.u8(); if (bits < 2 || bits > 30) throw bad('bad normal quantization'); const s = f(2 / f(2 ** bits - 2)), v = a.val, out = new Float32Array(n * 3);
  for (let i = 0, o = 0; i < n; i++, o += 3) { let y = f(f(f(v[i * 2]) * s) - 1), z = f(f(f(v[i * 2 + 1]) * s) - 1); const x = f(f(1 - Math.abs(y)) - Math.abs(z)), t = x < 0 ? -x : 0; y = f(y + (y < 0 ? t : -t)); z = f(z + (z < 0 ? t : -t)); const q = f(f(f(x * x) + f(y * y)) + f(z * z)); if (q < 1e-6) continue; const d = f(1 / f(Math.sqrt(q))); out[o] = x * d; out[o + 1] = y * d; out[o + 2] = z * d; }
  a.val = out;
}
// integer values: entropy coded or plain corrections, then the prediction undone
function integers(r, n, nc, a, T, order, pos) {
  const way = r.i8(), N = n * nc; let form = -1; if (way < -2 || way > 6) throw bad('unknown prediction'); if (way !== -2) { form = r.i8(); if (form !== 1 && form !== 3) throw bad('unknown prediction transform'); if ((form === 3) !== (a.how === 3)) throw bad('prediction transform does not fit the attribute'); }
  const v = new Int32Array(N); if (r.u8()) symbols(r, N, nc, v); else { const w = r.u8(); if (w > 4) throw bad('bad integer size'); const b = r.take(N * w); for (let i = 0, o = 0; i < N; i++) for (let k = 0; k < w; k++) v[i] |= b[o++] << (8 * k); }
  if (form !== 3) for (let i = 0; i < N; i++) { const x = v[i]; v[i] = (x >>> 1) ^ -(x & 1); }
  if (way === -2) return v; let kind = T ? way : 0; if (kind < 0 || kind === 2 || kind === 3) throw bad('unknown prediction'); if ((kind === 5 && nc !== 2) || (kind === 6 && form !== 3)) throw bad('prediction does not fit the attribute');
  const flags = [], P = kind > 4 && pos ? positions(pos, order) : null; if (kind > 4 && !P) throw bad('prediction needs integer positions'); let orient = null;
  if (kind === 4) for (let i = 0; i < 4; i++) { const m = r.v32(); if (m > T.opp.length) throw bad('too many crease flags'); const u = new Uint8Array(m); if (m) { const b = new RBits(r); for (let j = 0; j < m; j++) u[j] = b.get(); } flags.push(u); }
  if (kind === 5) { const m = r.i32(); if (m < 0 || m > n) throw bad('bad orientation count'); orient = new Uint8Array(m); const b = new RBits(r); let x = 1; for (let i = 0; i < m; i++) { if (!b.get()) x ^= 1; orient[i] = x; } }
  const fix = form === 3 ? octFix(r, v) : wrapFix(r, v, nc), p = new Int32Array(nc); if (!n) return v; if (kind === 0) { fix(p, 0); for (let o = nc; o < N; o += nc) { for (let k = 0; k < nc; k++) p[k] = v[o - nc + k]; fix(p, o); } return v; }
  if (kind === 6) { const flip = new RBits(r); normals(v, n, P, order, T, fix, flip); return v; } if (kind === 5) { texcoords(v, n, P, order, T, fix, orient); return v; }
  const { opp, c2v } = T, { c: corner, of } = order; fix(p, 0);
  if (kind === 1) { for (let i = 1, o = nc; i < n; i++, o += nc) { const q = opp[corner[i]]; let ok = false; if (q >= 0) { const x = of[c2v[q]], y = of[c2v[nx(q)]], z = of[c2v[pv(q)]]; if (x < i && y < i && z < i) { ok = true; for (let k = 0; k < nc; k++) p[k] = v[y * nc + k] + v[z * nc + k] - v[x * nc + k]; } } if (!ok) for (let k = 0; k < nc; k++) p[k] = v[o - nc + k]; fix(p, o); } return v; }
  const at = [0, 0, 0, 0], fx = [0, 0, 0, 0], fy = [0, 0, 0, 0], fz = [0, 0, 0, 0]; // up to four parallelograms around the vertex, each switched off by a crease flag
  for (let i = 1, o = nc; i < n; i++, o += nc) { const c0 = corner[i]; let c = c0, m = 0, first = true;
    while (c >= 0) { const q = opp[c]; if (q >= 0) { const x = of[c2v[q]], y = of[c2v[nx(q)]], z = of[c2v[pv(q)]]; if (x < i && y < i && z < i) { fx[m] = x * nc; fy[m] = y * nc; fz[m] = z * nc; if (++m === 4) break; } } c = first ? swL(T, c) : swR(T, c); if (c === c0) break; if (c < 0 && first) { first = false; c = swR(T, c0); } }
    let used = 0; if (m) { const F = flags[m - 1]; for (let k = 0; k < nc; k++) p[k] = 0; for (let j = 0; j < m; j++) { const w = at[m - 1]++; if (w >= F.length) throw bad('crease flags are missing'); if (F[w]) continue; used++; const x = fx[j], y = fy[j], z = fz[j]; for (let k = 0; k < nc; k++) p[k] += v[y + k] + v[z + k] - v[x + k]; } }
    if (!used) for (let k = 0; k < nc; k++) p[k] = v[o - nc + k]; else if (used > 1) for (let k = 0; k < nc; k++) p[k] = p[k] / used; fix(p, o); }
  return v;
}
// value = clamped prediction + correction, wrapped into [lo, hi]
function wrapFix(r, v, nc) { const lo = r.i32(), hi = r.i32(), d = 1 + hi - lo; if (hi < lo || d >= 0x7fffffff) throw bad('bad value range'); return (p, o) => { for (let k = 0; k < nc; k++, o++) { let x = p[k]; x = ((x > hi ? hi : x < lo ? lo : x) + v[o]) | 0; v[o] = x > hi ? x - d : x < lo ? x + d : x; } }; }
// the same for octahedral normals: the prediction is turned into the bottom left of the inner diamond, the correction added there, and the result turned back
function octFix(r, v) {
  const M = r.i32(); r.i32(); if (!(M & 1) || M < 3 || M > 2 ** 30 - 1) throw bad('bad normal range'); const B = 32 - Math.clz32(M), H = ((1 << B) - 1) >> 1, W = H * 2 + 1;
  const mod = (x) => (x > H ? x - W : x < -H ? x + W : x), fl = (q) => { let s = q[0], t = q[1], a, b; if (s >= 0 && t >= 0) a = b = 1; else if (s <= 0 && t <= 0) a = b = -1; else { a = s > 0 ? 1 : -1; b = t > 0 ? 1 : -1; } const x = a * H, y = b * H; let u = 2 * s - x, w = 2 * t - y; if (a * b >= 0) { const m = u; u = -w; w = -m; } else { const m = u; u = w; w = m; } q[0] = ((u + x) / 2) | 0; q[1] = ((w + y) / 2) | 0; };
  const q = [0, 0], turn = (n) => { const s = q[0], t = q[1]; if (n === 1) { q[0] = t; q[1] = -s; } else if (n === 2) { q[0] = -s; q[1] = -t; } else if (n === 3) { q[0] = -t; q[1] = s; } };
  const f1 = (p, o) => { q[0] = p[0] - H; q[1] = p[1] - H; const inside = Math.abs(q[0]) + Math.abs(q[1]) <= H; if (!inside) fl(q); const s = q[0], t = q[1], low = (s === 0 && t === 0) || (s < 0 && t <= 0), n = low ? 0 : s === 0 ? (t > 0 ? 3 : 1) : s > 0 ? (t >= 0 ? 2 : 1) : 3; if (n) turn(n); q[0] = mod(q[0] + v[o]); q[1] = mod(q[1] + v[o + 1]); if (n) turn(4 - n); if (!inside) fl(q); v[o] = q[0] + H; v[o + 1] = q[1] + H; };
  f1.H = H; return f1; // H = centre of the octahedron square
}
// integer positions seen from another attribute: X, Y, Z of every value, and of every corner through its vertex
function positions(pos, order) {
  const { c } = order, n = c.length, { val, map, index } = pos, P = new Float64Array(n * 3); let lo = Infinity, hi = -Infinity; for (let i = 0; i < n; i++) { const e = map[index[c[i]]] * 3; if (!(e >= 0)) throw bad('a position is missing'); for (let k = 0; k < 3; k++) { const x = val[e + k]; P[i * 3 + k] = x; if (x < lo) lo = x; if (x > hi) hi = x; } }
  P.span = hi - lo; return P;
}
// prediction of a normal from the areas of the triangles around the vertex; one coded bit says if it points the other way
function normals(v, n, P, order, T, fix, flip) {
  const { opp, c2v } = T, { c: corner, of } = order, H = fix.H, V = H * 2, p = [0, 0], big = P.span > 2 ** 25, md = H < 1 << 23 ? (x, s) => Math.trunc((x * H) / s) : (x, s) => Number((BigInt(x) * BigInt(H)) / BigInt(s));
  for (let i = 0, o = 0; i < n; i++, o += 2) { const c0 = corner[i], e = of[c2v[c0]] * 3, ex = P[e], ey = P[e + 1], ez = P[e + 2]; let X = 0, Y = 0, Z = 0, mag = 0, c = c0, first = true;
    while (c >= 0) { const a = nx(c), b = pv(c), j = of[c2v[a]] * 3, k = of[c2v[b]] * 3, ax = P[j] - ex, ay = P[j + 1] - ey, az = P[j + 2] - ez, bx = P[k] - ex, by = P[k + 1] - ey, bz = P[k + 2] - ez, x = ay * bz - az * by, y = az * bx - ax * bz, z = ax * by - ay * bx; X += x; Y += y; Z += z; mag += Math.abs(x) + Math.abs(y) + Math.abs(z);
      if (first) { c = opp[a]; if (c >= 0) { c = nx(c); if (c === c0) break; } else { first = false; c = opp[pv(c0)]; if (c >= 0) c = pv(c); } } else { c = opp[b]; if (c >= 0) c = pv(c); } }
    if (big || mag > BIG / 2) [X, Y, Z] = bigNormal(P, T, of, c0); let s = Math.abs(X) + Math.abs(Y) + Math.abs(Z); if (s > 1 << 29) { const q = Math.floor(s / (1 << 29)); X = Math.trunc(X / q); Y = Math.trunc(Y / q); Z = Math.trunc(Z / q); }
    s = Math.abs(X) + Math.abs(Y) + Math.abs(Z); if (!s) X = H; else { X = md(X, s); Y = md(Y, s); const t = H - Math.abs(X) - Math.abs(Y); Z = Z >= 0 ? t : -t; } if (flip.get()) { X = -X; Y = -Y; Z = -Z; }
    let S, U; if (X >= 0) { S = Y + H; U = Z + H; } else { S = Y < 0 ? Math.abs(Z) : V - Math.abs(Z); U = Z < 0 ? Math.abs(Y) : V - Math.abs(Y); } // octahedral square, with one name for the points that its border holds twice
    if ((S === 0 && (U === 0 || U === V)) || (S === V && U === 0)) S = U = V; else if (S === 0 && U > H) U = V - U; else if (S === V && U < H) U = V - U; else if (U === V && S < H) S = V - S; else if (U === 0 && S > H) S = V - S; p[0] = S; p[1] = U; fix(p, o); }
}
const i64 = (x) => BigInt.asIntN(64, x);
function bigNormal(P, T, of, c0) { // the same sum in 64-bit integers, for very fine position grids
  const at = (c) => { const e = of[T.c2v[c]] * 3; return [BigInt(P[e]), BigInt(P[e + 1]), BigInt(P[e + 2])]; }, e = at(c0), N = [0n, 0n, 0n]; let c = c0, first = true; while (c >= 0) { const a = at(nx(c)).map((x, k) => x - e[k]), b = at(pv(c)).map((x, k) => x - e[k]); for (let k = 0; k < 3; k++) { const y = (k + 1) % 3, z = (k + 2) % 3; N[k] = i64(N[k] + a[y] * b[z] - a[z] * b[y]); } c = first ? swL(T, c) : swR(T, c); if (c === c0) break; if (c < 0 && first) { first = false; c = swR(T, c0); } }
  const s = N.reduce((x, y) => x + (y < 0n ? -y : y), 0n), q = s >> 29n; return N.map((x) => Number(q > 1n ? x / q : x)); }
// prediction of a texture coordinate from the other two corners of the triangle: the foot of the height plus the height itself, one coded bit for the side
function texcoords(v, n, P, order, T, fix, orient) {
  const { c2v } = T, { c: corner, of } = order, p = [0, 0]; let left = orient.length; const small = P.span < 65536;
  for (let i = 0, o = 0; i < n; i++, o += 2) { const c = corner[i], a = of[c2v[nx(c)]], b = of[c2v[pv(c)]];
    if (a < i && b < i) { const nu = v[a * 2], nw = v[a * 2 + 1], pu = v[b * 2], pw = v[b * 2 + 1]; if (nu === pu && nw === pw) { p[0] = pu; p[1] = pw; fix(p, o); continue; }
      const A = a * 3, B = b * 3, I = i * 3, x = P[B] - P[A], y = P[B + 1] - P[A + 1], z = P[B + 2] - P[A + 2], q = x * x + y * y + z * z;
      if (q > 0) { if (!left) throw bad('orientation bits are missing'); const side = orient[--left] ? 1 : -1, X = P[I] - P[A], Y = P[I + 1] - P[A + 1], Z = P[I + 2] - P[A + 2]; let done = false;
        if (small && Math.abs(nu) < 131072 && Math.abs(nw) < 131072 && Math.abs(pu) < 131072 && Math.abs(pw) < 131072) { const d = X * x + Y * y + Z * z, du = pu - nu, dw = pw - nw, hx = X - Math.trunc((d * x) / q), hy = Y - Math.trunc((d * y) / q), hz = Z - Math.trunc((d * z) / q), h = (hx * hx + hy * hy + hz * hz) * q;
          if (h < 1.8e19) { let s = Math.sqrt(h); const fl = Math.floor(s), fr = s - fl; s = h > BIG && (fr < 1e-5 || fr > 1 - 1e-5) ? Number(root(BigInt(hx * hx + hy * hy + hz * hz) * BigInt(q))) : fl; p[0] = Math.trunc((nu * q + d * du + side * dw * s) / q) | 0; p[1] = Math.trunc((nw * q + d * dw - side * du * s) / q) | 0; done = true; } }
        if (!done) bigTexcoord(p, [nu, nw, pu, pw, x, y, z, X, Y, Z], side); fix(p, o); continue; } }
    const j = a < i ? a : i - 1; if (j < 0) p[0] = p[1] = 0; else { p[0] = v[j * 2]; p[1] = v[j * 2 + 1]; } fix(p, o); }
}
function root(x) { if (x <= 0n) return 0n; let s = BigInt(Math.floor(Math.sqrt(Number(x)))); while (s * s > x) s--; while ((s + 1n) * (s + 1n) <= x) s++; return s; }
function bigTexcoord(p, a, side) { // the same in 64-bit integers, for very fine grids
  const [nu, nw, pu, pw, x, y, z, X, Y, Z] = a.map(BigInt), q = x * x + y * y + z * z, d = X * x + Y * y + Z * z, du = pu - nu, dw = pw - nw, ab = (x) => (x < 0n ? -x : x), mx = (...l) => l.map(ab).reduce((x, y) => (x > y ? x : y)), LIM = (1n << 63n) - 1n; if (mx(nu, nw) > LIM / q || ab(d) > LIM / mx(du, dw) || ab(d) > LIM / mx(x, y, z)) throw bad('texture coordinates are out of range');
  const hx = X - (d * x) / q, hy = Y - (d * y) / q, hz = Z - (d * z) / q, s = root(BigInt.asUintN(64, (hx * hx + hy * hy + hz * hz) * q)) * BigInt(side); p[0] = Number(BigInt.asIntN(32, i64(nu * q + d * du + dw * s) / q)); p[1] = Number(BigInt.asIntN(32, i64(nw * q + d * dw - du * s) / q)); }
