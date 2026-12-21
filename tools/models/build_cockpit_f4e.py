# Builds the F-4E Phantom II's two cockpit masters from the panel layouts, with parts of the
# F-117A's modern cockpit: the pilot's (front seat)
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_f4e.py -- \
#       assets-src/blend/cockpit_f4e_layout.json assets-src/blend/cockpit_f4e.blend
# and the weapon systems officer's (rear seat)
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_f4e.py -- \
#       assets-src/blend/cockpit_f4e_wso_layout.json assets-src/blend/cockpit_f4e_wso.blend \
#       --seat wso
# then tools/models/export.sh cockpit_f4e cockpit_f4e_wso. The layout JSONs are written by
# `UPDATE_LAYOUT=1 cargo test layout_files` from `PanelLayout::f4e` / `f4e_wso`
# (src/cockpit3d/f4e_layout.rs). Each seat's cockpit has its own panel live; the other seat's
# panel is its plate only (from the front seat the back seat's is behind the pilot's seat, from
# the back seat the pilot's is under his glare shield behind the pilot's seat).
#
# One cabin for both: the geometry is laid out in the exterior's frame (tools/models/aircraft.py
# `f4e`: x right of the centre line, s aft of the radome's tip, z up from it, metres) and built
# round the seat's eye (`AircraftSpec::eye` / its `gunner_seat`): the pilot's (0, 4.70, 1.30),
# 0.43 m behind the windscreen's bow at its sills and 0.17 m under its top, the weapon systems
# officer's (0, 6.20, 1.58), 1.4 m aft and higher. Life size (the F-117A's
# cockpit is built larger than life: its kept parts are scaled down by F117_SCALE about the eye).
#
# Kept, with their materials and control properties: the seat with the ejection handle (copied
# for the other seat; both get the Martin-Baker's tall headbox with the face curtain handle on
# it), the stick (the pilot's centre stick; the back seat has none: there the pilot's stands
# still and the radar antenna hand controller on his right console is the `stick`, a tilt
# sensing one: `tilt`), the gear handle on the pilot's panel, the HUD glass (the lead computing sight's
# combiner on the pilot's glare shield; from the back seat the sight's head only), the approach
# indexer and the flood lamps. Built here, low-poly: the throttle on the seat's left console (two
# levers swinging together about a pivot sunk in the console: the `throttle_full` and
# `throttle_pivot` anchors; the back seat's moves with the front one's); the tub under the
# canopies (walls up to the glass's sill, the sill rails), the canopy's frames from inside (the
# windscreen's bow, the front canopy's rear frame, the rear canopy's aft frame and the bulkhead
# under it), the windscreen's front pane's oval frame (lying on the inside of the flat glass),
# the black coaming from the glare shield down to the windscreen's foot (the exterior is cut
# away round the cockpit only, `CockpitView::cut` in src/aircraft.rs, so the cockpit closes
# every gap itself), the front cockpit's aft bulkhead and the deck over it to the back seat's
# panel, both instrument panels (black, their round instruments in square black cases), the
# consoles, the rudder pedals; on the live panel the radar scope (the DSCG: its round tube in a
# round black bezel on its housing, the canvas drawing the tube and the bezel's scales; the
# pilot's housing the scope's frame with its lights and knobs, the back seat's on his pedestal
# with its knobs under it; no glare hood; the pod's picture behind its screen), the attitude
# indicator's ball, the HSI, the radar warning scope, the round instruments, lights, keys,
# switches and knobs (`phantom`'s: a knob turns over its legend plate, a switch's lever leans
# over its plate). The back seat's pedestal between his knees: layout v from PED_LINE down lies
# on its sloping face (the scope and its knobs), from PED_BREAK on its upright lower part (the
# target designator set's panel), `use` choosing the plane.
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
import cold_panels  # noqa: E402
import instrument_ref  # noqa: E402

args = sys.argv[sys.argv.index("--") + 1:]
layout_path, out = args[:2]
layout = json.load(open(layout_path))
INSTRUMENTS = instrument_ref.of_layout(layout)
WSO = "--seat" in args and args[args.index("--seat") + 1] == "wso"
root = bpy.data.objects["cockpit"]

F117_SCALE = 1.4706
# The seats' eyes (x, s, z).
PILOT_EYE = (0.0, 4.70, 1.30)
WSO_EYE = (0.0, 6.20, 1.58)
EYE = WSO_EYE if WSO else PILOT_EYE
OTHER_EYE = PILOT_EYE if WSO else WSO_EYE


def C(x, s, z):
    """A point of the cabin (x right of the centre line, s aft of the radome's tip, z up) in the
    eye's frame."""
    return Vector((x - EYE[0], EYE[1] - s, z - EYE[2]))


# The glass (tools/models/aircraft.py F4_CANOPY, F4_GLASS, F4_PANE_FLAT): (s, sill z, half width
# at the sill, top) and the section's shape (fraction of the height, of the half width); the
# windscreen's sections ahead of the bow are flat across the top (the front pane) this far out.
CANOPY = [(3.20, 0.94, 0.40, 0.955), (3.40, 0.965, 0.43, 1.065), (3.80, 1.02, 0.46, 1.27),
          (4.20, 1.085, 0.47, 1.47), (4.60, 1.18, 0.48, 1.60), (5.10, 1.29, 0.48, 1.715),
          (5.65, 1.39, 0.48, 1.785), (6.20, 1.49, 0.47, 1.81), (6.71, 1.585, 0.45, 1.81)]
GLASS = [(round(math.sin(math.radians(a)), 4), round(math.cos(math.radians(a)), 4)) for a in range(0, 91, 9)]
PANE_FLAT = {3.20: 0.19, 3.40: 0.20, 3.80: 0.21}
# The front pane's plane (z at s on the centre line: F4_PANE_Z) and its oval frame's outer and
# inner (the glass's) outlines (F4_PANE_OVAL: half width at the foot, at the top's start, s of
# the foot, s where the top starts, s of the top).
PANE_Z = (3.20, 0.955, 0.52)
PANE_OVAL = [(0.13, 0.18, 3.24, 3.77, 4.12), (0.11, 0.16, 3.265, 3.77, 4.095)]
# The frames across the glass (F4_FRAMES): s at the sill, s at the top, width.
BOW = (4.27, 4.17, 0.075)
MID_FRAME = (5.70, 5.60, 0.045)
AFT_FRAME = (6.75, 6.70, 0.05)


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


def ring(s0, sill, hw, top):
    """A table row's section, the right half from the sill up to the top (x, z): as the
    exterior's (`f4_glass`), flat across the front pane's top ahead of the bow."""
    flat = PANE_FLAT.get(s0)
    if flat is None:
        return [(hw * w, sill + (top - sill) * t) for t, w in GLASS]
    t6, w6 = GLASS[-2]
    pts = [(flat + (hw - flat) * (w - w6) / (1.0 - w6), sill + (top - sill) * t / t6) for t, w in GLASS[:-1]]
    return pts + [(0.0, top)]


RINGS = [(row[0], ring(*row)) for row in CANOPY]


def section(s):
    """The glass's section at s (the exterior's rings, vertex by vertex between them)."""
    s = min(max(s, RINGS[0][0]), RINGS[-1][0])
    for (s0, a), (s1, b) in zip(RINGS, RINGS[1:]):
        if s <= s1:
            t = (s - s0) / (s1 - s0)
            return [(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t) for p, q in zip(a, b)]
    return RINGS[-1][1]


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


def pane_z(s):
    s0, z0, slope = PANE_Z
    return z0 + slope * (s - s0)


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


RIGHT = Vector((1.0, 0.0, 0.0))
# The pilot's panel: its top edge (layout v -242) at s 4.01, z 1.17, under the glare shield (the
# windscreen's bow comes down to the sills beside it); the
# back seat's: its top (v -218) at s 5.72, z 1.38, against the front canopy's rear frame.
PILOT_TILT, WSO_TILT = 12.0, 10.0
PILOT_TOP, WSO_TOP = -242.0, -218.0


def panel_at_top(top_s, top_z, top_v, tilt):
    t = math.radians(tilt)
    return Panel(C(0.0, top_s - top_v / 1000 * math.sin(t), top_z + top_v / 1000 * math.cos(t)), tilt)


PILOT_PANEL = panel_at_top(4.01, 1.17, PILOT_TOP, PILOT_TILT)
WSO_PANEL = panel_at_top(5.72, 1.38, WSO_TOP, WSO_TILT)
MAIN = WSO_PANEL if WSO else PILOT_PANEL
PANEL = MAIN


# The back seat's pedestal between his knees: layout v from PED_LINE down within PED_HALF of
# the centre line lies on its face, sloping down and aft from the panel's face at PED_LINE
# (PED_TILT from upright) to PED_BREAK, then nearly upright to PED_END
# (src/cockpit3d/f4e_layout.rs `WSO_PEDESTAL`).
PED_LINE = 40.0
PED_BREAK = 300.0
PED_END = 368.0
PED_HALF = 100.0
PED_TILT = 36.0
PED_LOWER_TILT = 4.0


def panel_from(top, top_v, tilt):
    """A plane leaning `tilt` degrees from upright whose layout v `top_v` passes through `top`."""
    t = math.radians(tilt)
    return Panel(top + Vector((0.0, math.sin(t), math.cos(t))) * (top_v / 1000), tilt)


PEDESTAL = panel_from(WSO_PANEL.point(0.0, PED_LINE) + WSO_PANEL.normal * 0.004, PED_LINE, PED_TILT)
PED_LOWER = panel_from(PEDESTAL.point(0.0, PED_BREAK), PED_BREAK, PED_LOWER_TILT)


