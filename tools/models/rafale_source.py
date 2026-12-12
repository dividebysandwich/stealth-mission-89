"""Converts two Sketchfab Rafale models into the game's source meshes assets-src/blend/rafale.blend,
which aircraft.py's `rafale()` builds the Rafale (`aircraft_200`, in aircraft_blue.blend) from:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/rafale_source.py -- \\
        <dir>/rafale_lowpoly.glb <dir>/scene.gltf

- The exterior: "Rafale" low poly by Waroxed (https://sketchfab.com/Waroxed), 1,672 triangles at
  its true size (15.3 m), one textured mesh of loose panels, a two-seat Rafale B with its stores
  hung (the first argument, the glb inside its zip's source/rafale_lowpoly_gltf.zip).
- The canopy, the gear and (`cockpit`) the cockpit: "Rafale Fighter Jet" by ALI1388 (CC BY 4.0,
  https://sketchfab.com/3d-models/rafale-fighter-jet-f012d19259b44bca82dda214aee7a53f), a
  single-seat Rafale C of a million triangles (the second argument, its scene.gltf).

The high-poly model is brought onto the low-poly one: scaled to the same length (`HIGH_M`
metres per unit), its nose on the low-poly nose and its fin tip at the same height. The game
frame: metres, x right, y forward, z up, the nose tip at y 0, z 0 the low-poly model's own zero
(the fuselage's middle; the wheels touch the ground `LIFT` m below it, measured off the
high-poly wheels).

Objects written:
- `rafale_body`: the low-poly airframe without its stores and pylons (`store_island`; the game
  hangs its own), each face in a paint role from its texture colour (material `pal_NNN`, NNN the
  role's colour byte; `rafale()` maps them to paints), the nozzles' exits glowing. The two-seat
  canopy's hump is pulled in under the high-poly canopy and the spine behind it (`pull_in`) and
  painted as the airframe: it reads as the single-seat Rafale C.
- `rafale_glass`, `rafale_canopy_frame`: the high-poly canopy's glass and its frame, the
  windscreen's and the canopy's arches and sills and the fairing behind (decimated), over it.
- `rafale_gear`: the high-poly gear down, simplified like the F-35C's (each wheel a cylinder,
  every other part its convex hull, the wheel wells left out).
- `rafale_mica_ir`, `rafale_mica_em`, `rafale_hammer`, `rafale_tank`: the stores (stores.py hangs
  them): the high-poly MICA IR (the MICA EM the same with its radome nose), one AASM Hammer off
  its triple rack and the wing tank, decimated, each in the store frame (metres, nose along +y,
  z up, the origin on the top of the body halfway along: its lugs).
- `rafale_frame`: an empty holding measured values (custom properties).

The cockpit is a step of its own, writing assets-src/blend/rafale_cockpit.blend (which
tools/models/build_cockpit_rafale.py builds the game's cockpit from; see `cockpit`):

    blender -b --factory-startup --python-exit-code 1 --python tools/models/rafale_source.py -- \
        --cockpit <dir>/scene.gltf
"""

import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(ROOT, "assets-src", "blend", "rafale.blend")

# Paint roles (colour bytes; aircraft.py `rafale()` maps them to paints).
BODY, LIGHT, DARK, BLACK, GLASS, FLAME = 232, 226, 235, 239, 144, 13
# The low-poly nose tip (y, imported frame) and fin tip (z); the high-poly's (x, z).
LOW_NOSE_Y, LOW_FIN_Z = -7.6619, 3.1990
HIGH_NOSE_X, HIGH_FIN_Z = -100.0, 42.22
# The high-poly model's length over the low-poly's (nose to the fin's trailing edge tip).
HIGH_M = 15.3433 / 198.16
WELD_M = 0.0005
# Stores and pylons: islands wholly under the wing's underside (z below this, imported frame),
# outboard of the fuselage and less than this wide.
STORE_TOP_Z, STORE_X, STORE_W = -0.25, 1.4, 1.2
# Faces turned outwards (`outward`): rays over each side, how many more must leave from the
# back for it to turn, and how many from each side make it a sheet drawn from both.
RAYS, SEEN_MARGIN, SEEN_BOTH = 64, 2, 12
# The canopy hump of the low-poly model, pulled in this far under the high-poly canopy and
# spine (m), between these y (game frame, m aft of the nose: from the windscreen's foot to where
# the two-seater's hump has run into the spine) and above this height.
PULL_INSET = 0.03
PULL_S = (2.20, 8.30)
PULL_Z = 0.45
# ... and no further round from straight up than this (sine of the elevation over the axis).
PULL_UP = 0.5
# The high-poly objects: the canopy's glass, its frame and the fairing behind it, the fuselage's
# skin (for the spine), the gear's legs and wheels.
HIGH_GLASS, HIGH_FRAME, HIGH_SKIN = "Object_6", "Object_25", ("Object_21", "Object_2")
HIGH_NOSE_GEAR = ("Object_3", "Object_47", "Object_48", "Object_50")
HIGH_MAIN_GEAR = ("Object_33", "Object_34", "Object_35", "Object_36", "Object_37", "Object_39", "Object_40",
                  "Object_41", "Object_43")
