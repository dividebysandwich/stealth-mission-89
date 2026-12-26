"""Converts the Eurofighter Typhoon's source models into the game's source meshes
assets-src/blend/typhoon.blend, which aircraft.py's `typhoon()` builds the Typhoon (`aircraft_205`,
in aircraft_blue.blend) from:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/typhoon_source.py -- \\
        <dir>/source/model.gltf

- The exterior and its gear: "Lowpoly Eurofighter Typhoon F2" (~/newmodels/lowpoly-eurofighter-
  typhoon-f2.zip), a Blockbench model of 13,000 triangles in parts on groups: a single-seat
  Luftwaffe Typhoon with stores hung (dropped: the game hangs its own), its pylons in the
  airframe's mesh (dropped too: the game's stations build their own) and a small cockpit under
  its canopy (dropped: the game's canopy glass is opaque, and the inside view is the game's own
  cockpit). Its proportions are its own: scaled to the Typhoon's length, its span is 11% too
  wide, so whatever lies outboard of the fuselage is drawn in to the real span (`SPAN`); it
  stands 5.75 m tall to the Typhoon's 5.28 (left as is, like the Rafale's).

The game frame: metres, x right, y forward, z up; the nose tip at y 0 and z 0 (the wheels touch
the ground `lift` m below it, measured off the gear: `typhoon_frame`).

Objects written:
- `typhoon_body`: the airframe, each face in a paint role from its texture colour (material
  `pal_NNN`, NNN the role's colour byte; `typhoon()` maps them to paints), the canopy glass
  (`GLASS_MATERIAL`) painted GLASS, the engines' turbine faces glowing (FLAME).
- `typhoon_gear`: the model's gear down (the groups its "Lndg gear" animation moves: legs,
  wheels, doors), in its rest pose.
- `typhoon_frame`: an empty holding measured values (custom properties).

The cockpit is a step of its own (Phase 4: `--cockpit`).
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
sys.path.insert(0, HERE)
import rafale_source as rs  # noqa: E402  (the shared conversion helpers)

ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(ROOT, "assets-src", "blend", "typhoon.blend")

# Paint roles (colour bytes; aircraft.py `typhoon()` maps them to paints): the light grey
# airframe, the medium grey (intake lips, gear doors' edges), dark, black, glass, the glow.
BODY, MID, DARK, BLACK, GLASS, FLAME = 232, 226, 235, 239, 144, 13
# The Typhoon's length (m, nose tip to the nozzles' ends) and its span drawn in outboard of the
# fuselage's half width: (half width, half span over the wingtip pods).
LENGTH = 15.96
SPAN = (1.05, 5.475)
WELD_M = 0.0005
# The imported model (Blender's frame: nose towards +y, right towards +x, z up). Its parts by
# the groups (empties) they hang from: the gear (the groups the gear animation moves: the nose
# leg, the main legs, the doors), the stores (an AMRAAM on each outer pylon, three Brimstones on
# each middle one).
GEAR_GROUPS = {"group13", "group16", "group18", "cuboid_selection", "cuboid_selection2", "cuboid_selection3",
               "cuboid_selection4", "cuboid_selection5"}
STORE_GROUPS = {"group9", "group11"}
# The engines' turbine discs: the flat black faces up inside the nozzles (their axes' x and z, and
# how far the discs lie behind the nose tip: m), facing aft.
TURBINE = (0.484, 0.027, 15.331)
# Materials: the canopy's glass; the decals (alpha-masked crosses and stencils over the skin,
# left out).
GLASS_MATERIAL = "Material_5"
DECAL_MATERIAL = "Material_6"
# The model's small cockpit under its canopy (imported frame, m): islands wholly in this box.
INTERIOR = (Vector((-0.42, 1.20, 1.20)), Vector((0.42, 2.95, 2.05)))
# The pylons in the airframe's mesh: thin islands (narrower than PYLON_W, longer than PYLON_L,
# deeper than PYLON_D: not the flaperons' shallower actuator fairings) under the wing (their top
# below PYLON_TOP), outboard of the fuselage (imported frame).
PYLON_W, PYLON_L, PYLON_D, PYLON_TOP, PYLON_OUT = 0.10, 1.5, 0.25, 1.05, 1.0


def role(c):
    """Paint role of a texture colour (stored sRGB, 0..1)."""
    r, g, b = (v * 255 for v in c)
    lum = 0.2126 * r + 0.7152 * g + 0.0722 * b
    if lum < 30:
        return BLACK
    if lum < 100:
        return DARK
    if lum < 150:
        return MID
    return BODY


def chain(ob):
    """The names of the groups `ob` hangs from, nearest first."""
    out, p = [], ob.parent
    while p is not None:
        out.append(p.name)
        p = p.parent
    return out


def face_roles(ob, bm):
    """Each face of `ob` (as `bm`, the same faces in order): its role from its own material's
    texture at the face's middle, or None for a face to leave out (a decal, a transparent
    texel)."""
    me = ob.data
    images = {}
    uv = me.uv_layers.active.data if me.uv_layers else None
    bm.faces.ensure_lookup_table()
    out = {}
    for p, f in zip(me.polygons, bm.faces):
        mat = me.materials[p.material_index] if p.material_index < len(me.materials) else None
        name = mat.name if mat is not None else ""
        if name == DECAL_MATERIAL:
            out[f] = None
            continue
        if name == GLASS_MATERIAL:
            out[f] = GLASS
            continue
        if name not in images:
            img = rs.texture_of(mat) if mat is not None and mat.use_nodes else None
            images[name] = rs.image_array(img) if img is not None else None
        img = images[name]
        if img is None or uv is None:
            out[f] = BODY
            continue
        mid = np.mean([tuple(uv[i].uv) for i in p.loop_indices], axis=0)
        h, w, _ = img.shape
        c = img[min(h - 1, int((mid[1] % 1.0) * h)), min(w - 1, int((mid[0] % 1.0) * w))]
        out[f] = None if c[3] < 0.5 else role(c[:3])
    return out


def inside(lo, hi, box):
    return all(box[0][i] <= lo[i] and hi[i] <= box[1][i] for i in range(3))


def exterior(path):
    """The model in the game frame: the airframe (bmesh, roles), the gear's faces [(points,
    role)]."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=path)
    obs = [o for o in bpy.data.objects if o.type == "MESH"]
    main = max(obs, key=lambda o: len(o.data.polygons))
    pts = [main.matrix_world @ v.co for v in main.data.vertices]
    nose = max(pts, key=lambda v: v.y)
    tail = min((o.matrix_world @ v.co).y for o in obs if not set(chain(o)) & (GEAR_GROUPS | STORE_GROUPS)
               for v in o.data.vertices)
    k = LENGTH / (nose.y - tail)

    def scaled(p):
        return (p - nose) * k

    tip = max(abs(scaled(o.matrix_world @ v.co).x) for o in obs
              if not set(chain(o)) & (GEAR_GROUPS | STORE_GROUPS) for v in o.data.vertices)
    half, span = SPAN
    squeeze = (span - half) / (tip - half)

    def frame(p):
        q = scaled(p)
        if abs(q.x) > half:
            q.x = math.copysign(half + (abs(q.x) - half) * squeeze, q.x)
        return q

    print("model: %.4f m a unit, span %.3f outboard of %.2f m squeezed %.3f" % (k, tip, half, squeeze))
    bm = bmesh.new()
    roles = {}
    gear = []
    counts = {"stores": 0, "pylons": 0, "interior": 0, "decals": 0, "turbine": 0}
    for ob in obs:
        groups = set(chain(ob))
        if groups & STORE_GROUPS:
            counts["stores"] += 1
            continue
        part = bmesh.new()
        part.from_mesh(ob.data)
        rl = face_roles(ob, part)
        for v in part.verts:
            v.co = ob.matrix_world @ v.co
        # Welded (the import splits the vertices along the texture's seams), so an island is a
        # whole piece.
        bmesh.ops.remove_doubles(part, verts=part.verts, dist=WELD_M)
        rl = {f: r for f, r in rl.items() if f.is_valid}
        if groups & GEAR_GROUPS:
            gear += [([frame(v.co) for v in f.verts], rl[f] or DARK) for f in part.faces if rl[f] is not None]
            part.free()
            continue
        drop = set()
        for isl in rs.islands(list(part.faces)):
            lo, hi = rs.extent(isl)
            size = hi - lo
            if ob is main and inside(lo, hi, INTERIOR) and not any(rl[f] == GLASS for f in isl):
                drop.update(isl)
                counts["interior"] += 1
            elif (ob is main and size.x < PYLON_W and size.y > PYLON_L and size.z > PYLON_D and hi.z < PYLON_TOP
                  and min(abs(lo.x), abs(hi.x)) > PYLON_OUT):
                drop.update(isl)
                counts["pylons"] += 1
        verts = {v: bm.verts.new(frame(v.co)) for v in part.verts}
        for f in part.faces:
            if f in drop:
                continue
            if rl[f] is None:
                counts["decals"] += 1
                continue
            try:
                roles[bm.faces.new([verts[v] for v in f.verts])] = rl[f]
            except ValueError:
                continue
        part.free()
    print("left out:", counts, "; gear", sum(len(p) - 2 for p, _ in gear), "triangles")
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD_M)
    for v in [v for v in bm.verts if not v.link_faces]:
        bm.verts.remove(v)
    roles = {f: r for f, r in roles.items() if f.is_valid}
    for f in bm.faces:
        roles.setdefault(f, BODY)
    bm.normal_update()
    x, z, s = TURBINE
    for f in bm.faces:
        if (f.normal.y < -0.9 and all(abs(v.co.y + s) < 0.02 for v in f.verts)
                and all(math.hypot(abs(v.co.x) - x, v.co.z - z) < 0.25 for v in f.verts)):
            roles[f] = FLAME
            counts["turbine"] += 1
    print("turbine disc faces:", counts["turbine"])
    assert counts["turbine"], "no turbine discs inside the nozzles"
    return bm, roles, gear


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    if args[0] == "--cockpit":
        main_cockpit(args[1])
        return
    bm, roles, gear = exterior(args[0])
    ground = min(p.z for pts, _ in gear for p in pts)
    print("gear: ground z", round(ground, 3))
    turbine = [f.calc_center_median() for f in bm.faces if roles[f] == FLAME]
    for sx in (-1, 1):
        ps = [p for p in turbine if p.x * sx > 0]
        c = sum(ps, Vector()) / len(ps)
        print("turbine face", sx, tuple(round(v, 3) for v in c))
    # (Triangulating keeps each face's role: the new faces are looked up by their source.)
    old = {f: roles[f] for f in bm.faces}
    bm.verts.index_update()
    centres = BVHTree.FromPolygons([v.co.copy() for v in bm.verts], [[v.index for v in f.verts] for f in bm.faces])
    bm.verts.ensure_lookup_table()
    src = list(bm.faces)
    both = rs.outward(bm)
    roles = {}
    for f in bm.faces:
        hit = centres.find_nearest(f.calc_center_median())
        roles[f] = old[src[hit[2]]] if hit[2] is not None else BODY
    body = [([v.co.copy() for v in f.verts], roles[f]) for f in bm.faces]
    body += [([v.co.copy() for v in reversed(f.verts)], roles[f]) for f in both]
    print("airframe", len(body), "faces; roles", {r: sum(1 for x in roles.values() if x == r) for r in sorted(set(roles.values()))})
    lo = Vector([min(p[i] for pts, _ in body for p in pts) for i in range(3)])
    hi = Vector([max(p[i] for pts, _ in body for p in pts) for i in range(3)])
    print("airframe bounds", tuple(round(v, 3) for v in lo), tuple(round(v, 3) for v in hi),
          "height over the ground", round(hi.z - ground, 3))
    bm.free()
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    rs.new_object("typhoon_body", body)
    rs.new_object("typhoon_gear", gear)
    fr = bpy.data.objects.new("typhoon_frame", None)
    bpy.context.scene.collection.objects.link(fr)
    fr["lift"] = -ground
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.images, bpy.data.textures):
        for d in list(coll):
            if d.users == 0:
                coll.remove(d)
    bpy.ops.wm.save_as_mainfile(filepath=OUT)
    print("wrote", OUT)



