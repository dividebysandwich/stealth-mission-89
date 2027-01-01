"""Builds the HMMWV M1151's crew stations as the game's cockpit models:

    python tools/models/humvee_dash_faces.py assets-src/textures/humvee
    blender -b --factory-startup --python-exit-code 1 --python tools/models/build_cockpit_humvee.py -- \
        assets/models/cockpit_humvee.glb assets/models/cockpit_humvee_gunner.glb \
        [--source assets-src/blend/humvee_m1151.blend]

Both come from the hand-made model in the source .blend, which is only read: edit the cab and
the turret there, then run this again.

* `cockpit_humvee.glb`: the driver's seat (left front). The cab is the source's collection
  `M1151 Cockpit` as it is (its walls follow the hull), under the turret seen through its ring. Added to it here is what the game
  draws and handles: the Blue Force Tracker's display (AN/UYK-128) in the place of the
  source's plain one (`bft_case`), with the buttons of its pages round it (`src/mfd.rs`
  `CarPage`), and its keyboard; the switch box on the dashboard (the autopilot, the gunner's
  seat, the vision enhancer); the DAGR GPS receiver (AN/PSN-13); the AN/VIC-3 intercom's boxes
  under the roof's edge; the driver's vision enhancer (AN/VAS-5, `vehicle: dve`) folding down
  before the driver. The keys, the display and the GPS receiver's screen are laid out by
  `assets-src/blend/cockpit_humvee_layout.json`, written by `UPDATE_LAYOUT=1 cargo test
  layout_files`. The equipment after TB 9-2320-280-35-14 and photographs of it.
* `cockpit_humvee_gunner.glb`: the gunner's station: the source's turret (`tourelle`,
  `vehicle: turret`) and its M2 (`mitrailleuse`, `vehicle: gun`), with the spade grips, the
  butterfly trigger, the well under the ring and the lever down to the driver's seat on the
  ring (`vehicle: ring`).

The exterior (tools/models/humvee.py) is drawn round them from inside (src/aircraft.rs
`HUMVEE`, its glass left out).

Blender frame: the eye at the origin (the driver's: the source's empty `cockpit`; the
gunner's: `GUNNER_EYE`), x right, y forward, z up, metres. Moving parts carry the `vehicle`
extra (src/cockpit3d/vehicle.rs): their origin is the pivot; the steering wheel, the needles
and the wipers turn about their local -Y (towards the driver in the game's frame: its +Z), the
pedals and the levers about their local X.
"""

import json
import math
import os
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
SOURCE = os.path.join(ROOT, "assets-src", "blend", "humvee_m1151.blend")
TEX = os.path.join(ROOT, "assets-src", "textures", "humvee")
sys.path.insert(0, HERE)

from humvee import GUN_OBJECT, SOURCE_GLASS, TURRET_OBJECT, baked_mesh, in_metres  # noqa: E402

with open(os.path.join(ROOT, "assets-src", "blend", "cockpit_humvee_layout.json")) as f:
    LAYOUT = json.load(f)

# The crew's eyes in the exterior's frame (src/aircraft.rs `HUMVEE`): the driver's is the
# source's empty `cockpit`.
DRIVER_EYE = Vector((-0.602, -0.12, 1.62))
GUNNER_EYE = Vector((0.0, -0.42, 2.47))
# The turret ring's opening (its plate's inner edge), m.
RING_OPENING = 0.46
# The vision enhancer's hinge under the roof before the driver.
DVE_HINGE = (-0.602, 0.590, 1.792)

N = 20  # round parts' sides


# ---------------------------------------------------------------------------------------------
# Materials


def material(name, rgb, rough=0.7, metal=0.0, tex=None, alpha=1.0, emit=None):
    if name in bpy.data.materials:  # the source's own
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    if tex:
        img = bpy.data.images.load(os.path.join(TEX, tex), check_existing=True)
        node = nt.nodes.new("ShaderNodeTexImage")
        node.image = img
        nt.links.new(node.outputs["Color"], bsdf.inputs["Base Color"])
    if alpha < 1.0:
        bsdf.inputs["Alpha"].default_value = alpha
        m.surface_render_method = "BLENDED"
        m.use_backface_culling = False
    if emit:
        bsdf.inputs["Emission Color"].default_value = (*emit, 1.0)
        bsdf.inputs["Emission Strength"].default_value = 1.0
    return m


def lin(c):
    """sRGB 0..255 to linear."""
    def f(v):
        v /= 255.0
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    return tuple(f(v) for v in c)


M = {}


