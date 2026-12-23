// Writes the guide images for an opaque surface found by the raster pass (same packing as gbuffer.wgsl).
@group(1) @binding(1) var gA: texture_storage_2d<rgba32uint, write>;
@group(1) @binding(2) var gB: texture_storage_2d<rgba32uint, write>;
@group(1) @binding(3) var gM: texture_storage_2d<rgba16float, write>;
fn gwrite(id: vec2u, px: vec2f, res: vec2f, h: Hit, s: Surf) {
  var Xp = s.P; if ((insts[h.inst].flags & 1u) == 0u) { Xp = prevPoint(h.inst, h.tri, h.b); }
  let q = project(F.prev, Xp, res); let tPrev = length(Xp - F.prev.pos.xyz); let tt = length(s.P - F.cam.pos.xyz); let b = vec3u(round(sqrt(clamp(s.base, vec3f(0.0), vec3f(1.0))) * vec3f(2047.0, 2047.0, 1023.0)));
  let emT = (mats[s.mat].bits & 4095u) != 0u && any(s.em > vec3f(0.0)); // textured emission: the value itself in place of the material
  textureStore(gA, id, vec4u(octEnc(s.Ns), u32(round(s.rough * 255.0)) | (u32(round(sat(s.metal) * 255.0)) << 8u) | (u32(any(s.em > vec3f(0.0))) << 17u) | (u32(emT) << 21u) | (((insts[h.inst].flags >> 1u) & 1u) << 19u) | ((h.inst + 1u) << 24u), b.x | (b.y << 11u) | (b.z << 22u), bitcast<u32>(tt)));
  textureStore(gB, id, vec4u(octEnc(s.Ng), h.tri, select(s.mat | (h.inst << 16u), e5enc(s.em), emT), octEnc(s.N))); textureStore(gM, id, vec4f((q.xy - px) / res, tPrev - tt, 0.0));
}
fn gwriteSky(id: vec2u, px: vec2f, res: vec2f, D: vec3f) { let q = project(F.prev, F.prev.pos.xyz + D * 1e4, res); textureStore(gA, id, vec4u(octEnc(-D), 0u, 0u, bitcast<u32>(1e9))); textureStore(gB, id, vec4u(0u, NOHIT, 0u, 0u)); textureStore(gM, id, vec4f((q.xy - px) / res, 0.0, 0.0)); }
