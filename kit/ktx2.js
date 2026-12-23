// KTX2 reader without wasm: readKtx2(bytes, { levels }) -> { width, height, srgb, alpha, format, blockSize, levels: [{ width, height, data }] }, largest level first. Works in a worker.
// Payloads the card reads itself (BC, ETC2, ASTC 4x4, plain 8 bit) pass through as views of `bytes`; Basis Universal (ETC1S and UASTC LDR 4x4) is decoded to rgba8unorm texels, `srgb` then says how to read them.
// `blockSize` = bytes per block (per texel for plain formats). Supercompression: BasisLZ, Zstandard, ZLIB. Anything else, and every kind of broken file, throws an Error that names the reason.
const MAX = 16384, ID = [0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A];
const bad = (m) => { throw new Error('KTX2: ' + m); };
export function isKtx2(bytes) { if (!bytes || !(bytes.length >= 12)) return false; for (let i = 0; i < 12; i++) if (bytes[i] !== ID[i]) return false; return true; }

// vkFormat: [WebGPU name, bytes per block, texels per block side, alpha, channels to widen to rgba8]; linear at the key, sRGB at the second number
const VK = new Map(); for (const [lin, srgb, name, size, side, alpha, wide] of [
  [9, 0, 'r8unorm', 1, 1, 0], [16, 0, 'rg8unorm', 2, 1, 0], [0, 15, 'rgba8unorm', 1, 1, 0, 1], [0, 22, 'rgba8unorm', 2, 1, 0, 2], [23, 29, 'rgba8unorm', 3, 1, 0, 3], [37, 43, 'rgba8unorm', 4, 1, 1],
  [131, 132, 'bc1-rgba-unorm', 8, 4, 0], [133, 134, 'bc1-rgba-unorm', 8, 4, 1], [135, 136, 'bc2-rgba-unorm', 16, 4, 1], [137, 138, 'bc3-rgba-unorm', 16, 4, 1], [139, 0, 'bc4-r-unorm', 8, 4, 0], [140, 0, 'bc4-r-snorm', 8, 4, 0], [141, 0, 'bc5-rg-unorm', 16, 4, 0], [142, 0, 'bc5-rg-snorm', 16, 4, 0], [145, 146, 'bc7-rgba-unorm', 16, 4, 1],
  [147, 148, 'etc2-rgb8unorm', 8, 4, 0], [149, 150, 'etc2-rgb8a1unorm', 8, 4, 1], [151, 152, 'etc2-rgba8unorm', 16, 4, 1], [153, 0, 'eac-r11unorm', 8, 4, 0], [154, 0, 'eac-r11snorm', 8, 4, 0], [155, 0, 'eac-rg11unorm', 16, 4, 0], [156, 0, 'eac-rg11snorm', 16, 4, 0], [157, 158, 'astc-4x4-unorm', 16, 4, 1]]) {
  const f = { size, side, alpha: !!alpha, wide: wide || 0 }; if (lin) VK.set(lin, { ...f, name, srgb: false }); if (srgb) VK.set(srgb, { ...f, name: name + '-srgb', srgb: true }); }
const HDR = new Set([76, 83, 90, 97, 100, 103, 106, 109, 122, 123, 143, 144]); // half and full floats, packed floats, BC6H; ASTC HDR is 1000066000 and up