# The canopy's glass and frame: their faces above this height (m).
CANOPY_Z = 0.40
# The windscreen's foot: the low-poly nose top lies lower than the high-poly one's where the
# windscreen starts, so the glass's edge (and the frame) is lowered onto it there (`seat_on`):
# measured over the glass's edge in bins this long (m) ahead of SEAT_S, then sunk SEAT_SINK
# into the skin.
SEAT_BIN, SEAT_S, SEAT_SINK = 0.1, 3.4, 0.01
# Triangles left of the canopy's glass and its frame.
GLASS_TRIS, FRAME_TRIS = 400, 1600
# The gear's simplification (as the F-35C's): parts smaller than this (m) dropped, hull facets
# within this angle merged, points snapped to this grid; wheels' sides.
GEAR_MIN_M = 0.2
GEAR_FLAT_DEG = 35.0
GEAR_GRID_M = 0.05
WHEEL_SIDES = 14
# A round island at least this tall (m) is a wheel (its tyre, rim or hub: one cylinder each
# wheel, the widest).
WHEEL_MIN_M = 0.3
# The stores: (object, source objects, the middle (y, high-poly frame) of the round taken, or None
# for all of it, triangles left, without what stands above its body: the tank's pylon). Islands of the source smaller than STORE_MIN (units) are left out.
STORES = [("rafale_mica_ir", ("Object_11",), None, 900, False), ("rafale_hammer", ("Object_13",), -35.2, 500, False),
          ("rafale_tank", ("Object_8",), None, 360, True)]
STORE_MIN = 1.5
# The MICA EM's radome: the nose's share of the MICA's length painted light.
RADOME_SHARE = 0.10
# A gear island this flat and this wide is a wheel well's wall or a door: left out (m).
WELL_FLAT, WELL_M = 0.06, 0.5


def role(c):
    """Paint role of a texture colour (stored sRGB, 0..1)."""
    r, g, b = (v * 255 for v in c)
    lum = 0.2126 * r + 0.7152 * g + 0.0722 * b
    if lum < 25:
        return BLACK
    if lum < 50:
        return DARK
    if lum > 125:
        return LIGHT
    return BODY


def image_array(im):
    a = np.empty(im.size[0] * im.size[1] * 4, np.float32)
    im.pixels.foreach_get(a)
    return a.reshape(im.size[1], im.size[0], 4)


def texture_of(mat):
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    links = bsdf.inputs["Base Color"].links
    if not links:
        return None
    n = links[0].from_node
    while n.type != "TEX_IMAGE":
        n = [link.from_node for i in n.inputs for link in i.links][0]
    return n.image


def sample(img, uvs):
    h, w, _ = img.shape
    pts = list(uvs) + [np.mean(uvs, axis=0)]
    cs = [img[min(h - 1, int((u[1] % 1.0) * h)), min(w - 1, int((u[0] % 1.0) * w)), :3] for u in pts]
    return np.mean(cs, axis=0)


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


def low_to_game(p):
    """The low-poly model's imported frame (nose towards -y, its right towards -x) -> the game's:
    turned half round about z (no mirror), the nose tip at y 0."""
    return Vector((-p.x, -p.y + LOW_NOSE_Y, p.z))


# The high-poly model's imported frame (nose towards -x, its right towards +y) -> the low-poly's
# imported frame -> the game's.
HIGH_TO_LOW = (Matrix.Translation((0.0, LOW_NOSE_Y - HIGH_NOSE_X * HIGH_M, LOW_FIN_Z - HIGH_FIN_Z * HIGH_M))
               @ Matrix.Rotation(math.pi / 2, 4, "Z") @ Matrix.Scale(HIGH_M, 4))


def high_to_game(p):
    return low_to_game(HIGH_TO_LOW @ p)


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


def object_bmesh(ob, frame):
    """`ob`'s faces in the game frame, welded."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    for v in bm.verts:
        v.co = frame(ob.matrix_world @ v.co)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD_M)
    bm.normal_update()
    return bm


def mesh_role(ob, bm):
    """Each face of `ob` (as `bm`, the same faces in order) in its texture colour's role."""
    me = ob.data
    img = texture_of(me.materials[0]) if me.materials else None
    if img is None or not me.uv_layers:
        return {f: BODY for f in bm.faces}
    img = image_array(img)
    uv = me.uv_layers.active.data
    bm.faces.ensure_lookup_table()
    return {f: role(sample(img, [tuple(uv[i].uv) for i in p.loop_indices])) for p, f in zip(me.polygons, bm.faces)}


def decimated(ob, tris):
    """A copy of `ob`'s mesh collapsed to about `tris` triangles (its world transform applied)."""
    me = ob.data.copy()
    me.transform(ob.matrix_world)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.02)
    bm.to_mesh(me)
    bm.free()
    tmp = bpy.data.objects.new(ob.name + "_tmp", me)
    bpy.context.scene.collection.objects.link(tmp)
    now = sum(len(p.vertices) - 2 for p in me.polygons)
    mod = tmp.modifiers.new("dec", "DECIMATE")
    mod.ratio = min(1.0, tris / max(1, now))
    mod.use_collapse_triangulate = True
    dg = bpy.context.evaluated_depsgraph_get()
    out = bpy.data.meshes.new_from_object(tmp.evaluated_get(dg))
    bpy.data.objects.remove(tmp)
    bpy.data.meshes.remove(me)
    return out


def store_island(part):
    lo, hi = extent(part)
    return hi.z < STORE_TOP_Z and abs(lo.x + hi.x) / 2 > STORE_X and hi.x - lo.x < STORE_W


