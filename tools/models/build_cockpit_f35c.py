# Builds the F-35C Lightning II cockpit master (assets-src/blend/cockpit_f35c.blend) from the
# panel layout, after photographs of the F-35's cockpit and its trainers:
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_f35c.py -- \
#       assets-src/blend/cockpit_f35c_layout.json assets-src/blend/cockpit_f35c.blend
# then tools/models/export.sh cockpit_f35c. The layout JSON is written by
# `UPDATE_LAYOUT=1 cargo test layout_files` from `PanelLayout::f35c` (src/cockpit3d/f35c_layout.rs).
#
# Life size, from tools/models/build_cockpit_f22.py (the base's kept parts scaled down by
# F117_SCALE about the eye). Kept, with their materials, labels and control properties: the seat
# with the ejection handle, the gear handle and the five target buttons, the flood lamps. No HUD
# (the helmet is the F-35's head-up display) and no approach indexer. Built here, low-poly:
# - The panoramic cockpit display (`screen_pcd`, the pod's picture `trackcam_pcd` just behind
#   it) in a thick bolted frame, leaning back TILT under the glare shield's deep hood, whose lip
#   stands in front of the screen's top and whose sides slope down and out to the side panels;
#   the hood runs forward into the deck under the glass' front.
# - The centre column under the display: the HMD/MFD brightness panel, the armament panel and
#   the square standby flight display (`adi`) with ALIGN and BRT, the communication/display
#   controller's keypad folded back towards the seat (PED), the pedestal down to the floor.
# - The side panels (the layout's |x| > 150) folded towards the pilot on pillars well outboard
#   of the column (`Wing`), the leg wells open between: the landing gear panel on the left, AUTO
#   RECOVERY, MASTER CAUTION, the bay doors and the target buttons on the right.
# - The consoles: the side stick on the right one, the throttle on the left one; the walls up to
#   the glass' sill with a rail along it, the floor, the rudder pedals, the turtle deck aft.
# - The canopy's bow arching over ahead of the eye, inside the glass.
#
# It fits the exterior's one-piece canopy (tools/models/aircraft.py `f35c`, f35.blend's
# `f35_body`, measured: `F35_CANOPY`) with the eye at s 3.75, 0.98 above the nose tip.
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
import instrument_ref  # noqa: E402

layout_path, out = sys.argv[sys.argv.index("--") + 1:][:2]
layout = json.load(open(layout_path))
INSTRUMENTS = instrument_ref.of_layout(layout)
root = bpy.data.objects["cockpit"]

F117_SCALE = 1.4706
# The exterior's canopy glass (f35.blend `f35_body`, materials pal_144/145, sliced): s aft of the
# nose, the sill's z (the glass' lowest edge) and its half width there, the top's z (above the
# nose tip); and the eye in that frame.
F35_CANOPY = [(2.00, 0.614, 0.23, 0.689), (2.20, 0.572, 0.356, 0.810),
              (2.40, 0.563, 0.422, 0.931), (2.60, 0.554, 0.475, 1.049), (2.80, 0.545, 0.520, 1.159),
              (3.00, 0.554, 0.547, 1.237), (3.20, 0.601, 0.557, 1.277), (3.40, 0.653, 0.553, 1.292),
              (3.60, 0.705, 0.544, 1.290), (3.80, 0.757, 0.523, 1.278), (4.00, 0.805, 0.493, 1.261),
              (4.20, 0.854, 0.460, 1.244), (4.40, 0.902, 0.420, 1.227), (4.60, 1.094, 0.259, 1.211),
              (4.75, 1.170, 0.100, 1.190)]
EYE_S, EYE_Z = 3.75, 0.98


def canopy(y):
    """The glass at y in front of the eye: (the sill's z, the half width at the sill, the top's z)."""
    s = EYE_S - y
    for a, b in zip(F35_CANOPY, F35_CANOPY[1:]):
        if a[0] <= s <= b[0]:
            t = (s - a[0]) / (b[0] - a[0])
            sill, hw, top = (a[k] + (b[k] - a[k]) * t for k in (1, 2, 3))
            return sill - EYE_Z, hw, top - EYE_Z
    raise ValueError(y)


RIGHT = Vector((1.0, 0.0, 0.0))


class Plane:
    """A flat part of the panel: layout (0, v0) at `origin`, leaning `tilt` degrees back (its
    top away from the pilot)."""

    def __init__(self, origin, tilt, v0=0.0):
        t = math.radians(tilt)
        self.origin, self.v0 = origin, v0
        self.up = Vector((0.0, math.sin(t), math.cos(t)))
        self.normal = Vector((0.0, -math.cos(t), math.sin(t)))
        self.rot = Matrix((RIGHT, -self.normal, self.up)).transposed().to_quaternion()

    def point(self, u, v, offset=0.0):
        return self.origin + RIGHT * (u / 1000) - self.up * ((v - self.v0) / 1000) + self.normal * offset


class Wing:
    """A side panel: the layout's points outboard of |u| U0 on a plane folded `angle` degrees
    towards the pilot about a line on the main plane SHIFT m further out than U0, raised LIFT
    mm up it."""

    def __init__(self, main, side, u0, shift, angle, lift):
        a = math.radians(angle)
        self.main, self.side, self.u0, self.shift, self.lift = main, side, u0, shift, lift
        self.out = RIGHT * side * math.cos(a) + main.normal * math.sin(a)
        self.up = main.up
        self.normal = main.normal * math.cos(a) - RIGHT * side * math.sin(a)
        self.rot = Matrix((self.out * side, -self.normal, self.up)).transposed().to_quaternion()

    def point(self, u, v, offset=0.0):
        hinge = self.main.point(self.side * (self.u0 + self.shift * 1000), v - self.lift)
        return hinge + self.out * ((abs(u) - self.u0) / 1000) + self.normal * offset


