// Light cache: every near-surface cell keeps the light its surface sends out (diffuse); rays that hit it read last frame's cache, so light bounces without limit.
@group(1) @binding(8) var alb: texture_3d<f32>;
@group(1) @binding(9) var nor: texture_3d<f32>;
@group(1) @binding(10) var dis: texture_3d<f32>;
@group(1) @binding(11) var radP: texture_3d<f32>;
@group(1) @binding(12) var radW: texture_storage_3d<rgba16float, write>;
@compute @workgroup_size(4, 4, 4) fn main(@builtin(global_invocation_id) id: vec3u) { let N = i32(SD.n.x); let slab = u32(SD.reg.x); let lv = SD.reg.w; let tx = vec3u(id.xy, id.z + slab); if (any(tx >= vec3u(SD.n.x))) { return; } let lo = SD.lo[lv].xyz; let v = lo + (((vec3i(tx) - lo) % N) + N) % N; let c = SD.cell[lv]; let n4 = textureLoad(nor, tx, 0); let d = textureLoad(dis, tx, 0).x;
  if (n4.w < 0.5 || d > 1.75 * c) { textureStore(radW, tx, vec4f(0.0)); return; } rngInit(tx.xy + vec2u(tx.z * 131u, u32(lv) * 977u), SD.n.z, F.res.w); let n = normalize(n4.xyz); let a = textureLoad(alb, tx, 0).rgb; let base = min(a * a, vec3f(0.95)); let P = (vec3f(v) + 0.5) * c - n * d;
  let L = Lobes(base, vec3f(0.0), vec3f(0.0), vec3f(1.0), 1.0, 0.0); var Lo = vec3f(0.0); const RAYS = 2;
  if (dot(n, F.sun.xyz) > 0.0 && F.sunE.x + F.sunE.y + F.sunE.z > 0.0) { var v: f32; if ((SD.n.w & SF_SUNCELL) != 0u) { v = shadow(P + n * 0.6 * c, n, F.sun.xyz, 1e9); } else { v = sdVis(P, n, F.sun.xyz, 1e9); } /* a low sun slips past the coarse field: a real ray */ Lo += base * INV_PI * dot(n, F.sun.xyz) * F.sunE.xyz * v; }
  for (var k = 0; k < RAYS; k++) { let p = pickLight(P, n, n, n, L, 2u, 2u, 3.0, true); if (p.W > 0.0) { let e = base * INV_PI * max(dot(n, p.w), 0.0); Lo += e * p.Li * p.W * sdVis(P, n, p.w, p.dist) / f32(RAYS); }
    let u = rnd2(); let r = sqrt(u.x); let W = basis(n) * vec3f(r * cos(2.0 * PI * u.y), r * sin(2.0 * PI * u.y), sqrt(1.0 - u.x)); let h = sdRay(P, n, W); if (h.t >= 0.0) { Lo += base * h.L / f32(RAYS); } }
  let pr = textureLoad(radP, tx, 0); var cap = min(select(24.0, 5.0, SD.n.z < 48u), SD.light.x); for (var i = 0; i < 4; i++) { if (distance(P, SD.ball[i].xyz) < SD.ball[i].w) { cap = min(cap, SD.ballCap[i]); } } /* short memory while the bounces still build up */ let cnt = min(round(pr.a * 32.0) + 1.0, cap); let old = pr.rgb / max(pr.a, 1e-4) * SD.owed[lv * 4 + i32(tx.z) * 4 / N].xyz; let r = select(mix(old, Lo, 1.0 / cnt), Lo, pr.a <= 0.0); textureStore(radW, tx, vec4f(r, 1.0) * (cnt / 32.0)); }
