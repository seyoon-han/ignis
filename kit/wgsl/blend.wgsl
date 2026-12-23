// Blended surfaces and particles, drawn over the lit picture of every route from far to near (blend.js sorts them; one triangle or one particle per instance).
// Sun: the shadow maps of plain.js. Rest of the light: sky harmonics and lamps on 'plain', traced probes (blendprobe.wgsl) on 'rays' and 'field'.
struct VU { vp: mat4x4f, jit: vec4f }
struct Sys { lo: vec4f, hi: vec4f } // box of a particle system; hi.w: its first probe (2 x 4 x 2), -1 none
struct BU { opt: vec4f /* probes on, -, -, - */, sys: array<Sys, 32> }
@group(1) @binding(9) var<uniform> VW: VU;
@group(1) @binding(10) var<uniform> B: BU;
@group(1) @binding(11) var gA: texture_2d<u32>;
@group(1) @binding(15) var probes: texture_2d<f32>;
struct VIn { @builtin(vertex_index) v: u32, @location(0) a: vec4f /* centre, half size */, @location(1) b: vec4f /* colour, opacity */, @location(2) c: vec4f /* streak, turn */, @location(3) d: vec4u /* 0 triangle, 1 puff, 2 spark; triangle or seed; instance or age 0..1; probe or system */ }
struct VOut { @builtin(position) p: vec4f, @location(0) q: vec2f, @location(1) col: vec4f, @location(2) @interpolate(flat) d: vec4u, @location(3) P: vec3f, @location(4) @interpolate(flat) s: vec4f, @location(5) @interpolate(flat) h0: vec4f, @location(6) @interpolate(flat) h1: vec4f, @location(7) @interpolate(flat) h2: vec4f, @location(8) @interpolate(flat) h3: vec4f }
struct SH4 { a: array<vec4f, 4> } // mean radiance, and mean radiance times direction x, y, z
fn probe(i: i32) -> SH4 { var r: SH4; for (var k = 0; k < 4; k++) { r.a[k] = textureLoad(probes, vec2i(i, k), 0); } return r; }
fn probeBox(S: Sys, P: vec3f) -> SH4 { let u = clamp((P - S.lo.xyz) / max(S.hi.xyz - S.lo.xyz, vec3f(1e-3)), vec3f(0.0), vec3f(1.0)) * vec3f(1.0, 3.0, 1.0); let y0 = min(floor(u.y), 2.0); var r: SH4; for (var i = 0; i < 8; i++) { let c = vec3f(f32(i & 1), y0 + f32((i >> 1u) & 1), f32(i >> 2u)); let w3 = 1.0 - abs(u - c); let w = w3.x * w3.y * w3.z; if (w <= 0.0) { continue; } let q = probe(i32(S.hi.w) + i32(c.x + c.y * 2.0 + c.z * 8.0)); for (var k = 0; k < 4; k++) { r.a[k] += q.a[k] * w; } } return r; }
fn corner(i: VIn) -> VOut { var o: VOut; o.d = i.d;
  if (i.d.x == 0u) { if (i.v > 2u) { o.p = vec4f(0.0, 0.0, 0.0, 1.0); return o; } let p = tris[i.d.y * 3u + i.v].xyz; o.P = p; if ((insts[i.d.z].flags & 1u) == 0u) { o.P = mul34(insts[i.d.z].m, p); } return o; }
  let q = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0), vec2f(-1.0, -1.0), vec2f(1.0), vec2f(-1.0, 1.0))[i.v]; o.q = q; o.s = i.a; let m = VW.vp; var r = normalize(vec3f(m[0].x, m[1].x, m[2].x)); var u = normalize(vec3f(m[0].y, m[1].y, m[2].y)); var e = vec2f(i.a.w); let l = length(i.c.xyz); o.col = i.b;
  if (l > 1e-5) { let f = normalize(cross(r, u)); let d = i.c.xyz - f * dot(i.c.xyz, f); let ld = length(d); if (ld > 1e-5) { u = d / ld; r = cross(u, f); e.y += ld; } } o.P = i.a.xyz + r * q.x * e.x + u * q.y * e.y; return o; }