# --- the cockpit (`-- --cockpit <Eurofighter.blend>`: assets-src/blend/typhoon_cockpit.blend)
COCKPIT_OUT = os.path.join(ROOT, "assets-src", "blend", "typhoon_cockpit.blend")
# The free model's frame: decimetres, the nose towards +x, its left towards +y, z up. Its canopy
# is brought onto the exterior's (`EXTERIOR` glass s 2.75..6.61 m, its top z 1.51 m): the free
# canopy's ends lie 0.49 m behind where its nose has them, its top at the exterior's.
SRC_M = 0.1
SRC_NOSE_X, SRC_SHIFT_S = 107.27, 0.49
SRC_CANOPY_TOP, CANOPY_TOP = 14.42, 1.51
# The pilot's eye in the free model (0.7 m behind the HUD's combiner, a little over its middle).
SRC_EYE = Vector((66.4, 0.0, 11.5))


def src_to_game(p):
    """A free-model point in the game's aircraft frame (x right, s aft of the nose as -y... the
    builder's: y forward with the nose at 0, z up from the nose tip's height)."""
    s = (SRC_NOSE_X - p.x) * SRC_M + SRC_SHIFT_S
    return Vector((-p.y * SRC_M, -s, (p.z - SRC_CANOPY_TOP) * SRC_M + CANOPY_TOP))


