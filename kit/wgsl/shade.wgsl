struct Surf { P: vec3f, Ng: vec3f, N: vec3f, Ns: vec3f, base: vec3f, rough: f32, metal: f32, em: vec3f, kind: u32, mat: u32, entering: bool, ior: f32, light: bool, alpha: f32, pick: f32 } // pick: what the choice of lamps takes for the brightness (textured emission is brighter here and darker there)

fn pickLum(M: Material) -> f32 { let m = f32(M.bits >> 24u) / 255.0; return lum(M.emissive) * m * m; }
// emission of a point of a lamp triangle with an image
fn emitAt(ti: u32, M: Material, b: vec2f) -> vec3f { let q = ti * 3u; if ((M.bits & 4095u) == 0u) { return M.emissive; } let A1 = bitcast<vec4f>(attrs[q + 1u]); let r = attrs[q + 2u]; let bw = vec3f(1.0 - b.x - b.y, b); let z = vec2f(0.0); var t = Tc(A1.xy * bw.x + A1.zw * bw.y + bitcast<vec2f>(r.xy) * bw.z, z, z); if ((M.bits & MB_XF) != 0u) { var u = t; if ((M.bits & MB_TWO) != 0u) { u.uv = unpack2x16float(attrs[q].w) * bw.x + unpack2x16float(r.z) * bw.y + unpack2x16float(r.w) * bw.z; } t = place(M, 3u, t, u); }
  return M.emissive * textureSampleLevel(texDiff, sAniso, t.uv, i32(M.bits & 4095u) - 1, 2.0).rgb; }
