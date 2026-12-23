@fragment fn prim(@builtin(primitive_index) i: u32) -> @location(0) u32 { return i + u32(V.res.z) / 3u + 1u; }
