# Builds the F-111F Aardvark's two cockpit masters (the upgraded panel with the two F-16 displays)
# from the panel layouts, with parts of the F-117A's modern cockpit: the pilot's (left seat)
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_f111.py -- \
#       assets-src/blend/cockpit_f111_layout.json assets-src/blend/cockpit_f111.blend
# and the weapon systems officer's (right seat)
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_f111.py -- \
#       assets-src/blend/cockpit_f111_wso_layout.json assets-src/blend/cockpit_f111_wso.blend \
#       --seat wso
# then tools/models/export.sh cockpit_f111 cockpit_f111_wso. The layout JSONs are written by
# `UPDATE_LAYOUT=1 cargo test layout_files` from `PanelLayout::f111` / `f111_wso`
# (src/cockpit3d/f111_layout.rs). Both have the whole panel, live: the seats differ in the eye,
# the HUD's glass, the approach indexer, the stick that is the `stick` and the ejection handle's
# control.
#
# One cabin for both (its construction follows tools/models/build_cockpit_tornado.py, the
# side-by-side seats tools/models/build_cockpit_a6.py): the geometry is laid out in the
# exterior's frame (tools/models/aircraft.py `f111`: x right of the centre line, s aft of the
# radome's tip, z up from it, metres) and built round the seat's eye (`AircraftSpec::eye` / its
# `gunner_seat`): the pilot's (-0.36, 6.35, 1.24), the weapon systems officer's (0.36, 6.35,
# 1.24). Life size (the F-117A's cockpit is built larger than life: its kept parts are scaled
# down by F117_SCALE about the eye).
#
# Kept, with their materials and control properties: the seat with the ejection handle (copied
# for the other seat), the stick (a centre stick before each seat: the pilot's is the `stick`,
# the other one a still copy; in the right seat both stand still and the tracking handle on the
# right console is the `stick`, slewing his sensor), the gear handle and
# the five target buttons low on the pilot's side of the panel, the HUD glass (the pilot's
# combiner on the glare shield; from the right seat its frame only), the approach indexer and
# the flood lamps. Built here, low-poly: the throttle on the pilot's left console (two levers
# swinging about a pivot sunk in the console: the `throttle_full` and `throttle_pivot` anchors);
# the tub under the canopy (walls up to the glass's sill, the sill rails, the canopy's frames:
# the windscreen's centre post, the bow, the beam between the two hatches, the rear frame and
# the bulkhead under it), one panel across both seats under its glare shield, the three
# consoles, the rudder pedals; on the panel the attitude indicator's ball (a domed face in its
# bezel), the terrain following radar's and the radar warning receiver's round tubes, the HSI,
# the two F-16 displays in raised housings with twenty buttons round each (the pod's picture
# behind the screen), the large display likewise under a deep hood, the round instruments in
# square cases, the tape instruments, lights and keys.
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
PILOT_EYE = (-0.36, 6.35, 1.24)
WSO_EYE = (0.36, 6.35, 1.24)
EYE = WSO_EYE if WSO else PILOT_EYE
OTHER_EYE = PILOT_EYE if WSO else WSO_EYE


def C(x, s, z):
    """A point of the cabin (x right of the centre line, s aft of the radome's tip, z up) in the
    eye's frame."""
    return Vector((x - EYE[0], EYE[1] - s, z - EYE[2]))


# The canopy's glass (tools/models/aircraft.py F111_CANOPY): (s, sill z, half width at the sill,
# top) and the section's shape (F14_GLASS): (fraction of the height, of the half width). The
# windscreen runs from its foot at s 4.70 to the bow, the two hatches from the bow to the rear
# frame.
CANOPY = [(4.70, 1.055, 0.05, 1.07), (4.78, 1.01, 0.30, 1.102), (4.90, 0.95, 0.50, 1.15),
          (5.30, 0.97, 0.70, 1.31), (5.95, 1.02, 0.76, 1.535), (6.50, 1.06, 0.77, 1.68),
          (7.00, 1.10, 0.76, 1.76)]
# How far the section bulges along the windscreen (F111_BULGE): a shallow arch across the nose
# at its foot, the hatches' section from the bow.
BULGE = [(4.70, 0.0), (4.90, 0.0), (5.30, 0.4), (5.95, 1.0), (7.00, 1.0)]
GLASS = [(0.0, 1.0), (0.25, 0.99), (0.45, 0.95), (0.62, 0.87), (0.76, 0.75), (0.87, 0.59), (0.95, 0.36),
         (1.0, 0.0)]
