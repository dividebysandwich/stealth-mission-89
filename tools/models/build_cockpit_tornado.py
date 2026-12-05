# Builds the Tornado GR4's two cockpit masters (after the ASSTA display upgrade) from the panel
# layouts, with parts of the F-117A's modern cockpit: the pilot's (front seat)
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_tornado.py -- \
#       assets-src/blend/cockpit_tornado_layout.json assets-src/blend/cockpit_tornado.blend
# and the weapon systems officer's (rear seat)
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_tornado.py -- \
#       assets-src/blend/cockpit_tornado_wso_layout.json assets-src/blend/cockpit_tornado_wso.blend \
#       --seat wso
# then tools/models/export.sh cockpit_tornado cockpit_tornado_wso. The layout JSONs are written by
# `UPDATE_LAYOUT=1 cargo test layout_files` from `PanelLayout::tornado` / `tornado_wso`
# (src/cockpit3d/layout.rs). Each seat's cockpit has its own panel live; the other seat's panel
# is its plate only.
#
# One cabin for both, as the F-14's (tools/models/build_cockpit_f14.py, whose construction this
# follows): the geometry is laid out in the exterior's frame (tools/models/aircraft.py `tornado`:
# x right of the centre line, z up from the fuselage datum, metres; along the fuselage `s` runs
# AFT, the exterior's y negated, so the nose is at s -7.83) and built round the seat's eye
# (`AircraftSpec::eye` / its `gunner_seat`): the pilot's (0, -3.75, 0.95), the weapon systems
# officer's (0, -2.35, 1.00), 1.4 m aft and a little higher. Life size (the F-117A's cockpit is
# built larger than life: its kept parts are scaled down by F117_SCALE about the eye).
#
# Kept, with their materials and control properties: the seat with the ejection handle (copied
# for the other seat), the stick (the pilot's centre stick; in the rear cockpit the hand
# controller on its pedestal on the centre line is the `stick`, a tilt sensing one: `tilt`), the
# gear handle and the five target buttons on the pilot's left knee panel, the HUD glass (the
# pilot's combiner on the glare shield), the approach indexer and the flood lamps. Built here,
# low-poly: the throttle on the pilot's left console (two levers swinging about a pivot sunk in
# the console: the `throttle_full` and `throttle_pivot` anchors); the tub under the one-piece
# canopy (walls up to the glass's sill, the sill rails, the windscreen's arch as the F-14's but
# no framed front pane, the deck behind the rear seat), both instrument panels (the pilot's
# under its glare shield with the HUD; the rear one under a hood), the pilot's knee panels
# sloping down from his panel against the side walls (`PARTS` moves those parts of the flat
# layout there), the consoles, the rudder pedals; on the live panel its displays: the MFDs in
# raised housings with twenty buttons round each (the pod's picture behind the screen), the
# pilot's square attitude and radar warning displays, his round terrain following E-scope and
# HSI, the round instruments in square cases, the tapes, lights and keys.
#
# Blender frame: eye at the origin, x right, y forward, z up, metres. A control's face points
# along its local -Y (towards the crew), local Z is up the panel.
import json
import math
import os
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Quaternion, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import instrument_ref  # noqa: E402

args = sys.argv[sys.argv.index("--") + 1:]
layout_path, out = args[:2]
layout = json.load(open(layout_path))
INSTRUMENTS = instrument_ref.of_layout(layout)
WSO = "--seat" in args and args[args.index("--seat") + 1] == "wso"
root = bpy.data.objects["cockpit"]

F117_SCALE = 1.4706
# The seats' eyes (x, s, z).
PILOT_EYE = (0.0, -3.75, 0.95)
WSO_EYE = (0.0, -2.35, 1.00)
EYE = WSO_EYE if WSO else PILOT_EYE
OTHER_EYE = PILOT_EYE if WSO else WSO_EYE


def C(x, s, z):
    """A point of the cabin (x right of the centre line, s aft, z up) in the eye's frame."""
    return Vector((x - EYE[0], EYE[1] - s, z - EYE[2]))


# The canopy's glass (tools/models/aircraft.py TORNADO_CANOPY, its y negated): (s, sill z, half
# width at the sill, top) and the section's shape, half an ellipse (`f16_arch`): (fraction of
# the height, of the half width).
CANOPY = [(-6.15, 0.33, 0.06, 0.36), (-5.70, 0.44, 0.30, 0.62), (-5.20, 0.49, 0.40, 0.86),
          (-4.70, 0.51, 0.45, 1.08), (-4.10, 0.52, 0.47, 1.24), (-3.40, 0.54, 0.48, 1.30),
          (-2.60, 0.56, 0.48, 1.30), (-1.90, 0.60, 0.44, 1.22), (-1.40, 0.66, 0.38, 1.12)]
GLASS = [(0.0, 1.0), (0.25, 0.968), (0.45, 0.893), (0.62, 0.785), (0.76, 0.650), (0.87, 0.493), (0.95, 0.312),
         (1.0, 0.0)]
# The windscreen's arch: where the ramp of the windscreen ends over the HUD.
BOW_S = -4.66


def interp(table, x):
    """Linear through a table of (x, y...) rows at x."""
    for a, b in zip(table, table[1:]):
        if x <= b[0]:
            t = min(max((x - a[0]) / (b[0] - a[0]), 0.0), 1.0)
            return tuple(p + (q - p) * t for p, q in zip(a[1:], b[1:]))
    return tuple(table[-1][1:])


def canopy(s):
    """(sill z, half width at the sill, top z) of the glass at s."""
    return interp(CANOPY, s)


def glass_half(s, z):
    """The glass's half width at height z at s (0 over its top)."""
    sill, hw, top = canopy(s)
    t = (z - sill) / (top - sill)
    if t <= 0.0:
        return hw
    return hw * interp(GLASS, min(t, 1.0))[0]


# --- the instrument panels: the layout's origin on the centre line, the top leaning away
class Panel:
    def __init__(self, origin, tilt_deg):
        t = math.radians(tilt_deg)
        self.origin = origin
        self.up = Vector((0.0, math.sin(t), math.cos(t)))
        self.normal = Vector((0.0, -math.cos(t), math.sin(t)))
        self.rot = Matrix((RIGHT, -self.normal, self.up)).transposed().to_quaternion()

    def point(self, u, v, offset=0.0):
        """A panel point: layout millimetres (u right, v down), raised `offset` m off it."""
        return self.origin + RIGHT * (u / 1000) - self.up * (v / 1000) + self.normal * offset

    def cabin(self, u, v):
        """A panel point's (s, z) in the cabin."""
        p = self.point(u, v)
        return EYE[1] - p.y, p.z + EYE[2]


class Raised:
    """A part of a panel standing `d` m out of it towards the crew ."""

    def __init__(self, base, d):
        self.base, self.d = base, d
        self.up, self.normal, self.rot = base.up, base.normal, base.rot

    def point(self, u, v, offset=0.0):
        return self.base.point(u, v, offset + self.d)


class Shift:
    """A part of a panel moved over it: layout (u, v) is built at (u + du, v + dv)."""

    def __init__(self, base, du, dv):
        self.base, self.du, self.dv = base, du, dv
        self.up, self.normal, self.rot = base.up, base.normal, base.rot

    def point(self, u, v, offset=0.0):
        return self.base.point(u + self.du, v + self.dv, offset)


class Slope:
    """A knee panel: it leaves the panel along the row v = fold and slopes down towards the
    crew, `angle` degrees off the panel. The layout's rows from v = top on run down it (its
    columns moved du). Its head stands `out` m out of the panel (on a ledge). Canted: turned
    `cant` degrees about its own length to face the centre line, about its edge at u = pivot
    (the side wall's: the inboard edge lies deeper)."""

    def __init__(self, base, top, fold, angle, du=0.0, out=0.0, cant=0.0, pivot=0.0):
        a, c = math.radians(angle), math.radians(cant)
        self.base, self.top, self.fold, self.du, self.out, self.pivot = base, top, fold, du, out, pivot
        self.down = -base.up * math.cos(a) + base.normal * math.sin(a)
        flat = base.normal * math.cos(a) + base.up * math.sin(a)
        side = 1.0 if pivot > 0.0 else -1.0
        self.right = RIGHT * math.cos(c) + flat * (side * math.sin(c))
        self.normal = flat * math.cos(c) - RIGHT * (side * math.sin(c))
        self.up = -self.down
        self.rot = Matrix((self.right, -self.normal, self.up)).transposed().to_quaternion()

    def point(self, u, v, offset=0.0):
        head = self.base.point(self.pivot, self.fold, self.out)
        return head + self.right * ((u + self.du - self.pivot) / 1000) + self.down * ((v - self.top) / 1000) + self.normal * offset


RIGHT = Vector((1.0, 0.0, 0.0))
PILOT_PANEL = Panel(C(0.0, -4.37, 0.45), 15.0)
WSO_PANEL = Panel(C(0.0, -2.90, 0.56), 10.0)
MAIN = WSO_PANEL if WSO else PILOT_PANEL
# The panel the layout's helpers build on (`use` picks a control's).
PANEL = MAIN
# The pilot's knee panels: each a box against its side wall, its head on a ledge KNEE_OUT m out
# of the panel along the row KNEE_FOLD, its face sloping KNEE_PILOT degrees off the panel down
# to the consoles' fronts, KNEE_LEN mm long, and turned KNEE_CANT degrees to face the centre
# line; its inboard edge KNEE_IN mm from the centre line (head, foot), its outboard one on the
# wall (KNEE_WALL). The layout's knee parts (`layout::TORNADO_LEFT_KNEE` / `RIGHT`: left, top,
# width, height) run down them as they are drawn, KNEE_DU mm inboard.
KNEE_PILOT = 33.0
KNEE_CANT = 8.0
KNEE_OUT = 0.085
KNEE_FOLD = -50.0
KNEE_LEN = 300.0
KNEE_IN = (296.0, 288.0)
KNEE_WALL = 425.0
LEFT_KNEE = (-1000.0, 0.0, 120.0, 200.0)
RIGHT_KNEE = (880.0, 0.0, 120.0, 200.0)
KNEE_DU = 578.0