COCKPIT_EYE = src_to_game(SRC_EYE)


def src_to_eye(p):
    return src_to_game(p) - COCKPIT_EYE


# The source picture's size (pixels a side): the survey's boxes are in its pixels.
TEX_SIZE = 4096


def grid(prefix, x0, y0, w, h, dx, dy, cols, rows, names=None):
    """Keys in a grid of the source picture: the first's top left (x0, y0), w x h, `dx`/`dy` apart;
    named `prefix` + their index (rows first) or by `names`."""
    out = []
    k = 0
    for j in range(rows):
        for i in range(cols):
            name = names[k] if names else f"{prefix}{k}"
            if name:
                out.append((name, x0 + i * dx + w / 2, y0 + j * dy + h / 2, w, h, 0.0))
            k += 1
    return out


def box(name, x0, y0, x1, y1, angle=0.0):
    return (name, (x0 + x1) / 2, (y0 + y1) / 2, x1 - x0, y1 - y0, angle)


def mhdd(side, left_x, right_x, col_y, col_dy, bottom_x, bottom_y, bottom_dx, key=13.5):
    """An MHDD's 17 keys: six down each side (`k` 0..5 the left column top down, 6..11 the
    right), five along the bottom (12..16 left to right)."""
    out = grid(f"mhdd_{side}_", left_x, col_y, key, key, 0, col_dy, 1, 6)
    out += [(f"mhdd_{side}_{6 + k}", *rest) for k, (_, *rest) in
            enumerate(grid("", right_x, col_y, key, key, 0, col_dy, 1, 6))]
    out += [(f"mhdd_{side}_{12 + k}", *rest) for k, (_, *rest) in
            enumerate(grid("", bottom_x, bottom_y, key, key, bottom_dx, 0, 5, 1))]
    return out