class Wing:
    """A side panel folded `angle` degrees towards the crew about the main panel's upright
    line at layout u `side * u0`: layout points outboard of it lie on it."""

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


# The pilot's side panels outboard of his main panel's sides (WING_U, layout mm) from WING_V
# down to its foot, out to WING_OUT, folded WING_ANGLE towards him (src/cockpit3d/f4e_layout.rs
# `WING`).
WING_U, WING_V, WING_OUT, WING_ANGLE = 330.0, -46.0, 424.0, 30.0
WINGS = {side: Wing(PILOT_PANEL, side, WING_U, WING_ANGLE) for side in (-1, 1)}


def panel_at(u, v):
    """The plane a layout point is on: the back seat's pedestal, the pilot's side panels, else
    the flat panel."""
    if WSO and v >= PED_LINE and abs(u) <= PED_HALF:
        return PED_LOWER if v >= PED_BREAK else PEDESTAL
    if not WSO and abs(u) > WING_U and v >= WING_V:
        return WINGS[1 if u > 0 else -1]
    return MAIN


def use(r=None, at=None):
    """Builds on the plane the layout rectangle r (or point `at`) is on; nothing: the flat one."""
    global PANEL
    if r is not None:
        at = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
    PANEL = MAIN if at is None else panel_at(*at)


# The panels' outlines (layout mm, the right half; the left one mirrored): the pilot's top the
# scope's box in the middle, beside it a step down where the range indicator's and the radar
# warning receiver's boxes stand on its top edge as high as the scope's box (SIDE_BOXES, layout
# u from, to), after the DCS F-4E's; src/cockpit3d/f4e_layout.rs `STEP`, `SIDE_BOXES`.
PILOT_OUTLINE = [(0.0, PILOT_TOP), (198.0, PILOT_TOP), (198.0, -120.0), (330.0, -120.0), (330.0, 214.0), (0.0, 214.0)]
SIDE_BOXES = [(-302.0, -202.0), (202.0, 332.0)]
WSO_OUTLINE = [(0.0, WSO_TOP), (300.0, WSO_TOP), (356.0, -150.0), (412.0, -40.0), (412.0, 192.0), (0.0, 192.0)]
OUTLINE = WSO_OUTLINE if WSO else PILOT_OUTLINE
PANEL_DEPTH = 0.20
# Floors: the pilot's, the back seat's (raised). The front cockpit's aft bulkhead behind the
# pilot's seat, the deck over it forward of the back seat's panel.
PILOT_FLOOR = 0.24
WSO_FLOOR = 0.52
STEP_S = 5.42
DECK_Z = 1.38
# The tub: from under the glare shield back to the bulkhead under the aft frame; the walls stand
# WALL_IN inside the glass's sill.
FRONT_S = 3.80
REAR_S = 6.78
WALL_IN = 0.035
# Consoles: (inner and outer x, s from and to, top z) of each seat's.
PILOT_CONSOLE = (0.27, 0.44, 4.30, 5.40, 0.66)
WSO_CONSOLE = (0.25, 0.44, 5.85, 6.72, 0.94)
CONSOLE = WSO_CONSOLE if WSO else PILOT_CONSOLE
FLOOR = WSO_FLOOR if WSO else PILOT_FLOOR
# Seat: its cushion's top under the eye; the Martin-Baker headbox over its back (half width,
# its front off the eye, its depth, its top off the eye).
SEAT_TOP = -0.80
HEADBOX = (0.15, -0.15, 0.14, 0.09)
# The pilot's centre stick: the pivot on the floor on the centre line, the kept grip raised on a
# shaft.
STICK_S = 4.42
STICK_RAISE = 0.36
# The throttle on the seat's left console: where the hand holds its grips at idle, its travel
# forward (the chord of its arc); the pivot THROTTLE_PIVOT under the console's top, under the
# middle of the travel. The quadrant: a well in the console (half width, s from and to), its
# slotted cover QUADRANT_SUNK under the top.
THROTTLE = (-0.355, (6.13 if WSO else 4.65), CONSOLE[4] + 0.089)
THROTTLE_TRAVEL = 0.17
THROTTLE_PIVOT = 0.12
QUADRANT = (0.048, THROTTLE[1] - 0.19, THROTTLE[1] + 0.02)
QUADRANT_SUNK = 0.012
LEVER_X = 0.024
SLOT = 0.012
# The pilot's lead computing sight on the glare shield: its combiner (the HUD glass) HUD_Y m
# ahead of his eye, its half width, bottom and top off the eye (AircraftSpec::hud_scale fits the
# symbology into it), the clipped top corners (share of its half width, of its height); under
# it the sight's head, a box on the shield (half width, s from and to, its top).
HUD_Y = 0.72
HUD_GLASS = (0.088, -0.100, 0.040)
HUD_CLIP = (0.30, 0.22)
HUD_BAR = 0.008
SIGHT = (0.062, 3.90, 4.02, 1.200)
# The glare shield over the pilot's panel: its lip LIP m out of the panel's top edge, its front
# (s) behind the windscreen's bow, its top THICK over the panel's top; the coaming from it down
# to the windscreen's foot (s, z).
LIP = 0.035
THICK = 0.014
# How much lower the shield's front edge is than its back (it slopes down to the windscreen).
SHADE_DROP = 0.02
SHADE_FRONT = 3.86
FOOT = (3.22, 0.945)
# The back seat's scope hood: how far its top stands out of his panel.
HOOD = 0.055
# Segments of the round parts (bezels, buttons, knobs): low-poly.
ROUND = 16
KNOB = 8
PLATE = 0.004
BEZEL = 0.010

# --- keep, drop
KEEP = (
    "seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_", "stick", "throttle",
    "hud_glass", "approach", "lamp", "control_Action_Gear_.001",
)
SEAT = ("seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_")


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


for n in ("hsi", "screen_rwr"):
    material(n, "adi")
coloured("red", "yellow", (0.55, 0.04, 0.03))
coloured("white", "yellow", (0.80, 0.80, 0.76))
# The panels' and consoles' flat black faces (the instruments' cases blacker still).
coloured("panel_f4", "panel_grey", (0.0045, 0.0047, 0.005), 0.85)
# A dark tube's glass (dressing).
coloured("tube", "yellow", (0.012, 0.022, 0.016), 0.2)
# The sight's head: matt black.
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


# --- panel helpers (the live panel's layout; the consoles' flat tops for layout x beyond
# -/+ CONSOLE_U, read looking forward: x across a console from its middle at -/+ CONSOLE_MID, y
# aft from its front; the cold start panels, `cold::phantom`)
CONSOLE_U = 3000.0
CONSOLE_MID = 3500.0
CONSOLE_ROT = Matrix(((1.0, 0.0, 0.0), (0.0, 0.0, -1.0), (0.0, 1.0, 0.0))).transposed().to_quaternion()


def point(u, v, offset=0.0):
    if abs(u) >= CONSOLE_U:
        s = math.copysign(1, u)
        x = s * (CONSOLE[0] + CONSOLE[1]) / 2 + (u - s * CONSOLE_MID) / 1000
        return C(x, CONSOLE[2] + v / 1000, CONSOLE[4] + 0.004 + offset)
    return PANEL.point(u, v, offset)


def rect_rotation(r):
    """The frame a layout rectangle lies in: the panel's, or a console top's."""
    return CONSOLE_ROT if abs(r[0] + r[2] / 2) >= CONSOLE_U else PANEL.rot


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
    return box(name, mat, c, ((w + 2 * margin) / 1000, abs(raise_m), (h + 2 * margin) / 1000), rect_rotation(r))


def bezel(r, offset, height=0.008, lip=0.003):
    """A round black bezel standing `height` out of the panel at `offset` round the rectangle r's
    inscribed circle, the instrument's square black case behind it with a screw in each corner."""
    me = cylinder_mesh("black", min(r[2], r[3]) / 2000 + lip, height, "black", n=ROUND)
    mesh_object("black", me, rect_point(r, offset), PANEL.rot)
    flat = min(r[2], r[3]) / 2000 + lip + 0.002
    deep = offset + 0.004
    mesh_object("black", box_mesh("black", (2 * flat, deep, 2 * flat), "black", (0.0, -deep / 2, 0.0)), rect_point(r, 0.0), PANEL.rot)
    for sx in (-1, 1):
        for sz in (-1, 1):
            p = Vector((sx * (flat - 0.0045), -deep, sz * (flat - 0.0045)))
            mesh_object("metal", cylinder_mesh("metal", 0.0020, 0.001, "metal", n=KNOB), rect_point(r, 0.0) + PANEL.rot @ p, PANEL.rot)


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
    mesh_object("atlas", me, rect_point(r, offset), rect_rotation(r), props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})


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
    face and a highlight frame."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    height, travel = 0.006, 0.004
    c = empty(control_name(effect), rect_point(r, offset), PANEL.rot, props={"control": effect, "kind": kind, "half": [hw, hh], "height": height, "travel": travel})
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    mesh_object("dark", box_mesh("dark", (2 * hw, height - 0.0004, 2 * hh), "dark", (0, -(height - 0.0004) / 2, 0)), (0, 0, 0), parent=moving)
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
    mesh_object("metal", box_mesh("metal", (0.0034, 0.016, 0.0034), "metal", (0.0, -0.008, 0.0)), (0, 0, 0), parent=moving)
    mesh_object("metal", cylinder_mesh("metal", 0.0026, 0.004, "metal", centre=(0.0, -0.014, 0.0), n=KNOB), (0, 0, 0), parent=moving)
    highlight(c, hw, hh, 0.001)


