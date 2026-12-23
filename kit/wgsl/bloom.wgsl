// Lens glare: a small mip pyramid, down with a 13-tap filter, up with a tent.
@group(0) @binding(0) var s: texture_2d<f32>;
@group(0) @binding(1) var sL: sampler;
@group(0) @binding(2) var o: texture_storage_2d<rgba16float, write>;
@group(0) @binding(3) var b: texture_2d<f32>;
fn S(uv: vec2f) -> vec3f { return min(textureSampleLevel(s, sL, uv, 0.0).rgb, vec3f(500.0)); }
@compute @workgroup_size(8, 8) fn down(@builtin(global_invocation_id) id: vec3u) { let d = textureDimensions(o); if (any(id.xy >= d)) { return; } let uv = (vec2f(id.xy) + 0.5) / vec2f(d); let p = 1.0 / vec2f(textureDimensions(s)); let c = (S(uv + p * vec2f(-1.0, -1.0)) + S(uv + p * vec2f(1.0, -1.0)) + S(uv + p * vec2f(-1.0, 1.0)) + S(uv + p)) * 0.125 + S(uv) * 0.125 + (S(uv + p * vec2f(-2.0, 0.0)) + S(uv + p * vec2f(2.0, 0.0)) + S(uv + p * vec2f(0.0, 2.0)) + S(uv + p * vec2f(0.0, -2.0))) * 0.0625 + (S(uv + p * vec2f(-2.0, -2.0)) + S(uv + p * vec2f(2.0, -2.0)) + S(uv + p * vec2f(-2.0, 2.0)) + S(uv + p * 2.0)) * 0.03125; textureStore(o, id.xy, vec4f(c, 1.0)); }
@compute @workgroup_size(8, 8) fn up(@builtin(global_invocation_id) id: vec3u) { let d = textureDimensions(o); if (any(id.xy >= d)) { return; } let uv = (vec2f(id.xy) + 0.5) / vec2f(d); let p = 1.0 / vec2f(textureDimensions(s)); var c = S(uv) * 4.0; for (var i = 0; i < 4; i++) { let v = vec2f(f32((i & 1) * 2 - 1), f32((i >> 1) * 2 - 1)); c += S(uv + p * v) + 2.0 * S(uv + p * select(vec2f(v.x, 0.0), vec2f(0.0, v.x), i > 1)); } textureStore(o, id.xy, vec4f(mix(textureLoad(b, id.xy, 0).rgb, c / 16.0, 0.6), 1.0)); }
