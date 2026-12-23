// Rays and field routes: the G-buffer of the pixels where the cluster LOD pass drew something. The ray-traced G-buffer pass runs after this and only writes where its hit is nearer.
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= vec2u(F.res.xy))) { return; } if (textureLoad(idT, id.xy, 0).x == 0u) { return; } let res = vec2f(F.res.xy); let px = vec2f(id.xy) + 0.5 + F.jitter.xy; let D = camRay(F.cam, px, res); lodWrite(id.xy, px, res, lodSurface(id.xy, D)); }