# The keys (name, middle x, y, width, height in source pixels, turn in degrees): measured on
# the source picture. The three MHDDs (left, centre, right), the HUD's control panel's row of
# five under the combiner, the up-front display's three keys either side, the keypad, the
# glare shield's: the autopilot's on a slant, the RWR and countermeasures' grid, the rest.
KEYS = (
    mhdd("l", 3549.0, 3701.0, 26.3, 22.9, 3578.8, 160.0, 23.1)
    + mhdd("c", 3728.0, 3877.0, 77.5, 22.65, 3757.5, 210.0, 22.6)
    + mhdd("r", 3905.0, 4054.5, 25.5, 22.65, 3934.5, 158.75, 22.8)
    + grid("hud_", 3320.0, 1525.0, 13.0, 13.0, 0, 22.0, 1, 5)
    + [box("ufd_0", 3540, 1493, 3550, 1508), box("ufd_1", 3559, 1493, 3569, 1508), box("ufd_2", 3578, 1493, 3588, 1508),
       box("ufd_3", 3540, 1623, 3550, 1640), box("ufd_4", 3559, 1623, 3569, 1640), box("ufd_5", 3578, 1623, 3588, 1640)]
    + grid("pad_", 3131.25, 1772.0, 13.75, 14.25, 23.25, 21.8, 5, 4)
    + grid("rwr_", 3160.75, 1973.75, 18.0, 15.0, 23.3, 23.1, 4, 3)
    + [box("clm", 3160.75, 1958.75, 3178.75, 1967.5), box("atk", 3184.25, 1958.75, 3202.25, 1967.5),
       box("app", 3207.5, 1958.75, 3225.5, 1967.5),
       # The night vision goggles' key in the top row's empty fourth place.
       box("nvg", 3230.8, 1958.75, 3248.8, 1967.5),
       box("mids", 3137.5, 1983.0, 3154.5, 1992.5), box("nav", 3113.75, 1998.25, 3131.25, 2007.5),
       box("aids", 3137.5, 1998.0, 3154.5, 2007.5), box("nis", 3090.75, 2013.25, 3108.0, 2022.0),
       box("int", 3113.75, 2013.25, 3131.25, 2022.0), box("xpdr", 3137.5, 2013.25, 3154.5, 2022.0),
       box("as", 3020.0, 2028.0, 3037.5, 2037.5), box("xmit", 3043.75, 2028.0, 3060.75, 2037.5),
       box("rad1", 3067.0, 2028.0, 3084.0, 2037.5), box("rad2", 3090.75, 2028.0, 3108.0, 2037.5),
       box("das", 3113.75, 2028.0, 3131.25, 2037.5), box("misc", 3137.5, 2028.0, 3154.5, 2037.5),
       ("hdg", 3082.1, 1999.0, 16.0, 8.5, -26.6), ("trk", 3102.75, 1988.75, 16.0, 8.5, -26.6),
       ("alt", 3124.0, 1977.75, 16.0, 8.5, -26.6), ("dtr", 3145.0, 1967.5, 16.0, 8.5, -26.6),
       ("apat", 3063.8, 2012.5, 12.6, 16.5, -26.6),
       # The master caution light: the red one by the standby attitude display.
       box("mc", 3026.0, 1970.0, 3037.5, 1980.0),
       # Right of the standby attitude display: the master modes A/A and A/G on the picture's
       # two square keys, the helmet's and the flaps' keys above them.
       box("aa", 3116.0, 1885.0, 3134.0, 1902.5), box("ag", 3142.5, 1884.0, 3160.0, 1902.5),
       box("hmd", 3116.0, 1906.5, 3134.0, 1924.0), box("flap", 3142.5, 1906.5, 3160.0, 1924.0),
       # Over the keypad: the radios' display, the altimeter setting's and the countermeasures' small displays and a knob.
       box("radio", 3074.0, 1786.0, 3122.0, 1840.0),
       box("baro", 2996.0, 1833.0, 3009.0, 1854.0), box("cmc", 3021.0, 1808.0, 3043.0, 1827.0),
       box("radio_knob", 3022.0, 1832.0, 3043.0, 1853.0),
       # The dedicated warning panel on the right console, a little turned on the picture.
       ("dwp", 3947.3, 1721.5, 73.4, 72.9, 5.9),
       # The TACAN and identification panel right of the right MHDD: the TACAN channel's
       # display, the data link's nets' display, the three tall columns of NIS, IFF and XPDR.
       box("tac_disp", 3005.0, 1657.0, 3018.0, 1692.0),
       # (The columns alike, 24 pixels wide each: their windows' rows line up.)
       box("tac_win", 3035.0, 1656.0, 3070.0, 1683.0), box("tac_s1", 3097.0, 1657.5, 3193.0, 1681.5),
       box("tac_s2", 3097.0, 1688.0, 3193.0, 1712.0), box("tac_s3", 3097.0, 1720.0, 3193.0, 1744.0)]
)
# The displays: the MHDDs' glass, the up-front display, the standby attitude indicator, the
# engine and fuel panel's face.
SCREENS = [box("left", 3569, 30, 3695, 155), box("third", 3749.5, 82.5, 3870, 202), box("right", 3924.5, 29.5, 4050, 153),
           box("ded", 3538, 1526, 3597, 1609), box("adi", 3031.7, 1887.5, 3091.7, 1943.3),
           box("aux", 2718, 1703, 2814, 1774)]