# The panoramic display: its top edge PCD_TOP (in front of and under the eye), leaning back TILT
# degrees; the layout's origin is its bottom edge's middle, the brightness and armament panels
# and the standby display under it on the same plane (MAIN). The keypad's panel (layout v from
# PED_V down) folds back towards the seat (PED). The side panels (|u| > WING_U) lie on the
# display's plane (WING_ANGLE 0: the user's photo, they are not angled in), WING_SHIFT further
# out, WING_LIFT higher (`Wing`; their tops beside the display's lower part, as in photographs),
# on one face either side from the display's frame out to the wall, its top along the hood and
# the side deck (`side_face`).
scr = layout["screens"]
PCD_H = scr["pcd"][3]
TILT = 18.0
PCD_TOP = Vector((0.0, 0.735, -0.235))
MAIN = Plane(PCD_TOP - Plane(PCD_TOP, TILT).up * (PCD_H / 1000), TILT)
PED_V = 125.0
PED_TILT = 50.0
PED = Plane(MAIN.point(0.0, PED_V), PED_TILT, PED_V)
WING_U = 150.0
WING_SHIFT = 0.14
WING_ANGLE = 0.0
WING_LIFT = 45.0
WINGS = {s: Wing(MAIN, s, WING_U, WING_SHIFT, WING_ANGLE, WING_LIFT) for s in (-1, 1)}
# The side panels' plates reach from v WING_TOP to WING_BOTTOM.
WING_TOP = 12.0
WING_BOTTOM = 200.0
# The display's frame (layout mm round the screen) and how far it stands out of the screen.
PCD_FRAME = (28.0, 26.0, 12.0)  # sides, top, bottom
FRAME_PROUD = 0.012
# The glare shield's hood: its outline seen from behind (the right half in the eye frame, from
# the middle of its top out and down its side to the side panels), its lip LIP_OUT in front of
# the display's plane, HOOD_T thick; forward to HOOD_FRONT, its top dropping HOOD_DROP, then a
# deck down to the glass' sill and along it to the glass' front (DECK_Y).
HOOD = [(0.0, -0.175), (0.245, -0.175), (0.310, -0.195), (0.335, -0.250), (0.352, -0.300),
        (0.375, -0.360), (0.400, -0.415)]
LIP_OUT = 0.035
HOOD_T = 0.016
HOOD_FRONT = 1.05
HOOD_DROP = 0.04
DECK_Y = [1.40, 1.55, 1.74]
# Floor, the tub's rear bulkhead (the turtle deck from it back to TURTLE), the walls' inner face
# WALL_IN inside the glass' sill (at most WALL_X out), WALL_T thick.
FLOOR = -1.0
REAR = -0.70
TURTLE = -0.95
WALL_IN = 0.03
WALL_X = 0.52
WALL_T = 0.012
WALL_Y = [REAR, -0.55, -0.40, -0.25, 0.0, 0.25, 0.45, 0.60, 0.75, 0.90, 1.05, 1.20, 1.40]
# Consoles (the throttle on the left one, the stick on the right one): x, y and their top.
CONSOLE_X0 = 0.21
# Their front against the side panels' foot (the fillers under them).
CONSOLE_Y = (-0.42, MAIN.point(0.0, WING_BOTTOM).y)
CONSOLE_TOP = -0.60
# The front bulkhead closing the footwell, the pedestal's half width.
FRONT = 1.02
PED_HALF = 0.094
# Seat: its cushion's top, the eye over the hips.
SEAT_TOP = -0.80
# Side stick on the right console (its pivot well outboard: the game moves it by tilt), the
# throttle's idle and full along the left one, full just short of the side panel in front (the
# user's photo).
STICK = Vector((0.33, 0.40, CONSOLE_TOP))
THROTTLE_TRAVEL = 0.18
THROTTLE = Vector((-0.325, CONSOLE_Y[1] - 0.06 - THROTTLE_TRAVEL, CONSOLE_TOP + 0.085))
# Segments of the round parts (bezels, buttons, knobs): low-poly.
ROUND = 16
KNOB = 8
PLATE = 0.004


def wall_x(y):
    """The walls' inner face at y."""
    return min(WALL_X, canopy(y)[1] - WALL_IN)


def sill(y):
    """The glass' sill at y."""
    return canopy(y)[0]


def plane_at(u, v):
    """The plane a layout point lies on."""
    if abs(u) >= WING_U and v > WING_TOP - 6.0:
        return WINGS[1 if u > 0 else -1]
    if v >= PED_V:
        return PED
    return MAIN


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


# --- keep, drop
KEEP = (
    "seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_", "lamp",
    "control_Action_Gear_.001", "button_NEAR", "button_NEXT", "button_NONE", "button_WPN", "button_DTL",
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


material("screen_pcd", "screen_left")
material("trackcam_pcd", "trackcam")
coloured("red", "yellow", (0.55, 0.04, 0.03))
# The F-35's dark grey panels and tub, its near-black plates, frame and hood.
coloured("panel_f35", "panel_grey", (0.075, 0.078, 0.085), 0.7)
coloured("plate_f35", "panel_grey", (0.022, 0.023, 0.026), 0.8)
coloured("shield", "panel_grey", (0.014, 0.014, 0.016), 0.85)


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


def finish(bm, me, mat):
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats[mat])
    return me


def box_mesh(name, size, mat, centre=(0.0, 0.0, 0.0), rot=None):
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    m = Matrix.Translation(centre) @ (rot.to_matrix().to_4x4() if rot is not None else Matrix.Identity(4)) @ Matrix.Diagonal((*size, 1.0))
    bmesh.ops.create_cube(bm, size=1.0, matrix=m)
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for i, l in enumerate(f.loops):
            l[uv].uv = ((0, 0), (1, 0), (1, 1), (0, 1))[i % 4]
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats[mat])
    return me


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


