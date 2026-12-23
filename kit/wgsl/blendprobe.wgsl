// Light probes for blended surfaces and particles on the routes that trace: at each point a few short paths per picture, kept as mean radiance and its first moment.
struct PIn { p: array<vec4f, 1024> } // point; w: share of the new picture, < 0 = not in use
@group(1) @binding(0) var<uniform> I: PIn;
@group(1) @binding(1) var<storage, read_write> O4: array<vec4f>; // 4 rows of 1024
const RAYS = 8u;
var<workgroup> G: array<array<vec3f, 4>, RAYS>;
// one group for a point, one path for a thread: the paths of a point run side by side
@compute @workgroup_size(RAYS) fn main(@builtin(workgroup_id) id: vec3u, @builtin(local_invocation_index) r: u32) {
  let i = min(id.x, 1023u); let q = I.p[i]; if (q.w < 0.0) { return; } rngInit(vec2u(i, 77u + r), F.res.z, F.res.w + 991u); var m = array<vec3f, 4>(); var W0 = lobes(vec3f(0.8), 1.0, 0.0, 1.0);
  {
    // lamps seen from the point itself: a random half space, twice its share
    if (F.opt2.z > 0u) { let u = rnd2(); let z = 1.0 - 2.0 * u.x; let s = sqrt(max(0.0, 1.0 - z * z)); let n = vec3f(s * cos(6.2832 * u.y), s * sin(6.2832 * u.y), z); let p = pickLight(q.xyz, n, n, n, W0, 0u, 3u, 0.0, true); if (p.W > 0.0) { let v = shadow(q.xyz, p.w, p.w, p.dist); let c = min(p.Li * (p.W * v * 2.0 / (4.0 * PI)), vec3f(200.0)); add(&m, c, p.w); } }
    let u = rnd2(); let z = 1.0 - 2.0 * (f32(r) + u.x) / f32(RAYS); let s = sqrt(max(0.0, 1.0 - z * z)); let a = 6.2832 * (u.y + f32(r) * 0.618); let D0 = vec3f(s * cos(a), z, s * sin(a)); var O = q.xyz; var D = D0; var thr = vec3f(1.0); var c = vec3f(0.0); var wd = 0.0;
    for (var b = 0u; b < 3u; b++) { cone = vec2f(wd, 0.05); let h = traceRay(O, D, 1e9, MASK_OPAQUE, 0u); if (h.tri == NOHIT) { if (b == 0u) { c += envL(D, 3.0); } break; } wd += h.t * 0.05; let g = surface(O, D, h, false, vec3f(0.0), vec3f(0.0), wd); if (!g.light) { c += thr * g.em; }
      let V = -D; let L = lobes(g.base, max(g.rough, 0.4), g.metal, max(dot(g.N, V), 1e-4)); if ((F.opt2.x & (F_NOSUN | F_WHITE)) == 0u && dot(g.N, F.sun.xyz) > 0.0) { let e = evalB(L, g.N, V, F.sun.xyz); c += thr * (e.d + e.s) * F.sunE.xyz * shadow(g.P, g.Ng, F.sun.xyz, 1e9); }
      let p = pickLight(g.P, g.N, g.N, V, L, 1u, 1u, 3.0, true); if (p.W > 0.0) { let v = shadow(g.P, g.Ng, p.w, p.dist); let e = evalB(L, g.N, V, p.w); c += thr * (e.d + e.s) * p.Li * (p.W * v); }
      thr *= L.dA + L.sA; let w = rnd2(); let k = sqrt(w.x); D = basis(g.N) * vec3f(k * cos(6.2832 * w.y), k * sin(6.2832 * w.y), sqrt(1.0 - w.x)); if (dot(D, g.Ng) <= 0.0) { break; } O = offs(g.P, g.Ng); }
    c = min(c, vec3f(400.0)); if (any(c != c)) { c = vec3f(0.0); } add(&m, c, D0); }
  G[r] = m; workgroupBarrier(); if (r != 0u) { return; }
  for (var k = 0u; k < 4u; k++) { var n = vec3f(0.0); for (var s = 0u; s < RAYS; s++) { n += G[s][k]; } n /= f32(RAYS); let j = i + k * 1024u; O4[j] = vec4f(mix(O4[j].xyz, n, q.w), 1.0); } }
fn add(m: ptr<function, array<vec3f, 4>>, c: vec3f, d: vec3f) { (*m)[0] += c; (*m)[1] += c * d.x; (*m)[2] += c * d.y; (*m)[3] += c * d.z; }