BOW_S = 5.95
FRAME_S = 7.00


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
    t = min(t, 1.0)
    k = interp(BULGE, s)[0]
    return hw * (math.sqrt(1.0 - t) * (1.0 - k) + interp(GLASS, t)[0] * k)



# --- the instrument panel: the layout's origin on the cabin's centre line, the top leaning away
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
MAIN = Panel(C(0.0, 5.765, 0.875), 15.0)
PANEL = MAIN


def use(r=None, at=None):
    """(One flat panel: nothing to choose.)"""


# The panel's outline (layout mm, the right half; the left one mirrored).
TOP = -250.0
BOTTOM = 200.0
OUTLINE = [(0.0, TOP), (660.0, TOP), (704.0, -225.0), (704.0, BOTTOM), (0.0, BOTTOM)]
# How deep the panel's body is behind its face.
PANEL_DEPTH = 0.22
FLOOR = 0.22
# The tub: from under the glare shield's front back to the bulkhead under the rear frame; the
# walls stand WALL_IN inside the glass's sill.
FRONT_S = 4.95
REAR_S = 6.98
WALL_IN = 0.035
# Consoles: their top, the side ones' inner and outer edges, the centre one's half width, their
# ends.
CONSOLE_Z = 0.60
SIDE_CONSOLE = (0.56, 0.715)
CENTRE_CONSOLE = 0.12
CONSOLE_S = (5.95, 6.95)
# Seat: its cushion's top under the eye.
SEAT_TOP = -0.80
# The centre sticks: the pivots on the floor on each seat's centre line, the kept grip raised on
# a shaft.
STICK_S = 6.02
STICK_RAISE = 0.32
# The throttle on the pilot's left console: where the hand holds its grips at idle, its travel
# forward (the chord of its arc); the pivot THROTTLE_PIVOT under the console's top, under the
# middle of the travel. The quadrant: a well in the console (half width, s from and to), its
# slotted cover QUADRANT_SUNK under the top.
PILOT_CONSOLE = (SIDE_CONSOLE[0], SIDE_CONSOLE[1], CONSOLE_S[0], CONSOLE_S[1], CONSOLE_Z)
THROTTLE = (-0.636, 6.34, CONSOLE_Z + 0.089)
THROTTLE_TRAVEL = 0.17
THROTTLE_PIVOT = 0.12
QUADRANT = (0.048, 6.155, 6.365)
QUADRANT_SUNK = 0.012
# The levers either side of the throttle's middle, their slots' width.
LEVER_X = 0.024
SLOT = 0.012
# The pilot's HUD combiner on the glare shield: its distance ahead of the eye and its half
# width, bottom and top off the eye (AircraftSpec::hud_scale 2200 fits the symbology into it);
# its clipped top corners (share of its half width, of its height) stay under the windscreen's
# glass, 20 degrees off the horizontal there.
HUD_Y = 0.72
HUD_GLASS = (0.15, -0.105, 0.08)
HUD_CLIP = (0.30, 0.22)
HUD_BAR = 0.010
# The glare shield: its lip stands LIP m out of the panel's top edge, its front edge (s) lies
# under the windscreen at SHADE_Z at its sides (the middle SHADE_CROWN higher).
LIP = 0.05
THICK = 0.014
SHADE_FRONT = 5.08
SHADE_Z = 1.00
SHADE_CROWN = 0.03
# Segments of the round parts (bezels, buttons, knobs): low-poly.
ROUND = 16
KNOB = 8
PLATE = 0.004
# An MFD's housing stands this far out of the panel (its buttons' feet).
BEZEL = 0.010
# The large display's hood: how far its top and its sides stand out of the panel.
HOOD = (0.060, 0.042)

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
                ("screen_third", "screen_right"), ("trackcam_left", "trackcam"), ("trackcam_third", "trackcam")):
    material(n, like)
coloured("red", "yellow", (0.55, 0.04, 0.03))
coloured("white", "yellow", (0.80, 0.80, 0.76))
# A dark screen's glass (dressing).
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


# --- panel helpers (the panel's layout)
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