def knob_control(key, r, offset, effect, sweep=None):
    """A rotary knob over its legend plate: a dark skirt, the knob (the `moving` part, turned to
    its position about the control's face normal) with its top the atlas face (its index)."""
    x, y, w, h = r
    rad = min(w, h) / 2000
    height = 0.012 if rad > 0.008 else 0.010
    props = {"control": effect, "kind": "knob", "half": [rad, rad], "height": height, "travel": 0.0}
    if sweep is not None:
        props["sweep"] = sweep
    c = empty(control_name(effect), rect_point(r, offset), PANEL.rot, props=props)
    mesh_object("black", cylinder_mesh("black", rad + 0.0015, 0.003, "black", n=ROUND), (0, 0, 0), parent=c)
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


def outline_loop(outline):
    """A panel outline (right half) closed round both halves."""
    half = [(u, v) for u, v in outline]
    loop = [(-u, v) for u, v in reversed(half[1:-1])] + half[1:-1]
    return [(-half[0][0], half[0][1])] + loop if half[0][0] != 0.0 else loop


def panel_body(name, mat, panel, outline, depth):
    """A panel's plate: its face on the panel plane from the outline (right half, mirrored), its
    body `depth` m deep behind it."""
    loop = outline_loop(outline)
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


def top_v(outline, u):
    """A panel's top edge (layout v) at layout u."""
    a = abs(u)
    edge = outline[1:-1]
    if a <= edge[0][0]:
        return edge[0][1]
    for (u0, v0), (u1, v1) in zip(edge, edge[1:]):
        if u0 <= a <= u1 and u1 > u0:
            return v0 + (v1 - v0) * (a - u0) / (u1 - u0)
    return edge[-1][1]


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


# --- the tub: floors, walls up to the glass's sill, the canopy's sill rails
cbox("dark", (-0.46, 0.46), (FRONT_S, STEP_S), (PILOT_FLOOR - 0.02, PILOT_FLOOR))
cbox("dark", (-0.46, 0.46), (STEP_S, REAR_S + 0.02), (WSO_FLOOR - 0.02, WSO_FLOOR))
STATIONS = [FRONT_S, 4.00, 4.20, 4.40, 4.60, 4.90, 5.10, 5.40, 5.65, 5.95, 6.20, 6.50, REAR_S]
for side in (-1, 1):
    wall, rail = [], []
    for s in STATIONS:
        sill, hw, _ = canopy(s)
        xi = hw - WALL_IN
        wall.append([C(side * a, s, b) for a, b in ((xi, PILOT_FLOOR - 0.02), (xi, sill + 0.004), (xi + 0.03, sill + 0.004), (xi + 0.03, PILOT_FLOOR - 0.02))])
    for s in STATIONS + [REAR_S + 0.04]:
        sill, hw, _ = canopy(s)
        xi = hw - WALL_IN
        rail.append([C(side * a, s, b) for a, b in ((xi - 0.012, sill - 0.024), (xi - 0.012, sill + 0.012), (xi + 0.034, sill + 0.012), (xi + 0.034, sill - 0.024))])
    loft("panel_grey", "panel_grey", wall)
    loft("frame", "frame", rail)

# The bulkhead behind the back seat under the aft frame, up to the glass (the spine behind it).
loft("panel_grey", "panel_grey", [glass_section(s, 9.0, 0.02, WSO_FLOOR) for s in (REAR_S, REAR_S + 0.05)])


# --- the canopy's frames from inside (the exterior's are cut away round the cockpit)
def hoop(s_sill, s_top, width, depth, inset=0.010, n=2):
    """A frame across the glass from sill to sill just inside it, leaning from s_sill at the
    sills to s_top over the top as the exterior's (F4_FRAMES), `width` m along the cabin and
    `depth` m deep."""
    ts = [t for t, _ in GLASS]
    right = []
    for i in range(len(ts) - 1):
        for k in range(n):
            right.append(ts[i] + (ts[i + 1] - ts[i]) * k / n)
    right.append(1.0)

    def at(t, ds):
        s = s_sill + (s_top - s_sill) * t + ds
        pts = section(s)
        # Along the section's vertices (each at its share of the height, as the exterior's).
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
            d = Vector((x, 0.0, z - (sill + 0.08))).normalized()
            o = Vector((x, 0.0, z)) - d * inset
            q = o - d * depth
            outer.append(C(o.x, s, o.z))
            inner.append(C(q.x, s, q.z))
        secs.append((outer, inner))
    bm = bmesh.new()
    vs = [[[bm.verts.new(p) for p in row] for row in pair] for pair in secs]
    m = len(secs[0][0])
    for i in range(m - 1):
        (fo, fi), (bo, bi) = vs
        for quad in ((fo[i], fo[i + 1], bo[i + 1], bo[i]), (fi[i], bi[i], bi[i + 1], fi[i + 1]),
                     (fo[i], fi[i], fi[i + 1], fo[i + 1]), (bo[i], bo[i + 1], bi[i + 1], bi[i])):
            bm.faces.new(quad)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return mesh_object("frame", finish("frame", bm, "frame"), (0, 0, 0))


hoop(BOW[0], BOW[1], BOW[2], 0.030)
# Its legs on down the walls from the glass's sills to the side rails, beside the pilot's panel.
BOW_LEG = (0.045, 0.28)
for side in (-1, 1):
    sill, hw, _ = canopy(BOW[0])
    xs_ = sorted((side * (hw - 0.005), side * (hw - BOW_LEG[0])))
    cbox("frame", tuple(xs_), (BOW[0] - BOW[2] / 2, BOW[0] + BOW[2] / 2), (sill - BOW_LEG[1], sill + 0.01))
# The rear view mirrors on the bow either side of the sight's view: a dark back on a stalk,
# the glass towards the crew.
for mx in (-0.24, 0.24):
    s_ = BOW[1] + (BOW[0] - BOW[1]) * 0.2
    mz = glass_z(s_, mx) - 0.050
    back = C(mx, s_ + BOW[2] / 2 + 0.012, mz)
    rod("frame", back + Vector((0, 0.008, 0.018)), back + Vector((0, 0.008, 0.04)), 0.005, "frame", n=6)
    box("dark", "dark", back, (0.070, 0.010, 0.032))
    box("frame", "frame", back + Vector((0, -0.0055, 0)), (0.064, 0.002, 0.027))
hoop(MID_FRAME[0], MID_FRAME[1], MID_FRAME[2], 0.022)
# The back seat's windshield inside the front canopy's rear frame (on the deck between the
# cockpits): its frame an arch inside the canopy's, a sill bar across its foot.
WINDSHIELD = (5.57, 0.045, 0.020)
ws_s, ws_in, ws_w = WINDSHIELD
hoop(ws_s, ws_s, ws_w, 0.020, inset=ws_in)
cbox("frame", (-(canopy(ws_s)[1] - WALL_IN), canopy(ws_s)[1] - WALL_IN), (ws_s - ws_w / 2, ws_s + ws_w / 2), (DECK_Z, DECK_Z + 0.025))
hoop(AFT_FRAME[0], AFT_FRAME[1], AFT_FRAME[2], 0.025)


def oval(hw0, hw1, s0, s1, s2, n=7):
    """The right half of an oval on the front pane, (x, s) from the foot's middle round to the
    top (aircraft.py `f4_oval`)."""
    pts = [(0.0, s0), (hw0 - 0.03, s0), (hw0, s0 + 0.03), (0.5 * (hw0 + hw1), 0.5 * (s0 + s1)), (hw1, s1)]
    for k in range(1, n + 1):
        a = math.radians(90.0 * k / n)
        pts.append((hw1 * math.cos(a), s1 + (s2 - s1) * math.sin(a)))
    return pts


def pane_frame(front=0.010, thick=0.012):
    """The windscreen's front pane's oval frame from inside: a band between the outer and the
    inner outline lying under the flat glass (`front` to `front + thick` m in from it)."""
    slope = PANE_Z[2]
    k = 1.0 / math.hypot(1.0, slope)

    def under(x, s, d):
        # In from the plane along its normal (up and forward out of the windscreen).
        return C(x, s + slope * k * d, pane_z(s) - k * d)

    outer, inner = [oval(*o, n=10) for o in PANE_OVAL]
    for sx in (-1, 1):
        o = [(sx * x, s) for x, s in outer]
        i = [(sx * x, s) for x, s in inner]
        bm = bmesh.new()
        rows = []
        for (xo, so), (xi, si) in zip(o, i):
            rows.append([bm.verts.new(p) for p in (under(xo, so, front), under(xi, si, front), under(xi, si, front + thick), under(xo, so, front + thick))])
        for a, b in zip(rows, rows[1:]):
            for q in range(4):
                bm.faces.new((a[q], a[(q + 1) % 4], b[(q + 1) % 4], b[q]))
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        mesh_object("frame", finish("frame", bm, "frame"), (0, 0, 0))


pane_frame()

