// Depth pyramid (reverse depth: the smallest value is the farthest surface in the footprint).
@group(0) @binding(0) var dep: texture_depth_2d;
@group(0) @binding(1) var s: texture_2d<f32>;
@group(0) @binding(2) var o: texture_storage_2d<r32float, write>;
@group(0) @binding(3) var<uniform> U: vec4u; // size of the used part of the depth texture
@compute @workgroup_size(8, 8) fn first(@builtin(global_invocation_id) id: vec3u) { let d = textureDimensions(o); if (any(id.xy >= d)) { return; } let D = vec2f(U.xy); let k = D / vec2f(d); let a = vec2i(floor(vec2f(id.xy) * k)); let b = min(vec2i(ceil(vec2f(id.xy + 1u) * k)), vec2i(D)); var m = 1.0; for (var y = a.y; y < b.y; y++) { for (var x = a.x; x < b.x; x++) { m = min(m, textureLoad(dep, vec2i(x, y), 0)); } } textureStore(o, id.xy, vec4f(m, 0.0, 0.0, 0.0)); }
@compute @workgroup_size(8, 8) fn next(@builtin(global_invocation_id) id: vec3u) { let d = textureDimensions(o); if (any(id.xy >= d)) { return; } let h = textureDimensions(s) - 1u; let q = id.xy * 2u; let m = min(min(textureLoad(s, min(q, h), 0).x, textureLoad(s, min(q + vec2u(1u, 0u), h), 0).x), min(textureLoad(s, min(q + vec2u(0u, 1u), h), 0).x, textureLoad(s, min(q + 1u, h), 0).x)); textureStore(o, id.xy, vec4f(m, 0.0, 0.0, 0.0)); }
