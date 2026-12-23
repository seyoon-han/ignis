// Moving bodies, one pass: corners (morph targets + bones), triangles, boxes of the ray tree. Every workgroup takes one entry of `chunks`: up to 64 corners, triangles or nodes of one body.
struct Body { pal: u32, vert: u32, nv: u32, out: u32, morph: u32, act: u32, nact: u32, ps: f32, ns: f32, index: u32, ntri: u32, tri: u32, prev: u32, flags: u32, node: u32, area: f32 }
struct Job { first: u32 }
@group(0) @binding(0) var<uniform> J: Job;
@group(0) @binding(1) var<storage, read> bodies: array<Body>;
@group(0) @binding(2) var<storage, read> chunks: array<vec2u>;
@group(0) @binding(3) var<storage, read> pal: array<vec4f>; // bone matrices, 3 rows each; then the active morph targets: number (bits), weight
@group(0) @binding(4) var<storage, read> verts: array<vec4u>;
@group(0) @binding(5) var<storage, read> morph: array<u32>;
@group(0) @binding(6) var<storage, read_write> sk: array<vec4u>; // corners of this picture: position, octahedral normal
@group(0) @binding(7) var<storage, read> index: array<u32>;
@group(0) @binding(8) var<storage, read_write> tris: array<vec4u>;
@group(0) @binding(9) var<storage, read_write> attrs: array<vec4u>;
@group(0) @binding(10) var<storage, read_write> nodes: array<vec4u>;
@group(0) @binding(11) var<storage, read_write> area: array<atomic<u32>>;
fn octDec(p: u32) -> vec3f { let e = max(vec2f(vec2i(i32(p << 16u) >> 16u, i32(p) >> 16u)) / 32767.0, vec2f(-1.0)); var v = vec3f(e, 1.0 - abs(e.x) - abs(e.y)); if (v.z < 0.0) { let s = select(vec2f(-1.0), vec2f(1.0), v.xy >= vec2f(0.0)); v = vec3f((1.0 - abs(v.yx)) * s, v.z); } return normalize(v); }
fn octEnc(n: vec3f) -> u32 { let l = abs(n.x) + abs(n.y) + abs(n.z); var e = n.xy / l; if (n.z < 0.0) { let s = select(vec2f(-1.0), vec2f(1.0), e >= vec2f(0.0)); e = (1.0 - abs(e.yx)) * s; } let q = vec2i(round(clamp(e, vec2f(-1.0), vec2f(1.0)) * 32767.0)); return (u32(q.x) & 0xffffu) | (u32(q.y) << 16u); }
fn lo16(v: u32) -> f32 { return f32(i32(v << 16u) >> 16u); }
fn hi16(v: u32) -> f32 { return f32(i32(v) >> 16u); }
@compute @workgroup_size(64) fn corners(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_index) l: u32) {
  let c = chunks[J.first + w.x]; if (l >= (c.x >> 24u)) { return; } let B = bodies[c.x & 0xffffffu]; let v = c.y + l; let a = verts[(B.vert + v) * 2u]; let j = verts[(B.vert + v) * 2u + 1u]; var p = bitcast<vec3f>(a.xyz); var n = octDec(a.w);
  for (var k = 0u; k < B.nact; k++) { let t = pal[B.act + k]; let o = B.morph + (bitcast<u32>(t.x) * B.nv + v) * 3u; let m0 = morph[o]; let m1 = morph[o + 1u]; let m2 = morph[o + 2u]; p += vec3f(lo16(m0), hi16(m0), lo16(m1)) * (B.ps * t.y); n += vec3f(hi16(m1), lo16(m2), hi16(m2)) * (B.ns * t.y); }
  let ix = vec4u(j.x & 0xffffu, j.x >> 16u, j.y & 0xffffu, j.y >> 16u) * 3u + B.pal; let wt = vec4f(vec4u(j.z & 0xffffu, j.z >> 16u, j.w & 0xffffu, j.w >> 16u)) / 65535.0;
  var r0 = pal[ix.x] * wt.x; var r1 = pal[ix.x + 1u] * wt.x; var r2 = pal[ix.x + 2u] * wt.x; for (var k = 1u; k < 4u; k++) { if (wt[k] > 0.0) { r0 += pal[ix[k]] * wt[k]; r1 += pal[ix[k] + 1u] * wt[k]; r2 += pal[ix[k] + 2u] * wt[k]; } }
  let P = vec4f(p, 1.0); var N = vec3f(dot(cross(r1.xyz, r2.xyz), n), dot(cross(r2.xyz, r0.xyz), n), dot(cross(r0.xyz, r1.xyz), n)); if (dot(r0.xyz, cross(r1.xyz, r2.xyz)) < 0.0) { N = -N; } if (!(dot(N, N) > 1e-30)) { N = vec3f(0.0, 1.0, 0.0); }
  sk[B.out + v] = vec4u(bitcast<vec3u>(vec3f(dot(r0, P), dot(r1, P), dot(r2, P))), octEnc(normalize(N)));
}
@compute @workgroup_size(64) fn triangles(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_index) l: u32) {
  let c = chunks[J.first + w.x]; if (l >= (c.x >> 24u)) { return; } let B = bodies[c.x & 0xffffffu]; let t = c.y + l; let q = (B.tri + t) * 3u; let pq = (B.prev + t) * 3u; var n: vec3u;
  for (var k = 0u; k < 3u; k++) { let s = sk[B.out + index[B.index + t * 3u + k]]; let old = tris[q + k]; tris[pq + k] = vec4u(select(old.xyz, s.xyz, (B.flags & 1u) != 0u), 0u); tris[q + k] = vec4u(s.xyz, old.w); n[k] = s.w; }
  attrs[q] = vec4u(n, attrs[q].w);
}
fn by(v: u32, i: u32) -> u32 { return (v >> (i * 8u)) & 255u; }
// box of a node from its own (already refitted) children
fn nodeBox(a: u32, lo: ptr<function, vec3f>, hi: ptr<function, vec3f>) { let n0 = nodes[a]; let n1 = nodes[a + 1u]; let n2 = nodes[a + 2u]; let n3 = nodes[a + 3u]; let n4 = nodes[a + 4u]; var l = vec3u(255u); var h = vec3u(0u);
  for (var s = 0u; s < 8u; s++) { let k = s >> 2u; let i = s & 3u; if (by(n1[2u + k], i) == 0u) { continue; } l = min(l, vec3u(by(n2[k], i), by(n2[2u + k], i), by(n3[k], i))); h = max(h, vec3u(by(n3[2u + k], i), by(n4[k], i), by(n4[2u + k], i))); }
  let e = exp2(vec3f(vec3i(i32(n0.w << 24u) >> 24u, i32(n0.w << 16u) >> 24u, i32(n0.w << 8u) >> 24u))); let p = bitcast<vec3f>(n0.xyz); *lo = p + vec3f(l) * e; *hi = p + vec3f(h) * e; }