// uv-space gradients: primary hits use ray differentials (gx, gy = change of direction per pixel), others an isotropic cone of width w
fn surface(O: vec3f, D: vec3f, h: Hit, primary: bool, gx: vec3f, gy: vec3f, w: f32) -> Surf {
  var s: Surf; let q = h.tri * 3u; let r0 = tris[q]; let r1 = tris[q + 1u]; let r2 = tris[q + 2u]; let v0 = r0.xyz; let e1 = r1.xyz - v0; let e2 = r2.xyz - v0; let bw = vec3f(1.0 - h.b.x - h.b.y, h.b);
  let id = (insts[h.inst].flags & 1u) != 0u; let A0 = attrs[q]; let A1 = bitcast<vec4f>(attrs[q + 1u]); let A2 = bitcast<vec2f>(attrs[q + 2u].xy); var P = v0 + e1 * bw.y + e2 * bw.z; var ng = cross(e1, e2); let area2 = length(ng); ng /= area2;
  var n = normalize(octDec(A0.x) * bw.x + octDec(A0.y) * bw.y + octDec(A0.z) * bw.z); var E1 = e1; var E2 = e2;
  if (!id) { let m = insts[h.inst].m; let iv = insts[h.inst].inv; P = mul34(m, P); E1 = mul33(m, e1); E2 = mul33(m, e2); ng = normalize(mulT33(iv, ng)); n = normalize(mulT33(iv, n)); }
  let m = bitcast<u32>(r0.w); let M = mats[m]; s.mat = m; s.kind = M.kind; s.ior = M.ior; s.light = bitcast<u32>(r1.w) != NOHIT; let facing = dot(ng, D) < 0.0; s.entering = facing; if (!facing) { ng = -ng; n = -n; } if (dot(n, ng) < 0.0) { n = ng; }
  s.Ns = n; var uv = A1.xy * bw.x + A1.zw * bw.y + A2 * bw.z; var du1 = A1.zw - A1.xy; var du2 = A2 - A1.xy; var base = M.base; var rough = M.rough; var metal = M.metal; var nm = vec3f(0.0, 0.0, 1.0); var em = M.emissive; let ops = unpack2x16float(M.op); var alpha = ops.x;
  let two = (M.bits & MB_TWO) != 0u; let col = vec3u(A0.w, attrs[q + 2u].zw); if (!two && any(col != vec3u(0xffffffffu))) { let c = col8(col.x) * bw.x + col8(col.y) * bw.y + col8(col.z) * bw.z; base *= c.rgb; alpha *= c.a; }
  if ((M.diff & M.nor & M.arm) != -1 || (M.bits & 4095u) != 0u) {
    var ddx: vec2f; var ddy: vec2f; var bx = vec2f(0.0); var by = vec2f(0.0);
    if (primary) { let k = dot(P - O, ng); let Dx = D + gx; let Dy = D + gy; let px = Dx * (k / min(dot(Dx, ng), -1e-4)) - (P - O); let py = Dy * (k / min(dot(Dy, ng), -1e-4)) - (P - O);
      let a = dot(E1, E1); let b = dot(E1, E2); let c = dot(E2, E2); let i = 1.0 / max(a * c - b * b, 1e-20); let sx = vec2f(dot(px, E1), dot(px, E2)); let sy = vec2f(dot(py, E1), dot(py, E2)); bx = vec2f((c * sx.x - b * sx.y) * i, (a * sx.y - b * sx.x) * i); by = vec2f((c * sy.x - b * sy.y) * i, (a * sy.y - b * sy.x) * i); ddx = du1 * bx.x + du2 * bx.y; ddy = du1 * by.x + du2 * by.y; }
    else { let k = w * sqrt(abs(du1.x * du2.y - du1.y * du2.x) / max(area2, 1e-20)); ddx = vec2f(k, 0.0); ddy = vec2f(0.0, k); }
    ddx *= F.opt.x; ddy *= F.opt.x; let A = Tc(uv, ddx, ddy); var tD = A; var tA = A; var tN = A; var tE = A;
    if ((M.bits & MB_XF) != 0u) { var B = A; var dv1 = du1; var dv2 = du2; if (two) { let w0 = unpack2x16float(col.x); dv1 = unpack2x16float(col.y) - w0; dv2 = unpack2x16float(col.z) - w0; B.uv = w0 + dv1 * bw.y + dv2 * bw.z; if (primary) { B.x = (dv1 * bx.x + dv2 * bx.y) * F.opt.x; B.y = (dv1 * by.x + dv2 * by.y) * F.opt.x; } else { let k = w * sqrt(abs(dv1.x * dv2.y - dv1.y * dv2.x) / max(area2, 1e-20)) * F.opt.x; B.x = vec2f(k, 0.0); B.y = vec2f(0.0, k); } }
      tD = place(M, 0u, A, B); tN = place(M, 1u, A, B); tA = place(M, 2u, A, B); tE = place(M, 3u, A, B); let r = mats[M.xf + 1u]; if (r.kind == 1u) { du1 = dv1; du2 = dv2; } let m2 = mat2x2f(r.base.x, r.emissive.x, r.base.y, r.emissive.y); du1 = m2 * du1; du2 = m2 * du2; }
    if (M.diff >= 0) { let t = textureSampleGrad(texDiff, sAniso, tD.uv, M.diff, tD.x, tD.y); base *= t.rgb; alpha *= t.a; }
    if (M.arm >= 0) { let a = textureSampleGrad(texArm, sAniso, tA.uv, M.arm, tA.x, tA.y).rg; rough *= a.x; metal *= a.y; }
    if (M.nor >= 0) { let x = (textureSampleGrad(texNor, sAniso, tN.uv, M.nor, tN.x, tN.y).rg * 2.0 - 1.0); nm = vec3f(x * ops.y, sqrt(max(0.0, 1.0 - dot(x, x)))); }
    if ((M.bits & 4095u) != 0u) { em *= textureSampleGrad(texDiff, sAniso, tE.uv, i32(M.bits & 4095u) - 1, tE.x, tE.y).rgb; }
  }
  if (M.nor >= 0 && (F.opt2.x & F_SIMPLE) == 0u) { let det = du1.x * du2.y - du1.y * du2.x; if (abs(det) > 1e-14) { let sg = sign(det); var T = (E1 * du2.y - E2 * du1.y) * sg; T = T - n * dot(n, T); let l = dot(T, T); if (l > 1e-20) { T *= inverseSqrt(l); let B = cross(n, T) * sg; let Tn = normalize(T * nm.x - B * nm.y + n * nm.z); n = Tn; } } }
  let c = dot(n, -D); if (c < 0.02) { n = normalize(n - D * (0.02 - c)); }
  s.P = P; s.Ng = ng; s.N = n; s.base = base; s.rough = clamp(rough, 0.02, 1.0); s.metal = metal; s.em = select(vec3f(0.0), em * insts[h.inst].lo.w, facing || !s.light); s.pick = pickLum(M) * insts[h.inst].lo.w; s.alpha = select(1.0, alpha, (M.bits & (MB_CUT | MB_BLEND)) != 0u); return s;
}
const EW = 1024u; const EH = 512u;
fn envPdf(d: vec3f) -> f32 { let uv = envUv(d); let p = vec2u(min(u32(uv.x * f32(EW)), EW - 1u), min(u32(uv.y * f32(EH)), EH - 1u)); return envTab[p.y * EW + p.x].z; }
fn envSample(u: vec4f) -> vec4f { let k = min(u32(u.x * f32(EW * EH)), EW * EH - 1u); let e = envTab[k]; let i = select(bitcast<u32>(e.y), k, u.y < e.x); let uv = (vec2f(f32(i % EW), f32(i / EW)) + u.zw) / vec2f(f32(EW), f32(EH)); let ph = (uv.x - 0.5) * 2.0 * PI; let th = uv.y * PI; return vec4f(sin(th) * cos(ph), cos(th), sin(th) * sin(ph), envTab[i].z); }
// spherical rectangle (Urena, Fajardo, King 2013)
struct SRect { o: vec3f, x: vec3f, y: vec3f, z: vec3f, z0: f32, x0: f32, y0: f32, x1: f32, y1: f32, b0: f32, b1: f32, k: f32, S: f32 }
fn srect(p: Portal, o: vec3f) -> SRect {
  var q: SRect; q.o = o; q.x = p.u.xyz * p.u.w; q.y = p.v.xyz * p.v.w; q.z = p.n.xyz; let ex = 1.0 / p.u.w; let ey = 1.0 / p.v.w; let d = p.o.xyz - o; q.z0 = dot(d, q.z); if (q.z0 > 0.0) { q.z = -q.z; q.z0 = -q.z0; }
  q.x0 = dot(d, q.x); q.y0 = dot(d, q.y); q.x1 = q.x0 + ex; q.y1 = q.y0 + ey; let v00 = vec3f(q.x0, q.y0, q.z0); let v01 = vec3f(q.x0, q.y1, q.z0); let v10 = vec3f(q.x1, q.y0, q.z0); let v11 = vec3f(q.x1, q.y1, q.z0);
  let n0 = normalize(cross(v00, v10)); let n1 = normalize(cross(v10, v11)); let n2 = normalize(cross(v11, v01)); let n3 = normalize(cross(v01, v00)); let g0 = acos(clamp(-dot(n0, n1), -1.0, 1.0)); let g1 = acos(clamp(-dot(n1, n2), -1.0, 1.0)); let g2 = acos(clamp(-dot(n2, n3), -1.0, 1.0)); let g3 = acos(clamp(-dot(n3, n0), -1.0, 1.0));
  q.b0 = n0.z; q.b1 = n2.z; q.k = 2.0 * PI - g2 - g3; q.S = max(g0 + g1 - q.k, 0.0); return q; }
