// Dissolve from the last picture of another route into the new one (fade.js). The old picture is kept as it is; a map says for every pixel where its surface was in it, and follows what moves. So it stays sharp, does not smear, and what was hidden in it is new at once.
@group(0) @binding(0) var<uniform> U: vec4f; // how much of the new picture; size of the part of gM and gA that is used
@group(0) @binding(1) var now: texture_2d<f32>;
@group(0) @binding(2) var old: texture_2d<f32>;
@group(0) @binding(3) var gM: texture_2d<f32>; // xy: where the surface was in the picture before, as a part of the picture; z: how much further away it was
@group(0) @binding(4) var lin: sampler;
@group(0) @binding(5) var shown: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(6) var keep: texture_storage_2d<rgba16float, write>; // xy: way from here to the place in the old picture; z: distance from the eye, 0 = not in it; w: how much further away it was in the old picture
@group(0) @binding(7) var was: texture_2d<f32>;
@group(0) @binding(8) var gA: texture_2d<u32>; // w: distance from the eye
@group(0) @binding(9) var first: texture_2d<f32>; // z: distance from the eye in the old picture
fn dist(uv: vec2f) -> f32 { return clamp(bitcast<f32>(textureLoad(gA, vec2u(uv * U.yz), 0).w), 1e-3, 6e4); }
@compute @workgroup_size(8, 8) fn start(@builtin(global_invocation_id) id: vec3u) { let res = textureDimensions(keep); if (any(id.xy >= res)) { return; } textureStore(keep, id.xy, vec4f(0.0, 0.0, dist((vec2f(id.xy) + 0.5) / vec2f(res)), 0.0)); }
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  let res = textureDimensions(now); if (any(id.xy >= res)) { return; } let uv = (vec2f(id.xy) + 0.5) / vec2f(res); let m = textureLoad(gM, vec2u(uv * U.yz), 0); let t = dist(uv); let far = t + m.z; let q = uv + m.xy; let n = textureLoad(now, id.xy, 0).rgb;
  var best = far * 0.04 + 0.02; var way = vec3f(0.0); var found = false; let c = vec2i(floor(q * vec2f(res))); let to = array<vec2i, 5>(vec2i(0), vec2i(1, 0), vec2i(-1, 0), vec2i(0, 1), vec2i(0, -1));
  for (var i = 0; i < 5; i++) { let p = c + to[i]; if (any(p < vec2i(0)) || any(p >= vec2i(res))) { continue; } let w = textureLoad(was, p, 0); let e = abs(w.z - far); if (w.z > 0.0 && e < best) { best = e * 0.5; way = w.xyw; found = true; } } // the pixel itself unless a neighbour fits twice as well
  way += m.xyz; let at = uv + way.xy; let d0 = t + way.z; found = found && all(at > vec2f(0.0)) && all(at < vec2f(1.0)) && abs(textureLoad(first, vec2u(at * vec2f(res)), 0).z - d0) < d0 * 0.04 + 0.02;
  if (found) { var a = d0; var b = t; let one = 1.0 / vec2f(res); for (var i = 1; i < 5; i++) { let s = vec2f(to[i]) * one; a = min(a, textureLoad(first, vec2u(clamp(at + s, one, 1.0 - one) * vec2f(res)), 0).z); b = min(b, dist(clamp(uv + s, one, 1.0 - one))); } found = a > b * 0.8 - 0.05; } // beside the edge of something then but not now: half of its colour is the other thing's
  var o = n; if (found) { if (all(abs(way.xy) * vec2f(res) < vec2f(0.05))) { o = textureLoad(old, id.xy, 0).rgb; } else { o = textureSampleLevel(old, lin, at, 0.0).rgb; } }
  textureStore(keep, id.xy, vec4f(way.xy, select(0.0, t, found), way.z)); textureStore(shown, id.xy, vec4f(mix(o, n, U.x), 1.0)); }
