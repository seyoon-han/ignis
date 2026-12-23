// Texture preparation at load time: mip chain and BC7 (mode 6) / BC5 block compression on the GPU.
// The roughness mips absorb the normal variance lost by averaging (Toksvig / LEAN style), so distant bumps read as gloss loss, not shimmer.
struct P { mode: u32, first: u32, pad: vec2u }
@group(0) @binding(0) var<uniform> U: P;
@group(0) @binding(1) var src: texture_2d<f32>;   // mode 0: previous mip or image; compress: the mip to encode
@group(0) @binding(2) var src2: texture_2d<f32>;  // normal image (roughness needs it)
@group(0) @binding(3) var dst: texture_storage_2d<rgba16float, write>;
@group(0) @binding(4) var<storage, read_write> outB: array<u32>;
fn toLin(c: vec3f) -> vec3f { return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045)); }
fn toS(c: vec3f) -> vec3f { return select(1.055 * pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308)); }
// working space: diffuse = linear rgb; normal = mean normal xyz (not renormalised), arm = (alpha^2 mean, metal, -, -)
@compute @workgroup_size(8, 8) fn load(@builtin(global_invocation_id) id: vec3u) { let d = textureDimensions(dst); if (any(id.xy >= d)) { return; } let t = textureLoad(src, id.xy, 0); var o = vec4f(0.0);
  if (U.mode == 0u) { o = vec4f(toLin(t.rgb), 1.0); } else if (U.mode == 1u) { var n = t.xyz * 2.0 - 1.0; if (t.z < 0.004) { n.z = sqrt(max(0.0, 1.0 - dot(n.xy, n.xy))); } /* two-channel files */ o = vec4f(normalize(n), 1.0); } else { let r = t.g * t.g; o = vec4f(r * r, select(t.b, t.r, U.pad.x == 1u), 0.0, 1.0); } textureStore(dst, id.xy, o); }
@compute @workgroup_size(8, 8) fn down(@builtin(global_invocation_id) id: vec3u) { let d = textureDimensions(dst); if (any(id.xy >= d)) { return; } let q = id.xy * 2u; textureStore(dst, id.xy, 0.25 * (textureLoad(src, q, 0) + textureLoad(src, q + vec2u(1u, 0u), 0) + textureLoad(src, q + vec2u(0u, 1u), 0) + textureLoad(src, q + vec2u(1u, 1u), 0))); }
fn fetch(p: vec2u) -> vec4f { let t = textureLoad(src, min(p, textureDimensions(src) - 1u), 0); if (U.mode == 0u) { return vec4f(clamp(toS(t.rgb), vec3f(0.0), vec3f(1.0)), 1.0); } if (U.mode == 1u) { return vec4f(normalize(t.xyz) * 0.5 + 0.5, 1.0); }
  var a2 = t.x; if (U.first == 0u) { let n = textureLoad(src2, min(p, textureDimensions(src2) - 1u), 0).xyz; let l = clamp(length(n), 0.3, 1.0); a2 = min(1.0, a2 + 2.0 * (1.0 - l) / l); } return vec4f(pow(a2, 0.25), t.y, 0.0, 1.0); }
