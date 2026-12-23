// Lighting of the plain route, shared by the shader for ordinary surfaces and the one for cluster LOD surfaces. Needs probes.wgsl.
@group(1) @binding(6) var dep: texture_depth_2d;
@group(1) @binding(7) var shT: texture_depth_2d_array;
@group(1) @binding(8) var shC: sampler_comparison;
// what lamp i sends to P: a ball, or a flat plate that shines to one side; returns light over distance squared
fn lampAt(i: u32, d: vec3f, W: vec3f) -> vec3f { let r = PU.la[i].w; let n = PU.ln[i]; return PU.lb[i].rgb * mix(1.0, 4.0 * max(-dot(n.xyz, W), 0.0), n.w) / (dot(d, d) + 0.5 * r * r); }
// its highlight: the wider the lamp looks from here, the wider the lobe
fn lampLobes(L: Lobes, i: u32, d: vec3f) -> Lobes { var q = L; q.a = min(L.a + 0.5 * PU.la[i].w / sqrt(dot(d, d) + 1e-6), 1.0); return q; }
fn sunShadow(P: vec3f, Ng: vec3f, vz: f32) -> f32 {
  if (PU.opt.x < 0.5) { return 1.0; }
  for (var c = 0; c < 4; c++) { let I = PU.cinfo[c]; let q = PU.casc[c] * vec4f(P + Ng * (I.x * 2.0), 1.0); let u = q.xy * vec2f(0.5, -0.5) + 0.5; let m = 0.03;
    if (all(u > vec2f(m)) && all(u < vec2f(1.0 - m)) && q.z < 1.0) { let T = 1.0 / vec2f(textureDimensions(shT)); let z = q.z - 2.5 * I.x / I.y; var s = 0.0; for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) { s += textureSampleCompareLevel(shT, shC, u + vec2f(f32(x), f32(y)) * T, c, z); } } return s / 9.0; } }
  return 1.0; }
fn viewZ(p: vec2i) -> f32 { let q = clamp(p, vec2i(0), vec2i(F.res.xy) - 1); let z = textureLoad(dep, q, 0); return select(1e6, PU.opt.z / z, z > 0.0); }
fn posAt(p: vec2i) -> vec3f { let d = camRay(F.cam, vec2f(p) + 0.5, vec2f(F.res.xy)); return F.cam.pos.xyz + d * (viewZ(p) / dot(d, F.cam.fwd.xyz)); }
fn hash2(p: vec2u, k: u32) -> f32 { let f = vec2f(p) + 5.588238 * f32((F.res.z + k * 17u) % 64u); return fract(52.9829189 * fract(dot(f, vec2f(0.06711056, 0.00583715)))); }
fn ssao(ip: vec2i, P: vec3f, n: vec3f, px: vec2u) -> f32 {
  let R = 1.2; let ppu = f32(F.res.y) / (2.0 * length(F.cam.up.xyz)); let sr = min(R * ppu / distance(P, F.cam.pos.xyz), 160.0); if (sr < 2.0) { return 1.0; } var occ = 0.0; let a0 = hash2(px, 5u) * PI; let j = hash2(px, 6u);
  for (var s = 0; s < 3; s++) { let a = a0 + f32(s) * PI / 3.0; let d = vec2f(cos(a), sin(a)); for (var k = -1; k <= 1; k += 2) { var h = 0.0; for (var i = 0; i < 4; i++) { let r = sr * pow((f32(i) + j) / 4.0, 1.7) + 1.0; let v = posAt(ip + vec2i(d * r * f32(k))) - P; let l = length(v); let f = clamp(1.0 - l * l / (R * R), 0.0, 1.0); h = max(h, (dot(v, n) / max(l, 1e-4) - 0.08) * f); } occ += h; } }
  return clamp(1.0 - occ / 6.0 * 1.25, 0.0, 1.0); }

var<private> thin: bool; // cut-outs: leaves and wires let half of the light past; the depth picture would take them for walls
fn litSurface(P: vec3f, Ng: vec3f, N: vec3f, base: vec3f, rough: f32, metal: f32, em: vec3f, V: vec3f, ip: vec2u) -> vec3f {
  let O = F.cam.pos.xyz; let nv = max(dot(N, V), 1e-4); let L = lobes(base, rough, metal, nv); var c = em; let vz = dot(P - O, F.cam.fwd.xyz);
  let sd = F.sun.xyz; if ((F.opt2.x & (F_NOSUN | F_WHITE)) == 0u && dot(N, sd) > 0.0 && dot(Ng, sd) > -0.05) { let sh = sunShadow(P, Ng, vz); if (sh > 0.0) { let e = evalB(lobes(base, max(rough, 0.07), metal, nv), N, V, sd); c += (e.d + e.s) * F.sunE.xyz * sh; } }
  var ao = 1.0; if (PU.opt.w > 0.5) { ao = ssao(vec2i(ip), P + N * 0.01, Ng, ip); if (thin) { ao = 0.5 + 0.5 * ao; } } let aoD = ao * (1.0 - (1.0 - ao) * 0.5);
  let R = reflect(-V, N); let so = clamp(pow(nv + ao, exp2(-16.0 * rough - 1.0)) - 1.0 + ao, 0.0, 1.0); let pr = probeLight(P, Ng, N, V, R); let open = irr(N); var env = envL(R, rough * 5.0); if (pr.w > 0.0) { let o = irr(R); var seen = clamp(lum(pr.r) / max(lum(o), 1e-6), 0.0, 1.0); seen *= seen; env = mix(env, env * seen + pr.r * (1.0 - seen), pr.w); } // a mirror picture of the sky only as far as the probes see the sky there
  c += L.dA * mix(open, pr.n, pr.w) * aoD + env * L.sA * so;
  for (var i = 0u; i < u32(PU.opt.y); i++) { let d = PU.la[i].xyz - P; let W = d * inverseSqrt(max(dot(d, d), 1e-8)); if (dot(N, W) > 0.0 && dot(Ng, W) > -0.05) { let e = evalB(lampLobes(L, i, d), N, V, W); let E = (e.d + e.s) * lampAt(i, d, W); if (lum(E) > 1e-7) { c += E * lampShadow(PU.lb[i].w, -d, Ng); } } }
  return c; }