class UvMap:
    """Points of the source picture -> the cockpit's surface (eye frame), through its UVs."""

    def __init__(self, tris):
        self.tris = tris  # [(uv (3 x 2, source pixels), co (3 x Vector))]

    def at(self, x, y):
        for uv, co in self.tris:
            (ax, ay), (bx, by), (cx, cy) = uv
            d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
            if abs(d) < 1e-9:
                continue
            l1 = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / d
            l2 = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / d
            l3 = 1 - l1 - l2
            if min(l1, l2, l3) >= -1e-4:
                return co[0] * l1 + co[1] * l2 + co[2] * l3
        return None


def frame_of(uvmap, cx, cy, w, h, angle):
    """A key's or a display's frame on the surface: middle, right, up, normal towards the eye
    (right-handed: right = up x normal) and its size (m); None off the model. Of its two edges
    the one nearer the vertical (world z laid on its face) is its height: the picture has some
    panels on their sides."""
    a = math.radians(angle)
    ex, ey = Vector((math.cos(a), math.sin(a))), Vector((-math.sin(a), math.cos(a)))
    c = Vector((cx, cy))
    corners = [c + ex * (sx * w / 2) + ey * (sy * h / 2) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    pts = [uvmap.at(p.x, p.y) for p in [c] + corners]
    if any(p is None for p in pts):
        return None
    mid, q = pts[0], pts[1:]
    e1, e2 = (q[1] - q[0] + q[2] - q[3]) / 2, (q[3] - q[0] + q[2] - q[1]) / 2
    n = e1.cross(e2).normalized()
    if n.dot(-mid) < 0:
        n = -n
    vertical = Vector((0.0, 0.0, 1.0)) - n * n.z
    if vertical.length < 0.3:
        vertical = Vector((0.0, 1.0, 0.0)) - n * n.y
    if abs(e2.normalized().dot(vertical.normalized())) >= abs(e1.normalized().dot(vertical.normalized())):
        up, width, height = e2, e1.length, e2.length
    else:
        up, width, height = e1, e2.length, e1.length
    up = (up - n * up.dot(n)).normalized()
    if up.dot(vertical) < 0:
        up = -up
    # A key the picture has square to the main panel or the glare shield (facing straight aft)
    # stands upright on it: the picture's UVs are skewed in places (RAD1 .. MISC came out
    # turned up to 4 degrees). On the side blocks, which lean inwards, the picture's own edges.
    if angle == 0.0 and abs(n.x) < 0.05:
        up = vertical.normalized()
    right = up.cross(n)
    return mid, right, up, n, width, height


def cockpit(path):
    bpy.ops.wm.open_mainfile(filepath=path, load_ui=False)
    src = bpy.data.objects["Cockpit"]
    me = src.data
    uv = me.uv_layers.active.data
    tris = []
    for p in me.polygons:
        loops = list(p.loop_indices)
        vs = [src.matrix_world @ me.vertices[me.loops[i].vertex_index].co for i in loops]
        uvs = [(uv[i].uv[0] * TEX_SIZE, (1 - uv[i].uv[1]) * TEX_SIZE) for i in loops]
        for k in range(1, len(loops) - 1):
            tris.append(([uvs[0], uvs[k], uvs[k + 1]], [src_to_eye(vs[0]), src_to_eye(vs[k]), src_to_eye(vs[k + 1])]))
    uvmap = UvMap(tris)
    print("eye (game frame, s aft):", tuple(round(c, 3) for c in (COCKPIT_EYE.x, -COCKPIT_EYE.y, COCKPIT_EYE.z)))
    survey = {}
    for name, cx, cy, w, h, ang in KEYS + [("screen_" + s[0], *s[1:]) for s in SCREENS]:
        f = frame_of(uvmap, cx, cy, w, h, ang)
        if f is None:
            print("not on the model:", name)
            continue
        survey[name] = f
        mid, right, up, n, fw, fh = f
        print(f"{name}: {fw * 1000:.1f} x {fh * 1000:.1f} mm at {tuple(round(v, 3) for v in mid)} n {tuple(round(v, 2) for v in n)}")
    return src, survey


# The levers among the cockpit's loose parts (eye frame boxes, m): the centre stick, the
# throttles on the left console.
STICK_BOX = (Vector((-0.12, 0.38, -0.80)), Vector((0.08, 0.62, -0.38)))
THROTTLE_BOX = (Vector((-0.48, 0.16, -0.74)), Vector((-0.27, 0.40, -0.50)))
# The combiner: the HUD object's faces, flattened to one plate.
HUD_SOURCE = "HUD"


# The shell's paints, of the source picture's colour under each face (`face_paints`): its light
# grey, its mid grey and its dark grey panels and the yellow and black stripes' yellow (sRGB; the
# picture's own greys, about twice these, came out nearly white in the game's daylight).
PAINTS = (("typhoon_light", (0.34, 0.35, 0.36)), ("typhoon_grey", (0.21, 0.22, 0.23)),
          ("typhoon_dark", (0.10, 0.105, 0.11)), ("yellow", (0.80, 0.60, 0.05)))
# The median luminance (sRGB) a face's picture is light (over the first) or mid grey (the second).
PANEL_LIGHT, PANEL_MID = 0.55, 0.33
# Rounds of evening the paints out with the faces round (the picture is mottled with dirt).
SMOOTHING = 2


def srgb_of(c):
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(np.clip(c, 0.0, 1.0), 1 / 2.4) - 0.055)