export function readKtx2(bytes, opts = {}) {
  if (!isKtx2(bytes)) bad('not a KTX2 file'); const b = new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength), n = b.length; if (n < 80) bad('the file is cut in the header');
  const dv = new DataView(b.buffer, b.byteOffset, n), u32 = (o) => dv.getUint32(o, true), u64 = (o) => u32(o) + u32(o + 4) * 4294967296, part = (o, len, what) => { if (o + len > n) bad(what + ' is cut or lies outside the file'); return b.subarray(o, o + len); };
  const vk = u32(12), width = u32(20), height = u32(24), depth = u32(28), layers = u32(32), faces = u32(36), nl = Math.max(1, u32(40)), scheme = u32(44);
  if (faces === 6) bad('cubemaps are not read'); if (faces !== 1) bad('bad face count ' + faces); if (layers > 1) bad('texture arrays are not read'); if (depth) bad('3D textures are not read'); if (!width || !height) bad('1D or empty textures are not read');
  if (width > MAX || height > MAX) bad(`${width} x ${height} is larger than ${MAX} px a side`); if (nl > 32 - Math.clz32(Math.max(width, height))) bad(`${nl} levels are too many for ${width} x ${height}`); if (scheme > 3) bad('unknown supercompression ' + scheme);
  part(80, nl * 24, 'the level index'); const count = Math.min(nl, Math.max(1, opts.levels || nl) | 0), W = (i) => Math.max(1, width >> i), H = (i) => Math.max(1, height >> i);
  const level = (i, need) => { const o = 80 + i * 24, len = u64(o + 8), raw = u64(o + 16), d = part(u64(o), len, 'level ' + i); if (scheme === 1) return d; if (scheme === 0) { if (len < need) bad(`level ${i} is cut`); return d.subarray(0, need); } if (raw !== need) bad(`level ${i} has a wrong size`); return scheme === 2 ? unzstd(d, need) : inflate(d, need); };
  const out = (srgb, alpha, format, blockSize, make) => { const levels = []; for (let i = 0; i < count; i++) levels.push({ width: W(i), height: H(i), data: make(i, W(i), H(i)) }); return { width, height, srgb, alpha, format, blockSize, levels }; };
  if (vk) {
    const f = VK.get(vk); if (!f) bad(HDR.has(vk) || (vk >= 1000066000 && vk <= 1000066013) ? `HDR payloads are not read (vkFormat ${vk})` : `vkFormat ${vk} is not read`); if (scheme === 1) bad('BasisLZ needs an ETC1S payload');
    return out(f.srgb, f.alpha, f.name, f.wide ? 4 : f.size, (i, w, h) => { const d = level(i, Math.ceil(w / f.side) * Math.ceil(h / f.side) * f.size); return f.wide ? widen(d, f.wide, w * h) : d; });
  }
  // --- no vkFormat: the data format descriptor says what it is
  const dl = u32(52), d = u32(48); part(d, dl, 'the format descriptor'); if (dl < 44) bad('the format descriptor is cut'); const model = b[d + 12], srgb = b[d + 14] === 2, ns = (dv.getUint16(d + 10, true) - 24) >> 4, ch = b[d + 31] & 15; if (ns < 1 || 28 + ns * 16 > dl) bad('the format descriptor is broken');
  if (model === 166) { if (scheme === 1) bad('BasisLZ needs an ETC1S payload'); return out(srgb, ch === 3, 'rgba8unorm', 4, (i, w, h) => uastc(level(i, ((w + 3) >> 2) * ((h + 3) >> 2) * 16), w, h, ch === 5)); }
  if (model !== 163) bad(model === 167 || model === 168 ? 'HDR payloads are not read (UASTC HDR)' : `colour model ${model} without a vkFormat is not read`); if (scheme !== 1) bad('ETC1S without BasisLZ is not read');
  const two = ns > 1, rg = two && (b[d + 47] & 15) === 4, book = etc1sBook(part(u64(64), u64(72), 'the BasisLZ data'), nl);
  return out(srgb, two && !rg, 'rgba8unorm', 4, (i, w, h) => { const s = level(i), im = book.images[i], cut = (o, len) => { if (!len || o + len > s.length) bad(`a slice of level ${i} is empty or cut`); return s.subarray(o, o + len); }; if (im[0] & 2) bad('video frames are not read'); return etc1s(book, cut(im[1], im[2]), two ? cut(im[3], im[4]) : null, rg, w, h); });
}
function widen(d, c, n) { const o = new Uint8Array(n * 4).fill(255); for (let i = 0, s = 0; i < n * 4; i += 4) { o[i] = d[s++]; o[i + 1] = c > 1 ? d[s++] : 0; o[i + 2] = c > 2 ? d[s++] : 0; } return o; }

// --- bits, lowest first, and Huffman tables with the code rules of Deflate; shared by BasisLZ and ZLIB
class Bits {
  constructor(b) { this.b = b; this.p = 0; this.v = 0; this.c = 0; }
  fill() { const b = this.b, n = b.length; while (this.c <= 24) { if (this.p < n) this.v |= b[this.p] << this.c; else if (this.p > n + 8) bad('a bit stream is cut'); this.p++; this.c += 8; } }
  get(n) { if (this.c < n) this.fill(); const x = this.v & ((1 << n) - 1); this.v >>>= n; this.c -= n; return x; } // n <= 16
  sym(h) { if (this.c < 16) this.fill(); const e = h.t[this.v & h.m], l = e & 31; if (!l) bad('bad Huffman code'); this.v >>>= l; this.c -= l; return e >>> 5; }
  end() { if ((this.p - this.b.length) * 8 > this.c) bad('a bit stream is cut'); }
}
function huff(len) { // code lengths -> table indexed by the next bits: symbol << 5 | length; an empty entry is an unused code
  const n = len.length, cnt = new Uint32Array(17), next = new Uint32Array(17); let max = 0, code = 0; for (let i = 0; i < n; i++) if (len[i]) { cnt[len[i]]++; if (len[i] > max) max = len[i]; }
  for (let l = 1; l <= max; l++) { code = (code + cnt[l - 1]) << 1; next[l] = code; if (code + cnt[l] > 1 << l) bad('bad Huffman table'); }
  const size = 1 << max, t = new Uint32Array(size); for (let s = 0; s < n; s++) { const l = len[s]; if (!l) continue; let c = next[l]++, r = 0; for (let k = 0; k < l; k++) { r = r << 1 | c & 1; c >>= 1; } for (; r < size; r += 1 << l) t[r] = s << 5 | l; }
  return { t, m: size - 1 };
}