def knee_part(du, side):
    return Slope(MAIN, 0.0, KNEE_FOLD, KNEE_PILOT, du, KNEE_OUT, KNEE_CANT, side * KNEE_WALL)


# The parts of the layout built elsewhere than where it draws them: (u from, to, v from, to) of
# the layout and their panel.
class Shoulder:
    """A shoulder of the pilot's glare shield: a broad band along the panel's sloping top edge
    (`SHOULDER`) on the side `side`, standing SHOULDER_OUT m out of the panel and leaning back
    SHOULDER_LEAN degrees off it, SHOULDER_BAND m up its face. The layout's lights round (u, v)
    = (side * SHOULDER_LIGHTS[0], SHOULDER_LIGHTS[1]) lie along the middle of it."""

    def __init__(self, base, side):
        (u0, v0), (u1, v1) = SHOULDER
        length = math.hypot(u1 - u0, v1 - v0)
        c, s = (u1 - u0) / length, (v1 - v0) / length
        lean = math.radians(SHOULDER_LEAN)
        self.side = side
        self.right = RIGHT * c - base.up * (side * s)
        # Up the band in the panel's plane, then leant back.
        self.flat = base.up * c + RIGHT * (side * s)
        self.up = self.flat * math.cos(lean) - base.normal * math.sin(lean)
        self.normal = base.normal * math.cos(lean) + self.flat * math.sin(lean)
        self.rot = Matrix((self.right, -self.normal, self.up)).transposed().to_quaternion()
        self.foot = base.point(side * (u0 + u1) / 2, (v0 + v1) / 2, SHOULDER_OUT) - self.flat * SHOULDER_DROP

    def point(self, u, v, offset=0.0):
        du, dv = u - self.side * SHOULDER_LIGHTS[0], v - SHOULDER_LIGHTS[1]
        return self.foot + self.right * (du / 1000) + self.up * (SHOULDER_BAND / 2 - dv / 1000) + self.normal * offset


# The pilot's panel's top edge either side of the middle (layout mm, the right one): a broad
# shoulder sloping down to the side wall.
SHOULDER = ((186.0, -280.0), (336.0, -194.0))
SHOULDER_OUT = 0.014
SHOULDER_DROP = 0.004
SHOULDER_LEAN = 25.0
SHOULDER_BAND = 0.072
SHOULDER_LIGHTS = (229.0, -240.0)

if WSO:
    PARTS = []
else:
    PARTS = [
        ((-270.0, -188.0, -262.0, -220.0), Shoulder(MAIN, -1)),
        ((188.0, 270.0, -262.0, -220.0), Shoulder(MAIN, 1)),
        ((LEFT_KNEE[0] - 4.0, LEFT_KNEE[0] + LEFT_KNEE[2] + 4.0, -10.0, KNEE_LEN), knee_part(KNEE_DU, -1)),
        ((RIGHT_KNEE[0] - 4.0, RIGHT_KNEE[0] + RIGHT_KNEE[2] + 4.0, -10.0, KNEE_LEN), knee_part(-KNEE_DU, 1)),
    ]


def panel_at(u, v):
    """The panel a layout point is on: a knee panel, else the flat one."""
    for (u0, u1, v0, v1), part in PARTS:
        if u0 < u < u1 and v0 < v < v1:
            return part
    return MAIN


def use(r=None, at=None):
    """Builds on the panel the layout rectangle r (or point `at`) is on; nothing: the flat one."""
    global PANEL
    if r is not None:
        at = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
    PANEL = MAIN if at is None else panel_at(*at)


# The panels' outlines (layout mm, the right half; the left one mirrored).
# (The pilot's: flat over the middle under the HUD's control box, then the shoulders.)
PILOT_OUTLINE = [(0.0, -280.0), SHOULDER[0], SHOULDER[1], (336.0, 44.0), (0.0, 44.0)]
WSO_OUTLINE = [(0.0, -292.0), (118.0, -292.0), (330.0, -262.0), (338.0, -200.0), (338.0, 70.0), (0.0, 70.0)]
OUTLINE = WSO_OUTLINE if WSO else PILOT_OUTLINE
# How deep a panel's body is behind its face.
PANEL_DEPTH = 0.22
# Floors: the pilot's, the rear seat's (raised), the step between them.
PILOT_FLOOR = -0.11
WSO_FLOOR = -0.05
STEP_S = -3.22
# The tub: from under the glare shield's front back to the bulkhead behind the rear seat; the
# walls stand WALL_IN inside the glass's sill.
FRONT_S = -5.05
REAR_S = -1.64
WALL_IN = 0.035
# The deck behind the rear seat under the glass, to the canopy's end.
DECK_Z = 1.00
DECK_END = -1.40
# Consoles: (inner and outer x, s from and to, top z) of each seat's.
# (The pilot's start behind his knee panels.)
PILOT_CONSOLE = (0.25, 0.43, -4.00, -3.10, 0.31)
WSO_CONSOLE = (0.25, 0.43, -2.66, -1.74, 0.34)
# Seat: its cushion's top under the eye.
SEAT_TOP = -0.80
# The pilot's centre stick: its pivot on the floor, the kept grip raised on a shaft.
STICK_S = -4.08
STICK_RAISE = 0.36
# The throttle on the pilot's left console: where the hand holds its grips at idle, its travel
# forward (the chord of its arc); the pivot THROTTLE_PIVOT under the console's top, under the
# middle of the travel. The quadrant: a well in the console (half width, s from and to), its
# slotted cover QUADRANT_SUNK under the top.
THROTTLE = (-0.34, -3.76, PILOT_CONSOLE[4] + 0.089)
THROTTLE_TRAVEL = 0.17
THROTTLE_PIVOT = 0.12
QUADRANT = (0.048, -3.945, -3.735)
QUADRANT_SUNK = 0.012
# The levers either side of the throttle's middle, their slots' width.
LEVER_X = 0.024
SLOT = 0.012
# The pilot's HUD combiner on the glare shield: its distance ahead of the eye and its half
# width, bottom and top off the eye (AircraftSpec::hud_scale 2080 fits the symbology into it:
# the F-16's angular size); its clipped top corners (share of its half width, of its height)
# stay under the windscreen's glass.
HUD_Y = 0.80
HUD_GLASS = (0.18, -0.105, 0.095)
HUD_CLIP = (0.30, 0.22)
# Its body, the pilot's display unit standing on the glare shield with the control box in its
# face: its half width at the foot and under the glass, how far its face's top stands behind
# the glass (towards the pilot) and its back ahead of it.
HUD_BODY = (0.165, 0.150, 0.085, 0.11)
HUD_BAR = 0.010
# The glare shield's front edge (s) under the windscreen and its height there at its sides (the
# middle SHADE_CROWN higher).
SHADE_FRONT = -5.05
SHADE_Z = 0.65
SHADE_CROWN = 0.04
# Segments of the round parts (bezels, buttons, knobs): low-poly.
ROUND = 16
KNOB = 8
PLATE = 0.004
# An MFD's housing stands this far out of the panel (its buttons' feet).
BEZEL = 0.010

# --- keep, drop
KEEP = (
    "seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_", "stick", "throttle",
    "hud_glass", "approach", "lamp", "control_Action_Gear_.001",
    "button_NEAR", "button_NEXT", "button_NONE", "button_WPN", "button_DTL",
)
SEAT = ("seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_")
BUTTONS = ["button_NEAR", "button_NEXT", "button_NONE", "button_WPN", "button_DTL"]


def drop(o):
    for c in list(o.children):
        drop(c)
    bpy.data.objects.remove(o, do_unlink=True)


for o in list(root.children):
    if not o.name.startswith(KEEP):
        drop(o)
old = set(root.children)

# The kept parts to life size about the eye: positions and meshes, the controls' sizes.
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


def coloured(name, like, rgb, roughness=None):
    """A material of its own colour (not a shared one: the game takes its look from the model)."""
    m = material(name, like)
    m.diffuse_color = (*rgb, 1.0)
    for nd in m.node_tree.nodes if m.use_nodes else ():
        if nd.type == "BSDF_PRINCIPLED":
            nd.inputs["Base Color"].default_value = m.diffuse_color
            if roughness is not None:
                nd.inputs["Roughness"].default_value = roughness
    return m


for n, like in (("hsi", "adi"), ("screen_rwr", "adi"), ("screen_tfr", "adi"), ("ded", "adi"),
                ("screen_third", "screen_right"), ("screen_fourth", "screen_right"),
                ("trackcam_left", "trackcam"), ("trackcam_third", "trackcam"), ("trackcam_fourth", "trackcam")):
    material(n, like)
coloured("red", "yellow", (0.55, 0.04, 0.03))
coloured("white", "yellow", (0.80, 0.80, 0.76))
# A dark screen's glass (the other seat's dressing).
coloured("tube", "yellow", (0.012, 0.022, 0.016), 0.2)
# The HUD's display unit: matt black.
coloured("hud_box", "yellow", (0.012, 0.012, 0.014), 0.7)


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
    uv = bm.loops.layers.uv.verify()
    del uv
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
    """An n-gon in the local XZ plane at local y (faces -Y); its UVs map the 0..1 square's
    inscribed circle onto it, so a square texture face shows round."""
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


