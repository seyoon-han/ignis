// Software ray source: 8-wide compressed BVH per object, linear list of instances on top.
// mode 0: closest hit. mode 1: any hit. mode 2: every hit, multiplies glassT by (1 - Fresnel) per surface.
var<private> glassT: f32;
fn dielF(c: f32, eta: f32) -> f32 { let s2 = eta * eta * (1.0 - c * c); if (s2 >= 1.0) { return 1.0; } let t = sqrt(1.0 - s2); let a = (eta * c - t) / (eta * c + t); let b = (c - eta * t) / (c + eta * t); return 0.5 * (a * a + b * b); }
fn tbox(n: u32, O: vec3f, rW: vec3f, tmax: f32) -> f32 { let t0 = (tl[n * 2u].xyz - O) * rW; let t1 = (tl[n * 2u + 1u].xyz - O) * rW; let mn = min(t0, t1); let mx = max(t0, t1); let tn = max(max(mn.x, mn.y), max(mn.z, 0.0)); let tf = min(min(mx.x, mx.y), min(mx.z, tmax)); return select(-1.0, tn, tn <= tf); }
fn traceRay(O: vec3f, D: vec3f, tmax: f32, mask: u32, mode: u32) -> Hit {
  var h = Hit(tmax, vec2f(0.0), NOHIT, 0u); var stack: array<vec2u, 24>; var tstack: array<u32, 32>; let n = F.opt2.w; let rW = 1.0 / select(D, vec3f(1e-12), abs(D) < vec3f(1e-12)); let useT = USE_TLAS;
  var cur = 0u; var ns = 0u; var cn = 0u; var haveNode = useT && tbox(0u, O, rW, tmax) >= 0.0;
  loop {
    var ii = 0u;
    if (useT) { var got = false; // next instance from the top level tree: nearer child first
      while (!got) { if (!haveNode) { if (ns == 0u) { break; } ns--; cn = tstack[ns]; haveNode = true; }
        let b = tl[cn * 2u + 1u]; let a = tl[cn * 2u];
        if (bitcast<u32>(b.w) == 1u) { ii = bitcast<u32>(a.w); got = true; haveNode = false; }
        else { let l = bitcast<u32>(a.w); let tl_ = tbox(l, O, rW, h.t); let tr_ = tbox(l + 1u, O, rW, h.t);
          if (tl_ >= 0.0 && tr_ >= 0.0) { if (tl_ <= tr_) { tstack[ns] = l + 1u; cn = l; } else { tstack[ns] = l; cn = l + 1u; } ns++; haveNode = true; }
          else if (tl_ >= 0.0) { cn = l; haveNode = true; } else if (tr_ >= 0.0) { cn = l + 1u; haveNode = true; } else { haveNode = false; } } }
      if (!got) { break; } }
    else { if (cur >= n) { break; } ii = cur; cur++; }
    let msk = insts[ii].mask; if ((msk & mask) == 0u) { continue; }
    let ta = (insts[ii].lo.xyz - O) * rW; let tb = (insts[ii].hi.xyz - O) * rW; let t0 = min(ta, tb); let t1 = max(ta, tb); if (max(max(t0.x, t0.y), max(t0.z, 0.0)) > min(min(t1.x, t1.y), min(t1.z, h.t))) { continue; }
    var o = O; var d = D; if ((insts[ii].flags & 1u) == 0u) { let q = insts[ii].inv; o = mul34(q, O); d = mul33(q, D); }
    let r = 1.0 / select(d, vec3f(1e-12), abs(d) < vec3f(1e-12)); let neg = r < vec3f(0.0); let octinv = select(4u, 0u, neg.x) | select(2u, 0u, neg.y) | select(1u, 0u, neg.z); let oct4 = octinv * 0x01010101u;
    let nodeBase = insts[ii].node; let triBase = insts[ii].tri; var sp = 0u; var ng = vec2u(0u, 0x80000000u); var tg = vec2u(0u);
    loop {
      if (ng.y > 0x00ffffffu) {
        let imask = ng.y; let bit = firstLeadingBit(ng.y); let base = ng.x; ng.y &= ~(1u << bit); if (ng.y > 0x00ffffffu) { stack[sp] = ng; sp++; }
        let slot = (bit - 24u) ^ octinv; let rel = countOneBits(imask & 255u & ~(0xffffffffu << slot)); let a = (nodeBase + base + rel) * 5u;
        let n0 = nodes[a]; let n1 = nodes[a + 1u]; let n2 = nodes[a + 2u]; let n3 = nodes[a + 3u]; let n4 = nodes[a + 4u];
        let e = vec3f(vec3i(s8(n0.w, 0u), s8(n0.w, 1u), s8(n0.w, 2u))); let ad = exp2(e) * r; let og = (bitcast<vec3f>(n0.xyz) - o) * r; var hm = 0u;
        for (var k = 0u; k < 2u; k++) {
          let mta = n1[2u + k]; let inner = (mta & (mta << 1u)) & 0x10101010u; let im = (inner >> 4u) * 0xffu; let bi = (mta ^ (oct4 & im)) & 0x1f1f1f1fu; let cb = (mta >> 5u) & 0x07070707u;
          let lx = n2[k]; let ly = n2[2u + k]; let lz = n3[k]; let hx = n3[2u + k]; let hy = n4[k]; let hz = n4[2u + k];
          let x0 = u8x4(select(lx, hx, neg.x)) * ad.x + og.x; let x1 = u8x4(select(hx, lx, neg.x)) * ad.x + og.x; let y0 = u8x4(select(ly, hy, neg.y)) * ad.y + og.y; let y1 = u8x4(select(hy, ly, neg.y)) * ad.y + og.y; let z0 = u8x4(select(lz, hz, neg.z)) * ad.z + og.z; let z1 = u8x4(select(hz, lz, neg.z)) * ad.z + og.z;
          let tn = max(max(x0, y0), max(z0, vec4f(0.0))); let tf = min(min(x1, y1), min(z1, vec4f(h.t))); let ok = tn <= tf * 1.0000004;
          let sh = vec4u(bi, bi >> 8u, bi >> 16u, bi >> 24u) & vec4u(255u); let c4 = vec4u(cb, cb >> 8u, cb >> 16u, cb >> 24u) & vec4u(255u); let m = select(vec4u(0u), c4 << sh, ok); hm |= m.x | m.y | m.z | m.w;
        }
        ng = vec2u(n1.x, (hm & 0xff000000u) | (n0.w >> 24u)); tg = vec2u(n1.y, hm & 0x00ffffffu);
      } else { tg = ng; ng = vec2u(0u); }
      while (tg.y != 0u) {
        let b = firstLeadingBit(tg.y); tg.y &= ~(1u << b); let ti = triBase + tg.x + b; let q = ti * 3u; let v0 = tris[q].xyz; let e1 = tris[q + 1u].xyz - v0; let c2 = tris[q + 2u]; let e2 = c2.xyz - v0;
        let p = cross(d, e2); let det = dot(e1, p); let inv = 1.0 / det; let s = o - v0; let u = dot(s, p) * inv; let qq = cross(s, e1); let v = dot(d, qq) * inv; let t = dot(e2, qq) * inv;
        if (det != 0.0 && u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0 && t < h.t) {
          if (bitcast<u32>(c2.w) != 0u && !solidAt(ti, ii, vec2f(u, v), t)) { continue; }
          if (mode == 2u) { let c = abs(dot(normalize(cross(e1, e2)), normalize(d))); glassT *= 1.0 - dielF(c, 1.0 / 1.5); }
          else { h = Hit(t, vec2f(u, v), ti, ii); if (mode == 1u) { return h; } }
        }
      }
      if (ng.y <= 0x00ffffffu) { if (sp == 0u) { break; } sp--; ng = stack[sp]; }
    }
  }
  return h;
}
fn closest(o: vec3f, d: vec3f, tmax: f32, mask: u32) -> Hit { return traceRay(o, d, tmax, mask, 0u); }
// share of the light that comes through from there: 0 behind something solid, less than 1 behind glass
fn shadowRay(o: vec3f, d: vec3f, dist: f32) -> f32 { if (traceRay(o, d, dist, MASK_OPAQUE, 1u).tri != NOHIT) { return 0.0; } glassT = 1.0; _ = traceRay(o, d, dist, MASK_GLASS, 2u); return glassT; }