def pull_in(bm, shells):
    """Pulls the low-poly canopy hump's points in under the high-poly canopy and spine
    (`shells`, a BVH in the game frame): along the line from the cabin's axis (x 0, at `PULL_Z`)
    out through the point, the point goes `PULL_INSET` inside the first shell it meets."""
    moved = 0
    for v in bm.verts:
        s = -v.co.y
        if not (PULL_S[0] < s < PULL_S[1]) or v.co.z < PULL_Z:
            continue
        axis = Vector((0.0, v.co.y, PULL_Z))
        d = v.co - axis
        # Only up and out over the cabin (not the fuselage's sides below the sills).
        if d.length < 1e-6 or d.z < PULL_UP * d.length:
            continue
        hit = shells.ray_cast(axis, d.normalized())
        if hit[0] is None:
            continue
        reach = (hit[0] - axis).length - PULL_INSET
        if d.length > reach:
            v.co = axis + d.normalized() * reach
            moved += 1
    return moved


def is_wheel(lo, hi, n):
    size = hi - lo
    # Round seen from the side (its axle along x).
    return (n >= 150 and size.z > WHEEL_MIN_M and abs(size.y - size.z) < 0.12 * size.z
            and size.x < 0.6 * size.z)


def wheel(lo, hi):
    """A plain cylinder in place of a wheel island: [(points, role)]."""
    c = (lo + hi) / 2
    r = (hi.z - lo.z) / 2
    half = (hi.x - lo.x) / 2
    ring = [(math.cos(2 * math.pi * k / WHEEL_SIDES), math.sin(2 * math.pi * k / WHEEL_SIDES))
            for k in range(WHEEL_SIDES)]
    left = [c + Vector((-half, a * r, b * r)) for a, b in ring]
    right = [c + Vector((half, a * r, b * r)) for a, b in ring]
    hub_l = [c + Vector((-half - 0.005, a * r * 0.55, b * r * 0.55)) for a, b in ring]
    hub_r = [c + Vector((half + 0.005, a * r * 0.55, b * r * 0.55)) for a, b in ring]
    faces = [([left[k], left[(k + 1) % WHEEL_SIDES], right[(k + 1) % WHEEL_SIDES], right[k]], BLACK)
             for k in range(WHEEL_SIDES)]
    faces += [(left, BLACK), (right, BLACK), (hub_l, LIGHT), (hub_r, LIGHT)]
    out = []
    for pts, rl in faces:
        n = (pts[1] - pts[0]).cross(pts[2] - pts[0])
        mid = sum(pts, Vector()) / len(pts)
        out.append((pts if n.dot(mid - c) >= 0 else pts[::-1], rl))
    return out


def hull(part, roles):
    """The convex hull of an island, its near-flat facets merged, in its commonest role."""
    pts = {tuple(round(c / GEAR_GRID_M) * GEAR_GRID_M for c in v.co) for f in part for v in f.verts}
    counts = {}
    for f in part:
        counts[roles[f]] = counts.get(roles[f], 0) + f.calc_area()
    rl = max(counts, key=counts.get)
    bm = bmesh.new()
    for p in pts:
        bm.verts.new(Vector(p))
    if len(bm.verts) < 4:
        bm.free()
        return []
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


def high_object(name):
    return bpy.data.objects[name]


def seat_profile(bm, tree):
    """How far the glass's foot (`bm`'s lowest point at each station) stands above the low-poly
    airframe (`tree`) ahead of SEAT_S: [(s, gap)] by SEAT_BIN (none under 0)."""
    low = {}
    for v in bm.verts:
        s = -v.co.y
        if v.co.z < CANOPY_Z or s > SEAT_S:
            continue
        k = round(s / SEAT_BIN)
        if k not in low or v.co.z < low[k].z:
            low[k] = v.co.copy()
    out = []
    for k, p in sorted(low.items()):
        hit = tree.ray_cast(Vector((p.x, p.y, 10.0)), Vector((0, 0, -1)))
        if hit[0] is not None:
            out.append((k * SEAT_BIN, max(0.0, p.z - hit[0].z)))
    return out


def seat_on(bm, profile):
    """Lowers `bm`'s points by the gap of `seat_profile` at their station (interpolated, none
    past its ends) and SEAT_SINK more where there is one: the windscreen's foot on the skin."""
    if not profile:
        return 0
    moved = 0
    for v in bm.verts:
        s = -v.co.y
        if s < profile[0][0] - SEAT_BIN or s > profile[-1][0] + SEAT_BIN:
            continue
        pts = [(profile[0][0] - SEAT_BIN, profile[0][1])] + profile + [(profile[-1][0] + SEAT_BIN, 0.0)]
        drop = next(g0 + (g1 - g0) * (s - s0) / (s1 - s0) for (s0, g0), (s1, g1) in zip(pts, pts[1:])
                    if s0 <= s <= s1)
        if drop > 0.0:
            v.co.z -= drop + SEAT_SINK
            moved += 1
    return moved