// --- BasisLZ / ETC1S
const ORDER = [17, 18, 19, 20, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15, 16], INTEN = [2, 8, 5, 17, 9, 29, 13, 42, 18, 60, 24, 80, 33, 106, 47, 183];
function table(r) {
  const n = r.get(14); if (!n) return huff([]); const k = r.get(5); if (k < 1 || k > 21) bad('bad Huffman table'); const cl = new Uint8Array(21); for (let i = 0; i < k; i++) cl[ORDER[i]] = r.get(3);
  const h = huff(cl), len = new Uint8Array(n); let i = 0;
  while (i < n) { const s = r.sym(h); if (s < 17) { len[i++] = s; continue; } const c = s === 17 ? 3 + r.get(3) : s === 18 ? 11 + r.get(7) : s === 19 ? 3 + r.get(2) : 7 + r.get(7); let v = 0; if (s > 18) { if (!i || !len[i - 1]) bad('bad Huffman table'); v = len[i - 1]; } if (i + c > n) bad('bad Huffman table'); len.fill(v, i, i + c); i += c; }
  return huff(len);
}
function etc1sBook(g, nl) { // the codebooks all levels share: C = 4 texel colours per endpoint, S = 16 x 2 bits per selector
  const dv = new DataView(g.buffer, g.byteOffset, g.length); let o = 20 + nl * 20; if (g.length < o) bad('the BasisLZ data is cut'); const nE = dv.getUint16(0, true), nS = dv.getUint16(2, true), images = []; if (!nE || !nS) bad('an empty BasisLZ codebook');
  for (let i = 0; i < nl; i++) images.push([0, 4, 8, 12, 16].map((k) => dv.getUint32(20 + i * 20 + k, true))); const next = (k) => { const len = dv.getUint32(k, true); if (o + len > g.length) bad('the BasisLZ data is cut'); return new Bits(g.subarray(o, o += len)); };
  let r = next(4); const cm = [table(r), table(r), table(r)], im = table(r), gray = r.get(1), C = new Uint32Array(nE * 4), px = new Uint8Array(C.buffer), c = [16, 16, 16]; let it = 0;
  for (let e = 0; e < nE; e++) {
    it = (it + r.sym(im)) & 7; for (let k = 0; k < (gray ? 1 : 3); k++) c[k] = (c[k] + r.sym(cm[c[k] < 10 ? 0 : c[k] < 22 ? 1 : 2])) & 31; if (gray) c[1] = c[2] = c[0];
    for (let s = 0; s < 4; s++) { const a = INTEN[it * 2 + (s === 0 || s === 3 ? 1 : 0)], m = s < 2 ? -a : a, p = (e * 4 + s) * 4; for (let k = 0; k < 3; k++) { const v = (c[k] << 3 | c[k] >> 2) + m; px[p + k] = v < 0 ? 0 : v > 255 ? 255 : v; } px[p + 3] = 255; }
  }
  r.end(); r = next(8); const S = new Uint32Array(nS); if (r.get(2)) bad('bad selector codebook'); const raw = r.get(1), dm = raw ? null : table(r);
  for (let i = 0, prev = 0; i < nS; i++) { let v = 0; for (let j = 0; j < 32; j += 8) v |= (raw || !i ? r.get(8) : r.sym(dm) & 255) << j; S[i] = prev = raw ? v : v ^ prev; }
  r.end(); r = next(12); const pred = table(r), delta = table(r), sel = table(r), run = table(r), hist = r.get(13); r.end(); return { images, nE, nS, C, S, pred, delta, sel, run, hist };
}
function vlc(r, n) { let v = 0; for (let o = 0; ; o += n) { if (o >= 32) bad('a run length is broken'); const s = r.get(n + 1); v |= (s & ((1 << n) - 1)) << o; if (!(s >> n)) return v >>> 0; } }
function etc1sSlice(k, data, bw, bh) { // -> per block: E endpoint index, S selector index
  const r = new Bits(data), { nE, nS, hist } = k, E = new Uint16Array(bw * bh), S = new Uint16Array(bw * bh), H = new Uint16Array(hist), low = new Uint8Array((bw + 1) >> 1), RLE = nS + hist; let rover = hist >> 1, run = 0, last = 0, again = 0, bits = 0, e = 0;
  for (let y = 0, i = 0; y < bh; y++) {
    for (let x = 0; x < bw; x++, i++) {
      if (!(x & 1)) { if (y & 1) bits = low[x >> 1]; else { if (again) { again--; bits = last; } else { bits = r.sym(k.pred); if (bits > 256) bad('bad endpoint predictor'); if (bits === 256) { again = vlc(r, 4) + 2; bits = last; } else last = bits; } low[x >> 1] = bits >> 4; } }
      const p = bits & 3; bits >>= 2; // 0 left, 1 above, 2 above left, 3 coded difference to the block before
      if (p === 3) { e += r.sym(k.delta); if (e >= nE) e -= nE; if (e >= nE) bad('bad endpoint index'); } else { if ((p !== 1 && !x) || (p && !y)) bad('a block refers outside the image'); if (p) e = E[i - bw - (p >> 1)]; } E[i] = e;
      let s = nS; if (run) run--; else { s = r.sym(k.sel); if (s === RLE) { const c = r.sym(k.run); run = (c === 63 ? vlc(r, 7) : c) + 2; s = nS; } else if (s > RLE) bad('bad selector index'); }
      if (s < nS) { if (hist) { H[rover++] = s; if (rover === hist) rover = hist >> 1; } S[i] = s; } else { const j = s - nS; if (j >= hist) bad('bad selector index'); const v = H[j]; if (j) { H[j] = H[j >> 1]; H[j >> 1] = v; } S[i] = v; }
    }
    if (r.p > data.length) r.end();
  }
  r.end(); return { E, S };
}
function etc1s(k, rgb, a, rg, w, h) {
  const bw = (w + 3) >> 2, bh = (h + 3) >> 2, A = etc1sSlice(k, rgb, bw, bh), B = a && etc1sSlice(k, a, bw, bh), { C, S } = k, out = new Uint32Array(w * h);
  for (let y = 0, i = 0; y < bh; y++) for (let x = 0; x < bw; x++, i++) {
    const e = A.E[i] * 4, mx = Math.min(4, w - x * 4), my = Math.min(4, h - y * 4), f = B ? B.E[i] * 4 : 0; let s = S[A.S[i]], t = B ? S[B.S[i]] : 0, o = (y * w + x) * 4;
    for (let v = 0; v < my; v++, o += w) { for (let u = 0; u < mx; u++) { let c = C[e + (s >>> u * 2 & 3)]; if (B) { const g = C[f + (t >>> u * 2 & 3)] >>> 8 & 255; c = rg ? 0xff000000 | g << 8 | c & 255 : g << 24 | c & 0xffffff; } out[o + u] = c; } s >>>= 8; t >>>= 8; }
  }
  return new Uint8Array(out.buffer);
}