def face_paints(me, path):
    """Each face's paint (an index of `PAINTS`) from the source picture under it: sampled over
    the face, yellow where most of it is, else by its median luminance; then each face takes
    what most of the area round it has (stripes kept)."""
    img = bpy.data.images.load(path)
    w, h = img.size
    px = np.empty(w * h * 4, np.float32)
    img.pixels.foreach_get(px)
    px = px.reshape(h, w, 4)[:, :, :3]
    uv = me.uv_layers.active.data
    paint = []
    for p in me.polygons:
        uvs = [Vector(uv[i].uv) for i in p.loop_indices]
        samples = []
        for k in range(1, len(uvs) - 1):
            a, b, c = uvs[0], uvs[k], uvs[k + 1]
            for i in range(6):
                for j in range(6 - i):
                    l1, l2 = (i + 0.5) / 6.5, (j + 0.5) / 6.5
                    q = a * (1 - l1 - l2) + b * l1 + c * l2
                    samples.append(px[min(h - 1, max(0, int(q.y * h))), min(w - 1, max(0, int(q.x * w)))])
        s = srgb_of(np.array(samples))
        lum = s @ np.array([0.3, 0.59, 0.11])
        yellow = (s[:, 0] > 0.45) & (s[:, 2] < 0.35) & (s.max(axis=1) - s.min(axis=1) > 0.25)
        if yellow.mean() > 0.35:
            paint.append(3)
        else:
            m = np.median(lum)
            paint.append(0 if m > PANEL_LIGHT else 1 if m > PANEL_MID else 2)
    bpy.data.images.remove(img)
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.faces.ensure_lookup_table()
    for _ in range(SMOOTHING):
        new = list(paint)
        for f in bm.faces:
            if paint[f.index] == 3:
                continue
            votes = {paint[f.index]: f.calc_area() * 1.2}
            for e in f.edges:
                for g in e.link_faces:
                    if g is not f and paint[g.index] != 3:
                        votes[paint[g.index]] = votes.get(paint[g.index], 0.0) + g.calc_area()
            new[f.index] = max(votes, key=votes.get)
        paint = new
    bm.free()
    print("paints", {PAINTS[i][0]: paint.count(i) for i in range(len(PAINTS))})
    return paint