# --- the tub: the floor, the walls up to the glass's sill, the canopy's rails
cbox("dark", (-0.80, 0.80), (FRONT_S, REAR_S + 0.02), (FLOOR - 0.02, FLOOR))
STATIONS = [FRONT_S, 5.30, 5.60, BOW_S, 6.50, REAR_S]
for side in (-1, 1):
    wall, rail = [], []
    for s in STATIONS:
        sill, hw, _ = canopy(s)
        xi = hw - WALL_IN
        wall.append([C(side * a, s, b) for a, b in ((xi, FLOOR - 0.02), (xi, sill + 0.004), (xi + 0.025, sill + 0.004), (xi + 0.025, FLOOR - 0.02))])
    for s in [4.80] + STATIONS + [FRAME_S + 0.04]:
        sill, hw, _ = canopy(s)
        xi = hw - WALL_IN
        rail.append([C(side * a, s, b) for a, b in ((xi - 0.012, sill - 0.024), (xi - 0.012, sill + 0.012), (xi + 0.03, sill + 0.012), (xi + 0.03, sill - 0.024))])
    loft("panel_grey", "panel_grey", wall)
    loft("frame", "frame", rail)

# The bulkhead behind the seats under the rear frame, up to the glass.
loft("panel_grey", "panel_grey", [glass_section(s, 9.0, 0.02, FLOOR) for s in (REAR_S, REAR_S + 0.06)])

# --- the canopy's frames from inside (the exterior's are cut away round the cockpit,
# `CockpitView::cut` in src/aircraft.rs): the bow between the windscreen and the hatches, the
# rear frame, the beam between the two hatches along the top, the windscreen's centre post.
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


bow(BOW_S, 0.06, 0.035)
bow(FRAME_S - 0.05, 0.09, 0.045)


def spine(stations, half, depth, inset=0.012):
    """A beam along the glass's top on the centre line through the stations, `half` m either
    side of it and `depth` m deep."""
    secs = []
    for s in stations:
        top = canopy(s)[2] - inset
        secs.append([C(-half, s, top), C(half, s, top), C(half, s, top - depth), C(-half, s, top - depth)])
    return loft("frame", "frame", secs)


spine([BOW_S, 6.50, FRAME_S], 0.07, 0.045)
spine([4.705, 4.78, 4.90, 5.30, BOW_S], 0.02, 0.024)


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


# --- the panel and its glare shield
panel_body("panel_grey", "panel_grey", MAIN, OUTLINE, PANEL_DEPTH)


def top_v(u):
    """The panel's top edge (layout mm) at u."""
    edge = [(-x, v) for x, v in reversed(OUTLINE[1:3])] + OUTLINE[1:3]
    for (u0, v0), (u1, v1) in zip(edge, edge[1:]):
        if u0 <= u <= u1:
            return v0 + (v1 - v0) * (u - u0) / (u1 - u0)
    return OUTLINE[2][1]


# The shield: from a lip over the panel's top edge forward and down to under the windscreen.
xs = [-0.704, -0.66, -0.36, 0.0, 0.36, 0.66, 0.704]
shade_back = [MAIN.point(x * 1000, top_v(x * 1000), LIP) + MAIN.up * THICK for x in xs]
lip_low = [MAIN.point(x * 1000, top_v(x * 1000) + 8.0, LIP) for x in xs]
front_half = glass_half(SHADE_FRONT, SHADE_Z) - WALL_IN
shade_front = []
for x in xs:
    xf = x * front_half / xs[-1]
    shade_front.append(C(xf, SHADE_FRONT, SHADE_Z + SHADE_CROWN * (1.0 - (xf / front_half) ** 2)))
down = Vector((0.0, 0.0, -THICK))
loft("black", "black", [[b, f, f + down, l] for b, f, l in zip(shade_back, shade_front, lip_low)])
# The coaming ahead of it, to the windscreen's foot on the nose (the centre post stands on it).
DECK = [4.96, 4.86, 4.78, 4.71]
deck = []
for i, x in enumerate(xs):
    u = x / xs[-1]
    row = [shade_front[i]]
    for s in DECK:
        edge = SHADE_Z + 0.05 * (SHADE_FRONT - s) / (SHADE_FRONT - DECK[-1])
        half = max(glass_half(s, edge) - 0.015, 0.02)
        crown = max(min(SHADE_CROWN, canopy(s)[2] - 0.012 - edge), 0.0)
        row.append(C(u * half, s, edge + crown * (1.0 - u * u)))
    deck.append(row + [q + down for q in reversed(row)])
loft("black", "black", deck)
# The lip's underside back to the panel.
loft("black", "black", [[l, l - MAIN.normal * LIP, l - MAIN.normal * LIP + MAIN.up * 0.004, l + MAIN.up * 0.004] for l in lip_low])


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


