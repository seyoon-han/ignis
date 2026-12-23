# Blender -b --python check.py -- <file.glb> <outdir> [shot ...]
# Imports a file, prints numbers, renders stills. Figures: walk front face idle wave talk all; other files: the views in VIEWS. Without shots: everything. "numbers" = no pictures.
import bpy, sys, os, json, struct, math
import numpy as np
from mathutils import Vector, Quaternion
A = sys.argv[sys.argv.index('--') + 1:]; FILE, OUT, SHOTS = A[0], A[1], A[2:]; NAME = os.path.splitext(os.path.basename(FILE))[0]; os.makedirs(OUT, exist_ok=True)
want = lambda s: not SHOTS or s in SHOTS
V = lambda x, y, z: Vector((x, -z, y))  # glTF axes -> Blender axes
bpy.ops.wm.read_factory_settings(use_empty=True); S = bpy.context.scene; S.render.fps = 120
bpy.ops.import_scene.gltf(filepath=FILE)
raw = open(FILE, 'rb').read(); G = json.loads(raw[20:20 + struct.unpack('<I', raw[12:16])[0]])
MESH = [o for o in S.objects if o.type == 'MESH' and len(o.data.materials)]; ARM = next((o for o in S.objects if o.type == 'ARMATURE'), None)
tris = sum(len(p.vertices) - 2 for o in MESH for p in o.data.polygons)
print(f'CHECK {NAME}: {len(raw) / 1e6:.2f} MB, {tris} triangles, {len(MESH)} meshes, {len(G["materials"])} materials, {len(G.get("images", []))} pictures')

# numbers that hold for every file: winding against normals, UV area of normal-mapped parts, unit normals
def acc(i):
    a = G['accessors'][i]; v = G['bufferViews'][a['bufferView']]; n = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}[a['type']]; t = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}[a['componentType']]
    return np.frombuffer(raw, t, a['count'] * n, 28 + struct.unpack('<I', raw[12:16])[0] + v['byteOffset'] + a.get('byteOffset', 0)).reshape(-1, n)
flip = flat = zero = total = 0; badn = 0
for m in G['meshes']:
    for p in m['primitives']:
        P, N, I = acc(p['attributes']['POSITION']).astype(float), acc(p['attributes']['NORMAL']), acc(p['indices']).reshape(-1, 3); g = np.cross(P[I[:, 1]] - P[I[:, 0]], P[I[:, 2]] - P[I[:, 0]]); l = np.linalg.norm(g, axis=1); total += len(I); zero += int((l < 1e-10).sum()); mat = G['materials'][p['material']]
        f = (g * N[I].sum(1)).sum(1) < 0; flip += int(f.sum()); badn += int((abs(np.linalg.norm(N, axis=1) - 1) > 0.01).sum())
        if f.sum(): print(f'  turned: {m["name"]} / {mat["name"]}: {int(f.sum())} of {len(I)}')
        if 'normalTexture' in mat: U = acc(p['attributes']['TEXCOORD_0']).astype(float); a, b = U[I[:, 1]] - U[I[:, 0]], U[I[:, 2]] - U[I[:, 0]]; k = abs(a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]) / np.maximum(l, 1e-12); w = k < np.median(k) * 0.02; flat += int(w.sum()); w.sum() and print(f'  flat UV: {m["name"]} / {mat["name"]}: {int(w.sum())}')
print(f'  triangles turned against their normals {flip}, without area {zero}, without UV area on normal-mapped parts {flat}, normals not unit {badn}')

# --- scene: sky light, sun, ground
def world(sky=(0.55, 0.68, 0.9), k=0.9, sun=3.2, rot=(48, 0, 35)):
    w = bpy.data.worlds.new('sky'); S.world = w; w.use_nodes = True; b = w.node_tree.nodes['Background']; b.inputs[0].default_value = (*sky, 1); b.inputs[1].default_value = k
    L = bpy.data.lights.new('sun', 'SUN'); L.energy = sun; L.angle = 0.02; L.color = (1, 0.93, 0.82); o = bpy.data.objects.new('sun', L); o.rotation_euler = [math.radians(a) for a in rot]; S.collection.objects.link(o)
