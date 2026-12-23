// Rays through the distance field, the light cache (a quarter of its cells per frame) and the per-pixel pass that replaces path.wgsl.
@group(1) @binding(0) var<uniform> SD: Sdf;
@group(1) @binding(1) var d0: texture_3d<f32>;
@group(1) @binding(2) var d1: texture_3d<f32>;
@group(1) @binding(3) var d2: texture_3d<f32>;
@group(1) @binding(4) var r0: texture_3d<f32>;
@group(1) @binding(5) var r1: texture_3d<f32>;
@group(1) @binding(6) var r2: texture_3d<f32>;
@group(1) @binding(7) var sRep: sampler;
fn sd2(l: i32, p: vec3f) -> vec2f { let u = p / (SD.cell[l] * f32(SD.n.x)); switch (l) { case 0: { return textureSampleLevel(d0, sRep, u, 0.0).xy; } case 1: { return textureSampleLevel(d1, sRep, u, 0.0).xy; } default: { return textureSampleLevel(d2, sRep, u, 0.0).xy; } } }
fn sd(l: i32, p: vec3f) -> f32 { return sd2(l, p).x; }
fn cache(p: vec3f) -> vec3f { if ((SD.n.w & SF_DIRECT) != 0u) { return vec3f(0.0); } let l = sdLevel(p); if (l < 0) { return vec3f(0.0); } let u = p / (SD.cell[l] * f32(SD.n.x)); var r: vec4f; switch (l) { case 0: { r = textureSampleLevel(r0, sRep, u, 0.0); } case 1: { r = textureSampleLevel(r1, sRep, u, 0.0); } default: { r = textureSampleLevel(r2, sRep, u, 0.0); } } return r.rgb / max(r.a, 1e-3) * SD.owed[l * 4 + i32(fract(u.z) * 4.0)].xyz; }
// Distance to the first surface, or -1. A surface is met where the signed value changes side close to a surface; the unsigned value alone (which never falls below half a cell on a wall between two cells) only decides for sheets thinner than a cell.
var<private> left: f32; // where the last march left the field, -1: it did not. What lies beyond is asked of the tree (beyond, open)
fn march(O: vec3f, D: vec3f, t0: f32, tmax: f32) -> f32 {
  left = -1.0; var t = t0; var s0 = 0.0; for (var i = 0; i < 96; i++) { if (t >= tmax) { return -1.0; } let p = O + D * t; let l = sdLevel(p); if (l < 0) { left = t; return -1.0; } let c = SD.cell[l]; let d = sd2(l, p); if (s0 == 0.0) { s0 = select(-1.0, 1.0, d.y >= 0.0); }
    if (d.x < SD.lim.x * c || (d.x < SD.lim.y * c && d.y * s0 < SD.lim.z * c)) { return t; } t += max(d.x - 0.3 * c, 0.25 * c); } return t; /* out of steps: a grazing ray, never sky */ }
fn beyond(O: vec3f, D: vec3f, tmax: f32, any: u32) -> Hit { var h = Hit(tmax, vec2f(0.0), NOHIT, 0u); if (left >= 0.0 && left < tmax) { h = traceRay(O + D * left, D, tmax - left, MASK_STILL, any); if (h.tri != NOHIT) { h.t += left; } } return h; }
fn open(O: vec3f, D: vec3f, t0: f32, tmax: f32) -> bool { return march(O, D, t0, tmax) < 0.0 && beyond(O, D, tmax, 1u).tri == NOHIT; }
fn cellAt(p: vec3f) -> f32 { let l = sdLevel(p); return SD.cell[max(l, 0)]; }
// Light at a hit: read one cell in front of the surface, on the side the ray came from. The march may stop just behind the surface; following the distance from there would lead into the wall, where the cells are empty.
fn cacheAt(q: vec3f, D: vec3f) -> vec3f { let l = max(sdLevel(q), 0); let c = SD.cell[l]; let h = 0.5 * c; let g = vec3f(sd2(l, q + vec3f(h, 0.0, 0.0)).y - sd2(l, q - vec3f(h, 0.0, 0.0)).y, sd2(l, q + vec3f(0.0, h, 0.0)).y - sd2(l, q - vec3f(0.0, h, 0.0)).y, sd2(l, q + vec3f(0.0, 0.0, h)).y - sd2(l, q - vec3f(0.0, 0.0, h)).y);
  let k = dot(g, g); if (k < 1e-2 * c * c) { return cache(q - D * c); } let f = select(1.0, -1.0, dot(g, D) > 0.0); return cache(q + g * (f * inverseSqrt(k) * max(c - f * sd2(l, q).y, 0.0))); }
