"""Converts the Sketchfab "F-35 Lightning II" by CloudHubOmniTeam (CC BY 4.0,
https://sketchfab.com/3d-models/f-35-lightning-ii-a0186eeabcbf4a06ba05b68f665287ba, an F-35C,
41k triangles, PBR textures) into the game's source meshes assets-src/blend/f35.blend, which
aircraft.py's `f35c()` builds the F-35C (`aircraft_037`) from:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/f35_source.py -- <dir>/scene.gltf

The source lies nose along +x, left along +y, z up, in its own units. It is scaled to the F-35C's
15.67 m length and turned into the game's frame (metres, x right, y forward, z up), z 0 at the
ground under the wheels, y 0 at the nose tip, pitched a little so the nose and main wheels stand on
the same ground (the source's nose wheels stand lower). Its parts:

- `f35_body`: the airframe and its glass (canopy, the EOTS window). Each airframe face takes the
  colour of its texture at its corners and middle, snapped to a paint role (its material
  `pal_NNN`, NNN the role's colour byte; `f35c()` maps them to paints).
- `f35_gear`: the gear down (legs, wheels, open doors), simplified from the source's 14k
  triangles: each wheel a plain cylinder, every other part its convex hull with near-flat
  facets merged (of its points snapped to a 4 cm grid), the smallest bits dropped.
- `f35_doors`: the gear doors shut (shown with the gear up).

Dropped: the cockpit interior (the game has its own), the wing pylons with their triple rails
and the outboard pylons' fairings and rails left in the airframe's mesh (the game builds its own
pylons at the stations), the landing light and nav light lenses (the game draws its lights). The empty `f35_frame` holds measured values (custom properties).
"""

import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(ROOT, "assets-src", "blend", "f35.blend")

LENGTH_M = 15.67
WELD_M = 0.0005
# Paint roles (colour bytes; aircraft.py `f35c()` maps them to paints).
BODY, WHITE, DARK, BLACK, GLASS, SENSOR = 232, 224, 235, 239, 144, 145
# The gear's simplification: parts smaller than this (metres, longest side) are dropped; hulls'
# facets within this angle of each other are merged; wheels: sides of their cylinders.
GEAR_MIN_M = 0.12
GEAR_FLAT_DEG = 25.0
# A hull is taken of its island's points snapped to a grid this fine (metres): fewer facets.
GEAR_GRID_M = 0.04
WHEEL_SIDES = 14
# The outboard pylons' remains in the airframe's mesh (a fairing and a rail under each wing):
# small islands this far out (|x|), this far aft (-y) and below this height (metres).
OUTBOARD_PYLON = ((4.4, 5.2), (8.4, 11.5), 2.6)
# Source node names (the glTF's) of the parts.
AIRFRAME, CANOPY, SENSOR_GLASS = "f35c_airframe_0", "f35c_canopy_1", "f35c_instrGlass_sensor_4"
GEAR_UP, GEAR_DOWN = "f35c_landingOff_5", "f35c_landingOn_6"


def role(c):
    """Paint role of a texture colour (stored sRGB, 0..1)."""
    r, g, b = (v * 255 for v in c)
    lum = 0.2126 * r + 0.7152 * g + 0.0722 * b
    if lum < 28:
        return BLACK
    if lum < 62:
        return DARK
    if lum > 150:
        return WHITE
    return BODY


def image_array(im):
    a = np.empty(im.size[0] * im.size[1] * 4, np.float32)
    im.pixels.foreach_get(a)
    return a.reshape(im.size[1], im.size[0], 4)


def texture_of(mat):
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    n = bsdf.inputs["Base Color"].links[0].from_node
    while n.type != "TEX_IMAGE":
        n = [link.from_node for i in n.inputs for link in i.links][0]
    return n.image


def sample(img, uvs):
    h, w, _ = img.shape
    pts = list(uvs) + [np.mean(uvs, axis=0)]
    cs = [img[min(h - 1, int((u[1] % 1.0) * h)), min(w - 1, int((u[0] % 1.0) * w)), :3] for u in pts]
    return np.mean(cs, axis=0)


def mesh_of(node):
    """The mesh object under the glTF node `node` (node -> ObjectN -> mesh)."""
    return next(o for o in bpy.data.objects
                if o.type == "MESH" and o.parent and o.parent.parent and o.parent.parent.name == node)


def islands(faces):
    inside, seen, out = set(faces), set(), []
    for f in faces:
        if f in seen:
            continue
        part, stack = [], [f]
        seen.add(f)
        while stack:
            g = stack.pop()
            part.append(g)
            for e in g.edges:
                for h in e.link_faces:
                    if h in inside and h not in seen:
                        seen.add(h)
                        stack.append(h)
        out.append(part)
    return out


