// The part of the scene group that shading without rays needs: frame uniform, materials, texture layers, sky, tables. Same binding numbers as scene.wgsl; used by shaders that must stay under the storage buffer limit.
@group(3) @binding(0) var<uniform> F: Frame;
@group(3) @binding(4) var<storage, read> mats: array<Material>;
@group(3) @binding(8) var texDiff: texture_2d_array<f32>;
@group(3) @binding(9) var texNor: texture_2d_array<f32>;
@group(3) @binding(10) var texArm: texture_2d_array<f32>;
@group(3) @binding(11) var envTex: texture_2d<f32>;
@group(3) @binding(12) var sAniso: sampler;
@group(3) @binding(13) var sEnv: sampler;
@group(3) @binding(14) var lutE: texture_2d<f32>;
@group(3) @binding(15) var sClamp: sampler;