fn srectSample(q: SRect, u: vec2f) -> vec3f { let au = u.x * q.S + q.k; let fu = (cos(au) * q.b0 - q.b1) / sin(au); var cu = 1.0 / sqrt(fu * fu + q.b0 * q.b0) * select(-1.0, 1.0, fu > 0.0); cu = clamp(cu, -1.0, 1.0); var xu = -(cu * q.z0) / max(sqrt(1.0 - cu * cu), 1e-7); xu = clamp(xu, q.x0, q.x1); let d = sqrt(xu * xu + q.z0 * q.z0); let h0 = q.y0 / sqrt(d * d + q.y0 * q.y0); let h1 = q.y1 / sqrt(d * d + q.y1 * q.y1); let hv = h0 + u.y * (h1 - h0); let h2 = hv * hv; let yv = select(q.y1, hv * d / sqrt(max(1.0 - h2, 1e-9)), h2 < 0.999999); return normalize(q.x * xu + q.y * yv + q.z * q.z0); }
fn inPortal(p: Portal, o: vec3f, d: vec3f) -> bool { let c = dot(d, p.n.xyz); if (c > -1e-6) { return false; } let t = dot(p.o.xyz - o, p.n.xyz) / c; let q = o + d * t - p.o.xyz; let a = dot(q, p.u.xyz) * p.u.w * p.u.w; let b = dot(q, p.v.xyz) * p.v.w * p.v.w; return t > 0.0 && a >= 0.0 && a <= 1.0 && b >= 0.0 && b <= 1.0; }
const P_PORTAL = 0.8;
fn skyPdf(o: vec3f, d: vec3f) -> f32 { let n = F.opt2.y; if (n == 0u) { return envPdf(d); } var S = 0.0; var hit = false; for (var i = 0u; i < n; i++) { let p = F.portal[i]; S += srect(p, o).S; hit = hit || inPortal(p, o, d); } if (!hit) { return 0.0; } return P_PORTAL / max(S, 1e-6) + (1.0 - P_PORTAL) * envPdf(d); }
fn lampPdf(pick: f32, c: f32, d2: f32) -> f32 { return pick / max(F.opt3.x, 1e-9) * d2 / max(c, 1e-6); } // solid angle, power-proportional choice
struct Pick { w: vec3f, dist: f32, Li: vec3f, W: f32, srcPdf: f32 } // W = unbiased contribution weight (1/pdf-like)
// resampled choice between sky directions and points on emitters; one shadow ray is traced for the winner by the caller
fn pickLight(P: vec3f, N: vec3f, Nd: vec3f, V: vec3f, L: Lobes, nSky: u32, nLamp: u32, lod: f32, last: bool) -> Pick {
  var best = Pick(vec3f(0.0), 0.0, vec3f(0.0), 0.0, 0.0); var wsum = 0.0; var ph = 0.0; let np = F.opt2.y; var S: array<f32, 4>; var tot = 0.0; for (var i = 0u; i < np; i++) { S[i] = srect(F.portal[i], P).S; tot += S[i]; }
  for (var k = 0u; k < nSky; k++) { var d: vec3f; var pdf: f32; let c = rnd();
    if (np > 0u && c < P_PORTAL) { var r = rnd() * tot; var i = 0u; while (i + 1u < np && r > S[i]) { r -= S[i]; i++; } d = srectSample(srect(F.portal[i], P), rnd2()); pdf = P_PORTAL / max(tot, 1e-6) + (1.0 - P_PORTAL) * envPdf(d); }
    else { let e = envSample(vec4f(rnd2(), rnd2())); d = e.xyz; pdf = e.w; if (np > 0u) { var ok = false; for (var i = 0u; i < np; i++) { ok = ok || inPortal(F.portal[i], P, d); } if (!ok) { continue; } pdf = P_PORTAL / max(tot, 1e-6) + (1.0 - P_PORTAL) * pdf; } }
    if (max(dot(N, d), dot(Nd, d)) <= 0.0 || pdf <= 0.0) { continue; } let Li = envL(d, lod); let e = evalB2(L, N, Nd, V, d); let mis = select(pdf / (pdf + e.pdf), 1.0, last); let t = lum(Li * (e.d + e.s)) * mis; let w = t / (pdf * f32(nSky)); wsum += w; if (rnd() * wsum < w) { best = Pick(d, 1e9, Li * mis, 0.0, pdf); ph = t; } }
  if (F.opt2.z > 0u) { for (var k = 0u; k < nLamp; k++) { let j = min(u32(rnd() * f32(F.opt2.z)), F.opt2.z - 1u); let a = lightTab[j]; let i = select(bitcast<u32>(a.y), j, rnd() < a.x); let ti = bitcast<u32>(lightTab[i].z); let li = bitcast<u32>(lightTab[i].w); let q = ti * 3u; var v0 = tris[q].xyz; var e1 = tris[q + 1u].xyz - v0; var e2 = tris[q + 2u].xyz - v0; var ln = normalize(cross(e1, e2)); if ((insts[li].flags & 1u) == 0u) { let M = insts[li].m; ln = normalize(mulT33(insts[li].inv, ln)); v0 = mul34(M, v0); e1 = mul33(M, e1); e2 = mul33(M, e2); } var u = rnd2(); if (u.x + u.y > 1.0) { u = 1.0 - u; } let X = v0 + e1 * u.x + e2 * u.y; var d = X - P; let d2 = dot(d, d); let ds = sqrt(d2); d /= ds; let c = -dot(ln, d); if (c <= 0.0 || max(dot(N, d), dot(Nd, d)) <= 0.0) { continue; }
    let ML = mats[bitcast<u32>(tris[q].w)]; let Li = emitAt(ti, ML, u) * insts[li].lo.w; let pdf = lampPdf(pickLum(ML) * insts[li].lo.w, c, d2); let e = evalB2(L, N, Nd, V, d); let mis = select(pdf / (pdf + e.pdf), 1.0, last); let t = lum(Li * (e.d + e.s)) * mis; let w = t / (pdf * f32(nLamp)); wsum += w; if (rnd() * wsum < w) { best = Pick(d, ds * 0.9995, Li * mis, 0.0, pdf); ph = t; } } }
  if (ph > 0.0) { best.W = wsum / ph; } return best;
}
fn shadow(P: vec3f, Ng: vec3f, d: vec3f, dist: f32) -> f32 { if (dot(Ng, d) <= 0.0) { return 0.0; } return shadowRay(offs(P, Ng), d, dist); }
