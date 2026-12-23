// Shadows of small lamps on the plain route: how far light gets from a lamp in every direction, one ray per texel, 128 x 128 texels (octahedral) per lamp. A lamp that moved is renewed at once, the others in turn, a quarter of the rows at a time.
struct LQ { p: vec4f /* lamp, radius */, tile: vec4u /* place in the texture, first row, rows between */ }
@group(1) @binding(1) var<uniform> Q: LQ;
@group(1) @binding(2) var oL: texture_storage_2d<r32float, write>;
fn unocta(p: vec2f) -> vec3f { var v = vec3f(p, 1.0 - abs(p.x) - abs(p.y)); if (v.z < 0.0) { v = vec3f((1.0 - abs(v.yx)) * select(vec2f(-1.0), vec2f(1.0), v.xy >= vec2f(0.0)), v.z); } return normalize(v); }
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) { let t = vec2u(id.x, Q.tile.y + id.y * Q.tile.z); if (any(t >= vec2u(128u))) { return; } let D = unocta((vec2f(t) + 0.5) / 64.0 - 1.0); var r = 0.0; // the shining surface itself does not count
  for (var k = 0; k < 4; k++) { let h = closest(Q.p.xyz + D * r, D, 100.0, MASK_OPAQUE); r += h.t; if (h.tri == NOHIT || all(mats[bitcast<u32>(tris[h.tri * 3u].w)].emissive <= vec3f(0.0))) { break; } r += 2e-3; }
  textureStore(oL, vec2u(t.x + Q.tile.x * 128u, t.y), vec4f(r, 0.0, 0.0, 0.0)); }