def faces_object(name, faces):
    """A temporary mesh object of [points] (no materials)."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    for pts in faces:
        try:
            bm.faces.new([bm.verts.new(p) for p in pts])
        except ValueError:
            continue
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def store(name, sources, middle, tris, below_body):
    """A store's faces [(points, role)] in the store frame: the source islands (of the round
    whose middle is at `middle`; `below_body`: none standing above its largest island's top),
    decimated, coloured by the source's texture."""
    pts_faces, src_faces = [], []
    for src_name in sources:
        ob = high_object(src_name)
        bm = object_bmesh(ob, lambda p: p)
        roles = mesh_role(ob, bm)
        parts = islands(list(bm.faces))
        body_top = max(extent(p)[1].z for p in parts if len(p) == max(len(q) for q in parts if
                                                                    max(extent(q)[1] - extent(q)[0]) > 10))
        for part in parts:
            lo, hi = extent(part)
            if max(hi - lo) < STORE_MIN:
                continue
            if middle is not None and abs((lo.y + hi.y) / 2 - middle) > 2.5:
                continue
            if below_body and hi.z > body_top + 0.05:
                continue
            for f in part:
                pts_faces.append([v.co.copy() for v in f.verts])
                src_faces.append((f.calc_center_median(), roles[f]))
        bm.free()
    tmp = faces_object(name + "_src", pts_faces)
    me = decimated(tmp, tris)
    bpy.data.objects.remove(tmp)
    out = []
    bm = bmesh.new()
    bm.from_mesh(me)
    for f in bm.faces:
        c = f.calc_center_median()
        rl = min(src_faces, key=lambda s: (s[0] - c).length_squared)[1]
        out.append(([high_to_game(v.co) - high_to_game(Vector()) for v in f.verts], rl))
    bm.free()
    bpy.data.meshes.remove(me)
    return in_store_frame(out)


