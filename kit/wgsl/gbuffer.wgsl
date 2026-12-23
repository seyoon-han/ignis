// Primary visibility and guides. gA: oct smooth normal, rough|metal|flags|inst, base (sRGB 8 bit) , ray distance t. gB: oct Ng, triangle (glass: first interface normal, distance), material, oct shading normal. gM: motion (uv, prev - cur), prevT - curT at the same surface point.
@group(1) @binding(0) var gA: texture_storage_2d<rgba32uint, write>;
@group(1) @binding(1) var gB: texture_storage_2d<rgba32uint, write>;
@group(1) @binding(2) var gM: texture_storage_2d<rgba16float, write>;
@group(1) @binding(3) var lodDep: texture_depth_2d; // depth of the cluster LOD pass; only read when HAS_LOD
override HAS_LOD: bool = false;
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  let res = vec2f(F.res.xy); if (any(id.xy >= F.res.xy)) { return; } let px = vec2f(id.xy) + 0.5 + F.jitter.xy; let O = F.cam.pos.xyz; let D = camRay(F.cam, px, res); let gx = camRay(F.cam, px + vec2f(1.0, 0.0), res) - D; let gy = camRay(F.cam, px + vec2f(0.0, 1.0), res) - D;
  cone = vec2f(0.0, length(gx)); var o = O; var d = D; var tmax = 1e9; var lodHit = false; if (HAS_LOD) { let z = textureLoad(lodDep, id.xy, 0); if (z > 0.0) { lodHit = true; tmax = (F.sky.w / z) / dot(D, F.cam.fwd.xyz); } } var h = closest(o, d, tmax, MASK_PRIMARY); var tt = 0.0; var glass = 0u; var gN = vec3f(0.0); var gT = 0.0; var s: Surf;
  for (var k = 0u; k < 12u; k++) { // guides look through glass: follow the refracted path to the first opaque surface
    if (h.tri == NOHIT) { break; } s = surface(o, d, h, k == 0u, gx, gy, (tt + h.t) * length(gx)); tt += h.t; if (s.kind == 0u) { break; }
    if (glass == 0u) { gN = s.N; gT = tt; } glass |= select(5u, 1u, s.kind == 2u); var nd = d; if (s.kind == 1u) { let eta = select(s.ior, 1.0 / s.ior, s.entering); nd = refract(d, s.N, eta); if (dot(nd, nd) == 0.0) { nd = reflect(d, s.N); } } d = normalize(nd); o = offs(s.P, select(-s.Ng, s.Ng, dot(d, s.Ng) > 0.0)); h = closest(o, d, max(tmax - tt, 1e-4), MASK_PRIMARY); }
  if (h.tri == NOHIT) { if (lodHit && glass == 0u) { return; } // the cluster LOD pass has the pixel
    // sky: direction only
    let q = project(F.prev, F.prev.pos.xyz + D * 1e4, res); textureStore(gA, id.xy, vec4u(octEnc(-D), glass << 16u, 0u, bitcast<u32>(1e9))); textureStore(gB, id.xy, select(vec4u(0u, NOHIT, 0u, 0u), vec4u(octEnc(gN), bitcast<u32>(gT), 0u, 0u), glass != 0u)); textureStore(gM, id.xy, vec4f((q.xy - px) / res, 0.0, 0.0)); return; }
  var X = s.P; if (glass != 0u) { X = O + D * tt; } var Xp = X; if ((insts[h.inst].flags & 1u) == 0u && glass == 0u) { Xp = prevPoint(h.inst, h.tri, h.b); }
  let q = project(F.prev, Xp, res); let tPrev = length(Xp - F.prev.pos.xyz); let b = vec3u(round(sqrt(clamp(s.base, vec3f(0.0), vec3f(1.0))) * vec3f(2047.0, 2047.0, 1023.0)));
  let emT = glass == 0u && (mats[s.mat].bits & 4095u) != 0u && any(s.em > vec3f(0.0));
  textureStore(gA, id.xy, vec4u(octEnc(s.Ns), u32(round(s.rough * 255.0)) | (u32(round(sat(s.metal) * 255.0)) << 8u) | (glass << 16u) | (u32(any(s.em > vec3f(0.0))) << 17u) | (u32(emT) << 21u) | (((insts[h.inst].flags >> 1u) & 1u) << 19u) | ((h.inst + 1u) << 24u), b.x | (b.y << 11u) | (b.z << 22u), bitcast<u32>(tt)));
  textureStore(gB, id.xy, select(vec4u(octEnc(s.Ng), h.tri, select(s.mat | (h.inst << 16u), e5enc(s.em), emT), octEnc(s.N)), vec4u(octEnc(gN), bitcast<u32>(gT), s.mat | (h.inst << 16u), octEnc(s.N)), glass != 0u)); textureStore(gM, id.xy, vec4f((q.xy - px) / res, tPrev - tt, 0.0));
}