def cylinder_mesh(name, r, h, mat, axis="-Y", centre=(0.0, 0.0, 0.0), n=KNOB):
    """A closed cylinder of radius r and height h from `centre` along `axis` (local)."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    rot = {
        "Z": Matrix.Identity(4),
        "-Y": Matrix.Rotation(math.radians(90.0), 4, "X"),
        "X": Matrix.Rotation(math.radians(90.0), 4, "Y"),
        "-X": Matrix.Rotation(math.radians(-90.0), 4, "Y"),
    }[axis]
    m = Matrix.Translation(centre) @ rot @ Matrix.Translation((0.0, 0.0, h / 2))
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=n, radius1=r, radius2=r, depth=h, matrix=m)
    return finish(bm, me, mat)


def loft_mesh(name, rings, mat, n=KNOB):
    """A closed tube through rings (centre, a, b): each ring the points centre + a cos t + b sin t
    (the grips of the stick and the throttle)."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    loops = []
    for c, a, b in rings:
        loops.append([bm.verts.new(Vector(c) + Vector(a) * math.cos(2 * math.pi * i / n) + Vector(b) * math.sin(2 * math.pi * i / n)) for i in range(n)])
    for l0, l1 in zip(loops, loops[1:]):
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((l0[i], l0[j], l1[j], l1[i]))
    bm.faces.new(loops[0][::-1])
    bm.faces.new(loops[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return finish(bm, me, mat)


def section_mesh(name, sections, mat, closed=True, caps=True):
    """A solid lofted through convex sections (lists of points, the same count each); open
    (`closed` False: a strip through polylines) and without end caps if asked."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    loops = [[bm.verts.new(p) for p in s] for s in sections]
    n = len(sections[0])
    for l0, l1 in zip(loops, loops[1:]):
        for i in range(n if closed else n - 1):
            j = (i + 1) % n
            bm.faces.new((l0[i], l0[j], l1[j], l1[i]))
    if caps:
        bm.faces.new(loops[0][::-1])
        bm.faces.new(loops[-1])
    if closed:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    else:
        # A sheet is drawn one-sided: every face turned towards the eye (the origin), else the
        # hood's sides and underside, which the eye sees from below, are culled.
        bm.normal_update()
        flip = [f for f in bm.faces if f.normal.dot(f.calc_center_median()) > 0.0]
        bmesh.ops.reverse_faces(bm, faces=flip)
    return finish(bm, me, mat)


def loft(name, mat, sections, closed=True, caps=True):
    return mesh_object(name, section_mesh(name, sections, mat, closed, caps), (0, 0, 0))


def box(name, mat, centre, size, rot=Euler((0, 0, 0)), parent=root):
    return mesh_object(name, box_mesh(name, size, mat), centre, rot, parent=parent)


def pbox(mat, r, d0, d1, pl=None):
    """A box over the rectangle r (layout mm) from d0 to d1 m off its plane (`pl`, or the plane
    its middle lies on)."""
    x, y, w, h = r
    pl = pl or plane_at(*centre(r))
    c = pl.point(x + w / 2, y + h / 2, (d0 + d1) / 2)
    return box(mat, mat, c, (w / 1000, abs(d1 - d0), h / 1000), pl.rot)


def frame(mat, outer, inner, d0, d1, pl=None):
    """A rectangular frame (layout mm, outer and inner rectangles) from d0 to d1 m off the
    plane."""
    ox, oy, ow, oh = outer
    ix, iy, iw, ih = inner
    pl = pl or plane_at(*centre(outer))
    for r in ((ox, oy, ow, iy - oy), (ox, iy + ih, ow, oy + oh - iy - ih), (ox, iy, ix - ox, ih), (ix + iw, iy, ox + ow - ix - iw, ih)):
        pbox(mat, r, d0, d1, pl)


def plate(r, screws=True, mat="plate_f35", depth=PLATE, pl=None):
    """A black panel plate over r (layout mm) with a screw in each corner."""
    pbox(mat, r, 0.0, depth, pl)
    if screws:
        x, y, w, h = r
        for u, v in ((x + 4.0, y + 4.0), (x + w - 4.0, y + 4.0), (x + 4.0, y + h - 4.0), (x + w - 4.0, y + h - 4.0)):
            screw_at(u, v, depth, pl=pl)


def screw_at(u, v, offset, r=0.0022, pl=None):
    pl = pl or plane_at(u, v)
    mesh_object("metal", cylinder_mesh("metal", r, 0.0012, "metal", n=6), pl.point(u, v, offset), pl.rot)


def knob(u, v, r=0.006, h=0.012, mat="metal", offset=0.0):
    """A round knob standing out of the panel at layout (u, v)."""
    mesh_object(mat, cylinder_mesh(mat, r, h, mat, n=KNOB), point(u, v, offset), rotation(u, v))


def pointer_knob(u, v, r, offset, turn=0.0):
    """A selector knob: a dark skirt, the knob, a white pointer bar across its top."""
    knob(u, v, r + 0.003, 0.003, "dark", offset)
    knob(u, v, r, 0.012, "black", offset + 0.003)
    lean = Matrix.Rotation(math.radians(turn), 3, "Y")
    me = box_mesh("metal", (0.0025, 0.002, r * 1.7), "metal", (0.0, -0.0155 - offset, 0.0), lean.to_quaternion())
    mesh_object("metal", me, point(u, v), rotation(u, v))


def toggle(u, v, offset=0.0, up=True):
    """A toggle switch: a round base and a lever leaning up or down the panel from its centre."""
    mesh_object("dark", cylinder_mesh("dark", 0.005, 0.004, "dark", n=KNOB), point(u, v, offset), rotation(u, v))
    lean = Matrix.Rotation(math.radians(-35.0 if up else 35.0), 3, "X")
    me = box_mesh("metal", (0.0035, 0.016, 0.0035), "metal", lean @ Vector((0.0, -0.008, 0.0)), lean.to_quaternion())
    mesh_object("metal", me, point(u, v, offset + 0.002), rotation(u, v))
    me = cylinder_mesh("metal", 0.0025, 0.004, "metal", centre=lean @ Vector((0.0, -0.016, 0.0)), n=KNOB)
    mesh_object("metal", me, point(u, v, offset + 0.002), rotation(u, v))


def rocker(u, v, offset):
    """A rocker switch (the brightness panel's BRT, VIDEO BRT and CONT)."""
    pbox("black", (u - 4.0, v - 7.0, 8.0, 14.0), offset, offset + 0.004)
    pbox("panel_grey", (u - 2.8, v - 5.8, 5.6, 11.6), offset + 0.004, offset + 0.007)


def face(key, r, offset):
    """An atlas face over the rectangle r."""
    x, y, w, h = r
    if key in INSTRUMENTS:
        model = INSTRUMENTS[key]
        o = empty("instrument", rect_point(r, offset), rect_rotation(r), props=instrument_ref.props(key, model))
        o.scale = instrument_ref.scale3(model, w, h, key)
        return
    me = quad_mesh("atlas", w / 1000, h / 1000, "atlas")
    mesh_object("atlas", me, rect_point(r, offset), rect_rotation(r), props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})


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
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.002
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -height, cz), parent=hl, props={"no_shadow": True})


def screen(mat, r, offset, behind=None, pl=None):
    """A display over the rectangle r: a quad, another one (`behind`) 3 mm behind it."""
    if instrument_ref.screen(face, mat, r, max(offset, PLATE + 0.0005)):
        return
    pl = pl or plane_at(*centre(r))
    x, y, w, h = r
    u, v = centre(r)
    mesh_object(mat, quad_mesh(mat, w / 1000, h / 1000, mat), pl.point(u, v, offset), pl.rot, props={"no_shadow": True})
    if behind:
        mesh_object(behind, quad_mesh(behind, w / 1000, h / 1000, behind), pl.point(u, v, offset - 0.003), pl.rot, props={"no_shadow": True})


def rod(name, a, b, radius, mat, parent=root, n=KNOB):
    """A cylinder from a to b (parent frame)."""
    a, b = Vector(a), Vector(b)
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=n, radius1=radius, radius2=radius, depth=(b - a).length)
    bm.to_mesh(me)
    bm.free()
    rot = Vector((0, 0, 1)).rotation_difference((b - a).normalized()).to_matrix().to_4x4()
    me.transform(Matrix.Translation((a + b) / 2) @ rot)
    me.materials.append(mats[mat])
    return mesh_object(name, me, (0, 0, 0), parent=parent)


def mirrored(pts):
    """A right half outline (x, ...) from the middle out, as a whole one from the left end."""
    return [(-p[0],) + tuple(p[1:]) for p in reversed(pts[1:])] + list(pts)


def inset(pts, d):
    """A polyline of (x, z) points moved d inwards (to the right of its direction)."""
    res = []
    n = len(pts)
    for i in range(n):
        a = Vector(pts[max(i - 1, 0)])
        b = Vector(pts[min(i + 1, n - 1)])
        t = (b - a).normalized()
        res.append((pts[i][0] + t.y * d, pts[i][1] - t.x * d))
    return res


