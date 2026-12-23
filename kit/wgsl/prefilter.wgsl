// After accumulation: bounds the slow history by the fast one, fills short histories from a wide neighbourhood and estimates the variance that steers the blur.
@group(0) @binding(1) var gA: texture_2d<u32>;
@group(0) @binding(2) var iD: texture_2d<f32>;
@group(0) @binding(3) var iS: texture_2d<f32>;
@group(0) @binding(4) var iF: texture_2d<f32>;
@group(0) @binding(5) var iV: texture_2d<f32>;
@group(0) @binding(6) var oD: texture_storage_2d<rgba16float, write>; // rgb, variance
@group(0) @binding(7) var oS: texture_storage_2d<rgba16float, write>;
@group(0) @binding(8) var oH: texture_storage_2d<rgba16float, write>; // clamped slow history that goes back into the next frame (diffuse)
@group(0) @binding(9) var oG: texture_storage_2d<rgba16float, write>; // same for specular
@group(0) @binding(10) var iL: texture_2d<f32>;
@group(0) @binding(11) var raw: texture_2d<f32>; // this frame: direction, sun visibility
@group(0) @binding(12) var oL: texture_storage_2d<rgba16float, write>;
@group(0) @binding(13) var oHL: texture_storage_2d<rgba16float, write>;
@group(0) @binding(14) var gB: texture_2d<u32>;
@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= F.res.xy)) { return; } let ip = vec2i(id.xy); let hi = vec2i(F.res.xy) - 1; let g = unpackG(textureLoad(gA, ip, 0)); var D = textureLoad(iD, ip, 0); var S = textureLoad(iS, ip, 0);
  if (g.t > SKYT && !g.glass) { textureStore(oD, ip, vec4f(0.0)); textureStore(oS, ip, vec4f(0.0)); textureStore(oH, ip, vec4f(0.0)); textureStore(oG, ip, vec4f(0.0)); textureStore(oL, ip, vec4f(0.0)); textureStore(oHL, ip, vec4f(0.0)); return; }
  let P = wpos(F.cam, vec2f(ip) + 0.5, g.t); let V = textureLoad(iV, ip, 0); let shortD = D.w < 5.0; let shortS = S.w < 5.0; let step = select(1, 2, D.w < 3.0); var L4 = textureLoad(iL, ip, 0); var sL = vec4f(0.0); var vm = 0.0; var vh = 0.0; let Nm = octDec(textureLoad(gB, ip, 0).w);
  var m = vec4f(0.0); var ws = 0.0; var sD = vec3f(0.0); var sS = vec3f(0.0); var wD = 0.0; var wS = 0.0; var mm = vec4f(0.0); let R = 2;
  for (var y = -R; y <= R; y++) { for (var x = -R; x <= R; x++) { let q = ip + vec2i(x, y) * step; if (any(q < vec2i(0)) || any(q > hi)) { continue; } let h = unpackG(textureLoad(gA, q, 0)); if (h.t > SKYT) { continue; } let Q = wpos(F.cam, vec2f(q) + 0.5, h.t); let pl = abs(dot(Q - P, g.n)) / (g.t * 0.004 + 1e-4); let w = exp(-pl * select(1.0, 0.2, g.solid)) * pow(sat(dot(h.n, g.n)), 16.0) * select(0.0, 1.0, h.inst == g.inst && h.glass == g.glass && h.solid == g.solid); if (w < 1e-3) { continue; }
    let f = textureLoad(iF, q, 0).xy; m += vec4f(f, f * f) * w; ws += w; let a = textureLoad(iD, q, 0); let b = textureLoad(iS, q, 0); let la = lum(a.rgb); let lb = lum(b.rgb); mm += vec4f(la, la * la, lb, lb * lb) * w; let wa = w * min(a.w, 8.0); sD += a.rgb * wa; wD += wa; let lq = textureLoad(iL, q, 0); sL += lq * wa; vh += lq.w * w; vm += textureLoad(raw, q, 0).w * w; let wb = w * min(b.w, 8.0) * exp(-abs(h.rough - g.rough) * 20.0) * pow(sat(dot(octDec(textureLoad(gB, q, 0).w), Nm)), 32.0); sS += b.rgb * wb; wS += wb; } }
  m /= max(ws, 1e-4); mm /= max(ws, 1e-4); let sd = sqrt(max(m.zw - m.xy * m.xy, vec2f(0.0)));
  var vD = max(V.y - V.x * V.x, 0.0) / max(D.w, 1.0); var vS = max(V.w - V.z * V.z, 0.0) / max(S.w, 1.0); // variance of the accumulated mean
  if (shortD) { vD = max(vD, max(mm.y - mm.x * mm.x, 0.0)) * (6.0 / D.w); if (wD > 0.0) { D = vec4f(mix(sD / wD, D.rgb, sat((D.w - 1.0) / 5.0)), D.w); L4 = mix(sL / wD, L4, vec4f(vec3f(sat((D.w - 1.0) / 5.0)), sat((D.w - 0.5) / 2.0))); /* the shadow is nearly free of noise: filled for two pictures only */ } }
  if (shortS) { vS = max(vS, max(mm.w - mm.z * mm.z, 0.0)) * (6.0 / S.w); if (wS > 0.0 && g.rough > 0.12) { S = vec4f(mix(sS / wS, S.rgb, sat((S.w - 1.0) / 5.0)), S.w); } }
  // anti-lag: where the neighbourhood means of the fast and the slow history disagree by more than their noise, shorten the history (clamping the colour would darken skewed noise)
  if ((F.opt2.x & 128u) == 0u && ws > 0.0) { let se = sd / sqrt(max(ws, 1.0)); let k = abs(m.xy - mm.xz) / (F.dbg.x * se + 0.15 * max(m.xy, mm.xz) + 1e-5); if (k.x > 1.0) { D.w = max(D.w / (k.x * k.x), min(D.w, 3.0)); } if (k.y > 1.0) { S.w = max(S.w / (k.y * k.y), min(S.w, 3.0)); } }
  // sun visibility: a thin shadow differs from its surroundings for good, so that alone is no reason to touch it. Only where the neighbourhood of this picture disagrees with the remembered one has the shadow moved
  if (ws > 0.0) { let p = sat(vm / ws); let h = sat(vh / ws); let s = sqrt(max(p * (1.0 - p), h * (1.0 - h))); /* the memory's noise too: in many pictures no ray meets a line thinner than a pixel */ let k = smoothstep(2.5, 4.5, abs(h - p) / (s / sqrt(max(ws, 1.0)) + 0.02)); if (k > 0.0) { let d = 1.25 * sqrt(p * (1.0 - p)) + 0.01; L4.w = mix(L4.w, clamp(L4.w, p - d, p + d), k); } }
  textureStore(oL, ip, L4); textureStore(oHL, ip, L4); textureStore(oD, ip, vec4f(D.rgb, vD)); textureStore(oS, ip, vec4f(S.rgb, vS)); textureStore(oH, ip, D); textureStore(oG, ip, S);
}
