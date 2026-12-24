// Plain route, glass: reflection of the sky with Fresnel over the lit picture (premultiplied; what is behind shows through by the rest).
struct VU { vp: mat4x4f, jit: vec4f }
@group(1) @binding(0) var<uniform> VW: VU;
struct VOut { @builtin(position) p: vec4f, @location(0) @interpolate(flat) tri: u32, @location(1) @interpolate(flat) inst: u32 }
fn cornerWorld(vi: u32, ii: u32) -> vec3f { let p = tris[vi].xyz; if ((insts[ii].flags & 1u) != 0u) { return p; } return mul34(insts[ii].m, p); }
@vertex fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOut { var o: VOut; var p = VW.vp * vec4f(cornerWorld(vi, ii), 1.0); p = vec4f(p.xy - VW.jit.xy * p.w, p.zw); o.p = p; o.tri = vi / 3u; o.inst = ii; return o; }
@fragment fn fs(i: VOut) -> @location(0) vec4f {
  let res = vec2f(F.res.xy); let px = i.p.xy + F.jitter.xy; let O = F.cam.pos.xyz; let D = camRay(F.cam, px, res); let h = hitFromVis(O, D, i.tri, i.inst); let s = surface(O, D, h, true, vec3f(0.0), vec3f(0.0), 0.0);
  let V = -D; let c = max(dot(s.N, V), 0.02); var fr = dielF(c, 1.0 / s.ior); /* the view ray is drawn straight, as if always in air: taken for a ray inside the glass, a slanted back face would mirror everything */ if (s.kind == 2u) { fr = 2.0 * fr / (1.0 + fr); } let R = reflect(D, s.N);
  var refl = envL(R, 0.0); if ((F.opt2.x & (F_NOSUN | F_WHITE)) == 0u) { refl += sunL(R); } return vec4f(min(refl * fr, vec3f(60000.0)), clamp(fr, 0.0, 1.0)); // clear glass, as in path.wgsl
}
