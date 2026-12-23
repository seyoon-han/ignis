@group(0) @binding(0) var<uniform> F: Frame;
@group(0) @binding(1) var<storage, read> nodes: array<vec4u>;
@group(0) @binding(2) var<storage, read> tris: array<vec4f>;
@group(0) @binding(3) var<storage, read> attrs: array<vec4u>;
@group(0) @binding(4) var<storage, read> mats: array<Material>;
@group(0) @binding(5) var<storage, read> insts: array<Inst>;
@group(0) @binding(6) var<storage, read> lightTab: array<vec4f>; // alias table over emissive triangles: q, alias, triangle, -
@group(0) @binding(7) var<storage, read> envTab: array<vec4f>;   // alias table over env texels: q, alias, luminance, -
@group(0) @binding(8) var texDiff: texture_2d_array<f32>;
@group(0) @binding(9) var texNor: texture_2d_array<f32>;
@group(0) @binding(10) var texArm: texture_2d_array<f32>;
@group(0) @binding(11) var envTex: texture_2d<f32>;
@group(0) @binding(12) var sAniso: sampler;
@group(0) @binding(13) var sEnv: sampler;
@group(0) @binding(14) var lutE: texture_2d<f32>;
@group(0) @binding(15) var sClamp: sampler;
struct Hit { t: f32, b: vec2f, tri: u32, inst: u32 }
@group(0) @binding(17) var<storage, read> tl: array<vec4f>; // top level BVH2 over the instance boxes, used when there are more than a dozen instances: 2 vec4f per node (lo, left child or instance; hi, 1 = leaf)
// where the point b of triangle tri stood in the picture before: the matrix of that picture, and for bodies (flag bit 2) the corners of that picture
fn prevPoint(ii: u32, tri: u32, b: vec2f) -> vec3f { var q = tri * 3u; if ((insts[ii].flags & 4u) != 0u) { q = (tri - insts[ii].tri + bitcast<u32>(insts[ii].hi.w)) * 3u; } let p = tris[q].xyz; return mul34(insts[ii].prev, p + (tris[q + 1u].xyz - p) * b.x + (tris[q + 2u].xyz - p) * b.y); }
// --- images of a material, alpha ---
struct Tc { uv: vec2f, x: vec2f, y: vec2f } // coordinates with their change per pixel
fn place(M: Material, k: u32, a: Tc, b: Tc) -> Tc { if ((M.bits & MB_XF) == 0u) { return a; } let r = mats[M.xf + k]; var t = a; if (r.kind == 1u) { t = b; } let m = mat2x2f(r.base.x, r.emissive.x, r.base.y, r.emissive.y); return Tc(m * t.uv + vec2f(r.base.z, r.emissive.z), m * t.x, m * t.y); }
fn col8(v: u32) -> vec4f { let c = unpack4x8unorm(v); return vec4f(c.rgb * c.rgb, c.a); }
// ray cone: width of the ray where it starts and how much it widens per metre; the caller of traceRay sets it, it picks the mip level of the alpha
var<private> cone: vec2f;
fn alphaAt(ti: u32, ii: u32, M: Material, b: vec2f, w: f32) -> f32 {
  let q = ti * 3u; let A1 = bitcast<vec4f>(attrs[q + 1u]); let r = attrs[q + 2u]; let A2 = bitcast<vec2f>(r.xy); let c = vec3u(attrs[q].w, r.zw); let bw = vec3f(1.0 - b.x - b.y, b); var a = unpack2x16float(M.op).x; let two = (M.bits & MB_TWO) != 0u; if (!two && any(c != vec3u(0xffffffffu))) { a *= dot(vec3f(c >> vec3u(24u)), bw) / 255.0; } if (M.diff < 0) { return a; }
  var t = Tc(A1.xy * bw.x + A1.zw * bw.y + A2 * bw.z, vec2f(0.0), vec2f(0.0)); if ((M.bits & MB_XF) != 0u) { var u = t; if (two) { u.uv = unpack2x16float(c.x) * bw.x + unpack2x16float(c.y) * bw.y + unpack2x16float(c.z) * bw.z; } t = place(M, 0u, t, u); }
  var lod = 0.0; if (w > 0.0) { let d1 = A1.zw - A1.xy; let d2 = A2 - A1.xy; let v0 = tris[q].xyz; let m = insts[ii].m; let ar = length(cross(mul33(m, tris[q + 1u].xyz - v0), mul33(m, tris[q + 2u].xyz - v0))); lod = log2(max(w * sqrt(abs(d1.x * d2.y - d1.y * d2.x) / max(ar, 1e-20)) * f32(textureDimensions(texDiff).x), 1.0)); }
  return a * textureSampleLevel(texDiff, sAniso, t.uv, M.diff, lod).a; }
// is there something at this point of a cut-out (against the cutoff) or a blended surface (by chance, as often as its alpha says)?
fn solidAt(ti: u32, ii: u32, b: vec2f, t: f32) -> bool { let M = mats[bitcast<u32>(tris[ti * 3u].w)]; let a = alphaAt(ti, ii, M, b, cone.x + cone.y * t); if ((M.bits & MB_CUT) != 0u) { return a * 255.0 >= f32((M.bits >> 12u) & 255u); } return rnd() < a; }
fn s8(v: u32, i: u32) -> i32 { return extractBits(i32(v), i * 8u, 8u); }
fn u8x4(v: u32) -> vec4f { return vec4f(vec4u(v, v >> 8u, v >> 16u, v >> 24u) & vec4u(255u)); }
override USE_TLAS: bool = false; // set at pipeline creation: the instance tree is only walked when the world has more than a dozen instances; otherwise the plain list is as fast
