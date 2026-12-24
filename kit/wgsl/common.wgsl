const PI = 3.14159265359; const INV_PI = 0.31830988618; const NOHIT = 0xffffffffu;
// Who meets what (bits of the ray mask, scene.js instMask): bit 0 solid, bit 1 glass, bit 2 solid but not for the camera (hidden objects, coarse stand-ins of cluster-LOD meshes), bit 4 bodies and cut-outs (every route traces them exactly), bit 5 the same but not for the camera, and blended surfaces (the camera gets those in the blending pass).
const MASK_GLASS = 2u; const MASK_OPAQUE = 53u; const MASK_ALL = 55u; const MASK_PRIMARY = 19u; const MASK_STILL = 5u /* what the distance field holds */; const MASK_EXACT = 48u /* its rays test these themselves */;
struct Portal { o: vec4f, u: vec4f, v: vec4f, n: vec4f, lo: vec4f, hi: vec4f } // an opening the sky shines through into a room: corner, edges (w = 1 / length), normal into the room; lo, hi: the room it belongs to
struct Cam { pos: vec4f, right: vec4f, up: vec4f, fwd: vec4f } // right/up are scaled by tan(fov/2) (right also by aspect); fwd is unit
struct Frame {
  cam: Cam, prev: Cam,
  jitter: vec4f,        // xy current jitter, zw previous jitter, in pixels, -0.5..0.5
  res: vec4u,           // width, height, frame index, seed
  sun: vec4f,           // direction to the sun, cos of its angular radius
  sunE: vec4f,          // irradiance on a plane facing the sun, 1 / solid angle
  opt: vec4f,           // texture footprint scale, max bounces, firefly clamp (0 = off), exposure
  opt2: vec4u,          // flags, portal count, light count, instance count
  opt3: vec4f,          // total light power, env mean luminance (for the alias pdf), sky candidates, lamp candidates
  portal: array<Portal, 4>,
  dbg: vec4f,           // denoiser: anti-lag threshold, firefly limit, specular normal cone, specular footprint
  rs: vec4f,            // reservoirs: history limit, neighbours
  res2: vec4u,          // size of the previous picture (xy), output size (zw)
  sky: vec4f,           // sky radiance scale rgb, near plane distance
  lodv: vec4u,          // x: 1 when cluster LOD surfaces are in the picture; rays start above those by the larger of y (error of their stand-in in the ray tree, m) and distance * z (error of the visible cut)
}
const F_REF = 1u; const F_SIMPLE = 2u; const F_WHITE = 4u; const F_ENVONLY = 8u; const F_NOSUN = 16u; const F_CACHE = 32u; const F_HALTON = 64u; const F_RESTIR = 512u; const F_BLENDS = 1024u; const F_LOTS = 4194304u; /* for tests: no certain end of a path in rooms; bits 20 and 21: so many bounces more before it */ const F_ASKSUN = 8388608u; /* for tests: the sun is asked everywhere */ const F_PATCH = 2048u; /* sun_points.wgsl runs in this picture */
// kind: 0 solid, 1 glass, 2 thin glass
struct Material { base: vec3f, kind: u32, emissive: vec3f, rough: f32, metal: f32, ior: f32, diff: i32, nor: i32, arm: i32, op: u32, bits: u32, xf: u32 }
// op: opacity and strength of the normal map as two halves. bits: 0-11 layer of the emissive image + 1 (in texDiff), 12-19 cutoff, then the flags, 24-31 mean of the emissive image (square root). xf: four records in the same array, one per image (base, normal, arm, emissive):
// base and emissive = the two rows of its UV transform, kind = UV set
const MB_CUT = 1u << 20u; const MB_BLEND = 1u << 21u; const MB_TWO = 1u << 22u; const MB_XF = 1u << 23u;
fn e5enc(c: vec3f) -> u32 { let v = clamp(c, vec3f(0.0), vec3f(65408.0)); let m = max(v.x, max(v.y, v.z)); var e = max(-16.0, floor(log2(max(m, 1e-9)))) + 16.0; var d = exp2(e - 24.0); if (floor(m / d + 0.5) >= 512.0) { d *= 2.0; e += 1.0; } let q = vec3u(floor(v / d + 0.5)); return q.x | (q.y << 9u) | (q.z << 18u) | (u32(e) << 27u); }
fn e5dec(v: u32) -> vec3f { return vec3f(vec3u(v, v >> 9u, v >> 18u) & vec3u(511u)) * exp2(f32(v >> 27u) - 24.0); }
struct Inst { m: array<vec4f, 3>, inv: array<vec4f, 3>, prev: array<vec4f, 3>, lo: vec4f, hi: vec4f, node: u32, tri: u32, mask: u32, flags: u32 } // flags: bit 0 = already in world space, bit 1 = has moved, bit 2 = body (hi.w: first triangle of the picture before)