def loft(name, mat, sections, smooth=False):
    """A closed solid through equal-length outlines (lists of points), capped at both ends."""
    bm = bmesh.new()
    rings = [[bm.verts.new(p) for p in sec] for sec in sections]
    n = len(rings[0])
    for a, b in zip(rings, rings[1:]):
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((a[i], a[j], b[j], b[i]))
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


# --- panel helpers (the live panel's layout)
# The flight instruments are in square cases.
SQUARE = True


def point(u, v, offset=0.0):
    return PANEL.point(u, v, offset)


def rotation(u=0.0, v=0.0):
    return PANEL.rot


def centre(r):
    x, y, w, h = r
    return x + w / 2.0, y + h / 2.0


def rect_point(r, offset=0.0):
    return point(*centre(r), offset)


def panel_box(name, mat, r, raise_m, margin=0.0, base=0.0):
    """A plate from `base` to `base + raise_m` off the panel over the rectangle r (mm) grown by
    `margin` mm."""
    x, y, w, h = r
    c = rect_point(r, base + raise_m / 2)
    return box(name, mat, c, ((w + 2 * margin) / 1000, abs(raise_m), (h + 2 * margin) / 1000), PANEL.rot)


def bezel(r, offset, height=0.008, lip=0.003, case="dark"):
    """A round black bezel standing `height` out of the panel at `offset` round the rectangle r's
    inscribed circle, the instrument's case behind it: octagonal, or (the pilot's, `SQUARE`) a
    square black one with a screw in each corner."""
    x, y, w, h = r
    me = cylinder_mesh("black", min(w, h) / 2000 + lip, height, "black", n=ROUND)
    mesh_object("black", me, rect_point(r, offset), PANEL.rot)
    flat = min(w, h) / 2000 + lip + 0.002
    if SQUARE:
        deep = offset + 0.004
        mesh_object("black", box_mesh("black", (2 * flat, deep, 2 * flat), "black", (0.0, -deep / 2, 0.0)), rect_point(r, 0.0), PANEL.rot)
        for sx in (-1, 1):
            for sz in (-1, 1):
                p = Vector((sx * (flat - 0.0045), -deep, sz * (flat - 0.0045)))
                mesh_object("metal", cylinder_mesh("metal", 0.0022, 0.001, "metal", n=KNOB), rect_point(r, 0.0) + PANEL.rot @ p, PANEL.rot)
        return
    me = cylinder_mesh(case, flat / math.cos(math.pi / 8), offset + 0.003, case, n=8)
    me.transform(Matrix.Rotation(math.pi / 8, 4, "Y"))
    mesh_object(case, me, rect_point(r, 0.0), PANEL.rot)


def face(key, r, offset, round=False):
    """An atlas face over the rectangle r; round ones are discs in a bezel (the instruments)."""
    x, y, w, h = r
    # A library instrument in the dial's place (tools/models/instrument_ref.py).
    if key in INSTRUMENTS:
        model = INSTRUMENTS[key]
        o = empty("instrument", rect_point(r, offset), PANEL.rot, props=instrument_ref.props(key, model))
        o.scale = instrument_ref.scale3(model, w, h, key)
        return
    if round:
        bezel(r, offset)
        me = disc_mesh("atlas", min(w, h) / 2000, "atlas")
        offset += 0.0085
    else:
        me = quad_mesh("atlas", w / 1000, h / 1000, "atlas")
    mesh_object("atlas", me, rect_point(r, offset), PANEL.rot, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})


def highlight(c, hw, hh, height):
    """The frame shown round a control while a fingertip touches it."""
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.002
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -height, cz), parent=hl, props={"no_shadow": True})


def control_name(effect):
    return "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)


