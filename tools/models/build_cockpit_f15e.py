# Builds the F-15E Strike Eagle pilot's (front) cockpit master
# (assets-src/blend/cockpit_f15e.blend) from the panel layout, with parts of the F-117A's modern
# cockpit:
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_f15e.py -- \
#       assets-src/blend/cockpit_f15e_layout.json assets-src/blend/cockpit_f15e.blend
# then tools/models/export.sh cockpit_f15e. The layout JSON is written by
# `UPDATE_LAYOUT=1 cargo test layout_files` from `PanelLayout::f15e`
# (src/cockpit3d/f15e_layout.rs).
#
# After the DCS F-15E's pilot's cockpit (the DCS F-15E guide's p20-26, p35-51 and the user's
# eye view ~/f15e_review/refs/pilot.png, matched from the eye): laid out in the exterior's frame
# (tools/models/aircraft.py `f15(strike=True)`: x right of the centre line, s aft of the
# radome's tip, z up, metres) round the pilot's eye (`AircraftSpec::eye`, src/aircraft.rs) at
# (0, 4.70, 1.45), 0.55 m behind the windscreen's bow at its top. Life size (the F-117A's
# cockpit is built larger than life: its kept parts are scaled down by F117_SCALE about the
# eye).
#
# The panel (src/cockpit3d/f15e_layout.rs) is one flat plate leaning back a little: the two
# MPDs either side of the UFC, the fire panel and the hydraulic indicators outboard of them,
# under them the MPCD, the standby instruments, the EMD and FUEL QTY, all on the one plane;
# only the up-front control stands out of it, a box upright under the HUD. The glare shield
# is a black hood over the panel's top and round its sides; the HUD's combiner stands on its
# body on top of the UFC. The windscreen's bow arch comes down from over the HUD to the sills beside
# the seat, raked, heavy and close (the exterior's own frames are cut away round the cockpit,
# `CockpitView::cut`), the rear view mirror at its top, the standby compass hanging
# from it right of the HUD; the canopy's rails along the sills, its arch between the seats
# behind the pilot. Behind the seat the back seat's panel, hood and seat (plain shapes: its own
# cockpit is cockpit_f15e_wso).
#
# Kept, with their materials and control properties: the seat with the ejection handle, the
# stick (a centre stick raised on a shaft), the throttle with its rails on the left console,
# the gear handle, the HUD glass (reshaped into the combiner), the approach indexer and the
# flood lamps.
#
# Blender frame: eye at the origin, x right, y forward, z up, metres. A control's face points
# along its local -Y (towards the pilot), local Z is up the panel.
import json
import math
import os
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Quaternion, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cold_panels  # noqa: E402
import instrument_ref  # noqa: E402

layout_path, out = sys.argv[sys.argv.index("--") + 1:][:2]
layout = json.load(open(layout_path))
INSTRUMENTS = instrument_ref.of_layout(layout)
root = bpy.data.objects["cockpit"]

F117_SCALE = 1.4706
# The pilot's eye (x, s, z) and the back seat's.
EYE = (0.0, 4.70, 1.45)
WSO_EYE = (0.0, 6.50, 1.55)


def C(x, s, z):
    """A point of the cabin (x right of the centre line, s aft of the radome's tip, z up) in the
    eye's frame."""
    return Vector((x - EYE[0], EYE[1] - s, z - EYE[2]))


def S_(y):
    """The cabin's s of an eye frame y."""
    return EYE[1] - y


# --- the glass (tools/models/aircraft.py F15E_CANOPY, FA18E_GLASS, F15E_FRAMES): (s, sill z, half
# width at the sill, top), the section's shape (share of the height, of the half width)
CANOPY = [(3.10, 1.04, 0.12, 1.07), (3.45, 0.99, 0.36, 1.27), (3.80, 1.00, 0.43, 1.45), (4.15, 1.03, 0.46, 1.64),
          (4.70, 1.07, 0.47, 1.83), (5.26, 1.11, 0.47, 1.90), (5.75, 1.157, 0.47, 1.92), (6.30, 1.20, 0.46, 1.90),
          (6.80, 1.25, 0.44, 1.82), (7.20, 1.27, 0.416, 1.68), (7.47, 1.28, 0.40, 1.52)]
GLASS = [(0.0, 1.0), (0.25, 0.99), (0.45, 0.95), (0.62, 0.86), (0.76, 0.74), (0.87, 0.58), (0.95, 0.35), (1.0, 0.0)]


def interp(table, x):
    for a, b in zip(table, table[1:]):
        if x <= b[0]:
            t = min(max((x - a[0]) / (b[0] - a[0]), 0.0), 1.0)
            return tuple(p + (q - p) * t for p, q in zip(a[1:], b[1:]))
    return tuple(table[-1][1:])


def canopy(s):
    """(sill z, half width at the sill, top z) of the glass at s."""
    return interp(CANOPY, s)


def section(s):
    """The glass's section at s: the right half (x, z) from the sill up to the top."""
    sill, hw, top = canopy(s)
    return [(hw * w, sill + (top - sill) * t) for t, w in GLASS]


def glass_half(s, z):
    """The glass's half width at height z at s (0 over its top)."""
    pts = section(s)
    if z <= pts[0][1]:
        return pts[0][0]
    for (x0, z0), (x1, z1) in zip(pts, pts[1:]):
        if z0 <= z <= z1:
            return x0 + (x1 - x0) * ((z - z0) / (z1 - z0) if z1 > z0 else 1.0)
    return 0.0


def glass_z(s, x):
    """The glass's height at s where it is x from the centre line (its sill where wider)."""
    pts = section(s)
    x = abs(x)
    if x >= pts[0][0]:
        return pts[0][1]
    for (x0, z0), (x1, z1) in zip(pts, pts[1:]):
        if x1 <= x <= x0:
            return z0 + (z1 - z0) * ((x0 - x) / (x0 - x1) if x0 > x1 else 1.0)
    return pts[-1][1]


# --- the panel's planes (src/cockpit3d/f15e_layout.rs): layout mm, u right, v down
UFC_HALF = 107.0
UFC_BOTTOM = 66.0
UFC_TOP = -168.0
LOWER_TOP = 94.0
WING = 312.0
WING_OUT = 384.0
RIGHT = Vector((1.0, 0.0, 0.0))


class Plane:
    """A flat part of the panel: layout v0 on the centre line at `origin`, leaning `tilt`
    degrees back (its top away from the pilot)."""

    def __init__(self, origin, tilt, v0=0.0):
        t = math.radians(tilt)
        self.origin, self.v0 = origin, v0
        self.up = Vector((0.0, math.sin(t), math.cos(t)))
        self.normal = Vector((0.0, -math.cos(t), math.sin(t)))
        self.rot = Matrix((RIGHT, -self.normal, self.up)).transposed().to_quaternion()

    def point(self, u, v, offset=0.0):
        return self.origin + RIGHT * (u / 1000) - self.up * ((v - self.v0) / 1000) + self.normal * offset


class Wing:
    """A side panel folded `angle` degrees towards the pilot about the main plane's line at
    layout u `side * u0`: layout points outboard of it lie on it."""

    def __init__(self, main, side, u0, angle):
        a = math.radians(angle)
        self.main, self.side, self.u0 = main, side, u0
        self.out = RIGHT * side * math.cos(a) + main.normal * math.sin(a)
        self.up = main.up
        self.normal = main.normal * math.cos(a) - RIGHT * side * math.sin(a)
        self.rot = Matrix((self.out * side, -self.normal, self.up)).transposed().to_quaternion()

    def point(self, u, v, offset=0.0):
        hinge = self.main.point(self.side * self.u0, v)
        return hinge + self.out * ((abs(u) - self.u0) / 1000) + self.normal * offset


# The UFC upright, its foot 0.41 m under the eye 0.558 m ahead; the panel's one plane 0.08 m
# behind the UFC's foot, leaning back 15 degrees (the MPDs' middle then 0.655 m ahead of the
# eye, 0.346 m under it; the UFC's top 0.14 m proud of the panel, as in photographs). Its
# upper and lower parts and the outboard parts beside the MPDs (UPPER, LOWER, WINGS: the
# layout's regions) all lie on it.
UFC = Plane(Vector((0.0, 0.558, -0.410)), 3.0, UFC_BOTTOM)
PANEL = Plane(Vector((0.0, 0.638, -0.410)), 15.0, UFC_BOTTOM)
UPPER = LOWER = PANEL
WINGS = {s: Wing(PANEL, s, WING, 0.0) for s in (-1, 1)}
# The lower part's outline (the right half: the knee
# wells either side of the pedestal under the MPCD).
LOWER_OUTLINE = [(425.0, LOWER_TOP), (425.0, 282.0), (212.0, 282.0), (212.0, 236.0), (82.0, 236.0), (82.0, 420.0)]
LOWER_OUTLINE_L = [(-425.0, LOWER_TOP), (-425.0, 292.0), (-250.0, 292.0), (-250.0, 236.0), (-82.0, 236.0), (-82.0, 420.0)]


