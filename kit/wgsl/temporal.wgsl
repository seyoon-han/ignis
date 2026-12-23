// Temporal accumulation. Diffuse follows the surface; specular follows the reflected image (virtual point behind the surface at the bounce distance).
// A fast history (few frames) bounds the slow one, so changed light does not smear.
@group(0) @binding(1) var gA: texture_2d<u32>;
@group(0) @binding(2) var gAp: texture_2d<u32>;
@group(0) @binding(3) var gM: texture_2d<f32>;
@group(0) @binding(4) var inD: texture_2d<f32>;
@group(0) @binding(5) var inS: texture_2d<f32>;
@group(0) @binding(6) var hD: texture_2d<f32>;   // rgb, history length
@group(0) @binding(7) var hS: texture_2d<f32>;
@group(0) @binding(8) var hF: texture_2d<f32>;   // fast luminance: diffuse, specular; specular bounce distance; diffuse history length
@group(0) @binding(9) var hV: texture_2d<f32>;   // luminance moments D1 D2 S1 S2
@group(0) @binding(10) var oD: texture_storage_2d<rgba16float, write>;
@group(0) @binding(11) var oS: texture_storage_2d<rgba16float, write>;
@group(0) @binding(12) var oF: texture_storage_2d<rgba16float, write>;
@group(0) @binding(13) var oV: texture_storage_2d<rgba16float, write>;
@group(0) @binding(14) var inL: texture_2d<f32>;
@group(0) @binding(15) var hL: texture_2d<f32>;  // direction of the diffuse light, sun visibility
@group(0) @binding(16) var oL: texture_storage_2d<rgba16float, write>;
@group(0) @binding(17) var gB: texture_2d<u32>;
struct Rep { ok: bool, w: vec4f, p: vec2i }
fn repro(q: vec2f, X: vec3f, n: vec3f, inst: u32, glass: bool, tol: f32, nmin: f32) -> Rep { // bilinear footprint with per-tap surface tests (q in prev pixels, X = the point in the previous world)
  var r: Rep; let f = q - 0.5; let b = floor(f); let u = f - b; r.p = vec2i(b); let bw = vec4f((1.0 - u.x) * (1.0 - u.y), u.x * (1.0 - u.y), (1.0 - u.x) * u.y, u.x * u.y); r.w = vec4f(0.0); let res = vec2i(F.res2.xy);
  for (var i = 0; i < 4; i++) { let p = r.p + vec2i(i & 1, i >> 1); if (any(p < vec2i(0)) || any(p >= res)) { continue; } let g = unpackG(textureLoad(gAp, p, 0)); if (g.t > SKYT || g.inst != inst || g.glass != glass || dot(g.n, n) < nmin) { continue; } let Y = wposR(F.prev, vec2f(p) + 0.5 + F.jitter.zw, g.t, vec2f(F.res2.xy)); if (abs(dot(Y - X, n)) > tol) { continue; } r.w[i] = bw[i]; }
  let s = r.w.x + r.w.y + r.w.z + r.w.w; r.ok = s > 0.02; r.w /= max(s, 1e-4); return r; }