# --- the panoramic display: the screen, the pod's picture behind it, a housing behind both, the
# thick frame round it with screws, standing FRAME_PROUD out of the screen
pcd = scr["pcd"]
x, y, w, h = pcd
fs, ft, fb = PCD_FRAME
outer = (x - fs, y - ft, w + 2 * fs, h + ft + fb)
screen("screen_pcd", pcd, 0.0, "trackcam_pcd", MAIN)
frame("plate_f35", outer, (x - 1.0, y - 1.0, w + 2.0, h + 2.0), -0.006, FRAME_PROUD, MAIN)
frame("black", (x - 1.0, y - 1.0, w + 2.0, h + 2.0), (x, y, w, h), -0.006, 0.002, MAIN)
pbox("shield", outer, -0.07, -0.006, MAIN)
# Above the frame up into the hood's underside: no slit between them.
pbox("shield", (outer[0], outer[1] - 18.0, outer[2], 18.0), -0.07, FRAME_PROUD, MAIN)
ox, oy, ow, oh = outer
n = 8
for k in range(n + 1):
    u = ox + 9.0 + (ow - 18.0) * k / n
    for v in (oy + 9.0, oy + oh - 8.0):
        screw_at(u, v, FRAME_PROUD, 0.0026, MAIN)
for k in range(1, 4):
    v = oy + 9.0 + (oh - 17.0) * k / 4
    for u in (ox + 10.0, ox + ow - 10.0):
        screw_at(u, v, FRAME_PROUD, 0.0026, MAIN)

# --- the hood: lofted from its lip (in front of the display's plane) forward, its top dropping
# HOOD_DROP to HOOD_FRONT, then down into the deck along the glass' sill to its front


def main_y(z):
    """The display's plane's y at height z."""
    return MAIN.origin.y + (z - MAIN.origin.z) * MAIN.up.y / MAIN.up.z


outline = mirrored(HOOD)
ring_lip = [Vector((px, main_y(pz) - LIP_OUT, pz)) for px, pz in outline]
TOP_POINTS = 3  # the hood's top: the first points of HOOD drop towards the front


def hood_ring(y, drop):
    pts = []
    for i, (px, pz) in enumerate(HOOD):
        pts.append((px, pz - (drop if i < TOP_POINTS else drop * 0.3)))
    return [Vector((px, y, pz)) for px, pz in mirrored(pts)]


def deck_ring(y):
    """The deck at y: flat just under the glass' sill, out to it."""
    sl, hw, _ = canopy(y)
    xs = [p[0] / HOOD[-1][0] for p in HOOD]
    pts = [(f * (hw + 0.012), sl - 0.006 - 0.006 * f) for f in xs]
    return [Vector((px, y, pz)) for px, pz in mirrored(pts)]


rings = [ring_lip, hood_ring(HOOD_FRONT, HOOD_DROP)] + [deck_ring(y) for y in DECK_Y]
loft("shield", "shield", rings, closed=False, caps=False)
# Its underside (the tunnel over the display) and the lip's face between the two.
under = inset(outline, HOOD_T)
ring_under = [Vector((px, main_y(pz) - LIP_OUT, pz)) for px, pz in under]
ring_under_f = [Vector((px, HOOD_FRONT, pz - HOOD_DROP)) for px, pz in under]
loft("shield", "shield", [ring_under, ring_under_f], closed=False, caps=False)
loft("plate_f35", "plate_f35", [ring_lip, [p + Vector((0.0, 0.002, 0.0)) for p in ring_under]], closed=False, caps=False)
# Bolts along the hood's sides, a grab handle on top of it in the middle.
for s in (-1, 1):
    for i in range(3, len(HOOD) - 1):
        (ax, az), (bx, bz) = HOOD[i], HOOD[i + 1]
        mx, mz = (ax + bx) / 2, (az + bz) / 2
        p = Vector((s * mx, main_y(mz) - LIP_OUT + 0.03, mz))
        nrm = Vector((s * (bz - az), 0.0, -(bx - ax))).normalized() * (-1)
        rod("metal", p, p + nrm * 0.003, 0.003, "metal", n=6)
hy = main_y(HOOD[0][1]) - LIP_OUT + 0.05
box("dark", "dark", (0.0, hy + 0.01, HOOD[0][1] + 0.008), (0.06, 0.014, 0.016))
# The side decks: from the hood's sides out to the glass' sill.
# They start where the side panels' face meets them (none hanging over the consoles).
deck_y = 0.60
for _ in range(4):
    deck_y = main_y(sill(deck_y) - 0.013)
side_y = [deck_y] + [y for y in (0.75, 0.90, HOOD_FRONT, 1.20) if y > deck_y + 0.03] + [DECK_Y[0]]
for s in (-1, 1):
    secs = []
    for y in side_y:
        sl, hw, _ = canopy(y)
        secs.append([Vector((s * 0.395, y, sl - 0.014)), Vector((s * (hw + 0.012), y, sl - 0.012))])
    loft("shield", "shield", secs, closed=False, caps=False)

# --- the canopy's bow: the frame arching over inside the glass from sill to sill ahead of the
# eye, its shape the glass' section there (f35.blend `f35_body` sliced at s 3.2: half width and
# height above the nose tip, the sill up to the top), BOW_W wide, BOW_D deep, BOW_GAP inside it.
BOW_S = 3.20
BOW_SECTION = [(0.557, 0.601), (0.515, 0.706), (0.480, 0.800), (0.437, 0.897), (0.395, 0.985),
               (0.350, 1.078), (0.285, 1.162), (0.216, 1.216), (0.146, 1.250), (0.050, 1.275), (0.0, 1.277)]
BOW_W, BOW_D, BOW_GAP = 0.045, 0.03, 0.008
# Points the section is smoothed to between two measured ones (Catmull-Rom).
BOW_STEPS = 4


def bow():
    y = EYE_S - BOW_S
    pts = [Vector((px, 0.0, pz - EYE_Z)) for px, pz in mirrored(BOW_SECTION[::-1])]
    ends = [pts[0] * 2 - pts[1]] + pts + [pts[-1] * 2 - pts[-2]]
    path = []
    for p0, p1, p2, p3 in zip(ends, ends[1:], ends[2:], ends[3:]):
        for k in range(BOW_STEPS):
            t = k / BOW_STEPS
            path.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                               + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    path.append(pts[-1])
    rings = []
    for i, p in enumerate(path):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        t = (b - a).normalized()
        inward = Vector((-t.z, 0.0, t.x))
        if inward.dot(Vector((0.0, 0.0, -0.3)) - p) < 0:
            inward = -inward
        o, n = p + inward * BOW_GAP, p + inward * (BOW_GAP + BOW_D)
        rings.append([Vector((o.x, y - BOW_W / 2, o.z)), Vector((o.x, y + BOW_W / 2, o.z)),
                      Vector((n.x, y + BOW_W / 2, n.z)), Vector((n.x, y - BOW_W / 2, n.z))])
    loft("bow", "dark", rings)