def extent(part):
    vs = {v for f in part for v in f.verts}
    lo = Vector([min(v.co[i] for v in vs) for i in range(3)])
    hi = Vector([max(v.co[i] for v in vs) for i in range(3)])
    return lo, hi


def coloured_bmesh(ob, frame, img):
    """`ob`'s faces in the game frame (welded), each with its texture colour's role."""
    me = ob.data
    uv = me.uv_layers.active.data
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.faces.ensure_lookup_table()
    colours = {}
    for p, f in zip(me.polygons, bm.faces):
        colours[f] = sample(img, [tuple(uv[i].uv) for i in p.loop_indices])
    for v in bm.verts:
        v.co = frame(ob.matrix_world @ v.co)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD_M)
    bm.normal_update()
    return bm, {f: role(colours[f]) for f in bm.faces}


def is_wheel(lo, hi, n):
    size = hi - lo
    # Round seen from the side (x, along the span in the game frame, the axle).
    return n >= 200 and abs(size.y - size.z) < 0.1 * size.z and size.x < 0.45 * size.z


def wheel(lo, hi):
    """A plain cylinder in place of a wheel island: [(points, role)]."""
    c = (lo + hi) / 2
    r = (hi.z - lo.z) / 2
    half = (hi.x - lo.x) / 2
    ring = [(math.cos(2 * math.pi * k / WHEEL_SIDES), math.sin(2 * math.pi * k / WHEEL_SIDES)) for k in range(WHEEL_SIDES)]
    left = [c + Vector((-half, a * r, b * r)) for a, b in ring]
    right = [c + Vector((half, a * r, b * r)) for a, b in ring]
    hub_l = [c + Vector((-half - 0.005, a * r * 0.55, b * r * 0.55)) for a, b in ring]
    hub_r = [c + Vector((half + 0.005, a * r * 0.55, b * r * 0.55)) for a, b in ring]
    faces = [([left[k], left[(k + 1) % WHEEL_SIDES], right[(k + 1) % WHEEL_SIDES], right[k]], BLACK)
             for k in range(WHEEL_SIDES)]
    faces += [(left, BLACK), (right, BLACK), (hub_l, WHITE), (hub_r, WHITE)]
    # Every face turned away from the wheel's middle.
    out = []
    for pts, rl in faces:
        n = (pts[1] - pts[0]).cross(pts[2] - pts[0])
        mid = sum(pts, Vector()) / len(pts)
        out.append((pts if n.dot(mid - c) >= 0 else pts[::-1], rl))
    return out


def hull(part, roles):
    """The convex hull of an island, its near-flat facets merged: [(points, role)] in the
    island's commonest role (by area)."""
    pts = {tuple(round(c / GEAR_GRID_M) * GEAR_GRID_M for c in v.co) for f in part for v in f.verts}
    pts = [Vector(p) for p in pts]
    counts = {}
    for f in part:
        counts[roles[f]] = counts.get(roles[f], 0) + f.calc_area()
    rl = max(counts, key=counts.get)
    bm = bmesh.new()
    for p in pts:
        bm.verts.new(p)
    bmesh.ops.convex_hull(bm, input=bm.verts[:])
    for v in [v for v in bm.verts if not v.link_faces]:
        bm.verts.remove(v)
    bmesh.ops.dissolve_limit(bm, angle_limit=math.radians(GEAR_FLAT_DEG), verts=bm.verts[:], edges=bm.edges[:])
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bm.normal_update()
    c = sum((v.co for v in bm.verts), Vector()) / max(1, len(bm.verts))
    out = []
    for f in bm.faces:
        q = [v.co.copy() for v in f.verts]
        out.append((q if f.normal.dot(f.calc_center_median() - c) >= 0 else q[::-1], rl))
    bm.free()
    return out


