// Exact unsigned distance of each cell centre to the opaque triangles by a closest-point query on the same 8-wide BVH the rays use. First per brick of 4^3 cells, then per cell with the brick's result as search radius.
@group(1) @binding(0) var<uniform> SD: Sdf;
@group(1) @binding(1) var coarseW: texture_storage_3d<r32float, write>;
@group(1) @binding(2) var coarseR: texture_3d<f32>;
@group(1) @binding(3) var distW: texture_storage_3d<rg32float, write>; // unsigned distance, distance signed by the side of the nearest triangle
@group(1) @binding(4) var albW: texture_storage_3d<rgba8unorm, write>;
@group(1) @binding(5) var norW: texture_storage_3d<rgba8snorm, write>;
@group(1) @binding(6) var radW: texture_storage_3d<rgba16float, write>;
@group(1) @binding(7) var up: texture_3d<f32>; // the next coarser level: its value plus the way to its cell centre bounds the search
struct Near { d2: f32, b: vec2f, tri: u32, inst: u32 }
fn triNear(p: vec3f, a: vec3f, ab: vec3f, ac: vec3f) -> vec3f { // closest point (Ericson): barycentrics of b and c, squared distance
  let ap = p - a; let d1 = dot(ab, ap); let d2 = dot(ac, ap); var r = vec2f(0.0);
  if (d1 <= 0.0 && d2 <= 0.0) { r = vec2f(0.0); } else { let bp = ap - ab; let d3 = dot(ab, bp); let d4 = dot(ac, bp);
    if (d3 >= 0.0 && d4 <= d3) { r = vec2f(1.0, 0.0); } else { let vc = d1 * d4 - d3 * d2; let cp = ap - ac; let d5 = dot(ab, cp); let d6 = dot(ac, cp);
      if (vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0) { r = vec2f(d1 / (d1 - d3), 0.0); } else if (d6 >= 0.0 && d5 <= d6) { r = vec2f(0.0, 1.0); } else { let vb = d5 * d2 - d1 * d6;
        if (vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0) { r = vec2f(0.0, d2 / (d2 - d6)); } else { let va = d3 * d6 - d5 * d4;
          if (va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0) { let w = (d4 - d3) / ((d4 - d3) + (d5 - d6)); r = vec2f(1.0 - w, w); } else { let k = 1.0 / (va + vb + vc); r = vec2f(vb * k, vc * k); } } } } }
  let q = ap - ab * r.x - ac * r.y; return vec3f(r, dot(q, q)); }
fn nearest(P: vec3f, r0: f32) -> Near {
  var h = Near(r0 * r0, vec2f(0.0), NOHIT, 0u); var stack: array<vec2u, 24>; var tstack: array<u32, 32>; let n = F.opt2.w; let useT = USE_TLAS; var cur = 0u; var ns = 0u; var cn = 0u; var have = useT;
  loop {
    var ii = 0u;
    if (useT) { var got = false; while (!got) { if (!have) { if (ns == 0u) { break; } ns--; cn = tstack[ns]; have = true; } let a = tl[cn * 2u]; let b = tl[cn * 2u + 1u]; let g = max(max(a.xyz - P, P - b.xyz), vec3f(0.0)); if (dot(g, g) >= h.d2) { have = false; continue; }
        if (bitcast<u32>(b.w) == 1u) { ii = bitcast<u32>(a.w); got = true; have = false; } else { let l = bitcast<u32>(a.w); let gl = max(max(tl[l * 2u].xyz - P, P - tl[l * 2u + 1u].xyz), vec3f(0.0)); let gr = max(max(tl[l * 2u + 2u].xyz - P, P - tl[l * 2u + 3u].xyz), vec3f(0.0)); if (dot(gl, gl) <= dot(gr, gr)) { tstack[ns] = l + 1u; cn = l; } else { tstack[ns] = l; cn = l + 1u; } ns++; } }
      if (!got) { break; } }
    else { if (cur >= n) { break; } ii = cur; cur++; }
    if ((insts[ii].mask & MASK_STILL) == 0u) { continue; } let g = max(max(insts[ii].lo.xyz - P, P - insts[ii].hi.xyz), vec3f(0.0)); if (dot(g, g) >= h.d2) { continue; }
    var p = P; if ((insts[ii].flags & 1u) == 0u) { p = mul34(insts[ii].inv, P); }
    let nodeBase = insts[ii].node; let triBase = insts[ii].tri; var sp = 0u; var ng = vec2u(0u, 0x80000000u); var tg = vec2u(0u);
    loop {
      if (ng.y > 0x00ffffffu) {
        let imask = ng.y; let bit = firstLeadingBit(ng.y); let base = ng.x; ng.y &= ~(1u << bit); if (ng.y > 0x00ffffffu) { stack[sp] = ng; sp++; }
        let rel = countOneBits(imask & 255u & ~(0xffffffffu << (bit - 24u))); let a = (nodeBase + base + rel) * 5u; let n0 = nodes[a]; let n1 = nodes[a + 1u]; let n2 = nodes[a + 2u]; let n3 = nodes[a + 3u]; let n4 = nodes[a + 4u];
        let e = exp2(vec3f(vec3i(s8(n0.w, 0u), s8(n0.w, 1u), s8(n0.w, 2u)))); let og = bitcast<vec3f>(n0.xyz) - p; var hm = 0u;
        for (var k = 0u; k < 2u; k++) { let mta = n1[2u + k]; let bi = mta & 0x1f1f1f1fu; let cb = (mta >> 5u) & 0x07070707u;
          let dx = max(max(u8x4(n2[k]) * e.x + og.x, -(u8x4(n3[2u + k]) * e.x + og.x)), vec4f(0.0)); let dy = max(max(u8x4(n2[2u + k]) * e.y + og.y, -(u8x4(n4[k]) * e.y + og.y)), vec4f(0.0)); let dz = max(max(u8x4(n3[k]) * e.z + og.z, -(u8x4(n4[2u + k]) * e.z + og.z)), vec4f(0.0));
          let ok = dx * dx + dy * dy + dz * dz < vec4f(h.d2); let sh = vec4u(bi, bi >> 8u, bi >> 16u, bi >> 24u) & vec4u(255u); let c4 = vec4u(cb, cb >> 8u, cb >> 16u, cb >> 24u) & vec4u(255u); let m = select(vec4u(0u), c4 << sh, ok); hm |= m.x | m.y | m.z | m.w; }
        ng = vec2u(n1.x, (hm & 0xff000000u) | (n0.w >> 24u)); tg = vec2u(n1.y, hm & 0x00ffffffu);
      } else { tg = ng; ng = vec2u(0u); }
      while (tg.y != 0u) { let b = firstLeadingBit(tg.y); tg.y &= ~(1u << b); let ti = triBase + tg.x + b; let q = ti * 3u; let v0 = tris[q].xyz; let r = triNear(p, v0, tris[q + 1u].xyz - v0, tris[q + 2u].xyz - v0); if (r.z < h.d2) { h = Near(r.z, r.xy, ti, ii); } }
      if (ng.y <= 0x00ffffffu) { if (sp == 0u) { break; } sp--; ng = stack[sp]; }
    }
  } return h; }
