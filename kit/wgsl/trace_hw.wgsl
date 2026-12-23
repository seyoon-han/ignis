// Hardware ray source (feature "chromium-experimental-ray-query"): same interface as trace_sw.wgsl. Triangles are stored in the same
// order in the BLAS and in `tris`, so primitive_index + the instance's first triangle is the global triangle index.
@group(0) @binding(16) var tlas: acceleration_structure;
var<private> glassT: f32;
fn dielF(c: f32, eta: f32) -> f32 { let s2 = eta * eta * (1.0 - c * c); if (s2 >= 1.0) { return 1.0; } let t = sqrt(1.0 - s2); let a = (eta * c - t) / (eta * c + t); let b = (c - eta * t) / (c + eta * t); return 0.5 * (a * a + b * b); }
fn traceRay(O: vec3f, D: vec3f, tmax: f32, mask: u32, mode: u32) -> Hit {
  var rq: ray_query; let flags = select(select(0x0u, 0x4u, mode == 1u), 0x2u, mode == 2u); // solid and glass triangles are opaque in their structure; cut-outs and blended ones ask below
  rayQueryInitialize(&rq, tlas, RayDesc(flags, mask, 0.0, tmax, O, D));
  while (rayQueryProceed(&rq)) { if (mode == 2u) { let c = rayQueryGetCandidateIntersection(&rq); if (c.kind == 1u) { let q = (insts[c.instance_custom_data].tri + c.primitive_index) * 3u; let v0 = tris[q].xyz; let n = normalize(cross(tris[q + 1u].xyz - v0, tris[q + 2u].xyz - v0)); glassT *= 1.0 - dielF(abs(dot(n, D)), 1.0 / 1.5); } }
    else { let c = rayQueryGetCandidateIntersection(&rq); if (c.kind == 1u && solidAt(insts[c.instance_custom_data].tri + c.primitive_index, c.instance_custom_data, c.barycentrics, c.t)) { rayQueryConfirmIntersection(&rq); } } }
  let i = rayQueryGetCommittedIntersection(&rq); if (i.kind == 0u) { return Hit(tmax, vec2f(0.0), NOHIT, 0u); }
  return Hit(i.t, i.barycentrics, insts[i.instance_custom_data].tri + i.primitive_index, i.instance_custom_data);
}
fn closest(o: vec3f, d: vec3f, tmax: f32, mask: u32) -> Hit { return traceRay(o, d, tmax, mask, 0u); }
// share of the light that comes through from there: 0 behind something solid, less than 1 behind glass. First the solid things, then the glass. One place that traces instead of two, in a loop whose end the compiler does not know: the drivers copy every such place into the shader, and the path tracer took a quarter longer to compile.
fn shadowRay(o: vec3f, d: vec3f, dist: f32) -> f32 { glassT = 1.0; for (var k = 1u; k <= 2u + (F.res.x >> 24u); k++) { if (traceRay(o, d, dist, select(MASK_GLASS, MASK_OPAQUE, k == 1u), k).tri != NOHIT) { return 0.0; } } return glassT; }