def materials():
    M["black"] = material("black_paint", lin((22, 22, 21)), 0.6)
    M["rubber"] = material("rubber", lin((16, 16, 16)), 0.9)
    M["steel"] = material("steel", lin((120, 120, 118)), 0.45, 0.8)
    M["dark_steel"] = material("dark_steel", lin((52, 52, 50)), 0.5, 0.6)
    M["int_dark"] = material("interior_green_dark", lin((70, 82, 60)), 0.8)
    M["floor"] = material("floor_mat", lin((44, 44, 42)), 0.9, 0.1)
    M["red"] = material("red_paint", lin((150, 24, 20)), 0.5)
    M["glass"] = material("armour_glass", lin((150, 170, 160)), 0.05, 0.0, alpha=0.14)
    # The game's own (src/cockpit3d/model.rs): the display and the camera's picture behind it,
    # the keys' faces on the atlas, the frame round a touched key, the lever's placard.
    for name in ("screen_left", "trackcam_left", "atlas", "highlight", "label_DRIVER"):
        M[name] = material(name, (0.02, 0.02, 0.02), 0.4)
    # The mission equipment's: CARC green, the vision enhancer's picture.
    M["carc"] = material("carc_green", lin((70, 84, 56)), 0.7)
    M["carc_dark"] = material("carc_green_dark", lin((50, 60, 42)), 0.75)
    M["trackcam_dve"] = material("trackcam_dve", (0.02, 0.02, 0.02), 0.4)
    M["dead_screen"] = material("dead_screen", lin((10, 12, 12)), 0.25)
    M["key"] = material("key_grey", lin((48, 48, 46)), 0.7)
    for face in ("vic3_mcs", "vic3_ffcs", "dagr", "bft_keyboard", "dve_strip"):
        M[face] = material("face_" + face, (1, 1, 1), 0.5, tex=face + ".png")


# ---------------------------------------------------------------------------------------------
# Objects


def link(o, parent):
    bpy.context.scene.collection.objects.link(o)
    if parent is not None:
        o.parent = parent
    return o


def empty(name, loc, parent, props=None, rot=(0, 0, 0)):
    o = bpy.data.objects.new(name, None)
    o.location = loc
    o.rotation_euler = Euler(rot)
    for k, v in (props or {}).items():
        o[k] = v
    return link(o, parent)


def mesh(name, bm, mat, parent, loc=(0, 0, 0), rot=(0, 0, 0), props=None):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mat)
    o = bpy.data.objects.new(name, me)
    o.location = loc
    o.rotation_euler = Euler(rot)
    for k, v in (props or {}).items():
        o[k] = v
    return link(o, parent)


def bm_box(size, centre=(0, 0, 0)):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.scale(bm, vec=Vector(size), verts=bm.verts)
    bmesh.ops.translate(bm, vec=Vector(centre), verts=bm.verts)
    return bm


def bm_cyl(r1, r2, depth, n=N, centre=(0, 0, 0), axis="Z"):
    """A cylinder (cone) along `axis` (Z, Y or X) centred on `centre`."""
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=n, radius1=r1, radius2=r2, depth=depth)
    if axis == "Y":
        bmesh.ops.rotate(bm, verts=bm.verts, cent=(0, 0, 0), matrix=Matrix.Rotation(-math.pi / 2, 3, "X"))
    elif axis == "X":
        bmesh.ops.rotate(bm, verts=bm.verts, cent=(0, 0, 0), matrix=Matrix.Rotation(math.pi / 2, 3, "Y"))
    bmesh.ops.translate(bm, vec=Vector(centre), verts=bm.verts)
    return bm


def bm_rod(a, b, r, n=8):
    """A round rod from `a` to `b`."""
    a, b = Vector(a), Vector(b)
    d = b - a
    bm = bm_cyl(r, r, d.length, n)
    q = Vector((0, 0, 1)).rotation_difference(d.normalized())
    bmesh.ops.rotate(bm, verts=bm.verts, cent=(0, 0, 0), matrix=q.to_matrix())
    bmesh.ops.translate(bm, vec=(a + b) / 2, verts=bm.verts)
    return bm


def bm_torus(R, r, n=36, m=8):
    """A ring of radius `R` (tube `r`) in the XZ plane (facing -Y)."""
    bm = bmesh.new()
    rings = []
    for i in range(n):
        a = 2 * math.pi * i / n
        c = Vector((R * math.cos(a), 0, R * math.sin(a)))
        out = Vector((math.cos(a), 0, math.sin(a)))
        rings.append([bm.verts.new(c + out * r * math.cos(2 * math.pi * j / m) + Vector((0, r * math.sin(2 * math.pi * j / m), 0))) for j in range(m)])
    for i in range(n):
        for j in range(m):
            bm.faces.new([rings[i][j], rings[(i + 1) % n][j], rings[(i + 1) % n][(j + 1) % m], rings[i][(j + 1) % m]])
    return bm