fn tap(t: texture_2d<f32>, r: Rep) -> vec4f { return textureLoad(t, r.p, 0) * r.w.x + textureLoad(t, r.p + vec2i(1, 0), 0) * r.w.y + textureLoad(t, r.p + vec2i(0, 1), 0) * r.w.z + textureLoad(t, r.p + vec2i(1, 1), 0) * r.w.w; }
const NV = 12.0; // the shadow remembers fewer pictures than the bounce light: it is nearly free of noise, and it moves
fn cr(x: f32) -> vec4f { let y = x * x; let z = y * x; return vec4f(-0.5 * x + y - 0.5 * z, 1.0 - 2.5 * y + 1.5 * z, 0.5 * x + 2.0 * y - 1.5 * z, 0.5 * z - 0.5 * y); }
fn sharpVis(q: vec2f, r: Rep, v: f32) -> f32 { // the remembered shadow, resampled by Catmull-Rom within the range of the four nearest: bilinear, picture after picture, washes thin shadows out while the camera moves
  let f = q - 0.5 - vec2f(r.p); if (any(r.w < vec4f(1e-5)) || max(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y)) < 0.02) { return v; } let a = cr(f.x); let b = cr(f.y); var s = 0.0; var lo = 1.0; var hi = 0.0; let m = vec2i(F.res2.xy) - 1;
  for (var y = 0; y < 4; y++) { for (var x = 0; x < 4; x++) { let k = textureLoad(hL, clamp(r.p + vec2i(x - 1, y - 1), vec2i(0), m), 0).w; s += k * a[x] * b[y]; if (x > 0 && x < 3 && y > 0 && y < 3) { lo = min(lo, k); hi = max(hi, k); } } }
  return clamp(s, lo, hi); }
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= F.res.xy)) { return; } let ip = vec2i(id.xy); let res = vec2f(F.res.xy); let g = unpackG(textureLoad(gA, ip, 0)); var d = textureLoad(inD, ip, 0); var s = textureLoad(inS, ip, 0);
  if (g.t > SKYT && !g.glass) { textureStore(oD, ip, vec4f(0.0)); textureStore(oS, ip, vec4f(0.0)); textureStore(oF, ip, vec4f(0.0)); textureStore(oV, ip, vec4f(0.0)); textureStore(oL, ip, vec4f(0.0)); return; }
  // specular bounce distance: shortest-biased mean of the neighbourhood that has one (the probabilistic lobe choice leaves holes)
  var nm = vec2f(0.0); var hs = 0.0; var hw = 0.0; for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let q = ip + vec2i(x, y) * 2; if (any(q < vec2i(0)) || any(q >= vec2i(F.res.xy))) { continue; } let sv = textureLoad(inS, q, 0); let v = sv.w; if (x != 0 || y != 0) { nm = max(nm, vec2f(lum(textureLoad(inD, ip + vec2i(x, y), 0).rgb), lum(textureLoad(inS, ip + vec2i(x, y), 0).rgb))); } if (v > 0.0) { let w = 1.0 / (0.1 + v); hs += v * w; hw += w; } } } let hasHit = hw > 0.0; if (hasHit) { hs /= hw; }
  if (F.dbg.y > 0.0) { let l = vec2f(lum(d.rgb), lum(s.rgb)); let lim = nm * F.dbg.y + 1e-4; if (l.x > lim.x) { d = vec4f(d.rgb * (lim.x / l.x), d.w); } if (l.y > lim.y) { s = vec4f(s.rgb * (lim.y / l.y), s.w); } } // isolated bright pixels are held to their brightest neighbour
  let px = vec2f(ip) + 0.5; let M = textureLoad(gM, ip, 0); let P = wpos(F.cam, px + F.jitter.xy, g.t); let V = normalize(F.cam.pos.xyz - P); let tol = (g.t * 0.004 + 0.0015) * select(1.0, 4.0, g.glass); let pr = vec2f(F.res2.xy); let qs = (px / res + M.xy) * pr; let qj = ((px + F.jitter.xy) / res + M.xy) * pr; // jitter-free history position
  let Xp = wposR(F.prev, qj, g.t + M.z, pr); let rD = repro(qs, Xp, g.n, g.inst, g.glass, tol, 0.8);
  var aD = 1.0; var nD = 0.0; var hd = vec4f(0.0); var fD = lum(d.rgb); let lD = fD; var m = vec4f(lD, lD * lD, 0.0, 0.0);
  if (rD.ok) { hd = tap(hD, rD); nD = min(hd.w, select(40.0, F.rs.z, g.solid && any(F.cam.pos.xyz != F.prev.pos.xyz))); let hf = tap(hF, rD); aD = 1.0 / (nD + 1.0); fD = mix(hf.x, lD, max(aD, 0.18)); let v = tap(hV, rD); m = vec4f(mix(v.xy, m.xy, max(aD, 0.06)), 0.0, 0.0); }
  var l4 = textureLoad(inL, ip, 0); if (rD.ok) { let h4 = tap(hL, rD); let v = mix(sharpVis(qs, rD, h4.w), l4.w, max(aD, 1.0 / NV)); l4 = vec4f(mix(h4.xyz, l4.xyz, aD), v); } var outD = vec4f(mix(hd.rgb, d.rgb, aD), nD + 1.0);
  // specular
  let lS = lum(s.rgb); var fS = lS; var nS = 0.0; var hs_ = vec4f(0.0); var mS = vec2f(lS, lS * lS); var hitH = hs; var usedV = false; let f = (1.0 - g.rough) * (sqrt(1.0 - g.rough) + g.rough); var rS = rD; let moving = g.moving;
  var kap = 0.0; if (!g.glass) { // curvature of the surface: a curved mirror brings the reflected image closer
    var kw = 0.0; for (var i = 0; i < 2; i++) { let o = select(vec2i(0, 2), vec2i(2, 0), i == 0); let a = unpackG(textureLoad(gA, clamp(ip - o, vec2i(0), vec2i(F.res.xy) - 1), 0)); let b = unpackG(textureLoad(gA, clamp(ip + o, vec2i(0), vec2i(F.res.xy) - 1), 0)); if (a.inst != g.inst || b.inst != g.inst || abs(a.t - g.t) > g.t * 0.03 || abs(b.t - g.t) > g.t * 0.03) { continue; } let dx = wpos(F.cam, px + vec2f(o), b.t) - wpos(F.cam, px - vec2f(o), a.t); kap += dot(b.n - a.n, dx) / max(dot(dx, dx), 1e-10); kw += 1.0; } kap = clamp(kap / max(kw, 1.0), -500.0, 500.0); if (abs(kap) < 0.05) { kap = 0.0; } }
  if (!g.glass && f > 0.05) { var hh = hs; if (rD.ok) { let o = tap(hF, rD).z; if (!hasHit) { hh = o; } else if (o > 0.0) { hh = mix(o, hs, 0.25); } } let den = 1.0 + 2.0 * kap * hh; hh = clamp(hh / select(min(den, -0.05), max(den, 0.05), den > 0.0), -20.0, 20.0); /* mirror equation: convex pulls the image to the surface, concave throws it in front */ let Xv = Xp - V * hh * f; let q = project(F.prev, Xv, pr); let r = repro(q.xy, Xp, g.n, g.inst, g.glass, tol * 2.0 + abs(kap) * 2e-5, mix(0.97, 0.8, g.rough)); if (r.ok) { rS = r; usedV = true; } }
  if (g.glass) { let b = textureLoad(gB, ip, 0); let T = bitcast<f32>(b.y); let Dr = -V; let hh = select(select(2.0, tap(hF, rD).z, rD.ok), hs, hasHit); let q = project(F.prev, F.cam.pos.xyz + Dr * (T + hh), pr); let r = repro(q.xy, Xp, g.n, g.inst, g.glass, tol * 8.0, 0.0); if (r.ok) { rS = r; } }
  let speed = length((F.cam.pos.xyz - F.prev.pos.xyz)) / max(g.t, 0.05); let still = speed < 1e-6; var cap = mix(12.0, 40.0, sqrt(sat(g.rough * 1.5))); if (still) { cap = 40.0; } if (moving) { let mc = select(F.rs.w, 1.0, F.rs.w == 0.0 && (F.opt2.x >> 24u) > 0u); cap = min(cap, select(6.0, mc, mc > 0.0 && g.rough < 0.12)); /* moving mirrors: with 2+ paths a frame a short history beats a smeared one */ }
  if (rS.ok) { hs_ = tap(hS, rS); nS = min(hs_.w, cap); let hf = tap(hF, rS); let a = 1.0 / (nS + 1.0); fS = mix(hf.y, lS, max(a, 0.25)); let v = tap(hV, rS); mS = mix(v.zw, mS, max(a, 0.08)); if (hf.z > 0.0) { hitH = select(hf.z, mix(hf.z, hs, 0.15), hasHit); } }
  let outS = vec4f(mix(hs_.rgb, s.rgb, 1.0 / (nS + 1.0)), nS + 1.0);
  textureStore(oD, ip, outD); textureStore(oS, ip, outS); textureStore(oF, ip, vec4f(fD, fS, hitH, nD + 1.0)); textureStore(oL, ip, l4); textureStore(oV, ip, vec4f(m.xy, mS));
}
