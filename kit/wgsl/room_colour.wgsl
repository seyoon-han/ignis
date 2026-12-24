// How much of the light in a room is left from one meeting with its surfaces to the next, per colour, once it has gone round a few times: q. All the light that still follows is then 1 / (1 - q) times what arrives now: a path that ends in the room (path.wgsl, `end`) takes
// its last place times this. Asked of the room and not of the path: three surfaces met by one path say it badly (three white ones beside a red wall: five times; the room: three times), and the mean colour of the room says it too low (light lives on where the walls are bright, not in dark furniture).
// 4096 walks per room, 64 of them in every picture, always with the same chances: the answer of a room in which nothing moves stands still, and a door that opens comes in over a second. A walk goes on like diffuse light; what leaves through an opening counts as lost.
// The same walks say what a room sees through its openings, looking up and looking down: sky, ground and walls outside in sun, sky light and lamps (no ray of the picture goes out there from the last place of a path; without the walls and lamps outside, that place had a fifth too little light).
@group(1) @binding(0) var<storage, read_write> col: array<vec4f, 1292>; // 0..3: the rooms of the four openings, xyz: 1 / (1 - q), w = 1: known; 4..7: the light from outside, below; 8..11: above; then for each room 64 parts of five sums over its walks: (w: walks), what is left after meetings 3 to 5, after 4 to 6, light from outside, below and above (w: looks)
const STEPS = 6u; struct Sums { m: mat4x4f, up: vec4f } var<workgroup> got: array<Sums, 64>;
fn asked(i: u32) -> bool { let p = F.portal[i]; if (p.hi.w * p.lo.w <= 0.0 || p.lo.x < -1e8) { return false; } return same(i) == i; }
fn same(i: u32) -> u32 { for (var j = 0u; j < i; j++) { if (all(F.portal[j].lo == F.portal[i].lo) && all(F.portal[j].hi == F.portal[i].hi)) { return j; } } return i; } // two openings of one room
@compute @workgroup_size(64) fn main(@builtin(workgroup_id) wid: vec3u, @builtin(local_invocation_index) li: u32) {
  let part = (F.res.z + wid.x) % 64u; for (var i = 0u; i < 4u; i++) { var g = Sums(); if (asked(i)) { rngInit(vec2u(li, part), i, 60493u); g = walk(F.portal[i]); } got[li] = g; workgroupBarrier();
    if (li == 0u) { var s = Sums(); for (var k = 0u; k < 64u; k++) { s.m += got[k].m; s.up += got[k].up; } let at = 12u + (i * 64u + part) * 5u; for (var c = 0u; c < 4u; c++) { col[at + c] = s.m[c]; } col[at + 4u] = s.up; } workgroupBarrier(); }
}
fn within(p: Portal, x: vec3f) -> bool { return all(x >= p.lo.xyz - 0.03) && all(x <= p.hi.xyz + 0.03); }
fn walk(p: Portal) -> Sums { var s = Sums(); let O = mix(p.lo.xyz, p.hi.xyz, vec3f(rnd2(), rnd())); let q = rnd2(); let z = 1.0 - 2.0 * q.x; let y = sqrt(max(1.0 - z * z, 0.0)); var o = O; var d = vec3f(y * cos(2.0 * PI * q.y), y * sin(2.0 * PI * q.y), z); var a = vec3f(1.0);
  for (var n = 0u; n < STEPS + 2u; n++) { let h = closest(o, d, 1e9, MASK_OPAQUE); if (h.tri == NOHIT) { if (d.y >= 0.0) { s.up = vec4f(envL(d, 3.0), 1.0); } break; } let x = surface(o, d, h, false, vec3f(0.0), vec3f(0.0), 0.02); let L = lobes(x.base, max(x.rough, 0.45), x.metal, max(-dot(x.N, d), 1e-3)); let own = min(L.dA + L.sA, vec3f(1.0));
    if (!within(p, x.P)) { let c = max(dot(x.N, F.sun.xyz), 0.0); var e = x.em; if (c > 0.0) { e += own * F.sunE.xyz * (c * INV_PI * shadow(x.P, x.Ng, F.sun.xyz, 1e9)); }
      let l = pickLight(x.P, x.Ng, x.N, -d, L, 1u, 1u, 3.0, true); if (l.W > 0.0) { let v = evalB2(L, x.Ng, x.N, -d, l.w); e += (v.d + v.s) * l.Li * (l.W * shadow(x.P, x.Ng, l.w, l.dist)); } if (d.y < 0.0) { s.m[3] = vec4f(e, 1.0); } else { s.up = vec4f(e, 1.0); } break; }
    if (n == 1u) { s.m[0].w = 1.0; } // here a path of the picture would have ended: the walk begins
    if (n > 1u) { a *= own; if (n > 3u && n <= STEPS) { s.m[1] += vec4f(a, 0.0); } if (n > 4u) { s.m[2] += vec4f(a, 0.0); } }
    let u = rnd2(); let r = sqrt(u.x); o = offs(x.P, x.Ng); d = basis(x.Ng) * vec3f(r * cos(2.0 * PI * u.y), r * sin(2.0 * PI * u.y), sqrt(1.0 - u.x)); }
  return s; }
@compute @workgroup_size(1) fn sum() { for (var i = 0u; i < 4u; i++) { var s = mat4x4f(); var o = vec4f(0.0); for (var k = 0u; k < 64u; k++) { let at = 12u + (i * 64u + k) * 5u; s += mat4x4f(col[at], col[at + 1u], col[at + 2u], col[at + 3u]); o += col[at + 4u]; }
  var c = vec4f(0.0); if (s[0].w > 0.0) { c = vec4f(1.0 / (1.0 - clamp(s[2].xyz / max(s[1].xyz, vec3f(1e-6)), vec3f(0.0), vec3f(0.9))), 1.0); } /* at most ten times */ var g = s[3] / max(s[3].w, 1.0); o /= max(o.w, 1.0);
  let j = same(i); if (j < i && F.portal[i].lo.w > 0.0) { c = col[j]; g = col[4u + j]; o = col[8u + j]; } col[i] = c; col[4u + i] = g; col[8u + i] = o; } }