// --- UASTC LDR 4x4. One row per mode: bits of the mode code, first bit after the hints, bits per weight, endpoint range, subsets, planes, channels
const MODES = '4 19 4 19 1 1 3,6 21 2 20 1 1 3,5 20 3 8 2 1 3,5 20 2 7 3 1 3,5 20 2 12 2 1 3,5 20 3 20 1 1 3,5 20 2 18 1 2 3,5 20 2 12 2 1 3,,5 28 2 8 2 1 4,3 20 4 13 1 1 4,2 19 2 13 1 2 4,3 20 3 19 1 1 4,5 28 1 20 1 2 4,5 28 2 20 1 1 4,7 30 4 20 1 1 2,6 29 2 20 2 1 2,6 29 2 20 1 2 2,4 19 5 11 1 1 3'.split(',').map((s) => s.split(' ').map(Number));
const CODE = Uint8Array.from('b0a3bfc7bia5bec9b0a4bgc8bia6b2cdb0a3bhc7bia5bec9b0a4b1c8bia6b2cdb0a3bjc7bia5bec9b0a4bgc8bia6b2cdb0a3bhc7bia5bec9b0a4b1c8bia6b2cd', (c) => parseInt(c, 36)); // low 7 bits -> mode
// subset of each texel: 2 subsets as 16 bit masks (30 patterns, then the 19 of mode 7), 3 subsets as 16 digits (11). PAT holds subset | 4 at the first texel of a subset, whose weight has one bit less; pattern 0 = one subset
const PAT = new Uint8Array(61 * 16); { const two = (h) => Array.from({ length: 16 }, (_, i) => parseInt(h, 16) >> i & 1), all = [Array(16).fill(0), ...'cccc 8888 1111 ecc8 377f feec 0137 137f c800 0013 fe80 17ff 0017 00ff fff0 0fff ff71 8eff 08ce 008c 7310 ceff 7331 088c ceef 6666 f00f 5555 0f0f 36c9'.split(' ').map(two),
  ...'00f0 4444 0133 cc80 f0ff 2222 ffc8 ccce 3c03 00ee 7700 3003 00ce ff80 6fff 1333 11ff 136c 00ef'.split(' ').map(two), ...'0000000011221122 1111111100002222 1111000000002222 1111222200000000 1120112011201120 0112011201120112 0211021102110211 2000200021112111 2012201220122012 1111000022221111 0022001100110022'.split(' ').map((s) => [...s].map(Number))];
  all.forEach((p, k) => p.forEach((s, i) => { PAT[k * 16 + i] = s | (p.indexOf(s) === i ? 4 : 0); })); }