def new_object(name, faces):
    """An object of [(points, role)] with materials pal_NNN by role."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    slots = {}
    for pts, r in faces:
        try:
            f = bm.faces.new([bm.verts.new(p) for p in pts])
        except ValueError:
            continue
        if r not in slots:
            slots[r] = len(slots)
            me.materials.append(bpy.data.materials.get("pal_%03d" % r) or bpy.data.materials.new("pal_%03d" % r))
        f.material_index = slots[r]
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def faces_of(bm, roles, fixed=None):
    return [([v.co.copy() for v in f.verts], fixed if fixed is not None else roles[f]) for f in bm.faces]


def main():
    src = sys.argv[sys.argv.index("--") + 1]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=src)
    air = mesh_of(AIRFRAME)
    img = image_array(texture_of(air.data.materials[0]))
    world = [air.matrix_world @ v.co for v in air.data.vertices]
    nose = max(world, key=lambda p: p.x)
    scale = LENGTH_M / (nose.x - min(p.x for p in world))

    def base(p):
        # Source (x forward, y left, z up) -> game (x right, y forward, z up), metres, the nose tip
        # at y 0 z 0 (turned 90 degrees about z: no mirror, the winding holds).
        return Vector((-p.y, p.x - nose.x, p.z - nose.z)) * scale

    # The wheels' ground points: pitch about the main wheels so the nose wheels stand on the
    # same ground.
    down = mesh_of(GEAR_DOWN)
    bm = bmesh.new()
    bm.from_mesh(down.data)
    for v in bm.verts:
        v.co = base(down.matrix_world @ v.co)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD_M)
    wheels = [extent(part) for part in islands(list(bm.faces))
              if is_wheel(*extent(part), sum(len(f.verts) - 2 for f in part))]
    bm.free()
    mains = [w for w in wheels if w[0].y < -6.0]
    noses = [w for w in wheels if w[0].y >= -6.0]
    main_y = sum((lo.y + hi.y) / 2 for lo, hi in mains) / len(mains)
    main_z = min(lo.z for lo, _ in mains)
    nose_y = sum((lo.y + hi.y) / 2 for lo, hi in noses) / len(noses)
    nose_z = min(lo.z for lo, _ in noses)
    # Turning about x by `pitch` lifts points ahead of the pivot (y greater) by y * sin.
    pitch = math.atan2(main_z - nose_z, nose_y - main_y)
    print("wheels:", len(mains), "main,", len(noses), "nose; pitch deg", round(math.degrees(pitch), 3))
    turn = Matrix.Rotation(pitch, 3, "X")
    pivot = Vector((0.0, main_y, main_z))

    def frame(p):
        q = turn @ (base(p) - pivot) + pivot
        return Vector((q.x, q.y, q.z - main_z))

    # The airframe and its glass.
    bm, roles = coloured_bmesh(air, frame, img)
    (x0, x1), (s0, s1), top = OUTBOARD_PYLON
    pylon = {f for part in islands(list(bm.faces)) if len(part) < 300
             for lo, hi in [extent(part)]
             if x0 < abs(lo.x + hi.x) / 2 < x1 and s0 < -hi.y and -lo.y < s1 and hi.z < top
             for f in part}
    body = [fc for f, fc in zip(bm.faces, faces_of(bm, roles)) if f not in pylon]
    print("outboard pylons:", len(pylon), "faces dropped")
    print("airframe", len(body), "faces; roles", {r: sum(1 for x in roles.values() if x == r) for r in sorted(set(roles.values()))})
    bm.free()
    for node, rl in ((CANOPY, GLASS), (SENSOR_GLASS, SENSOR)):
        ob = mesh_of(node)
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        for v in bm.verts:
            v.co = frame(ob.matrix_world @ v.co)
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD_M)
        body += faces_of(bm, None, rl)
        print(node, len(bm.faces), "faces")
        bm.free()
    new_object("f35_body", body)

    # The gear down, simplified; the doors shut as they are.
    bm, roles = coloured_bmesh(down, frame, img)
    gear, dropped, kept = [], 0, 0
    src_tris = sum(len(f.verts) - 2 for f in bm.faces)
    for part in islands(list(bm.faces)):
        lo, hi = extent(part)
        if is_wheel(lo, hi, sum(len(f.verts) - 2 for f in part)):
            gear += wheel(lo, hi)
        elif max(hi - lo) < GEAR_MIN_M:
            dropped += 1
        else:
            gear += hull(part, roles)
            kept += 1
    bm.free()
    print("gear:", src_tris, "source triangles ->", sum(len(p) - 2 for p, _ in gear), "; hulls", kept, "dropped", dropped)
    new_object("f35_gear", gear)
    bm, roles = coloured_bmesh(mesh_of(GEAR_UP), frame, img)
    new_object("f35_doors", faces_of(bm, roles))
    print("doors", len(bm.faces), "faces")
    bm.free()

    fr = bpy.data.objects.new("f35_frame", None)
    bpy.context.scene.collection.objects.link(fr)
    fr["pitch_deg"] = math.degrees(pitch)
    fr["scale"] = scale
    for o in list(bpy.data.objects):
        if not o.name.startswith("f35_"):
            bpy.data.objects.remove(o)
    for me in list(bpy.data.meshes):
        if me.users == 0:
            bpy.data.meshes.remove(me)
    for im in list(bpy.data.images):
        bpy.data.images.remove(im)
    bpy.ops.wm.save_as_mainfile(filepath=OUT)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
