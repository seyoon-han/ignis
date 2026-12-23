// Visibility pass and shadow pass of the plain route: vertex pulling from the same triangle pool the ray tracer reads. One draw per instance part:
// draw(3 * triangles, 1, 3 * first triangle, slot): vertex_index is the pool index of the corner, instance_index the instance slot.
struct VU { vp: mat4x4f, jit: vec4f /* ndc shift of the sample point: the geometry moves the other way */ }
@group(1) @binding(0) var<uniform> VW: VU;
struct VOut { @builtin(position) p: vec4f, @location(0) @interpolate(flat) tri: u32, @location(1) @interpolate(flat) inst: u32 }
fn cornerWorld(vi: u32, ii: u32) -> vec3f { let p = tris[vi].xyz; if ((insts[ii].flags & 1u) != 0u) { return p; } return mul34(insts[ii].m, p); }
@vertex fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOut { var o: VOut; var p = VW.vp * vec4f(cornerWorld(vi, ii), 1.0); p = vec4f(p.xy - VW.jit.xy * p.w, p.zw); o.p = p; o.tri = vi / 3u; o.inst = ii; return o; }
@fragment fn fs(i: VOut) -> @location(0) vec2u { return vec2u(i.tri + 1u, i.inst); }
@vertex fn vsDepth(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> @builtin(position) vec4f { return VW.vp * vec4f(cornerWorld(vi, ii), 1.0); }

// cut-outs: the same passes, but every pixel asks the alpha of the base colour (the mips keep the density, textures.js)
struct COut { @builtin(position) p: vec4f, @location(0) @interpolate(flat) tri: u32, @location(1) @interpolate(flat) inst: u32, @location(2) uv: vec2f, @location(3) a: f32 }
fn cutVert(vi: u32, ii: u32) -> COut { var o: COut; let t = vi / 3u; let c = vi - t * 3u; let q = t * 3u; let M = mats[bitcast<u32>(tris[q].w)]; let r = attrs[q + 2u]; var z = Tc(bitcast<vec2f>(select(select(attrs[q + 1u].xy, attrs[q + 1u].zw, c == 1u), r.xy, c == 2u)), vec2f(0.0), vec2f(0.0)); let w = select(select(attrs[q].w, r.z, c == 1u), r.w, c == 2u); let two = (M.bits & MB_TWO) != 0u;
  var u = z; if (two) { u.uv = unpack2x16float(w); } z = place(M, 0u, z, u); o.uv = z.uv; o.a = unpack2x16float(M.op).x * select(f32(w >> 24u) / 255.0, 1.0, two); o.tri = t; o.inst = ii; return o; }
@vertex fn vsCut(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> COut { var o = cutVert(vi, ii); var p = VW.vp * vec4f(cornerWorld(vi, ii), 1.0); p = vec4f(p.xy - VW.jit.xy * p.w, p.zw); o.p = p; return o; }
@vertex fn vsCutDepth(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> COut { var o = cutVert(vi, ii); o.p = VW.vp * vec4f(cornerWorld(vi, ii), 1.0); return o; }
fn cutAway(i: COut, dx: vec2f, dy: vec2f, k: f32) -> bool { let M = mats[bitcast<u32>(tris[i.tri * 3u].w)]; var a = i.a; if (M.diff >= 0) { a *= textureSampleGrad(texDiff, sAniso, i.uv, M.diff, dx * k, dy * k).a; } return a * 255.0 < f32((M.bits >> 12u) & 255u); }
@fragment fn fsCut(i: COut) -> @location(0) vec2u { let dx = dpdx(i.uv); let dy = dpdy(i.uv); if (cutAway(i, dx, dy, F.opt.x)) { discard; } return vec2u(i.tri + 1u, i.inst); }
@fragment fn fsCutDepth(i: COut) { let dx = dpdx(i.uv); let dy = dpdy(i.uv); if (cutAway(i, dx, dy, 1.0)) { discard; } }