const WT = [0, [0, 64], [0, 21, 43, 64], [0, 9, 18, 27, 37, 46, 55, 64], [0, 4, 8, 12, 17, 21, 25, 29, 35, 39, 43, 47, 52, 56, 60, 64], Array.from({ length: 32 }, (_, i) => i * 2 + (i > 15 ? 2 : 0))];
// endpoint ranges: plain bits, base 3 or 5 digits, and U = stored value -> 0..255 by the ASTC rules (B gives the places of the low bits b, c, d.. in the 9 bit offset)
const RANGE = []; for (const [id, bits, base, mul, places] of [[7, 2, 3, 93, [278]], [8, 4], [11, 5], [12, 3, 5, 26, [130, 261]], [13, 4, 3, 22, [65, 130, 260]], [18, 5, 5, 6, [32, 64, 128, 257]], [19, 6, 3, 5, [16, 32, 64, 128, 257]], [20, 8]]) {
  const U = new Uint8Array((base || 1) << bits); for (let v = 0; v < U.length; v++) { if (!base) { U[v] = bits === 8 ? v : (v << 8 - bits) | (v >> 2 * bits - 8); continue; } let B = 0; places.forEach((m, i) => { if (v >> i + 1 & 1) B += m; }); const A = v & 1 ? 511 : 0, T = ((v >> bits) * mul + B) ^ A; U[v] = A & 128 | T >> 2; }
  RANGE[id] = { bits, base: base || 0, U }; }
const PACK = { 3: [0, 2, 4, 5, 7, 8], 5: [0, 3, 5, 7] }; // bits of a group of 1.. base 3 or base 5 digits
function uastc(src, w, h, rg) {
  const bw = (w + 3) >> 2, bh = (h + 3) >> 2, W = src.byteOffset & 3 ? new Uint32Array(src.slice().buffer) : new Uint32Array(src.buffer, src.byteOffset, bw * bh * 4), out = new Uint32Array(w * h), E = new Uint8Array(24), P = new Uint32Array(96), t = new Uint32Array(16); let k = 0;
  const bit = (p, n) => { const i = k + (p >> 5), s = p & 31; let v = W[i] >>> s; if (s + n > 32) v |= W[i + 1] << 32 - s; return v & (1 << n) - 1; };
  for (let y = 0; y < bh; y++) for (let x = 0; x < bw; x++, k += 4) {
    const mode = CODE[W[k] & 127]; if (mode === 8) t.fill(W[k] >>> 5 | W[k + 1] << 27); else {
      if (mode > 18) bad('bad UASTC block'); const M = MODES[mode], wb = M[2], R = RANGE[M[3]], subs = M[4], dual = M[5] > 1, nc = M[6], nv = subs * nc * 2, rb = R.bits, base = R.base, U = R.U, wt = WT[wb]; let p = M[1], pat = 0, sel = 3;
      if (subs > 1) { const n = subs === 3 ? 4 : 5, i = bit(p, n); p += n; if (i >= (subs === 3 ? 11 : mode === 7 ? 19 : 30)) bad('bad UASTC block'); pat = (i + (subs === 3 ? 50 : mode === 7 ? 31 : 1)) * 16; } else if (dual && nc > 2) { sel = bit(p, 2); p += 2; }
      if (base) { const G = PACK[base], g = G.length - 1; for (let i = 0; i < nv; i += g) { const c = Math.min(g, nv - i); let q = bit(p, G[c]); p += G[c]; for (let j = 0; j < c; j++) { E[i + j] = q % base << rb; q = q / base | 0; } } } else E.fill(0);
      for (let i = 0; i < nv; i++, p += rb) E[i] = U[E[i] | bit(p, rb)];
      for (let s = 0; s < subs; s++) { const o = s * nc * 2, n = 1 << wb; // the colours between the two endpoints, one per weight
        for (let l = 0; l < n; l++) { const b = wt[l] * 257, a = 16448 - b, r = E[o] * a + E[o + 1] * b + 32 >> 14, v = E[o + 2] * a + E[o + 3] * b + 32 >> 14; P[s * 32 + l] = nc === 2 ? r * 65793 | v << 24 : r | v << 8 | (E[o + 4] * a + E[o + 5] * b + 32 >> 14) << 16 | (nc === 4 ? E[o + 6] * a + E[o + 7] * b + 32 >> 14 : 255) << 24; } }
      if (dual) { const m = 255 << sel * 8; for (let i = 0; i < 16; i++) { const n = i ? wb : wb - 1, a = bit(p, n), b = bit(p + n, n); p += 2 * n; t[i] = P[a] & ~m | P[b] & m; } } else for (let i = 0; i < 16; i++) { const c = PAT[pat + i], n = wb - (c >> 2); t[i] = P[(c & 3) << 5 | bit(p, n)]; p += n; }
    }
    if (rg) for (let i = 0; i < 16; i++) t[i] = 0xff000000 | t[i] >>> 16 & 0xff00 | t[i] & 255;
    let o = (y * w + x) * 4; if (x * 4 + 4 <= w && y * 4 + 4 <= h) for (let i = 0; i < 16; i += 4, o += w) { out[o] = t[i]; out[o + 1] = t[i + 1]; out[o + 2] = t[i + 2]; out[o + 3] = t[i + 3]; } else { const mx = Math.min(4, w - x * 4), my = Math.min(4, h - y * 4); for (let v = 0; v < my; v++, o += w) for (let u = 0; u < mx; u++) out[o + u] = t[v * 4 + u]; }
  }
  return new Uint8Array(out.buffer);
}