@vertex fn vs(i: VIn) -> VOut { var o = corner(i); if (i.d.x == 0u && i.v > 2u) { return o; } var p = VW.vp * vec4f(o.P, 1.0); o.p = vec4f(p.xy - VW.jit.xy * p.w, p.zw);
  if (B.opt.x > 0.5 && i.d.x < 2u && i.d.w < 0xffffu) { var h: SH4; if (i.d.x == 0u) { h = probe(i32(i.d.w)); } else { h = probeBox(B.sys[i.d.w], i.a.xyz); } o.h0 = h.a[0]; o.h1 = h.a[1]; o.h2 = h.a[2]; o.h3 = h.a[3]; } else { o.h0 = vec4f(-1.0); } return o; }
@vertex fn vsShadow(i: VIn) -> VOut { var o = corner(i); if (i.d.x == 0u && i.v > 2u) { return o; } o.p = VW.vp * vec4f(o.P, 1.0); return o; }

fn h21(p: vec2f) -> f32 { var q = fract(vec3f(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
fn vnoise(p: vec2f) -> f32 { let i = floor(p); let f = p - i; let u = f * f * (3.0 - 2.0 * f); return mix(mix(h21(i), h21(i + vec2f(1.0, 0.0)), u.x), mix(h21(i + vec2f(0.0, 1.0)), h21(i + 1.0), u.x), u.y); }
// density of a puff at q (-1..1): a ball whose edge is eaten away by noise, more with age
fn puff(q: vec2f, turn: f32, seed: u32, age: f32) -> f32 { let r2 = dot(q, q); if (r2 >= 1.0) { return 0.0; } let c = cos(turn); let s = sin(turn); let o = vec2f(f32(seed & 255u), f32((seed >> 8u) & 255u)) * 1.7; let w = mat2x2f(c, s, -s, c) * q; let n = vnoise(w * 2.1 + o + vec2f(0.0, age * 1.3)) * 0.55 + vnoise(w * 4.7 + o * 1.3 - vec2f(age * 0.9, 0.0)) * 0.3 + vnoise(w * 10.1 + o) * 0.15; let body = 1.0 - r2; return smoothstep(0.0, 1.0, body * (0.55 + 1.15 * n) - (0.18 + 0.3 * age) * (1.0 - body)) * (0.45 + 0.55 * n) * 1.35; }
fn meanAt(i: VOut, N: vec3f) -> vec3f { return max(i.h0.rgb + 2.0 * (i.h1.rgb * N.x + i.h2.rgb * N.y + i.h3.rgb * N.z), vec3f(0.0)); } // irradiance / pi of a first order field
struct FOut { @location(0) c: vec4f, @location(1) re: vec4f }
@fragment fn fs(i: VOut) -> FOut {
  var o: FOut; let res = vec2f(F.res.xy); let D = camRay(F.cam, i.p.xy + F.jitter.xy, res); let O = F.cam.pos.xyz; let ts = bitcast<f32>(textureLoad(gA, vec2i(i.p.xy), 0).w); let V = -D; let sun = (F.opt2.x & (F_NOSUN | F_WHITE)) == 0u; let on = i.h0.x >= 0.0; let sd = F.sun.xyz;
  if (i.d.x == 0u) {
    let h = hitFromVis(O, D, i.d.y, i.d.z); if (h.t >= ts || h.t <= 0.0) { discard; } let s = surface(O, D, h, false, vec3f(0.0), vec3f(0.0), h.t * length(F.cam.up.xyz) * 2.0 / res.y); if (s.alpha <= 0.001) { discard; }
    let L = lobes(s.base, s.rough, s.metal, max(dot(s.N, V), 1e-4)); var c = s.em; let vz = h.t * dot(D, F.cam.fwd.xyz);
    if (sun && dot(s.N, sd) > 0.0) { let sh = sunShadow(s.P, s.Ng, vz); if (sh > 0.0) { let e = evalB(lobes(s.base, max(s.rough, 0.07), s.metal, max(dot(s.N, V), 1e-4)), s.N, V, sd); c += (e.d + e.s) * F.sunE.xyz * sh; } }
    let R = reflect(-V, s.N); let env = envL(R, s.rough * 5.0) * L.sA;
    if (on) { let open = sat(lum(max(i.h0.rgb + 3.0 * (i.h1.rgb * R.x + i.h2.rgb * R.y + i.h3.rgb * R.z), vec3f(0.0))) / max(lum(irr(R)), 1e-4)); c += L.dA * meanAt(i, s.N) + env * open; } else { let pr = probeLight(s.P, s.Ng, s.N, V, R); var seen = sat(lum(pr.r) / max(lum(irr(R)), 1e-6)); seen *= seen; c += L.dA * mix(irr(s.N), pr.n, pr.w) + mix(env, env * seen + pr.r * L.sA * (1.0 - seen), pr.w); c += lamps(s.P, s.N, V, L); }
    o.c = vec4f(min(c, vec3f(60000.0)) * s.alpha, s.alpha); o.re = vec4f(0.3, 0.0, 0.0, s.alpha); return o; }
  let t = distance(i.P, O); if (t >= ts) { discard; } let age = bitcast<f32>(i.d.z);
  if (i.d.x == 2u) { let r = abs(i.q); let k = exp(-6.0 * r.x * r.x) * (1.0 - r.y * r.y) * (1.0 - smoothstep(0.6, 1.0, r.x)); o.c = vec4f(i.col.rgb * k * i.col.a, 0.0); o.re = vec4f(1.0, 0.0, 0.0, sat(k * 2.0)); return o; } // light only: nothing behind it gets darker
  let R = i.s.w; var a = puff(i.q, f32(i.d.y >> 16u) / 65536.0 * 6.2832 + age * 0.8, i.d.y, age) * i.col.a; if (a <= 0.002) { discard; }
  let r2 = dot(i.q, i.q); let d = R * sqrt(max(1.0 - r2, 0.0)); a *= sat((ts - t + 0.4 * d) / (0.9 * R + 1e-4)) * sat((t - 0.1) / (0.7 * R + 0.05)); // soft at walls and at the eye
  let q3 = normalize(F.cam.right.xyz) * i.q.x + normalize(F.cam.up.xyz) * i.q.y + V * sqrt(max(1.0 - r2, 0.0)); let N = normalize(q3); var c = vec3f(0.0); // the puff is lit like a round, soft body
  if (sun) { let vz = t * dot(D, F.cam.fwd.xyz); let sh = sunShadow(i.P + V * d * 0.5 + sd * R * 0.55, sd, vz); let w = 0.5 + 0.5 * dot(N, sd); let ph = 0.36 / pow(1.36 - 1.2 * dot(D, sd), 1.5) * 0.25; c += F.sunE.xyz * sh * (w * w * INV_PI * 0.8 + ph * 0.25); }
  if (on) { c += mix(i.h0.rgb, meanAt(i, N), 0.6); } else { let pr = probeLight(i.s.xyz, vec3f(0.0), N, vec3f(0.0), -N); c += mix(irr(N) * 0.8 + irr(-N) * 0.2, pr.n * 0.8 + pr.r * 0.2, pr.w); c += lampsSoft(i.s.xyz); }
  o.c = vec4f(min(c * i.col.rgb, vec3f(60000.0)) * a, a); o.re = vec4f(0.9, 0.0, 0.0, a); return o; }
fn lamps(P: vec3f, N: vec3f, V: vec3f, L: Lobes) -> vec3f { var c = vec3f(0.0); for (var i = 0u; i < u32(PU.opt.y); i++) { let d = PU.la[i].xyz - P; let W = d * inverseSqrt(max(dot(d, d), 1e-8)); if (dot(N, W) > 0.0) { let e = evalB(lampLobes(L, i, d), N, V, W); c += (e.d + e.s) * lampAt(i, d, W) * lampShadow(PU.lb[i].w, -d, N); } } return c; }
fn lampsSoft(P: vec3f) -> vec3f { var c = vec3f(0.0); for (var i = 0u; i < u32(PU.opt.y); i++) { let d = PU.la[i].xyz - P; c += lampAt(i, d, normalize(d + vec3f(0.0, 1e-5, 0.0))) * (0.25 * INV_PI) * lampShadow(PU.lb[i].w, -d, vec3f(0.0)); } return c; }
// shadow maps: the opacity decides by chance which texels are written; the filter of the lookup and the pictures in time make it grey again
@fragment fn fsShadow(i: VOut) { if (i.d.x == 2u) { discard; } let r = fract(52.9829189 * fract(dot(floor(i.p.xy) + 5.588238 * f32(F.res.z % 64u), vec2f(0.06711056, 0.00583715)))); var a = 0.0;
  if (i.d.x == 0u) { let h = hitFromVis(i.P + F.sun.xyz, -F.sun.xyz, i.d.y, i.d.z); a = alphaAt(i.d.y, i.d.z, mats[bitcast<u32>(tris[i.d.y * 3u].w)], h.b, 0.0); } else { let age = bitcast<f32>(i.d.z); a = puff(i.q, f32(i.d.y >> 16u) / 65536.0 * 6.2832 + age * 0.8, i.d.y, age) * i.col.a; } if (r >= a) { discard; } }