var<private> rngState: u32;
fn pcg(v: u32) -> u32 { let s = v * 747796405u + 2891336453u; let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u; return (w >> 22u) ^ w; }
fn rngInit(px: vec2u, f: u32, salt: u32) { rngState = pcg(px.x + pcg(px.y + pcg(f + pcg(salt)))); }
fn rnd() -> f32 { rngState = rngState * 747796405u + 2891336453u; let s = rngState; let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u; return f32(((w >> 22u) ^ w) >> 8u) * 5.9604645e-8; }
fn rnd2() -> vec2f { let a = rnd(); return vec2f(a, rnd()); }
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn octDec(p: u32) -> vec3f { let e = max(vec2f(vec2i(i32(p << 16u) >> 16u, i32(p) >> 16u)) / 32767.0, vec2f(-1.0)); var v = vec3f(e, 1.0 - abs(e.x) - abs(e.y)); if (v.z < 0.0) { let s = select(vec2f(-1.0), vec2f(1.0), v.xy >= vec2f(0.0)); v = vec3f((1.0 - abs(v.yx)) * s, v.z); } return normalize(v); }
fn octEnc(n: vec3f) -> u32 { let l = abs(n.x) + abs(n.y) + abs(n.z); var e = n.xy / l; if (n.z < 0.0) { let s = select(vec2f(-1.0), vec2f(1.0), e >= vec2f(0.0)); e = (1.0 - abs(e.yx)) * s; } let q = vec2i(round(clamp(e, vec2f(-1.0), vec2f(1.0)) * 32767.0)); return (u32(q.x) & 0xffffu) | (u32(q.y) << 16u); }
fn basis(n: vec3f) -> mat3x3f { let s = select(-1.0, 1.0, n.z >= 0.0); let a = -1.0 / (s + n.z); let b = n.x * n.y * a; return mat3x3f(vec3f(1.0 + s * n.x * n.x * a, s * b, -s * n.x), vec3f(b, s + n.y * n.y * a, -n.y), n); }
fn mul34(m: array<vec4f, 3>, p: vec3f) -> vec3f { let q = vec4f(p, 1.0); return vec3f(dot(m[0], q), dot(m[1], q), dot(m[2], q)); }
fn mul33(m: array<vec4f, 3>, p: vec3f) -> vec3f { return vec3f(dot(m[0].xyz, p), dot(m[1].xyz, p), dot(m[2].xyz, p)); }
fn mulT33(m: array<vec4f, 3>, n: vec3f) -> vec3f { return m[0].xyz * n.x + m[1].xyz * n.y + m[2].xyz * n.z; }
fn camRay(c: Cam, px: vec2f, res: vec2f) -> vec3f { let n = px / res * 2.0 - 1.0; return normalize(c.fwd.xyz + c.right.xyz * n.x - c.up.xyz * n.y); }
fn project(c: Cam, p: vec3f, res: vec2f) -> vec3f { let d = p - c.pos.xyz; let z = dot(d, c.fwd.xyz); let x = dot(d, c.right.xyz) / dot(c.right.xyz, c.right.xyz); let y = dot(d, c.up.xyz) / dot(c.up.xyz, c.up.xyz); return vec3f((vec2f(x, -y) / z * 0.5 + 0.5) * res, z); }
fn toSrgb(c: vec3f) -> vec3f { return select(1.055 * pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308)); }
fn toLinear(c: vec3f) -> vec3f { return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045)); }