def colours():  # COLOR_0 times base colour, when the importer has not wired it
    for m in {s.material for o in MESH for s in o.material_slots if s.material}:
        ob = next(o for o in MESH if m.name in o.data.materials); t = m.node_tree
        if not ob.data.color_attributes or any(n.type in ('VERTEX_COLOR', 'ATTRIBUTE') for n in t.nodes): continue
        b = next((n for n in t.nodes if n.type == 'BSDF_PRINCIPLED'), None)
        if not b: continue
        s = b.inputs['Base Color']; x = t.nodes.new('ShaderNodeMix'); x.data_type = 'RGBA'; x.blend_type = 'MULTIPLY'; x.inputs[0].default_value = 1; c = t.nodes.new('ShaderNodeVertexColor'); c.layer_name = ob.data.color_attributes[0].name
        if s.is_linked: t.links.new(s.links[0].from_socket, x.inputs[6])
        else: x.inputs[6].default_value = s.default_value
        t.links.new(c.outputs[0], x.inputs[7]); t.links.new(x.outputs[2], s)
S.render.engine = 'BLENDER_EEVEE'; S.eevee.taa_render_samples = 48; S.view_settings.view_transform = 'AgX'; S.render.image_settings.file_format = 'PNG'
for k, v in (('use_raytracing', True), ('use_shadows', True)):
    if hasattr(S.eevee, k): setattr(S.eevee, k, v)
cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); S.collection.objects.link(cam); S.camera = cam
def look(eye, at, lens=50, size=(600, 900), ortho=None):
    cam.location = V(*eye); cam.rotation_euler = (V(*at) - V(*eye)).to_track_quat('-Z', 'Y').to_euler(); cam.data.lens = lens; cam.data.clip_start = 0.02; cam.data.type = 'ORTHO' if ortho else 'PERSP'; cam.data.ortho_scale = ortho or 1; S.render.resolution_x, S.render.resolution_y = size
def shoot(): p = os.path.join(OUT, '_t.png'); S.render.filepath = p; bpy.ops.render.render(write_still=True); i = bpy.data.images.load(p); w, h = i.size; a = np.array(i.pixels[:], np.float32).reshape(h, w, -1)[..., :3]; bpy.data.images.remove(i); os.remove(p); return a
def sheet(name, rows):
    r = np.concatenate([np.concatenate(x, 1) for x in rows][::-1], 0); h, w = r.shape[:2]; i = bpy.data.images.new(name, w, h); i.pixels = np.concatenate([r, np.ones((h, w, 1), np.float32)], 2).ravel(); i.filepath_raw = os.path.join(OUT, f'{NAME}-{name}.png'); i.file_format = 'PNG'; i.save(); print('  picture', i.filepath_raw)