var<private> bw: array<u32, 4>; var<private> bp: u32;
fn put(v: u32, n: u32) { let i = bp >> 5u; let s = bp & 31u; bw[i] |= v << s; if (s + n > 32u) { bw[i + 1u] |= v >> (32u - s); } bp += n; }
const W4 = array<f32, 16>(0.0, 4.0, 9.0, 13.0, 17.0, 21.0, 26.0, 30.0, 34.0, 38.0, 43.0, 47.0, 51.0, 55.0, 60.0, 64.0);
fn quant(c: vec3f) -> vec4u { let v = c * 255.0; var best = vec4u(0u); var be = 1e9; for (var p = 0u; p < 2u; p++) { let q = clamp(round((v - f32(p)) * 0.5), vec3f(0.0), vec3f(127.0)); let e = q * 2.0 + f32(p) - v; let r = dot(e, e) + select(2.0, 0.0, p == 1u); if (r < be) { be = r; best = vec4u(vec3u(q), p); } } return best; }
fn bc7(px: ptr<function, array<vec3f, 16>>) {
  var m = vec3f(0.0); for (var i = 0; i < 16; i++) { m += (*px)[i]; } m /= 16.0; var c0 = vec3f(0.0); var c1 = vec3f(0.0); for (var i = 0; i < 16; i++) { let d = (*px)[i] - m; c0 += d * d; c1 += vec3f(d.x * d.y, d.x * d.z, d.y * d.z); }
  var ax = vec3f(0.9, 1.0, 0.7); for (var k = 0; k < 6; k++) { ax = vec3f(dot(ax, vec3f(c0.x, c1.x, c1.y)), dot(ax, vec3f(c1.x, c0.y, c1.z)), dot(ax, vec3f(c1.y, c1.z, c0.z))); let l = length(ax); if (l < 1e-9) { ax = vec3f(0.577); break; } ax /= l; }
  var lo = 1e9; var hi = -1e9; for (var i = 0; i < 16; i++) { let t = dot((*px)[i] - m, ax); lo = min(lo, t); hi = max(hi, t); } var A = m + ax * lo; var B = m + ax * hi; var idx: array<u32, 16>; var q0: vec4u; var q1: vec4u;
  for (var pass_ = 0; pass_ < 3; pass_++) { q0 = quant(clamp(A, vec3f(0.0), vec3f(1.0))); q1 = quant(clamp(B, vec3f(0.0), vec3f(1.0))); let a = (vec3f(q0.xyz) * 2.0 + f32(q0.w)) / 255.0; let b = (vec3f(q1.xyz) * 2.0 + f32(q1.w)) / 255.0; let d = b - a; let dd = max(dot(d, d), 1e-9); var s00 = 0.0; var s01 = 0.0; var s11 = 0.0; var r0 = vec3f(0.0); var r1 = vec3f(0.0);
    for (var i = 0; i < 16; i++) { let t = clamp(dot((*px)[i] - a, d) / dd, 0.0, 1.0); var k = u32(round(t * 15.0)); idx[i] = k; let w = W4[k] / 64.0; s00 += (1.0 - w) * (1.0 - w); s01 += w * (1.0 - w); s11 += w * w; r0 += (*px)[i] * (1.0 - w); r1 += (*px)[i] * w; }
    let det = s00 * s11 - s01 * s01; if (pass_ == 2 || abs(det) < 1e-5) { break; } A = (r0 * s11 - r1 * s01) / det; B = (r1 * s00 - r0 * s01) / det; }
  if (idx[0] > 7u) { let t = q0; q0 = q1; q1 = t; for (var i = 0; i < 16; i++) { idx[i] = 15u - idx[i]; } }
  put(64u, 7u); put(q0.x, 7u); put(q1.x, 7u); put(q0.y, 7u); put(q1.y, 7u); put(q0.z, 7u); put(q1.z, 7u); put(127u, 7u); put(127u, 7u); put(q0.w, 1u); put(q1.w, 1u); put(idx[0], 3u); for (var i = 1; i < 16; i++) { put(idx[i], 4u); } }
fn bc4(v: ptr<function, array<f32, 16>>) { var lo = 1.0; var hi = 0.0; for (var i = 0; i < 16; i++) { lo = min(lo, (*v)[i]); hi = max(hi, (*v)[i]); } let a = u32(round(clamp(hi, 0.0, 1.0) * 255.0)); let b = u32(round(clamp(lo, 0.0, 1.0) * 255.0)); put(a, 8u); put(b, 8u); let r = max(f32(a) - f32(b), 1e-3); for (var i = 0; i < 16; i++) { let k = u32(round(clamp((f32(a) - (*v)[i] * 255.0) / r, 0.0, 1.0) * 7.0)); var c = select(k + 1u, 1u, k == 7u); if (k == 0u || a == b) { c = 0u; } put(c, 3u); } }
@compute @workgroup_size(8, 8) fn encode(@builtin(global_invocation_id) id: vec3u) { let d = max(textureDimensions(src) / 4u, vec2u(1u)); if (any(id.xy >= d)) { return; } let row = max(64u, d.x * 4u); // words per row, 256-byte aligned
  bw = array<u32, 4>(0u, 0u, 0u, 0u); bp = 0u; if (U.mode == 0u) { var px: array<vec3f, 16>; for (var i = 0u; i < 16u; i++) { px[i] = fetch(id.xy * 4u + vec2u(i & 3u, i >> 2u)).rgb; } bc7(&px); }
  else { var r: array<f32, 16>; var g: array<f32, 16>; for (var i = 0u; i < 16u; i++) { let t = fetch(id.xy * 4u + vec2u(i & 3u, i >> 2u)); r[i] = t.x; g[i] = t.y; } bc4(&r); bc4(&g); }
  let o = id.y * row + id.x * 4u; for (var i = 0u; i < 4u; i++) { outB[o + i] = bw[i]; } }