# --- the pilot's panel, its glare shield and the coaming down to the windscreen's foot (in both
# cockpits: from the back seat the shield and the sight show over the pilot's seat)
PP = PILOT_PANEL
panel_body("panel_f4", "panel_f4", PP, PILOT_OUTLINE, PANEL_DEPTH)
# The side panels: plates folded towards the pilot from the main panel's sides, their bodies
# back behind them.
for side, wing in WINGS.items():
    face_ = [wing.point(side * u, v) for u, v in ((WING_U, WING_V), (WING_OUT, WING_V), (WING_OUT, PILOT_OUTLINE[-1][1]), (WING_U, PILOT_OUTLINE[-1][1]))]
    bm = bmesh.new()
    front = [bm.verts.new(p) for p in face_]
    back = [bm.verts.new(p - wing.normal * 0.10) for p in face_]
    bm.faces.new(front)
    bm.faces.new(back[::-1])
    for i in range(4):
        j = (i + 1) % 4
        bm.faces.new((front[i], back[i], back[j], front[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    mesh_object("panel_f4", finish("panel_f4", bm, "panel_f4"), (0, 0, 0))
# The glare shield: a hood over the scope's box only, straight back to front, its rim arching
# up a little (RIM m in the middle); its cheeks down to the panel's top edge beside the box.
BOX = PILOT_OUTLINE[1][0] / 1000
STEP_Z = PP.cabin(BOX * 1000, PILOT_OUTLINE[2][1])[1]
xs = [-BOX, -0.15, -0.08, 0.0, 0.08, 0.15, BOX]
RIM = 0.015


def rim(x):
    return RIM * max(0.0, 1.0 - (x / BOX) ** 2)


shade_back = [PP.point(x * 1000, PILOT_TOP) + PP.up * (THICK + rim(x)) + PP.normal * LIP for x in xs]
lip_low = [PP.point(x * 1000, PILOT_TOP) + PP.normal * LIP - PP.up * 0.006 for x in xs]
top_z = PP.cabin(0.0, PILOT_TOP)[1] + THICK
shade_front = [C(x, SHADE_FRONT, top_z + rim(x) - SHADE_DROP) for x in xs]
down = Vector((0.0, 0.0, -THICK))
loft("black", "black", [[b, f, f + down, l] for b, f, l in zip(shade_back, shade_front, lip_low)])
for side in (0, -1):
    b, f = shade_back[side], shade_front[side]
    cheek = [b, f, Vector((f.x, f.y, STEP_Z - EYE[2])), Vector((b.x, b.y, STEP_Z - EYE[2]))]
    loft("black", "black", [cheek, [p + Vector((0.012 if side == 0 else -0.012, 0, 0)) for p in cheek]])
# The coaming ahead of it: down from the shield's front edge, and beside the box from the
# panel's top edge, to the windscreen's sill and along it to the windscreen's foot, out to the
# glass either side (it closes the cabin where the exterior is cut away; beside the box it lies
# low, the windscreen's side panels showing down to it past the side boxes).
DECK = [SHADE_FRONT, SHADE_FRONT - 0.03, 3.70, 3.58, 3.47, 3.38, 3.28, FOOT[0]]
deck_end = glass_half(SHADE_FRONT, STEP_Z) - 0.006
deck_xs = [x for x in (0.24, 0.30, 0.36) if x < deck_end] + [deck_end]
sections = [(-x, C(-x, SHADE_FRONT, STEP_Z + 0.004)) for x in reversed(deck_xs)]
sections.append((-BOX - 0.004, C(-BOX - 0.004, SHADE_FRONT, STEP_Z + 0.004)))
sections += list(zip(xs, shade_front))
sections.append((BOX + 0.004, C(BOX + 0.004, SHADE_FRONT, STEP_Z + 0.004)))
sections += [(x, C(x, SHADE_FRONT, STEP_Z + 0.004)) for x in deck_xs]
deck = []
for x, first in sections:
    u = x / deck_end
    row = [first]
    for s in DECK[1:]:
        z = canopy(s)[0] - 0.004
        half = max(glass_half(s, z) - 0.006, 0.02)
        row.append(C(u * half, s, z))
    deck.append(row + [q + down for q in reversed(row)])
loft("black", "black", deck)
# The lip's underside back to the panel.
loft("black", "black", [[l, l - PP.normal * LIP, l - PP.normal * LIP + PP.up * 0.004, l + PP.up * 0.004] for l in lip_low])


def shade_z(x, y):
    """The glare shield's top at eye-frame (x, y) (over the pilot's panel)."""
    X = x + EYE[0]
    for i in range(len(xs) - 1):
        if xs[i] <= X <= xs[i + 1]:
            t = (X - xs[i]) / (xs[i + 1] - xs[i])
            b = shade_back[i].lerp(shade_back[i + 1], t)
            f = shade_front[i].lerp(shade_front[i + 1], t)
            k = min(max((y - b.y) / (f.y - b.y), 0.0), 1.0)
            return b.z + (f.z - b.z) * k
    return shade_back[0].z


# Behind the pilot's panel, closing the cabin where the exterior is cut away: the front bulkhead
# ahead of the panel's body from the floor up to the windscreen's sill, and either side of the
# panel from its sides out to the walls a shelf from the coaming back over the side panels.
fb = canopy(FRONT_S)
cbox("dark", (-(fb[1] - WALL_IN + 0.03), fb[1] - WALL_IN + 0.03), (FRONT_S - 0.02, FRONT_S), (PILOT_FLOOR - 0.02, fb[0] + 0.004))
shelf_s = WINGS[1].point(WING_OUT, WING_V).y
for side in (-1, 1):
    x0, x1 = PILOT_OUTLINE[-2][0] / 1000, canopy(4.10)[1] - WALL_IN + 0.01
    cbox("black", tuple(sorted((side * x0, side * x1))), (SHADE_FRONT - 0.03, EYE[1] - shelf_s + 0.02), (STEP_Z - 0.01, STEP_Z + 0.004))
# Under the pilot's panel: the knee wall and its lid; the rudder pedals.
low_s, low_z = PP.cabin(0.0, PILOT_OUTLINE[-1][1])
cbox("dark", (-0.44, 0.44), (low_s - 0.12, low_s - 0.10), (PILOT_FLOOR, low_z))
cbox("dark", (-0.44, 0.44), (low_s - 0.12, low_s + 0.004), (low_z - 0.02, low_z))
for dx in (-0.12, 0.12):
    cbox("black", (dx - 0.045, dx + 0.045), (low_s - 0.08, low_s - 0.065), (PILOT_FLOOR + 0.08, PILOT_FLOOR + 0.20))
    cbox("frame", (dx - 0.008, dx + 0.008), (low_s - 0.095, low_s - 0.08), (PILOT_FLOOR, PILOT_FLOOR + 0.14))

# --- behind the pilot's seat: the front cockpit's aft bulkhead up to the deck, the deck forward
# of the back seat's panel; the back seat's panel under its glare shield and the scope's hood
for s0, s1 in ((STEP_S - 0.02, STEP_S),):
    cbox("panel_grey", (-(canopy(s0)[1] - WALL_IN), canopy(s0)[1] - WALL_IN), (s0, s1), (PILOT_FLOOR, DECK_Z))
WP = WSO_PANEL
w_top_s, w_top_z = WP.cabin(0.0, WSO_TOP)
deck_rows = []
for s in (STEP_S - 0.02, 5.55, w_top_s + 0.02):
    sill, hw, _ = canopy(s)
    half = min(glass_half(s, DECK_Z), hw) - 0.006
    deck_rows.append([C(-half, s, DECK_Z), C(half, s, DECK_Z), C(half, s, DECK_Z - 0.012), C(-half, s, DECK_Z - 0.012)])
loft("black", "black", deck_rows)
panel_body("panel_f4", "panel_f4", WP, WSO_OUTLINE, 0.14)
if WSO:
    # His pedestal between his knees: from the panel's face down its sloping face and its
    # upright lower part to the floor, back under the panel to the floor (a block across).
    floor_z = WSO_FLOOR - EYE[2]
    ped_end = PED_LOWER.point(0.0, PED_END)
    under = WP.point(0.0, WSO_OUTLINE[-1][1])
    side = [
        WP.point(0.0, PED_LINE),
        PEDESTAL.point(0.0, PED_LINE),
        PEDESTAL.point(0.0, PED_BREAK),
        ped_end,
        Vector((0.0, ped_end.y, floor_z)),
        Vector((0.0, under.y + 0.02, floor_z)),
        under,
    ]
    half_ = PED_HALF / 1000 + 0.004
    loft("dark", "dark", [[p_ + Vector((x_, 0.0, 0.0)) for p_ in side] for x_ in (-half_, half_)])
w_low_s, w_low_z = WP.cabin(0.0, WSO_OUTLINE[-1][1])
cbox("dark", (-0.40, 0.40), (w_low_s - 0.10, w_low_s - 0.08), (WSO_FLOOR, w_low_z))
cbox("dark", (-0.40, 0.40), (w_low_s - 0.10, w_low_s + 0.004), (w_low_z - 0.02, w_low_z))
for dx in (-0.12, 0.12):
    cbox("black", (dx - 0.045, dx + 0.045), (w_low_s - 0.07, w_low_s - 0.055), (WSO_FLOOR + 0.08, WSO_FLOOR + 0.20))
    cbox("frame", (dx - 0.008, dx + 0.008), (w_low_s - 0.085, w_low_s - 0.07), (WSO_FLOOR, WSO_FLOOR + 0.14))
# His glare shield over the panel's top: a lip out of its top edge, back to the deck.
ww = WSO_OUTLINE[-2][0] / 1000
wxs = [-ww, -0.30, 0.0, 0.30, ww]
w_back = [WP.point(x * 1000, top_v(WSO_OUTLINE, x * 1000)) + WP.up * 0.012 + WP.normal * 0.03 for x in wxs]
w_front = [Vector((p.x, C(0, w_top_s + 0.02, 0).y, max(p.z, C(0, 0, DECK_Z).z))) for p in w_back]
loft("black", "black", [[b, f, f - Vector((0, 0, 0.012)), b - Vector((0, 0, 0.012))] for b, f in zip(w_back, w_front)])


# --- the consoles either side of the seat (the other seat's: plain boxes), with their fittings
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


for (xin, xout, s0, s1, top), floor, own in ((PILOT_CONSOLE, PILOT_FLOOR, not WSO), (WSO_CONSOLE, WSO_FLOOR, WSO)):
    for side in (-1, 1):
        x = sorted((side * xin, side * xout))
        if own and side < 0:
            # Round the throttle quadrant's well.
            qx, q0, q1 = THROTTLE[0] - QUADRANT[0], QUADRANT[1], QUADRANT[2]
            qx = (qx, qx + 2 * QUADRANT[0])
            well = top - THROTTLE_PIVOT - 0.04
            for xs_, ss, z1 in (((x[0], qx[0]), (s0, s1), top), ((qx[1], x[1]), (s0, s1), top),
                                (qx, (s0, q0), top), (qx, (q1, s1), top), (qx, (q0, q1), well)):
                cbox("panel_grey", xs_, ss, (floor, z1))
            for xs_, ss in (((x[0] + 0.006, qx[0]), (s0 + 0.01, s1 - 0.01)), ((qx[1], x[1] - 0.006), (s0 + 0.01, s1 - 0.01)),
                            (qx, (s0 + 0.01, q0)), (qx, (q1, s1 - 0.01))):
                cbox("panel_f4", xs_, ss, (top, top + 0.004))
            continue
        cbox("panel_grey", x, (s0, s1), (floor, top))
        cbox("panel_f4", (x[0] + 0.006, x[1] - 0.006), (s0 + 0.01, s1 - 0.01), (top, top + 0.004))
CT = CONSOLE[4] + 0.004
if WSO:
    # His left console: the radar set's controls ahead of the throttle (the mode and range
    # knobs, the switches), the radios behind; the right one: the Pave Spike's control panel
    # behind the hand controller, the navigation computer, the lights.
    console_panel(-0.44, -0.40, 5.88, 6.30, CT, ["k", "t", "t", "k"])
    console_panel(-0.44, -0.27, 6.34, 6.50, CT, ["KkkK", "tttt"])
    console_panel(-0.44, -0.27, 6.53, 6.70, CT, ["ww", "kKKk"])
    console_panel(0.27, 0.44, 6.14, 6.36, CT, ["tgtg", "KkkK", "ww"])
    console_panel(0.27, 0.44, 6.39, 6.54, CT, ["bbbbb", "bbbbb"])
    console_panel(0.27, 0.44, 6.57, 6.70, CT, ["kKk", "ttt"])
else:
    # The pilot's left console: the fuel panel and the flaps switch ahead of the throttle, the
    # lights behind it; the right one: the radios, the IFF, the navigation panel.
    console_panel(-0.44, -0.40, 4.34, 4.70, CT, ["t", "k", "T", "k"])
    console_panel(-0.44, -0.27, 4.93, 5.08, CT, ["tTtg", "kkk"])
    console_panel(0.27, 0.44, 4.34, 4.62, CT, ["ww", "kKKk", "tttt", "bbbbb"])
    console_panel(0.27, 0.44, 4.66, 4.88, CT, ["tgtg", "KkkK", "kttk"])
    console_panel(0.27, 0.44, 5.02, 5.08, CT, ["kKk"])
    # The cold start panels (`cold::phantom`): ENGINE START on the left console, GENERATORS on
    # the right one (their faces are the layout's; here their plates' bodies).
    for f in layout["faces"]:
        if f["key"].startswith("Item(ColdPlate(") and abs(f["rect"][0]) >= CONSOLE_U:
            panel_box("black", "black", f["rect"], PLATE)
    console_panel(-0.44, -0.27, 5.11, 5.38, CT, ["kkk", "tt", "kk"])
    console_panel(0.27, 0.44, 5.11, 5.38, CT, ["tKt", "kk", "tt"])



def wall_panel(side, s0, s1, z0, z1, rows):
    """A panel on the tub's wall over a console (side -1 the left wall), s0..s1 along it, z0..z1
    up it, its fittings in rows from the top facing inboard: k knob, t toggle, w window."""
    x = min(canopy(s)[1] for s in (s0, s1)) - WALL_IN - 0.004
    cbox("panel_f4", tuple(sorted((side * x, side * (x - 0.008)))), (s0, s1), (z0, z1))
    inward = Vector((-side, 0.0, 0.0))
    rot = Vector((0.0, -1.0, 0.0)).rotation_difference(inward)
    face_x = side * (x - 0.008)
    for i, row in enumerate(rows):
        z = z1 - (z1 - z0) * (i + 0.5) / len(rows)
        for j, c in enumerate(row):
            p = C(face_x, s0 + (s1 - s0) * (j + 0.5) / len(row), z)
            if c in "kK":
                r = 0.006 if c == "k" else 0.009
                mesh_object("dark", cylinder_mesh("dark", r + 0.003, 0.002, "dark", n=KNOB), p, rot)
                mesh_object("metal", cylinder_mesh("metal", r, 0.011, "metal", n=KNOB), p + inward * 0.002, rot)
            elif c == "t":
                mesh_object("dark", cylinder_mesh("dark", 0.005, 0.003, "dark", n=KNOB), p, rot)
                rod("metal", p + inward * 0.002, p + inward * 0.016 + Vector((0, 0, 0.005)), 0.0018, "metal", n=6)
            elif c == "w":
                box("tube", "tube", p + inward * 0.001, (0.002, 0.026, 0.010))


# The walls over the consoles: the sub-panels (circuit breakers, lights, the canopy's and the
# oxygen's controls), a grab handle along the sill.
for (xin, xout, s0, s1, top) in (PILOT_CONSOLE, WSO_CONSOLE):
    for side in (-1, 1):
        wall_panel(side, s0 + 0.04, s1 - 0.06, top + 0.03, top + 0.17, ["kkkkk", "tttttt", "w.k.w"])
        sill = max(canopy(s)[0] for s in (s0, s1))
        x = min(canopy(s)[1] for s in (s0, s1)) - WALL_IN - 0.03
        rod("frame", C(side * x, s0 + 0.10, sill - 0.06), C(side * x, s1 - 0.12, sill - 0.06), 0.008, "frame", n=6)
        for s_ in (s0 + 0.10, s1 - 0.12):
            rod("frame", C(side * x, s_, sill - 0.06), C(side * (x + 0.026), s_, sill - 0.06), 0.006, "frame", n=6)

# The back seat's radar antenna hand controller at the front of his right console: a plate, a
# boot, the grip on a short stem leaning a little forward with its thumb button (in his cockpit
# it is the `stick`, sensing the hand's tilt: it slews the sensor of interest's cursor and the
# pod). Its plate and boot in both cockpits.
HC = (0.355, 5.98, WSO_CONSOLE[4] + 0.004)
cbox("black", (0.28, 0.43), (5.88, 6.10), (HC[2] - 0.004, HC[2] + 0.002))
hc = C(*HC)
mesh_object("rubber", cylinder_mesh("rubber", 0.030, 0.022, "rubber", axis="Z", n=12), hc)
HC_PIVOT = hc + Vector((0, 0, 0.018))
hc_tip = hc + Vector((0.0, 0.012, 0.110))
hc_parts = [
    rod("metal", HC_PIVOT, hc + Vector((0.0, 0.004, 0.05)), 0.009, "metal"),
    rod("rubber", hc + Vector((0.0, 0.004, 0.045)), hc_tip, 0.018, "rubber", n=10),
    box("rubber", "rubber", hc_tip + Vector((0.0, -0.004, 0.004)), (0.040, 0.046, 0.016)),
    mesh_object("red", cylinder_mesh("red", 0.005, 0.005, "red", axis="Z", n=KNOB), hc_tip + Vector((-0.010, 0.006, 0.014))),
    box("dark", "dark", hc + Vector((0.0, 0.026, 0.075)), (0.010, 0.012, 0.022)),
]
HC_GRIP = (hc_tip - Vector((0.0, 0.0, 0.03)) - HC_PIVOT).z
if not WSO:
    for o in hc_parts:
        drop(o)

# --- the live panel's displays
scr = layout["screens"]


def superellipse(theta, a, b, n):
    c, s_ = abs(math.cos(theta)), abs(math.sin(theta))
    return ((c / a) ** n + (s_ / b) ** n) ** (-1.0 / n)


SEG = 56


def tube_mesh(name, a, b, mat, bulge, n_shape=2.0, rings=5):
    """A tube's glass: a pillowed face inside the superellipse (half axes a, b, m; exponent
    n_shape: 2 round) in the local XZ plane, its middle `bulge` towards the crew (-Y), UVs 0..1
    across its rectangle."""
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new()
    coords = {}

    def vert(k, i):
        f = k / rings
        th = 2 * math.pi * i / SEG
        r = f * superellipse(th, a, b, n_shape)
        v = bm.verts.new((r * math.cos(th), -bulge * (1.0 - f * f), r * math.sin(th)))
        coords[v] = (0.5 + r * math.cos(th) / (2 * a), 0.5 + r * math.sin(th) / (2 * b))
        return v

    mid = bm.verts.new((0.0, -bulge, 0.0))
    coords[mid] = (0.5, 0.5)
    loops = [[vert(k, i) for i in range(SEG)] for k in range(1, rings + 1)]
    for i in range(SEG):
        j = (i + 1) % SEG
        bm.faces.new((mid, loops[0][i], loops[0][j]))
        for a_, b_ in zip(loops, loops[1:]):
            bm.faces.new((a_[i], b_[i], b_[j], a_[j]))
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = coords[l.vert]
    return finish(name, bm, mat, smooth=True)


def bezel_ring(name, mat, inner, outer, front, inner_back, outer_back):
    """A bezel between two outlines (functions of the angle giving (x, z), m) in the local XZ
    plane: its front face at local y -front, its inner wall back to -inner_back and its outer
    wall back to -outer_back."""
    bm = bmesh.new()
    rows = []
    for i in range(SEG):
        th = 2 * math.pi * i / SEG
        (ix, iz), (ox, oz) = inner(th), outer(th)
        rows.append([bm.verts.new(p) for p in ((ix, -inner_back, iz), (ix, -front, iz), (ox, -front, oz), (ox, -outer_back, oz))])
    for i in range(SEG):
        a, b = rows[i], rows[(i + 1) % SEG]
        for k in range(3):
            bm.faces.new((a[k], a[k + 1], b[k + 1], b[k]))
    return finish(name, bm, mat)


def circle(rad):
    return lambda th: (rad * math.cos(th), rad * math.sin(th))


def tube_screen(mat, r, offset, bulge, lip=0.005, height=0.012):
    """A round tube (the attitude indicator's ball, the radar warning scope): its domed face
    (its middle `bulge` m out) in a bezel standing `height` out of the panel, a rim round it."""
    # A library instrument in the attitude indicator's or the HSI's place.
    if instrument_ref.screen(face, mat, r, max(offset, PLATE + 0.0005)):
        return
    bezel(r, offset, height, lip)
    rad = min(r[2], r[3]) / 2000
    mesh_object(mat, tube_mesh(mat, rad, rad, mat, bulge), rect_point(r, offset + height + 0.0006), PANEL.rot, props={"no_shadow": True})
    rim = bezel_ring("black", "black", circle(rad + 0.0005), circle(rad + lip), 0.004 + bulge * 0.5, 0.0, 0.0)
    mesh_object("black", rim, rect_point(r, offset + height), PANEL.rot)


def round_screen(mat, r, offset, lip=0.004, height=0.010):
    """A flat round instrument under its glass (the HSI): a disc in a bezel."""
    # A library instrument in the attitude indicator's or the HSI's place.
    if instrument_ref.screen(face, mat, r, max(offset, PLATE + 0.0005)):
        return
    bezel(r, offset, height, lip)
    rad = min(r[2], r[3]) / 2000
    mesh_object(mat, disc_mesh(mat, rad, mat, n=40), rect_point(r, offset + height + 0.0005), PANEL.rot, props={"no_shadow": True})


# The radar scope's housing: how far it stands out of the panel; the round bezel's width
# round the tube.
HOUSING = 0.012
SCOPE_RIM = 0.009
housings = []


def square(half):
    """A square's outline of half side `half` (m), as a function of the angle (bezel_ring)."""
    return lambda th: (superellipse(th, half, half, 60.0) * math.cos(th), superellipse(th, half, half, 60.0) * math.sin(th))


def scope(key, cam, margins):
    """The radar scope (the DSCG): its round tube (the screen; the pod's picture `cam` just
    behind it) back in a round black bezel on its housing, the housing (its margins round the
    screen, mm: aside, over, under) standing HOUSING out of the panel, its face closed round the
    bezel; no hood."""
    x, y, w, h = scr[key]
    ms, mt, mb = margins
    house = (x - ms, y - mt, w + 2 * ms, h + mt + mb)
    housings.append(house)
    hole = (x - 2.0, y - 2.0, w + 4.0, h + 4.0)
    frame("dark", house, hole, 0.0, HOUSING)
    plane_box("black", "black", hole, 0.0, 0.001)
    rad = min(w, h) / 2000
    origin = rect_point(scr[key], 0.0)
    mesh_object("screen_" + key, tube_mesh("screen_" + key, rad, rad, "screen_" + key, 0.004, 2.0, rings=7), rect_point(scr[key], HOUSING - 0.006), PANEL.rot, props={"no_shadow": True})
    mesh_object(cam, quad_mesh(cam, w / 1000, h / 1000, cam), rect_point(scr[key], HOUSING - 0.0085), PANEL.rot, props={"no_shadow": True})
    # The housing's face round the bezel, closing the square hole's corners.
    half = max(w, h) / 2000 + 0.0025
    corners = bezel_ring("dark", "dark", circle(rad + SCOPE_RIM - 0.002), square(half), HOUSING, 0.0, 0.0)
    mesh_object("dark", corners, origin, PANEL.rot)
    # The round bezel round the tube, standing out of the housing's face.
    mesh_object("black", bezel_ring("black", "black", circle(rad + 0.0012), circle(rad + SCOPE_RIM), HOUSING + 0.004, HOUSING - 0.010, HOUSING - 0.001), origin, PANEL.rot)
    # A screw in each corner of the face.
    for sx in (-1, 1):
        for sz in (-1, 1):
            p = Vector((sx * (half - 0.006), -(HOUSING + 0.0005), sz * (half - 0.006)))
            mesh_object("metal", cylinder_mesh("metal", 0.002, 0.001, "metal", n=KNOB), origin + PANEL.rot @ p, PANEL.rot)


def on_housing(r):
    """A layout rectangle on a scope's housing: its keys stand on the housing's face."""
    u, v = centre(r)
    return any(hx < u < hx + hw and hy < v < hy + hh for hx, hy, hw, hh in housings)


faces = {f["key"]: f["rect"] for f in layout["faces"]}
if WSO:
    plates = [
        ("black", (-160.0, -207.0, 302.0, 70.0)),  # clock, accelerometer, turn, lights
        ("black", (-336.0, -20.0, 236.0, 106.0)),  # the radar's, weapons' and scope's keys
        ("black", (126.0, -14.0, 204.0, 24.0)),  # the pod's and the up-front keys
        ("black", (-96.0, 296.0, 192.0, 64.0)),  # the target designator set
    ]
else:
    plates = [
        ("black", (-330.0, -82.0, 86.0, 34.0)),  # the head up display indicator lights
        ("black", (-263.0, -6.0, 40.0, 30.0)),  # GUN
        ("black", (-330.0, 18.0, 160.0, 116.0)),  # stations, delivery knob, missile lights
        ("black", (-330.0, 134.0, 158.0, 76.0)),  # weapon selector, CW, interlock
        ("black", (-424.0, -44.0, 90.0, 128.0)),  # gear lights, flaps, brake, autopilot, master arm
        ("black", (-424.0, 138.0, 44.0, 74.0)),  # the gear handle
        ("black", (-150.0, 108.0, 66.0, 86.0)),  # selective jettison
        ("black", (-90.0, 150.0, 150.0, 52.0)),  # the pedestal's keys
        ("dark", (158.0, -68.0, 94.0, 282.0)),  # the right main panel
        ("black", (338.0, 8.0, 82.0, 107.0)),  # telelight panel
        ("black", (250.0, -4.0, 80.0, 54.0)),  # countermeasures
        ("black", (250.0, 50.0, 80.0, 38.0)),  # EMV
    ]
for mat, r in plates:
    use(r)
    panel_box(mat, mat, r, PLATE)
use()
if not WSO:
    # Beside the scope's box, as high, on the panel's top edge: the range indicator's box and
    # the radar warning receiver's (src/cockpit3d/f4e_layout.rs `SIDE_BOXES`).
    for u0, u1 in SIDE_BOXES:
        panel_box("black", "black", (u0, PILOT_TOP - 4.0, u1 - u0, PILOT_OUTLINE[2][1] - PILOT_TOP + 6.0), 0.10 + PLATE, base=-0.10)
if WSO:
    use(scr["left"])
    scope("left", "trackcam_left", (35.0, 30.0, 98.0))
    use()
    tube_screen("adi", scr["adi"], PLATE, 0.009, lip=0.004, height=0.010)
    round_screen("hsi", scr["hsi"], PLATE)
    tube_screen("screen_rwr", scr["rwr"], PLATE, 0.004, lip=0.006, height=0.012)
else:
    # The square box round the tube, its knobs and lights (src/cockpit3d/f4e_layout.rs
    # `SCOPE_BOX`).
    scope("left", "trackcam_left", (132.0, 12.0, 10.0))
    tube_screen("adi", scr["adi"], PLATE, 0.012, lip=0.005, height=0.012)
    round_screen("hsi", scr["hsi"], PLATE)
    tube_screen("screen_rwr", scr["rwr"], PLATE, 0.004, lip=0.006, height=0.012)

# --- faces and controls
for f in layout["faces"]:
    r = f["rect"]
    use(r)
    off = PLATE
    key = f["key"]
    if on_housing(r):
        off = HOUSING
    if f["control"] is None:
        if key.startswith(("Item(Lamp(", "Item(Led(", "Item(Gauge", "LedBars", "Item(GearLights", "Item(PhantomLight(", "Item(PhantomReadout(")):
            # A light or window: a black frame round it.
            x, y, w, h = r
            frame("black", (x - 1.5, y - 1.5, w + 3.0, h + 3.0), (x, y, w, h), off - 0.001, off + 0.002)
        face(key, r, off + 0.0005, f["round"])
        if key.startswith("Item(Dial(") and not f["round"] and f["key"] not in INSTRUMENTS:
            # The fuel quantity's and the antenna elevation's black window frames.
            x, y, w, h = r
            frame("black", (x - 3.0, y - 3.0, w + 6.0, h + 6.0), (x, y, w, h), off - 0.001, off + 0.004)
    elif cold_panels.build(globals(), f, PLATE):
        pass
    elif f["kind"] == "osb":
        control(key, r, BEZEL, f["control"], "osb")
    elif f["kind"] == "switch":
        switch(key, r, off, f["control"])
    elif f["kind"] == "knob":
        knob_control(key, r, off + 0.001, f["control"], f.get("sweep"))
    else:
        control(key, r, off, f["control"], f["kind"])
use()


# --- dressing: what the layouts do not carry
def dress(r, rows, mat="black", plate=True, offset=None):
    """Fittings over the layout rectangle r in rows from the top (on a plate of their own, else
    on what is there at `offset`): k / K small / large knob, t toggle, b key, w window, s a
    square lit pushbutton, . nothing."""
    x, y, w, h = r
    use(r)
    if plate:
        panel_box(mat, mat, r, PLATE)
    base = PLATE if offset is None else offset
    for i, row in enumerate(rows):
        v = y + h * (i + 0.5) / len(rows)
        for j, c in enumerate(row):
            u = x + w * (j + 0.5) / len(row)
            if c in "kK":
                rad, high = (0.006, 0.011) if c == "k" else (0.009, 0.014)
                knob(u, v, rad + 0.003, 0.002, "dark", offset=base)
                knob(u, v, rad, high, "metal" if c == "k" else "dark", offset=base + 0.002)
            elif c == "t":
                knob(u, v, 0.005, 0.003, "dark", offset=base)
                knob(u, v - 3.0, 0.0022, 0.016, "metal", offset=base + 0.003)
            elif c == "b":
                plane_box("dark", "dark", (u - 6.0, v - 4.5, 12.0, 9.0), base, base + 0.005)
            elif c == "w":
                plane_box("tube", "tube", (u - 12.0, v - 5.0, 24.0, 10.0), base, base + 0.002)
            elif c == "s":
                plane_box("frame", "frame", (u - 6.0, v - 6.0, 12.0, 12.0), base, base + 0.006)
    use()


def double_knob(u, v, offset):
    """The scope's two-function knobs: a large skirt and a smaller knob on it (dressing)."""
    knob(u, v, 0.0095, 0.004, "dark", offset=offset)
    knob(u, v, 0.0065, 0.012, "metal", offset=offset + 0.004)


if WSO:
    # The radar warning receiver's controls beside its scope; the left sub-panel's oxygen,
    # recorder and intercom, the right one's KY-28, communications and navigation computer.
    dress((222.0, -204.0, 64.0, 50.0), ["kk", "tt"])
    dress((-404.0, 92.0, 290.0, 96.0), ["kKk.kk", "tttt", "ww.ww"])
    dress((114.0, 14.0, 290.0, 174.0), ["sss.ss", "KkkkK", "tttttt", "ww.ww"])
    # The scope's GRID and SCALE knobs over it, the target designator set's light knob.
    use(at=(0.0, 60.0))
    for u in (-84.0, 84.0):
        knob(u, 60.0, 0.006, 0.012, "dark", offset=HOUSING)
    use(at=(0.0, 340.0))
    knob(90.0, 340.0, 0.005, 0.010, "dark", offset=PLATE)
    use()
else:
    # The scope's frame: the scale / reticle intensity, contrast and brightness / horizon line
    # knobs down its left, the reticle's depression knob on its right.
    for v in (-194.0, -154.0, -114.0):
        double_knob(-168.0, v, HOUSING)
    knob(170.0, -204.0, 0.006, 0.012, "dark", offset=HOUSING)
    # The flight instruments' brightness, the station buttons' dimmer; the AWRU's interval
    # knob, interval switch and quantity knob; the radar warning receiver's controls; the
    # navigation function selector; under the countermeasures the lighting and IFF knobs.
    knob(-300.0, -40.0, 0.006, 0.012, "dark", offset=PLATE)
    knob(-296.0, -4.0, 0.004, 0.008, "metal", offset=PLATE)
    dress((-420.0, 88.0, 82.0, 44.0), ["KtK"])
    dress((208.0, -102.0, 68.0, 28.0), ["kkk"])
    dress((60.0, 172.0, 66.0, 38.0), ["kk", "t"])
    dress((338.0, 122.0, 82.0, 86.0), ["kKk", "ttt", "kk"])
    dress((254.0, 96.0, 72.0, 60.0), ["kk", "tt"])

# --- the kept parts
# Seats: the cushion's top at SEAT_TOP under each eye, on a pedestal from the floor, the
# Martin-Baker's headbox over the back with the face curtain's handle on it; the other seat a
# copy without the handle's control.
seat = [o for o in old if o.name.startswith(SEAT)]
bpy.context.view_layer.update()
cushion = min((o for o in seat if o.name.startswith("cushion_")), key=lambda o: o.location.z)
cushion_top = max((cushion.matrix_world @ v.co).z for v in cushion.data.vertices)
for o in seat:
    o.location.z += SEAT_TOP - cushion_top
bpy.context.view_layer.update()
bottom = min((o.matrix_world @ v.co).z for o in seat if o.type == "MESH" for v in o.data.vertices)
back_top = max((o.matrix_world @ v.co).z for o in seat if o.type == "MESH" for v in o.data.vertices)
to_other = Vector((OTHER_EYE[0] - EYE[0], EYE[1] - OTHER_EYE[1], OTHER_EYE[2] - EYE[2]))
floors = {EYE: FLOOR, OTHER_EYE: PILOT_FLOOR if WSO else WSO_FLOOR}
coloured("curtain", "yellow", (0.62, 0.42, 0.02), 0.6)
for shift, eye in ((Vector((0.0, 0.0, 0.0)), EYE), (to_other, OTHER_EYE)):
    floor_z = floors[eye] - EYE[2]
    box("dark", "dark", Vector((shift.x, shift.y - 0.06, (bottom + shift.z + floor_z) / 2)), (0.34, 0.30, bottom + shift.z - floor_z))
    hw_, front_, deep_, top_ = HEADBOX
    lo_ = back_top - 0.03
    box("seat", "seat", shift + Vector((0.0, front_ - deep_ / 2, (lo_ + top_) / 2)), (2 * hw_, deep_, top_ - lo_))
    box("cushion", "cushion", shift + Vector((0.0, front_ + 0.008, (lo_ + top_) / 2 - 0.01)), (2 * hw_ - 0.05, 0.016, top_ - lo_ - 0.05))
    # The face curtain's handle: a yellow loop over the headbox's front edge, black stripes.
    for sx in (-1, 1):
        rod("curtain", shift + Vector((sx * 0.06, front_ - 0.01, top_)), shift + Vector((sx * 0.06, front_ + 0.015, top_ + 0.03)), 0.008, "curtain", n=6)
    rod("curtain", shift + Vector((-0.06, front_ + 0.015, top_ + 0.03)), shift + Vector((0.06, front_ + 0.015, top_ + 0.03)), 0.009, "curtain", n=6)
    for k in (-0.04, 0.0, 0.04):
        rod("black", shift + Vector((k - 0.006, front_ + 0.015, top_ + 0.03)), shift + Vector((k + 0.006, front_ + 0.015, top_ + 0.03)), 0.0095, "black", n=6)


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

# The centre stick: the pilot's is the `stick` in his cockpit (pivot on the floor on the centre
# line, the grip raised on a shaft), a still copy from the back seat (which has no stick of its
# own: there the hand controller is the `stick`); a boot at its foot.
stick = objs["stick"]
pivot = C(0.0, STICK_S, PILOT_FLOOR + 0.01)
stick.location = pivot
for c in stick.children:
    c.location.z += STICK_RAISE
stick["grip"] = float(stick["grip"]) + STICK_RAISE
rod("metal", (0, 0, 0), (0, 0, STICK_RAISE + 0.02), 0.011, "metal", stick)
if WSO:
    for c in list(stick.children):
        copy_of(c, pivot + c.location)
        drop(c)
    stick.location = HC_PIVOT
    for o in hc_parts:
        o.parent = stick
        o.location = o.location - HC_PIVOT
    stick["grip"] = HC_GRIP
    stick["tilt"] = True
rod("rubber", pivot, pivot + Vector((0, 0, 0.06)), 0.04, "rubber")
box("dark", "dark", pivot + Vector((0.0, 0.0, -0.004)), (0.12, 0.12, 0.008))

throttle = objs["throttle"]
full = objs["throttle_full"]
# Throttle: the two engines' levers swinging together about a pivot sunk in the seat's left
# console, up through the slots of the quadrant's cover; a grip on each (a rounded body lying
# along the hand, nose up, on the lever under its aft end), the speed brake switch and the
# microphone button on the inboard one, the flap and lights switches' bumps on the outboard
# one. Built upright in millimetres (x inboard, y forward, z up the levers, the hand's place at
# the origin), then leant aft to idle about the pivot.
for c in list(throttle.children):
    drop(c)
throttle.location = C(*THROTTLE)
full.location = throttle.location + Vector((0.0, THROTTLE_TRAVEL, 0.0))
top_c = CONSOLE[4]
up = THROTTLE[2] - top_c + THROTTLE_PIVOT
tpivot = Vector((0.0, THROTTLE_TRAVEL / 2, -up))
swing = math.atan2(THROTTLE_TRAVEL / 2, up)
arm = math.hypot(THROTTLE_TRAVEL / 2, up)
empty("throttle_pivot", throttle.location + tpivot, props={"anchor": "throttle_pivot"})
IDLE = Matrix.Translation(tpivot) @ Matrix.Rotation(swing, 4, "X") @ Matrix.Translation((0.0, 0.0, arm)) @ Matrix.Scale(0.001, 4)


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


GRIP_RISE = math.radians(25.0)
GRIP_LONG = 56.0
along = Vector((math.cos(GRIP_RISE), math.sin(GRIP_RISE)))
below = Vector((along.y, -along.x))
aft, nose = -along * GRIP_LONG / 2, along * GRIP_LONG / 2
lobes = [(aft, 20.0), (nose, 13.0), (-below * 7.0 - along * 7.0, 20.0)]
side_view = hull([
    (round(c.x + r * math.cos(2 * math.pi * i / 20), 2), round(c.y + r * math.sin(2 * math.pi * i / 20), 2))
    for c, r in lobes for i in range(20)
])
GRIP_HALF = {-1: 16.0, 1: 19.0}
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


# The F-4's grips are black.
coloured("throttle_grip", "panel_grey", (0.02, 0.02, 0.022), 0.6)
INBOARD, AHEAD, UPWARD = Vector((1, 0, 0)), yz(along), yz(-below)
for sx in (-1, 1):
    cx = sx * LEVER_X * 1000
    gh = GRIP_HALF[sx]
    gx = sx * (GRIP_GAP + gh)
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
    me = box_mesh("throttle_lever", (7.0, 20.0, (head - foot).length), "metal", (0.0, 0.0, (head - foot).length / 2))
    part("throttle_lever", me, Matrix.Translation(foot) @ Vector((0, 0, 1)).rotation_difference(d).to_matrix().to_4x4())
    # A button under the fingers on the grip's lower edge ahead.
    at_ = yz(along * 6.0 + below * 15.0, gx)
    lathe("throttle_button", "dark", at_, yz(below), [(6.0, 0.0), (6.0, 5.0), (4.0, 5.0), (4.0, 8.0)])
face_x = (GRIP_GAP + 2 * GRIP_HALF[1]) * 0.999
# The microphone button and the speed brake switch on the inboard grip's inboard face.
lathe("throttle_mic", "metal", yz(nose - along * 4.0, face_x), INBOARD, [(8.0, 0.0), (8.0, 1.5), (5.5, 2.0), (5.0, 6.0)], n=10)
mid = yz(aft * 0.4, face_x)
slab("throttle_brake", "metal", mid, AHEAD, UPWARD, (14.0, 9.0, 6.0))
# The outboard grip's switches: the flaps' bump and the lights' toggle on its outboard face.
out_ = yz(nose - along * 6.0, -(GRIP_GAP + 2 * GRIP_HALF[-1]) * 0.999)
lathe("throttle_toggle", "dark", out_, -INBOARD, [(6.0, 0.0), (6.0, 3.0), (4.0, 3.5)])
lathe("throttle_toggle", "metal", out_ - INBOARD * 3.0, -INBOARD + AHEAD * 0.35, [(1.8, 0.0), (2.2, 12.0)], n=6)
part("throttle_axle", cylinder_mesh("throttle_axle", 8.0, 2000 * QUADRANT[0], "metal", axis="Z", n=10),
     Matrix.Translation((-1000 * QUADRANT[0], 0.0, -arm * 1000)) @ Matrix.Rotation(math.radians(90.0), 4, "Y"))
cover = top_c - QUADRANT_SUNK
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
cbox("black", (qx0 + 0.001, qx1 - 0.001), (QUADRANT[1] + 0.001, QUADRANT[2] - 0.001), (top_c - THROTTLE_PIVOT - 0.04, top_c - THROTTLE_PIVOT - 0.038))
print(f"throttle: swing {math.degrees(2 * swing):.1f} deg on a {arm:.3f} m arm, slots s {slot0:.3f}..{slot1:.3f}")

# The gear handle on the pilot's panel low on the left under the gear lights, outboard of the
# weapon management group (the back seat has none).
gear = objs["control_Action_Gear_.001"]
if WSO:
    drop(gear)
else:
    use(at=(-402.0, 176.0))
    gear.location = point(-402.0, 176.0, 0.0)
    gear.rotation_mode = "QUATERNION"
    gear.rotation_quaternion = PANEL.rot
    use()

# The lead computing sight on the pilot's glare shield: its head (a box on the shield, a knob on
# its back face), the combiner glass (the pilot's cockpit's HUD glass; from the back seat the
# head only) between two thin arms up its sides.
hud = next(o for n, o in objs.items() if n.startswith("hud_glass"))
hud_y = C(0, PILOT_EYE[1], 0).y + HUD_Y
hud_z = PILOT_EYE[2] - EYE[2]
half_x, glass_lo, glass_hi = HUD_GLASS


def hud_outline():
    """The combiner's outline (x, z) anticlockwise from the lower left as the pilot sees it: a
    plate with its top corners clipped."""
    lo_z, hi_z = hud_z + glass_lo, hud_z + glass_hi
    cx, cz = half_x * HUD_CLIP[0], (hi_z - lo_z) * HUD_CLIP[1]
    return [(-half_x, lo_z), (half_x, lo_z), (half_x, hi_z - cz), (half_x - cx, hi_z), (-half_x + cx, hi_z), (-half_x, hi_z - cz)]


if WSO:
    drop(hud)
else:
    me = hud.data
    xs_ = [v.co.x for v in me.vertices]
    zs_ = [v.co.z for v in me.vertices]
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
    vs = [bm.verts.new((x, hud_y, z)) for x, z in hud_outline()]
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
sx_, s0_, s1_, head_top = SIGHT
shield_top = max(shade_z(0.0, C(0, s, 0).y) for s in (s0_, s1_)) + EYE[2]
# The head: its back face sloping towards the pilot from the top down to the shield, the front
# one up from the shield's middle; a little narrower at the top.
low_ = shield_top - 0.01
head = []
for x_, k_ in ((-sx_, 0.88), (-sx_ * 0.94, 1.0), (sx_ * 0.94, 1.0), (sx_, 0.88)):
    head.append([C(x_ * k_, s0_ + 0.015, head_top - 0.004 * (1.0 - k_)), C(x_ * k_, s1_ - 0.045, head_top - 0.004 * (1.0 - k_)),
                 C(x_, s1_, low_ + 0.02), C(x_, s1_, low_), C(x_, s0_, low_), C(x_ * k_, s0_, head_top - 0.02)])
loft("hud_box", "hud_box", head)
# Its reticle lamp's lens in its top under the glass, the reticle's knobs on its sloping back.
cbox("dark", (-0.042, 0.042), (s0_ + 0.02, PILOT_EYE[1] - HUD_Y - 0.004), (head_top - 0.001, head_top + 0.002))
back_n = (C(0, s1_, low_ + 0.02) - C(0, s1_ - 0.045, head_top)).cross(Vector((1, 0, 0))).normalized()
if back_n.y > 0:
    back_n = -back_n
for kx, kz in ((-0.032, 0.55), (0.032, 0.55), (0.0, 0.35)):
    p = C(kx, s1_ - 0.045 * kz, low_ + 0.02 + (head_top - low_ - 0.02) * kz)
    rot_ = Vector((0, -1, 0)).rotation_difference(back_n)
    mesh_object("dark", cylinder_mesh("dark", 0.0065 if kx else 0.005, 0.009, "dark", n=KNOB), p, rot_)
post_x = half_x + HUD_BAR / 2
for sx in (-1, 1):
    top = hud_z + glass_hi - (glass_hi - glass_lo) * HUD_CLIP[1]
    rod("frame", (sx * post_x, hud_y, C(0, 0, head_top).z - 0.004), (sx * post_x, hud_y, top), HUD_BAR / 2, "frame", n=6)
# The approach indexer left of the sight on a stalk (the pilot's only).
for o in [o for n, o in objs.items() if n.startswith("approach")]:
    if WSO:
        drop(o)
        continue
    at = Vector((-(sx_ + 0.055), hud_y + 0.01, 0.0))
    at.z = shade_z(at.x, at.y) + 0.05
    o.location = at
    box("dark", "dark", at + Vector((0, 0.007, 0)), (0.028, 0.010, 0.068))
    box("dark", "dark", at + Vector((0, 0.007, -0.042)), (0.010, 0.010, 0.02))
# Flood lamps: either side behind the head, one under the shield's lip over the panel.
objs["lamp"].location = Vector((-0.25, -0.05, -0.12))
objs["lamp.001"].location = Vector((0.25, -0.05, -0.12))
objs["lamp.002"].location = point(0.0, -150.0, 0.14)

bpy.data.orphans_purge(do_recursive=True)
bpy.context.view_layer.update()
print(f"seat {'wso' if WSO else 'pilot'}: stick grip {stick['grip']:.3f} m at {tuple(round(c, 3) for c in stick.location)}; "
      f"pilot panel top s {PP.cabin(0.0, PILOT_TOP)} bottom s {low_s:.3f} z {low_z:.3f}; WSO panel top {WP.cabin(0.0, WSO_TOP)} bottom {w_low_s:.3f} {w_low_z:.3f}; "
      f"HUD y {hud_y:.3f}, shield {shield_top:.3f}, glass top {glass_z(PILOT_EYE[1] - HUD_Y, 0.0):.3f}")
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
