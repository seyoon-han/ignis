// Small maths: 3x4 row-major matrices (what the shaders and the instance records use), quaternions [x, y, z, w].
export const quat = {
  identity: () => [0, 0, 0, 1],
  fromAxisAngle: (axis, a) => { const l = Math.hypot(...axis) || 1, s = Math.sin(a / 2) / l; return [axis[0] * s, axis[1] * s, axis[2] * s, Math.cos(a / 2)]; },
  fromEuler: (x, y, z) => { const [a, b, c] = [x / 2, y / 2, z / 2], [sa, sb, sc, ca, cb, cc] = [Math.sin(a), Math.sin(b), Math.sin(c), Math.cos(a), Math.cos(b), Math.cos(c)]; return [sa * cb * cc + ca * sb * sc, ca * sb * cc - sa * cb * sc, ca * cb * sc + sa * sb * cc, ca * cb * cc - sa * sb * sc]; }, // x, then y, then z applied last (XYZ order)
  mul: (a, b) => [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]],
};
// T * R * S as 12 numbers, rows of a 3x4 matrix
export function compose(p, q, s) { const [x, y, z, w] = q, l = Math.hypot(x, y, z, w) || 1, X = x / l, Y = y / l, Z = z / l, W = w / l, sx = s[0], sy = s[1], sz = s[2];
  return [(1 - 2 * (Y * Y + Z * Z)) * sx, 2 * (X * Y - Z * W) * sy, 2 * (X * Z + Y * W) * sz, p[0], 2 * (X * Y + Z * W) * sx, (1 - 2 * (X * X + Z * Z)) * sy, 2 * (Y * Z - X * W) * sz, p[1], 2 * (X * Z - Y * W) * sx, 2 * (Y * Z + X * W) * sy, (1 - 2 * (X * X + Y * Y)) * sz, p[2]]; }
export const mul34 = (a, b) => { const o = new Array(12); for (let r = 0; r < 3; r++) for (let c = 0; c < 4; c++) o[r * 4 + c] = a[r * 4] * b[c] + a[r * 4 + 1] * b[4 + c] + a[r * 4 + 2] * b[8 + c] + (c === 3 ? a[r * 4 + 3] : 0); return o; };
export const inv34 = (m) => { const [a, b, c, tx, d, e, f, ty, g, h, i, tz] = m; const A = e * i - f * h, B = f * g - d * i, C = d * h - e * g, det = a * A + b * B + c * C; if (!(Math.abs(det) > 1e-30)) return null; const k = 1 / det; const r = [A * k, (c * h - b * i) * k, (b * f - c * e) * k, B * k, (a * i - c * g) * k, (c * d - a * f) * k, C * k, (b * g - a * h) * k, (a * e - b * d) * k]; return [r[0], r[1], r[2], -(r[0] * tx + r[1] * ty + r[2] * tz), r[3], r[4], r[5], -(r[3] * tx + r[4] * ty + r[5] * tz), r[6], r[7], r[8], -(r[6] * tx + r[7] * ty + r[8] * tz)]; };
export const IDENTITY34 = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0];
export const norm3 = (v) => { const l = Math.hypot(...v) || 1; return v.map((x) => x / l); };
export const sub3 = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], cross3 = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], dot3 = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const finite = (...a) => a.every((v) => Array.isArray(v) ? v.every(Number.isFinite) : Number.isFinite(v));
