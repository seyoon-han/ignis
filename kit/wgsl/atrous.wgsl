// Edge-stopping a-trous blur of all signals, guided by variance, normals, plane distance and (specular) roughness and bounce distance.
struct A { step: i32, iter: u32, sig: vec2f }
@group(0) @binding(1) var<uniform> U: A;
@group(0) @binding(2) var gA: texture_2d<u32>;
@group(0) @binding(3) var iD: texture_2d<f32>;
@group(0) @binding(4) var iS: texture_2d<f32>;
@group(0) @binding(5) var iF: texture_2d<f32>;
@group(0) @binding(6) var oD: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var oS: texture_storage_2d<rgba16float, write>;
@group(0) @binding(8) var gB: texture_2d<u32>;
@group(0) @binding(9) var iL: texture_2d<f32>;
@group(0) @binding(10) var oL: texture_storage_2d<rgba16float, write>;
const K = array<f32, 3>(0.375, 0.25, 0.0625);
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= F.res.xy)) { return; } let ip = vec2i(id.xy); let hi = vec2i(F.res.xy) - 1; let g = unpackG(textureLoad(gA, ip, 0)); let D = textureLoad(iD, ip, 0); let S = textureLoad(iS, ip, 0); let L = textureLoad(iL, ip, 0); if (g.t > SKYT && !g.glass) { textureStore(oD, ip, D); textureStore(oS, ip, S); textureStore(oL, ip, L); return; }
  var v = vec2f(0.0); var pv = 0.0; var lm = vec2f(0.0); { let k = array<f32, 2>(0.5, 0.25); for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { let q = clamp(ip + vec2i(x, y), vec2i(0), hi); let w = k[abs(x)] * k[abs(y)]; let dq = textureLoad(iD, q, 0); let sq = textureLoad(iS, q, 0); v += w * vec2f(dq.w, sq.w); lm += w * vec2f(lum(dq.rgb), lum(sq.rgb)); pv += w * textureLoad(iL, q, 0).w; } } }
  let lD = lm.x; let lS = lm.y; // edges are judged against the local mean: comparing with one noisy pixel darkens skewed noise
  let sg = U.sig * sqrt(max(v, vec2f(0.0))) + vec2f(1e-4) + 0.004 * vec2f(lD, lS); let c0 = F.cam.pos.xyz; let sky = g.t > SKYT; let P = wpos(F.cam, vec2f(ip) + 0.5, g.t); let fx = textureLoad(iF, ip, 0); let hit = fx.z; let B = textureLoad(gB, ip, 0); let N = select(octDec(B.w), octDec(B.x), g.glass); let ts = select(g.t, bitcast<f32>(B.y), g.glass); let rough = select(g.rough, 0.02, g.glass);
  let a = max(rough * rough, 0.002); let nS = 1.0 / max(1.0 - cos(atan(a * F.dbg.z + 0.004)), 1e-6); let pxw = g.t * length(F.cam.up.xyz) * 2.0 / f32(F.res.y); // specular: normals must agree within the lobe, footprint limited by lobe width x bounce distance
  let rad = a * F.dbg.w * hit * ts / max(hit + ts, 1e-3) / (ts * pxw / g.t) + select(0.5, 2.0, S.w > 0.02 * lS * lS + 1e-5); let doS = f32(U.step) < rad * 1.5; let pk = select(1.0, 0.15, g.solid) / (g.t * 0.0025 + pxw * f32(U.step) * 0.35);
  if (g.solid && U.iter > 0u) { textureStore(oD, ip, D); textureStore(oS, ip, S); textureStore(oL, ip, L); return; }
  let sv = select(0.0, 1.5 * sqrt(sat(pv) * (1.0 - sat(pv)) / max(fx.w, 1.0)) / f32(U.step) + 1e-3, U.iter < 3u);
  let k0 = K[0] * K[0]; var sD = D.rgb * k0; var wD = k0; var vD = D.w * wD * wD; var sS = S.rgb * k0; var wS = k0; var vS = S.w * wD * wD; var sL = L.xyz * k0; var sV = L.w * k0; var wV = k0;
  for (var y = -2; y <= 2; y++) { for (var x = -2; x <= 2; x++) { if (x == 0 && y == 0) { continue; } let q = ip + vec2i(x, y) * U.step; if (any(q < vec2i(0)) || any(q > hi)) { continue; } let k = K[abs(x)] * K[abs(y)]; let h = unpackG(textureLoad(gA, q, 0)); if (h.inst != g.inst || h.glass != g.glass || h.solid != g.solid) { continue; }
    var pl = 0.0; if (!sky) { let Q = wpos(F.cam, vec2f(q) + 0.5, h.t); pl = abs(dot(Q - P, g.n)) * pk; } let nd = select(sat(dot(h.n, g.n)), 1.0, sky); let geo = k * exp(-pl);
    if (geo > 1e-5) { let a = textureLoad(iD, q, 0); let l = textureLoad(iL, q, 0); let gn = geo * pow(nd, 64.0); let w = gn * exp(-abs(lum(a.rgb) - lD) / sg.x); sD += a.rgb * w; sL += l.xyz * w; vD += a.w * w * w; wD += w; if (sv > 0.0) { let u = gn * exp(-abs(l.w - L.w) / sv); sV += l.w * u; wV += u; } }
    if (doS) { let b = textureLoad(iS, q, 0); let Bq = textureLoad(gB, q, 0); let nq = sat(dot(select(octDec(Bq.w), octDec(Bq.x), g.glass), N)); let gs = select(geo, k, g.glass); let ws = gs * exp(-(1.0 - nq) * nS) * select(exp(-abs(h.rough - g.rough) * 16.0), 1.0, g.glass) * exp(-abs(lum(b.rgb) - lS) / sg.y); sS += b.rgb * ws; vS += b.w * ws * ws; wS += ws; } } }
  textureStore(oD, ip, vec4f(sD / wD, vD / (wD * wD))); textureStore(oS, ip, vec4f(sS / wS, vS / (wS * wS))); textureStore(oL, ip, vec4f(sL / wD, sV / wV));
}
