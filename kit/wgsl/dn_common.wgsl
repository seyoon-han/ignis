@group(0) @binding(0) var<uniform> F: Frame;
struct GB { n: vec3f, rough: f32, metal: f32, glass: bool, solid: bool, em: bool, moving: bool, inst: u32, base: vec3f, t: f32 }
fn unpackG(a: vec4u) -> GB { var g: GB; g.n = octDec(a.x); g.rough = f32(a.y & 255u) / 255.0; g.metal = f32((a.y >> 8u) & 255u) / 255.0; g.glass = ((a.y >> 16u) & 1u) == 1u; g.solid = ((a.y >> 18u) & 1u) == 1u; g.em = ((a.y >> 17u) & 1u) == 1u; g.moving = ((a.y >> 19u) & 1u) == 1u; g.inst = a.y >> 24u; let q = vec3f(vec3u(a.z, a.z >> 11u, a.z >> 22u) & vec3u(2047u, 2047u, 1023u)) / vec3f(2047.0, 2047.0, 1023.0); g.base = q * q; g.t = bitcast<f32>(a.w); return g; }
fn wpos(c: Cam, px: vec2f, t: f32) -> vec3f { return c.pos.xyz + camRay(c, px, vec2f(F.res.xy)) * t; }
fn wposR(c: Cam, px: vec2f, t: f32, res: vec2f) -> vec3f { return c.pos.xyz + camRay(c, px, res) * t; } // for the previous picture, which may have had another size
const SKYT = 9e8;