def paint_materials():
    out = []
    for name, rgb in PAINTS:
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        bsdf = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        lin = tuple(float(srgb_to_linear(c)) for c in rgb)
        bsdf.inputs["Base Color"].default_value = (*lin, 1.0)
        bsdf.inputs["Roughness"].default_value = 0.8
        m.diffuse_color = (*lin, 1.0)
        out.append(m)
    return out


def srgb_to_linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def inside_box(lo, hi, box):
    return all(box[0][i] <= lo[i] and hi[i] <= box[1][i] for i in range(3))


def main_cockpit(path):
    src, survey = cockpit(path)
    tex_path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(path))), "textures", "basecolor.png")
    paints = paint_materials()
    paint = face_paints(src.data, tex_path)
    # The shell in the eye frame, each face in its paint (no picture), welded.
    bm = bmesh.new()
    bm.from_mesh(src.data)
    bm.faces.ensure_lookup_table()
    for f in bm.faces:
        f.material_index = paint[f.index]
    for uvl in list(bm.loops.layers.uv):
        bm.loops.layers.uv.remove(uvl)
    for v in bm.verts:
        v.co = src_to_eye(src.matrix_world @ v.co)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD_M)
    stick, throttle = [], []
    for part in rs.islands(list(bm.faces)):
        lo, hi = rs.extent(part)
        if inside_box(lo, hi, STICK_BOX):
            stick += part
        elif inside_box(lo, hi, THROTTLE_BOX):
            throttle += part
    print("stick", len(stick), "faces; throttle", len(throttle), "faces")

    def split(name, faces):
        """`faces` of the shell as an object of their own, its origin the foot of their middle."""
        part = bm.copy()
        keep = {f.index for f in faces}
        part.faces.ensure_lookup_table()
        bmesh.ops.delete(part, geom=[f for f in part.faces if f.index not in keep], context="FACES")
        vs = [v.co.copy() for v in part.verts]
        low = min(v.z for v in vs)
        base = [v for v in vs if v.z < low + 0.02]
        o = sum(base, Vector()) / len(base)
        o.z = low
        for v in part.verts:
            v.co -= o
        me = bpy.data.meshes.new(name)
        part.to_mesh(me)
        part.free()
        for m in paints:
            me.materials.append(m)
        ob = bpy.data.objects.new(name, me)
        ob.location = o
        print(f"{name}: origin {tuple(round(c, 3) for c in o)}, top {round(max(v.z for v in vs) - low, 3)} above it")
        return ob

    bm.faces.index_update()
    objs = [split("typhoon_stick", stick), split("typhoon_throttle", throttle)]
    bmesh.ops.delete(bm, geom=list(set(stick) | set(throttle)), context="FACES")
    me = bpy.data.meshes.new("typhoon_cockpit")
    bm.to_mesh(me)
    bm.free()
    me.materials.clear()
    for m in paints:
        me.materials.append(m)
    rs.smooth(me)
    objs.append(bpy.data.objects.new("typhoon_cockpit", me))
    # The combiner: its faces flattened onto their plane, one face over their outline.
    hud = bpy.data.objects[HUD_SOURCE]
    pts = [src_to_eye(hud.matrix_world @ v.co) for v in hud.data.vertices]
    mid = sum(pts, Vector()) / len(pts)
    n = Vector(np.linalg.svd(np.array([p - mid for p in pts]))[2][2])
    if n.y > 0:
        n = -n
    across = Vector((1.0, 0.0, 0.0))
    up = n.cross(across).normalized()
    if up.z < 0:
        up = -up
    ring = rs.convex_ring([((p - mid).dot(across), (p - mid).dot(up)) for p in pts])
    gm = bpy.data.meshes.new("typhoon_hud_glass")
    gm.from_pydata([mid + across * a + up * b for a, b in ring], [], [list(range(len(ring)))])
    if gm.polygons[0].normal.dot(n) < 0:
        gm.polygons[0].flip()
    objs.append(bpy.data.objects.new("typhoon_hud_glass", gm))
    print(f"HUD glass: {len(ring)} corners, its middle {tuple(round(c, 3) for c in mid)}")
    # The surveyed keys and displays: empties in their frames (local -Y out of the face, Z up
    # it), their sizes (m).
    for name, (at, right, upv, nrm, w, h) in survey.items():
        e = bpy.data.objects.new(name if name.startswith("screen_") else "key_" + name, None)
        e.matrix_world = Matrix((right, -nrm, upv)).transposed().to_4x4()
        e.location = at
        e["w"], e["h"] = w, h
        objs.append(e)
    keep = set(objs)
    for o in list(bpy.data.objects):
        if o not in keep:
            bpy.data.objects.remove(o)
    for o in objs:
        bpy.context.scene.collection.objects.link(o)
    fr = bpy.data.objects.new("typhoon_cockpit_frame", None)
    bpy.context.scene.collection.objects.link(fr)
    fr["eye"] = list(COCKPIT_EYE)
    bpy.data.orphans_purge(do_recursive=True)
    tris = sum(len(p.vertices) - 2 for o in objs if o.type == "MESH" for p in o.data.polygons)
    print("cockpit total:", tris, "triangles")
    bpy.ops.wm.save_as_mainfile(filepath=COCKPIT_OUT)
    print("wrote", COCKPIT_OUT)


if __name__ == "__main__":
    main()