class ConsoleTop:
    """A console's flat top read looking forward (the cold start panels, `cold::strike_eagle`):
    layout x across it from its middle at `side` * CONSOLE_MID, y aft from its front."""

    MID = 3500.0

    def __init__(self, side):
        self.side = side
        self.rot = Matrix((RIGHT, Vector((0.0, 0.0, -1.0)), Vector((0.0, 1.0, 0.0)))).transposed().to_quaternion()

    def point(self, u, v, offset=0.0):
        x = self.side * (CONSOLE[0] + CONSOLE[1]) / 2 + (u - self.side * self.MID) / 1000
        return C(x, CONSOLE[2] + v / 1000, CONSOLE[4] + 0.004 + offset)


CONSOLE_TOPS = {s: ConsoleTop(s) for s in (-1, 1)}
CONSOLE_U = 3000.0


def plane_at(u, v):
    """The plane a layout point lies on."""
    if abs(u) >= CONSOLE_U:
        return CONSOLE_TOPS[1 if u > 0 else -1]
    if abs(u) <= UFC_HALF and UFC_TOP <= v < UFC_BOTTOM:
        return UFC
    if v >= LOWER_TOP:
        return LOWER
    if abs(u) > WING:
        return WINGS[1 if u > 0 else -1]
    return UPPER


def point(u, v, offset=0.0):
    return plane_at(u, v).point(u, v, offset)


def rotation(u, v):
    return plane_at(u, v).rot


def centre(r):
    x, y, w, h = r
    return x + w / 2.0, y + h / 2.0


def rect_point(r, offset=0.0):
    return point(*centre(r), offset)


def rect_rotation(r):
    return rotation(*centre(r))


# The glare shield's hood: its lip (the right half (x, z) in the eye frame, from the middle over
# the UFC out and down its cheek to the lower part.s top), a little further ahead outboard.
LIP = [(0.0, -0.170), (0.12, -0.170), (0.20, -0.166), (0.26, -0.170), (0.30, -0.185), (0.335, -0.215),
       (0.362, -0.258), (0.382, -0.31), (0.396, -0.37), (0.405, -0.425)]
LIP_Y = (0.556, 0.060)
# The panel's top (layout v): just under the hood's lip in the middle.
UPPER_TOP = PANEL.v0 - (LIP[0][1] - 0.012 - PANEL.origin.z) / PANEL.up.z * 1000
HOOD_FRONT = 0.90
HOOD_T = 0.022
# The HUD's combiner: HUD_Y ahead of the eye, its half width, bottom and top off the eye, its
# clipped top corners (share of the half width, of the height); its body on the UFC.
HUD_Y = 0.585
HUD_GLASS = (0.142, -0.140, 0.046)
HUD_CLIP = (0.30, 0.17)
HUD_BAR = 0.008
# The windscreen's bow: an arch over the glass from its sills (s 4.34) raked forward to its top
# (s 4.15, the exterior's), WIDTH along the cabin and DEPTH in from the glass; the canopy's
# arch between the seats (the exterior's) and its back edge.
BOW = (4.34, 4.15, 0.045, 0.032)
MID_FRAME = (5.75, 5.75, 0.050, 0.035)
AFT_FRAME = (7.41, 7.41, 0.060, 0.035)
# The tub: the floor, the walls WALL_IN inside the glass's sill from the hood back to the back
# seat's aft bulkhead, the consoles (inner, outer x, s from, to, top z).
FLOOR = 0.45
WALL_IN = 0.03
TUB = (3.75, 7.55)
CONSOLE = (0.22, 0.43, 4.30, 5.32, 0.804)
WSO_CONSOLE = (0.22, 0.41, 6.15, 7.10, 0.93)
WSO_FLOOR = 0.62
# The seat's cushion top under the eye, the stick's pivot on the floor, the throttle's travel
# and how far forward of the kept handle its idle stop is (the quadrant along the console's
# front half, as in photographs: idle beside the cushion's front, full near the console's front).
SEAT_TOP = -0.80
STICK = (0.36, 0.36)
THROTTLE_TRAVEL = 0.17
THROTTLE_FORWARD = 0.10
ROUND = 16
KNOB = 8
PLATE = 0.004

# --- keep, drop
KEEP = (
    "seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_", "stick", "throttle",
    "black_549", "metal_550", "metal_551", "hud_glass", "approach", "lamp", "control_Action_Gear_.001",
)
SEAT = ("seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_")
RAILS = ("black_549", "metal_550", "metal_551")


def drop(o):
    for c in list(o.children):
        drop(c)
    bpy.data.objects.remove(o, do_unlink=True)


for o in list(root.children):
    if not o.name.startswith(KEEP):
        drop(o)
old = set(root.children)
SIZE_PROPS = ("height", "travel", "grip")
scaled = set()


def scale(o, k):
    o.location = o.location * k
    if o.type == "MESH" and o.data.name not in scaled:
        o.data.transform(Matrix.Scale(k, 4))
        scaled.add(o.data.name)
    for p in SIZE_PROPS:
        if p in o.keys():
            o[p] = o[p] * k
    if "half" in o.keys():
        o["half"] = [h * k for h in o["half"]]
    for c in o.children:
        scale(c, k)


for o in old:
    scale(o, 1.0 / F117_SCALE)
objs = {o.name: o for o in root.children}

# --- materials
mats = bpy.data.materials


def material(name, like):
    m = mats.get(name)
    if m is None:
        m = mats[like].copy()
        m.name = name
    return m


def coloured(name, like, rgb, roughness=None, metallic=None):
    """A material of its own colour (not a shared one: the game takes its look from the model)."""
    m = material(name, like)
    m.diffuse_color = (*rgb, 1.0)
    for nd in m.node_tree.nodes if m.use_nodes else ():
        if nd.type == "BSDF_PRINCIPLED":
            nd.inputs["Base Color"].default_value = m.diffuse_color
            if roughness is not None:
                nd.inputs["Roughness"].default_value = roughness
            if metallic is not None:
                nd.inputs["Metallic"].default_value = metallic
    return m


for n, like in (("ded", "adi"), ("trackcam_left", "trackcam"), ("trackcam_third", "trackcam"), ("screen_third", "screen_left")):
    material(n, like)
coloured("red", "yellow", (0.55, 0.04, 0.03))
coloured("orange", "yellow", (0.80, 0.30, 0.03), 0.5)
coloured("white", "yellow", (0.80, 0.80, 0.76))
# The F-15E's light grey panels and walls, its black instrument plates and glare shield, the
# arch's dark grey metal, the mirrors' glass.
coloured("panel_f15", "panel_grey", (0.42, 0.44, 0.46), 0.75)
coloured("plate_f15", "panel_grey", (0.030, 0.031, 0.034), 0.8)
coloured("shield", "panel_grey", (0.012, 0.012, 0.014), 0.85)
coloured("arch", "panel_grey", (0.07, 0.072, 0.075), 0.55, 0.3)
coloured("mirror", "yellow", (0.30, 0.34, 0.38), 0.08, 0.9)
coloured("hose", "panel_grey", (0.16, 0.10, 0.14), 0.9)


# --- building blocks
def quat(rot):
    return rot if isinstance(rot, Quaternion) else rot.to_quaternion()


def mesh_object(name, mesh, loc, rot=Euler((0, 0, 0)), parent=root, props=None):
    o = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(o)
    o.parent = parent
    o.rotation_mode = "QUATERNION"
    o.location = loc
    o.rotation_quaternion = quat(rot)
    for k, v in (props or {}).items():
        o[k] = v
    return o


def empty(name, loc, rot=Euler((0, 0, 0)), parent=root, props=None):
    o = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(o)
    o.parent = parent
    o.rotation_mode = "QUATERNION"
    o.location = loc
    o.rotation_quaternion = quat(rot)
    for k, v in (props or {}).items():
        o[k] = v
    return o


def finish(name, bm, mat, smooth=False):
    """The mesh of a bmesh (freed), with flat UVs where it has none."""
    me = bpy.data.meshes.new(name)
    bm.loops.layers.uv.verify()
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats[mat])
    if smooth:
        for p in me.polygons:
            p.use_smooth = True
    return me


def box_mesh(name, size, mat, centre=(0.0, 0.0, 0.0), rot=None):
    bm = bmesh.new()
    m = Matrix.Translation(centre) @ (rot.to_matrix().to_4x4() if rot is not None else Matrix.Identity(4)) @ Matrix.Diagonal((*size, 1.0))
    bmesh.ops.create_cube(bm, size=1.0, matrix=m)
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for i, l in enumerate(f.loops):
            l[uv].uv = ((0, 0), (1, 0), (1, 1), (0, 1))[i % 4]
    return finish(name, bm, mat)


