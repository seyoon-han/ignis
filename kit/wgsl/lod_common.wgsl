// Shared by all cluster-LOD shaders. One view = camera or one shadow cascade.
struct View { vp: mat4x4f, prevVP: mat4x4f, invVP: mat4x4f, eye: vec4f /* w = pixels per unit at distance 1 (perspective) or per unit (ortho) */, planes: array<vec4f, 6>, opt: vec4f /* error threshold px, ortho, near, first visible slot */, res: vec4f, hzb: vec4f /* size, mips, on */, cnt: vec4u /* instances, flags, frame, phase */ }
struct LInst { m: mat3x4f, pm: mat3x4f, mesh: u32, slot: u32, scale: f32, flags: u32 } // pm: matrix of the previous picture; slot: the instance in the ray structure; flags: bit 1 = has moved
struct Level { first: u32, count: u32, maxParent: f32, minSelf: f32 }
struct Mesh { lo: vec3f, ext: f32, ctr: vec3f, R: f32, uv: vec4f /* min, step */, Rlod: f32, mat: u32, levels: u32, tris: u32, off: vec4u /* first vertex, first corner list, first triangle (in u32 / vertices) */, lv: array<Level, 20> }
struct Cluster { cull: vec4f, sph: vec4f, psph: vec4f, err: u32, vo: u32, to: u32, n: u32 }
@group(0) @binding(0) var<uniform> V: View;
@group(0) @binding(1) var<storage, read> insts: array<LInst>;
@group(0) @binding(2) var<storage, read> meshes: array<Mesh>;
@group(0) @binding(3) var<storage, read> clusters: array<Cluster>;
@group(0) @binding(4) var<storage, read> geo: array<u32>; // per mesh: vertices (4 words), cluster vertex lists, triangles; offsets in the mesh record
fn xf(m: mat3x4f, p: vec3f) -> vec3f { let q = vec4f(p, 1.0); return vec3f(dot(m[0], q), dot(m[1], q), dot(m[2], q)); }
fn xn(m: mat3x4f, n: vec3f) -> vec3f { return normalize(vec3f(dot(m[0].xyz, n), dot(m[1].xyz, n), dot(m[2].xyz, n))); }
fn vpos(lo: vec3f, ext: f32, ov: u32, v: u32) -> vec3f { let a = geo[(ov + v) * 4u]; let b = geo[(ov + v) * 4u + 1u]; return lo + vec3f(f32(a & 65535u), f32(a >> 16u), f32(b & 65535u)) * ext; }