# Under the panel: the knee wall and its lid; each seat's rudder pedals.
low_s, low_z = MAIN.cabin(0.0, BOTTOM)
cbox("dark", (-0.72, 0.72), (low_s - 0.12, low_s - 0.10), (FLOOR, low_z))
cbox("dark", (-0.72, 0.72), (low_s - 0.12, low_s + 0.004), (low_z - 0.02, low_z))
for eye in (PILOT_EYE, WSO_EYE):
    for dx in (-0.12, 0.12):
        px = eye[0] + dx
        cbox("black", (px - 0.045, px + 0.045), (low_s - 0.08, low_s - 0.065), (FLOOR + 0.08, FLOOR + 0.20))
        cbox("frame", (px - 0.008, px + 0.008), (low_s - 0.095, low_s - 0.08), (FLOOR, FLOOR + 0.14))


# --- the consoles: one outboard of each seat and one between them, with their fittings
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


qx = (THROTTLE[0] - QUADRANT[0], THROTTLE[0] + QUADRANT[0])
for x in ((-SIDE_CONSOLE[1], -SIDE_CONSOLE[0]), (-CENTRE_CONSOLE, CENTRE_CONSOLE), (SIDE_CONSOLE[0], SIDE_CONSOLE[1])):
    s0, s1 = CONSOLE_S
    if x[0] > -CENTRE_CONSOLE - 0.01 and x[1] < CENTRE_CONSOLE + 0.01:
        # The centre one runs forward to the panel's foot.
        s0 = low_s - 0.01
    if x[1] < -0.3:
        # Round the throttle quadrant's well.
        q0, q1 = QUADRANT[1], QUADRANT[2]
        well = CONSOLE_Z - THROTTLE_PIVOT - 0.04
        for span, ss, z1 in (((x[0], qx[0]), (s0, s1), CONSOLE_Z), ((qx[1], x[1]), (s0, s1), CONSOLE_Z),
                             (qx, (s0, q0), CONSOLE_Z), (qx, (q1, s1), CONSOLE_Z), (qx, (q0, q1), well)):
            cbox("panel_grey", span, ss, (FLOOR, z1))
        for span, ss in (((x[0] + 0.006, qx[0]), (s0 + 0.01, s1 - 0.01)), ((qx[1], x[1] - 0.006), (s0 + 0.01, s1 - 0.01)),
                         (qx, (s0 + 0.01, q0)), (qx, (q1, s1 - 0.01))):
            cbox("dark", span, ss, (CONSOLE_Z, CONSOLE_Z + 0.004))
        continue
    cbox("panel_grey", x, (s0, s1), (FLOOR, CONSOLE_Z))
    cbox("dark", (x[0] + 0.006, x[1] - 0.006), (s0 + 0.01, s1 - 0.01), (CONSOLE_Z, CONSOLE_Z + 0.004))
CZ = CONSOLE_Z + 0.004
# The pilot's left console: the panels round the throttle (wing sweep, flaps, lights).
console_panel(-0.705, -0.69, 6.16, 6.36, CZ, ["k", "t", "r"])
console_panel(-0.705, -0.57, 5.97, 6.13, CZ, ["tTtg", "kKk"])
console_panel(-0.705, -0.57, 6.40, 6.62, CZ, ["kKk", "tttt", "ww"])
console_panel(-0.705, -0.57, 6.66, 6.92, CZ, ["tTt", "kkk"])
# The centre console: the radios, the autopilot and damper panel, the weapons panel.
console_panel(-0.11, 0.11, low_s + 0.02, 5.99, CZ, ["wwww", "kKKk"])
console_panel(-0.11, 0.11, 6.02, 6.24, CZ, ["tttttt", "kKKk", "bbbbbb"])
console_panel(-0.11, 0.11, 6.27, 6.52, CZ, ["KwwK", "tgtgt", "kkkk"])
console_panel(-0.11, 0.11, 6.55, 6.92, CZ, ["bbbbb", "bbbbb", "ttTt", "kk"])
# The weapon systems officer's right console: the tracking handle's plate at its front, the
# attack radar's and the pod's controls behind it.
console_panel(0.57, 0.705, 6.20, 6.44, CZ, ["kKk", "tttt"])
console_panel(0.57, 0.705, 6.47, 6.70, CZ, ["bbbb", "bbbb"])
console_panel(0.57, 0.705, 6.73, 6.92, CZ, ["tgtg", "kkk"])
# The tracking handle: a side stick on the right console (in his cockpit it is the `stick`,
# sensing the hand's tilt: it slews the sensor of interest's cursor and the pod). A plate, a
# boot, the grip leaning a little forward with its thumb button.
cbox("black", (0.575, 0.70), (5.98, 6.17), (CZ, CZ + 0.004))
hc = C(0.6375, 6.08, CZ + 0.004)
mesh_object("rubber", cylinder_mesh("rubber", 0.030, 0.022, "rubber", axis="Z", n=12), hc)
HC_PIVOT = hc + Vector((0, 0, 0.018))
hc_tip = hc + Vector((0.0, 0.012, 0.115))
hc_parts = [
    rod("metal", HC_PIVOT, hc + Vector((0.0, 0.004, 0.05)), 0.009, "metal"),
    rod("rubber", hc + Vector((0.0, 0.004, 0.045)), hc_tip, 0.018, "rubber", n=10),
    box("rubber", "rubber", hc_tip + Vector((0.0, -0.004, 0.004)), (0.040, 0.046, 0.016)),
    mesh_object("red", cylinder_mesh("red", 0.005, 0.005, "red", axis="Z", n=KNOB), hc_tip + Vector((-0.010, 0.006, 0.014))),
    box("dark", "dark", hc + Vector((0.0, 0.026, 0.075)), (0.010, 0.012, 0.022)),
]
HC_GRIP = (hc_tip - Vector((0.0, 0.0, 0.03)) - HC_PIVOT).z

