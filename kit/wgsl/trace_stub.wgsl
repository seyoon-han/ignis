// Stands in for a ray source in shaders that use shade.wgsl but never trace (raster routes).
var<private> glassT: f32;
fn traceRay(O: vec3f, D: vec3f, tmax: f32, mask: u32, mode: u32) -> Hit { return Hit(tmax, vec2f(0.0), NOHIT, 0u); }
fn shadowRay(o: vec3f, d: vec3f, dist: f32) -> f32 { return 1.0; }
fn dielF(c: f32, eta: f32) -> f32 { let s2 = eta * eta * (1.0 - c * c); if (s2 >= 1.0) { return 1.0; } let t = sqrt(1.0 - s2); let a = (eta * c - t) / (eta * c + t); let b = (c - eta * t) / (c + eta * t); return 0.5 * (a * a + b * b); }
// the hit of the camera ray with the triangle the raster pass says covers this pixel (same barycentrics as a traced hit)
fn hitFromVis(O: vec3f, D: vec3f, tri: u32, inst: u32) -> Hit {
  let q = tri * 3u; let v0 = tris[q].xyz; let e1 = tris[q + 1u].xyz - v0; let e2 = tris[q + 2u].xyz - v0; var o = O; var d = D; if ((insts[inst].flags & 1u) == 0u) { let iv = insts[inst].inv; o = mul34(iv, O); d = mul33(iv, D); }
  let p = cross(d, e2); let det = dot(e1, p); let inv = 1.0 / select(det, 1e-20, abs(det) < 1e-20); let s = o - v0; let u = dot(s, p) * inv; let qq = cross(s, e1); let v = dot(d, qq) * inv; let t = dot(e2, qq) * inv;
  var b = clamp(vec2f(u, v), vec2f(0.0), vec2f(1.0)); if (b.x + b.y > 1.0) { b /= b.x + b.y; } return Hit(max(t, 1e-4), b, tri, inst);
}