// --- ZLIB (RFC 1950, 1951); the checksum is not looked at
const DEF = (() => { const l = new Uint8Array(288).fill(8); l.fill(9, 144, 256); l.fill(7, 256, 280); return [huff(l), huff(new Uint8Array(30).fill(5))]; })();
function inflate(src, size) {
  if (size > src.length * 1032) bad('zlib data is cut'); const r = new Bits(src), out = new Uint8Array(size); let q = 0, fin = 0; const cmf = r.get(8), flg = r.get(8); if ((cmf & 15) !== 8 || (cmf * 256 + flg) % 31 || flg & 32) bad('bad zlib header');
  while (!fin) {
    fin = r.get(1); const type = r.get(2); let L, D; if (type === 3) bad('bad zlib block');
    if (!type) { r.get(r.c & 7); const n = r.get(16); if ((r.get(16) ^ n) !== 65535) bad('bad zlib block'); const p = r.p - (r.c >> 3); r.v = r.c = 0; if (p + n > src.length) bad('zlib data is cut'); if (q + n > size) bad('zlib data is longer than its level'); out.set(src.subarray(p, p + n), q); q += n; r.p = p + n; continue; }
    if (type === 1) [L, D] = DEF; else { const nl = r.get(5) + 257, nd = r.get(5) + 1, nc = r.get(4) + 4, cl = new Uint8Array(19), len = new Uint8Array(nl + nd); for (let i = 0; i < nc; i++) cl[i < 3 ? 16 + i : ORDER[i + 1]] = r.get(3); const h = huff(cl);
      for (let i = 0; i < nl + nd;) { const s = r.sym(h); if (s < 16) { len[i++] = s; continue; } if (s === 16 && !i) bad('bad zlib block'); const v = s === 16 ? len[i - 1] : 0, c = s === 16 ? 3 + r.get(2) : s === 17 ? 3 + r.get(3) : 11 + r.get(7); if (i + c > nl + nd) bad('bad zlib block'); len.fill(v, i, i += c); } L = huff(len.subarray(0, nl)); D = huff(len.subarray(nl)); }
    for (;;) {
      const s = r.sym(L); if (s < 256) { if (q >= size) bad('zlib data is longer than its level'); out[q++] = s; continue; } if (s === 256) break; if (s > 285) bad('bad zlib block');
      const c = s - 257, lx = c < 8 || c === 28 ? 0 : (c >> 2) - 1, len = c === 28 ? 258 : 3 + (c < 8 ? c : (4 + (c & 3) << lx)) + r.get(lx), d = r.sym(D); if (d > 29) bad('bad zlib block'); const dx = d < 4 ? 0 : (d >> 1) - 1, off = 1 + (d < 4 ? d : (2 + (d & 1) << dx)) + r.get(dx); if (off > q || q + len > size) bad('bad zlib block'); for (let i = 0; i < len; i++, q++) out[q] = out[q - off];
    }
  }
  r.end(); if (q !== size) bad('zlib data is shorter than its level'); return out;
}