# --- the panel's displays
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


def superellipse(theta, a, b, n):
    """The radius at angle theta of the superellipse with half axes a, b and exponent n."""
    c, s_ = abs(math.cos(theta)), abs(math.sin(theta))
    return ((c / a) ** n + (s_ / b) ** n) ** (-1.0 / n)


# The tube face's outline: a superellipse (rounded corners, bowed sides) in its rectangle; how
# far its middle stands out (the pillow).
TUBE_N = 4.2
TUBE_BULGE = 0.007
SEG = 56


def tube_mesh(name, a, b, mat, bulge=TUBE_BULGE, rings=7):
    """The tube's glass: a pillowed face inside the superellipse (half axes a, b, m) in the
    local XZ plane, its middle `bulge` towards the crew (-Y), UVs 0..1 across its rectangle."""
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new()
    coords = {}

    def vert(k, i):
        f = k / rings
        th = 2 * math.pi * i / SEG
        r = f * superellipse(th, a, b, TUBE_N)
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


def tube_screen(mat, r, offset, bulge, lip=0.005, height=0.012, trackcam=None):
    """A round tube (the attitude indicator's ball, a scope): its domed face (its middle
    `bulge` m out) in a bezel standing `height` out of the panel, a rim round the glass."""
    # A library instrument in the attitude indicator's or the HSI's place.
    if instrument_ref.screen(face, mat, r, max(offset, PLATE + 0.0005)):
        return
    bezel(r, offset, height, lip)
    rad = min(r[2], r[3]) / 2000
    rot = PANEL.rot
    mesh_object(mat, tube_mesh(mat, rad, rad, mat, bulge, rings=5), rect_point(r, offset + height + 0.0006), rot, props={"no_shadow": True})
    rim = bezel_ring("black", "black", circle(rad + 0.0005), circle(rad + lip), 0.004 + bulge * 0.5, 0.0, 0.0)
    mesh_object("black", rim, rect_point(r, offset + height), rot)


TUBE_N = 2.0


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


def hood(key):
    """The large display's hood: walls round its housing, the top one deeper."""
    x, y, w, h = scr[key]
    wx, wy, ww, wh = x - 24.0, y - 27.0, w + 48.0, h + 56.0
    top, side = HOOD
    plane_box("black", "black", (wx - 6.0, wy - 6.0, ww + 12.0, 6.0), 0.0, top)
    for bx in (wx - 6.0, wx + ww):
        # The sides slope down from the top's depth.
        a, b = point(bx + 3.0, wy, 0.0), point(bx + 3.0, wy + wh, 0.0)
        n, r_ = PANEL.normal, RIGHT * 0.003
        loft("black", "black", [[a - r_, a - r_ + n * top, b - r_ + n * side, b - r_], [a + r_, a + r_ + n * top, b + r_ + n * side, b + r_]])
    plane_box("black", "black", (wx - 6.0, wy + wh, ww + 12.0, 5.0), 0.0, BEZEL + 0.004)


