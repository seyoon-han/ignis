// Plain route: shades the surface the raster pass found (lighting in plain_light.wgsl). Also writes the guide images, so TAA, upscaling and hooks work as on the other routes.
@group(1) @binding(4) var oC: texture_storage_2d<rgba16float, write>;
@group(1) @binding(5) var visT: texture_2d<u32>;
@group(1) @binding(9) var lodT: texture_2d<u32>; // what the cluster LOD pass drew (0 = nothing); those pixels are shaded by lod_plain.wgsl
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= F.res.xy)) { return; } if (F.lodv.x != 0u && textureLoad(lodT, id.xy, 0).x != 0u) { return; } let res = vec2f(F.res.xy); let px = vec2f(id.xy) + 0.5 + F.jitter.xy; let O = F.cam.pos.xyz; let D = camRay(F.cam, px, res); let v = textureLoad(visT, id.xy, 0).xy;
  if (v.x == 0u) { gwriteSky(id.xy, px, res, D); textureStore(oC, id.xy, vec4f(min(envL(D, 0.0) + sunL(D), vec3f(60000.0)), 1.0)); return; }
  let h = hitFromVis(O, D, v.x - 1u, v.y); let gx = camRay(F.cam, px + vec2f(1.0, 0.0), res) - D; let gy = camRay(F.cam, px + vec2f(0.0, 1.0), res) - D; let s = surface(O, D, h, true, gx, gy, 0.0); gwrite(id.xy, px, res, h, s);
  thin = (mats[s.mat].bits & MB_CUT) != 0u; let c = litSurface(s.P, s.Ng, s.N, s.base, s.rough, s.metal, s.em, -D, id.xy);
  textureStore(oC, id.xy, vec4f(min(c, vec3f(60000.0)), 1.0)); }
