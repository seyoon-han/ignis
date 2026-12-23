// Plain route: the pixels where the cluster LOD pass drew something. Same lighting as plain.wgsl (plain_light.wgsl).
@group(1) @binding(4) var oC: texture_storage_2d<rgba16float, write>;
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= vec2u(F.res.xy))) { return; } if (textureLoad(idT, id.xy, 0).x == 0u) { return; } let res = vec2f(F.res.xy); let px = vec2f(id.xy) + 0.5 + F.jitter.xy; let D = camRay(F.cam, px, res); let s = lodSurface(id.xy, D); lodWrite(id.xy, px, res, s);
  let c = litSurface(s.P, s.Ng, s.N, s.base, s.rough, s.metal, vec3f(0.0), -D, id.xy); textureStore(oC, id.xy, vec4f(min(c, vec3f(60000.0)), 1.0)); }