// --- Zstandard (RFC 8878): all block and literal types, any number of frames, no dictionaries; the checksum is skipped
const list = (s) => s.split(' ').map(Number), base = (bits, from) => { let v = from; return bits.map((b) => { const x = v; v += 2 ** b; return x; }); };
const LLX = [...Array(16).fill(0), ...list('1 1 1 1 2 2 3 3 4 6 7 8 9 10 11 12 13 14 15 16')], MLX = [...Array(32).fill(0), ...list('1 1 1 1 2 2 3 3 4 4 5 7 8 9 10 11 12 13 14 15 16')], LLB = base(LLX, 0), MLB = base(MLX, 3);
// a decoding table: state -> next state base << 16 | bits << 8 | symbol
function fse(f, al) {
  const size = 1 << al, t = new Uint32Array(size), sym = new Uint8Array(size), next = new Uint16Array(f.length), step = (size >> 1) + (size >> 3) + 3; let hi = size, p = 0;
  for (let s = 0; s < f.length; s++) if (f[s] < 0) { sym[--hi] = s; next[s] = 1; } else next[s] = f[s]; for (let s = 0; s < f.length; s++) for (let i = 0; i < f[s]; i++) { sym[p] = s; do p = (p + step) & (size - 1); while (p >= hi); }
  for (let i = 0; i < size; i++) { const s = sym[i], x = next[s]++, nb = al - 31 + Math.clz32(x); t[i] = (x << nb) - size << 16 | nb << 8 | s; } return { al, t };
}
const KINDS = [{ max: 35, al: 9, def: fse(list('4 3 2 2 2 2 2 2 2 2 2 2 2 1 1 1 2 2 2 2 2 2 2 2 2 3 2 1 1 1 1 1 -1 -1 -1 -1'), 6) }, { max: 31, al: 8, def: fse(list('1 1 1 1 1 1 2 2 2 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 -1 -1 -1 -1 -1'), 5) }, { max: 52, al: 9, def: fse([1, 4, 3, 2, 2, 2, 2, 2, 2, ...Array(37).fill(1), ...Array(7).fill(-1)], 6) }]; // literal lengths, offsets, match lengths
function unzstd(src, size) {
  if (size > Math.ceil(src.length / 3) * 131072) bad('zstd data is cut'); const PAD = 16, end = src.length + PAD, b = new Uint8Array(end + PAD), dv = new DataView(b.buffer), out = new Uint8Array(size), lit = new Uint8Array(131072); b.set(src, PAD); let p = PAD, q = 0, bp = 0; // the padding lets 4 byte loads run over either end
  const oops = () => bad('zstd data is broken'), need = (n, e = end) => { if (p + n > e) bad('zstd data is cut'); }, room = (n) => { if (q + n > size) bad('zstd data is longer than its level'); };
  const back = (n) => { if (n > 16) { const h = back(n - 16); return h * 65536 + back(16); } bp -= n; return dv.getUint32(bp >> 3, true) >>> (bp & 7) & (1 << n) - 1; }; // the next n bits of a stream read from its end
  const open = (from, to) => { if (to <= from || !b[to - 1]) oops(); bp = to * 8 - 1 - (Math.clz32(b[to - 1]) - 24); };
  const freqs = (max, alMax, e) => { // the coded form of an FSE table at p
    need(1, e); let o = p * 8; const al = (b[p] & 15) + 5, f = []; if (al > alMax) oops(); o += 4; let left = 1 << al;
    while (left > 0) { if (f.length > max || o > e * 8) oops(); const n = 32 - Math.clz32(left + 1), v = dv.getUint32(o >> 3, true) >>> (o & 7) & (1 << n) - 1, half = 1 << n - 1, thr = (1 << n) - 2 - left; let x = v & half - 1; if (x < thr) o += n - 1; else { o += n; x = v >= half ? v - thr : v; }
      x--; left -= Math.abs(x); f.push(x); if (!x) for (;;) { const z = dv.getUint32(o >> 3, true) >>> (o & 7) & 3; o += 2; for (let i = 0; i < z; i++) f.push(0); if (z < 3) break; if (o > e * 8) oops(); } }
    if (left || f.length > max + 1) oops(); p = o + 7 >> 3; need(0, e); return fse(f, al); };
  const tree = (e) => { // Huffman weights at p -> { max, t: top bits -> symbol << 4 | length }
    need(1, e); const hb = b[p++], w = new Uint8Array(256); let n = 0;
    if (hb > 127) { n = hb - 127; need(n + 1 >> 1, e); for (let i = 0; i < n; i++) w[i] = i & 1 ? b[p + (i >> 1)] & 15 : b[p + (i >> 1)] >> 4; p += n + 1 >> 1; }
    else { need(hb, e); const stop = p + hb, { al, t } = freqs(255, 6, stop), low = p * 8; open(p, stop); let s = back(al), u = back(al); if (bp < low) oops(); for (;;) { if (n > 253) oops(); w[n++] = t[s] & 255; const c = t[s] >> 8 & 255; if (bp - c < low) { w[n++] = t[u] & 255; break; } const v = (t[s] >>> 16) + back(c); s = u; u = v; } p = stop; }
    let sum = 0; for (let i = 0; i < n; i++) if (w[i]) { if (w[i] > 11) oops(); sum += 1 << w[i] - 1; } if (!sum) oops(); const max = 32 - Math.clz32(sum), rest = (1 << max) - sum; if (max > 11 || rest & rest - 1) oops(); w[n++] = 32 - Math.clz32(rest);
    const t = new Uint16Array(1 << max); for (let k = 1, o = 0; k <= max; k++) for (let s = 0; s < n; s++) if (w[s] === k) { t.fill(s << 4 | max + 1 - k, o, o + (1 << k - 1)); o += 1 << k - 1; } return { max, t }; };
  const stream = ({ max, t }, from, to, d, e) => { // one Huffman stream -> lit[d .. e]
    open(from, to); const low = from * 8, sh = 24 - max; let o = bp;
    while (d + 1 < e) { const s = o - 24; let v = dv.getUint32(s >> 3, true) >>> (s & 7) & 0xffffff, x = t[v >> sh]; lit[d++] = x >> 4; x &= 15; v = v << x & 0xffffff; o -= x; x = t[v >> sh]; lit[d++] = x >> 4; o -= x & 15; if (o < low) oops(); }
    if (d < e) { const s = o - 24, x = t[(dv.getUint32(s >> 3, true) >>> (s & 7) & 0xffffff) >> sh]; lit[d] = x >> 4; o -= x & 15; } if (o !== low) oops(); };
  while (p < end) {
    need(4); const magic = dv.getUint32(p, true); p += 4; if (magic >>> 4 === 0x184D2A5) { need(4); const n = dv.getUint32(p, true); p += 4; need(n); p += n; continue; } if (magic !== 0xFD2FB528) bad('not zstd data');
    need(1); const fh = b[p++], one = fh >> 5 & 1, fc = fh >> 6; if (fh & 8) oops(); if (fh & 3) bad('zstd dictionaries are not read'); const skip = (one ? 0 : 1) + (fc ? 1 << fc : one); need(skip); p += skip; const base0 = q; let huf = null, last = 0, r0 = 1, r1 = 4, r2 = 8; const tabs = [null, null, null];
    while (!last) {
      need(3); const bh = b[p] | b[p + 1] << 8 | b[p + 2] << 16, type = bh >> 1 & 3, n = bh >> 3; p += 3; last = bh & 1; if (type === 3) oops();
      if (type === 1) { need(1); room(n); out.fill(b[p++], q, q += n); continue; } need(n); if (!type) { room(n); out.set(b.subarray(p, p + n), q); p += n; q += n; continue; }
      // literals
      const e = p + n; need(1, e); const lt = b[p] & 3, sf = b[p] >> 2 & 3; let L = lit, lp = 0, ln = 0;
      if (lt < 2) { const hs = sf === 1 ? 2 : sf === 3 ? 3 : 1; need(hs, e); ln = hs === 1 ? b[p] >> 3 : (b[p] | b[p + 1] << 8 | (hs === 3 ? b[p + 2] << 16 : 0)) >> 4; p += hs; if (ln > 131072) oops(); if (lt) { need(1, e); lit.fill(b[p++], 0, ln); } else { need(ln, e); L = b; lp = p; p += ln; ln = p; } }
      else {
        const hs = sf < 2 ? 3 : sf + 2, sb = sf < 2 ? 10 : sf === 2 ? 14 : 18; need(hs, e); const m = (1 << sb) - 1; ln = dv.getUint32(p, true) >>> 4 & m; const cs = sb === 10 ? dv.getUint32(p, true) >>> 14 & m : sb === 14 ? dv.getUint32(p, true) >>> 18 : dv.getUint32(p + 1, true) >>> 14; p += hs; need(cs, e); if (ln > 131072) oops();
        const ce = p + cs; if (lt === 2) huf = tree(ce); else if (!huf) oops(); if (!sf) stream(huf, p, ce, 0, ln); else { need(6, ce); const s1 = dv.getUint16(p, true), s2 = dv.getUint16(p + 2, true), s3 = dv.getUint16(p + 4, true), g = ln + 3 >> 2, a = p + 6, c = a + s1, d = c + s2, f = d + s3; if (f >= ce || g * 3 > ln) oops(); stream(huf, a, c, 0, g); stream(huf, c, d, g, g * 2); stream(huf, d, f, g * 2, g * 3); stream(huf, f, ce, g * 3, ln); } p = ce;
      }
      // sequences
      need(1, e); let ns = b[p++]; if (ns > 127) { if (ns < 255) { need(1, e); ns = (ns - 128 << 8) + b[p++]; } else { need(2, e); ns = dv.getUint16(p, true) + 0x7f00; p += 2; } }
      if (ns) {
        need(1, e); const md = b[p++]; if (md & 3) oops(); for (let i = 0; i < 3; i++) { const k = KINDS[i], m = md >> 6 - i * 2 & 3; if (!m) tabs[i] = k.def; else if (m === 1) { need(1, e); if (b[p] > k.max) oops(); tabs[i] = { al: 0, t: Uint32Array.of(b[p++]) }; } else if (m === 2) tabs[i] = freqs(k.max, k.al, e); else if (!tabs[i]) oops(); }
        const LT = tabs[0].t, OT = tabs[1].t, MT = tabs[2].t, low = p * 8; open(p, e); let ls = back(tabs[0].al), os = back(tabs[1].al), ms = back(tabs[2].al);
        for (let i = ns; i--;) {
          const le = LT[ls], oe = OT[os], me = MT[ms], oc = oe & 255; let off = 2 ** oc + back(oc); const ml = MLB[me & 255] + back(MLX[me & 255]), ll = LLB[le & 255] + back(LLX[le & 255]);
          if (off > 3) { off -= 3; r2 = r1; r1 = r0; r0 = off; } else { if (!ll) off++; if (off === 1) off = r0; else if (off === 2) { off = r1; r1 = r0; r0 = off; } else { off = off === 3 ? r2 : r0 - 1; r2 = r1; r1 = r0; r0 = off; } }
          if (i) { ls = (le >>> 16) + back(le >> 8 & 255); ms = (me >>> 16) + back(me >> 8 & 255); os = (oe >>> 16) + back(oe >> 8 & 255); } if (bp < low || lp + ll > ln || !off || off > q + ll - base0) oops(); room(ll + ml);
          if (ll > 48) { out.set(L.subarray(lp, lp + ll), q); q += ll; lp += ll; } else for (const z = q + ll; q < z;) out[q++] = L[lp++];
          if (ml > 48 && off >= ml) { out.copyWithin(q, q - off, q - off + ml); q += ml; } else for (const z = q + ml; q < z; q++) out[q] = out[q - off];
        }
        if (bp !== low) oops();
      } else if (p !== e) oops();
      room(ln - lp); out.set(L.subarray(lp, ln), q); q += ln - lp; p = e;
    }
    if (fh & 4) { need(4); p += 4; }
  }
  if (q !== size) bad('zstd data is shorter than its level'); return out;
}