def in_store_frame(faces):
    """A store's faces turned so its body's axis (the points' principal axis: the fins are
    symmetric about it) runs along y, its nose +y as before, then moved so its lugs are the
    origin: the top of the body (the axis plus the body's radius, the commonest distance from
    the axis along its middle) halfway along."""
    pts = np.array([[p.x, p.y, p.z] for ps, _ in faces for p in ps])
    centre = pts.mean(axis=0)
    _, _, vt = np.linalg.svd(pts - centre)
    axis = Vector(vt[0])
    if axis.y < 0:
        axis = -axis
    turn = axis.rotation_difference(Vector((0, 1, 0))).to_matrix()
    c = Vector(centre)
    moved = [([turn @ (p - c) for p in ps], rl) for ps, rl in faces]
    ys = [p.y for ps, _ in moved for p in ps]
    mid_y = (min(ys) + max(ys)) / 2
    length = max(ys) - min(ys)
    radial = sorted((Vector((p.x, 0, p.z))).length for ps, _ in moved for p in ps
                    if abs(p.y - mid_y) < 0.2 * length)
    radius = radial[len(radial) // 3]
    shift = Vector((0.0, mid_y, radius))
    return [([p - shift for p in ps], rl) for ps, rl in moved]


def exterior(low_path):
    """The low-poly airframe (game frame), its stores dropped: (bmesh, roles)."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=low_path)
    ob = next(o for o in set(bpy.data.objects) - before if o.type == "MESH")
    ob.name = "low_airframe"
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    roles = mesh_role(ob, bm)
    for v in bm.verts:
        v.co = low_to_game(ob.matrix_world @ v.co)
    stores = [f for part in islands(list(bm.faces)) if store_island([*part]) for f in part]
    print("stores and pylons:", len(stores), "faces dropped")
    bmesh.ops.delete(bm, geom=stores, context="FACES")
    roles = {f: r for f, r in roles.items() if f.is_valid}
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD_M)
    roles = {f: r for f, r in roles.items() if f.is_valid}
    for f in bm.faces:
        roles.setdefault(f, BODY)
    bm.normal_update()
    return bm, roles


def directions(n):
    """`n` directions spread evenly over the sphere (a Fibonacci lattice)."""
    out = []
    for k in range(n):
        z = 1.0 - (2 * k + 1) / n
        r = math.sqrt(max(0.0, 1.0 - z * z))
        a = k * math.pi * (3.0 - math.sqrt(5.0))
        out.append(Vector((r * math.cos(a), r * math.sin(a), z)))
    return out


def outward(bm):
    """Turns every face to the side that sees out (the source's faces are drawn from both
    sides, their windings mixed): of `RAYS` directions over each side, the side more of them
    leave the airframe from. A face seen out of both sides alike (a single sheet: the fins'
    and the wings' thin edges) is returned to be drawn from both."""
    bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
    bm.normal_update()
    tree = BVHTree.FromBMesh(bm)
    dirs = directions(RAYS)
    flipped, both = 0, []
    for f in bm.faces:
        n, c = f.normal.copy(), f.calc_center_median()
        seen = []
        for side in (1.0, -1.0):
            p = c + n * side * 0.002
            seen.append(sum(1 for d in dirs if d.dot(n) * side > 0.05 and tree.ray_cast(p, d, 80.0)[0] is None))
        if seen[1] > seen[0] + SEEN_MARGIN:
            f.normal_flip()
            flipped += 1
        elif min(seen) > SEEN_BOTH:
            both.append(f)
    bm.normal_update()
    print("faces turned out:", flipped, "; seen from both sides:", len(both))
    return set(both)


def nozzle_exits(bm, roles):
    """The nozzles' exit discs (flat faces facing aft at the tail) glow."""
    tail = min(v.co.y for v in bm.verts if abs(v.co.z) < 0.6 and 0.2 < abs(v.co.x) < 1.3)
    n = 0
    for f in bm.faces:
        c = f.calc_center_median()
        if f.normal.y < -0.95 and abs(c.y - tail) < 0.05 and 0.2 < abs(c.x) < 1.3 and abs(c.z) < 0.5:
            roles[f] = FLAME
            n += 1
    print("nozzle exit faces:", n, "at y", round(tail, 3))
    return tail

# --- the cockpit (`-- --cockpit <scene.gltf>`: assets-src/blend/rafale_cockpit.blend)
COCKPIT_OUT = os.path.join(ROOT, "assets-src", "blend", "rafale_cockpit.blend")
# The pilot's eye (game frame: s aft of the nose, z), a head's length in front of the model's
# head rest (`AircraftSpec::eye` of src/aircraft.rs's RAFALE is the same point).
COCKPIT_EYE = Vector((0.0, -4.04, 0.88))
# The high-poly model's cockpit: the panel, its displays' bezels, the consoles and their
# switches, the throttle and the side stick (Set_4), the canopy's inner frame with its mirrors'
# housings, the tub, the coaming and the deck behind the seat (Set_6), the mirrors' glass. Not
# its seat (Object_4, Object_5: the game stands its own) nor its gear handle (Object_59: the
# game's is a control), nor the nose gear's bay under the floor (Object_26).
COCKPIT_SOURCES = ("Object_53", "Object_54", "Object_55", "Object_56", "Object_57", "Object_58", "Object_60",
                   "Object_61", "Object_62", "Object_63", "Object_7")
# The side stick and the throttle are objects of their own.
STICK_SOURCE, THROTTLE_SOURCE = "Object_56", "Object_58"
# The canopy's inner frame (its arch's section is kept finer).
ARCH_SOURCE = "Object_60"
# The HUD's combiner glass: the glass object's island in this box (m about the eye).
HUD_BOX = (Vector((-0.15, 0.50, -0.25)), Vector((0.15, 0.80, 0.15)))
# A thin rail along the canopy's crown over the pilot's head (and its mounts) is left out: the
# loose parts over the eye no wider than this and their middle this near the centre line (m).
CROWN_W, CROWN_X, CROWN_Z = 0.03, 0.02, 0.10
# What is this far under the eye or lower (the mirrors' object has the lights' lenses under the
# fuselage) is left out.
COCKPIT_FLOOR = -1.0
# The game's cockpit materials, by the colour the source's picture paints a face (`cockpit_role`).
COCKPIT_ROLES = ["black", "dark", "frame", "panel_grey", "metal", "yellow", "red"]
# Where a face's colour is taken: its corners' weights.
COCKPIT_SAMPLES = [(1 / 3, 1 / 3, 1 / 3), (0.6, 0.2, 0.2), (0.2, 0.6, 0.2), (0.2, 0.2, 0.6)]
# Simplification: loose parts smaller than DUST_M across go (screws, rivets); those smaller than
# HULL_M with more than HULL_TRIS triangles become their convex hulls (switches, knobs, the
# little lamps), facets within HULL_FLAT_DEG merged; then the faces within FLAT_DEG of their
# neighbours (and of one material) are merged and the whole collapsed to its budget: the arch,
# the rest of the shell, the stick and the throttle; the HUD's glass is one flat plate.
DUST_M, HULL_M, HULL_TRIS, HULL_FLAT_DEG = 0.006, 0.035, 24, 20.0
FLAT_DEG = 1.0
ARCH_TRIS, SHELL_TRIS, STICK_TRIS, THROTTLE_TRIS = 3500, 17000, 1400, 1400
# Smooth shading but for edges sharper than this.
SHARP_DEG = 35.0


def cockpit_role(c):
    """The game's cockpit material (`COCKPIT_ROLES` index) for a colour (sRGB) of the source's
    picture."""
    r, g, b = c
    lum = 0.2126 * r + 0.7152 * g + 0.0722 * b
    if r > 0.35 and g > 0.28 and b < 0.6 * min(r, g):
        return 5
    if r > 0.25 and r > 1.8 * g and r > 1.8 * b:
        return 6
    if lum < 0.06:
        return 0
    if lum < 0.20:
        return 1
    if lum < 0.32:
        return 2
    if lum < 0.50:
        return 3
    return 4


def eye_frame(p):
    return high_to_game(p) - COCKPIT_EYE


def cockpit_bmesh(ob):
    """`ob`'s faces about the eye, welded, each with its material (`role` layer)."""
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    layer = bm.faces.layers.int.new("role")
    me = ob.data
    img = texture_of(me.materials[0]) if me.materials else None
    if img is not None and me.uv_layers:
        img = image_array(img)
        h, w, _ = img.shape
        uv = bm.loops.layers.uv.active
        for f in bm.faces:
            uvs = [l[uv].uv for l in f.loops][:3]
            cs = []
            for ws in COCKPIT_SAMPLES:
                u = sum(k * p.x for k, p in zip(ws, uvs))
                v = sum(k * p.y for k, p in zip(ws, uvs))
                cs.append(img[min(h - 1, int((v % 1.0) * h)), min(w - 1, int((u % 1.0) * w)), :3])
            f[layer] = cockpit_role(np.median(cs, axis=0))
    else:
        for f in bm.faces:
            f[layer] = 1
    for v in bm.verts:
        v.co = eye_frame(ob.matrix_world @ v.co)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD_M)
    bm.normal_update()
    return bm


def part_hull(part, layer):
    """A loose part's convex hull (its facets within HULL_FLAT_DEG merged), in its material with
    the most area: [(points, role)]."""
    area = {}
    for f in part:
        area[f[layer]] = area.get(f[layer], 0.0) + f.calc_area()
    rl = max(area, key=area.get)
    bm = bmesh.new()
    for v in {v for f in part for v in f.verts}:
        bm.verts.new(v.co)
    if len(bm.verts) < 4:
        bm.free()
        return []
    try:
        bmesh.ops.convex_hull(bm, input=bm.verts[:])
    except RuntimeError:
        bm.free()
        return []
    for v in [v for v in bm.verts if not v.link_faces]:
        bm.verts.remove(v)
    bmesh.ops.dissolve_limit(bm, angle_limit=math.radians(HULL_FLAT_DEG), verts=bm.verts[:], edges=bm.edges[:])
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bm.normal_update()
    c = sum((v.co for v in bm.verts), Vector()) / max(1, len(bm.verts))
    out = []
    for f in bm.faces:
        q = [v.co.copy() for v in f.verts]
        out.append((q if f.normal.dot(f.calc_center_median() - c) >= 0 else q[::-1], rl))
    bm.free()
    return out


def role_mesh(name, faces):
    """A mesh of [(points, role)] in the cockpit materials (slots in `COCKPIT_ROLES` order)."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    for pts, rl in faces:
        try:
            f = bm.faces.new([bm.verts.new(p) for p in pts])
        except ValueError:
            continue
        f.material_index = rl
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bm.to_mesh(me)
    bm.free()
    for n in COCKPIT_ROLES:
        me.materials.append(bpy.data.materials.get(n) or bpy.data.materials.new(n))
    return me


def simplified(me, tris, flat=True):
    """`me` with its near-flat faces of one material merged, then collapsed to about `tris`
    triangles (a new mesh)."""
    tmp = bpy.data.objects.new("tmp", me)
    bpy.context.scene.collection.objects.link(tmp)
    if flat:
        m = tmp.modifiers.new("flat", "DECIMATE")
        m.decimate_type = "DISSOLVE"
        m.angle_limit = math.radians(FLAT_DEG)
        m.delimit = {"MATERIAL"}
    t = tmp.modifiers.new("tri", "TRIANGULATE")
    dg = bpy.context.evaluated_depsgraph_get()
    mid = bpy.data.meshes.new_from_object(tmp.evaluated_get(dg))
    now = len(mid.polygons)
    tmp.modifiers.clear()
    tmp.data = mid
    if now > tris:
        m = tmp.modifiers.new("dec", "DECIMATE")
        m.ratio = tris / now
        m.use_collapse_triangulate = True
        dg = bpy.context.evaluated_depsgraph_get()
        out = bpy.data.meshes.new_from_object(tmp.evaluated_get(dg))
    else:
        out = mid.copy()
    bpy.data.objects.remove(tmp)
    for d in (me, mid):
        if d.users == 0:
            bpy.data.meshes.remove(d)
    print(f"  {now} -> {len(out.polygons)} triangles")
    return out


def smooth(me):
    """Smooth shading but for the edges sharper than SHARP_DEG."""
    bm = bmesh.new()
    bm.from_mesh(me)
    for f in bm.faces:
        f.smooth = True
    for e in bm.edges:
        e.smooth = len(e.link_faces) == 2 and e.calc_face_angle(0.0) < math.radians(SHARP_DEG)
    bm.to_mesh(me)
    bm.free()


def cockpit(high_path):
    """The high-poly model's cockpit about the pilot's eye (metres, x right, y forward, z up) in
    the game's cockpit materials (`cockpit_role`; none of the source's pictures is kept: its
    lettering is gone, the displays' glasses blank for the game's own screens), simplified
    (DUST_M, HULL_M, the budgets) into assets-src/blend/rafale_cockpit.blend:
    - `rafale_cockpit`: the tub, the panel, the consoles, the canopy's inner frame;
    - `rafale_stick`: the side stick, its origin the foot of its column (where it tilts);
    - `rafale_throttle`: the throttle's grip on its block, its origin the block's foot (where the
      model has it: full thrust);
    - `rafale_hud_glass`: the HUD's combiner, one plate."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=high_path)
    shell, arch, levers = [], [], {STICK_SOURCE: [], THROTTLE_SOURCE: []}
    dust = hulls = 0
    for name in COCKPIT_SOURCES:
        bm = cockpit_bmesh(high_object(name))
        layer = bm.faces.layers.int["role"]
        for part in islands(list(bm.faces)):
            lo, hi = extent(part)
            if hi.z < COCKPIT_FLOOR:
                continue
            if hi.x - lo.x < CROWN_W and abs(lo.x + hi.x) / 2 < CROWN_X and lo.z > CROWN_Z:
                continue
            size = max(hi - lo)
            to = levers.get(name, arch if name == ARCH_SOURCE else shell)
            if size < DUST_M and name not in levers:
                dust += 1
                continue
            if size < HULL_M and sum(len(f.verts) - 2 for f in part) > HULL_TRIS and name not in levers:
                to += part_hull(part, layer)
                hulls += 1
                continue
            to += [([v.co.copy() for v in f.verts], f[layer]) for f in part]
        bm.free()
    print(f"cockpit: {dust} specks left out, {hulls} small parts made hulls")
    out = {}
    for name, faces, tris in (("rafale_cockpit", shell, SHELL_TRIS), ("rafale_arch", arch, ARCH_TRIS),
                              ("rafale_stick", levers[STICK_SOURCE], STICK_TRIS),
                              ("rafale_throttle", levers[THROTTLE_SOURCE], THROTTLE_TRIS)):
        print(name)
        out[name] = simplified(role_mesh(name, faces), tris)
    # The arch is part of the shell.
    bm = bmesh.new()
    bm.from_mesh(out["rafale_cockpit"])
    bm.from_mesh(out.pop("rafale_arch"))
    bm.to_mesh(out["rafale_cockpit"])
    bm.free()
    # The HUD's combiner: its glass island's faces flattened onto their mean plane, one face
    # over their outline.
    bm = cockpit_bmesh(high_object(HIGH_GLASS))
    lo_b, hi_b = HUD_BOX
    hud = [f for part in islands(list(bm.faces)) for f in part
           if all(lo_b[i] <= c <= hi_b[i] for v in f.verts for i, c in enumerate(v.co))]
    pts = [v.co.copy() for v in {v for f in hud for v in f.verts}]
    mid = sum(pts, Vector()) / len(pts)
    n = Vector(np.linalg.svd(np.array([p - mid for p in pts]))[2][2])
    if n.y > 0:
        n = -n
    across = Vector((1.0, 0.0, 0.0))
    up = n.cross(across).normalized()
    if up.z < 0:
        up = -up
    flat = [((p - mid).dot(across), (p - mid).dot(up)) for p in pts]
    ring = convex_ring(flat)
    bm.free()
    me = bpy.data.meshes.new("rafale_hud_glass")
    me.from_pydata([mid + across * a + up * b for a, b in ring], [], [list(range(len(ring)))])
    me.polygons[0].flip() if me.polygons[0].normal.dot(n) < 0 else None
    out["rafale_hud_glass"] = me
    print(f"HUD glass: {len(ring)} corners, its middle {tuple(round(c, 3) for c in mid)}, normal {tuple(round(c, 3) for c in n)}")
    # The levers' origins: the stick's column foot, the throttle block's foot.
    origins = {}
    for name in ("rafale_stick", "rafale_throttle"):
        me = out[name]
        vs = [v.co.copy() for v in me.vertices]
        low = min(v.z for v in vs)
        base = [v for v in vs if v.z < low + 0.01]
        o = sum(base, Vector()) / len(base)
        o.z = low
        me.transform(Matrix.Translation(-o))
        origins[name] = o
        print(f"{name}: origin {tuple(round(c, 3) for c in o)}, top {round(max(v.z for v in vs) - low, 3)} above it")
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    total = 0
    for name, me in out.items():
        smooth(me)
        ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(ob)
        ob.location = origins.get(name, Vector())
        n = sum(len(p.vertices) - 2 for p in me.polygons)
        total += n
        print(f"{name}: {n} triangles")
    print("cockpit total:", total, "triangles")
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.images, bpy.data.textures):
        for d in list(coll):
            if d.users == 0:
                coll.remove(d)
    bpy.ops.wm.save_as_mainfile(filepath=COCKPIT_OUT)
    print("wrote", COCKPIT_OUT)


