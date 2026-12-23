// Updates a few probes of the plain route: 32 rays each. What a ray hits is lit by the sun and one lamp (with a shadow ray) and by the probes of the picture before, so light bounces on without limit.
struct PQ { n: vec4u /* probes, longest memory (updates), share of the remembered bounce light that still counts (float), - */, id: array<vec4u, 512> /* probe index; bit 31: new place, forget */ }
@group(1) @binding(1) var<uniform> Q: PQ;
@group(1) @binding(2) var oI: texture_storage_2d<rgba16float, write>;
@group(1) @binding(3) var oD: texture_storage_2d<rgba16float, write>;
const NR = 32u; const WG = 16u; var<workgroup> rad: array<vec4f, 32>; var<workgroup> dir: array<vec4f, 32>; // light, distance (negative: hit from behind)
fn unocta(p0: vec2f) -> vec3f { var p = p0; if (abs(p.x) > 1.0) { p = vec2f(sign(p.x) * 2.0 - p.x, -p.y); } if (abs(p.y) > 1.0) { p = vec2f(-p.x, sign(p.y) * 2.0 - p.y); } var v = vec3f(p, 1.0 - abs(p.x) - abs(p.y)); if (v.z < 0.0) { v = vec3f((1.0 - abs(v.yx)) * select(vec2f(-1.0), vec2f(1.0), v.xy >= vec2f(0.0)), v.z); } return normalize(v); }
@compute @workgroup_size(16) fn main(@builtin(workgroup_id) wid: vec3u, @builtin(local_invocation_index) li: u32) {
  let raw = Q.id[wid.x >> 2u][wid.x & 3u]; let fresh = (raw & 0x80000000u) != 0u; let i = i32(raw & 0x7fffffffu); let s = PU.pg.w; let base = vec3i(PU.pg.xyz); let m = vec3i(i % PDIM.x, i / (PDIM.x * PDIM.z), (i / PDIM.x) % PDIM.z); let c = base + (((m - base) % PDIM) + PDIM) % PDIM; let O = (vec3f(c) + 0.5) * s;
  rngInit(vec2u(u32(i), 77u), F.res.z, F.res.w); let z = 2.0 * rnd() - 1.0; let ph = 2.0 * PI * rnd(); let B = basis(vec3f(sqrt(max(1.0 - z * z, 0.0)) * vec2f(cos(ph), sin(ph)), z)); let turn = rnd() * 2.0 * PI;
  for (var k = li; k < NR; k += WG) { let y = 1.0 - (2.0 * f32(k) + 1.0) / f32(NR); let r = sqrt(1.0 - y * y); let a = turn + f32(k) * 2.39996323; let D = B * vec3f(r * cos(a), r * sin(a), y); rngInit(vec2u(u32(i), 100u + k), F.res.z, F.res.w); let h = closest(O, D, 1e9, MASK_OPAQUE); var L = vec3f(0.0); var t = h.t;
    if (h.tri == NOHIT) { L = envL(D, 4.0); t = 1e3; } else { let q = surface(O, D, h, false, vec3f(0.0), vec3f(0.0), h.t * 0.35);
      if (!q.entering) { t = -h.t; } else { let al = min(q.base, vec3f(0.95)); let sd = F.sun.xyz; let cs = dot(q.Ns, sd); if (cs > 0.0 && (F.opt2.x & (F_NOSUN | F_WHITE)) == 0u) { L += al * INV_PI * cs * F.sunE.xyz * shadow(q.P, q.Ng, sd, 1e9); }
        let lb = Lobes(al, vec3f(0.0), vec3f(0.0), vec3f(1.0), 1.0, 0.0); let p = pickLight(q.P, q.Ns, q.Ns, q.Ns, lb, 0u, 2u, 3.0, true); if (p.W > 0.0) { L += al * INV_PI * max(dot(q.Ns, p.w), 0.0) * p.Li * p.W * shadow(q.P, q.Ng, p.w, p.dist); }
        let e = probeLight(q.P, q.Ng, q.Ns, -D, q.Ns); L += al * mix(irr(q.Ns), e.n * bitcast<f32>(Q.n.z), e.w); } }
    rad[k] = vec4f(min(L, vec3f(6e4)), t); dir[k] = vec4f(D, 0.0); }
  workgroupBarrier(); var back = 0u; for (var k = 0u; k < NR; k++) { if (rad[k].w < 0.0) { back++; } }
  let at = vec2i(i % PCOL, i / PCOL) * 8; let far = s * 2.6;
  for (var k = li; k < 64u; k += WG) { let p = vec2i(i32(k & 7u), i32(k >> 3u)); let v = unocta((vec2f(p) - 0.5) / 6.0 * 2.0 - 1.0); var sL = vec3f(0.0); var wL = 0.0;
    for (var j = 0u; j < NR; j++) { let g = dot(v, dir[j].xyz); if (g <= 0.0) { continue; } let R = rad[j]; if (R.w > 0.0) { sL += R.rgb * g; } wL += g; }
    let old = textureLoad(prI, at + p, 0); let n = min(select(old.a, 0.0, fresh) + 1.0, f32(Q.n.y)); textureStore(oI, at + p, vec4f(mix(old.rgb, sL / max(wL, 1e-4), 1.0 / n), select(n, 0.0, back * 4u > NR))); }
  for (var k = li; k < 256u; k += WG) { let p = vec2i(i32(k & 15u), i32(k >> 4u)); let v = unocta((vec2f(p) - 0.5) / 14.0 * 2.0 - 1.0); var sD = vec3f(0.0); // w = weight so far, so that directions few rays took keep their memory
    for (var j = 0u; j < NR; j++) { let g = dot(v, dir[j].xyz); if (g < 0.9) { continue; } let R = rad[j]; let d = min(select(R.w, -0.2 * R.w, R.w < 0.0), far); let x = g * g; let x4 = x * x * x * x; let x16 = x4 * x4 * x4 * x4; let w = x16 * x16; sD += vec3f(d, d * d, 1.0) * w; }
    var old = textureLoad(prD, at * 2 + p, 0).xyz; if (fresh) { old = vec3f(0.0); } old.z = min(old.z, 12.0); let W = old.z + sD.z; if (W < 1e-3) { textureStore(oD, at * 2 + p, vec4f(far, far * far, 0.0, 0.0)); } else { textureStore(oD, at * 2 + p, vec4f((old.xy * old.z + sD.xy) / W, W, 0.0)); } } }
