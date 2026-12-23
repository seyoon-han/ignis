// One path per pixel from the primary surface in the G-buffer.
// outD: diffuse light (on the smooth normal) / albedo; outS: specular light / specular albedo; w = hit distance of the bounce ray. outL: xyz = luminance-weighted direction of the diffuse light, w = sun visibility.
// The sun on the primary surface is not in outD/outS: the composite evaluates it exactly and multiplies by the denoised visibility.
// Pixels on glass: outD = what is seen through it / total albedo behind, outS = what it reflects.
@group(1) @binding(0) var gA: texture_2d<u32>;
@group(1) @binding(1) var gB: texture_2d<u32>;
@group(1) @binding(2) var outD: texture_storage_2d<rgba16float, write>;
@group(1) @binding(3) var outS: texture_storage_2d<rgba16float, write>;
@group(1) @binding(5) var outL: texture_storage_2d<rgba16float, write>;
@group(1) @binding(4) var<storage, read_write> accum: array<vec4f>; // reference mode: running sum of full radiance
const RS_ROUGH = 0.2; // from this roughness on one reservoir serves the diffuse and the specular lobe
const NEE_SKY1 = 4u; const NEE_LAMP1 = 2u;
fn clampL(c: vec3f, first: bool) -> vec3f { let m = F.opt.z; if (m <= 0.0) { return c; } let l = lum(c); return select(c, c * (m / l), l > m); }
var<private> sumD: vec4f; var<private> sumS: vec4f; var<private> sumL: vec4f; var<private> hits: vec2f; // sums over the paths of one pixel; hit distances are averaged over the paths that have one
fn onePath(id: vec2u, k: u32) {
  rngInit(id, F.res.z, F.res.w + k * 7919u); let res = vec2f(F.res.xy); let px = vec2f(id) + 0.5 + F.jitter.xy; var O = F.cam.pos.xyz; var D = camRay(F.cam, px, res); let D0 = D; let pw = length(F.cam.up.xyz) * 2.0 / res.y;
  let a = textureLoad(gA, id, 0); let b = textureLoad(gB, id, 0); let isGlass = ((a.y >> 16u) & 1u) == 1u; let ref_ = (F.opt2.x & F_REF) != 0u;
  var cD = vec3f(0.0); var cS = vec3f(0.0); var cE = vec3f(0.0); var hitD = 0.0; var hitS = 0.0; var thr = vec3f(1.0); var chan = 0u; var L1 = vec3f(0.0); var vis = 0.0; var W0 = vec3f(0.0); var neeD = vec3f(0.0); var sunMis = true; var minR = 0.0; var cR = vec3f(0.0); var aL = vec3f(0.0); var aX = vec3f(0.0); var aN = vec3f(0.0); var aw = 0.0; var ag = 0.0; var bX = vec3f(0.0); var bN = vec3f(0.0); var bg = 0.0; var bw = 0.0; let rs = false; // chan 0 = primary not left yet, 1 = diffuse / transmitted, 2 = specular / reflected, 3 = kept for the reservoir pass
  var alb0D = vec3f(1.0); var alb0S = vec3f(1.0); var prevP = O; var prevPdf = 0.0; var delta = true; var width = 0.0; var spread = pw; var tot = 0.0; let maxB = u32(F.opt.y); var diffuseSeen = false;
  let all_ = ref_ && (F.opt2.x & F_BLENDS) != 0u; // the reference meets blended surfaces from the camera on
  if (b.y == NOHIT && !isGlass && !all_) { cE = envL(D, 0.0) + sunL(D); }
  else { for (var bounce = 0u; bounce < maxB + 8u; bounce++) {
    var s: Surf; let first = bounce == 0u && !isGlass && !all_;
    if (first) { s.N = octDec(b.w); s.Ns = select(octDec(a.x), s.N, ref_); s.Ng = octDec(b.x); let t = bitcast<f32>(a.w); s.P = O + D * t; if (((a.y >> 20u) & 1u) == 1u) { s.P += s.Ng * max(bitcast<f32>(F.lodv.y), t * bitcast<f32>(F.lodv.z)); } /* a cluster LOD surface: the ray tree is a coarser cut of it, rays start this far above it */ s.rough = max(f32(a.y & 255u) / 255.0, 0.02); s.metal = f32((a.y >> 8u) & 255u) / 255.0; let q = vec3f(vec3u(a.z, a.z >> 11u, a.z >> 22u) & vec3u(2047u, 2047u, 1023u)) / vec3f(2047.0, 2047.0, 1023.0); s.base = q * q; s.kind = 0u; if (((a.y >> 21u) & 1u) == 1u) { s.em = e5dec(b.z); } else { s.em = select(vec3f(0.0), mats[b.z & 0xffffu].emissive * insts[b.z >> 16u].lo.w, ((a.y >> 17u) & 1u) == 1u); } width = t * pw; tot = t; }
    else {
      cone = vec2f(width, spread); let h = closest(O, D, 1e9, select(MASK_ALL, MASK_OPAQUE, diffuseSeen));
      if (bounce == 1u && chan != 0u) { let hd = select(h.t, 100.0, h.tri == NOHIT); if (chan == 1u) { hitD = hd; } else { hitS = hd; } }
      if (bounce == 1u && chan == 3u) { bX = O + D * select(h.t, 1e4, h.tri == NOHIT); bN = -D; }
      if (h.tri == NOHIT) { let lod = select(0.0, 3.0, !ref_ && diffuseSeen); var L = envL(D, lod); var Ls = sunL(D); if (!delta) { L *= prevPdf / (prevPdf + skyPdf(prevP, D)); Ls *= select(0.0, prevPdf / (prevPdf + F.sunE.w), sunMis); } sunMis = true; let c = clampL(thr * (L + Ls), false); if (chan == 1u) { cD += c; } else if (chan == 2u) { cS += c; } else { cR += c; } break; }
      sunMis = true; width += h.t * spread; s = surface(O, D, h, false, vec3f(0.0), vec3f(0.0), width); s.Ns = s.N; tot += h.t; if (bounce == 1u && chan == 3u) { bN = s.Ng; }
      if (any(s.em > vec3f(0.0))) { var w = 1.0; if (!delta && s.light) { w = prevPdf / (prevPdf + lampPdf(s.pick, max(dot(s.Ng, -D), 0.0), h.t * h.t)); } let c = clampL(thr * s.em * w, false); if (chan == 1u) { cD += c; } else if (chan == 2u) { cS += c; } else { cR += c; } }
    }
    if (first) { cE += s.em; }
    if (s.kind != 0u) { // smooth glass: choose reflection or refraction by Fresnel (thin sheets pass straight through)
      let c = min(abs(dot(s.N, D)), 1.0); let eta = select(s.ior, 1.0 / s.ior, s.entering || s.kind == 2u); var fr = dielF(c, eta); if (s.kind == 2u) { fr = 2.0 * fr / (1.0 + fr); }
      var pr = fr; if (bounce == 0u && !ref_) { pr = clamp(fr, 0.2, 0.9); if (fr >= 1.0) { pr = 1.0; } } let refl = rnd() < pr; if (bounce == 0u) { chan = select(1u, 2u, refl); thr *= select((1.0 - fr) / max(1.0 - pr, 1e-4), fr / pr, refl); }
      if (refl) { D = reflect(D, s.N); if (dot(D, s.Ng) < 0.0) { D = normalize(D - s.Ng * 2.0 * dot(D, s.Ng)); } O = offs(s.P, s.Ng); } else { if (s.kind == 1u) { let r = refract(D, s.N, eta); if (dot(r, r) > 0.0) { D = normalize(r); } } O = offs(s.P, -s.Ng); if (dot(D, s.Ng) > 0.0) { O = offs(s.P, s.Ng); } }
      if (bounce > maxB + 6u) { break; } continue; }
    let V = -D; if ((F.opt2.x & F_SIMPLE) == 0u) { s.rough = max(s.rough, minR); } /* path regularisation: no surface is sharper than the blur of the bounces before it */ let L = lobes(s.base, s.rough, s.metal, max(dot(s.N, V), 1e-4)); if (first) { alb0D = max(L.dA, vec3f(1e-3)); alb0S = max(L.sA, vec3f(1e-3)); } let sunNee = first && !ref_ && s.rough > 0.1; if (sunNee) { sunMis = false; }
    cone = vec2f(width, 0.005); let last = bounce >= maxB; // no bounce ray follows the last vertex, so its light samples carry full weight
    // direct light: sun, then one resampled sky-or-lamp sample
    var dD = vec3f(0.0); var dS = vec3f(0.0);
    if ((F.opt2.x & (F_NOSUN | F_WHITE)) == 0u) { let u = rnd2(); let ct = 1.0 - u.x * (1.0 - F.sun.w); let st = sqrt(max(0.0, 1.0 - ct * ct)); let w = basis(F.sun.xyz) * vec3f(st * cos(2.0 * PI * u.y), st * sin(2.0 * PI * u.y), ct); let e = evalB(L, s.N, V, w); let seen = first && !ref_; if (seen || e.pdf > 0.0) { let v = shadow(s.P, s.Ng, w, 1e9); if (seen) { vis = v; } else if (v > 0.0) { let m = v * select(F.sunE.w / (F.sunE.w + e.pdf), 1.0, last); dD += e.d * F.sunE.xyz * m; dS += e.s * F.sunE.xyz * m; } } }
    { let lod = select(0.0, 3.0, !ref_ && (bounce > 0u || s.rough > 0.3)); let p = pickLight(s.P, s.N, s.Ns, V, L, select(1u, u32(F.opt3.z), first), select(1u, u32(F.opt3.w), first), lod, last); if (p.W > 0.0) { let v = shadow(s.P, s.Ng, p.w, p.dist); if (v > 0.0) { let e = evalB2(L, s.N, s.Ns, V, p.w); let c = e.d * p.Li * (p.W * v); if (first && rs) { ag = select(max(dot(s.Ns, p.w), 0.0) * INV_PI, e.pdf, s.rough >= RS_ROUGH); aL = p.Li * v; aX = s.P + p.w * min(p.dist, 1e4); aN = -p.w; aw = p.W; if (s.rough < RS_ROUGH) { dS += e.s * p.Li * (p.W * v); } } else { dD += c; dS += e.s * p.Li * (p.W * v); } if (first && !rs) { L1 = p.w * lum(c / alb0D); neeD = c; } } } }
    if (first) { cD += dD; cS += dS; } else { let c = clampL(thr * (dD + dS), false); if (chan == 1u) { cD += c; } else if (chan == 2u) { cS += c; } else { cR += c; } }
    if (bounce >= maxB) { if (rnd() > 0.5) { break; } thr *= 2.0; } // no hard end: beyond the set number of bounces half of the paths go on with twice the weight, else closed rooms are a third too dark
    // continue
    let B = basis(s.N); var W: vec3f; let isS = rnd() < L.pS; if (isS) { let Vl = V * B; let H = sampleVndf(Vl, max(L.a, 1e-3), rnd2()); W = B * reflect(-Vl, H); } else { let u = rnd2(); let r = sqrt(u.x); W = basis(s.Ns) * vec3f(r * cos(2.0 * PI * u.y), r * sin(2.0 * PI * u.y), sqrt(1.0 - u.x)); }
    if (dot(W, s.Ng) <= 0.0) { break; } let e = evalB2(L, s.N, s.Ns, V, W); if (e.pdf <= 0.0) { break; }
    if (first) { // the primary lobe decides the output channel: each channel is estimated with its own lobe's pdf
      chan = select(1u, 2u, isS); let pd = (1.0 - L.pS) * max(dot(s.Ns, W), 0.0) * INV_PI; W0 = W; if (rs && (s.rough >= RS_ROUGH || !isS)) { chan = 3u; if (s.rough >= RS_ROUGH) { bg = e.pdf; bw = 1.0 / e.pdf; } else { bg = max(dot(s.Ns, W), 0.0) * INV_PI; bw = 1.0 / max(pd, 1e-6); } } else if (isS) { thr = e.s / max(e.pdf - pd, 1e-6); } else { thr = e.d / pd; } }
    else { thr *= (e.d + e.s) / e.pdf; }
    prevPdf = e.pdf; // MIS uses the lobe mixture, as the light samples do
    delta = false; prevP = s.P; if (!isS || s.rough > 0.35) { diffuseSeen = true; } if (!isS) { minR = 0.45; } else if (s.rough > 0.12) { minR = max(minR, min(s.rough * 1.2, 0.45)); } spread = max(spread, select(0.35, L.a * 0.5, isS)); O = offs(s.P, s.Ng); D = W;
    if (bounce > 0u) { let q = clamp(max(thr.x, max(thr.y, thr.z)), 0.05, 0.98); if (rnd() > q) { break; } thr /= q; }
  } }
  if (ref_) { let i = id.y * F.res.x + id.x; var c = cE + cD + cS + cR; if (any(c != c)) { c = vec3f(0.0); } accum[i] += vec4f(c, 1.0); return; }
  if (isGlass && bitcast<f32>(a.w) < 9e8) { let N = octDec(b.w); let q = vec3f(vec3u(a.z, a.z >> 11u, a.z >> 22u) & vec3u(2047u, 2047u, 1023u)) / vec3f(2047.0, 2047.0, 1023.0); let L = lobes(q * q, max(f32(a.y & 255u) / 255.0, 0.02), f32((a.y >> 8u) & 255u) / 255.0, sat(dot(N, -D0))); alb0D = max(L.dA + L.sA, vec3f(1e-3)); }
  if (any(cD != cD)) { cD = vec3f(0.0); } if (any(cS != cS)) { cS = vec3f(0.0); }
  if (b.y == NOHIT && !isGlass) { return; }
  sumD += vec4f(min(cD / alb0D, vec3f(6e4)), hitD); sumS += vec4f(min(cS / alb0S, vec3f(6e4)), hitS); hits += vec2f(f32(hitD > 0.0), f32(hitS > 0.0)); if (chan == 1u && !isGlass) { L1 += W0 * lum(max(cD - neeD, vec3f(0.0)) / alb0D); } sumL += vec4f(clamp(L1, vec3f(-6e4), vec3f(6e4)), vis);
}
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= F.res.xy)) { return; } let n = (F.opt2.x >> 24u) + 1u; for (var k = 0u; k < n; k++) { onePath(id.xy, k); } if ((F.opt2.x & F_REF) != 0u) { return; }
  let q = 1.0 / f32(n); textureStore(outD, id.xy, vec4f(sumD.xyz * q, sumD.w / max(hits.x, 1.0))); textureStore(outS, id.xy, vec4f(sumS.xyz * q, sumS.w / max(hits.y, 1.0))); textureStore(outL, id.xy, sumL * q);
}
