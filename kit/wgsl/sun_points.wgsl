// The sun that comes through a window or a door lights the whole room, but the patch it makes is small: of the rays a wall sends out one in twenty finds it, and each of those is twenty times too bright.
// So the patch is found from the sun's side, once per picture and not once per pixel: 1024 places in the openings of the rooms (kit.portals), along the sun to the first surface. Each place reached is a small lamp;
// path.wgsl takes them as candidates beside the lamps (pickPoint), with the exact density, so nothing counts twice.
@group(1) @binding(0) var<storage, read_write> pts: array<Pt, 1024>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) { let j = id.x; pts[j].a = 0.0; pts[j].L = vec3f(0.0); let A = sunArea(); if (A <= 0.0) { return; } rngInit(vec2u(j, 77u), F.res.z, F.res.w + 104729u);
  var r = (f32(j) + rnd()) / 1024.0 * A; var k = 0u; for (var i = 0u; i < F.opt2.y; i++) { let a = sunThrough(F.portal[i]); if (a <= 0.0) { continue; } k = i; if (r < a) { break; } r -= a; }
  let p = F.portal[k]; let u = rnd2(); let v = rnd2(); let ct = 1.0 - v.x * (1.0 - F.sun.w); let st = sqrt(max(0.0, 1.0 - ct * ct)); let w = basis(F.sun.xyz) * vec3f(st * cos(2.0 * PI * v.y), st * sin(2.0 * PI * v.y), ct);
  let O = p.o.xyz + p.u.xyz * u.x + p.v.xyz * u.y + w * 60.0; let h = closest(O, -w, 1e9, MASK_OPAQUE); if (h.tri == NOHIT) { return; }
  let x = surface(O, -w, h, false, vec3f(0.0), vec3f(0.0), 0.02); let cs = dot(x.Ng, w); let cn = dot(x.N, w); if (cs <= 1e-3 || cn <= 0.0) { return; } let n = sunLines(x.P, w); if (n <= 0.0) { return; }
  glassT = 1.0; _ = traceRay(offs(x.P, x.Ng), w, 1e9, MASK_GLASS, 2u); pts[j].P = x.P; pts[j].n = octEnc(x.Ng); pts[j].a = n / A * cs; pts[j].L = lobes(x.base, x.rough, x.metal, cn).dA * (INV_PI * cn * glassT) * F.sunE.xyz; }
