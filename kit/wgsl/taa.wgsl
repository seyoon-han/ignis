// Temporal anti-aliasing: Catmull-Rom history, variance clipping in YCoCg on range-compressed colour, motion taken from the nearest surface in 3x3.
@group(0) @binding(1) var cur: texture_2d<f32>;
@group(0) @binding(2) var his: texture_2d<f32>;
@group(0) @binding(3) var gM: texture_2d<f32>;
@group(0) @binding(4) var gA: texture_2d<u32>;
@group(0) @binding(5) var sL: sampler;
@group(0) @binding(7) var re: texture_2d<f32>; // smoke, sparks, panes: they have no motion of their own in the guides, so less of the past is kept
@group(0) @binding(6) var o: texture_storage_2d<rgba16float, write>;
fn T(c: vec3f) -> vec3f { let x = c * F.opt.w; let v = x / (1.0 + lum(x)); return vec3f(dot(v, vec3f(0.25, 0.5, 0.25)), dot(v, vec3f(0.5, 0.0, -0.5)), dot(v, vec3f(-0.25, 0.5, -0.25))); }
fn iT(y: vec3f) -> vec3f { let t = y.x - y.z; let v = max(vec3f(t + y.y, y.x + y.z, t - y.y), vec3f(0.0)); return v / max(1.0 - lum(v), 1e-3) / F.opt.w; }
fn cat(uv: vec2f, res: vec2f) -> vec4f { let p = uv * res; let c = floor(p - 0.5) + 0.5; let f = p - c; let w0 = f * (-0.5 + f * (1.0 - 0.5 * f)); let w1 = 1.0 + f * f * (-2.5 + 1.5 * f); let w2 = f * (0.5 + f * (2.0 - 1.5 * f)); let w3 = f * f * (-0.5 + 0.5 * f); let w12 = w1 + w2; let td = vec2f(textureDimensions(his)); let t0 = (c - 1.0) / td; let t3 = (c + 2.0) / td; let t12 = (c + w2 / w12) / td;
  var r = vec4f(0.0); var w = 0.0; let a = array<vec3f, 5>(vec3f(t12.x, t0.y, w12.x * w0.y), vec3f(t0.x, t12.y, w0.x * w12.y), vec3f(t12, w12.x * w12.y), vec3f(t3.x, t12.y, w3.x * w12.y), vec3f(t12.x, t3.y, w12.x * w3.y)); for (var i = 0; i < 5; i++) { r += textureSampleLevel(his, sL, a[i].xy, 0.0) * a[i].z; w += a[i].z; } return max(r / w, vec4f(0.0)); }
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) { if (any(id.xy >= F.res.xy)) { return; } let ip = vec2i(id.xy); let hi = vec2i(F.res.xy) - 1; let res = vec2f(F.res.xy); var m1 = vec3f(0.0); var m2 = vec3f(0.0); var c = vec3f(0.0); var cw = 0.0; var bt = 1e30; var bp = ip;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let q = clamp(ip + vec2i(x, y), vec2i(0), hi); let v = T(textureLoad(cur, q, 0).rgb); m1 += v; m2 += v * v; let d = vec2f(f32(x), f32(y)) + F.jitter.xy; let w = exp(-2.29 * dot(d, d)); c += v * w; cw += w; let t = bitcast<f32>(textureLoad(gA, q, 0).w); if (t < bt) { bt = t; bp = q; } } }
  c /= cw; m1 /= 9.0; let sd = sqrt(max(m2 / 9.0 - m1 * m1, vec3f(0.0))); let mv = textureLoad(gM, bp, 0).xy; let uv = (vec2f(ip) + 0.5) / res + mv; var out = c; var n = 1.0;
  if (F.res.z > 0u && all(uv > vec2f(0.0)) && all(uv < vec2f(1.0))) { let h = cat(uv, vec2f(F.res2.xy)); var y = T(h.rgb); let e = sd * mix(1.6, 1.1, sat(length(mv * res) * 0.5)) + 1e-4; let dv = y - m1; let k = abs(dv / e); let mx = max(k.x, max(k.y, k.z)); if (mx > 1.0) { y = m1 + dv / mx; } n = min(h.w + 1.0, 16.0); if (mx > 2.0) { n = min(n, 6.0); } n = min(n, mix(16.0, 2.0, sat(textureLoad(re, ip, 0).x))); out = mix(y, c, 1.0 / n); }
  textureStore(o, ip, vec4f(min(iT(out), vec3f(60000.0)), n)); }