faces = {f["key"]: f["rect"] for f in layout["faces"]}
plates = [
    ("dark", (-408.0, -236.0, 84.0, 39.0)),  # master caution, threat lights
    ("dark", (-256.0, -242.0, 82.0, 36.0)),  # fire and damage lights
    ("dark", (-416.0, 38.0, 150.0, 39.0)),  # caution lights
    ("black", (-648.0, -92.0, 56.0, 106.0)),  # gear lights, flaps, brake, autopilot
    ("black", (84.0, -242.0, 152.0, 76.0)),  # up-front controls
    ("black", (84.0, -164.0, 80.0, 21.0)),  # thrust
    ("black", (36.0, -136.0, 164.0, 82.0)),  # EMV, countermeasures, jammers
    ("black", (454.0, -30.0, 228.0, 58.0)),  # the weapon systems officer's keys
]
for mat, r in plates:
    panel_box(mat, mat, r, PLATE)
mfd("left", "trackcam_left")
mfd("right", "trackcam")
mfd("third", "trackcam_third")
hood("third")
# The attitude indicator: a ball in its case. The terrain following radar's scope and the radar
# warning receiver's: round tubes. The HSI: flat under its glass.
tube_screen("adi", scr["adi"], PLATE, 0.011, lip=0.004, height=0.012)
tube_screen("screen_tfr", scr["tfr"], PLATE, 0.005, lip=0.007, height=0.016)
tube_screen("screen_rwr", scr["rwr"], PLATE, 0.004, lip=0.006, height=0.014)
round_screen("hsi", scr["hsi"], PLATE)
# The data entry display in its black frame.
x, y, w, h = scr["ded"]
mesh_object("ded", quad_mesh("ded", w / 1000, h / 1000, "ded"), rect_point(scr["ded"], PLATE + 0.0005), PANEL.rot, props={"no_shadow": True})
frame("black", (x - 3.0, y - 3.0, w + 6.0, h + 6.0), (x, y, w, h), PLATE - 0.001, PLATE + 0.004)

# --- faces and controls
for f in layout["faces"]:
    r = f["rect"]
    off = PLATE
    key = f["key"]
    if f["control"] is None:
        if key.startswith(("Item(Lamp(", "Item(Led(", "Item(Gauge", "LedBars", "Item(GearLights")):
            # A light or window: a black frame round it.
            x, y, w, h = r
            frame("black", (x - 1.5, y - 1.5, w + 3.0, h + 3.0), (x, y, w, h), off - 0.001, off + 0.002)
        face(key, r, off + 0.0005, f["round"])
        if key.startswith("Item(Dial(") and not f["round"] and f["key"] not in INSTRUMENTS:
            # The tape instruments: a black case with a screw in each corner, two setting knobs
            # under the counters.
            x, y, w, h = r
            frame("black", (x - 4.0, y - 4.0, w + 8.0, h + 21.0), (x, y, w, h), 0.0, off + 0.005)
            plane_box("black", "black", (x, y + h, w, 17.0), 0.0, off + 0.005)
            for sx in (0, 1):
                for sy in (0, 1):
                    knob(x - 2.5 + sx * (w + 5.0), y - 2.5 + sy * (h + 17.0), 0.002, 0.001, "metal", offset=off + 0.005)
            for u in (x + w * 0.3, x + w * 0.7):
                knob(u, y + h + 8.0, 0.004, 0.008, "dark", offset=off + 0.005)
    elif f["kind"] == "osb":
        control(key, r, BEZEL, f["control"], "osb")
    else:
        control(key, r, off, f["control"], f["kind"])


# --- dressing: what the layout does not carry
def dress(r, rows, mat="black"):
    """A plate over the layout rectangle r with its fittings in rows from the top: k / K small /
    large knob, t toggle, b key, w window, s a square lit pushbutton, . nothing."""
    x, y, w, h = r
    panel_box(mat, mat, r, PLATE)
    for i, row in enumerate(rows):
        v = y + h * (i + 0.5) / len(rows)
        for j, c in enumerate(row):
            u = x + w * (j + 0.5) / len(row)
            if c in "kK":
                rad, high = (0.006, 0.011) if c == "k" else (0.009, 0.014)
                knob(u, v, rad + 0.003, 0.002, "dark", offset=PLATE)
                knob(u, v, rad, high, "metal" if c == "k" else "dark", offset=PLATE + 0.002)
            elif c == "t":
                knob(u, v, 0.005, 0.003, "dark", offset=PLATE)
                knob(u, v - 3.0, 0.0022, 0.016, "metal", offset=PLATE + 0.003)
            elif c == "b":
                plane_box("dark", "dark", (u - 6.0, v - 4.5, 12.0, 9.0), PLATE, PLATE + 0.005)
            elif c == "w":
                plane_box("tube", "tube", (u - 12.0, v - 5.0, 24.0, 10.0), PLATE, PLATE + 0.002)
            elif c == "s":
                plane_box("frame", "frame", (u - 6.0, v - 6.0, 12.0, 12.0), PLATE, PLATE + 0.006)