def control(key, r, offset, effect, kind):
    """A push button or key: origin on the surface, its face `height` out; a cap body under the
    face and a highlight frame. A `twist` one (the steering pushbutton that latches in turned 45
    degrees) stands taller with a grey body; a `lamp` one (a lit pushbutton) a dark one."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    height, travel = {"twist": (0.008, 0.004), "lamp": (0.007, 0.004)}.get(kind, (0.006, 0.004))
    body = "frame" if kind == "twist" else "dark"
    c = empty(control_name(effect), rect_point(r, offset), PANEL.rot, props={"control": effect, "kind": kind, "half": [hw, hh], "height": height, "travel": travel})
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    mesh_object(body, box_mesh(body, (2 * hw, height - 0.0004, 2 * hh), body, (0, -(height - 0.0004) / 2, 0)), (0, 0, 0), parent=moving)
    highlight(c, hw, hh, height)


def switch(key, r, offset, effect):
    """A toggle switch: its plate (the atlas face) on the surface, a collar and the lever (the
    `moving` part, leaning to its position about the control's X)."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    c = empty(control_name(effect), rect_point(r, offset), PANEL.rot, props={"control": effect, "kind": "switch", "half": [hw, hh], "height": 0.014, "travel": 0.0})
    mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -0.0004), (0, 0, 0), parent=c, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    mesh_object("metal", cylinder_mesh("metal", 0.0045, 0.003, "metal", n=KNOB), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("metal", box_mesh("metal", (0.0036, 0.017, 0.0036), "metal", (0.0, -0.0085, 0.0)), (0, 0, 0), parent=moving)
    mesh_object("metal", cylinder_mesh("metal", 0.0028, 0.004, "metal", centre=(0.0, -0.015, 0.0), n=KNOB), (0, 0, 0), parent=moving)
    highlight(c, hw, hh, 0.001)


def knob_control(key, r, offset, effect):
    """A rotary knob: a dark skirt, the knob (the `moving` part, turned to its position about
    the control's face normal) with its top the atlas face (its index)."""
    x, y, w, h = r
    rad = min(w, h) / 2000
    height = 0.014
    c = empty(control_name(effect), rect_point(r, offset), PANEL.rot, props={"control": effect, "kind": "knob", "half": [rad, rad], "height": height, "travel": 0.0})
    mesh_object("black", cylinder_mesh("black", rad + 0.002, 0.003, "black", n=ROUND), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("dark", cylinder_mesh("dark", rad, height - 0.0004, "dark", n=ROUND), (0, 0, 0), parent=moving)
    mesh_object("atlas", disc_mesh("atlas", rad, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    highlight(c, rad, rad, 0.001)


def plane_box(name, mat, r, d0, d1):
    """A box over the rectangle r (layout mm) from d0 to d1 m off the panel plane."""
    x, y, w, h = r
    c = point(x + w / 2, y + h / 2, (d0 + d1) / 2)
    return box(name, mat, c, (w / 1000, abs(d1 - d0), h / 1000), PANEL.rot)


def frame(mat, outer, inner, d0, d1):
    """A rectangular frame (layout mm, outer and inner rectangles) from d0 to d1 m off the
    panel plane."""
    ox, oy, ow, oh = outer
    ix, iy, iw, ih = inner
    for r in ((ox, oy, ow, iy - oy), (ox, iy + ih, ow, oy + oh - iy - ih), (ox, iy, ix - ox, ih), (ix + iw, iy, ox + ow - ix - iw, ih)):
        plane_box(mat, mat, r, d0, d1)


def knob(u, v, r=0.006, h=0.012, mat="metal", offset=0.0):
    """A round knob standing out of the panel at layout (u, v) (dressing)."""
    mesh_object(mat, cylinder_mesh(mat, r, h, mat, n=KNOB), point(u, v, offset), PANEL.rot)


def panel_body(name, mat, panel, outline, depth):
    """A panel's plate: its face on the panel plane from the outline (right half, mirrored), its
    body `depth` m deep behind it."""
    half = [(u, v) for u, v in outline]
    loop = [(-u, v) for u, v in reversed(half[1:-1])] + half[1:-1]
    loop = [(-half[0][0], half[0][1])] + loop if half[0][0] != 0.0 else loop
    bm = bmesh.new()
    front = [bm.verts.new(panel.point(u, v)) for u, v in loop]
    back = [bm.verts.new(panel.point(u, v) - panel.normal * depth) for u, v in loop]
    bm.faces.new(front)
    bm.faces.new(back[::-1])
    for i in range(len(loop)):
        j = (i + 1) % len(loop)
        bm.faces.new((front[i], back[i], back[j], front[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return mesh_object(name, finish(name, bm, mat), (0, 0, 0))


def glass_section(s, zmax, inset, floor):
    """The cabin's section at s inside the glass: from the left floor up the wall and the glass
    (inset `inset` m) to zmax, across, down the right side to the floor."""
    sill, hw, top = canopy(s)
    zmax = min(zmax, top - inset)
    right = [(hw - inset, floor), (hw - inset, sill)]
    for t in (0.25, 0.45, 0.62, 0.76, 0.87, 0.95):
        z = sill + (top - sill) * t
        if z >= zmax:
            break
        right.append((glass_half(s, z) - inset, z))
    right.append((max(glass_half(s, zmax) - inset, 0.02), zmax))
    left = [(-x, z) for x, z in reversed(right)]
    return [C(x, s, z) for x, z in left + right]


# --- the tub: floors, walls up to the glass's sill, the canopy's rails
cbox("dark", (-0.46, 0.46), (FRONT_S, STEP_S), (PILOT_FLOOR - 0.02, PILOT_FLOOR))
cbox("dark", (-0.46, 0.46), (STEP_S, REAR_S + 0.02), (WSO_FLOOR - 0.02, WSO_FLOOR))
cbox("dark", (-0.46, 0.46), (STEP_S - 0.02, STEP_S), (PILOT_FLOOR, WSO_FLOOR))
STATIONS = [FRONT_S, -4.70, -4.10, -3.40, -2.60, -1.90, REAR_S]
for side in (-1, 1):
    wall, rail = [], []
    for s in STATIONS:
        sill, hw, _ = canopy(s)
        xi = hw - WALL_IN
        wall.append([C(side * a, s, b) for a, b in ((xi, PILOT_FLOOR - 0.02), (xi, sill + 0.004), (xi + 0.025, sill + 0.004), (xi + 0.025, PILOT_FLOOR - 0.02))])
    for s in [-5.60] + STATIONS + [DECK_END]:
        sill, hw, _ = canopy(s)
        xi = hw - WALL_IN
        rail.append([C(side * a, s, b) for a, b in ((xi - 0.012, sill - 0.024), (xi - 0.012, sill + 0.012), (xi + 0.03, sill + 0.012), (xi + 0.03, sill - 0.024))])
    loft("panel_grey", "panel_grey", wall)
    loft("frame", "frame", rail)

# The deck behind the rear seat: a bulkhead at REAR_S up to DECK_Z under the glass, its lid back
# to the canopy's end.
loft("panel_grey", "panel_grey", [glass_section(s, DECK_Z, 0.03, WSO_FLOOR) for s in (REAR_S, REAR_S + 0.10, DECK_END)])

# --- the canopy's frames from inside (the exterior's are cut away round the cockpit,
# `CockpitView::cut` in src/aircraft.rs): the windscreen's arch over the top as the F-14's (no
# framed front pane: the windscreen is one clear panel down to the glare shield), a lighter one
# between the seats.
BOW_W = 0.085
BOW_DEPTH = 0.042


def bow(s, width, depth, inset=0.012):
    """An arch from sill to sill just inside the glass at s, `width` m along the cabin."""
    sill, hw, top = canopy(s)
    # The glass's section from the right sill over the top to the left one.
    pts = []
    for i in range(25):
        t = i / 24
        z = sill + 0.012 + (top - sill - 0.012) * (1.0 - abs(1.0 - 2.0 * t)) ** 0.6
        x = glass_half(s, z) * (1.0 if t < 0.5 else -1.0)
        pts.append((x, z))
    secs = []
    for ds in (-width / 2, width / 2):
        outer, inner = [], []
        for x, z in pts:
            d = Vector((x, 0.0, z - (sill + 0.05))).normalized() if abs(x) > 1e-6 or z > sill else Vector((0, 0, 1))
            o = Vector((x, 0.0, z)) - d * inset
            q = o - d * depth
            outer.append(C(o.x, s + ds, o.z))
            inner.append(C(q.x, s + ds, q.z))
        secs.append((outer, inner))
    bm = bmesh.new()
    vs = [[[bm.verts.new(p) for p in row] for row in pair] for pair in secs]
    m = len(pts)
    for i in range(m - 1):
        (fo, fi), (bo, bi) = vs
        for quad in ((fo[i], fo[i + 1], bo[i + 1], bo[i]), (fi[i], bi[i], bi[i + 1], fi[i + 1]),
                     (fo[i], fi[i], fi[i + 1], fo[i + 1]), (bo[i], bo[i + 1], bi[i + 1], bi[i])):
            bm.faces.new(quad)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return mesh_object("frame", finish("frame", bm, "frame"), (0, 0, 0))


# (Slimmer than the F-14's: the low windscreen leaves the HUD little room under it.)
bow(BOW_S, 0.055, 0.030)
bow(-3.05, 0.04, 0.025)


def glass_z(s, x):
    """The glass's height at s where it is x from the centre line (its sill where narrower)."""
    sill, hw, top = canopy(s)
    lo, hi = sill, top
    for _ in range(30):
        mid = (lo + hi) / 2
        if glass_half(s, mid) > abs(x):
            lo = mid
        else:
            hi = mid
    return lo


# --- the pilot's panel and glare shield (in both cockpits: from the back seat its glare shield
# shows over the pilot's seat)
panel_body("panel_grey", "panel_grey", PILOT_PANEL, PILOT_OUTLINE, PANEL_DEPTH)
THICK = 0.014
# The shield's back edge: over the middle a low band under the HUD's control box, either side
# the shoulders' bands (`Shoulder`), mitred where they meet.
xs = [-0.336, -0.186, 0.0, 0.186, 0.336]


def band_edge(x):
    """The band's foot and top over the panel's top edge at x (m)."""
    P = PILOT_PANEL
    lean = math.radians(SHOULDER_LEAN)
    u, side = x * 1000, (1 if x > 0 else -1)
    sh = Shoulder(P, side)
    if abs(u) >= SHOULDER[1][0] - 1e-6:
        d, v = sh.flat, SHOULDER[1][1]
    elif abs(u) >= SHOULDER[0][0] - 1e-6:
        # The mitre: along the bisector, as long as both bands are high.
        d, v = (sh.flat + P.up).normalized(), SHOULDER[0][1]
        d = d / d.dot(sh.flat)
    else:
        d, v = P.up, SHOULDER[0][1]
    foot = P.point(u, v, SHOULDER_OUT) - d * SHOULDER_DROP
    return foot, foot + (d * math.cos(lean) - P.normal * math.sin(lean)) * SHOULDER_BAND


lip_low, shade_back = zip(*[band_edge(x) for x in xs])
front_half = glass_half(SHADE_FRONT, SHADE_Z) - 0.03
shade_front = []
for x in xs:
    xf = x * front_half / xs[-1]
    shade_front.append(C(xf, SHADE_FRONT, SHADE_Z + SHADE_CROWN * (1.0 - (xf / front_half) ** 2)))
down = Vector((0.0, 0.0, -THICK))
loft("black", "black", [[b, f, f + down, l] for b, f, l in zip(shade_back, shade_front, lip_low)])
# Its cheeks down to the tub's walls.
for side in (0, -1):
    b, f = shade_back[side], shade_front[side]
    low_z_ = C(0, 0, canopy(SHADE_FRONT)[0]).z
    cheek = [b, f, Vector((f.x, f.y, low_z_)), Vector((b.x, b.y, low_z_))]
    loft("black", "black", [cheek, [p + Vector((0.012 if side == 0 else -0.012, 0, 0)) for p in cheek]])
# From its sides out to the walls: the shelf under the windscreen's side glass.
for side in (-1, 1):
    b, f = shade_back[0 if side < 0 else -1], shade_front[0 if side < 0 else -1]
    wall_b = C(side * (canopy(-4.37)[1] - WALL_IN), -4.37, 0.0).x
    wall_f = C(side * (canopy(SHADE_FRONT)[1] - WALL_IN), SHADE_FRONT, 0.0).x
    sec = [[b, f, f + down, b + down], [Vector((wall_b, b.y, b.z - 0.03)), Vector((wall_f, f.y, f.z - 0.03)), Vector((wall_f, f.y, f.z - 0.03)) + down, Vector((wall_b, b.y, b.z - 0.03)) + down]]
    loft("black", "black", sec)


def shade_z(x, y):
    """The glare shield's top at eye-frame (x, y)."""
    X = x + EYE[0]
    for i in range(len(xs) - 1):
        if xs[i] <= X <= xs[i + 1]:
            t = (X - xs[i]) / (xs[i + 1] - xs[i])
            b = shade_back[i].lerp(shade_back[i + 1], t)
            f = shade_front[i].lerp(shade_front[i + 1], t)
            k = min(max((y - b.y) / (f.y - b.y), 0.0), 1.0)
            return b.z + (f.z - b.z) * k
    return shade_back[0].z


# Under the pilot's panel: the knee wall and its lid; the rudder pedals.
low_s, low_z = PILOT_PANEL.cabin(0.0, PILOT_OUTLINE[-1][1])
cbox("dark", (-0.42, 0.42), (low_s - 0.12, low_s - 0.10), (PILOT_FLOOR, low_z))
cbox("dark", (-0.42, 0.42), (low_s - 0.12, low_s + 0.004), (low_z - 0.02, low_z))
for dx in (-0.12, 0.12):
    cbox("black", (dx - 0.045, dx + 0.045), (low_s - 0.08, low_s - 0.065), (PILOT_FLOOR + 0.08, PILOT_FLOOR + 0.20))
    cbox("frame", (dx - 0.008, dx + 0.008), (low_s - 0.095, low_s - 0.08), (PILOT_FLOOR, PILOT_FLOOR + 0.14))

# --- the rear panel under its hood (in both cockpits: from the front seat its back shows)
panel_body("panel_grey", "panel_grey", WSO_PANEL, WSO_OUTLINE, PANEL_DEPTH + 0.05)
RP = WSO_PANEL
# The hood over its top: deeper in the middle, and down its sides a little way.
HOOD = 0.10
hood = []
for u, v in [(-u, v) for u, v in reversed(WSO_OUTLINE[1:4])] + WSO_OUTLINE[1:4]:
    k = HOOD + 0.03 * (1.0 - min(abs(u) / 330.0, 1.0))
    hood.append([RP.point(u, v - 12.0, -0.02), RP.point(u, v, -0.02), RP.point(u, v, k), RP.point(u, v - 12.0, k)])
loft("black", "black", hood)
rlow_s, rlow_z = WSO_PANEL.cabin(0.0, WSO_OUTLINE[-1][1])
cbox("dark", (-0.40, 0.40), (rlow_s - 0.10, rlow_s - 0.08), (WSO_FLOOR, rlow_z))
cbox("dark", (-0.40, 0.40), (rlow_s - 0.10, rlow_s + 0.004), (rlow_z - 0.02, rlow_z))
# His foot rests.
for dx in (-0.12, 0.12):
    cbox("black", (dx - 0.05, dx + 0.05), (rlow_s - 0.06, rlow_s - 0.04), (WSO_FLOOR, WSO_FLOOR + 0.10))

# The pilot's knee boxes: from the panel out to the ledge, down the sloping face, straight down
# to the level of the panel's foot and back to it; the inboard side follows the face's taper.
foot_v = PILOT_OUTLINE[-1][1]
for side in (-1, 1):
    slope = Slope(PILOT_PANEL, 0.0, KNEE_FOLD, KNEE_PILOT, 0.0, KNEE_OUT, KNEE_CANT, side * KNEE_WALL)
    secs = []
    for head, foot in ((KNEE_WALL, KNEE_WALL), KNEE_IN):
        a_, b_ = slope.point(side * head, slope.top), slope.point(side * foot, slope.top + KNEE_LEN)
        low = PILOT_PANEL.point(side * foot, foot_v)
        low.z = min(low.z, b_.z - 0.02)
        secs.append([PILOT_PANEL.point(side * head, KNEE_FOLD), a_, b_, Vector((b_.x, b_.y, low.z)), low])
    loft("panel_grey", "panel_grey", secs)
    if not WSO:
        PANEL = knee_part(0.0, side)
        x0 = min(side * KNEE_IN[0], side * KNEE_WALL) + 6.0
        plane_box("black", "black", (x0, 6.0, KNEE_WALL - KNEE_IN[0] - 12.0, KNEE_LEN - 12.0), 0.0, PLATE - 0.001)
        use()

# --- the consoles either side of each seat, with their fittings
def fitting(c, p):
    """A console fitting at p (on a panel's top): k / K small / large knob, t / T toggle leaning
    forward / back, g red guard, r red button, b a keypad key, w a counter's window."""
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
        mesh_object("tube", box_mesh("tube", (0.026, 0.010, 0.002), "tube", (0.0, 0.0, 0.001)), p)


def console_panel(x0, x1, s0, s1, top, rows, h=0.006):
    """A plate over x0..x1, s0..s1 (cabin, m) on a console, its fittings in rows from the front."""
    cbox("black", (x0, x1), (s0, s1), (top, top + h))
    for i, row in enumerate(rows):
        s = s0 + (s1 - s0) * (i + 0.5) / len(rows)
        for j, c in enumerate(row):
            fitting(c, C(x0 + (x1 - x0) * (j + 0.5) / len(row), s, top + h))


for (xin, xout, s0, s1, top), floor in ((PILOT_CONSOLE, PILOT_FLOOR), (WSO_CONSOLE, WSO_FLOOR)):
    for side in (-1, 1):
        x = sorted((side * xin, side * xout))
        if top == PILOT_CONSOLE[4] and side < 0:
            # Round the throttle quadrant's well.
            qx, q0, q1 = THROTTLE[0] - QUADRANT[0], QUADRANT[1], QUADRANT[2]
            qx = (qx, qx + 2 * QUADRANT[0])
            well = top - THROTTLE_PIVOT - 0.04
            for span, ss, z1 in (((x[0], qx[0]), (s0, s1), top), ((qx[1], x[1]), (s0, s1), top),
                               (qx, (s0, q0), top), (qx, (q1, s1), top), (qx, (q0, q1), well)):
                cbox("panel_grey", span, ss, (floor, z1))
            for span, ss in (((x[0] + 0.006, qx[0]), (s0 + 0.01, s1 - 0.01)), ((qx[1], x[1] - 0.006), (s0 + 0.01, s1 - 0.01)),
                           (qx, (s0 + 0.01, q0)), (qx, (q1, s1 - 0.01))):
                cbox("dark", span, ss, (top, top + 0.004))
            continue
        cbox("panel_grey", x, (s0, s1), (floor, top))
        cbox("dark", (x[0] + 0.006, x[1] - 0.006), (s0 + 0.01, s1 - 0.01), (top, top + 0.004))
PC = PILOT_CONSOLE[4] + 0.004
RC = WSO_CONSOLE[4] + 0.004
# The pilot's left console: the panels round the throttle; his right console: radios, lights.
console_panel(-0.42, -0.27, -3.52, -3.32, PC, ["kKk", "tttt", "ww"])
console_panel(-0.42, -0.395, -3.96, -3.58, PC, ["k", "t", "r"])
console_panel(-0.42, -0.27, -3.28, -3.13, PC, ["tTtg", "kkk"])
console_panel(0.27, 0.42, -3.96, -3.52, PC, ["ww", "kKKk", "tttt", "bbbbb"])
console_panel(0.27, 0.42, -3.48, -3.13, PC, ["tgtg", "KkkK", "kttk"])
# The rear seat's: the left console's radios and navigation panels, the right one's.
console_panel(-0.42, -0.26, -2.63, -2.44, RC, ["kKKk", "tttt"])
console_panel(-0.42, -0.26, -2.40, -2.12, RC, ["kkk", "bbbbb", "bbbbb"])
console_panel(-0.42, -0.26, -2.08, -1.78, RC, ["tTtg", "kkKk"])
console_panel(0.26, 0.42, -2.63, -2.32, RC, ["tttt", "kKk", "bbbbb"])
console_panel(0.26, 0.42, -2.28, -1.78, RC, ["kKk", "tttt", "ww", "kkk"])

# The rear seat's hand controller on its pedestal on the centre line under the small display:
# the pedestal's box from the floor with its keys' plate, a boot, and the grip standing straight
# on it (no shaft: in his cockpit it is the `stick`, sensing the hand's tilt).
PED = (0.10, -2.83, -2.58, 0.28)
cbox("panel_grey", (-PED[0], PED[0]), (PED[1], PED[2]), (WSO_FLOOR, PED[3]))
cbox("black", (-PED[0] + 0.008, PED[0] - 0.008), (PED[1] + 0.008, PED[2] - 0.008), (PED[3], PED[3] + 0.004))
for j_, c in enumerate("bbbb"):
    fitting(c, C(-0.054 + 0.036 * j_, PED[1] + 0.035, PED[3] + 0.004))
for j_, c in enumerate("tt"):
    fitting(c, C(-0.07 + 0.14 * j_, PED[1] + 0.085, PED[3] + 0.004))
hc = C(0.0, PED[2] - 0.085, PED[3] + 0.004)
mesh_object("rubber", cylinder_mesh("rubber", 0.030, 0.022, "rubber", axis="Z", n=12), hc)
HC_PIVOT = hc + Vector((0, 0, 0.018))
hc_tip = hc + Vector((0.0, -0.006, 0.070))
hc_parts = [
    rod("rubber", hc + Vector((0.0, 0.0, 0.018)), hc_tip + Vector((0.0, -0.006, 0.032)), 0.019, "rubber", n=10),
    mesh_object("red", cylinder_mesh("red", 0.005, 0.005, "red", axis="Z", n=KNOB), hc_tip + Vector((0.0, -0.006, 0.032))),
]
HC_GRIP = (hc_tip + Vector((0.0, -0.006, 0.005)) - HC_PIVOT).z


# The pedestal's fairing up to the rear panel's foot.
foot = WSO_OUTLINE[-1][1]
loft("dark", "dark", [[RP.point(sx * 90.0, foot, -0.02), RP.point(sx * 90.0, foot, 0.02), C(sx * PED[0], PED[1], PED[3]), C(sx * PED[0], PED[1], PED[3] - 0.08)]
                      for sx in (-1, 1)])

# --- the live panel's displays
scr = layout["screens"]


def round_screen(mat, r, offset, trackcam=False, lip=0.004, height=0.010):
    """A round display (a CRT, a standby instrument): a disc in a bezel; the pod's picture
    (`trackcam`, its circle) just behind it when it shows through (in front of the bezel's
    closed cylinder, whose cap would hide it)."""
    # A library instrument in the attitude indicator's or the HSI's place.
    if instrument_ref.screen(face, mat, r, max(offset, PLATE + 0.0005)):
        return
    bezel(r, offset, height, lip)
    rad = min(r[2], r[3]) / 2000
    front = offset + height + (0.0012 if trackcam else 0.0005)
    mesh_object(mat, disc_mesh(mat, rad, mat, n=40), rect_point(r, front), PANEL.rot, props={"no_shadow": True})
    if trackcam:
        mesh_object("trackcam", disc_mesh("trackcam", rad, "trackcam", n=40), rect_point(r, offset + height + 0.0006), PANEL.rot, props={"no_shadow": True})



def square_screen(mat, r, margin=6.0, front=0.010):
    """A square display (the attitude display, the radar warning display): its screen over a
    black backing in a frame `margin` mm wide standing `front` m out of the panel, a screw in
    each of its corners."""
    x, y, w, h = r
    use(r)
    plane_box("black", "black", (x - 1.0, y - 1.0, w + 2.0, h + 2.0), 0.0, PLATE)
    mesh_object(mat, quad_mesh(mat, w / 1000, h / 1000, mat), rect_point(r, PLATE + 0.001), PANEL.rot, props={"no_shadow": True})
    outer = (x - margin, y - margin, w + 2 * margin, h + 2 * margin)
    frame("black", outer, (x, y, w, h), 0.0, front)
    frame("dark", (outer[0] - 3.0, outer[1] - 3.0, outer[2] + 6.0, outer[3] + 6.0), outer, 0.0, front - 0.004)
    for sx in (0, 1):
        for sy in (0, 1):
            knob(x - margin / 2 + sx * (w + margin), y - margin / 2 + sy * (h + margin), 0.002, 0.001, "metal", offset=front)
    use()


def mfd(key, cam):
    """A multifunction display: a housing standing BEZEL out of the panel, the screen back in a
    black recess (the pod's picture `cam` behind it), ridges between its twenty buttons and
    rocker switches at its corners."""
    x, y, w, h = scr[key]
    use(scr[key])
    wx, wy, ww, wh = x - 19.0, y - 25.0, w + 38.0, h + 50.0
    hole = (x - 3.0, y - 3.0, w + 6.0, h + 6.0)
    frame("dark", (wx - 3.0, wy - 3.0, ww + 6.0, wh + 6.0), hole, 0.0, BEZEL - 0.002)
    frame("black", (wx + 1.0, wy + 1.0, ww - 2.0, wh - 2.0), hole, BEZEL - 0.002, BEZEL)
    frame("black", hole, (x - 0.5, y - 0.5, w + 1.0, h + 1.0), 0.0, BEZEL - 0.001)
    plane_box("black", "black", hole, 0.0, 0.001)
    mesh_object("screen_" + key, quad_mesh("screen_" + key, w / 1000, h / 1000, "screen_" + key), rect_point(scr[key], 0.004), PANEL.rot, props={"no_shadow": True})
    mesh_object(cam, quad_mesh(cam, w / 1000, h / 1000, cam), rect_point(scr[key], 0.002), PANEL.rot, props={"no_shadow": True})
    for k in range(1, 5):
        for by in (y - 16.5, y + h + 6.5):
            panel_box("black", "black", (x + w * k / 5 - 1.0, by - 4.0, 2.0, 8.0), 0.003, 0.0, BEZEL)
        for bx in (x - 9.0, x + w + 9.0):
            panel_box("black", "black", (bx - 4.0, y + h * k / 5 - 1.0, 8.0, 2.0), 0.003, 0.0, BEZEL)
    for bx in (x - 9.0, x + w + 9.0):
        for by in (y - 16.0, y + h + 16.0):
            panel_box("dark", "dark", (bx - 4.5, by - 6.5, 9.0, 13.0), 0.003, 0.0, BEZEL)
            panel_box("black", "black", (bx - 1.5, by - 5.0, 3.0, 10.0), 0.003, 0.0, BEZEL + 0.003)
    use()


faces = {f["key"]: f["rect"] for f in layout["faces"]}
if WSO:
    plates = [
        ("black", (-306.0, -72.0, 190.0, 138.0)),  # standby instruments, warning lights, clock
        ("black", (98.0, -68.0, 208.0, 118.0)),  # weapon keys, countermeasures
    ]
else:
    plates = [
        ("black", (-102.0, -272.0, 204.0, 66.0)),  # up-front controls
        ("black", (-78.0, -34.0, 156.0, 72.0)),  # fuel, thrust, EMV
        ("dark", (-266.0, -258.0, 74.0, 36.0)),  # master caution, threat lights
        ("dark", (192.0, -258.0, 74.0, 36.0)),  # warning lights
        ("dark", (116.0, -6.0, 110.0, 39.0)),  # caution lights
    ]
for mat, r in plates:
    use(r)
    panel_box(mat, mat, r, PLATE)
use()
if WSO:
    mfd("left", "trackcam_left")
    mfd("right", "trackcam")
    mfd("third", "trackcam_third")
    mfd("fourth", "trackcam_fourth")
    use(scr["adi"])
    round_screen("adi", scr["adi"], PLATE)
    use()
else:
    mfd("left", "trackcam_left")
    # The digital attitude display and the radar warning display: square screens.
    square_screen("adi", scr["adi"])
    square_screen("screen_rwr", scr["rwr"])
    # The terrain following radar's E-scope and the HSI: round tubes.
    round_screen("screen_tfr", scr["tfr"], PLATE, lip=0.005, height=0.012)
    round_screen("hsi", scr["hsi"], PLATE)
    # The data entry display in its black frame.
    x, y, w, h = scr["ded"]
    mesh_object("ded", quad_mesh("ded", w / 1000, h / 1000, "ded"), rect_point(scr["ded"], PLATE + 0.0005), PANEL.rot, props={"no_shadow": True})
    frame("black", (x - 3.0, y - 3.0, w + 6.0, h + 6.0), (x, y, w, h), PLATE - 0.001, PLATE + 0.004)

# --- faces and controls
for f in layout["faces"]:
    r = f["rect"]
    use(r)
    off = PLATE
    key = f["key"]
    if f["control"] is None:
        if key.startswith(("Item(Lamp(", "Item(Led(", "Item(Gauge", "LedBars", "Item(GearLights")):
            # A light or window: a black frame round it.
            x, y, w, h = r
            frame("black", (x - 1.5, y - 1.5, w + 3.0, h + 3.0), (x, y, w, h), off - 0.001, off + 0.002)
        face(key, r, off + 0.0005, f["round"])
        if key.startswith("Item(Dial(") and not f["round"] and f["key"] not in INSTRUMENTS:
            # The tapes' black window frames.
            x, y, w, h = r
            frame("black", (x - 3.0, y - 3.0, w + 6.0, h + 6.0), (x, y, w, h), off - 0.001, off + 0.004)
    elif f["kind"] == "osb":
        control(key, r, BEZEL, f["control"], "osb")
    else:
        control(key, r, off, f["control"], f["kind"])
use()

# --- dressing: what the layouts do not carry
if WSO:
    # The keyboard under the weapon keys, a row of knobs low on the left.
    for row in range(3):
        for i_ in range(8):
            plane_box("dark", "dark", (104.0 + 24.0 * i_, 46.0 + 8.0 * row - 22.0 + 30.0, 18.0, 6.0), 0.0, 0.004)
    for u in (-130.0, -106.0):
        knob(u, 56.0, 0.006, 0.010, "dark")
else:
    # Setting knobs at the instruments' corners, the E-scope's two knobs under it.
    for r in (faces["Item(Dial(Airspeed))"], faces["Item(Dial(Altimeter))"], faces["Item(Dial(Clock))"]):
        if instrument_ref.covers(INSTRUMENTS, faces, r):
            continue
        knob(r[0] + r[2] - 2.0, r[1] + r[3] - 2.0, 0.0045, 0.009, "dark", offset=PLATE)
    x, y, w, h = scr["tfr"]
    for u in (x + 4.0, x + w - 4.0):
        knob(u, y + h + 1.0, 0.004, 0.008, "dark")
    # Switches and knobs low on the panel either side of the fuel group.
    for u in (-106.0, 96.0):
        for v in (-16.0, 12.0):
            knob(u, v, 0.006, 0.011, "dark")

use()
# --- the kept parts
# Seats: the cushion's top at SEAT_TOP under each eye, on a pedestal from the floor; the other
# seat a copy without the handle's control.
seat = [o for o in old if o.name.startswith(SEAT)]
bpy.context.view_layer.update()
cushion = min((o for o in seat if o.name.startswith("cushion_")), key=lambda o: o.location.z)
cushion_top = max((cushion.matrix_world @ v.co).z for v in cushion.data.vertices)
for o in seat:
    o.location.z += SEAT_TOP - cushion_top
bpy.context.view_layer.update()
bottom = min((o.matrix_world @ v.co).z for o in seat if o.type == "MESH" for v in o.data.vertices)
to_other = Vector((OTHER_EYE[0] - EYE[0], EYE[1] - OTHER_EYE[1], OTHER_EYE[2] - EYE[2]))
floors = {EYE: WSO_FLOOR if WSO else PILOT_FLOOR, OTHER_EYE: PILOT_FLOOR if WSO else WSO_FLOOR}
for shift, eye in ((Vector((0.0, 0.0, 0.0)), EYE), (to_other, OTHER_EYE)):
    floor_z = floors[eye] - EYE[2]
    box("dark", "dark", Vector((shift.x, shift.y - 0.06, (bottom + shift.z + floor_z) / 2)), (0.34, 0.30, bottom + shift.z - floor_z))


def copy_of(o, loc):
    """A copy of a mesh object (sharing its mesh) under the root at loc."""
    c = o.copy()
    bpy.context.scene.collection.objects.link(c)
    c.parent = root
    c.location = loc
    return c


for o in seat:
    if o.type == "MESH":
        copy_of(o, o.location + to_other)
handle = objs["control_Action_Eject_"]
for m in handle.children:
    for part in m.children:
        copy_of(part, handle.location + m.location + part.location + to_other)

stick = objs["stick"]
throttle = objs["throttle"]
full = objs["throttle_full"]
buttons = [objs[n] for n in BUTTONS]
gear = objs["control_Action_Gear_.001"]
if WSO:
    # No flight controls in the back: the hand controller is the `stick` (it slews the sensor
    # of interest's cursor and the pod).
    for c in list(stick.children):
        drop(c)
    stick.location = HC_PIVOT
    for o in hc_parts:
        o.parent = stick
        o.location = o.location - HC_PIVOT
    stick["grip"] = HC_GRIP
    stick["tilt"] = True
    for o in [throttle, full, gear] + buttons:
        drop(o)
else:
    # Centre stick: pivot on the floor on the centre line, the grip raised on a shaft, a boot.
    pivot = C(0.0, STICK_S, PILOT_FLOOR + 0.01)
    stick.location = pivot
    for c in stick.children:
        c.location.z += STICK_RAISE
    stick["grip"] = float(stick["grip"]) + STICK_RAISE
    rod("metal", (0, 0, 0), (0, 0, STICK_RAISE + 0.02), 0.011, "metal", stick)
    rod("rubber", pivot, pivot + Vector((0, 0, 0.06)), 0.04, "rubber")
    box("dark", "dark", pivot + Vector((0.0, 0.0, -0.004)), (0.12, 0.12, 0.008))
    # Throttle: the two engines' levers swinging together about a pivot sunk in the left
    # console, up through the slots of the quadrant's cover; a grip on each (after the F-14's:
    # a rounded body lying along the hand, nose up, on the lever under its aft end). The
    # inboard grip's inboard face carries the thumb's switches: the wing sweep hat aft, the
    # speed brake switch, the microphone hat ahead; a button on each grip's edge under the
    # fingers (two on the outboard one: PLM, CAGE), the lights' toggle on its outboard face.
    # Built upright in millimetres (x inboard, y forward, z up the levers, the hand's place at
    # the origin), then leant aft to idle about the pivot.
    for c in list(throttle.children):
        drop(c)
    throttle.location = C(*THROTTLE)
    full.location = throttle.location + Vector((0.0, THROTTLE_TRAVEL, 0.0))
    top_z = PILOT_CONSOLE[4]
    up = THROTTLE[2] - top_z + THROTTLE_PIVOT
    pivot = Vector((0.0, THROTTLE_TRAVEL / 2, -up))
    swing = math.atan2(THROTTLE_TRAVEL / 2, up)
    arm = math.hypot(THROTTLE_TRAVEL / 2, up)
    empty("throttle_pivot", throttle.location + pivot, props={"anchor": "throttle_pivot"})
    IDLE = Matrix.Translation(pivot) @ Matrix.Rotation(swing, 4, "X") @ Matrix.Translation((0.0, 0.0, arm)) @ Matrix.Scale(0.001, 4)

    def part(name, me, m=Matrix.Identity(4), smooth=False):
        """A throttle part from its mesh in the upright frame (mm), moved by m first."""
        me.transform(IDLE @ m)
        for pl in me.polygons:
            pl.use_smooth = smooth
        return mesh_object(name, me, (0, 0, 0), parent=throttle)

    def hull(points):
        """The convex hull of points in a plane, anticlockwise."""
        pts = sorted(set(points))

        def half(seq):
            h = []
            for q in seq:
                while len(h) >= 2 and (h[-1][0] - h[-2][0]) * (q[1] - h[-2][1]) - (h[-1][1] - h[-2][1]) * (q[0] - h[-2][0]) <= 0:
                    h.pop()
                h.append(q)
            return h[:-1]

        return half(pts) + half(pts[::-1])

    # The grip's side view (y, z): the aft lobe under the thumb, the nose, the palm's swell
    # over them; its long axis GRIP_RISE nose up.
    GRIP_RISE = math.radians(30.0)
    GRIP_LONG = 59.0
    along = Vector((math.cos(GRIP_RISE), math.sin(GRIP_RISE)))
    below = Vector((along.y, -along.x))
    aft, nose = -along * GRIP_LONG / 2, along * GRIP_LONG / 2
    lobes = [(aft, 21.0), (nose, 13.0), (-below * 7.0 - along * 7.0, 21.0)]
    side_view = hull([
        (round(c.x + r * math.cos(2 * math.pi * i / 20), 2), round(c.y + r * math.sin(2 * math.pi * i / 20), 2))
        for c, r in lobes for i in range(20)
    ])
    # Half the grips' thickness: the outboard (left engine's) one slimmer, both close to the gap
    # between them.
    GRIP_HALF = {-1: 14.0, 1: 21.0}
    GRIP_GAP = 3.0

    def yz(p, x=0.0):
        return Vector((x, p.x, p.y))

    def lathe(name, mat, c, d, steps, n=KNOB):
        """A round part standing on c along d: (radius, height) steps, closed on top."""
        bm = bmesh.new()
        rot = Vector((0, 0, 1)).rotation_difference(d.normalized()).to_matrix()
        rings = []
        for r, h in steps:
            rings.append([bm.verts.new(c + rot @ Vector((r * math.cos(2 * math.pi * i / n), r * math.sin(2 * math.pi * i / n), h))) for i in range(n)])
        for a_, b_ in zip(rings, rings[1:]):
            for i in range(n):
                j = (i + 1) % n
                bm.faces.new((a_[i], a_[j], b_[j], b_[i]))
        bm.faces.new(rings[-1])
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        return part(name, finish(name, bm, mat))

    def slab(name, mat, c, x_axis, y_axis, size):
        """A box at c: `size` along x_axis, y_axis and their normal (standing on c along it)."""
        z_axis = x_axis.cross(y_axis).normalized()
        m = Matrix((x_axis.normalized(), z_axis.cross(x_axis).normalized(), z_axis)).transposed().to_4x4()
        me = box_mesh(name, size, mat, (0.0, 0.0, size[2] / 2))
        return part(name, me, Matrix.Translation(c) @ m)

    coloured("throttle_grip", "panel_grey", (0.70, 0.71, 0.69), 0.55)
    INBOARD, AHEAD, UPWARD = Vector((1, 0, 0)), yz(along), yz(-below)
    for sx in (-1, 1):
        cx = sx * LEVER_X * 1000
        gh = GRIP_HALF[sx]
        gx = sx * (GRIP_GAP + gh)
        # The grip: its side view through its thickness, the edges rounded.
        bm = bmesh.new()
        rings = []
        for x, k in ((-gh, 0.80), (-gh + 2.5, 0.94), (-gh + 7.0, 1.0), (gh - 7.0, 1.0), (gh - 2.5, 0.94), (gh, 0.80)):
            rings.append([bm.verts.new((gx + x, y * k, z * k)) for y, z in side_view])
        n = len(side_view)
        for a_, b_ in zip(rings, rings[1:]):
            for i in range(n):
                j = (i + 1) % n
                bm.faces.new((a_[i], a_[j], b_[j], b_[i]))
        bm.faces.new(rings[0][::-1])
        bm.faces.new(rings[-1])
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        part("throttle_grip", finish("throttle_grip", bm, "throttle_grip"), smooth=True)
        # Its lever: a blade from the pivot up into the grip's aft end.
        foot, head = Vector((cx, 0.0, -arm * 1000)), yz(aft + below * 6.0, cx)
        d = (head - foot).normalized()
        me = box_mesh("throttle_lever", (7.0, 20.0, (head - foot).length), "frame", (0.0, 0.0, (head - foot).length / 2))
        part("throttle_lever", me, Matrix.Translation(foot) @ Vector((0, 0, 1)).rotation_difference(d).to_matrix().to_4x4())
        # The buttons under the fingers, on the grip's lower edge ahead.
        for k in ((-9.0, 9.0) if sx < 0 else (0.0,)):
            at_ = yz(along * (6.0 + k) + below * 15.0, gx)
            lathe("throttle_button", "dark", at_, yz(below), [(6.5, 0.0), (6.5, 5.0), (4.5, 5.0), (4.5, 9.0)])
    face_x = (GRIP_GAP + 2 * GRIP_HALF[1]) * 0.999
    # The wing sweep hat on its black dial.
    lathe("throttle_sweep", "black", yz(aft, face_x), INBOARD, [(16.0, 0.0), (16.0, 1.5), (10.5, 2.0), (9.5, 8.0), (4.0, 8.5), (3.5, 11.5)], n=12)
    # The microphone hat.
    lathe("throttle_mic", "black", yz(nose, face_x), INBOARD, [(11.5, 0.0), (11.5, 1.5), (7.5, 2.0), (6.5, 7.0), (3.0, 7.5), (2.5, 10.0)], n=10)
    # The speed brake switch: a ribbed slide between its two rails.
    mid = yz(along * 2.0, face_x)
    slab("throttle_brake", "black", mid, AHEAD, UPWARD, (15.0, 20.0, 6.0))
    for k in (-6.0, -2.0, 2.0, 6.0):
        slab("throttle_brake", "dark", mid + AHEAD * k + INBOARD * 6.0, AHEAD, UPWARD, (1.6, 20.0, 1.6))
    for k in (-10.5, 10.5):
        slab("throttle_rail", "metal", mid + AHEAD * k, AHEAD, UPWARD, (3.0, 25.0, 4.0))
    # The exterior lights' toggle on the outboard grip's outboard face.
    out_ = yz(nose - along * 4.0, -(GRIP_GAP + 2 * GRIP_HALF[-1]) * 0.999)
    lathe("throttle_toggle", "dark", out_, -INBOARD, [(6.0, 0.0), (6.0, 3.0), (4.0, 3.5)])
    lathe("throttle_toggle", "metal", out_ - INBOARD * 3.0, -INBOARD + AHEAD * 0.35, [(1.8, 0.0), (2.2, 12.0)], n=6)
    # The pivot's axle across the well, a hub on it for each lever.
    part("throttle_axle", cylinder_mesh("throttle_axle", 8.0, 2000 * QUADRANT[0], "metal", axis="Z", n=10),
         Matrix.Translation((-1000 * QUADRANT[0], 0.0, -arm * 1000)) @ Matrix.Rotation(math.radians(90.0), 4, "Y"))
    # The quadrant's cover sunk in the console round the levers' slots: the strips between and
    # beside them, the ends; the slots as long as the levers swing (with a finger's clearance).
    cover = top_z - QUADRANT_SUNK
    cross = []
    for t_ in (0.0, 1.0):
        rot = Matrix.Rotation(swing * (1.0 - 2.0 * t_), 3, "X")
        a_ = rot @ Vector((0.0, 0.0, 0.0))
        b_ = rot @ ((yz(aft + below * 6.0) / 1000) + Vector((0.0, 0.0, arm)))
        k = (THROTTLE_PIVOT - QUADRANT_SUNK) / (b_.z - a_.z)
        cross.append((a_ + (b_ - a_) * k).y)
    pivot_s = THROTTLE[1] - THROTTLE_TRAVEL / 2
    slot0, slot1 = pivot_s - max(cross) - 0.022, pivot_s - min(cross) + 0.022
    qx0, qx1 = THROTTLE[0] - QUADRANT[0], THROTTLE[0] + QUADRANT[0]
    edges = [qx0, THROTTLE[0] - LEVER_X - SLOT / 2, THROTTLE[0] - LEVER_X + SLOT / 2,
             THROTTLE[0] + LEVER_X - SLOT / 2, THROTTLE[0] + LEVER_X + SLOT / 2, qx1]
    for x0, x1 in zip(edges[::2], edges[1::2]):
        cbox("black", (x0, x1), (QUADRANT[1], QUADRANT[2]), (cover - 0.003, cover))
    for s0_, s1_ in ((QUADRANT[1], slot0), (slot1, QUADRANT[2])):
        cbox("black", (qx0, qx1), (s0_, s1_), (cover - 0.003, cover))
    # The well's dark lining under the cover.
    cbox("black", (qx0 + 0.001, qx1 - 0.001), (QUADRANT[1] + 0.001, QUADRANT[2] - 0.001), (top_z - THROTTLE_PIVOT - 0.04, top_z - THROTTLE_PIVOT - 0.038))
    print(f"throttle: swing {math.degrees(2 * swing):.1f} deg on a {arm:.3f} m arm, slots s {slot0:.3f}..{slot1:.3f}")
    # The gear handle beside the gear lights on the left knee panel, the target buttons under
    # the caps there.
    lx, ly = LEFT_KNEE[:2]
    use(at=(lx + 60.0, ly + 60.0))
    gear.location = point(lx + 88.0, ly + 34.0, 0.0)
    gear.rotation_mode = "QUATERNION"
    gear.rotation_quaternion = PANEL.rot
    for i, o in enumerate(buttons):
        col_, row = i // 3, i % 3
        o.location = point(lx + 36.0 + 48.0 * col_, ly + 128.0 + 34.0 * row, PLATE)
        o.rotation_mode = "QUATERNION"
        o.rotation_quaternion = PANEL.rot
    use()

# The HUD on the glare shield: its body sunk in the shield, the combiner glass (the pilot's
# cockpit's HUD glass; from the back seat its frame only), the posts and the top bar round it.
hud = next(o for n, o in objs.items() if n.startswith("hud_glass"))
hud_y = C(0, PILOT_EYE[1], 0).y + HUD_Y
hud_z = PILOT_EYE[2] - EYE[2]
half_x, glass_lo, glass_hi = HUD_GLASS


def hud_outline(grow=0.0):
    """The combiner's outline (x, z) anticlockwise from the lower left as the pilot sees it: a
    plate with its top corners clipped; `grow` m outside it."""
    hx = half_x + grow
    lo_z, hi_z = hud_z + glass_lo - grow, hud_z + glass_hi + grow
    cx, cz = hx * HUD_CLIP[0], (hi_z - lo_z) * HUD_CLIP[1]
    return [(-hx, lo_z), (hx, lo_z), (hx, hi_z - cz), (hx - cx, hi_z), (-hx + cx, hi_z), (-hx, hi_z - cz)]


if WSO:
    drop(hud)
else:
    # The kept glass's picture (its UVs across its rectangle) on the new outline.
    me = hud.data
    xs_ = [v.co.x for v in me.vertices]
    zs_ = [v.co.z for v in me.vertices]
    # (Without UVs the game lays the picture over the mesh's bounds: the outline's are the
    # rectangle's.)
    uvs = me.uv_layers.active.data if me.uv_layers.active else None
    corner = {}
    for l in me.loops if uvs else ():
        co = me.vertices[l.vertex_index].co
        corner[(co.x > (min(xs_) + max(xs_)) / 2, co.z > (min(zs_) + max(zs_)) / 2)] = uvs[l.index].uv.copy()
    facing = sum((pl.normal.y for pl in me.polygons), 0.0)

    def hud_uv(x, z):
        tx = (x + half_x) / (2 * half_x)
        tz = (z - hud_z - glass_lo) / (glass_hi - glass_lo)
        low = corner[(False, False)].lerp(corner[(True, False)], tx)
        high = corner[(False, True)].lerp(corner[(True, True)], tx)
        return low.lerp(high, tz)

    bm = bmesh.new()
    outline = hud_outline()
    vs = [bm.verts.new((x, hud_y, z)) for x, z in outline]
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
# Its arms: a thin strut up each side from the projector's body to the clipped corner.
post_x = half_x + HUD_BAR / 2
for sx in (-1, 1):
    foot = shade_z(sx * post_x, hud_y)
    top = hud_z + glass_hi - (glass_hi - glass_lo) * HUD_CLIP[1]
    rod("frame", (sx * post_x, hud_y, foot), (sx * post_x, hud_y, top), HUD_BAR / 2, "frame", n=6)
    rod("frame", (sx * post_x, hud_y, hud_z + glass_lo + 0.02), (sx * post_x * 0.9, hud_y + 0.07, foot), HUD_BAR / 2, "frame", n=6)
hud_low = shade_z(0.0, hud_y + 0.03)
body_top = hud_z + glass_lo - 0.004
# The display unit: from the panel's top edge up to the glass, its face (the control box)
# towards the pilot; behind the glass its top steps down to the shield.
foot_hw, top_hw, face_back, body_ahead = HUD_BODY
face_foot = PILOT_PANEL.point(0.0, SHOULDER[0][1], SHOULDER_OUT + 0.006) - PILOT_PANEL.up * SHOULDER_DROP
face_top = Vector((0.0, hud_y - face_back, body_top))
back_y = hud_y + body_ahead
back_z = shade_z(0.0, back_y) - 0.01
loft("hud_box", "hud_box", [[Vector((sx * foot_hw, face_foot.y, face_foot.z)), Vector((sx * top_hw, face_top.y, face_top.z)),
                         Vector((sx * top_hw, hud_y + 0.02, body_top)), Vector((sx * top_hw, back_y, body_top - 0.03)),
                         Vector((sx * foot_hw, back_y, back_z)), Vector((sx * foot_hw, face_foot.y + 0.02, back_z))]
                        for sx in (-1, 1)])
# The projector's lens in its top, under the glass.
box("dark", "dark", (0.0, hud_y - 0.03, body_top + 0.001), (0.16, 0.07, 0.002))
box("black", "black", (0.0, hud_y - 0.03, body_top + 0.0025), (0.14, 0.055, 0.001))


class Face:
    """The control box's face as a panel: millimetres right of its middle and down from its top."""

    def __init__(self):
        self.up = (face_top - face_foot).normalized()
        self.normal = RIGHT.cross(self.up)
        self.rot = Matrix((RIGHT, -self.normal, self.up)).transposed().to_quaternion()
        self.high = (face_top - face_foot).length * 1000

    def point(self, u, v, offset=0.0):
        return face_top + RIGHT * (u / 1000) - self.up * (v / 1000) + self.normal * offset


PANEL = Face()
fh = PANEL.high
# Its plate with a screw in each corner, the brightness and mode knobs along its foot, a row of
# switches over them and the standby sight's selector either side.
plane_box("black", "black", (-138.0, 10.0, 276.0, fh - 22.0), 0.0, 0.003)
for su in (-1, 1):
    for v in (15.0, fh - 17.0):
        knob(su * 132.0, v, 0.0025, 0.001, "metal", offset=0.003)
    plane_box("hud_box", "hud_box", (su * 100.0 - 20.0, fh * 0.5 - 20.0, 40.0, 40.0), 0.003, 0.0045)
    knob(su * 100.0, fh * 0.5, 0.015, 0.004, "frame", offset=0.0045)
    knob(su * 100.0, fh * 0.5, 0.012, 0.016, "dark", offset=0.0045)
for u in (-54.0, -18.0, 18.0, 54.0):
    knob(u, fh - 36.0, 0.0115, 0.003, "frame", offset=0.003)
    knob(u, fh - 36.0, 0.009, 0.014, "dark", offset=0.003)
for i in range(5):
    u = -48.0 + 24.0 * i
    plane_box("hud_box", "hud_box", (u - 8.0, 22.0, 16.0, 24.0), 0.003, 0.0045)
    knob(u, 34.0, 0.0045, 0.002, "frame", offset=0.0045)
    knob(u, 34.0, 0.0024, 0.013, "metal", offset=0.0045)
use()
# The approach indexer left of the HUD on a stalk (the pilot's only).
for o in [o for n, o in objs.items() if n.startswith("approach")]:
    if WSO:
        drop(o)
        continue
    at = Vector((-(post_x + 0.045), hud_y + 0.01, 0.0))
    at.z = shade_z(at.x, at.y) + 0.06
    o.location = at
    box("dark", "dark", at + Vector((0, 0.007, 0)), (0.028, 0.010, 0.068))
    box("dark", "dark", at + Vector((0, 0.007, -0.047)), (0.010, 0.010, 0.03))
# Flood lamps: either side behind the head, one under the hood over the panel.
objs["lamp"].location = Vector((-0.25, -0.05, -0.12))
objs["lamp.001"].location = Vector((0.25, -0.05, -0.12))
objs["lamp.002"].location = point(0.0, -150.0, 0.14)

bpy.data.orphans_purge(do_recursive=True)
bpy.context.view_layer.update()
print(f"seat {'wso' if WSO else 'pilot'}: stick grip {stick['grip']:.3f} m at {tuple(round(c, 3) for c in stick.location)}; "
      f"pilot panel bottom s {low_s:.3f} z {low_z:.3f}; rear panel bottom s {rlow_s:.3f} z {rlow_z:.3f}; "
      f"HUD y {hud_y:.3f} on the shield at z {hud_low + EYE[2]:.3f}")
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
