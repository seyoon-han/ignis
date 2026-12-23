// The character: a few boxes, so that the template needs no model file. A glTF model with its own
// animations goes the same way: kit.load('person.glb', { asTemplates: true }), then .add() and .play().
import { quat } from '../../kit/index.js';

/** A box as the kit wants it: `size`, the middle `at` from the object's origin, a colour. */
export function box(size, at, base, more = {}) {
  const positions = [], normals = [], uvs = [], indices = [];
  const faces = [[[1, 0, 0], [0, 0, -1], [0, 1, 0]], [[-1, 0, 0], [0, 0, 1], [0, 1, 0]], [[0, 1, 0], [1, 0, 0], [0, 0, -1]],
    [[0, -1, 0], [1, 0, 0], [0, 0, 1]], [[0, 0, 1], [1, 0, 0], [0, 1, 0]], [[0, 0, -1], [-1, 0, 0], [0, 1, 0]]];
  for (const [n, u, v] of faces) {
    const first = positions.length / 3;
    for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
      positions.push(...[0, 1, 2].map((k) => at[k] + (n[k] + a * u[k] + b * v[k]) * size[k] / 2));
      normals.push(...n);
      uvs.push((a + 1) / 2, (b + 1) / 2);
    }
    indices.push(first, first + 1, first + 2, first, first + 2, first + 3);
  }
  return { positions: new Float32Array(positions), normals: new Float32Array(normals), uvs: new Float32Array(uvs),
    indices: new Uint32Array(indices), material: { base, roughness: 0.6, ...more } };
}

export async function createFigure(kit) {
  const part = async (name, size, at, colour) => kit.addMesh(name, box(size, at, colour));
  const [torso, head, leg, arm] = await Promise.all([
    part('body', [0.5, 0.65, 0.3], [0, 0.33, 0], [0.1, 0.35, 0.7]),
    part('head', [0.32, 0.32, 0.32], [0, 0.16, 0], [0.85, 0.6, 0.45]),
    // Arms and legs hang below their origin, so turning them swings them at the shoulder or hip.
    part('leg', [0.18, 0.75, 0.2], [0, -0.375, 0], [0.15, 0.15, 0.18]),
    part('arm', [0.13, 0.62, 0.16], [0, -0.31, 0], [0.1, 0.3, 0.6]),
  ]);
  const body = torso.add('body');
  head.add('head', { on: body, position: [0, 0.7, 0] });
  const limbs = [[leg, 'leg', -0.14, 0, 1], [leg, 'leg', 0.14, 0, -1], [arm, 'arm', -0.33, 0.62, -1], [arm, 'arm', 0.33, 0.62, 1]]
    .map(([mesh, name, x, y, side]) => ({ side, object: mesh.add(name, { on: body, position: [x, y, 0] }) }));
  let phase = 0;
  return {
    /** Moves the figure; true when a foot touched the ground. */
    update(dt, { x, z, facing }, walking) {
      const before = Math.floor(phase / Math.PI);
      phase = walking ? phase + dt * 9 : 0;
      body.position = [x, 0.75 + (walking ? Math.abs(Math.sin(phase)) * 0.05 : 0), z];
      body.rotation = quat.fromAxisAngle([0, 1, 0], facing);
      for (const l of limbs) l.object.rotation = quat.fromAxisAngle([1, 0, 0], Math.sin(phase) * 0.7 * l.side);
      return walking && Math.floor(phase / Math.PI) !== before;
    },
  };
}