# The pilot's side: the wing sweep and flap indicators' panel top left, the landing gear panel's
# knobs, the autopilot and damper panel under the caution lights.
dress((-692.0, -228.0, 160.0, 54.0), ["ww.k", "tttK"])
dress((-588.0, -92.0, 60.0, 106.0), ["k", "ss", "tt"])
dress((-520.0, 86.0, 366.0, 104.0), ["KtttttK", "sssswwk", "bbbbbbbb"])
dress((-516.0, -28.0, 110.0, 56.0), ["tKt"])
dress((-520.0, 34.0, 96.0, 44.0), ["ttk"])
dress((-256.0, 0.0, 100.0, 78.0), ["ww", "kk"])
# Between the seats: the radios and the navigation panel under the left display and the
# countermeasures.
dress((-146.0, 36.0, 184.0, 154.0), ["wwww", "kKKk", "bbbbbb", "tttt"])
dress((46.0, -46.0, 186.0, 68.0), ["wwKK", "tttttt"])
dress((46.0, 30.0, 186.0, 160.0), ["bbbbbbb", "bbbbbbb", "bbbbbbb", "k.ww.k", "tttt"])
dress((172.0, -164.0, 64.0, 21.0), ["tt"])
dress((204.0, -136.0, 32.0, 82.0), ["k", "k", "t"])
# The weapon systems officer's side: the attack radar's controls right of the large display,
# the pod's panel and the keyboard under his keys, the knobs under the right display.
dress((490.0, -228.0, 204.0, 186.0), ["kKKk", "tttt", "ww", "sssss", "KkkK"])
dress((454.0, 36.0, 240.0, 154.0), ["bbbbbbbb", "bbbbbbbb", "bbbbbbbb", "KttttK"])
dress((270.0, 138.0, 178.0, 52.0), ["kttttk"])
dress((240.0, -26.0, 28.0, 150.0), ["k", "t", "t", "k"])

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
floor_z = FLOOR - EYE[2]
for shift in (Vector((0.0, 0.0, 0.0)), to_other):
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

# The centre sticks: the seat's own is the `stick` (pivot on the floor on its centre line, the
# grip raised on a shaft), the other seat's a still copy; a boot at each one's foot.
stick = objs["stick"]
pivot = C(EYE[0], STICK_S, FLOOR + 0.01)
stick.location = pivot
for c in stick.children:
    c.location.z += STICK_RAISE
stick["grip"] = float(stick["grip"]) + STICK_RAISE
rod("metal", (0, 0, 0), (0, 0, STICK_RAISE + 0.02), 0.011, "metal", stick)
for c in stick.children:
    copy_of(c, pivot + to_other + c.location)
if WSO:
    # In the right seat both centre sticks stand still and the tracking handle is the `stick`.
    for c in list(stick.children):
        copy_of(c, pivot + c.location)
        drop(c)
    stick.location = HC_PIVOT
    for o in hc_parts:
        o.parent = stick
        o.location = o.location - HC_PIVOT
    stick["grip"] = HC_GRIP
    stick["tilt"] = True
for p in (pivot, pivot + to_other):
    rod("rubber", p, p + Vector((0, 0, 0.06)), 0.04, "rubber")
    box("dark", "dark", p + Vector((0.0, 0.0, -0.004)), (0.12, 0.12, 0.008))

throttle = objs["throttle"]
full = objs["throttle_full"]
buttons = [objs[n] for n in BUTTONS]
gear = objs["control_Action_Gear_.001"]
# Throttle: the two engines' levers swinging together about a pivot sunk in the left console,
# up through the slots of the quadrant's cover; a grip on each (the Tornado's: a rounded body
# lying along the hand, nose up, on the lever under its aft end) with the thumb's switches on the
# inboard one's inboard face. Built upright in millimetres (x inboard, y forward, z up the
# levers, the hand's place at the origin), then leant aft to idle about the pivot.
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
# The gear handle left of the gear lights, the target buttons low on the pilot's side.
gear.location = point(-668.0, -66.0, 0.0)
gear.rotation_mode = "QUATERNION"
gear.rotation_quaternion = PANEL.rot
panel_box("black", "black", (-624.0, 30.0, 96.0, 160.0), PLATE - 0.001)
for i, o in enumerate(buttons):
    col_, row = i // 3, i % 3
    o.location = point(-600.0 + 48.0 * col_, 60.0 + 44.0 * row, PLATE)
    o.rotation_mode = "QUATERNION"
    o.rotation_quaternion = PANEL.rot