bow()

# --- the tub: the floor, the walls up to the sill with a rail along it, the rear bulkhead and the
# turtle deck behind it, the front bulkhead, the rudder pedals
box("panel_f35", "panel_f35", (0.0, (REAR + FRONT) / 2, FLOOR - 0.01), (2 * WALL_X, FRONT - REAR, 0.02))
for s in (-1, 1):
    secs, rails = [], []
    for y in WALL_Y:
        x, z = wall_x(y), sill(y)
        secs.append([(s * x, y, FLOOR), (s * (x + WALL_T), y, FLOOR), (s * (x + WALL_T), y, z - 0.02), (s * x, y, z - 0.02)])
    # The rail along the sill, up to the side deck.
    for y in [y for y in WALL_Y if y < side_y[0] - 0.02] + [side_y[0]]:
        x, z, hw = wall_x(y), sill(y), canopy(y)[1]
        rails.append([(s * (x - 0.014), y, z - 0.026), (s * (hw + 0.012), y, z - 0.026), (s * (hw + 0.012), y, z - 0.004), (s * (x - 0.006), y, z - 0.004)])
    loft("panel_f35", "panel_f35", secs)
    loft("frame", "frame", rails)
# The rear bulkhead up to the sill, the turtle deck from its top back to the glass' aft end.
xr = wall_x(REAR) + WALL_T
box("panel_f35", "panel_f35", (0.0, REAR - 0.01, (sill(REAR) + FLOOR) / 2), (2 * xr, 0.02, sill(REAR) - FLOOR))
tsecs = []
for y in (REAR, -0.80, -0.88, TURTLE):
    sl, hw, _ = canopy(y)
    tsecs.append([Vector((-(hw + 0.012), y, sl - 0.012)), Vector((-0.10, y, sl + 0.004)), Vector((0.10, y, sl + 0.004)), Vector((hw + 0.012, y, sl - 0.012))])
loft("shield", "shield", tsecs, closed=False, caps=False)
# The front bulkhead: from the floor up to the side decks, narrower up under the hood's top.
zs = sill(FRONT) - 0.02
zt = HOOD[0][1] - HOOD_DROP - HOOD_T - 0.006
box("dark", "dark", (0.0, FRONT + 0.01, (FLOOR + zs) / 2), (2 * WALL_X, 0.02, zs - FLOOR))
box("dark", "dark", (0.0, FRONT + 0.01, (zs + zt) / 2), (0.60, 0.02, zt - zs))
# Rudder pedals in the footwells either side of the pedestal.
for s in (-1, 1):
    box("metal", "metal", (s * 0.17, FRONT - 0.12, FLOOR + 0.14), (0.08, 0.02, 0.17), Euler((math.radians(-20.0), 0, 0)))
    box("dark", "dark", (s * 0.17, FRONT - 0.07, FLOOR + 0.07), (0.03, 0.10, 0.12))

# --- the centre column: the upper panels on the display's plane, the keypad folded back, the
# pedestal behind and under them down to the floor
COL = (-90.0, 90.0)
col_top = PCD_FRAME[2]
col_bottom = 205.0
x0, x1 = COL
# The column's body: behind the upper panels (up to the display's frame), behind the keypad's
# fold, then narrower (LOW_HALF) down to the floor, a round boss on its face (convex pieces).
LOW_HALF = 0.068
a, b = MAIN.point(x0, col_top), MAIN.point(x0, PED_V)
c = PED.point(x0, col_bottom)
foot = c.z - 0.04
for yz, half in (([(a.y, a.z), (b.y, b.z), (FRONT, b.z), (FRONT, a.z)], None),
                 ([(b.y, b.z), (c.y, c.z), (c.y, foot), (FRONT, foot), (FRONT, b.z)], None),
                 ([(c.y + 0.01, foot), (c.y + 0.05, FLOOR), (FRONT, FLOOR), (FRONT, foot)], LOW_HALF)):
    xa, xb = (x0 / 1000, x1 / 1000) if half is None else (-half, half)
    loft("panel_f35", "panel_f35", [[(xa, py, pz) for py, pz in yz], [(xb, py, pz) for py, pz in yz]])
boss_z = foot - 0.10
boss_y = c.y + 0.01 + 0.04 * (foot - boss_z) / (foot - FLOOR)
mesh_object("black", cylinder_mesh("black", 0.034, 0.03, "black", n=ROUND), (0.0, boss_y + 0.012, boss_z))
mesh_object("dark", cylinder_mesh("dark", 0.020, 0.032, "dark", n=ROUND), (0.0, boss_y + 0.012, boss_z))
# The brightness panel (HMD and MFD knobs, the BRT and video rockers) just under the frame.
plate((x0, col_top + 1.0, x1 - x0, 41.0 - col_top - 1.0))
for u in (-76.0, 76.0, -12.0, 12.0):
    rocker(u, 22.0, PLATE)
pointer_knob(-49.0, 21.0, 0.006, PLATE, -40.0)
pointer_knob(49.0, 21.0, 0.006, PLATE, 30.0)
# The armament panel: the A, B and C/BUR knobs, MASTER ARM.
plate((x0, 42.0, 86.0, PED_V - 42.0))
for u, v, turn in ((-60.0, 57.0, -20.0), (-78.0, 72.0, 15.0), (-62.0, 107.0, 0.0)):
    pointer_knob(u, v, 0.0055, PLATE, turn)
toggle(-24.0, 80.0, PLATE)
# The standby flight display in its square bezel, ALIGN and BRT buttons under it, a knob at its
# corner.
plate((-2.0, 42.0, x1 + 2.0, PED_V - 42.0))
x, y, w, h = scr["adi"]
frame("black", (x - 1.5, y - 1.5 - 0.5, w + 3.0, h + 3.5), (x - 0.5, y - 0.5, w + 1.0, h + 1.0), PLATE, PLATE + 0.008, MAIN)
screen("adi", scr["adi"], PLATE + 0.003, "black", MAIN)
knob(x + w + 8.0, y + h - 2.0, 0.0045, 0.010, "black", PLATE)
faces = {f["key"]: f["rect"] for f in layout["faces"]}
for key in ('Item(Label("ALIGN", 47, 5))', 'Item(Label("BRT", 47, 5))'):
    x, y, w, h = faces[key]
    pbox("dark", (x - 1.0, y - 1.0, w + 2.0, h + 2.0), PLATE, PLATE + 0.003)
# The keypad's panel (folded back): the keys raised, a knob, a toggle and a red button right of
# them, a small display; the PEDAL ADJ handle beside it on the left.
plate((x0, PED_V + 3.0, x1 - x0, col_bottom - PED_V - 3.0))
KEY_LIFT = 0.004
for f in layout["faces"]:
    k = f["key"]
    x, y, w, h = f["rect"]
    if abs(x + w / 2) < 90.0 and y >= PED_V and f["control"] is None:
        pbox("black", (x - 0.5, y - 0.5, w + 1.0, h + 1.0), PLATE, PLATE + KEY_LIFT)