def quad_mesh(name, w, h, mat, y=0.0):
    """A quad in the local XZ plane at local y (faces -Y), UVs 0..1 with (0, 0) bottom left."""
    me = bpy.data.meshes.new(name)
    v = [(-w / 2, y, -h / 2), (w / 2, y, -h / 2), (w / 2, y, h / 2), (-w / 2, y, h / 2)]
    me.from_pydata(v, [], [(0, 1, 2, 3)])
    uv = me.uv_layers.new()
    for i, d in enumerate(uv.data):
        d.uv = ((0, 0), (1, 0), (1, 1), (0, 1))[i]
    me.materials.append(mats[mat])
    return me


def disc_mesh(name, r, mat, y=0.0, n=ROUND):
    """An n-gon in the local XZ plane at local y (faces -Y)."""
    me = bpy.data.meshes.new(name)
    v, uvs = [], []
    for i in range(n):
        a = 2 * math.pi * i / n
        v.append((r * math.cos(a), y, r * math.sin(a)))
        uvs.append((0.5 + 0.5 * math.cos(a), 0.5 + 0.5 * math.sin(a)))
    me.from_pydata(v, [], [tuple(range(n))])
    uv = me.uv_layers.new()
    for i, d in enumerate(uv.data):
        d.uv = uvs[i]
    me.materials.append(mats[mat])
    return me


def cylinder_mesh(name, r, h, mat, axis="-Y", centre=(0.0, 0.0, 0.0), n=KNOB):
    """A closed cylinder of radius r and height h from `centre` along `axis` (local)."""
    bm = bmesh.new()
    rot = {"Z": Matrix.Identity(4), "-Y": Matrix.Rotation(math.radians(90.0), 4, "X")}[axis]
    m = Matrix.Translation(centre) @ rot @ Matrix.Translation((0.0, 0.0, h / 2))
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=n, radius1=r, radius2=r, depth=h, matrix=m)
    return finish(name, bm, mat)


def box(name, mat, centre, size, rot=Euler((0, 0, 0)), parent=root):
    return mesh_object(name, box_mesh(name, size, mat), centre, rot, parent=parent)


def cbox(mat, x, s, z):
    """A box between two corners of the cabin: (x0, x1), (s0, s1), (z0, z1)."""
    a, b = C(x[0], s[0], z[0]), C(x[1], s[1], z[1])
    return box(mat, mat, (a + b) / 2, (abs(b.x - a.x), abs(b.y - a.y), abs(b.z - a.z)))


def loft(name, mat, sections, closed=True, caps=True, smooth=False):
    """A solid through equal-length outlines (lists of points): closed round each outline,
    capped at both ends."""
    bm = bmesh.new()
    rings = [[bm.verts.new(p) for p in sec] for sec in sections]
    n = len(rings[0])
    for a, b in zip(rings, rings[1:]):
        for i in range(n if closed else n - 1):
            j = (i + 1) % n
            bm.faces.new((a[i], a[j], b[j], b[i]))
    if caps:
        bm.faces.new(rings[0][::-1])
        bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return mesh_object(name, finish(name, bm, mat, smooth), (0, 0, 0))


def rod(name, a, b, radius, mat, parent=root, n=KNOB):
    """A cylinder from a to b (parent frame)."""
    a, b = Vector(a), Vector(b)
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=n, radius1=radius, radius2=radius, depth=(b - a).length)
    me = finish(name, bm, mat)
    rot = Vector((0, 0, 1)).rotation_difference((b - a).normalized()).to_matrix().to_4x4()
    me.transform(Matrix.Translation((a + b) / 2) @ rot)
    return mesh_object(name, me, (0, 0, 0), parent=parent)


def bar(a, b, size, mat="arch"):
    """A bar of section size (across, deep) from a to b."""
    a, b = Vector(a), Vector(b)
    d = b - a
    me = box_mesh(mat, (size[0], d.length, size[1]), mat)
    rot = Vector((0.0, 1.0, 0.0)).rotation_difference(d.normalized())
    return mesh_object(mat, me, (a + b) / 2, rot)


