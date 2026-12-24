// Puts the image together: relights the diffuse signal with the detailed normal, adds the sun exactly, re-applies the albedos. Also writes the albedo guides for an external denoiser or upscaler.
@group(1) @binding(0) var gA: texture_2d<u32>;
@group(1) @binding(1) var gB: texture_2d<u32>;
@group(1) @binding(2) var iD: texture_2d<f32>;
@group(1) @binding(3) var iS: texture_2d<f32>;
@group(1) @binding(4) var iL: texture_2d<f32>;
@group(1) @binding(5) var oC: texture_storage_2d<rgba16float, write>;
@group(1) @binding(6) var oDA: texture_storage_2d<rgba8unorm, write>;
@group(1) @binding(7) var oSA: texture_storage_2d<rgba8unorm, write>;
@group(1) @binding(8) var gM: texture_2d<f32>;
@group(1) @binding(9) var iF: texture_2d<f32>;
override THIN: u32 = 0u; // 1 on Apple's cards. A face thinner than a pixel (the edge of a board, a nail) that catches the window is one very bright sample now and then; DLSS makes a line of it, MetalFX keeps it as a dot.
// Such a pixel (at most 4 of 8 neighbours face the same way) gets at most twice the mean light around it, sun and glow aside. Flat walls never count as thin, so their noise, and with it a room's light, stays whole.
fn thin(ip: vec2i, Ng: vec3f, c: vec3f, df: f32, sp: f32) -> vec3f { var n = 0u; var m = 0.0; let hi = vec2i(F.res.xy) - 1;
  for (var k = 0; k < 9; k++) { if (k == 4) { continue; } let q = clamp(ip + vec2i(k % 3, k / 3) - 1, vec2i(0), hi); if (dot(octDec(textureLoad(gB, q, 0).x), Ng) > 0.8) { n++; if (n > 4u) { return c; } } m += lum(textureLoad(iD, q, 0).rgb) * df + lum(textureLoad(iS, q, 0).rgb) * sp; }
  return c * min(1.0, 0.25 * m / max(lum(c), 1e-6)); }
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) { if (any(id.xy >= F.res.xy)) { return; } let ip = vec2i(id.xy); let a = textureLoad(gA, ip, 0); let b = textureLoad(gB, ip, 0); let glass = ((a.y >> 16u) & 1u) == 1u; let sky = bitcast<f32>(a.w) > 9e8; let D = camRay(F.cam, vec2f(ip) + 0.5 + F.jitter.xy, vec2f(F.res.xy)); var c = vec3f(0.0); var sp = vec3f(1.0); var df = vec3f(0.0); let dif = textureLoad(iD, ip, 0).rgb; let S = textureLoad(iS, ip, 0).rgb;
  if (sky) { sp = vec3f(0.0); if (glass) { c = dif + S; } else { c = envSeen(D) + sunL(D); } }
  else { let N = octDec(b.w); let Ns = octDec(a.x); let q = vec3f(vec3u(a.z, a.z >> 11u, a.z >> 22u) & vec3u(2047u, 2047u, 1023u)) / vec3f(2047.0, 2047.0, 1023.0); let rough = max(f32(a.y & 255u) / 255.0, 0.02); let V = -D; let L = lobes(q * q, rough, f32((a.y >> 8u) & 255u) / 255.0, max(dot(N, V), 1e-4)); df = max(L.dA, vec3f(1e-3)); sp = max(L.sA, vec3f(1e-3));
    if (glass) { c = dif * max(L.dA + L.sA, vec3f(1e-3)) + S; }
    else { let l4 = textureLoad(iL, ip, 0); var r = 1.0; let len = length(l4.xyz); let e = lum(dif); if (len > 1e-6 && e > 1e-6 && (F.opt2.x & F_HALTON) == 0u) { let d = l4.xyz / len; let k = clamp(0.5 + 1.5 * (len / e - 0.667), 0.2, 1.0); r = min(1.0 - k + k * max(dot(d, N), 0.0) / max(dot(d, Ns), 0.1), 2.5); }
      c = dif * df * r + S * sp; if (THIN > 0u) { c = thin(ip, octDec(b.x), c, lum(df), lum(sp)); } if (((a.y >> 17u) & 1u) == 1u) { if (((a.y >> 21u) & 1u) == 1u) { c += e5dec(b.z); } else { c += mats[b.z & 0xffffu].emissive * insts[b.z >> 16u].lo.w; } }
      if (l4.w > 0.0 && (F.opt2.x & (F_NOSUN | F_WHITE)) == 0u) { let e2 = evalB(L, N, V, F.sun.xyz); let m = select(F.sunE.w / (F.sunE.w + e2.pdf), 1.0, rough > 0.1); c += (e2.d + e2.s * m) * F.sunE.xyz * min(l4.w, 1.0); } } }
  let view = (F.opt2.x >> 12u) & 15u; if (view > 0u) { let l4 = textureLoad(iL, ip, 0); let t = bitcast<f32>(a.w); var v = vec3f(0.0); switch (view) { // guide and signal views
    case 1u: { v = dif * F.opt.w; } case 2u: { v = S * F.opt.w; } case 3u: { v = normalize(l4.xyz + vec3f(1e-9)) * 0.5 + 0.5; } case 4u: { v = vec3f(l4.w); } case 5u: { v = df; } case 6u: { v = sp; }
    case 7u: { v = octDec(b.w) * 0.5 + 0.5; } case 8u: { v = vec3f(f32(a.y & 255u) / 255.0); } case 9u: { v = vec3f(1.0 / (1.0 + t)); } case 10u: { let m = textureLoad(gM, ip, 0); v = vec3f(m.xy * vec2f(F.res.xy) * 0.05 + 0.5, 0.5); } case 11u: { let h = textureLoad(iF, ip, 0).z; v = vec3f(h / (h + 1.0)); } case 12u: { v = octDec(a.x) * 0.5 + 0.5; } case 13u: { v = vec3f(textureLoad(iF, ip, 0).w / 40.0); } default: { } } c = v / F.opt.w; }
  textureStore(oC, ip, vec4f(min(c, vec3f(60000.0)), 1.0)); textureStore(oDA, ip, vec4f(sqrt(df), 1.0)); textureStore(oSA, ip, vec4f(sqrt(sp), 1.0)); }