def convex_ring(pts):
    """The convex hull of 2D points, anticlockwise (indices into the points' values)."""
    ps = sorted(set(pts))

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    lower, upper = [], []
    for p in ps:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], p) <= 0:
            lower.pop()
        lower.append(p)
    for p in reversed(ps):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], p) <= 0:
            upper.pop()
        upper.append(p)
    return lower[:-1] + upper[:-1]


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    if args[0] == "--cockpit":
        cockpit(args[1])
        return
    low_path, high_path = args[:2]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=high_path)
    # The low-poly airframe (the windscreen's foot is seated on it).
    low_bm, low_roles = exterior(low_path)
    low_tree = BVHTree.FromBMesh(low_bm)
    profile = None

    # The canopy's glass and frame, decimated, in the game frame.
    shells = []
    parts = {}
    for name, tris, rl in ((HIGH_GLASS, GLASS_TRIS, GLASS), (HIGH_FRAME, FRAME_TRIS, None)):
        ob = high_object(name)
        me = decimated(ob, tris)
        bm = bmesh.new()
        bm.from_mesh(me)
        roles = {f: BODY for f in bm.faces}
        if rl is None:
            # The frame takes its texture's colours (before decimation: by its nearest source face).
            src = object_bmesh(ob, lambda p: p)
            src_roles = mesh_role(ob, src)
            tree = BVHTree.FromBMesh(src)
            src.faces.ensure_lookup_table()
            for f in bm.faces:
                hit = tree.find_nearest(f.calc_center_median())
                roles[f] = src_roles[src.faces[hit[2]]] if hit[2] is not None else BODY
            src.free()
        for v in bm.verts:
            v.co = high_to_game(v.co)
        # The glass's edge sets how far the windscreen's foot comes down, for the frame too.
        if profile is None:
            profile = seat_profile(bm, low_tree)
            print("windscreen foot gaps:", [(round(s, 2), round(g, 3)) for s, g in profile])
        print(name, "points seated:", seat_on(bm, profile))
        bm.normal_update()
        # The canopy's only (the source's glass object has the lights' lenses too, its frame
        # object bits under the fuselage).
        parts[name] = [([v.co.copy() for v in f.verts], rl if rl is not None else roles[f]) for f in bm.faces
                       if f.calc_center_median().z > CANOPY_Z]
        shells.append(bm)
        print(name, len(bm.faces), "faces")
    skin = []
    for name in HIGH_SKIN:
        bm = object_bmesh(high_object(name), high_to_game)
        skin.append(bm)

    def bvh(bms):
        verts, polys = [], []
        for b in bms:
            for f in b.faces:
                polys.append(list(range(len(verts), len(verts) + len(f.verts))))
                verts.extend(v.co.copy() for v in f.verts)
        return BVHTree.FromPolygons(verts, polys)

    over = bvh(shells + skin)

    # The gear down.
    gear, hulls, wheel_boxes = [], 0, []
    for name in HIGH_NOSE_GEAR + HIGH_MAIN_GEAR:
        ob = high_object(name)
        bm = object_bmesh(ob, high_to_game)
        roles = mesh_role(ob, bm)
        for part in islands(list(bm.faces)):
            lo, hi = extent(part)
            size = hi - lo
            n = sum(len(f.verts) - 2 for f in part)
            if is_wheel(lo, hi, n):
                c = (lo + hi) / 2
                same = [w for w in wheel_boxes if (((w[0] + w[1]) / 2) - c).length < 0.1]
                if same:
                    w = same[0]
                    w[0] = Vector(map(min, w[0], lo))
                    w[1] = Vector(map(max, w[1], hi))
                else:
                    wheel_boxes.append([lo.copy(), hi.copy()])
            elif max(size) < GEAR_MIN_M:
                continue
            elif min(size) < WELL_FLAT and sorted(size)[1] > WELL_M:
                continue
            else:
                gear += hull(part, roles)
                hulls += 1
        bm.free()
    for lo, hi in wheel_boxes:
        gear += wheel(lo, hi)
    wheels = len(wheel_boxes)
    ground = min(p.z for pts, _ in gear for p in pts)
    print("gear:", sum(len(p) - 2 for p, _ in gear), "triangles,", hulls, "hulls,", wheels, "wheels; ground z", round(ground, 3))

    # The low-poly airframe, the two-seater's hump pulled in under the canopy and spine.
    bm, roles = low_bm, low_roles
    moved = pull_in(bm, over)
    print("canopy hump points pulled in:", moved)
    for f in bm.faces:
        c = f.calc_center_median()
        if PULL_S[0] < -c.y < PULL_S[1] and c.z > PULL_Z:
            roles[f] = BODY
    tail = nozzle_exits(bm, roles)
    # (Triangulating keeps each face's role: the new faces are looked up by their source.)
    old = {f: roles[f] for f in bm.faces}
    bm.verts.index_update()
    centres = BVHTree.FromPolygons([v.co.copy() for v in bm.verts], [[v.index for v in f.verts] for f in bm.faces])
    bm.verts.ensure_lookup_table()
    src = list(bm.faces)
    both = outward(bm)
    roles = {}
    for f in bm.faces:
        hit = centres.find_nearest(f.calc_center_median())
        roles[f] = old[src[hit[2]]] if hit[2] is not None else BODY
    body = [([v.co.copy() for v in f.verts], roles[f]) for f in bm.faces]
    body += [([v.co.copy() for v in reversed(f.verts)], roles[f]) for f in both]
    print("airframe", len(body), "faces; roles", {r: sum(1 for x in roles.values() if x == r) for r in sorted(set(roles.values()))})
    bm.free()

    stores = {}
    for name, sources, middle, tris, below_body in STORES:
        stores[name] = store(name, sources, middle, tris, below_body)
        lo = min(p.y for pts, _ in stores[name] for p in pts)
        hi = max(p.y for pts, _ in stores[name] for p in pts)
        print(name, sum(len(p) - 2 for p, _ in stores[name]), "triangles, length", round(hi - lo, 3))
    # The MICA EM: the IR one with a radome nose.
    ir = stores["rafale_mica_ir"]
    nose = max(p.y for pts, _ in ir for p in pts)
    length = nose - min(p.y for pts, _ in ir for p in pts)
    stores["rafale_mica_em"] = [(pts, LIGHT if min(p.y for p in pts) > nose - RADOME_SHARE * length else rl)
                                for pts, rl in ir]
    new_object("rafale_body", body)
    for name, faces in stores.items():
        new_object(name, faces)
    new_object("rafale_glass", parts[HIGH_GLASS])
    new_object("rafale_canopy_frame", parts[HIGH_FRAME])
    new_object("rafale_gear", gear)
    fr = bpy.data.objects.new("rafale_frame", None)
    bpy.context.scene.collection.objects.link(fr)
    fr["lift"] = -ground
    fr["high_m"] = HIGH_M
    fr["nozzle_y"] = tail
    keep = {"rafale_body", "rafale_glass", "rafale_canopy_frame", "rafale_gear", "rafale_frame"} | set(stores)
    for o in list(bpy.data.objects):
        if o.name not in keep:
            bpy.data.objects.remove(o)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.images, bpy.data.textures):
        for d in list(coll):
            if d.users == 0:
                coll.remove(d)
    bpy.ops.wm.save_as_mainfile(filepath=OUT)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