def bm_quad(w, h, uv=True):
    """A w x h quad in the XZ plane facing -Y, its UVs 0..1."""
    bm = bmesh.new()
    vs = [bm.verts.new((x, 0, z)) for x, z in ((-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2))]
    f = bm.faces.new(vs)
    if f.normal.y > 0:
        f.normal_flip()
    if uv:
        layer = bm.loops.layers.uv.new("UVMap")
        for loop in f.loops:
            v = loop.vert.co
            loop[layer].uv = (v.x / w + 0.5, v.z / h + 0.5)
    return bm


def bm_disc(r, n=32):
    """A disc of radius r in the XZ plane facing -Y, its UVs over the 0..1 square."""
    bm = bmesh.new()
    vs = [bm.verts.new((r * math.cos(2 * math.pi * k / n), 0, r * math.sin(2 * math.pi * k / n))) for k in range(n)]
    f = bm.faces.new(vs)
    if f.normal.y > 0:
        f.normal_flip()
    layer = bm.loops.layers.uv.new("UVMap")
    for loop in f.loops:
        v = loop.vert.co
        loop[layer].uv = (v.x / (2 * r) + 0.5, v.z / (2 * r) + 0.5)
    return bm


def bm_poly(pts, depth):
    """A slab: the outline `pts` (x, z) in the XZ plane, `depth` along +Y."""
    bm = bmesh.new()
    front = [bm.verts.new((x, 0, z)) for x, z in pts]
    back = [bm.verts.new((x, depth, z)) for x, z in pts]
    bm.faces.new(front)
    bm.faces.new(list(reversed(back)))
    n = len(pts)
    for k in range(n):
        bm.faces.new([front[k], front[(k + 1) % n], back[(k + 1) % n], back[k]])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def bm_tube(points, r, n=6):
    """A cable: a round tube through `points`."""
    pts = [Vector(p) for p in points]
    bm = bmesh.new()
    rings, side = [], None
    for i, p in enumerate(pts):
        t = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        side = side - t * side.dot(t) if side is not None else t.orthogonal()
        side.normalize()
        up = t.cross(side)
        rings.append([bm.verts.new(p + (side * math.cos(a) + up * math.sin(a)) * r) for a in (math.tau * j / n for j in range(n))])
    for a, b in zip(rings, rings[1:]):
        for j in range(n):
            bm.faces.new((a[j], a[(j + 1) % n], b[(j + 1) % n], b[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def sag(a, b, drop, n=8):
    """Points of a cable from `a` to `b` hanging `drop` in its middle."""
    a, b = Vector(a), Vector(b)
    return [a.lerp(b, k / n) - Vector((0, 0, drop * 4 * (k / n) * (1 - k / n))) for k in range(n + 1)]


def coil(a, b, r, turns, n=8):
    """Points of a coiled cord from `a` to `b`."""
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    u = d.orthogonal().normalized()
    v = d.cross(u)
    m = turns * n
    return [a] + [a.lerp(b, k / m) + (u * math.cos(math.tau * k / n) + v * math.sin(math.tau * k / n)) * r for k in range(m + 1)] + [b]


def merge(*bms):
    """One bmesh of several."""
    out = bmesh.new()
    for b in bms:
        me = bpy.data.meshes.new("_tmp")
        b.to_mesh(me)
        b.free()
        out.from_mesh(me)
        bpy.data.meshes.remove(me)
    return out


def key(face, parent, loc):
    """A push button of the layout on `parent` (its panel facing local -Y), its middle at `loc`:
    its face on the atlas 6 mm out, the cap under it, the frame shown while it is touched. It is
    the cockpit's own child: the game takes a control's place in the cockpit's frame
    (`controls::Control::face_hit`)."""
    _, _, w, h = face["rect"]
    hw, hh = w / 2000, h / 2000
    height = 0.006
    name = "key_" + "".join(ch if ch.isalnum() else "_" for ch in face["control"])
    at = parent.matrix_basis @ Vector(loc)
    c = empty(name, at, parent.parent, {"control": face["control"], "kind": face["kind"], "half": [hw, hh], "height": height, "travel": 0.004}, rot=parent.rotation_euler)
    moving = empty(name + "_moving", (0, 0, 0), c, {"moving": True})
    mesh(name + "_face", bm_quad(2 * hw, 2 * hh), M["atlas"], moving, (0, -height, 0), props={"atlas_face": face["key"], "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    depth = height - 0.0004
    mesh(name + "_cap", bm_box((2 * hw, depth, 2 * hh), (0, -depth / 2, 0)), M["black"], moving)
    highlight(name, c, hw, hh, height)


def highlight(name, control, hw, hh, height):
    """The frame shown round a control's face while a VR fingertip touches it."""
    hl = empty(name + "_highlight", (0, 0, 0), control, {"highlight": True})
    t = 0.002
    bars = [bm_box((sx, t, sz), (x, -height, z)) for x, z, sx, sz in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh))]
    mesh(name + "_frame", merge(*bars), M["highlight"], hl, props={"no_shadow": True})


class Station:
    """Places parts given in the exterior's frame (metres) round an eye."""

    def __init__(self, eye, root=None):
        self.eye = eye
        self.root = root or empty("cockpit", (0, 0, 0), None)

    def p(self, x, y, z):
        return Vector((x, y, z)) - self.eye

    def box(self, name, mat, x0, x1, y0, y1, z0, z1, parent=None, rot=None):
        c = self.p((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
        bm = bm_box((x1 - x0, y1 - y0, z1 - z0))
        return mesh(name, bm, mat, parent or self.root, c, rot or (0, 0, 0))

    def cable(self, name, points, r, n=6):
        """A cable through `points` (the exterior's frame)."""
        return mesh(name, bm_tube([self.p(*q) for q in points], r, n), M["rubber"], self.root)

    def at(self, name, bm, mat, x, y, z, rot=(0, 0, 0), parent=None, props=None):
        return mesh(name, bm, mat, parent or self.root, self.p(x, y, z), rot, props)


# ---------------------------------------------------------------------------------------------
# The driver's seat


def switch_box(s):
    """The switch box standing on the dashboard over the cluster, leaning back towards the
    driver: the autopilot, the way up to the turret, the vision enhancer."""
    keys = [f for f in LAYOUT["faces"] if f.get("control") and not f["key"].startswith("Osb(")]
    xs = [f["rect"][0] + f["rect"][2] / 2 for f in keys]
    mid = sum(xs) / len(xs) / 1000
    # (On an empty: the game draws what stands still merged, and nothing under it.)
    box = empty("switches", s.p(-0.394, 0.600, 1.405), s.root, rot=(math.radians(-18), 0, math.radians(-12)))
    mesh("switch_box", bm_box((0.216, 0.045, 0.040), (0, 0.0225, 0.020)), M["key"], box)
    mesh("switch_stand", merge(*(bm_box((0.014, 0.012, 0.075), (x, 0.034, -0.030)) for x in (-0.085, 0.085))), M["dark_steel"], box)
    for f, x in zip(keys, xs):
        key(f, box, (x / 1000 - mid, 0, 0.020))


def bft_display(s):
    """The Blue Force Tracker's display before the tunnel, on the source's arm, turned to the
    driver and leaning back: its case, the raised bezel round the picture and the keys on it,
    ridges between them."""
    # (On an empty, as the switch box.)
    bft = empty("bft", s.p(-0.075, 0.47, 1.385), s.root, rot=(math.radians(-14), 0, math.radians(-26)))
    mesh("bft_case", bm_box((0.318, 0.04, 0.236)), M["carc"], bft)
    # Its back's cooling fins, the bezel's screws, the connectors' column on its left.
    mesh("bft_fins", merge(*(bm_box((0.006, 0.022, 0.200), (-0.130 + k * 0.020, 0.031, 0)) for k in range(14))), M["carc_dark"], bft)
    mesh("bft_screws", merge(*(bm_cyl(0.0045, 0.0045, 0.004, 8, (x, -0.0275, z), "Y") for x in (-0.150, 0.150) for z in (-0.110, 0.110))), M["steel"], bft)
    mesh("bft_connectors", merge(*(bm_cyl(0.013, 0.013, 0.050, 12, (-0.176, 0.004, z)) for z in (-0.070, 0.0, 0.070))), M["dark_steel"], bft)
    mesh("bft_grip", bm_box((0.020, 0.030, 0.216), (-0.167, 0.006, 0)), M["carc_dark"], bft)
    x, y, w, h = LAYOUT["screens"]["left"]
    cx, cy, w, h = x + w / 2, y + h / 2, w / 1000, h / 1000
    front = -0.026
    for bx, bz, bw, bh in ((0, (h + 0.236) / 4, 0.318, (0.236 - h) / 2), (0, -(h + 0.236) / 4, 0.318, (0.236 - h) / 2), ((w + 0.318) / 4, 0, (0.318 - w) / 2, h), (-(w + 0.318) / 4, 0, (0.318 - w) / 2, h)):
        mesh("bft_bezel", bm_box((bw, 0.006, bh), (bx, front + 0.003, bz)), M["carc"], bft)
    mesh("bft_picture", bm_quad(w, h), M["trackcam_left"], bft, (0, -0.0205, 0), props={"no_shadow": True})
    mesh("bft_screen", bm_quad(w, h), M["screen_left"], bft, (0, -0.0235, 0), props={"no_shadow": True})
    for f in LAYOUT["faces"]:
        if f["key"].startswith("Osb("):
            fx, fy, fw, fh = f["rect"]
            key(f, bft, ((fx + fw / 2 - cx) / 1000, front, -(fy + fh / 2 - cy) / 1000))


def bft_keyboard(s):
    """The Blue Force Tracker's keyboard on the tunnel, by the driver's hand."""
    kb = empty("bft_keyboard_mount", s.p(-0.145, 0.17, 1.045), s.root, rot=(math.radians(14), 0, 0))
    mesh("bft_keyboard_case", bm_box((0.300, 0.186, 0.022)), M["carc"], kb)
    mesh("bft_keyboard", bm_quad(0.280, 0.163), M["bft_keyboard"], kb, (0, 0, 0.0116), (math.radians(-90), 0, 0))


def dagr(s):
    """The GPS receiver (AN/PSN-13 DAGR) on its mount over the dashboard's left end, turned to the
    driver, its screen drawn by the game."""
    g = empty("dagr", s.p(-0.900, 0.600, 1.500), s.root, rot=(math.radians(-30), 0, math.radians(22)))
    part = lambda name, bm, mat, loc=(0, 0, 0): mesh(name, bm, mat, g, loc)  # noqa: E731
    w, h = 0.088, 0.160
    outline = [(-0.036, -h / 2), (0.036, -h / 2), (0.042, -0.066), (0.040, -0.010), (w / 2, 0.020), (w / 2, 0.066), (0.036, h / 2), (-0.036, h / 2), (-w / 2, 0.066), (-w / 2, 0.020), (-0.040, -0.010), (-0.042, -0.066)]
    part("dagr_case", bm_poly(outline, 0.036), M["carc_dark"])
    part("dagr_face", bm_quad(0.080, 0.1455), M["dagr"], (0, -0.0006, 0))
    f = next(f for f in LAYOUT["faces"] if f["key"] == "Item(Dagr)")
    fw, fh = f["rect"][2] / 1000, f["rect"][3] / 1000
    mesh("dagr_screen", bm_quad(fw, fh), M["atlas"], g, (0, -0.0014, 0.0315), props={"atlas_face": f["key"], "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    # The vehicle mount: its plate, its lugs and spring plungers, its foot on the shelf.
    part("dagr_mount", merge(bm_box((0.070, 0.006, 0.130), (0, 0.041, -0.005)), bm_box((0.074, 0.040, 0.005), (0, 0.022, -0.083)), *(bm_box((0.004, 0.044, 0.028), (side * 0.047, 0.020, 0.040)) for side in (-1, 1))), M["carc"])
    part("dagr_plungers", merge(*(bm_cyl(0.0065, 0.0065, 0.018, 10, (side * 0.057, 0.014, 0.040), "X") for side in (-1, 1))), M["steel"])
    part("dagr_foot", bm_rod((0, 0.044, -0.030), (0, 0.062, -0.094), 0.012), M["carc_dark"])


def intercom(s):
    """The AN/VIC-3 intercom under the roof's front edge: the master control station over the
    windshield's centre post, a crew station at the driver's and the commander's corners, the
    cable between them."""
    def station(name, face, x, y, z, w, h, d, yaw, knobs):
        o = empty(name, s.p(x, y, z), s.root, rot=(math.radians(16), 0, math.radians(yaw)))
        mesh(name + "_case", merge(bm_box((w, d, h), (0, d / 2, 0)), bm_box((w, 0.022, 0.006), (0, -0.011, h / 2 - 0.003)), *(bm_box((0.005, 0.022, h), (side * (w / 2 - 0.0025), -0.011, 0)) for side in (-1, 1))), M["carc"], o)
        mesh(name + "_lugs", merge(*(bm_box((0.026, 0.008, 0.016), (side * (w / 2 + 0.011), d - 0.004, dz * h * 0.3)) for side in (-1, 1) for dz in (-1, 1))), M["carc_dark"], o)
        fw, fh = w - 0.012, h - 0.010
        mesh(name + "_face", bm_quad(fw, fh), M[face], o, (0, -0.0008, -0.001))
        for u, v, deg in knobs:
            mesh(name + "_knob", merge(bm_cyl(0.0075, 0.0070, 0.008, 12, (0, -0.004, 0), "Y"), bm_box((0.0045, 0.008, 0.017), (0, -0.011, 0))), M["carc"], o, ((u - 0.5) * fw, -0.0008, (0.5 - v) * fh - 0.001), (0, math.radians(deg), 0))
        # The connectors under it.
        n = 5 if w > 0.15 else 2
        mesh(name + "_connectors", merge(*(bm_cyl(0.009, 0.009, 0.020, 10, ((k - (n - 1) / 2) * w / n, d * 0.45, -h / 2 - 0.010)) for k in range(n))), M["dark_steel"], o)

    station("vic3_mcs", "vic3_mcs", 0.0, 0.560, 1.722, 0.190, 0.102, 0.070, -14,
            ((130 / 640, 92 / 340, 0), (130 / 640, 230 / 340, -40), (490 / 640, 224 / 340, 0)))
    ffcs = [(0.26, 0.26, -60), (0.74, 0.26, 0), (0.26, 0.725, 20), (0.74, 0.725, 0)]
    station("vic3_ffcs_driver", "vic3_ffcs", -0.890, 0.560, 1.718, 0.104, 0.100, 0.060, 24, ffcs)
    station("vic3_ffcs_commander", "vic3_ffcs", 0.890, 0.560, 1.718, 0.104, 0.100, 0.060, -40, ffcs)
    for a, b in (((-0.835, 0.612, 1.768), (-0.095, 0.612, 1.768)), ((0.095, 0.612, 1.768), (0.835, 0.612, 1.768))):
        # (Up behind the vision enhancer's hinge, close to the header.)
        up = Vector((0, 0.058, 0.012))
        s.cable("vic3_cable", [a, *sag(Vector(a) + up + Vector((0.06, 0, 0)), Vector(b) + up - Vector((0.06, 0, 0)), 0.003), b], 0.006)
    # Down the centre post behind the display, its marking sleeve.
    down = [(0.040, 0.590, 1.670), (0.035, 0.680, 1.610), (0.035, 0.725, 1.520), (0.035, 0.725, 1.430), (0.035, 0.640, 1.370)]
    s.cable("vic3_radio_cable", down, 0.006)
    s.cable("vic3_sleeve", [Vector(down[1]).lerp(Vector(down[2]), t) for t in (0.2, 0.8)], 0.0068)
    # A headset hung by the commander's station (the driver's window clear).
    c = Vector((0.945, 0.30, 1.560))
    s.at("headset_cups", merge(*(bm_cyl(0.036, 0.032, 0.030, 16, (0, dy, 0), "Y") for dy in (-0.045, 0.045))), M["black"], *c)
    band_pts = [(0, 0.062 * math.cos(a), 0.085 * math.sin(a)) for a in (math.pi * k / 10 for k in range(11))]
    s.cable("headset_band", [c + Vector(q) for q in band_pts], 0.006)
    s.cable("headset_cord", coil(c + Vector((0, 0.045, -0.03)), Vector((0.900, 0.560, 1.655)), 0.008, 12), 0.0022, 4)


def vision_enhancer(s):
    """The driver's vision enhancer (AN/VAS-5): its display hung from the windshield's header
    before the driver, modelled let down (the game folds it up), its picture the game's."""
    hinge = s.p(*DVE_HINGE)
    s.at("dve_bracket", merge(bm_box((0.210, 0.020, 0.012), (0, 0.016, 0.004)), *(bm_cyl(0.008, 0.008, 0.016, 10, (x, 0, 0), "X") for x in (-0.100, 0.100))), M["dark_steel"], *DVE_HINGE)
    d = empty("dve", hinge, s.root, {"vehicle": "dve"})
    w, h, depth = 0.232, 0.166, 0.040
    part = lambda name, bm, mat, loc=(0, 0, 0), rot=(0, 0, 0), props=None: mesh(name, bm, mat, d, loc, rot, props)  # noqa: E731
    mid = -0.012 - h / 2
    part("dve_case", bm_box((w, depth, h), (0, depth / 2 - 0.010, mid)), M["black"])
    part("dve_arms", merge(*(bm_box((0.010, 0.012, 0.030), (x, 0, -0.008)) for x in (-0.085, 0.085))), M["dark_steel"])
    sw, sh = 0.166, 0.1295
    sz = -0.017 - sh / 2
    part("dve_glass", bm_quad(sw, sh), M["dead_screen"], (0, -0.0106, sz))
    part("dve_picture", bm_quad(sw, sh), M["trackcam_dve"], (0, -0.0116, sz), props={"no_shadow": True})
    part("dve_controls", bm_quad(0.200, 0.026), M["dve_strip"], (0, -0.0106, -0.012 - h + 0.0145))
    for k, x in enumerate((90, 250, 400, 560, 720, 870)):
        px = (x / 960 - 0.5) * 0.200
        knob = bm_cyl(0.0055, 0.0050, 0.010, 10, (0, -0.005, 0), "Y") if k > 2 else merge(bm_cyl(0.004, 0.004, 0.004, 8, (0, -0.002, 0), "Y"), bm_rod((0, 0, 0), (0, -0.012, 0.004), 0.002, 6))
        part("dve_knob", knob, M["dark_steel"], (px, -0.0108, -0.012 - h + 0.0075))
    part("dve_back", merge(bm_box((0.150, 0.006, 0.110), (0, depth - 0.008, mid)), *(bm_cyl(0.008, 0.008, 0.016, 10, (x, depth - 0.004, -h + 0.012), "Y") for x in (-0.07, -0.03, 0.03, 0.07))), M["dark_steel"])
    s.cable("dve_cable", [(-0.590, 0.640, 1.785), (-0.640, 0.655, 1.772), (-0.720, 0.630, 1.768), (-0.830, 0.605, 1.762)], 0.005)


def driver(source):
    """The source's cab in metres round the driver's eye, with the game's equipment."""
    bpy.ops.wm.open_mainfile(filepath=source)
    theirs = set(bpy.data.objects)
    root = bpy.data.objects["cockpit"]
    assert (in_metres(root) - DRIVER_EYE).length < 0.002, tuple(in_metres(root))
    # What isn't the cab goes, once the turret seen through the ring is copied.
    others = theirs - set(root.children_recursive) - {root}
    materials()
    turret_parts(Station(DRIVER_EYE, root))
    for o in others:
        bpy.data.objects.remove(o, do_unlink=True)
    root.parent = None
    root.matrix_world = Matrix.Identity(4)
    # (The game's display stands in the plain one's place.)
    for name in ("bft_screen", "bft_case"):
        bpy.data.objects.remove(bpy.data.objects[name], do_unlink=True)
    s = Station(DRIVER_EYE, root)
    switch_box(s)
    bft_display(s)
    bft_keyboard(s)
    dagr(s)
    intercom(s)
    vision_enhancer(s)


# ---------------------------------------------------------------------------------------------
# The gunner's station


def without_glass(ob, name, origin, parent):
    """An object of the source under `parent`, its panes as see-through glass of their own."""
    me = baked_mesh(ob, name, origin, 1.0)
    pane = next((k for k, m in enumerate(me.materials) if m.name == SOURCE_GLASS), None)
    whole = bmesh.new()
    whole.from_mesh(me)
    if pane is not None:
        panes = [f for f in whole.faces if f.material_index == pane]
        for k, f in enumerate(panes):
            glass = bmesh.new()
            glass.faces.new([glass.verts.new(v.co) for v in f.verts])
            mesh("%s_glass_%d" % (name, k + 1), glass, M["glass"], parent, props={"glass": True})
        bmesh.ops.delete(whole, geom=panes, context="FACES")
    whole.to_mesh(me)
    whole.free()
    return link(bpy.data.objects.new(name, me), parent)


# The sand paint in the cockpits' light, which is bluer than the exterior's flat palette.
SAND = ("pal_193", "pal_194", "M1151 - Détails tourelle")
SAND_TINT = (1.0, 0.75, 0.60)


def warm_paint():
    """Multiplies the sand paint's colour and textures by `SAND_TINT`."""
    for name in SAND:
        nt = bpy.data.materials[name].node_tree
        base = nt.nodes["Principled BSDF"].inputs["Base Color"]
        if not base.links:
            base.default_value = (*(c * t for c, t in zip(base.default_value, SAND_TINT)), 1.0)
            continue
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
        mix.inputs["Factor"].default_value = 1.0
        colours = [i for i in mix.inputs if i.type == "RGBA"]
        nt.links.new(base.links[0].from_socket, colours[0])
        colours[1].default_value = (*SAND_TINT, 1.0)
        nt.links.new(next(o for o in mix.outputs if o.type == "RGBA"), base)


def turret_parts(s):
    """The source's turret, turning about the ring's centre (local Z up), and its M2 elevating
    about its trunnion (local X): the empties the game moves."""
    turret_ob, gun_ob = bpy.data.objects[TURRET_OBJECT], bpy.data.objects[GUN_OBJECT]
    ring_at, trunnion_at = in_metres(turret_ob), in_metres(gun_ob)
    turret = empty("turret", ring_at - s.eye, s.root, {"vehicle": "turret"})
    gun = empty("gun", trunnion_at - ring_at, turret, {"vehicle": "gun"})
    warm_paint()
    without_glass(turret_ob, "shields", ring_at, turret)
    without_glass(gun_ob, "m2", trunnion_at, gun)
    return ring_at, turret, gun


def gunner(source):
    bpy.ops.wm.open_mainfile(filepath=source)
    theirs = list(bpy.data.objects)
    materials()
    s = Station(GUNNER_EYE)
    ring_at, turret, gun = turret_parts(s)
    # The M2's back, seen from close: the back plate, the spade grips and the butterfly trigger
    # (from the barrel's axis over the trunnion: x right, y forward, z up).
    g = lambda x, y, z: Vector((x, y, z + 0.097))  # noqa: E731
    mesh("m2_back_plate", bm_box((0.12, 0.03, 0.15), g(0, -0.455, 0.01)), M["dark_steel"], gun)
    for x in (-0.05, 0.05):
        mesh("m2_grip", bm_rod(g(x, -0.555, 0.015), g(x, -0.555, -0.10), 0.015), M["black"], gun)
    mesh("m2_trigger", bm_box((0.06, 0.012, 0.03), g(0, -0.48, -0.04)), M["steel"], gun)
    # Line the hatch down to the platform. Face the walls toward the eye.
    well = bmesh.new()
    rows = []
    for r, z in ((RING_OPENING, 0.0), (RING_OPENING, -0.80), (0.42, -0.88)):
        rows.append([well.verts.new((r * math.cos(a), r * math.sin(a), z))
                     for a in (math.tau * i / 24 for i in range(24))])
    for outer, inner in zip(rows, rows[1:]):
        for i in range(24):
            well.faces.new((outer[i - 1], outer[i], inner[i], inner[i - 1]))
    well.faces.new(rows[-1])
    mesh("hatch_lining", well, M["int_dark"], turret)
    mesh("standing_pad", bm_cyl(0.38, 0.38, 0.025, 16, (0, 0, -0.87)), M["floor"], turret)
    # The lever down to the driver's seat, on the ring right of the gun, facing the gunner: its
    # box with the placard, the red handle on its arm (pushed in). Carried round the ring by the
    # game, not under the turret (src/cockpit3d/vehicle.rs `ring`).
    half, height = (0.060, 0.034), 0.055
    lever = empty("seat_lever", ring_at + Vector((0.325, 0.325, 0.115)) - s.eye, s.root, {"vehicle": "ring", "control": "Console(Seat)", "kind": "cap", "half": list(half), "height": height, "travel": 0.022}, rot=(math.radians(-12), 0, math.radians(-45)))
    mesh("seat_lever_box", bm_box((0.130, 0.040, 0.125), (0, 0.0202, -0.022)), M["dark_steel"], lever)
    mesh("seat_lever_post", bm_box((0.040, 0.030, 0.090), (0, 0.030, -0.115)), M["dark_steel"], lever)
    mesh("seat_lever_placard", bm_quad(0.116, 0.034), M["label_DRIVER"], lever, (0, -0.0006, -0.060), props={"no_shadow": True})
    moving = empty("seat_lever_moving", (0, 0, 0), lever, {"moving": True})
    mesh("seat_lever_arm", bm_rod((0, 0.015, 0), (0, -height + 0.010, 0), 0.008, 10), M["steel"], moving)
    mesh("seat_lever_handle", merge(bm_cyl(0.0125, 0.0125, 0.096, 14, (0, -height + 0.010, 0), "X"), bm_cyl(0.015, 0.015, 0.008, 14, (-0.050, -height + 0.010, 0), "X"), bm_cyl(0.015, 0.015, 0.008, 14, (0.050, -height + 0.010, 0), "X")), M["red"], moving)
    highlight("seat_lever", lever, *half, height)
    for o in theirs:
        bpy.data.objects.remove(o, do_unlink=True)


# ---------------------------------------------------------------------------------------------


def export(path):
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        export_extras=True,
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
        use_visible=False,
        export_animations=False,
        export_apply=False,
    )


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    source = SOURCE
    if "--source" in args:
        source = os.path.abspath(args[args.index("--source") + 1])
    outs = [os.path.abspath(p) for p in args[:2]]
    for build, out in zip((driver, gunner), outs):
        build(source)
        bpy.context.view_layer.update()
        export(out)
        print("%s: %d triangles" % (os.path.basename(out), sum(
            len(p.vertices) - 2 for o in bpy.data.objects if o.type == "MESH" for p in o.data.polygons)))


if __name__ == "__main__":
    main()