pbox("black", (34.0, 136.0, 40.0, 14.0), PLATE, PLATE + 0.002)
knob(44.0, 164.0, 0.007, 0.012, "black", PLATE)
toggle(66.0, 162.0, PLATE)
knob(66.0, 184.0, 0.004, 0.006, "red", PLATE)
knob(44.0, 186.0, 0.003, 0.004, "dark", PLATE)
p = PED.point(-83.0, 166.0, PLATE + 0.006)
box("black", "black", p, (0.010, 0.012, 0.064), PED.rot)

# --- the side panels: one face either side on the display's plane from its frame out to the
# wall, its top along the hood's underside and then the side deck (no gap between it and the
# display, no flat cap: the user's photo), a filler from its foot down to the floor; the plates on it


def side_face(s):
    """The face right (s 1) or left (-1) of the display: vertical slices across it, each from
    its top (the hood's underside, then the side deck at the sill) down to the plates' foot."""
    x_in = (pcd[0] + pcd[2] + PCD_FRAME[0]) / 1000
    under = inset(HOOD, HOOD_T)
    z_foot = MAIN.point(0.0, WING_BOTTOM).z
    x_out = wall_x(main_y(z_foot)) - 0.002

    def top(x):
        # Along the hood's underside (5 mm up into it: no crack), out past its end the deck.
        for (ax, az), (bx, bz) in zip(under, under[1:]):
            if ax <= x <= bx and bx > ax:
                return az + (bz - az) * (x - ax) / (bx - ax) + 0.005
        return sill(main_y(under[-1][1])) - 0.010

    xs = [x_in + (x_out - x_in) * k / 12 for k in range(13)] + [p[0] for p in under if x_in < p[0] < x_out]
    xs = sorted(set(round(x, 4) for x in xs))
    slices = [[Vector((s * x, main_y(z), z)) for z in (top(x), z_foot)] for x in xs]
    if s < 0:
        slices.reverse()
    loft("panel_f35", "panel_f35", slices, closed=False, caps=False)
    # The filler under its foot, down to the floor (outboard of the knees).
    yf = main_y(z_foot)
    box("panel_f35", "panel_f35", (s * (x_in + x_out) / 2, yf + 0.05, (z_foot + FLOOR) / 2), (x_out - x_in, 0.10, z_foot - FLOOR))


for s in (-1, 1):
    wg = WINGS[s]
    u0, u1 = WING_U + 2.0, 268.0
    side_face(s)
    # Two columns of plates.
    if s < 0:
        cols = ((-264.0, 58.0), (-204.0, 52.0))
    else:
        cols = ((154.0, 54.0), (210.0, 56.0))
    for cx, cw in cols:
        plate((cx, WING_TOP, cw, WING_BOTTOM - WING_TOP - 4.0))
# Left: HOOK/STOVL's key, the JETTISON knob on its stripes, the gear handle's slot over the gear
# lights, the EMER GEAR EXTENSION handle (red), the LAND/TAXI LIGHTS toggle; right: the AUTO
# RECOVERY handle (red) on its stripes, the ZEROIZE knob, FTA and B/U BATT toggles.
x, y, w, h = faces['Item(Label("HOOK\\nSTOVL", 15, 5))']
pbox("black", (x - 1.0, y - 1.0, w + 2.0, h + 2.0), PLATE, PLATE + 0.004)
GEAR_UV = (-178.0, 33.0)
pbox("black", (GEAR_UV[0] - 9.0, GEAR_UV[1] - 17.0, 18.0, 34.0), PLATE, PLATE + 0.002)
hz = [f["rect"] for f in layout["faces"] if f["key"] == "Item(Hazard)"]
for r in hz:
    x, y, w, h = r
    u, v = x + w / 2, y + h / 2
    if u < 0:
        # JETTISON: a large knob with a grip bar.
        knob(u, v, 0.013, 0.006, "dark", PLATE + 0.001)
        knob(u, v, 0.010, 0.016, "black", PLATE + 0.007)
        pl = plane_at(u, v)
        mesh_object("metal", box_mesh("metal", (0.022, 0.006, 0.005), "metal", (0.0, -(PLATE + 0.024), 0.0)), pl.point(u, v), pl.rot)
    else:
        # AUTO RECOVERY: a red pull handle.
        pbox("black", (u - 9.0, v - 15.0, 18.0, 30.0), PLATE + 0.001, PLATE + 0.004)
        pl = plane_at(u, v)
        mesh_object("red", box_mesh("red", (0.014, 0.020, 0.026), "red", (0.0, -(PLATE + 0.014), 0.0)), pl.point(u, v), pl.rot)
        mesh_object("red", box_mesh("red", (0.016, 0.006, 0.010), "red", (0.0, -(PLATE + 0.025), 0.009)), pl.point(u, v), pl.rot)
x, y, w, h = faces['Item(Label("EMER GEAR\\nEXTENSION", 16, 43))']
u = x + w / 2
pbox("black", (u - 11.0, 87.0, 22.0, 20.0), PLATE, PLATE + 0.003)
pbox("red", (u - 8.0, 89.0, 16.0, 16.0), PLATE + 0.003, PLATE + 0.012)
toggle(-178.0, 156.0, PLATE)
pointer_knob(238.0, 72.0, 0.008, PLATE, 30.0)
toggle(225.0, 112.0, PLATE)
toggle(249.0, 118.0, PLATE)
toggle(-235.0, 160.0, PLATE, up=False)

# --- faces and caps
for f in layout["faces"]:
    key, r = f["key"], f["rect"]
    x, y, w, h = r
    if f["control"] is None:
        lift = 0.0
        if abs(x + w / 2) < 90.0 and y >= PED_V:
            lift = KEY_LIFT
        elif key in ('Item(Label("ALIGN", 47, 5))', 'Item(Label("BRT", 47, 5))'):
            lift = 0.003
        elif key == 'Item(Label("HOOK\\nSTOVL", 15, 5))':
            lift = 0.004
        elif key.startswith(("Item(Lamp(", "Item(GearLights")):
            frame("black", (x - 1.5, y - 1.5, w + 3.0, h + 3.0), (x, y, w, h), PLATE - 0.001, PLATE + 0.003)
        face(key, r, PLATE + 0.0005 + lift)
    else:
        control(key, r, PLATE, f["control"], f["kind"])


# --- side consoles: plates on the consoles' tops round the throttle and the stick, switch
# panels (dressing; none of them is a control)
CONSOLE_FACE = CONSOLE_TOP + 0.004


