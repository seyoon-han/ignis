// Visibility pass: position only; the pixel keeps which triangle of the index list covers it.
@group(1) @binding(0) var<storage, read> vis: array<vec2u>;
@group(1) @binding(1) var<storage, read> idx: array<u32>;
struct Out { @builtin(position) p: vec4f, @location(0) @interpolate(flat, either) t: u32 }
fn pos(iv: u32) -> vec4f { let v = vis[iv >> 7u]; let I = insts[v.x]; let M = meshes[I.mesh]; var p = V.vp * vec4f(xf(I.m, vpos(M.lo, M.ext, M.off.x, geo[M.off.y + clusters[v.y].vo + (iv & 127u)])), 1.0); if (V.opt.y > 0.5) { p.z = min(p.z, 1.0); } return p; }
@vertex fn indexed(@builtin(vertex_index) iv: u32) -> @builtin(position) vec4f { return pos(iv); }
@vertex fn pull(@builtin(vertex_index) i: u32) -> Out { return Out(pos(idx[u32(V.res.z) + i]), i / 3u + u32(V.res.z) / 3u + 1u); }
@fragment fn id(@location(0) @interpolate(flat, either) t: u32) -> @location(0) u32 { return t; }