@compute @workgroup_size(64) fn refit(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_index) l: u32) {
  let c = chunks[J.first + w.x]; if (l >= (c.x >> 24u)) { return; } let bi = c.x & 0xffffffu; let B = bodies[bi]; let node = c.y + l; let a = (B.node + node) * 5u; let n0 = nodes[a]; let n1 = nodes[a + 1u]; let imask = n0.w >> 24u; var clo: array<vec3f, 8>; var chi: array<vec3f, 8>; var ulo = vec3f(1e30); var uhi = vec3f(-1e30);
  for (var s = 0u; s < 8u; s++) { let m = by(n1[2u + (s >> 2u)], s & 3u); if (m == 0u) { continue; } var lo = vec3f(1e30); var hi = vec3f(-1e30);
    if ((m & (m << 1u) & 0x10u) != 0u) { nodeBox((B.node + n1.x + countOneBits(imask & ((1u << s) - 1u))) * 5u, &lo, &hi); }
    else { let f = (B.tri + n1.y + (m & 31u)) * 3u; for (var k = 0u; k < countOneBits(m >> 5u) * 3u; k++) { let p = bitcast<vec3f>(tris[f + k].xyz); lo = min(lo, p); hi = max(hi, p); } }
    clo[s] = lo; chi[s] = hi; ulo = min(ulo, lo); uhi = max(uhi, hi); }
  let pad = max(abs(ulo), abs(uhi)) * 2.4e-7; ulo -= pad; uhi += pad; let ext = max(uhi - ulo, vec3f(1e-9)); let ei = clamp(vec3i(ceil(log2(ext / 253.0))), vec3i(-126), vec3i(127)); let k = exp2(-vec3f(ei)); var q: array<vec2u, 6>;
  for (var s = 0u; s < 8u; s++) { if (by(n1[2u + (s >> 2u)], s & 3u) == 0u) { continue; } let lo = vec3u(clamp(floor((clo[s] - ulo) * k - 0.02), vec3f(0.0), vec3f(255.0))); let hi = vec3u(clamp(ceil((chi[s] - ulo) * k + 0.02), vec3f(0.0), vec3f(255.0))); let sh = (s & 3u) * 8u; for (var r = 0u; r < 3u; r++) { q[r][s >> 2u] |= lo[r] << sh; q[r + 3u][s >> 2u] |= hi[r] << sh; } }
  let eu = vec3u(ei) & vec3u(255u); nodes[a] = vec4u(bitcast<vec3u>(ulo), eu.x | (eu.y << 8u) | (eu.z << 16u) | (imask << 24u)); nodes[a + 2u] = vec4u(q[0], q[1]); nodes[a + 3u] = vec4u(q[2], q[3]); nodes[a + 4u] = vec4u(q[4], q[5]);
  let ar = u32(min((ext.x * ext.y + ext.y * ext.z + ext.z * ext.x) * B.area, 4e8)); atomicAdd(&area[bi * 2u], ar); if (node == 0u) { atomicStore(&area[bi * 2u + 1u], ar); }
}
