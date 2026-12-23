// Decoder for EXT_meshopt_compression / KHR_meshopt_compression buffer views: vertex codec v0 and v1, triangle codec, index sequence codec, and the four filters.
// decodeMeshopt(src: Uint8Array, count, stride, mode, filter) -> Uint8Array of count * stride bytes. Bad data throws an Error; the output size is checked against the input size before anything is allocated.
const bad = (m) => new Error(`meshopt: ${m}`), f = Math.fround, LE = new Uint8Array(new Uint32Array([1]).buffer)[0] === 1;
export function decodeMeshopt(src, count, stride, mode = 'ATTRIBUTES', filter = 'NONE') {
  if (!Number.isInteger(count) || count < 0 || !Number.isInteger(stride) || stride <= 0) throw bad('bad count or stride'); if (!LE) throw bad('needs a little-endian machine'); if (!src.length) throw bad('no data'); filter ||= 'NONE';
  if (mode === 'ATTRIBUTES') { const out = vertices(src, count, stride); if (filter !== 'NONE') unfilter(out, count, stride, filter); return out; }
  if (mode !== 'TRIANGLES' && mode !== 'INDICES') throw bad(`unknown mode ${mode}`); if (filter !== 'NONE') throw bad(`filter ${filter} on indices`); if (stride !== 2 && stride !== 4) throw bad('index stride must be 2 or 4');
  return mode === 'TRIANGLES' ? triangles(src, count, stride) : sequence(src, count, stride);
}
// --- vertex codec: blocks of up to 256 vertices, one plane per byte of the vertex, 16 values per group with 0/1/2/4/8 bits each (all ones = the value follows as a full byte)
const BITS = [[0, 2, 4, 8], [0, 1, 2, 4], [1, 2, 4, 8]];
function vertices(src, count, stride) {
  if (stride > 256 || stride & 3) throw bad('vertex stride must be a multiple of 4, at most 256'); const ver = src[0] & 15; if ((src[0] & 0xf0) !== 0xa0 || ver > 1) throw bad('not a vertex stream');
  const tail = stride + (ver ? stride >> 2 : 0), pad = Math.max(tail, ver ? 24 : 32), end = src.length - pad, BL = Math.min((8192 / stride) & ~15, 256); if (end < 1) throw bad('data is cut');
  const full = Math.floor(count / BL), rest = count % BL, head = (n) => (ver ? stride >> 2 : stride * ((((n + 15) >> 4) + 3) >> 2)); if (full * head(BL) + (rest ? head(rest) : 0) > end - 1) throw bad('count is larger than the data allows');
  const out = new Uint8Array(count * stride), last = src.slice(src.length - tail, src.length - tail + stride), chan = src.subarray(src.length - tail + stride), p = new Uint8Array(1024); let o = 1;
  const plane = (at, n, bits) => { // n values rounded up to groups of 16; the reads past the end of the groups stay inside the tail (at least 24 bytes)
    const groups = (n + 15) >> 4, h = o; o += (groups + 3) >> 2; if (o > end) throw bad('data is cut');
    for (let g = 0; g < groups; g++, at += 16) { const b = bits[(src[h + (g >> 2)] >> ((g & 3) * 2)) & 3]; if (o + 24 > src.length) throw bad('data is cut');
      if (b === 0) p.fill(0, at, at + 16); else if (b === 8) { for (let i = 0; i < 16; i++) p[at + i] = src[o + i]; o += 16; }
      else { let v = o + b * 2, k = at; const m = (1 << b) - 1;
        if (b === 1) for (let i = 0; i < 2; i++) { const x = src[o + i]; for (let s = 0; s < 8; s++) p[k++] = (x >> s) & 1 ? src[v++] : 0; }
        else for (let i = 0; i < b * 2; i++) { const x = src[o + i]; for (let s = 8 - b; s >= 0; s -= b) { const e = (x >> s) & m; p[k++] = e === m ? src[v++] : e; } }
        o = v; if (o > end) throw bad('data is cut'); } } };
  for (let v0 = 0; v0 < count; v0 += BL) { const n = Math.min(BL, count - v0), base = v0 * stride, ctl = o; if (ver) { o += stride >> 2; if (o > end) throw bad('data is cut'); }
    for (let k = 0; k < stride; k += 4) { const c = ver ? src[ctl + (k >> 2)] : 0;
      for (let j = 0; j < 4; j++) { const t = (c >> (j * 2)) & 3, at = j * 256; if (t === 3) { if (o + n > end) throw bad('data is cut'); p.set(src.subarray(o, o + n), at); o += n; } else if (t === 2) p.fill(0, at, at + n); else plane(at, n, ver ? BITS[1 + t] : BITS[0]); }
      const ch = ver ? chan[k >> 2] : 0, type = ch & 3; let q = base + k;
      if (type === 0) for (let j = 0; j < 4; j++) { let a = last[k + j], w = q + j; for (let i = j * 256, e = i + n; i < e; i++, w += stride) { const x = p[i]; a = (a + ((x >> 1) ^ -(x & 1))) & 255; out[w] = a; } last[k + j] = a; }
      else if (type === 1) for (let j = 0; j < 4; j += 2) { let a = last[k + j] | (last[k + j + 1] << 8), w = q + j; for (let i = j * 256, e = i + n; i < e; i++, w += stride) { const x = p[i] | (p[i + 256] << 8); a = (a + ((x >> 1) ^ -(x & 1))) & 65535; out[w] = a; out[w + 1] = a >> 8; } last[k + j] = a; last[k + j + 1] = a >> 8; }
      else if (type === 2) { const r = ch >> 4; let a = last[k] | (last[k + 1] << 8) | (last[k + 2] << 16) | (last[k + 3] << 24); for (let i = 0; i < n; i++, q += stride) { const x = p[i] | (p[i + 256] << 8) | (p[i + 512] << 16) | (p[i + 768] << 24); a ^= r ? (x >>> r) | (x << (32 - r)) : x; out[q] = a; out[q + 1] = a >> 8; out[q + 2] = a >> 16; out[q + 3] = a >> 24; } last[k] = a; last[k + 1] = a >> 8; last[k + 2] = a >> 16; last[k + 3] = a >> 24; }
      else throw bad('unknown channel type'); } }
  if (o !== end) throw bad('data does not end where it should'); return out;
}
// --- triangle codec: one code byte per triangle, 16 recent edges and 16 recent vertices, explicit indices as variable-length deltas
function triangles(src, count, stride) {
  if (count % 3) throw bad('triangle index count is not a multiple of 3'); const ver = src[0] & 15, nt = count / 3, end = src.length - 16; if ((src[0] & 0xf0) !== 0xe0 || ver > 1) throw bad('not a triangle stream'); if (1 + nt > end) throw bad('count is larger than the data allows');
  const out = stride === 2 ? new Uint16Array(count) : new Uint32Array(count), E = new Uint32Array(32).fill(-1), V = new Uint32Array(16).fill(-1), fm = ver ? 13 : 15; let eo = 0, vo = 0, next = 0, last = 0, o = 1 + nt;
  const edge = (a, b) => { E[eo * 2] = a; E[eo * 2 + 1] = b; eo = (eo + 1) & 15; }, vert = (a) => { V[vo] = a; vo = (vo + 1) & 15; };
  const read = () => { let v = 0, s = 0, x; do { if (s > 28 || o >= src.length) throw bad('bad index'); x = src[o++]; v |= (x & 127) << s; s += 7; } while (x & 128); return last = (last + ((v >>> 1) ^ -(v & 1))) >>> 0; };
  for (let i = 0, w = 0; i < nt; i++, w += 3) { if (o > end) throw bad('data is cut'); const t = src[1 + i]; let a, b, c;
    if (t < 0xf0) { const e = ((eo - 1 - (t >> 4)) & 15) * 2, k = t & 15; a = E[e]; b = E[e + 1];
      if (k === 0) { c = next++; vert(c); } else if (k < fm) c = V[(vo - 1 - k) & 15]; else { c = k === 15 ? read() : (last = (last + (k === 13 ? -1 : 1)) >>> 0); vert(c); } edge(c, b); edge(a, c); }
    else { const x = t < 0xfe ? src[end + (t & 15)] : src[o++], B = x >> 4, C = x & 15; let far = t === 0xff, nb = B === 0, nc = C === 0;
      if (t >= 0xfe) { if (x === 0) next = 0; } a = far ? 0 : next++; b = nb ? next++ : V[(vo - B) & 15]; c = nc ? next++ : V[(vo - C) & 15];
      if (t >= 0xfe) { if (far) a = read(); if (B === 15) { b = read(); nb = true; } if (C === 15) { c = read(); nc = true; } } vert(a); if (nb) vert(b); if (nc) vert(c); edge(b, a); edge(c, b); edge(a, c); }
    out[w] = a; out[w + 1] = b; out[w + 2] = c; }
  if (o !== end) throw bad('data does not end where it should'); return new Uint8Array(out.buffer);
}
// --- index sequence codec: deltas against one of two running values
function sequence(src, count, stride) {
  const end = src.length - 4; if ((src[0] & 0xf0) !== 0xd0 || (src[0] & 15) > 1) throw bad('not an index stream'); if (1 + count > end) throw bad('count is larger than the data allows'); const out = stride === 2 ? new Uint16Array(count) : new Uint32Array(count), L = [0, 0]; let o = 1;
  for (let i = 0; i < count; i++) { if (o >= end) throw bad('data is cut'); let v = 0, s = 0, x; do { if (s > 28 || o >= src.length) throw bad('bad index'); x = src[o++]; v |= (x & 127) << s; s += 7; } while (x & 128); const k = v & 1; v >>>= 1; out[i] = L[k] = (L[k] + ((v >>> 1) ^ -(v & 1))) >>> 0; }
  if (o !== end) throw bad('data does not end where it should'); return new Uint8Array(out.buffer);
}
// --- filters, in place. 32-bit float steps in the order the usual SIMD decoder takes them, rounded by adding 1.5 * 2^23, so that the last bit agrees
function unfilter(out, count, stride, name) {
  const n4 = count * 4, B = out.buffer, rnd = (x) => f(x + 12582912) - 12582912;
  if (name === 'OCTAHEDRAL') { if (stride !== 4 && stride !== 8) throw bad('OCTAHEDRAL needs a stride of 4 or 8'); const d = stride === 4 ? new Int8Array(B) : new Int16Array(B), M = stride === 4 ? 127 : 32767;
    for (let i = 0; i < n4; i += 4) { let x = d[i], y = d[i + 1]; const z = d[i + 2] - Math.abs(x) - Math.abs(y), t = z < 0 ? z : 0; x += x >= 0 ? t : -t; y += y >= 0 ? t : -t; const l = f(Math.sqrt(f(f(x * x) + f(f(y * y) + f(z * z))))), s = f(M / l); d[i] = rnd(f(x * s)); d[i + 1] = rnd(f(y * s)); d[i + 2] = rnd(f(z * s)); } }
  else if (name === 'QUATERNION') { if (stride !== 8) throw bad('QUATERNION needs a stride of 8'); const d = new Int16Array(B), S = f(32767 / f(Math.sqrt(2)));
    for (let i = 0; i < n4; i += 4) { const q = d[i + 3], m = q | 3, s = f(S / m), X = d[i], Y = d[i + 1], Z = d[i + 2], ww = f(f(2 * m * m) - f(f(X * X) + f(f(Y * Y) + f(Z * Z)))), x = f(X * s), y = f(Y * s), z = f(Z * s), w = f(f(Math.sqrt(ww > 0 ? ww : 0)) * s); d[i + ((q + 1) & 3)] = rnd(x); d[i + ((q + 2) & 3)] = rnd(y); d[i + ((q + 3) & 3)] = rnd(z); d[i + (q & 3)] = rnd(w); } }
  else if (name === 'EXPONENTIAL') { const d = new Int32Array(B), F = new Float32Array(B), P = new Float64Array(256); for (let e = 0; e < 256; e++) P[e] = 2 ** ((e << 24) >> 24); for (let i = 0; i < d.length; i++) { const v = d[i]; F[i] = ((v << 8) >> 8) * P[v >>> 24]; } }
  else if (name === 'COLOR') { if (stride !== 4 && stride !== 8) throw bad('COLOR needs a stride of 4 or 8'); const S = stride === 4 ? new Int8Array(B) : new Int16Array(B), U = stride === 4 ? new Uint8Array(B) : new Uint16Array(B), M = stride === 4 ? 255 : 65535;
    for (let i = 0; i < n4; i += 4) { const y = U[i], co = S[i + 1], cg = S[i + 2]; let a = U[i + 3], m = a; m |= m >> 1; m |= m >> 2; m |= m >> 4; m |= m >> 8; const s = f(M / m); a = ((a << 1) & m) | (a & 1); U[i] = rnd(f((y + co - cg) * s)); U[i + 1] = rnd(f((y + cg) * s)); U[i + 2] = rnd(f((y - co - cg) * s)); U[i + 3] = rnd(f(a * s)); } }
  else throw bad(`unknown filter ${name}`);
}