# The HUD on the glare shield before the pilot: its low projector box sunk in the shield, the
# combiner glass (the pilot's cockpit's HUD glass; from the right seat its frame only) between
# two arms.
hud = next(o for n, o in objs.items() if n.startswith("hud_glass"))
hud_x = PILOT_EYE[0] - EYE[0]
hud_y = HUD_Y
half_x, glass_lo, glass_hi = HUD_GLASS


def hud_outline():
    """The combiner's outline (x, z) anticlockwise from the lower left as the pilot sees it: a
    plate with its top corners clipped."""
    cx, cz = half_x * HUD_CLIP[0], (glass_hi - glass_lo) * HUD_CLIP[1]
    pts = [(-half_x, glass_lo), (half_x, glass_lo), (half_x, glass_hi - cz), (half_x - cx, glass_hi), (-half_x + cx, glass_hi), (-half_x, glass_hi - cz)]
    return [(hud_x + x, z) for x, z in pts]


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
        tx = (x - hud_x + half_x) / (2 * half_x)
        tz = (z - glass_lo) / (glass_hi - glass_lo)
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
# Its arms: a thin strut up each side from the shield to the clipped corner, a brace ahead.
post_x = half_x + HUD_BAR / 2
for sx in (-1, 1):
    px = hud_x + sx * post_x
    foot = shade_z(px, hud_y) - 0.01
    top = glass_hi - (glass_hi - glass_lo) * HUD_CLIP[1]
    rod("frame", (px, hud_y, foot), (px, hud_y, top), HUD_BAR / 2, "frame", n=6)
    rod("frame", (px, hud_y, glass_lo + 0.03), (hud_x + sx * post_x * 0.9, hud_y + 0.08, shade_z(px, hud_y + 0.08) - 0.01), HUD_BAR / 2, "frame", n=6)
# The projector: a low box in the shield under the glass, its lens in its top.
body_top = glass_lo - 0.004
body_y = (hud_y - 0.05, hud_y + 0.07)
body_low = min(shade_z(hud_x, y) for y in body_y) - 0.012
box("hud_box", "hud_box", (hud_x, sum(body_y) / 2, (body_top + body_low) / 2), (2 * half_x - 0.03, body_y[1] - body_y[0], body_top - body_low))
box("dark", "dark", (hud_x, hud_y - 0.012, body_top + 0.001), (0.16, 0.06, 0.002))
box("black", "black", (hud_x, hud_y - 0.012, body_top + 0.0025), (0.14, 0.046, 0.001))
# The approach indexer left of the HUD on a stalk (the pilot's only).
for o in [o for n, o in objs.items() if n.startswith("approach")]:
    if WSO:
        drop(o)
        continue
    at = Vector((hud_x - (post_x + 0.045), hud_y + 0.01, 0.0))
    at.z = shade_z(at.x, at.y) + 0.06
    o.location = at
    box("dark", "dark", at + Vector((0, 0.007, 0)), (0.028, 0.010, 0.068))
    box("dark", "dark", at + Vector((0, 0.007, -0.047)), (0.010, 0.010, 0.03))
# Flood lamps: either side behind the head, one under the shield's lip over the seat's
# instruments.
objs["lamp"].location = Vector((-0.25, -0.05, -0.12))
objs["lamp.001"].location = Vector((0.25, -0.05, -0.12))
objs["lamp.002"].location = point(EYE[0] * 1000, -120.0, 0.14)

bpy.data.orphans_purge(do_recursive=True)
bpy.context.view_layer.update()
print(f"seat {'wso' if WSO else 'pilot'}: stick grip {stick['grip']:.3f} m at {tuple(round(c, 3) for c in stick.location)}; "
      f"throttle {tuple(round(c, 3) for c in throttle.location)}; panel bottom s {low_s:.3f} z {low_z:.3f}; "
      f"HUD y {hud_y:.3f}, shield there at z {shade_z(hud_x, hud_y) + EYE[2]:.3f}, glass {glass_z(EYE[1] - hud_y, PILOT_EYE[0]):.3f} over it")
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
