// Guide images for an upscaler, a native denoiser and for hooks, written from the G-buffer by one full-screen pass (render targets: rg16float is not a storage format everywhere).
// depth: reversed clip depth of an infinite projection (near / distance along the view axis), 0 for sky. motion: previous minus current position in internal pixels, jitter removed.
@group(0) @binding(0) var<uniform> F: Frame;
@group(0) @binding(1) var gA: texture_2d<u32>;
@group(0) @binding(2) var gM: texture_2d<f32>;
@group(0) @binding(3) var dA: texture_2d<f32>;
@group(0) @binding(4) var sA: texture_2d<f32>;
@group(0) @binding(5) var sHit: texture_2d<f32>;
override PANE: u32 = 0u; // 1 on Apple's cards: glass with sky behind it is told to the denoiser as a white wall 200 m away. Told as sky, MetalFX leaves it as it comes, one random path per pixel: white dots in every lamp
struct Out { @location(0) depth: f32, @location(1) motion: vec2f, @location(2) nr: vec4f, @location(3) da: vec4f, @location(4) sa: vec4f, @location(5) hit: f32 }
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
@fragment fn fs(@builtin(position) p: vec4f) -> Out {
  let ip = vec2i(p.xy); var o: Out; let a = textureLoad(gA, ip, 0); let t = bitcast<f32>(a.w); let res = vec2f(F.res.xy); let D = camRay(F.cam, vec2f(ip) + 0.5 + F.jitter.xy, res); let sky = t > 9e8;
  o.depth = select(F.sky.w / max(t * dot(D, F.cam.fwd.xyz), 1e-4), 0.0, sky); o.motion = textureLoad(gM, ip, 0).xy * res; o.nr = vec4f(octDec(a.x), f32(a.y & 255u) / 255.0); let d = textureLoad(dA, ip, 0).rgb; let s = textureLoad(sA, ip, 0).rgb; o.da = vec4f(d * d, 1.0); o.sa = vec4f(s * s, 1.0); o.hit = textureLoad(sHit, ip, 0).w;
  if (sky) { o.nr = vec4f(0.0); o.da = vec4f(0.5, 0.5, 0.5, 0.0); o.sa = vec4f(0.0, 0.0, 0.0, 1.0); o.hit = 65504.0; } // values measured as best for a vendor's denoiser
  if (PANE == 1u && sky && ((a.y >> 16u) & 1u) == 1u) { o.depth = F.sky.w / 200.0; o.nr = vec4f(-D, 1.0); o.da = vec4f(1.0); o.hit = 0.0; }
  return o; }
