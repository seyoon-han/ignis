// Shared by every route: lobes (albedos and sampling probability), GGX evaluation, sky lookup. Needs only the 'lite' part of the scene (frame uniform, albedo table, sky).
struct Lobes { dA: vec3f, F0: vec3f, sA: vec3f, ms: vec3f, a: f32, pS: f32 }
fn lobes(base: vec3f, rough: f32, metal: f32, NoV: f32) -> Lobes {
  var L: Lobes; L.F0 = mix(vec3f(0.04), base, metal); L.a = rough * rough; let e = textureSampleLevel(lutE, sClamp, vec2f(NoV, rough), 0.0).xy; let E = max(e.x + e.y, 1e-3);
  if ((F.opt2.x & F_SIMPLE) != 0u) { L.F0 = select(vec3f(0.0), base, metal > 0.5); L.ms = vec3f(1.0); L.sA = L.F0 * E; L.dA = base * (1.0 - metal); L.pS = select(0.0, 1.0, metal > 0.5); return L; } // simple: Lambert or a GGX metal without Fresnel, no layering
  L.ms = 1.0 + L.F0 * (1.0 / E - 1.0); L.sA = (L.F0 * e.x + e.y) * L.ms; L.dA = base * (1.0 - metal) * (1.0 - min((0.04 * e.x + e.y) * (1.0 + 0.04 * (1.0 / E - 1.0)), 1.0));
  let s = lum(L.sA); let d = lum(L.dA); L.pS = select(clamp(s / max(s + d, 1e-5), 0.15, 0.9), 1.0, metal > 0.995); return L; }
fn ggxD(a2: f32, h: f32) -> f32 { let d = h * h * (a2 - 1.0) + 1.0; return a2 / (PI * d * d); }
fn smithL(a2: f32, c: f32) -> f32 { return 0.5 * (sqrt(1.0 + a2 * (1.0 / (c * c) - 1.0)) - 1.0); }
struct Ev { d: vec3f, s: vec3f, pdf: f32 } // both include the cosine; pdf of the lobe mixture
fn evalB(L: Lobes, N: vec3f, V: vec3f, W: vec3f) -> Ev { return evalB2(L, N, N, V, W); }
fn evalB2(L: Lobes, N: vec3f, Nd: vec3f, V: vec3f, W: vec3f) -> Ev { // Nd: normal of the diffuse lobe (the smooth one when the signal is denoised and relit later)
  let nl = dot(N, W); let nd = max(dot(Nd, W), 0.0); let nv = max(dot(N, V), 1e-4); if (nl <= 0.0) { return Ev(L.dA * (nd * INV_PI), vec3f(0.0), (1.0 - L.pS) * nd * INV_PI); }
  let H = normalize(V + W); let nh = sat(dot(N, H)); let a2 = max(L.a * L.a, 1e-7); let D = ggxD(a2, nh); let lv = smithL(a2, nv); let ll = smithL(a2, nl); let fc = pow(1.0 - sat(dot(V, H)), 5.0); let Fr = select(L.F0 + (1.0 - L.F0) * fc, L.F0, (F.opt2.x & F_SIMPLE) != 0u);
  let s = Fr * L.ms * (D / (4.0 * nv * (1.0 + lv + ll))); let ps = D / ((1.0 + lv) * 4.0 * nv); return Ev(L.dA * (nd * INV_PI), s, mix(nd * INV_PI, ps, L.pS)); }
fn sampleVndf(V: vec3f, a: f32, u: vec2f) -> vec3f { let vh = normalize(vec3f(a * V.x, a * V.y, V.z)); let ph = 2.0 * PI * u.x; let z = (1.0 - u.y) * (1.0 + vh.z) - vh.z; let st = sqrt(sat(1.0 - z * z)); let c = vec3f(st * cos(ph), st * sin(ph), z) + vh; return normalize(vec3f(a * c.x, a * c.y, max(c.z, 1e-6))); }
fn offs(P: vec3f, n: vec3f) -> vec3f { return P + n * (1.5e-5 * (1.0 + max(abs(P.x), max(abs(P.y), abs(P.z))))); }

// --- environment
fn envUv(d: vec3f) -> vec2f { return vec2f(atan2(d.z, d.x) * (0.5 * INV_PI) + 0.5, acos(clamp(d.y, -1.0, 1.0)) * INV_PI); }
fn envL(d: vec3f, lod: f32) -> vec3f { if ((F.opt2.x & F_WHITE) != 0u) { return vec3f(1.0); } return textureSampleLevel(envTex, sEnv, envUv(d), lod).rgb * F.sky.xyz; }
// The sky as the camera sees it: one texel of a sky picture covers 10 to 20 pixels of the screen, and between texels taken linearly a slope of a far mountain is a staircase. A cubic B-spline (four linear samples) makes it a soft edge.
fn envSeen(d: vec3f) -> vec3f { if ((F.opt2.x & F_WHITE) != 0u) { return vec3f(1.0); } let s = vec2f(textureDimensions(envTex)); let x = envUv(d) * s - 0.5; let i = floor(x); let f = x - i; let g = 1.0 - f;
  let w0 = g * g * g / 6.0; let w1 = 2.0 / 3.0 - 0.5 * f * f * (2.0 - f); let w3 = f * f * f / 6.0; let a = w0 + w1; let b = 1.0 - a; let p = (i - 0.5 + w1 / a) / s; let q = (i + 1.5 + w3 / b) / s;
  let c = (textureSampleLevel(envTex, sEnv, p, 0.0).rgb * a.x + textureSampleLevel(envTex, sEnv, vec2f(q.x, p.y), 0.0).rgb * b.x) * a.y + (textureSampleLevel(envTex, sEnv, vec2f(p.x, q.y), 0.0).rgb * a.x + textureSampleLevel(envTex, sEnv, q, 0.0).rgb * b.x) * b.y; return c * F.sky.xyz; }
fn sunL(d: vec3f) -> vec3f { return select(vec3f(0.0), F.sunE.xyz * F.sunE.w, dot(d, F.sun.xyz) > F.sun.w && (F.opt2.x & (F_NOSUN | F_WHITE)) == 0u); }
