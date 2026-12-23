// Temporal upscaling, for browsers without an upscaler of their own: the jittered pixels of a smaller picture go to their true places in a history of the output size, which is held inside the range of the new neighbours.
@group(0) @binding(1) var cur: texture_2d<f32>;
@group(0) @binding(2) var his: texture_2d<f32>; // output size; w = how many pictures are in it
@group(0) @binding(3) var gM: texture_2d<f32>;
@group(0) @binding(4) var gA: texture_2d<u32>;
@group(0) @binding(5) var sL: sampler;
@group(0) @binding(6) var o: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var re: texture_2d<f32>; // smoke, sparks, panes: no motion of their own, less of the past is kept
fn T(c: vec3f) -> vec3f { let x = c * F.opt.w; let v = x / (1.0 + lum(x)); return vec3f(dot(v, vec3f(0.25, 0.5, 0.25)), dot(v, vec3f(0.5, 0.0, -0.5)), dot(v, vec3f(-0.25, 0.5, -0.25))); }
fn iT(y: vec3f) -> vec3f { let t = y.x - y.z; let v = max(vec3f(t + y.y, y.x + y.z, t - y.y), vec3f(0.0)); return v / max(1.0 - lum(v), 1e-3) / F.opt.w; }
fn cat(uv: vec2f, res: vec2f) -> vec4f { let p = uv * res; let c = floor(p - 0.5) + 0.5; let f = p - c; let a = f * (-0.5 + f * (1.0 - 0.5 * f)); let b = 1.0 + f * f * (-2.5 + 1.5 * f); let d = f * (0.5 + f * (2.0 - 1.5 * f)); let e = f * f * (-0.5 + 0.5 * f); let m = b + d; let t0 = (c - 1.0) / res; let t3 = (c + 2.0) / res; let t = (c + d / m) / res;
  let s = array<vec3f, 5>(vec3f(t.x, t0.y, m.x * a.y), vec3f(t0.x, t.y, a.x * m.y), vec3f(t, m.x * m.y), vec3f(t3.x, t.y, e.x * m.y), vec3f(t.x, t3.y, m.x * e.y)); var r = vec4f(0.0); var w = 0.0; for (var i = 0; i < 5; i++) { r += textureSampleLevel(his, sL, s[i].xy, 0.0) * s[i].z; w += s[i].z; } return max(r / w, vec4f(0.0)); }
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  let O = vec2f(textureDimensions(o)); if (any(id.xy >= vec2u(O))) { return; } let res = vec2f(F.res.xy); let uv = (vec2f(id.xy) + 0.5) / O; let k = O.x / res.x; let q = uv * res - F.jitter.xy; let c = vec2i(floor(q)); let hi = vec2i(F.res.xy) - 1;
  var m1 = vec3f(0.0); var m2 = vec3f(0.0); var s = vec3f(0.0); var ws = 0.0; var near = 0.0; var bt = 1e30; var bp = clamp(c, vec2i(0), hi);
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let u = c + vec2i(x, y); let t = clamp(u, vec2i(0), hi); let v = T(textureLoad(cur, t, 0).rgb); m1 += v; m2 += v * v; let d = (vec2f(u) + 0.5 - q) * k; let w = exp(-2.29 * dot(d, d)); s += v * w; ws += w; near = max(near, w); let z = bitcast<f32>(textureLoad(gA, t, 0).w); if (z < bt) { bt = z; bp = t; } } }
  let now = s / max(ws, 1e-6); m1 /= 9.0; let sd = sqrt(max(m2 / 9.0 - m1 * m1, vec3f(0.0))); var out = now; var n = near; let mv = textureLoad(gM, bp, 0).xy; let hu = uv + mv;
  if (F.res.z > 0u && all(hu > vec2f(0.0)) && all(hu < vec2f(1.0))) { let h = cat(hu, O); var y = T(h.rgb); let e = sd * mix(2.6, 1.2, sat(length(mv * res))) + 1e-4; let dv = y - m1; let a = abs(dv / e); let m = max(a.x, max(a.y, a.z)); if (m > 1.0) { y = m1 + dv / m; } var g = min(h.w, 12.0); if (m > 1.5) { g = min(g, 4.0); } g = min(g, mix(12.0, 1.0, sat(textureLoad(re, bp, 0).x))); out = mix(y, now, near / (g + near)); n = g + near; }
  textureStore(o, id.xy, vec4f(min(iT(out), vec3f(6e4)), n)); }