struct SHit { t: f32, L: vec3f }
const NEAR_CELLS = 5.0;
// Beyond the field nothing is known of the surroundings, and taking them for open sky made far walls glow. Few pixels lie out there: they get real rays, and what those hit is lit by the sun and by one look at the sky.
fn farRay(P: vec3f, Ng: vec3f, D: vec3f) -> SHit { let o = offs(P, Ng); let h = traceRay(o, D, 1e9, MASK_OPAQUE, 0u); if (h.tri == NOHIT) { return SHit(-1.0, vec3f(0.0)); } let s = surface(o, D, h, false, vec3f(0.0), vec3f(0.0), h.t * 0.1); let b = s.base * INV_PI; var L = vec3f(0.0);
  let cs = dot(s.Ns, F.sun.xyz); if (cs > 0.0 && (F.opt2.x & F_NOSUN) == 0u) { L += b * cs * F.sunE.xyz * shadow(s.P, s.Ng, F.sun.xyz, 1e9); }
  let u = rnd2(); let r = sqrt(u.x); let W = basis(s.Ns) * vec3f(r * cos(2.0 * PI * u.y), r * sin(2.0 * PI * u.y), sqrt(1.0 - u.x)); if (dot(W, s.Ng) > 0.0 && traceRay(offs(s.P, s.Ng), W, 1e9, MASK_OPAQUE, 1u).tri == NOHIT) { L += s.base * envL(W, 3.0); } return SHit(h.t, L); }
// nearest surface along a ray that starts on a surface: t < 0 = sky. L = light leaving it, from the cache.
fn sdRay(P: vec3f, Ng: vec3f, D: vec3f) -> SHit { if (sdLevel(P) < 0) { return farRay(P, Ng, D); } let h = sdStill(P, Ng, D); if ((SD.n.w & SF_EXACT) == 0u) { return h; } let o = offs(P, Ng); let e = traceRay(o, D, select(h.t, 1e3, h.t < 0.0), MASK_EXACT, 0u); if (e.tri == NOHIT) { return h; } return SHit(e.t, moverL(surface(o, D, e, false, vec3f(0.0), vec3f(0.0), cellAt(P)))); }
// light leaving a body or a cut-out: no cells of the cache lie on it, so the sun is asked directly and one ray through the field brings the rest
fn clear(P: vec3f, Ng: vec3f, D: vec3f) -> bool { return traceRay(offs(P, Ng), D, 1e3, MASK_EXACT, 1u).tri == NOHIT; } // no body and no leaf in the way
fn moverL(s: Surf) -> vec3f { var L = s.em; let a = s.base * (1.0 - 0.5 * s.metal); let ns = dot(s.N, F.sun.xyz); let o = s.P + s.Ng * (1.6 * cellAt(s.P)); if (ns > 0.0 && (F.opt2.x & (F_NOSUN | F_WHITE)) == 0u && dot(s.Ng, F.sun.xyz) > 0.0 && open(o, F.sun.xyz, 0.0, 1e3) && clear(s.P, s.Ng, F.sun.xyz)) { L += a * INV_PI * ns * F.sunE.xyz; }
  let u = rnd2(); let r = sqrt(u.x); let W = basis(s.N) * vec3f(r * cos(2.0 * PI * u.y), r * sin(2.0 * PI * u.y), sqrt(1.0 - u.x)); if (dot(W, s.Ng) <= 0.0 || !clear(s.P, s.Ng, W)) { return L; } let t = march(o, W, 0.0, 1e3); if (t < 0.0) { return L + a * envL(W, 3.0); } return L + a * cacheAt(o + W * t, W); }
fn sdStill(P: vec3f, Ng: vec3f, D: vec3f) -> SHit { let c = cellAt(P); var t0 = 0.0; if ((SD.n.w & SF_NEAR) != 0u) { let h = traceRay(offs(P, Ng), D, NEAR_CELLS * c, MASK_OPAQUE, 0u); if (h.tri != NOHIT) { let s = surface(offs(P, Ng), D, h, false, vec3f(0.0), vec3f(0.0), c); return SHit(h.t, cache(s.P + s.Ng * cellAt(s.P))); } t0 = NEAR_CELLS * c; }
  let o = P + Ng * (1.6 * c); let t = march(o, D, t0, 1e3); if (t < 0.0) { if (left > t0) { return SHit(-1.0, vec3f(0.0)); } let f = beyond(o, D, 1e3, 0u); if (f.tri == NOHIT) { return SHit(-1.0, vec3f(0.0)); } return SHit(f.t, moverL(surface(o, D, f, false, vec3f(0.0), vec3f(0.0), 0.02 * f.t))); } return SHit(t, cacheAt(o + D * t, D)); }
fn sdVis(P: vec3f, Ng: vec3f, D: vec3f, dist: f32) -> f32 { if (dot(Ng, D) <= 0.0) { return 0.0; } if ((SD.n.w & SF_EXACT) != 0u && traceRay(offs(P, Ng), D, dist, MASK_EXACT, 1u).tri != NOHIT) { return 0.0; } let c = cellAt(P); var t0 = 0.0; if ((SD.n.w & SF_NEAR) != 0u) { if (traceRay(offs(P, Ng), D, min(dist, NEAR_CELLS * c), MASK_OPAQUE, 1u).tri != NOHIT) { return 0.0; } t0 = NEAR_CELLS * c; } 
  let o = P + Ng * (1.6 * c); if (!open(o, D, t0, min(dist - 3.0 * c, 1e3))) { return 0.0; }
  if (dist < 1e3) { if (traceRay(P + D * dist * 0.9995, -D, min(dist, 4.0 * c), MASK_OPAQUE, 1u).tri != NOHIT) { return 0.0; } } /* the end at a lamp: its shade is thinner than a cell, so this part is traced exactly */ return 1.0; }
