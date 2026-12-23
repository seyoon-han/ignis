// Cluster LOD surfaces. The raster pass leaves in each pixel the triangle of an index list (lod_draw.wgsl); this turns it into a surface: perspective-correct barycentrics from the clip positions,
// scanned materials through the kit's material table (same layers, same normal map convention as surface() in shade.wgsl), and the previous position for motion.
// Groups: 0 = LOD data (lod_common.wgsl), 1 = pictures, 2 = visible clusters and index list, 3 = scene_lite.wgsl.
@group(1) @binding(1) var gA: texture_storage_2d<rgba32uint, write>;
@group(1) @binding(2) var gB: texture_storage_2d<rgba32uint, write>;
@group(1) @binding(3) var gM: texture_storage_2d<rgba16float, write>;
@group(1) @binding(10) var idT: texture_2d<u32>;      // r32uint, 0 = nothing
@group(1) @binding(11) var depT: texture_depth_2d;    // reversed depth of the LOD pass
@group(2) @binding(0) var<storage, read> vis: array<vec2u>;
@group(2) @binding(1) var<storage, read> idx: array<u32>;
struct LS { P: vec3f, Ng: vec3f, N: vec3f, Ns: vec3f, base: vec3f, rough: f32, metal: f32, mat: u32, slot: u32, flags: u32, Xp: vec3f }
fn nrm(ov: u32, v: u32) -> vec3f { let a = geo[(ov + v) * 4u + 2u]; let q = vec2f(f32(a & 65535u), f32(a >> 16u)) / 65535.0 * 2.0 - 1.0; var n = vec3f(q, 1.0 - abs(q.x) - abs(q.y)); let t = max(-n.z, 0.0); n.x += select(t, -t, n.x >= 0.0); n.y += select(t, -t, n.y >= 0.0); return normalize(n); }
fn uvOf(ov: u32, v: u32, m: vec4f) -> vec2f { let a = geo[(ov + v) * 4u + 3u]; return m.xy + vec2f(f32(a & 65535u), f32(a >> 16u)) * m.zw; }
fn lodSurface(ip: vec2u, D: vec3f) -> LS {
  var s: LS; let ndc = (vec2f(ip) + 0.5) / V.res.xy * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0); let t = textureLoad(idT, ip, 0).x; let bb = (t - 1u) * 3u; let k = idx[bb] >> 7u; let c = vec3u(idx[bb], idx[bb + 1u], idx[bb + 2u]) & vec3u(127u);
  let vv = vis[k]; let I = insts[vv.x]; let C = clusters[vv.y]; let M = meshes[I.mesh]; let ov = M.off.x; let v = vec3u(geo[M.off.y + C.vo + c.x], geo[M.off.y + C.vo + c.y], geo[M.off.y + C.vo + c.z]);
  let a0 = vpos(M.lo, M.ext, ov, v.x); let b0 = vpos(M.lo, M.ext, ov, v.y); let d0 = vpos(M.lo, M.ext, ov, v.z); let A = xf(I.m, a0); let B = xf(I.m, b0); let D3 = xf(I.m, d0); let p0 = V.vp * vec4f(A, 1.0); let p1 = V.vp * vec4f(B, 1.0); let p2 = V.vp * vec4f(D3, 1.0);
  // perspective barycentrics and their screen derivatives from the clip positions
  let iw = 1.0 / vec3f(p0.w, p1.w, p2.w); let n0 = p0.xy * iw.x; let n1 = p1.xy * iw.y; let n2 = p2.xy * iw.z; let e1 = n2 - n1; let e2 = n0 - n1; var dt = e1.x * e2.y - e1.y * e2.x; dt = select(1.0 / dt, 0.0, abs(dt) < 1e-20); var dx = vec3f(n1.y - n2.y, n2.y - n0.y, n0.y - n1.y) * dt * iw; var dy = vec3f(n2.x - n1.x, n0.x - n2.x, n1.x - n0.x) * dt * iw; var sx = dx.x + dx.y + dx.z; var sy = dy.x + dy.y + dy.z;
  let dl = ndc - n0; let w0 = iw.x + dl.x * sx + dl.y * sy; let b = vec3f(iw.x + dl.x * dx.x + dl.y * dy.x, dl.x * dx.y + dl.y * dy.y, dl.x * dx.z + dl.y * dy.z) / w0; dx *= 2.0 / V.res.x; dy *= -2.0 / V.res.y; sx *= 2.0 / V.res.x; sy *= -2.0 / V.res.y; let bx = (b * w0 + dx) / (w0 + sx) - b; let by = (b * w0 + dy) / (w0 + sy) - b;
  let P = A * b.x + B * b.y + D3 * b.z; let Pl = a0 * b.x + b0 * b.y + d0 * b.z; let ua = uvOf(ov, v.x, M.uv); let ub = uvOf(ov, v.y, M.uv); let uc = uvOf(ov, v.z, M.uv); let uv = ua * b.x + ub * b.y + uc * b.z; let ddx = (ua * bx.x + ub * bx.y + uc * bx.z) * F.opt.x; let ddy = (ua * by.x + ub * by.y + uc * by.z) * F.opt.x;
  let Mt = mats[M.mat]; var Ns = normalize(nrm(ov, v.x) * b.x + nrm(ov, v.y) * b.y + nrm(ov, v.z) * b.z); Ns = normalize(vec3f(dot(I.m[0].xyz, Ns), dot(I.m[1].xyz, Ns), dot(I.m[2].xyz, Ns))); var ng = normalize(cross(B - A, D3 - A)); if (dot(ng, D) > 0.0) { ng = -ng; Ns = -Ns; } if (dot(Ns, ng) < 0.0) { Ns = ng; }
  var base = Mt.base; var rough = Mt.rough; var metal = Mt.metal; var nm = vec3f(0.0, 0.0, 1.0); let E1 = B - A; let E2 = D3 - A; let du1 = ub - ua; let du2 = uc - ua;
  if (Mt.diff >= 0) { base *= textureSampleGrad(texDiff, sAniso, uv, Mt.diff, ddx, ddy).rgb; } if (Mt.arm >= 0) { let q = textureSampleGrad(texArm, sAniso, uv, Mt.arm, ddx, ddy).rg; rough *= q.x; metal *= q.y; } if (Mt.nor >= 0) { let x = textureSampleGrad(texNor, sAniso, uv, Mt.nor, ddx, ddy).rg * 2.0 - 1.0; nm = vec3f(x, sqrt(max(0.0, 1.0 - dot(x, x)))); }
  var n = Ns; if (Mt.nor >= 0 && (F.opt2.x & F_SIMPLE) == 0u) { let det = du1.x * du2.y - du1.y * du2.x; if (abs(det) > 1e-14) { let sg = sign(det); var T = (E1 * du2.y - E2 * du1.y) * sg; T = T - Ns * dot(Ns, T); let l = dot(T, T); if (l > 1e-20) { T *= inverseSqrt(l); let Bt = cross(Ns, T) * sg; n = normalize(T * nm.x - Bt * nm.y + Ns * nm.z); } } }
  let cs = dot(n, -D); if (cs < 0.02) { n = normalize(n - D * (0.02 - cs)); }
  s.P = P; s.Ng = ng; s.N = n; s.Ns = Ns; s.base = base; s.rough = clamp(rough, 0.02, 1.0); s.metal = metal; s.mat = M.mat; s.slot = I.slot; s.flags = I.flags; s.Xp = vec3f(dot(I.pm[0], vec4f(Pl, 1.0)), dot(I.pm[1], vec4f(Pl, 1.0)), dot(I.pm[2], vec4f(Pl, 1.0))); return s;
}
// guide images for a LOD surface, same packing as gbuffer.wgsl; bit 20 of the second word marks it as LOD
fn lodWrite(id: vec2u, px: vec2f, res: vec2f, s: LS) {
  let q = project(F.prev, s.Xp, res); let tPrev = length(s.Xp - F.prev.pos.xyz); let tt = length(s.P - F.cam.pos.xyz); let b = vec3u(round(sqrt(clamp(s.base, vec3f(0.0), vec3f(1.0))) * vec3f(2047.0, 2047.0, 1023.0)));
  textureStore(gA, id, vec4u(octEnc(s.Ns), u32(round(s.rough * 255.0)) | (u32(round(sat(s.metal) * 255.0)) << 8u) | (((s.flags >> 1u) & 1u) << 19u) | (1u << 20u) | ((s.slot + 1u) << 24u), b.x | (b.y << 11u) | (b.z << 22u), bitcast<u32>(tt)));
  textureStore(gB, id, vec4u(octEnc(s.Ng), 0u, s.mat | (s.slot << 16u), octEnc(s.N))); textureStore(gM, id, vec4f((q.xy - px) / res, tPrev - tt, 0.0)); }