def fitting(c, p):
    """A console fitting at p (on a panel's top): k / K small / large knob, t / T toggle leaning
    forward / back, g red guard, r red button, b a keypad key."""
    if c in "kK":
        r, h = (0.006, 0.010) if c == "k" else (0.009, 0.013)
        mesh_object("dark", cylinder_mesh("dark", r + 0.003, 0.002, "dark", axis="Z", n=KNOB), p)
        mesh_object("black", cylinder_mesh("black", r, h, "black", axis="Z", n=KNOB), p + Vector((0.0, 0.0, 0.002)))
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


def console_panel(x0, x1, y0, y1, rows, h=0.006):
    """A plate over x0..x1, y0..y1 (m) on a console (kept inside its top), its fittings in rows
    from the front."""
    s = 1 if x0 > 0 else -1
    inner, outer = CONSOLE_X0 + 0.008, console_outer(*CONSOLE_Y) - 0.008
    a, b = sorted((min(max(abs(x0), inner), outer), min(max(abs(x1), inner), outer)))
    x0, x1 = (a, b) if s > 0 else (-b, -a)
    box("plate_f35", "plate_f35", ((x0 + x1) / 2, (y0 + y1) / 2, CONSOLE_FACE + h / 2), (x1 - x0, y1 - y0, h))
    for i, row in enumerate(rows):
        y = y1 - (y1 - y0) * (i + 0.5) / len(rows)
        for j, c in enumerate(row):
            fitting(c, Vector((x0 + (x1 - x0) * (j + 0.5) / len(row), y, CONSOLE_FACE + h)))


def console_outer(y0, y1):
    """The console's outer side between y0 and y1 (the wall's inner face, 2 mm into it)."""
    return min(wall_x(y0 + (y1 - y0) * k / 8) for k in range(9)) + 0.002


for s in (-1, 1):
    y0, y1 = CONSOLE_Y
    x1 = console_outer(y0, y1)
    cx = s * (CONSOLE_X0 + x1) / 2
    box("panel_f35", "panel_f35", (cx, (y0 + y1) / 2, (CONSOLE_TOP + FLOOR) / 2), (x1 - CONSOLE_X0, y1 - y0, CONSOLE_TOP - FLOOR))
    box("dark", "dark", (cx, (y0 + y1) / 2, CONSOLE_TOP + 0.002), (x1 - CONSOLE_X0 - 0.01, y1 - y0 - 0.02, 0.004))
for rows, rect in (
    # The left console: behind the throttle, beside its quadrant (outboard).
    (["kKkk", "tgtt"], (-0.48, -0.22, -0.40, -0.28)),
    (["ttttt", "rkkgk"], (-0.48, -0.22, -0.26, -0.12)),
    (["kTkk", "tttt", "kkgk"], (-0.48, -0.22, -0.10, 0.12)),
    (["kk", "tt"], (-0.48, -0.22, 0.14, THROTTLE.y - 0.07)),
    (["k", "t", "k", "T"], (-0.48, -0.375, THROTTLE.y - 0.03, CONSOLE_Y[1] - 0.02)),
    # The right console: behind the stick's arm rest, ahead of the stick.
    (["kKkk", "tgtt"], (0.22, 0.48, -0.40, -0.28)),
    (["ttttt", "kTkk", "tgtt"], (0.22, 0.48, -0.26, -0.06)),
    (["kKk", "rtr"], (0.22, 0.48, STICK.y + 0.065, CONSOLE_Y[1] - 0.015)),
):
    console_panel(*rect, rows)

# --- side stick (right console), as the F-22's: a base plate and a bellows boot on the console,
# the pivot above it; a contoured grip leaning forward with the trigger and its guard in front,
# the weapon release (red), trim hat and switches on top
box("dark", "dark", STICK + Vector((0.0, 0.0, 0.006)), (0.10, 0.10, 0.004))
X, Y, Z = Vector((1.0, 0.0, 0.0)), Vector((0.0, 1.0, 0.0)), Vector((0.0, 0.0, 1.0))
boot = [(0.008, 0.042), (0.014, 0.036), (0.019, 0.037), (0.024, 0.029), (0.028, 0.030), (0.033, 0.020), (0.036, 0.014)]
mesh_object("rubber", loft_mesh("rubber", [(STICK + Z * z, X * r, Y * r) for z, r in boot], "rubber", n=12), (0, 0, 0))
stick = empty("stick", STICK + Vector((0.0, 0.0, 0.025)), props={"stick": True})
mesh_object("metal", cylinder_mesh("metal", 0.011, 0.05, "metal", axis="Z"), (0, 0, 0), parent=stick)


def spine(z):
    """The grip's centre line at height z above the pivot, leaning forward."""
    return Vector((0.0, 0.006 + (z - 0.045) * 0.25, z))


grip = [(0.042, 0.014, 0.016), (0.06, 0.018, 0.022), (0.085, 0.021, 0.026), (0.115, 0.020, 0.025), (0.14, 0.022, 0.028), (0.162, 0.024, 0.031), (0.178, 0.021, 0.027), (0.186, 0.014, 0.018)]
mesh_object("rubber", loft_mesh("rubber", [(spine(z), X * rx, Y * ry) for z, rx, ry in grip], "rubber", n=10), (0, 0, 0), parent=stick)
lean = Euler((math.radians(-14.0), 0.0, 0.0)).to_quaternion()
front_of = lambda z, d=0.0: spine(z) + Y * (0.026 + d)  # noqa: E731
mesh_object("metal", box_mesh("metal", (0.010, 0.010, 0.026), "metal", front_of(0.108, 0.004), lean), (0, 0, 0), parent=stick)
mesh_object("metal", box_mesh("metal", (0.006, 0.005, 0.052), "metal", front_of(0.105, 0.020), lean), (0, 0, 0), parent=stick)
for z in (0.081, 0.13):
    mesh_object("metal", box_mesh("metal", (0.006, 0.022, 0.005), "metal", front_of(z, 0.008)), (0, 0, 0), parent=stick)
mesh_object("dark", box_mesh("dark", (0.012, 0.010, 0.022), "dark", spine(0.07) - Y * 0.026), (0, 0, 0), parent=stick)
# A red band round the grip's middle, as on the trainers'.
mesh_object("red", loft_mesh("red", [(spine(z), X * (rx + 0.001), Y * (ry + 0.001)) for z, rx, ry in grip[2:4]], "red", n=10), (0, 0, 0), parent=stick)
head = spine(0.184)
mesh_object("red", cylinder_mesh("red", 0.0055, 0.008, "red", axis="Z", centre=head + Vector((-0.009, 0.014, -0.004))), (0, 0, 0), parent=stick)
mesh_object("dark", cylinder_mesh("dark", 0.0055, 0.007, "dark", axis="Z", centre=head + Vector((0.007, -0.002, -0.002))), (0, 0, 0), parent=stick)
mesh_object("metal", box_mesh("metal", (0.009, 0.003, 0.003), "metal", head + Vector((0.007, -0.002, 0.006))), (0, 0, 0), parent=stick)
mesh_object("metal", box_mesh("metal", (0.003, 0.009, 0.003), "metal", head + Vector((0.007, -0.002, 0.006))), (0, 0, 0), parent=stick)
for z, r in ((0.162, 0.0045), (0.142, 0.004)):
    mesh_object("dark", cylinder_mesh("dark", r, 0.006, "dark", axis="-X", centre=spine(z) - X * 0.021), (0, 0, 0), parent=stick)
