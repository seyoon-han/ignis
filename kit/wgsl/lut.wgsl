// Split-sum directional albedo of GGX (height-correlated Smith, VNDF sampling): x scales F0, y scales F90.
@group(0) @binding(0) var o: texture_storage_2d<rgba16float, write>;
const PI = 3.14159265359;
fn vdc(b: u32) -> f32 { return f32(reverseBits(b)) * 2.3283064365386963e-10; }
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  let n = textureDimensions(o); let nv = max((f32(id.x) + 0.5) / f32(n.x), 1e-3); let r = max((f32(id.y) + 0.5) / f32(n.y), 0.02); let a = r * r; let a2 = a * a; let V = vec3f(sqrt(1.0 - nv * nv), 0.0, nv); var A = 0.0; var B = 0.0; const N = 2048u;
  for (var i = 0u; i < N; i++) { let u = vec2f((f32(i) + 0.5) / f32(N), vdc(i)); let vh = normalize(vec3f(a * V.x, 0.0, V.z)); let ph = 2.0 * PI * u.x; let z = (1.0 - u.y) * (1.0 + vh.z) - vh.z; let st = sqrt(clamp(1.0 - z * z, 0.0, 1.0)); let c = vec3f(st * cos(ph), st * sin(ph), z) + vh; let H = normalize(vec3f(a * c.x, a * c.y, max(c.z, 1e-6))); let vH = dot(V, H); let L = 2.0 * vH * H - V; if (L.z <= 0.0) { continue; }
    let lv = 0.5 * (sqrt(1.0 + a2 * (1.0 / (nv * nv) - 1.0)) - 1.0); let ll = 0.5 * (sqrt(1.0 + a2 * (1.0 / (L.z * L.z) - 1.0)) - 1.0); let g = (1.0 + lv) / (1.0 + lv + ll); let f = pow(1.0 - vH, 5.0); A += g * (1.0 - f); B += g * f; }
  textureStore(o, id.xy, vec4f(A / f32(N), B / f32(N), 0.0, 1.0));
}