if ARM:
    keyed = next((o for o in MESH if o.data.shape_keys), None); acts = {a.name.split('_')[0].split('.')[0]: [] for a in bpy.data.actions}
    for a in bpy.data.actions: acts[a.name.split('_')[0].split('.')[0]].append(a)
    clip = {a['name']: a for a in G['animations']}
    def use(name):
        for o in (ARM, keyed.data.shape_keys if keyed else None):
            if not o: continue
            d = o.animation_data or o.animation_data_create(); [d.nla_tracks.remove(t) for t in list(d.nla_tracks)]; d.action = None
            for a in acts.get(name, []):
                sl = next((s for s in a.slots if s.target_id_type == o.id_type), None)
                if sl: d.action = a; d.action_slot = sl
        if keyed: [setattr(k, 'value', 0) for k in keyed.data.shape_keys.key_blocks]
    def at(t): f = t * S.render.fps; S.frame_set(int(f), subframe=f - int(f)); bpy.context.view_layer.update()
    def points():
        d = bpy.context.evaluated_depsgraph_get(); r = []
        for o in MESH: e = o.evaluated_get(d); m = e.to_mesh(); a = np.empty(len(m.vertices) * 3, np.float32); m.vertices.foreach_get('co', a); M = np.array(e.matrix_world); q = a.reshape(-1, 3) @ M[:3, :3].T + M[:3, 3]; r.append(np.stack([q[:, 0], q[:, 2], -q[:, 1]], 1)); e.to_mesh_clear()
        return np.concatenate(r)
    shoe = np.zeros(sum(len(o.data.vertices) for o in MESH), bool); b = 0
    for o in MESH:
        for p in o.data.polygons:
            if o.data.materials[p.material_index].name.startswith('shoes'): shoe[[b + v for v in p.vertices]] = True
        b += len(o.data.vertices)
    dur = {n: G['accessors'][a['samplers'][0]['input']]['max'][0] for n, a in clip.items()}
    print('  bones', len(G['skins'][0]['joints']), '; clips', ', '.join(f'{n} {d:.2f} s' for n, d in dur.items()), '; morph', G['meshes'][0]['extras']['targetNames'])
    J, W = [np.concatenate([acc(p['attributes'][k]) for p in G['meshes'][0]['primitives']]) for k in ('JOINTS_0', 'WEIGHTS_0')]; print(f'  weights: sum off by {abs(W.sum(1) - 1).max():.1e}, most bones per point {(W > 0).sum(1).max()}')
    for n, d in dur.items(): use(n); at(0); a = points(); at(d); print(f'  {n}: loop error {np.linalg.norm(points() - a, axis=1).max():.5f} m, height {a[:, 1].max():.3f} m')
    use('Walk'); v, T, n = clip['Walk']['extras']['speed'], dur['Walk'], 126; fr = [(at(i * T / n), points()[shoe])[1] for i in range(n)]; left = fr[0][:, 0]; use('Idle'); at(0); left = points()[shoe][:, 0] > 0; lows = np.array([[f[left == s][:, 1].min() for s in (True, False)] for f in fr]); slide = []
    for s in (True, False):
        path, p = [], np.zeros(2); order = [(i + (0 if s else n // 2) - n // 6) % n for i in range(n)]
        for i in order:
            a, b = fr[i][left == s], fr[(i + 1) % n][left == s]; c = (a[:, 1] < 0.004) & (b[:, 1] < 0.004)
            if c.sum() < 2: continue
            m = (b - a)[c].mean(0); p = p + [m[0], m[2] + v * T / n]; path.append(p.copy())
        path = np.array(path); slide.append((np.linalg.norm(path - path[0], axis=1).max(), len(path) / n))
    print(f'  Walk at {v} m/s: foot slide over a stance, left {slide[0][0]:.4f} m, right {slide[1][0]:.4f} m (ground contact {slide[0][1]:.0%} of the cycle); lowest foot point {lows.min():.4f} m, highest value of the lower foot {lows.min(1).max():.4f} m')
    for q in ('Idle', 'Wave', 'Talk'):
        use(q); l = []; 
        for i in range(12): at(dur[q] * i / 12); l.append(points()[shoe][:, 1].min())
        print(f'  {q}: lowest foot point {min(l):.4f} .. {max(l):.4f} m')
    if 'numbers' not in SHOTS:
        world(); colours(); bpy.ops.mesh.primitive_plane_add(size=30); g = bpy.data.materials.new('g'); g.use_nodes = True; g.node_tree.nodes['Principled BSDF'].inputs[0].default_value = (0.32, 0.31, 0.29, 1); g.node_tree.nodes['Principled BSDF'].inputs['Roughness'].default_value = 0.9; bpy.context.object.data.materials.append(g)
        for shot, name, eye, phases in (('walk', 'Walk', (4.6, 0.95, 0.35), 8), ('front', 'Walk', (0.35, 1.0, 4.6), 8), ('idle', 'Idle', None, 4), ('wave', 'Wave', (-1.2, 1.2, 4.4), 6), ('talk', 'Talk', (1.6, 1.3, 4.2), 6)):
            if not want(shot): continue
            use(name); c = []
            for i in range(phases): at(dur[name] * i / phases); look(eye or [(0.3, 1.0, 4.6), (3.4, 1.2, 3.1), (4.6, 1.0, 0), (-1.8, 1.3, -4.2)][i], (0, 0.89, 0), 78, (520, 900)); c.append(shoot())
            h = max(1, (phases + 1) // 2 if phases > 4 else phases); sheet(shot, [c[i:i + h] for i in range(0, phases, h)])
        if want('face'):
            use('Idle'); at(0); d = keyed.data.shape_keys; d.animation_data.action = None; H = ARM.pose.bones['head']; c = []; e = points(); ctr = (0, e[:, 1].max() - 0.135, 0.02)
            for k, eye in (('', (0.12, 0.03, 1.15)), ('smile', (0.12, 0.03, 1.15)), ('blink', (0.12, 0.03, 1.15)), ('open', (0.12, 0.03, 1.15)), ('', (0.85, 0.05, 0.8)), ('smile', (0.6, 0.0, 0.95)), ('', (1.15, 0.03, 0.0)), ('', (-0.7, 0.2, -0.95))):
                for b in d.key_blocks[1:]: b.value = 1 if b.name == k else 0
                look([eye[i] + ctr[i] for i in range(3)], ctr, 110, (560, 640)); c.append(shoot())
            sheet('face', [c[:4], c[4:]])
        if want('hand'):
            use('Idle'); at(0); c = []; h = ARM.matrix_world @ ARM.pose.bones['hand.L'].head; h = (h.x, h.z - 0.08, -h.y)
            for eye in ((0.7, 0, 0.1), (0.3, 0.05, 0.65), (-0.1, 0.1, 0.7), (0.4, 0.1, -0.5)): look([h[i] + eye[i] for i in range(3)], h, 90, (480, 480)); c.append(shoot())
            f = (0.12, 0.07, 0.06)
            for eye in ((1.0, 0.25, 0.4), (0.2, 0.3, 1.1)): look([f[i] + eye[i] for i in range(3)], f, 90, (480, 480)); c.append(shoot())
            sheet('hand', [c[:3], c[3:]])
else:
    for o in S.objects:
        if o.type == 'EMPTY': p = o.matrix_world.translation; print(f'  node {o.name} at ({p.x:.2f}, {p.z:.2f}, {-p.y:.2f})')
    world(sun=3.6, rot=(50, 0, 28)); colours()
    VIEWS = {'lantern': [('near', (0.35, 0.0, 0.6), (0, -0.12, 0), 60, (900, 1100))]}.get(NAME, [('wide', (1.5, 5.2, 15.5), (-0.3, 1.6, -2.5), 24, (1600, 1000)), ('eye', (3.0, 1.65, 9.0), (-1.5, 1.9, -5), 26, (1600, 1000)), ('fountain', (3.4, 1.7, 3.2), (0, 0.8, 0), 35, (1600, 1000)), ('tree', (0.2, 1.7, 9.0), (6.2, 3.0, 3.4), 24, (1600, 1000)), ('house', (-1.5, 1.7, -1.5), (-4.6, 2.6, -8), 24, (1600, 1000)), ('roof', (-3.0, 8.0, 2.0), (-4.2, 6.0, -9), 32, (1600, 1000)), ('right', (0.0, 1.7, 1.5), (7.8, 2.0, -3.4), 24, (1600, 1000)), ('top', (0.01, 34, 0), (0, 0, 0), 40, (1200, 1200))])
    for n, e, a, l, s in VIEWS:
        if want(n): look(e, a, l, s); sheet(n, [[shoot()]])