# Arm rest behind the stick.
box("cushion", "cushion", (STICK.x + 0.01, STICK.y - 0.20, CONSOLE_TOP + 0.015), (0.09, 0.26, 0.03))

# --- throttle (left console): one lever on its rails in a quadrant (its cheeks with the idle,
# military and afterburner marks); a slider block, a post and a contoured grip with its switches
for x in (-0.335, -0.315):
    box("metal", "metal", (x, THROTTLE.y + THROTTLE_TRAVEL / 2, CONSOLE_TOP + 0.007), (0.005, THROTTLE_TRAVEL + 0.05, 0.006))
for x in (-0.36, -0.29):
    box("dark", "dark", (x, THROTTLE.y + THROTTLE_TRAVEL / 2, CONSOLE_FACE + 0.012), (0.008, THROTTLE_TRAVEL + 0.11, 0.024))
for y in (THROTTLE.y, THROTTLE.y + 0.13, THROTTLE.y + 0.16):
    box("metal", "metal", (-0.36, y, CONSOLE_FACE + 0.0245), (0.009, 0.003, 0.002))
box("plate_f35", "plate_f35", (-0.325, THROTTLE.y + THROTTLE_TRAVEL / 2, CONSOLE_FACE + 0.001), (0.09, THROTTLE_TRAVEL + 0.11, 0.002))
throttle = empty("throttle", THROTTLE, props={"throttle": True})
empty("throttle_full", THROTTLE + Vector((0.0, THROTTLE_TRAVEL, 0.0)), props={"anchor": "throttle_full"})
mesh_object("dark", box_mesh("dark", (0.026, 0.06, 0.03), "dark", (0.0, 0.0, -0.07)), (0, 0, 0), parent=throttle)
mesh_object("metal", loft_mesh("metal", [(Vector((0.0, 0.0, -0.056)), X * 0.009, Y * 0.014), (Vector((0.0, 0.0, -0.014)), X * 0.008, Y * 0.011)], "metal"), (0, 0, 0), parent=throttle)
# The grip: a block rising towards its front, leaning inboard, red at its thumb side; turned
# a quarter counter-clockwise (seen from above) about the post, its front outboard.
GRIP_TURN = Matrix.Rotation(math.radians(90.0), 4, "Z")


def grip_part(mat, me):
    me.transform(GRIP_TURN)
    mesh_object(mat, me, (0, 0, 0), parent=throttle)


rings = [(-0.045, 0.012, 0.014), (-0.035, 0.022, 0.024), (-0.005, 0.027, 0.030), (0.025, 0.028, 0.032), (0.045, 0.024, 0.030), (0.058, 0.014, 0.020)]
mid = lambda y: Vector((0.004, y, 0.012 + y * 0.25))  # noqa: E731
grip_part("rubber", loft_mesh("rubber", [(mid(y), X * rx, Z * rz) for y, rx, rz in rings], "rubber", n=10))
grip_part("red", box_mesh("red", (0.004, 0.034, 0.016), "red", mid(-0.012) + Vector((0.028, 0.0, -0.012))))
for mat, me in (
    ("dark", cylinder_mesh("dark", 0.006, 0.006, "dark", axis="Z", centre=mid(0.035) + Z * 0.028)),
    ("dark", box_mesh("dark", (0.010, 0.010, 0.007), "dark", mid(0.012) + Vector((0.020, 0.0, 0.020)))),
    ("metal", cylinder_mesh("metal", 0.007, 0.006, "metal", axis="X", centre=mid(0.045) + Vector((0.020, 0.0, 0.008)), n=12)),
    ("dark", box_mesh("dark", (0.008, 0.008, 0.012), "dark", mid(0.060) + Vector((0.0, 0.004, 0.0)))),
    ("red", cylinder_mesh("red", 0.004, 0.005, "red", axis="Z", centre=mid(-0.010) + Z * 0.030)),
):
    grip_part(mat, me)

# --- the kept parts
# Seat: its cushion's top at SEAT_TOP, on a pedestal from the floor.
seat = [o for o in old if o.name.startswith(SEAT)]
bpy.context.view_layer.update()
cushion = min((o for o in seat if o.name.startswith("cushion_")), key=lambda o: o.location.z)
cushion_top = max((cushion.matrix_world @ v.co).z for v in cushion.data.vertices)
for o in seat:
    o.location.z += SEAT_TOP - cushion_top
bpy.context.view_layer.update()
bottom = min((o.matrix_world @ v.co).z for o in seat if o.type == "MESH" for v in o.data.vertices)
box("dark", "dark", (0.0, -0.08, (bottom + FLOOR) / 2), (0.36, 0.40, bottom - FLOOR))
# Target buttons on the right side panel's inner column under NVG and HMD, two a row on its
# middle (181), the last one alone.
for i, n_ in enumerate(["button_NEAR", "button_NEXT", "button_NONE", "button_WPN", "button_DTL"]):
    o = objs[n_]
    u = 181.0 if i == 4 else 181.0 + (-13.0 if i % 2 == 0 else 13.0)
    v = 146.0 + 18.0 * (i // 2)
    o.location = point(u, v, PLATE)
    o.rotation_mode = "QUATERNION"
    o.rotation_quaternion = rotation(u, v)
# The gear handle in its slot over the gear lights on the left side panel.
g = objs["control_Action_Gear_.001"]
g.location = point(*GEAR_UV, PLATE + 0.002)
g.rotation_mode = "QUATERNION"
g.rotation_quaternion = rotation(*GEAR_UV)
# Flood lamps: the ones behind the pilot's head inside the walls, one under the hood's lip.
for o in old:
    if o.name.startswith("lamp") and abs(o.location.x) > wall_x(o.location.y) - 0.05:
        o.location.x = math.copysign(wall_x(o.location.y) - 0.05, o.location.x)
objs["lamp.002"].location = Vector((0.0, main_y(HOOD[0][1]) - LIP_OUT + 0.02, HOOD[0][1] - HOOD_T - 0.015))

bpy.data.orphans_purge(do_recursive=True)
bpy.context.view_layer.update()
print(f"display top {PCD_TOP}, bottom {MAIN.origin}; keypad fold {PED.origin}; "
      f"throttle {throttle.location} -> {throttle.location + Vector((0.0, THROTTLE_TRAVEL, 0.0))}; stick {STICK}; "
      f"seat bottom {bottom:.3f}; hood top {HOOD[0][1]} at y {main_y(HOOD[0][1]) - LIP_OUT:.3f}")
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
