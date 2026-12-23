struct T { exposure: f32, kind: u32, bloom: f32, vignette: f32, res: vec2u, frame: u32, sharp: f32 }
@group(0) @binding(0) var<uniform> U: T;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var dst: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(3) var bloomT: texture_2d<f32>;
@group(0) @binding(4) var sL: sampler;
@group(0) @binding(5) var<storage, read> X: array<f32, 8>; // exposure in stops first (exposure.wgsl)
var<private> EX: f32;
fn toSrgb(c: vec3f) -> vec3f { return select(1.055 * pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308)); }
// AgX (Troy Sobotka), polynomial fit of the default contrast curve by Benjamin Wrensch; kind 2 adds the "medium high contrast"-like look
fn agx(v0: vec3f) -> vec3f {
  let m = mat3x3f(0.842479062253094, 0.0423282422610123, 0.0423756549057051, 0.0784335999999992, 0.878468636469772, 0.0784336, 0.0792237451477643, 0.0791661274605434, 0.879142973793104); let lo = -12.47393; let hi = 4.026069;
  var v = m * max(v0, vec3f(1e-10)); v = (clamp(log2(v), vec3f(lo), vec3f(hi)) - lo) / (hi - lo); let x2 = v * v; let x4 = x2 * x2; v = 15.5 * x4 * x2 - 40.14 * x4 * v + 31.96 * x4 - 6.868 * x2 * v + 0.4298 * x2 + 0.1191 * v - 0.00232;
  if (U.kind == 2u) { let l = dot(v, vec3f(0.2126, 0.7152, 0.0722)); v = pow(max(v, vec3f(0.0)), vec3f(1.18)); let l2 = dot(v, vec3f(0.2126, 0.7152, 0.0722)); v = l2 + 1.12 * (v - l2); _ = l; }
  let mi = mat3x3f(1.19687900512017, -0.0528968517574562, -0.0529716355144438, -0.0980208811401368, 1.15190312990417, -0.0980434501171241, -0.0990297440797205, -0.0989611768448433, 1.15107367264116); return clamp(mi * v, vec3f(0.0), vec3f(1.0)); // display-encoded already (sRGB-like 2.2)
}
// The kit's own curve (kind 4): one curve for the strength of the light, its hue held in OKLab. Channel by channel, a curve turns bright orange yellow and bright grass white; here a colour only pales as it gets very bright.
fn cbrt(v: vec3f) -> vec3f { return pow(max(v, vec3f(0.0)), vec3f(1.0 / 3.0)); }
fn natural(c0: vec3f) -> vec3f {
  let c = max(c0, vec3f(0.0)); let q = c * c; let n = max(dot(q, c) / max(q.x + q.y + q.z, 1e-12), 1e-6); // strength: close to the largest channel, but smooth
  var y = 0.18 * pow(n / 0.18, 1.12); if (y > 0.4) { let t = (y - 0.4) / 0.6; y = min(0.4 + 0.6 * t * (1.0 + t / 1600.0) / (1.0 + t), 1.0); } /* a long shoulder: seven stops over grey until white */ var s = clamp((log2(n) + 2.0) / 6.0, 0.0, 1.0); s = s * s * (3.0 - 2.0 * s) * 0.9; let r = c * (y / n);
  let m = cbrt(mat3x3f(0.4122214708, 0.2119034982, 0.0883024619, 0.5363325363, 0.6806995451, 0.2817188376, 0.0514459929, 0.1073969566, 0.6299787005) * r); var k = mat3x3f(0.2104542553, 1.9779984951, 0.0259040371, 0.7936177850, -2.4285922050, 0.7827717662, -0.0040720468, 0.4505937099, -0.8086757660) * m;
  k = vec3f(mix(k.x, max(k.x, pow(y, 1.0 / 3.0)), s), k.yz * (0.93 * (1.0 - s))); let l = mat3x3f(1.0, 1.0, 1.0, 0.3963377774, -0.1055613458, -0.0894841775, 0.2158037573, -0.0638541728, -1.2914855480) * k;
  var o = mat3x3f(4.0767416621, -1.2684380046, -0.0041960863, -3.3077115913, 2.6097574011, -0.7034186147, 0.2309699292, -0.3413193965, 1.7076147010) * (l * l * l); let Y = clamp(dot(o, vec3f(0.2126, 0.7152, 0.0722)), 0.0, 1.0); let hi = max(o.x, max(o.y, o.z)); let lo = min(o.x, min(o.y, o.z)); var g = 1.0; if (hi > 1.0) { g = min(g, (1.0 - Y) / max(hi - Y, 1e-6)); } if (lo < 0.0) { g = min(g, Y / max(Y - lo, 1e-6)); } // back into the screen's range towards grey of the same brightness
  return toSrgb(clamp(Y + (o - Y) * g, vec3f(0.0), vec3f(1.0))); }
fn hash(p: vec2u) -> f32 { var v = p.x * 1664525u + p.y * 1013904223u + U.frame * 69069u; v ^= v >> 16u; v *= 0x7feb352du; v ^= v >> 15u; v *= 0x846ca68bu; v ^= v >> 16u; return f32(v >> 8u) * 5.9604645e-8; }
fn cmp(p: vec2i) -> vec3f { let c = textureLoad(src, clamp(p, vec2i(0), vec2i(U.res) - 1), 0).rgb * EX; return c / (1.0 + max(c.r, max(c.g, c.b))); }
fn sharpen(p: vec2i) -> vec3f { // contrast-limited sharpening (after AMD's RCAS) on range-compressed colour
  let e = cmp(p); let b = cmp(p + vec2i(0, -1)); let d = cmp(p + vec2i(-1, 0)); let f = cmp(p + vec2i(1, 0)); let h = cmp(p + vec2i(0, 1)); let mn = min(min(b, d), min(f, h)); let mx = max(max(b, d), max(f, h)); let l = max(-mn / (4.0 * mx + 1e-5), (mx - 1.0) / (4.0 - 4.0 * mn + 1e-5)); let w = max(-0.1875, min(max(l.r, max(l.g, l.b)), 0.0)) * U.sharp;
  let o = clamp((w * (b + d + f + h) + e) / (4.0 * w + 1.0), vec3f(0.0), vec3f(0.9999)); return o / (1.0 - max(o.r, max(o.g, o.b))) / EX; }
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) { if (any(id.xy >= U.res)) { return; } EX = exp2(X[0]); var c = textureLoad(src, id.xy, 0).rgb; if (U.sharp > 0.0) { c = sharpen(vec2i(id.xy)); } let uv = (vec2f(id.xy) + 0.5) / vec2f(U.res);
  if (U.bloom > 0.0) { c = mix(c, textureSampleLevel(bloomT, sL, uv, 0.0).rgb, U.bloom); } c *= EX; if (U.vignette > 0.0) { let q = (uv - 0.5) * vec2f(f32(U.res.x) / f32(U.res.y), 1.0); c *= 1.0 / pow(1.0 + U.vignette * dot(q, q), 2.0); }
  var o: vec3f; if (U.kind == 0u) { o = toSrgb(clamp(c, vec3f(0.0), vec3f(1.0))); } else if (U.kind == 3u) { o = clamp(c, vec3f(0.0), vec3f(1.0)); } else if (U.kind == 4u) { o = natural(c); } else { o = agx(c); } textureStore(dst, id.xy, vec4f(o + (hash(id.xy) - 0.5) / 255.0, 1.0)); }
