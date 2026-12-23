// The own filter when the picture is drawn smaller than the output: Catmull-Rom from the used (upper left) part of the texture.
struct U { src: vec2f, dst: vec2f }
@group(0) @binding(0) var<uniform> V: U;
@group(0) @binding(1) var srcT: texture_2d<f32>;
@group(0) @binding(2) var sL: sampler;
@group(0) @binding(3) var dstT: texture_storage_2d<rgba16float, write>;
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(vec2f(id.xy) >= V.dst)) { return; } let uv = (vec2f(id.xy) + 0.5) / V.dst; let p = uv * V.src; let c = floor(p - 0.5) + 0.5; let f = p - c; let w0 = f * (-0.5 + f * (1.0 - 0.5 * f)); let w1 = 1.0 + f * f * (-2.5 + 1.5 * f); let w2 = f * (0.5 + f * (2.0 - 1.5 * f)); let w3 = f * f * (-0.5 + 0.5 * f); let w12 = w1 + w2;
  let td = vec2f(textureDimensions(srcT)); let lo = vec2f(0.5); let hi = V.src - 0.5; let t0 = clamp(c - 1.0, lo, hi) / td; let t3 = clamp(c + 2.0, lo, hi) / td; let t12 = clamp(c + w2 / w12, lo, hi) / td;
  var r = vec4f(0.0); var w = 0.0; let a = array<vec3f, 5>(vec3f(t12.x, t0.y, w12.x * w0.y), vec3f(t0.x, t12.y, w0.x * w12.y), vec3f(t12, w12.x * w12.y), vec3f(t3.x, t12.y, w3.x * w12.y), vec3f(t12.x, t3.y, w12.x * w3.y));
  for (var i = 0; i < 5; i++) { r += textureSampleLevel(srcT, sL, a[i].xy, 0.0) * a[i].z; w += a[i].z; } textureStore(dstT, id.xy, vec4f(max(r.rgb / w, vec3f(0.0)), 1.0));
}