def prism(name, mat, yz, x0, x1):
    """A convex outline in the y-z plane (m) from x0 to x1."""
    bm = bmesh.new()
    sides = [[bm.verts.new((x, y, z)) for y, z in yz] for x in (x0, x1)]
    bm.faces.new(sides[0])
    bm.faces.new(sides[1][::-1])
    n = len(yz)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((sides[0][i], sides[1][i], sides[1][j], sides[0][j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return mesh_object(name, finish(name, bm, mat), (0, 0, 0))


def slab(name, mat, outline, plane, depth, offset=0.0):
    """A plate on a plane from a layout outline (any simple polygon, mm), `depth` m deep behind
    it, its face `offset` off the plane."""
    bm = bmesh.new()
    front = [bm.verts.new(plane.point(u, v, offset)) for u, v in outline]
    back = [bm.verts.new(plane.point(u, v, offset) - plane.normal * depth) for u, v in outline]
    n = len(outline)
    edges = [bm.edges.new((front[i], front[(i + 1) % n])) for i in range(n)]
    fill = bmesh.ops.triangle_fill(bm, use_beauty=True, use_dissolve=False, edges=edges, normal=plane.normal)
    tris = [f for f in fill["geom"] if isinstance(f, bmesh.types.BMFace)]
    for f in tris:
        f.normal_update()
        if f.normal.dot(plane.normal) < 0:
            f.normal_flip()
    bedges = [bm.edges.new((back[i], back[(i + 1) % n])) for i in range(n)]
    fill = bmesh.ops.triangle_fill(bm, use_beauty=True, use_dissolve=False, edges=bedges, normal=-plane.normal)
    for f in [f for f in fill["geom"] if isinstance(f, bmesh.types.BMFace)]:
        f.normal_update()
        if f.normal.dot(plane.normal) > 0:
            f.normal_flip()
    centre_ = sum((v.co for v in front), Vector()) / n
    for i in range(n):
        j = (i + 1) % n
        f = bm.faces.new((front[i], back[i], back[j], front[j]))
        f.normal_update()
        mid = (front[i].co + front[j].co) / 2
        if f.normal.dot(mid - centre_) < 0:
            f.normal_flip()
    return mesh_object(name, finish(name, bm, mat), (0, 0, 0))


def panel_box(name, mat, r, raise_m, margin=0.0, base=0.0):
    """A plate from `base` to `base + raise_m` off the panel over the rectangle r (mm) grown by
    `margin` mm."""
    x, y, w, h = r
    c = rect_point(r, base + raise_m / 2)
    return box(name, mat, c, ((w + 2 * margin) / 1000, abs(raise_m), (h + 2 * margin) / 1000), rect_rotation(r))


def plane_box(name, mat, r, d0, d1):
    """A box over the rectangle r (layout mm) from d0 to d1 m off its plane."""
    c = rect_point(r, (d0 + d1) / 2)
    return box(name, mat, c, (r[2] / 1000, abs(d1 - d0), r[3] / 1000), rect_rotation(r))


def frame(mat, outer, inner, d0, d1):
    """A rectangular frame (layout mm, outer and inner rectangles) from d0 to d1 m off the
    panel plane."""
    ox, oy, ow, oh = outer
    ix, iy, iw, ih = inner
    for r in ((ox, oy, ow, iy - oy), (ox, iy + ih, ow, oy + oh - iy - ih), (ox, iy, ix - ox, ih), (ix + iw, iy, ox + ow - ix - iw, ih)):
        plane_box(mat, mat, r, d0, d1)


def knob(u, v, r=0.006, h=0.012, mat="metal", offset=0.0):
    """A round knob standing out of the panel at layout (u, v)."""
    mesh_object(mat, cylinder_mesh(mat, r, h, mat, n=KNOB), point(u, v, offset), rotation(u, v))


def skirt_knob(u, v, r, offset, cap="white"):
    """A pointer knob on a dark skirt (the UFC's, the HUD panel's)."""
    knob(u, v, r + 0.003, 0.003, "dark", offset)
    knob(u, v, r, 0.012, "dark", offset + 0.003)
    rot = rotation(u, v)
    me = box_mesh(cap, (0.0025, 0.002, r * 1.6), cap, (0.0, -0.0153 - offset, 0.0))
    mesh_object(cap, me, point(u, v), rot)


def toggle(u, v, offset=0.0, up=True):
    """A toggle switch: a round base and a lever leaning up or down the panel from its centre."""
    mesh_object("dark", cylinder_mesh("dark", 0.005, 0.004, "dark", n=KNOB), point(u, v, offset), rotation(u, v))
    lean = Matrix.Rotation(math.radians(-35.0 if up else 35.0), 3, "X")
    me = box_mesh("metal", (0.0035, 0.016, 0.0035), "metal", lean @ Vector((0.0, -0.008, 0.0)), lean.to_quaternion())
    mesh_object("metal", me, point(u, v, offset + 0.002), rotation(u, v))
    me = cylinder_mesh("metal", 0.0025, 0.004, "metal", centre=lean @ Vector((0.0, -0.016, 0.0)), n=KNOB)
    mesh_object("metal", me, point(u, v, offset + 0.002), rotation(u, v))


def rocker(u, v, offset, along_v=True):
    """A rocker switch (the MPDs' BRT / CONT, ON / OFF)."""
    w, h = (7.0, 16.0) if along_v else (16.0, 7.0)
    plane_box("black", "black", (u - w / 2, v - h / 2, w, h), offset, offset + 0.004)
    plane_box("panel_grey", "panel_grey", (u - w / 2 + 1.2, v - h / 2 + 1.2, w - 2.4, h - 2.4), offset + 0.004, offset + 0.006)


def screw_at(u, v, offset, r=0.0022):
    mesh_object("metal", cylinder_mesh("metal", r, 0.0012, "metal", n=6), point(u, v, offset), rotation(u, v))


# --- the tub: the floor, the walls up to the glass's sill, the sill rails, the consoles
STATIONS = [TUB[0], 3.95, 4.15, 4.40, 4.70, 5.00, 5.26, 5.50, 5.75, 6.00, 6.30, 6.55, 6.80, 7.00, 7.20, TUB[1]]
cbox("dark", (-0.46, 0.46), (TUB[0], 5.80), (FLOOR - 0.02, FLOOR))
# The bulkhead closing the footwell ahead, up to the glass's sill.
cbox("dark", (-0.46, 0.46), (TUB[0] - 0.02, TUB[0]), (FLOOR - 0.02, canopy(TUB[0])[0]))
cbox("dark", (-0.46, 0.46), (5.80, TUB[1]), (WSO_FLOOR - 0.02, WSO_FLOOR))
cbox("panel_f15", (-0.46, 0.46), (5.78, 5.82), (FLOOR, WSO_FLOOR))
for side in (-1, 1):
    wall, rail = [], []
    for s in STATIONS:
        sill, hw, _ = canopy(s)
        xi = hw - WALL_IN
        wall.append([C(side * a, s, b) for a, b in ((xi, FLOOR - 0.02), (xi, sill - 0.01), (xi + 0.03, sill - 0.01), (xi + 0.03, FLOOR - 0.02))])
        rail.append([C(side * a, s, b) for a, b in ((xi - 0.016, sill - 0.035), (xi - 0.016, sill + 0.006), (xi + 0.03, sill + 0.006), (xi + 0.03, sill - 0.035))])
    loft("panel_f15", "panel_f15", wall)
    loft("arch", "arch", rail)
    # The canopy's frame along the sill over the rail, from the bow back to the aft frame, and
    # the braided hose along it inside.
    edge = []
    for s in STATIONS[1:]:
        sill, hw, _ = canopy(s)
        edge.append([C(side * a, s, b) for a, b in ((hw - 0.045, sill + 0.006), (hw - 0.045, sill + 0.040), (hw - 0.005, sill + 0.050), (hw - 0.005, sill + 0.006))])
    loft("arch", "arch", edge)
    for s0, s1 in zip(STATIONS[2:8], STATIONS[3:9]):
        a_, b_ = canopy(s0), canopy(s1)
        rod("hose", C(side * (a_[1] - 0.052), s0, a_[0] + 0.030), C(side * (b_[1] - 0.052), s1, b_[0] + 0.030), 0.008, "hose", n=6)

# The consoles either side of each seat.
for (xin, xout, s0, s1, top), floor in ((CONSOLE, FLOOR), (WSO_CONSOLE, WSO_FLOOR)):
    for side in (-1, 1):
        x = sorted((side * xin, side * xout))
        cbox("panel_f15", x, (s0, s1), (floor, top))
        cbox("plate_f15", (x[0] + 0.006, x[1] - 0.006), (s0 + 0.01, s1 - 0.01), (top, top + 0.004))
CT = CONSOLE[4] + 0.004


def fitting(c, p):
    """A console fitting at p (on a panel's top): k / K small / large knob, t / T toggle leaning
    forward / back, g red guard, r red button, b a key, w a window."""
    if c in "kK":
        r, h = (0.006, 0.010) if c == "k" else (0.009, 0.013)
        mesh_object("dark", cylinder_mesh("dark", r + 0.003, 0.002, "dark", axis="Z", n=KNOB), p)
        mesh_object("metal", cylinder_mesh("metal", r, h, "metal", axis="Z", n=KNOB), p + Vector((0.0, 0.0, 0.002)))
    elif c in "tT":
        mesh_object("dark", cylinder_mesh("dark", 0.005, 0.004, "dark", axis="Z", n=KNOB), p)
        lean = Euler((math.radians(-30.0 if c == "t" else 30.0), 0.0, 0.0)).to_quaternion()
        mesh_object("metal", box_mesh("metal", (0.004, 0.004, 0.016), "metal", lean @ Vector((0.0, 0.0, 0.008)), lean), p + Vector((0.0, 0.0, 0.003)))
    elif c == "g":
        mesh_object("red", box_mesh("red", (0.013, 0.022, 0.012), "red", (0.0, 0.0, 0.006)), p)
    elif c == "r":
        mesh_object("red", cylinder_mesh("red", 0.005, 0.006, "red", axis="Z", n=KNOB), p)
    elif c == "b":
        mesh_object("dark", box_mesh("dark", (0.011, 0.009, 0.005), "dark", (0.0, 0.0, 0.0025)), p)
    elif c == "w":
        mesh_object("black", box_mesh("black", (0.026, 0.010, 0.002), "black", (0.0, 0.0, 0.001)), p)


def console_panel(x0, x1, s0, s1, top, rows, h=0.006):
    """A plate over x0..x1, s0..s1 (cabin) on a console, its fittings in rows from the front."""
    cbox("plate_f15", (x0, x1), (s0, s1), (top, top + h))
    for i, row in enumerate(rows):
        s = s0 + (s1 - s0) * (i + 0.5) / len(rows)
        for j, c in enumerate(row):
            fitting(c, C(x0 + (x1 - x0) * (j + 0.5) / len(row), s, top + h))


# The pilot's left console (DCS guide p26-33): the fuel, the external lights and the
# miscellaneous panels ahead of the throttle quadrant, the countermeasures and the
# interior lights behind it; the right one (p72-85): the radios, the IFF and the TEWS'
# control panels ahead, the oxygen regulator, the lights and the ECS behind.
console_panel(-0.42, -0.23, 4.92, 5.06, CT, ["kKk", "tttt"])
console_panel(-0.42, -0.23, 5.08, 5.30, CT, ["tgtg", "kkk", "ttt"])
console_panel(0.23, 0.42, 4.38, 4.58, CT, ["ww", "kKKk", "tttt"])
console_panel(0.23, 0.42, 4.60, 4.82, CT, ["bbbbb", "bbbbb", "kk"])
console_panel(0.35, 0.42, 4.84, 5.06, CT, ["k", "t", "k"])
console_panel(0.23, 0.42, 5.21, 5.30, CT, ["kKk"])
# The cold start panels (`cold::strike_eagle`): the engine panel outboard of the throttle, the
# generators and the INS knob's plate on the right console; their plates' bodies (the faces are
# the layout's) and the EMER GEN switch (not a control).
for f in layout["faces"]:
    if f["key"].startswith("Item(ColdPlate(") and abs(f["rect"][0]) >= CONSOLE_U:
        panel_box("black", "black", f["rect"], PLATE)
x, y = next(f["rect"] for f in layout["faces"] if f["key"] == "Item(ColdPlate(F15eElec))")[:2]
toggle(x + 150.0, y + 44.0, PLATE, up=True)
# The back seat's consoles' plates (dressing seen over the pilot's seat).
for side in (-1, 1):
    x = sorted((side * 0.23, side * 0.40))
    console_panel(x[0], x[1], 6.20, 6.60, WSO_CONSOLE[4] + 0.004, ["kKk", "tttt"])
    console_panel(x[0], x[1], 6.65, 7.05, WSO_CONSOLE[4] + 0.004, ["ttt", "kk"])

# --- the panel: its upper part from under the hood down to the lower part's top, outboard of
# the MPDs out to the hood's cheeks
# (Its top under the hood's lip, falling outboard as the lip does.)
def under_lip(x):
    """The layout v on the panel whose point is just under the hood's lip at x (m)."""
    for (x0, z0), (x1, z1) in zip(LIP, LIP[1:]):
        if x0 <= abs(x) <= x1:
            z = z0 + (z1 - z0) * (abs(x) - x0) / (x1 - x0)
            break
    else:
        z = LIP[-1][1]
    return max(UPPER_TOP, PANEL.v0 - (z - 0.012 - PANEL.origin.z) / PANEL.up.z * 1000)


wx = WINGS[1].point(WING_OUT, 0.0).x
slab("panel_f15", "panel_f15", [(-WING, under_lip(WING / 1000)), (-270.0, UPPER_TOP), (270.0, UPPER_TOP), (WING, under_lip(WING / 1000)), (WING, LOWER_TOP), (-WING, LOWER_TOP)], UPPER, 0.14)
for side, wing in WINGS.items():
    slab("panel_f15", "panel_f15", [(side * WING, under_lip(WING / 1000)), (side * WING_OUT, under_lip(wx)), (side * WING_OUT, LOWER_TOP), (side * WING, LOWER_TOP)], wing, 0.10)
# The lower part, its knee wells either side of the pedestal under the MPCD.
outline = [(u, v) for u, v in LOWER_OUTLINE] + [(u, v) for u, v in reversed(LOWER_OUTLINE_L)]
slab("panel_f15", "panel_f15", outline, LOWER, 0.12)
# The knee wall behind the wells down to the floor, the pedestal's sides down to the floor.
for side, outl in ((1, LOWER_OUTLINE), (-1, LOWER_OUTLINE_L)):
    knee_v = outl[3][1]
    a = LOWER.point(side * 82.0, knee_v, -0.12)
    b = LOWER.point(outl[3][0], knee_v, -0.12)
    x0, x1 = sorted((a.x, b.x))
    box("dark", "dark", ((x0 + x1) / 2, a.y + 0.10, (a.z + FLOOR - EYE[2]) / 2), (x1 - x0, 0.02, a.z - (FLOOR - EYE[2])))
    box("dark", "dark", ((x0 + x1) / 2, a.y + 0.05, a.z - 0.01), (x1 - x0, 0.10, 0.02))
# The pedestal under the MPCD down to the floor.
ped = LOWER.point(0.0, 420.0)
box("panel_f15", "panel_f15", (0.0, ped.y + 0.06, (ped.z + FLOOR - EYE[2]) / 2), (0.164, 0.12, ped.z - (FLOOR - EYE[2])))
# Under the outer parts of the panel.s lower part: the panels sloping back to the consoles' fronts.
for side, outl in ((1, LOWER_OUTLINE), (-1, LOWER_OUTLINE_L)):
    low = LOWER.point(outl[1][0], outl[1][1])
    inner = LOWER.point(outl[2][0], outl[2][1])
    front = C(side * CONSOLE[0], CONSOLE[2], CONSOLE[4])
    xs_ = sorted((side * CONSOLE[0], side * (CONSOLE[1] - 0.005)))
    yz = [(low.y, low.z), (front.y, front.z), (front.y, FLOOR - EYE[2]), (low.y + 0.08, FLOOR - EYE[2])]
    prism("panel_f15", "panel_f15", yz, *xs_)

# --- the up-front control: its box standing out of the panel, the HUD's body on top
ufc_tl = UFC.point(-UFC_HALF, UFC_TOP)
ufc_br = UFC.point(UFC_HALF, UFC_BOTTOM)
UFC_DEPTH = 0.17
slab("plate_f15", "plate_f15", [(-UFC_HALF, UFC_TOP), (UFC_HALF, UFC_TOP), (UFC_HALF, UFC_BOTTOM), (-UFC_HALF, UFC_BOTTOM)], UFC, UFC_DEPTH)
# Its bezel: a lip round the face.
for r in ((-UFC_HALF, UFC_TOP, 2 * UFC_HALF, 5.0), (-UFC_HALF, UFC_BOTTOM - 5.0, 2 * UFC_HALF, 5.0), (-UFC_HALF, UFC_TOP, 5.0, UFC_BOTTOM - UFC_TOP), (UFC_HALF - 5.0, UFC_TOP, 5.0, UFC_BOTTOM - UFC_TOP)):
    plane_box("black", "black", r, 0.0, 0.006)
for u, v in ((-100.0, -161.0), (100.0, -161.0), (-100.0, 59.0), (100.0, 59.0)):
    screw_at(u, v, 0.006)
# The HUD's body over it up to the combiner's foot, back to the hood.
hud_lo = ufc_tl.z
hud_hi = HUD_GLASS[1] - 0.002
prism("plate_f15", "plate_f15", [(ufc_tl.y + 0.004, hud_lo), (HUD_Y + 0.17, hud_lo), (HUD_Y + 0.17, hud_hi), (HUD_Y - 0.03, hud_hi), (ufc_tl.y + 0.004, hud_lo + 0.02)], -0.115, 0.115)
# The HUD camera on the body under the combiner's middle.
mesh_object("black", cylinder_mesh("black", 0.012, 0.030, "black", n=12), (0.0, HUD_Y - 0.02, hud_hi + 0.012))
mesh_object("dark", disc_mesh("dark", 0.008, "black"), (0.0, HUD_Y - 0.051, hud_hi + 0.012))

# --- the glare shield: the hood over the panel.s top from its lip forward, round its sides
# down to the lower part; the deck at the glass's sill under it and ahead of it
def lip_y(x):
    return LIP_Y[0] + LIP_Y[1] * (abs(x) / LIP[-1][0]) ** 2


lip = [(-x, z) for x, z in reversed(LIP[1:])] + LIP
secs = []
for i, (x, z) in enumerate(lip):
    # The lip's outward normal in the x-z plane (up over the top, out at the cheeks).
    a = lip[max(i - 1, 0)]
    b = lip[min(i + 1, len(lip) - 1)]
    t = Vector((b[0] - a[0], 0.0, b[1] - a[1])).normalized()
    n = Vector((-t.z, 0.0, t.x))
    if n.z < 0 or (abs(n.z) < 1e-6 and n.x * x < 0):
        n = -n
    y = lip_y(x)
    p = Vector((x, y, z))
    top = p + n * HOOD_T
    # The hood runs forward to HOOD_FRONT, its top falling a little; at the cheeks it stays at
    # the glass's sill.
    fall = 0.05 * max(0.0, n.z)
    secs.append([p, top, Vector((top.x, HOOD_FRONT, top.z - fall)), Vector((p.x, HOOD_FRONT, p.z - fall))])
loft("shield", "shield", secs)
# The hood's front: down from its front edge to the deck.
deck_z = canopy(S_(HOOD_FRONT))[0] - EYE[2] - 0.004
front_top = [s_[2] for s_ in secs]
for a, b in zip(front_top, front_top[1:]):
    if a.z <= deck_z + 0.01 and b.z <= deck_z + 0.01:
        continue
    bm = bmesh.new()
    vs = [bm.verts.new(v) for v in (a, b, Vector((b.x, b.y, deck_z)), Vector((a.x, a.y, deck_z)))]
    f_ = bm.faces.new(vs)
    f_.normal_update()
    if f_.normal.y > 0:
        f_.normal_flip()
    mesh_object("shield", finish("shield", bm, "shield"), (0, 0, 0))
# The deck at the glass's sill from the hood's front forward to the windscreen's foot, out to
# the glass either side.
DECK = [S_(HOOD_FRONT) + 0.01, 3.62, 3.45, 3.28, 3.15]
rows = []
for s in DECK:
    sill, hw, _ = canopy(s)
    z = sill - 0.004
    rows.append([C(-hw + 0.004, s, z), C(hw - 0.004, s, z), C(hw - 0.004, s, z - 0.02), C(-hw + 0.004, s, z - 0.02)])
loft("shield", "shield", rows)
# The cheeks' outsides down to the deck beside the panel.s outboard parts, to the walls.
for side in (-1, 1):
    x0 = side * (LIP[-1][0] + HOOD_T)
    s0 = S_(lip_y(LIP[-1][0]))
    xw = side * (canopy(s0)[1] - 0.004)
    xs_ = sorted((x0, xw))
    cbox("shield", xs_, (S_(HOOD_FRONT), BOW[0]), (canopy(s0)[0] - 0.006, canopy(s0)[0] + 0.004))

# --- the windscreen's bow and the canopy's arches from inside (the exterior's are cut away)


def hoop(s_sill, s_top, width, depth, inset=0.006, n=3, mat="arch"):
    """A frame across the glass from sill to sill just inside it, leaning from s_sill at the
    sills to s_top over the top, `width` m along the cabin and `depth` m deep."""
    ts = [t for t, _ in GLASS]
    right = []
    for i in range(len(ts) - 1):
        for k in range(n):
            right.append(ts[i] + (ts[i + 1] - ts[i]) * k / n)
    right.append(1.0)

    def at(t, ds):
        s = s_sill + (s_top - s_sill) * t + ds
        pts = section(s)
        for (t0, _), (t1, _), p, q in zip(GLASS, GLASS[1:], pts, pts[1:]):
            if t <= t1:
                k = (t - t0) / (t1 - t0)
                return s, p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k
        return s, pts[-1][0], pts[-1][1]

    secs = []
    for ds in (-width / 2, width / 2):
        outer, inner = [], []
        side = [at(t, ds) for t in right]
        loop = side + [(s, -x, z) for s, x, z in reversed(side[:-1])]
        for s, x, z in loop:
            sill = canopy(s)[0]
            d = Vector((x, 0.0, z - (sill + 0.10))).normalized()
            o = Vector((x, 0.0, z)) - d * inset
            q = o - d * depth
            outer.append(C(o.x, s, o.z))
            inner.append(C(q.x, s, q.z))
        secs.append((outer, inner))
    bm = bmesh.new()
    vs = [[[bm.verts.new(p) for p in row] for row in pair] for pair in secs]
    m = len(secs[0][0])
    (fo, fi), (bo, bi) = vs
    for i in range(m - 1):
        for quad in ((fo[i], fo[i + 1], bo[i + 1], bo[i]), (fi[i], bi[i], bi[i + 1], fi[i + 1]),
                     (fo[i], fi[i], fi[i + 1], fo[i + 1]), (bo[i], bo[i + 1], bi[i + 1], bi[i])):
            bm.faces.new(quad)
    for i in (0, m - 1):
        bm.faces.new((fo[i], fi[i], bi[i], bo[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    mesh_object(mat, finish(mat, bm, mat), (0, 0, 0))
    # The frame's middle line on its inner face (for its bolts): (s, x, z) points.
    mid = []
    for t in right:
        s, x, z = at(t, 0.0)
        sill = canopy(s)[0]
        d = Vector((x, 0.0, z - (sill + 0.10))).normalized()
        q = Vector((x, 0.0, z)) - d * (inset + depth)
        mid.append(C(q.x, s, q.z))
    return mid, at


bow_mid, bow_at = hoop(*BOW)
# Its legs: from the glass's sills down the walls to the rails.
for side in (-1, 1):
    sill, hw, _ = canopy(BOW[0])
    cbox("arch", tuple(sorted((side * (hw - 0.01), side * (hw - 0.065)))), (BOW[0] - BOW[2] / 2, BOW[0] + BOW[2] / 2), (sill - 0.16, sill + 0.03))
# Bolts down both sides of its inner face (not over the top, where the mirror is).
for p in bow_mid:
    if abs(p.x) < 0.30:
        continue
    for dz in (0.0,):
        mesh_object("metal", cylinder_mesh("metal", 0.0045, 0.004, "metal", axis="Z", n=6), p, Vector((0, 0, 1)).rotation_difference(-Vector((p.x, 0.0, p.z + 0.30)).normalized()))
# The rear view mirror at its top: a wide dark case on a stalk, the glass towards the pilot.
top_mid = bow_at(1.0, 0.0)


def bow_above(x, y):
    """The bow's inner face over (x, y) (the nearest of its middle line's points)."""
    return min(bow_mid, key=lambda p: abs(p.x - x) + (0.0 if p.z > -0.1 else 1.0))


# (Its place as in the DCS F-15E's eye view: x, ahead, z off the eye, size.)
for (mx, my, mz), (w, h), tilt in (((0.0, 0.50, 0.108), (0.180, 0.056), 12.0),):
    c = Vector((mx, my, mz))
    base = bow_above(mx, my)
    rot = Euler((math.radians(tilt), 0.0, math.atan2(mx, 0.6) * 0.8)).to_quaternion()
    mesh_object("arch", box_mesh("arch", (w + 0.010, 0.022, h + 0.010), "arch"), c, rot)
    mesh_object("mirror", box_mesh("mirror", (w, 0.004, h), "mirror", (0.0, -0.014, 0.0)), c, rot)
    rod("arch", c + Vector((0, 0.010, 0.0)), Vector((base.x, base.y + 0.005, base.z)), 0.007, "arch", n=6)
# The standby compass hanging from the bow right of the HUD: a dark box, its card's window
# towards the pilot; its wire back to the frame.
comp = Vector((0.176, 0.47, 0.060))
cp = bow_above(0.176, 0.47)
box("arch", "arch", comp, (0.062, 0.055, 0.066))
box("black", "black", comp - Vector((0.0, 0.031, 0.0)), (0.044, 0.002, 0.032))
box("white", "white", comp - Vector((0.0, 0.032, 0.0)), (0.030, 0.001, 0.012))
rod("arch", comp + Vector((0.0, 0.01, 0.038)), Vector((cp.x, cp.y, cp.z)), 0.010, "arch", n=6)
rod("hose", comp + Vector((-0.036, 0.0, -0.02)), Vector((0.10, 0.50, 0.13)), 0.0025, "hose", n=4)
# The canopy's handle (a dark grip) hanging from the bow left of the middle mirror.
hp = bow_above(-0.11, 0.50)
rod("arch", Vector((-0.11, 0.50, hp.z + 0.01)), Vector((-0.11, 0.49, 0.075)), 0.016, "arch", n=10)
# The arch between the seats and the canopy's back edge, behind the pilot.
hoop(*MID_FRAME)
hoop(*AFT_FRAME)

# --- behind the pilot's seat: the bulkhead up to the back seat's deck, his panel under its hood,
# his seat (plain shapes; his own cockpit is cockpit_f15e_wso)
WP_S = 5.86
cbox("panel_f15", (-0.40, 0.40), (5.78, 5.82), (FLOOR, 1.10))
for side in (-1, 1):
    cbox("panel_f15", tuple(sorted((side * 0.40, side * 0.16))), (5.70, WP_S), (1.06, 1.10))
cbox("plate_f15", (-0.40, 0.40), (WP_S, WP_S + 0.10), (0.85, 1.16))
cbox("shield", (-0.38, 0.38), (WP_S - 0.02, WP_S + 0.14), (1.16, 1.19))
for x in (-0.25, -0.09, 0.09, 0.25):
    cbox("black", (x - 0.07, x + 0.07), (WP_S - 0.004, WP_S), (0.95, 1.12))

# --- the up-front control's fittings, the HUD panel's, the bezels, plates and displays
scr = layout["screens"]
faces = {f["key"]: f["rect"] for f in layout["faces"]}
# The UFC's display: its frame; the radios' channel knobs (white caps) under its corners, the
# volume knobs and the brightness knob beside the keypad; the HUD panel's BRT knob, the
# DAY / AUTO / NIGHT and BIT, the video's BRT and CONT knobs.
x, y, w, h = scr["ded"]
frame("black", (x - 4.0, y - 4.0, w + 8.0, h + 8.0), (x, y, w, h), 0.0, 0.009)
for u in (-94.0, 94.0):
    knob(u, -54.0, 0.0085, 0.010, "dark", 0.004)
    knob(u, -54.0, 0.0065, 0.016, "white", 0.014)
    skirt_knob(u * 0.92, -22.0, 0.008, 0.004)
skirt_knob(-86.0, 4.0, 0.0065, 0.004)
plane_box("black", "black", (-100.0, 24.0, 200.0, 18.0), 0.002, 0.004)
skirt_knob(-82.0, 33.0, 0.006, 0.006)
toggle(-12.0, 33.0, 0.006, up=False)
mesh_object("dark", cylinder_mesh("dark", 0.004, 0.004, "dark", n=KNOB), point(22.0, 33.0, 0.006), rotation(22.0, 33.0))
skirt_knob(52.0, 33.0, 0.006, 0.006)
skirt_knob(84.0, 33.0, 0.006, 0.006)
plane_box("black", "black", (-100.0, 44.0, 200.0, 18.0), 0.002, 0.004)
# MPD and MPCD bezels: a dark housing round the screen out to its rockers, the screen back in a
# black recess, ridges between the buttons; BRT / CONT rockers low, ON / OFF high on the right,
# the BIT ball top left.
BEZEL = 0.008


def bezel(key, margin, depth):
    x, y, w, h = scr[key]
    hole = (x - 2.0, y - 2.0, w + 4.0, h + 4.0)
    outer = (x - margin, y - margin, w + 2 * margin, h + 2 * margin)
    frame("plate_f15", outer, hole, -depth, BEZEL)
    frame("black", hole, (x - 0.5, y - 0.5, w + 1.0, h + 1.0), 0.0, BEZEL - 0.001)
    plane_box("black", "black", (x, y, w, h), 0.0, 0.0002)
    for u, v in ((outer[0] + 5.0, outer[1] + 5.0), (outer[0] + outer[2] - 5.0, outer[1] + 5.0), (outer[0] + 5.0, outer[1] + outer[3] - 5.0), (outer[0] + outer[2] - 5.0, outer[1] + outer[3] - 5.0)):
        screw_at(u, v, BEZEL)
    for su, sv in ((-1, 1), (1, 1)):
        rocker(x + w / 2 + su * (w / 2 + margin - 9.0), y + h + margin - 13.0, BEZEL)
    rocker(x + w + margin - 9.0, y - margin + 14.0, BEZEL)
    mesh_object("black", disc_mesh("black", 0.002, "black", 0.0), point(x - margin + 9.0, y - margin + 9.0, BEZEL + 0.0005), rotation(x, y))


bezel("left", 25.0, 0.02)
bezel("right", 25.0, 0.02)
bezel("third", 21.0, 0.02)
# The MPDs' and MPCD's screens with the pod's picture behind each.
def screen(mat, r, offset, behind=None):
    if instrument_ref.screen(face, mat, r, max(offset, PLATE + 0.0005)):
        return
    rot = rect_rotation(r)
    mesh_object(mat, quad_mesh(mat, r[2] / 1000, r[3] / 1000, mat), rect_point(r, offset), rot, props={"no_shadow": True})
    if behind:
        mesh_object(behind, quad_mesh(behind, r[2] / 1000, r[3] / 1000, behind), rect_point(r, offset - 0.003), rot, props={"no_shadow": True})


def face(key, r, offset, round=False):
    """An atlas face over the rectangle r (a library instrument in a dial's place)."""
    x, y, w, h = r
    if key in INSTRUMENTS:
        model = INSTRUMENTS[key]
        o = empty("instrument", rect_point(r, offset), rect_rotation(r), props=instrument_ref.props(key, model))
        o.scale = instrument_ref.scale3(model, w, h, key)
        return
    me = quad_mesh("atlas", w / 1000, h / 1000, "atlas")
    mesh_object("atlas", me, rect_point(r, offset), rect_rotation(r), props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})


def highlight(c, hw, hh, height):
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.002
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -height, cz), parent=hl, props={"no_shadow": True})


def control(key, r, offset, effect, kind):
    """A push button: origin on the surface, its face 6 mm out; a dark cap body under the face
    and a highlight frame."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    height, travel = 0.006, 0.004
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rect_rotation(r), props={"control": effect, "kind": kind, "half": [hw, hh], "height": height, "travel": travel})
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    mesh_object("dark", box_mesh("dark", (2 * hw, height - 0.0004, 2 * hh), "dark", (0, -(height - 0.0004) / 2, 0)), (0, 0, 0), parent=moving)
    highlight(c, hw, hh, height)


# (In front of the panel's face, 4 mm deep in the bezel; the pod's picture 3 mm behind.)
screen("screen_left", scr["left"], 0.0035, "trackcam_left")
screen("screen_right", scr["right"], 0.0035, "trackcam")
screen("screen_third", scr["third"], 0.0035, "trackcam_third")
screen("adi", scr["adi"], PLATE + 0.0005)
screen("ded", scr["ded"], 0.0045)
# Plates: black instrument plates on the grey panel (layout mm): the standby instruments' and
# the armament panel's, the clock's and the cabin altimeter's, FUEL QTY's,
# the DTM receptacle's, BRAKEHOLD and the JFS handle's, the caution lights', the fire panel's,
# the hydraulic indicators', the lights over the left MPD, the gear's.
plates = [
    (-246.0, 104.0, 160.0, 108.0),
    (-296.0, 104.0, 48.0, 116.0),
    (79.0, 118.0, 54.0, 102.0),
    (225.0, 129.0, 74.0, 94.0),
    (146.0, 104.0, 120.0, 24.0),
    (212.0, 230.0, 86.0, 38.0),
    (300.0, 136.0, 60.0, 96.0),
    (-375.0, -82.0, 48.0, 114.0),
    (328.0, -72.0, 56.0, 112.0),
    (-262.0, -128.0, 82.0, 28.0),
    (-346.0, 194.0, 86.0, 38.0),
    (-366.0, 144.0, 64.0, 36.0),
]
for r in plates:
    panel_box("plate_f15", "plate_f15", r, PLATE)
    x, y, w, h = r
    for u, v in ((x + 4.0, y + 4.0), (x + w - 4.0, y + 4.0), (x + 4.0, y + h - 4.0), (x + w - 4.0, y + h - 4.0)):
        screw_at(u, v, PLATE)
# The EMD's housing: one bezel round its screen, standing off the panel, a screw in each corner.
x, y, w, h = faces["Item(StrikeEagle(Emd))"]
frame("black", (x - 10.0, y - 10.0, w + 20.0, h + 20.0), (x, y, w, h), 0.0, PLATE + 0.008)
for u, v in ((x - 5.0, y - 5.0), (x + w + 5.0, y - 5.0), (x - 5.0, y + h + 5.0), (x + w + 5.0, y + h + 5.0)):
    screw_at(u, v, PLATE + 0.008)
for f in layout["faces"]:
    key, r = f["key"], f["rect"]
    if f["control"] is None:
        if key.startswith(("Item(Lamp(", "Item(GearLights", "Item(Label(\"FIRE", "Item(Label(\"BURN", "Item(Label(\"EMIS", "Item(Label(\"LASER")):
            x, y, w, h = r
            frame("black", (x - 1.5, y - 1.5, w + 3.0, h + 3.0), (x, y, w, h), PLATE - 0.001, PLATE + 0.003)
        # (A cold start light stands proud of its plate's face.)
        lift = 0.0015 if key.startswith("Item(ColdLight(") else 0.0
        face(key, r, PLATE + 0.0005 + lift, f["round"])
    elif cold_panels.build(globals(), f, PLATE):
        pass
    elif f["kind"] == "osb":
        control(key, r, BEZEL, f["control"], "osb")
    else:
        control(key, r, PLATE if plane_at(*centre(r)) is not UFC else 0.003, f["control"], f["kind"])

# --- dressing: what the layout does not carry
# The armament panel: the jettison selector (a big knob, its red JETT button in the middle),
# MASTER ARM (a guarded toggle).
knob(-272.0, 138.0, 0.013, 0.010, "dark", PLATE)
# The standby attitude indicator's cage knob at its lower right (the A-10's instrument).
knob(-146.0, 153.0, 0.0055, 0.010, "dark", PLATE)
mesh_object("red", cylinder_mesh("red", 0.008, 0.014, "red", n=ROUND), point(-272.0, 138.0, PLATE), rotation(-272.0, 138.0))
toggle(-272.0, 186.0, PLATE, up=False)
plane_box("black", "black", (-282.0, 176.0, 20.0, 4.0), PLATE, PLATE + 0.010)
# EMERG JETT beside the vertical velocity indicator: a striped plate, the big orange button.
u, v = -114.0, 185.0
plane_box("orange", "orange", (u - 22.0, v - 4.0, 44.0, 24.0), PLATE, PLATE + 0.002)
mesh_object("orange", cylinder_mesh("orange", 0.017, 0.016, "orange", n=ROUND), point(u, v - 4.0, PLATE), rotation(u, v))
mesh_object("black", cylinder_mesh("black", 0.019, 0.008, "black", n=ROUND), point(u, v - 4.0, PLATE), rotation(u, v))
# The pitch ratio indicator under the angle of attack (a small dark dial).
mesh_object("black", cylinder_mesh("black", 0.010, 0.006, "black", n=ROUND), point(-225.0, 222.0, PLATE), rotation(-225.0, 222.0))
mesh_object("white", disc_mesh("white", 0.0012, "white", -0.0062), point(-225.0, 222.0, PLATE), rotation(-225.0, 222.0))
# The DTM receptacle's slot.
plane_box("black", "black", (200.0, 116.0, 58.0, 9.0), PLATE, PLATE + 0.003)
# BRAKEHOLD and the JFS handle.
toggle(274.0, 249.0, PLATE)
plane_box("white", "white", (220.0, 238.0, 14.0, 24.0), PLATE, PLATE + 0.016)
# FUEL QTY's surround, the clock's and cabin altimeter's knobs.
# The fire panel's discharge switch on its stripes; the hook switch; the emergency landing gear
# handle (a striped pull handle).
toggle(-350.0, -55.0, PLATE)
toggle(-316.0, 158.0, PLATE, up=True)
u, v = -347.0, 158.0
mesh_object("black", cylinder_mesh("black", 0.008, 0.010, "black", n=KNOB), point(u, v, PLATE), rotation(u, v))
mesh_object("orange", cylinder_mesh("orange", 0.010, 0.030, "orange", n=KNOB), point(u, v, PLATE + 0.010), rotation(u, v))
# The lights over the right MPD's side (two blank, dark).
for v in (-60.0, -45.0):
    pass
# The emergency brake / steering handle under the MPCD; circuit breakers down the pedestal.
u, v = 0.0, 288.0
plane_box("orange", "orange", (u - 26.0, v - 10.0, 52.0, 8.0), PLATE, PLATE + 0.002)
bar(point(u - 18.0, v, PLATE + 0.012), point(u + 18.0, v, PLATE + 0.012), (0.010, 0.010), "orange")
for side in (-1, 1):
    bar(point(side * 18.0, v, PLATE), point(side * 18.0, v, PLATE + 0.012), (0.006, 0.006), "metal")
for k in range(6):
    for side in (-1, 1):
        mesh_object("black", cylinder_mesh("black", 0.004, 0.008, "black", n=6), point(side * 40.0, 316.0 + 17.0 * k, PLATE), rotation(0.0, 316.0))
mesh_object("white", cylinder_mesh("white", 0.011, 0.010, "white", n=ROUND), point(60.0, 284.0, PLATE), rotation(60.0, 284.0))

# --- the kept parts
# Seat: its cushion's top at SEAT_TOP under the eye, on a pedestal from the floor; a copy
# (still) in the back seat.
seat = [o for o in old if o.name.startswith(SEAT)]
bpy.context.view_layer.update()
cushion = min((o for o in seat if o.name.startswith("cushion_")), key=lambda o: o.location.z)
cushion_top = max((cushion.matrix_world @ v.co).z for v in cushion.data.vertices)
for o in seat:
    o.location.z += SEAT_TOP - cushion_top
    o.location.y += 0.04
bpy.context.view_layer.update()
bottom = min((o.matrix_world @ v.co).z for o in seat if o.type == "MESH" for v in o.data.vertices)
box("dark", "dark", (0.0, -0.04, (bottom + FLOOR - EYE[2]) / 2), (0.36, 0.40, bottom - (FLOOR - EYE[2])))
to_wso = C(*WSO_EYE)
for o in seat:
    if o.type == "MESH":
        c = o.copy()
        bpy.context.scene.collection.objects.link(c)
        c.parent = root
        c.location = o.location + to_wso
box("dark", "dark", (0.0, to_wso.y - 0.04, (bottom + to_wso.z + WSO_FLOOR - EYE[2]) / 2), (0.36, 0.40, bottom + to_wso.z - (WSO_FLOOR - EYE[2])))
# Centre stick: pivot on the floor, the grip raised on a shaft, a boot at its foot.
stick = objs["stick"]
pivot = Vector((0.0, STICK[0], FLOOR - EYE[2] + 0.01))
stick.location = pivot
for c in stick.children:
    c.location.z += STICK[1]
stick["grip"] = float(stick["grip"]) + STICK[1]
rod("metal", (0, 0, 0), (0, 0, STICK[1] + 0.02), 0.011, "metal", stick)
rod("rubber", pivot, pivot + Vector((0, 0, 0.07)), 0.045, "rubber")
box("dark", "dark", pivot + Vector((0.0, 0.0, -0.004)), (0.14, 0.14, 0.008))
# Throttle: the kept handle on the left console, its travel lengthened to THROTTLE_TRAVEL, its
# rails along it.
throttle = objs["throttle"]
full = objs["throttle_full"]
throttle.location.y += THROTTLE_FORWARD
full.location = throttle.location + Vector((0.0, THROTTLE_TRAVEL, 0.0))
y0, y1 = throttle.location.y - 0.03, full.location.y + 0.03
for n in RAILS:
    o = objs[n]
    o.data = o.data.copy()
    vs = [v.co.y for v in o.data.vertices]
    k = (y1 - y0) / (max(vs) - min(vs))
    o.data.transform(Matrix.Diagonal((1.0, k, 1.0, 1.0)))
    o.location.y = (y0 + y1) / 2
# The gear handle on the panel low on the left beside the gear lights.
g = objs["control_Action_Gear_.001"]
g.location = point(-322.0, 240.0, PLATE)
g.rotation_mode = "QUATERNION"
g.rotation_quaternion = rotation(-322.0, 240.0)
# HUD glass: the combiner over the body, its outline clipped at the top corners, with the kept
# mesh's picture mapping; its frame: posts up its sides and a bar over the top.
hud = next(o for o in old if o.name.startswith("hud_glass"))
me = hud.data
xs_ = [v.co.x for v in me.vertices]
zs_ = [v.co.z for v in me.vertices]
uvs = me.uv_layers.active.data if me.uv_layers.active else None
corner = {}
for l in me.loops if uvs else ():
    co = me.vertices[l.vertex_index].co
    corner[(co.x > (min(xs_) + max(xs_)) / 2, co.z > (min(zs_) + max(zs_)) / 2)] = uvs[l.index].uv.copy()
facing = sum((pl.normal.y for pl in me.polygons), 0.0)
half_x, glass_lo, glass_hi = HUD_GLASS


def hud_outline():
    cx, cz = half_x * HUD_CLIP[0], (glass_hi - glass_lo) * HUD_CLIP[1]
    return [(-half_x * 0.94, glass_lo), (half_x * 0.94, glass_lo), (half_x, glass_hi - cz), (half_x - cx, glass_hi), (-half_x + cx, glass_hi), (-half_x, glass_hi - cz)]


def hud_uv(x, z):
    tx = (x + half_x) / (2 * half_x)
    tz = (z - glass_lo) / (glass_hi - glass_lo)
    low = corner[(False, False)].lerp(corner[(True, False)], tx)
    high = corner[(False, True)].lerp(corner[(True, True)], tx)
    return low.lerp(high, tz)


bm = bmesh.new()
vs = [bm.verts.new((x, HUD_Y, z)) for x, z in hud_outline()]
face_ = bm.faces.new(vs)
face_.normal_update()
if face_.normal.y * facing < 0.0:
    face_.normal_flip()
if uvs:
    uv = bm.loops.layers.uv.new()
    for l in face_.loops:
        l[uv].uv = hud_uv(l.vert.co.x, l.vert.co.z)
bmesh.ops.triangulate(bm, faces=bm.faces[:])
new = bpy.data.meshes.new(me.name)
bm.to_mesh(new)
bm.free()
for m in me.materials:
    new.materials.append(m)
hud.location = (0.0, 0.0, 0.0)
hud.data = new
outline_ = hud_outline()
for a, b in zip(outline_, outline_[1:] + outline_[:1]):
    if a[1] == glass_lo and b[1] == glass_lo:
        continue
    pa = Vector((a[0] + math.copysign(HUD_BAR / 2, a[0]), HUD_Y + 0.004, a[1] + (HUD_BAR / 2 if a[1] > glass_lo else -0.004)))
    pb = Vector((b[0] + math.copysign(HUD_BAR / 2, b[0]), HUD_Y + 0.004, b[1] + (HUD_BAR / 2 if b[1] > glass_lo else -0.004)))
    bar(pa, pb, (HUD_BAR, HUD_BAR), "black")
# The posts' feet on the body.
for sx in (-1, 1):
    bar(Vector((sx * (half_x * 0.94 + HUD_BAR / 2), HUD_Y + 0.004, glass_lo)), Vector((sx * (half_x * 0.94 + HUD_BAR / 2), HUD_Y + 0.004, hud_hi - 0.02)), (HUD_BAR * 1.6, HUD_BAR * 1.6), "black")
# The approach indexer by the combiner's left post, on the body.
ind = next(o for o in old if o.name.startswith("approach"))
ind.location = Vector((-(half_x + 0.030), HUD_Y - 0.01, glass_lo + 0.035))
box("dark", "dark", (ind.location.x, HUD_Y - 0.003, ind.location.z), (0.028, 0.010, 0.068))
box("dark", "dark", (ind.location.x, HUD_Y + 0.01, (ind.location.z - 0.034 + hud_hi) / 2), (0.012, 0.012, ind.location.z - 0.034 - hud_hi + 0.01))
# Flood lamps: either side behind the head, one under the hood's lip.
objs["lamp"].location = Vector((-0.30, -0.10, -0.15))
objs["lamp.001"].location = Vector((0.30, -0.10, -0.15))
objs["lamp.002"].location = Vector((0.0, 0.62, -0.20))

bpy.data.orphans_purge(do_recursive=True)
bpy.context.view_layer.update()
print(f"stick grip {stick['grip']:.3f} m; throttle {tuple(round(c, 3) for c in throttle.location)} -> {tuple(round(c, 3) for c in full.location)}; "
      f"seat bottom {bottom:.3f}; HUD glass y {HUD_Y} z {glass_lo}..{glass_hi}; UFC top {ufc_tl}; bow top {top_mid}")
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