@compute @workgroup_size(4, 4, 4) fn coarse(@builtin(global_invocation_id) id: vec3u) { if (any(vec3i(id) * 4 >= SD.regN.xyz)) { return; } let c = SD.cell[SD.reg.w]; let P = (vec3f(SD.reg.xyz + vec3i(id) * 4) + 2.0) * c; var r = 100.0;
  let l = SD.reg.w + 1; if (l < i32(SD.n.y)) { let k = SD.cell[l]; let v = vec3i(floor(P / k)); let q = v - SD.lo[l].xyz; let n = i32(SD.n.x); if (all(q >= vec3i(0)) && all(q < vec3i(n))) { let d = textureLoad(up, vec3u(((v % n) + n) % n), 0).x; r = d + distance(P, (vec3f(v) + 0.5) * k) * 1.0001 + 0.02; } }
  textureStore(coarseW, id, vec4f(sqrt(nearest(P, r).d2), 0.0, 0.0, 0.0)); }
@compute @workgroup_size(4, 4, 4) fn fine(@builtin(global_invocation_id) id: vec3u) {
  if (any(vec3i(id) >= SD.regN.xyz)) { return; } let c = SD.cell[SD.reg.w]; let v = SD.reg.xyz + vec3i(id); let P = (vec3f(v) + 0.5) * c; let n = i32(SD.n.x); let tx = vec3u(((v % n) + n) % n);
  let cc = (vec3f(SD.reg.xyz + vec3i(id / 4u) * 4) + 2.0) * c; let h = nearest(P, textureLoad(coarseR, id / 4u, 0).x + length(P - cc) * 1.0001 + 1e-5); let d = sqrt(h.d2); var sg = 1.0;
  var alb = vec4f(0.0); var nor = vec4f(0.0);
  if (h.tri != NOHIT && d < 3.0 * c) { let q = h.tri * 3u; let e1 = tris[q + 1u].xyz - tris[q].xyz; let e2 = tris[q + 2u].xyz - tris[q].xyz; var X = tris[q].xyz + e1 * h.b.x + e2 * h.b.y; var g = cross(e1, e2); if ((insts[h.inst].flags & 1u) == 0u) { X = mul34(insts[h.inst].m, X); g = mulT33(insts[h.inst].inv, g); }
    g = normalize(g); let front = dot(P - X, g) >= 0.0; sg = select(-1.0, 1.0, front); /* cells behind a surface hold no light: black insides and sunlit outer walls would mix into the lookups */ let s = surface(X + g, -g, Hit(1.0, h.b, h.tri, h.inst), false, vec3f(0.0), vec3f(0.0), c); let L = lobes(s.base, max(s.rough, 0.3), s.metal, 0.5); /* the cache is diffuse, but gloss sends light on as well: keep the sum of both albedos */ alb = vec4f(sqrt(clamp(L.dA + L.sA, vec3f(0.0), vec3f(1.0))), 1.0); nor = vec4f(g, select(0.0, 1.0, front)); }
  textureStore(distW, tx, vec4f(d, d * sg, 0.0, 0.0)); textureStore(albW, tx, alb); textureStore(norW, tx, nor); if (SD.regN.w == 0) { textureStore(radW, tx, vec4f(0.0)); } }
