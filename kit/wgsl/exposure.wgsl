// Automatic exposure. Two histograms of log2 luminance: the world (bins 0..127) and what shines by itself (sky, lamps; bins 128..255). Then one step that chooses the exposure and moves the eye towards it.
struct X { size: vec2u, reset: u32, dt: f32, bias: f32, lo: f32, hi: f32, manual: f32 /* 1: take bias as the exposure */, tauDark: f32 /* seconds until the picture has closed most of the way: into the light */, tauBright: f32 /* into the dark */ }
struct State { ev: f32, goal: f32, world: f32, sky: f32, share: f32, n: f32, wait: f32, pad: f32 }
@group(0) @binding(0) var<uniform> U: X;
@group(0) @binding(1) var<storage, read_write> hist: array<atomic<u32>, 256>;
@group(0) @binding(2) var<storage, read_write> S: State;
@group(0) @binding(3) var src: texture_2d<f32>;
@group(0) @binding(4) var gA: texture_2d<u32>;
const LO = -20.0; const STEP = 0.25; // bins of a quarter stop from 2^-20 to 2^12
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
@compute @workgroup_size(8, 8) fn count(@builtin(global_invocation_id) id: vec3u) { // 256 x 144 places of the picture, 2 x 2 pixels each
  let g = vec2u(256u, 144u); if (any(id.xy >= g)) { return; } let p = min(id.xy * U.size / g, U.size - 2u); var l = 0.0; for (var i = 0u; i < 4u; i++) { l += min(lum(textureLoad(src, p + vec2u(i & 1u, i >> 1u), 0).rgb), 4096.0) * 0.25; }
  let a = textureLoad(gA, p, 0); let own = bitcast<f32>(a.w) > 9e8 || ((a.y >> 17u) & 1u) == 1u; let q = (vec2f(id.xy) + 0.5) / vec2f(g) * 2.0 - 1.0; let w = u32(round(8.0 - 4.0 * min(dot(q, q), 1.0))); // the middle counts twice
  if (!(l >= 0.0)) { return; } let b = u32(clamp((log2(max(l, 1e-7)) - LO) / STEP, 0.0, 127.0)); atomicAdd(&hist[b + select(0u, 128u, own)], w); }
struct M { mean: f32, n: f32, top: f32 }
fn meter(o: u32, a: f32, z: f32) -> M { // mean of the logarithm between two percentiles, so that neither a black corner nor a lamp decides
  let bins = 128u + (U.size.x >> 24u); // 128, but the compiler does not know: unrolled, these loops took a driver 0.3 s to compile
  var n = 0.0; for (var i = 0u; i < bins; i++) { n += f32(atomicLoad(&hist[o + i])); } if (n < 1.0) { return M(0.0, 0.0, 0.0); } var c = 0.0; var s = 0.0; var w = 0.0; var top = 0.0; let lo = a * n; let hi = z * n;
  for (var i = 0u; i < bins; i++) { let h = f32(atomicLoad(&hist[o + i])); let k = max(min(c + h, hi) - max(c, lo), 0.0); s += k * (LO + (f32(i) + 0.5) * STEP); w += k; if (c < 0.95 * n && c + h >= 0.95 * n) { top = LO + (f32(i) + 0.5) * STEP; } c += h; } return M(s / max(w, 1e-6), n, top); }
fn want(l: f32) -> f32 { return -0.65 - 0.52 * l; } // stops for a mean of 2^l: about half of the way to middle grey, so night stays darker than day
@compute @workgroup_size(1) fn adapt() {
  if (U.manual > 0.5) { S.ev = U.bias; S.goal = U.bias; return; }
  let g = meter(0u, 0.1, 0.9); let k = meter(128u, 0.1, 0.9); let share = g.n / max(g.n + k.n, 1.0); var e = S.goal;
  if (g.n + k.n > 0.0) { let world = min(want(g.mean), -0.45 - meter(0u, 0.7, 0.8).mean); /* a quarter of the world may be bright (sun through a window); more than that must not burn out, however dark the rest is */ let bright = -1.6 - 0.62 * k.mean; // a picture of nothing but sky
    e = world; if (k.n > 0.0) { let all = want(mix(k.mean, g.mean, share)); e = max(min(all, world), world - 0.4); /* a bright sky may take at most 0.4 stops from the ground */ e = mix(bright, e, smoothstep(0.02, 0.2, share)); if (g.n < 1.0) { e = bright; } }
    e = clamp(e + U.bias, U.lo, U.hi); }
  S.world = g.mean; S.sky = k.mean; S.share = share; S.goal = e;
  if (U.reset != 0u) { S.ev = e; S.wait = 0.0; } else { let d = e - S.ev; // small wishes are ignored until they last: a ball that flies by does not move the picture
    if (abs(d) < 0.45) { S.wait = max(S.wait - U.dt, 0.0); } else { S.wait = min(S.wait + U.dt, 0.4); } let far = smoothstep(0.7, 1.5, abs(d)); let go = max(max(far, smoothstep(0.2, 0.4, S.wait)), 0.08); let r = 1.0 - exp(-U.dt / select(U.tauBright, U.tauDark, d < 0.0) * go); S.ev += d * r; }
  for (var i = 0u; i < 256u; i++) { atomicStore(&hist[i], 0u); } }
