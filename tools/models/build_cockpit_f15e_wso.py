# Builds the F-15E Strike Eagle's weapon systems officer's (rear) cockpit master
# (assets-src/blend/cockpit_f15e_wso.blend) from the panel layout, with parts of the F-117A's
# modern cockpit:
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_f15e_wso.py -- \
#       assets-src/blend/cockpit_f15e_wso_layout.json assets-src/blend/cockpit_f15e_wso.blend
# then tools/models/export.sh cockpit_f15e_wso. The layout JSON is written by
# `UPDATE_LAYOUT=1 cargo test layout_files` from `PanelLayout::f15e_wso`
# (src/cockpit3d/f15e_wso_layout.rs).
#
# After the DCS F-15E guide's pictures of the back seat (p86-121): the panel under its glare
# shield with the grab bar over it, the warning and caution lights in a strip under the shield,
# the four displays in a row (the green MPDs in the middle, the smaller colour MPCDs outboard
# and lower, in the same plane), the standby row under the MPDs (the
# master mode lights, the cabin pressure altitude, airspeed, attitude, altitude, fuel and the
# clock, the vertical velocity under the attitude indicator), the emergency gear and hook
# panel, the flap and gear lights under the left MPCD, the up-front control (UFC) under the
# right MPCD on a box of its own facing him; the centre pedestal with the emergency brake and
# the rudder pedal adjustment handles, the pedals; the side consoles: the right one with the
# right hand controller (the slewing one), the TEWS, countermeasures and lights panels, the
# left one with the two throttles on their quadrant, the left hand controller, the video
# recorder and the radio and pod panels, the circuit breaker panels on the walls over them;
# the canopy's heavy bolted arch between the seats (the exterior's F15E_FRAMES at s 5.75) and
# its sill rails, the pilot's seat ahead (seen from behind, with the ACES II's headbox) and the
# front cockpit round it as far as it shows from the back seat.
#
# Kept from the base, with their materials and control properties: the seat with the ejection
# handle (copied, without the control, for the pilot's seat ahead), the stick (the back seat's
# centre stick; it follows the pilot's: `follows`), the flood lamps. Built here: the throttles
# (two levers swinging together about a pivot sunk in the console: the `throttle_full` and
# `throttle_pivot` anchors; they follow the aircraft's lever), everything else.
#
# The geometry is laid out in the exterior's frame (tools/models/aircraft.py `f15(strike=True)`:
# x right of the centre line, s aft of the nose's tip, z up, metres) and built round the back
# seat's eye (`AircraftSpec::gunner_seat` in src/aircraft.rs: f15e_point(0, 6.30, 1.52)).
# The layout's planes (src/cockpit3d/f15e_wso_layout.rs): the main panel's flat middle (|u| <=
# WING_U), its sides (in the same plane, their tops lower under the shield's ears), the UFC's plate (u >= UFC_U) and the consoles' tops (|u| >=
# CONSOLE_U).
#
# Blender frame: eye at the origin, x right, y forward, z up, metres. A control's face points
# along its local -Y (towards him), local Z is up the panel.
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
root = bpy.data.objects["cockpit"]

F117_SCALE = 1.4706
# The eyes (x, s, z): the back seat's (src/aircraft.rs `gunner_seat`), the pilot's (`eye`).
EYE = (0.0, 6.30, 1.52)
PILOT_EYE = (0.0, 5.05, 1.45)


def C(x, s, z):
    """A point of the cabin (x right of the centre line, s aft of the nose's tip, z up) in the
    eye's frame."""
    return Vector((x - EYE[0], EYE[1] - s, z - EYE[2]))


# The glass (aircraft.py F15E_CANOPY: s, sill z, half width at the sill, top z) and its section
# (FA18E_GLASS: share of the height, share of the half width), the frames across it
# (F15E_FRAMES: s of the frame's front edge, width aft).
CANOPY = [(3.10, 1.04, 0.12, 1.07), (3.45, 0.99, 0.36, 1.27), (3.80, 1.00, 0.43, 1.45), (4.15, 1.03, 0.46, 1.64),
          (4.70, 1.07, 0.47, 1.83), (5.26, 1.11, 0.47, 1.90), (5.75, 1.157, 0.47, 1.92), (6.30, 1.20, 0.46, 1.90),
          (6.80, 1.25, 0.44, 1.82), (7.20, 1.27, 0.416, 1.68), (7.47, 1.28, 0.40, 1.52)]
GLASS = [(0.0, 1.0), (0.25, 0.99), (0.45, 0.95), (0.62, 0.86), (0.76, 0.74), (0.87, 0.58), (0.95, 0.35), (1.0, 0.0)]
BOW = (4.15, 0.06)
ARCH = (5.75, 0.05)
AFT_FRAME = (7.41, 0.06)


def canopy(s):
    """(sill z, half width at the sill, top z) of the glass at s."""
    for a, b in zip(CANOPY, CANOPY[1:]):
        if s <= b[0]:
            t = min(max((s - a[0]) / (b[0] - a[0]), 0.0), 1.0)
            return tuple(p + (q - p) * t for p, q in zip(a[1:], b[1:]))
    return CANOPY[-1][1:]


def glass_ring(s, inset=0.0):
    """The glass's section at s, the right half from the sill up to the top (x, z), `inset` m
    inside it."""
    sill, hw, top = canopy(s)
    pts = [(hw * w, sill + (top - sill) * t) for t, w in GLASS]
    out = []
    for i, (x, z) in enumerate(pts):
        a = pts[max(i - 1, 0)]
        b = pts[min(i + 1, len(pts) - 1)]
        d = Vector((b[0] - a[0], b[1] - a[1])).normalized()
        n = Vector((d.y, -d.x))  # outward (right of the way up)
        out.append((x - n.x * inset, z - n.y * inset))
    out[-1] = (0.0, out[-1][1])
    return out


def glass_half(s, z):
    """The glass's half width at height z at s (its sill's below the sill)."""
    pts = glass_ring(s)
    if z <= pts[0][1]:
        return pts[0][0]
    for (x0, z0), (x1, z1) in zip(pts, pts[1:]):
        if z0 <= z <= z1:
            return x0 + (x1 - x0) * (z - z0) / (z1 - z0)
    return 0.0


# --- the planes of the layout
RIGHT = Vector((1.0, 0.0, 0.0))
UPWARD = Vector((0.0, 0.0, 1.0))


class Plane:
    """A flat part of the cockpit the layout is laid on: layout (u0, v0) at `origin`, u along
    `right`, v down `up`; its normal (towards him) right x up."""

    def __init__(self, origin, right, up, u0=0.0, v0=0.0):
        self.origin, self.u0, self.v0 = origin, u0, v0
        self.right, self.up = right.normalized(), up.normalized()
        self.normal = self.right.cross(self.up)
        self.rot = Matrix((self.right, -self.normal, self.up)).transposed().to_quaternion()

    def point(self, u, v, offset=0.0):
        return self.origin + self.right * ((u - self.u0) / 1000) - self.up * ((v - self.v0) / 1000) + self.normal * offset


def tilted(origin, tilt_deg):
    t = math.radians(tilt_deg)
    return Plane(origin, RIGHT, Vector((0.0, math.sin(t), math.cos(t))))


# The main panel: the layout's origin (between the MPDs' middles) at s 5.64, z 1.215, the top
# leaning away TILT degrees; its sides outboard of WING_U (src/cockpit3d/f15e_wso_layout.rs
# `WING`), the MPCDs' places, in the same plane: WING_ANGLE 0 (the MPCDs stand flush with the
# MPDs, not turned in; WING_ANGLE would turn them towards him about the panel's upright lines
# there).
PANEL_S, PANEL_Z = 5.64, 1.215
TILT = 15.0
MAIN = tilted(C(0.0, PANEL_S, PANEL_Z), TILT)
WING_U = 196.0
WING_ANGLE = 0.0


def wing(side):
    a = math.radians(WING_ANGLE)
    right = MAIN.right * math.cos(a) - MAIN.normal * side * math.sin(a)
    return Plane(MAIN.point(side * WING_U, 0.0), right, MAIN.up, side * WING_U, 0.0)


WINGS = {-1: wing(-1), 1: wing(1)}
# The UFC's plate (layout u >= UFC_U, its middle UFC_MID) on its box standing out of the right
# side under the right MPCD, its face turned towards him (half way from the panel's facing).
UFC_U = 560.0
UFC_MID = (690.0, 96.0)
UFC_AT = (322.0, 190.0)
UFC_OUT = 0.050
_base = WINGS[1].point(*UFC_AT, UFC_OUT)
_n = (WINGS[1].normal + (-_base).normalized()).normalized()
_r = UPWARD.cross(_n).normalized()
UFCP = Plane(_base, _r, _n.cross(_r), *UFC_MID)
# The consoles: inner and outer x, s from and to, their tops; the layout's console regions
# (|u| >= CONSOLE_U) from their inner front corners, v aft.
CONSOLE_U = 1000.0
CONSOLE = (0.24, 0.44, 5.80, 6.85, 0.93)
CONS = {side: Plane(C(side * CONSOLE[0], CONSOLE[2], CONSOLE[4]), RIGHT, Vector((0.0, 1.0, 0.0)), side * CONSOLE_U, 0.0) for side in (-1, 1)}


def plane_of(u, v):
    if abs(u) >= CONSOLE_U:
        return CONS[1 if u > 0 else -1]
    if u >= UFC_U:
        return UFCP
    if abs(u) > WING_U:
        return WINGS[1 if u > 0 else -1]
    return MAIN


def centre(r):
    x, y, w, h = r
    return x + w / 2.0, y + h / 2.0


def point(u, v, offset=0.0):
    return plane_of(u, v).point(u, v, offset)


def rot_at(u, v):
    return plane_of(u, v).rot


def rect_point(r, offset=0.0):
    return point(*centre(r), offset)


def rect_rot(r):
    return rot_at(*centre(r))


# Floor, the tub (walls WALL_IN inside the sills) from the front cockpit's windscreen back to
# the bulkhead behind the back seat.
FLOOR = 0.50
FRONT_S = 4.05
REAR_S = 6.95
WALL_IN = 0.03
# The seats' cushions' tops under the eyes; the ACES II's headbox over the back (half width,
# its front and back off the eye, its top off the eye).
SEAT_TOP = -0.80
HEADBOX = (0.15, -0.17, -0.33, 0.22)
# The back seat's centre stick: the pivot on the floor, the kept grip raised on a shaft.
STICK_S = 5.97
STICK_RAISE = 0.29
# The throttles on the left console: where the hand holds their grips at idle, their travel
# forward (the chord of their arc), the pivot THROTTLE_PIVOT under the console's top.
THROTTLE = (-0.385, 6.08, CONSOLE[4] + 0.075)
THROTTLE_TRAVEL = 0.17
THROTTLE_PIVOT = 0.20
LEVER_X = 0.020
# The hand controllers (x, s of their bases).
RHC = (0.305, 5.93)
LHC = (-0.300, 6.00)
# The pilot's front cockpit as far as it shows: the glare shield's front and back (s) and its top
# (z) over the pilot's panel, his consoles' top.
SHIELD = (4.18, 4.52, 1.27)
PILOT_CONSOLE_TOP = 0.86
ROUND = 16
KNOB = 8
PLATE = 0.004
BEZEL = 0.008

# --- keep, drop
KEEP = ("seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_", "stick", "throttle", "lamp")
SEAT = ("seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_")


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


for n, like in (("screen_fourth", "screen_right"), ("trackcam_fourth", "trackcam")):
    material(n, like)
coloured("red", "yellow", (0.55, 0.04, 0.03))
coloured("white", "yellow", (0.80, 0.80, 0.76))
# The F-15E's light blue-grey panels and walls, the black instrument plates.
coloured("panel_f15", "panel_grey", (0.30, 0.33, 0.36), 0.8)
coloured("seat_back", "yellow", (0.018, 0.019, 0.016), 0.75)
coloured("olive", "yellow", (0.09, 0.10, 0.06), 0.8)
coloured("brown", "yellow", (0.12, 0.06, 0.03), 0.7)
# The arch's and the sills' dark metal.
coloured("arch", "yellow", (0.022, 0.022, 0.021), 0.55)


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


def loft(name, mat, sections, smooth=False, caps=True):
    """A solid through equal-length outlines (lists of points), capped at both ends."""
    bm = bmesh.new()
    rings = [[bm.verts.new(p) for p in sec] for sec in sections]
    n = len(rings[0])
    for a, b in zip(rings, rings[1:]):
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((a[i], a[j], b[j], b[i]))
    if caps:
        bm.faces.new(rings[0][::-1])
        bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return mesh_object(name, finish(name, bm, mat, smooth), (0, 0, 0))


def prism(name, mat, outline, depth_vec):
    """A convex outline (points) extruded by depth_vec."""
    return loft(name, mat, [outline, [p + depth_vec for p in outline]])


def rod(name, a, b, radius, mat, parent=root, n=KNOB):
    """A cylinder from a to b (parent frame)."""
    a, b = Vector(a), Vector(b)
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=n, radius1=radius, radius2=radius, depth=(b - a).length)
    me = finish(name, bm, mat)
    rot = Vector((0, 0, 1)).rotation_difference((b - a).normalized()).to_matrix().to_4x4()
    me.transform(Matrix.Translation((a + b) / 2) @ rot)
    return mesh_object(name, me, (0, 0, 0), parent=parent)


def tube(name, pts, radius, mat, n=8):
    """Rods along a polyline with a ball-less joint at each corner."""
    for a, b in zip(pts, pts[1:]):
        rod(name, a, b, radius, mat, n=n)
    for p in pts[1:-1]:
        mesh_object(name, cylinder_mesh(name, radius * 1.02, radius * 2, mat, axis="Z", centre=(0, 0, -radius), n=n), p)


# --- panel helpers (the layout's planes)
def panel_box(name, mat, r, raise_m, margin=0.0, base=0.0):
    """A plate from `base` to `base + raise_m` off its plane over the rectangle r (mm) grown by
    `margin` mm."""
    x, y, w, h = r
    c = rect_point(r, base + raise_m / 2)
    return box(name, mat, c, ((w + 2 * margin) / 1000, abs(raise_m), (h + 2 * margin) / 1000), rect_rot(r))


def frame(mat, outer, inner, d0, d1):
    """A rectangular frame (layout mm, outer and inner rectangles) from d0 to d1 m off its plane."""
    ox, oy, ow, oh = outer
    ix, iy, iw, ih = inner
    for r in ((ox, oy, ow, iy - oy), (ox, iy + ih, ow, oy + oh - iy - ih), (ox, iy, ix - ox, ih), (ix + iw, iy, ox + ow - ix - iw, ih)):
        panel_box(mat, mat, r, d1 - d0, 0.0, d0)


def knob(u, v, r=0.006, h=0.012, mat="metal", offset=0.0):
    """A round knob standing out of its plane at layout (u, v) (dressing)."""
    mesh_object(mat, cylinder_mesh(mat, r, h, mat, n=KNOB), point(u, v, offset), rot_at(u, v))


def toggle(u, v, offset=0.0, up=True):
    """A toggle switch (dressing): a round base and a lever leaning up or down its plane from
    the base's centre."""
    mesh_object("dark", cylinder_mesh("dark", 0.005, 0.004, "dark", n=KNOB), point(u, v, offset), rot_at(u, v))
    lean = Matrix.Rotation(math.radians(-35.0 if up else 35.0), 3, "X")
    me = box_mesh("metal", (0.0035, 0.016, 0.0035), "metal", lean @ Vector((0.0, -0.008, 0.0)), lean.to_quaternion())
    mesh_object("metal", me, point(u, v, offset + 0.002), rot_at(u, v))


def bezel(r, offset, height=0.007, lip=0.003):
    """A round black bezel standing out round the rectangle r's inscribed circle, the
    instrument's square black case behind it with a screw in each corner."""
    rot = rect_rot(r)
    mesh_object("black", cylinder_mesh("black", min(r[2], r[3]) / 2000 + lip, height, "black", n=ROUND), rect_point(r, offset), rot)
    flat = min(r[2], r[3]) / 2000 + lip + 0.002
    deep = offset + 0.004
    mesh_object("black", box_mesh("black", (2 * flat, deep, 2 * flat), "black", (0.0, -deep / 2, 0.0)), rect_point(r, 0.0), rot)
    for sx in (-1, 1):
        for sz in (-1, 1):
            p = Vector((sx * (flat - 0.0035), -deep, sz * (flat - 0.0035)))
            mesh_object("metal", cylinder_mesh("metal", 0.0016, 0.001, "metal", n=6), rect_point(r, 0.0) + rot @ p, rot)


def face(key, r, offset, round=False):
    """An atlas face over the rectangle r; round ones are discs in a bezel (the instruments)."""
    x, y, w, h = r
    if key in INSTRUMENTS:
        model = INSTRUMENTS[key]
        o = empty("instrument", rect_point(r, offset), rect_rot(r), props=instrument_ref.props(key, model))
        o.scale = instrument_ref.scale3(model, w, h, key)
        return
    if round:
        bezel(r, offset)
        me = disc_mesh("atlas", min(w, h) / 2000, "atlas")
        offset += 0.0075
    else:
        me = quad_mesh("atlas", w / 1000, h / 1000, "atlas")
    mesh_object("atlas", me, rect_point(r, offset), rect_rot(r), props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})


def highlight(c, hw, hh, height):
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.002
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -height, cz), parent=hl, props={"no_shadow": True})


def control(key, r, offset, effect, kind, round=False):
    """A push button, key or lit button: origin on the surface, its face `height` out; a cap
    body under the face (a round knob's: a cylinder) and a highlight frame."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    height, travel = (0.010, 0.003) if round else (0.006, 0.004)
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rect_rot(r), props={"control": effect, "kind": kind, "half": [hw, hh], "height": height, "travel": travel})
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    if round:
        rad = min(hw, hh)
        mesh_object("atlas", disc_mesh("atlas", rad, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
        mesh_object("dark", cylinder_mesh("dark", rad, height - 0.0004, "dark", n=ROUND), (0, 0, 0), parent=moving)
        mesh_object("black", cylinder_mesh("black", rad + 0.002, 0.003, "black", n=ROUND), (0, 0, 0), parent=c)
    else:
        mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
        mesh_object("dark", box_mesh("dark", (2 * hw, height - 0.0004, 2 * hh), "dark", (0, -(height - 0.0004) / 2, 0)), (0, 0, 0), parent=moving)
    highlight(c, hw, hh, height)


def screen(mat, r, offset, behind=None):
    """A display over the rectangle r: a quad (the picture behind it on `behind`)."""
    if instrument_ref.screen(face, mat, r, max(offset, PLATE + 0.0005)):
        return
    rot = rect_rot(r)
    x, y, w, h = r
    mesh_object(mat, quad_mesh(mat, w / 1000, h / 1000, mat), rect_point(r, offset), rot, props={"no_shadow": True})
    if behind:
        mesh_object(behind, quad_mesh(behind, w / 1000, h / 1000, behind), rect_point(r, offset - 0.003), rot, props={"no_shadow": True})


def plate_body(name, mat, plane, loop, depth, front=0.0):
    """A plate on a plane from an outline (layout mm, convex or not: fanned from its first
    point), from `front` off the plane back `depth` m."""
    bm = bmesh.new()
    f = [bm.verts.new(plane.point(u, v, front)) for u, v in loop]
    b = [bm.verts.new(plane.point(u, v, front - depth)) for u, v in loop]
    bm.faces.new(f)
    bm.faces.new(b[::-1])
    for i in range(len(loop)):
        j = (i + 1) % len(loop)
        bm.faces.new((f[i], b[i], b[j], f[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return mesh_object(name, finish(name, bm, mat), (0, 0, 0))


scr = layout["screens"]
faces = {f["key"]: f["rect"] for f in layout["faces"]}

# --- the main panel: its flat middle down to the leg wells, the centre stack on down between
# the knees; the sides round the MPCDs (their tops under the shield's ears lower)
TOP_V = -138.0
SIDE_TOP_V = -82.0
BOTTOM_V = 196.0
STACK = 66.0
STACK_V = 300.0
SIDE_OUT = 402.0
SIDE_BOTTOM_V = 246.0
PANEL_DEPTH = 0.16
plate_body("panel_f15", "panel_f15", MAIN, [(-WING_U, TOP_V), (WING_U, TOP_V), (WING_U, BOTTOM_V), (STACK, BOTTOM_V), (STACK, STACK_V), (-STACK, STACK_V), (-STACK, BOTTOM_V), (-WING_U, BOTTOM_V)], PANEL_DEPTH)
for side in (-1, 1):
    W = WINGS[side]
    loop = [(side * WING_U, TOP_V), (side * (WING_U + 40.0), SIDE_TOP_V), (side * SIDE_OUT, SIDE_TOP_V), (side * SIDE_OUT, SIDE_BOTTOM_V), (side * WING_U, SIDE_BOTTOM_V)]
    if side < 0:
        loop = loop[::-1]
    plate_body("panel_f15", "panel_f15", W, loop, PANEL_DEPTH)
# Under the flat middle's foot back to the panel's body (the leg wells' roofs), the centre
# stack's sides.
low_l, low_r = MAIN.point(-WING_U, BOTTOM_V), MAIN.point(WING_U, BOTTOM_V)
foot = MAIN.point(0.0, STACK_V)

# --- the glare shield over the panel: its lip LIP m out from the panel's top edge, its top
# back to the pilot's seat; down the sides as ears over the MPCDs; the grab bar along its
# back edge, bending down into its corners
LIP = 0.036
SHIELD_BACK_S = 5.40
THICK = 0.028
edge_uv = [(-SIDE_OUT, SIDE_TOP_V), (-(WING_U + 40.0), SIDE_TOP_V), (-WING_U, TOP_V), (WING_U, TOP_V), (WING_U + 40.0, SIDE_TOP_V), (SIDE_OUT, SIDE_TOP_V)]
front = []
for u, v in edge_uv:
    pl = plane_of(u, v)
    front.append(pl.point(u, v - 4.0, LIP) + UPWARD * 0.004)
back = [Vector((p.x * 1.02, C(0, SHIELD_BACK_S, 0).y, p.z - 0.02)) for p in front]
bm = bmesh.new()
tf = [bm.verts.new(p) for p in front]
tb = [bm.verts.new(p) for p in back]
bf = [bm.verts.new(p - UPWARD * THICK) for p in front]
bb = [bm.verts.new(p - UPWARD * THICK) for p in back]
for i in range(len(front) - 1):
    j = i + 1
    bm.faces.new((tf[i], tf[j], tb[j], tb[i]))
    bm.faces.new((bf[j], bf[i], bb[i], bb[j]))
    bm.faces.new((bf[i], bf[j], tf[j], tf[i]))
for i in (0, len(front) - 1):
    bm.faces.new((tf[i], tb[i], bb[i], bf[i]))
bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
mesh_object("black", finish("black", bm, "black"), (0, 0, 0))
# The ears: the shield's sides down the MPCDs' outer edges to their middles, standing out as far.
for side in (-1, 1):
    W = WINGS[side]
    top = W.point(side * SIDE_OUT, SIDE_TOP_V - 4.0)
    low = W.point(side * SIDE_OUT, 60.0)
    inner = [top, top + W.normal * LIP + UPWARD * 0.004, low + W.normal * 0.016, low]
    prism("black", "black", inner, -W.right * side * 0.016)
# The grab bar: along the shield's back edge over the middle, down to its outer corners.
bar_z = max(p.z for p in front) + 0.035
bar_y = min(p.y for p in front) - 0.004
corner_l, corner_r = front[0], front[-1]
pts = [corner_l + Vector((0.01, 0.0, 0.006)), Vector((-0.33, bar_y, bar_z - 0.005)), Vector((-0.27, bar_y, bar_z)),
       Vector((0.27, bar_y, bar_z)), Vector((0.33, bar_y, bar_z - 0.005)), corner_r + Vector((-0.01, 0.0, 0.006))]
tube("metal", pts, 0.011, "metal")
for x in (-0.27, 0.0, 0.27):
    rod("metal", (x, bar_y, bar_z), (x, bar_y + 0.012, MAIN.point(x * 1000, TOP_V).z + 0.006), 0.006, "metal", n=6)

# --- the panel's plates, the displays' bezels, the faces
# The light strip's black plate under the shield, the standby row's and the lower groups'.
for mat, r in (
    ("black", (-178.0, -126.0, 354.0, 24.0)),  # warning, caution and advisory lights
    ("black", (-193.0, 127.0, 24.0, 48.0)),  # master mode lights
    ("black", (-388.0, 108.0, 92.0, 24.0)),  # emergency gear and hook panel
    ("black", (-322.0, 137.0, 30.0, 27.0)),  # flap lights
    ("black", (-260.0, 188.0, 42.0, 36.0)),  # gear lights
    ("black", (-70.0, 239.0, 42.0, 26.0)),  # emergency brake and steering
    ("black", (28.0, 239.0, 42.0, 17.0)),  # rudder pedal adjustment
):
    panel_box(mat, mat, r, PLATE)
# The strip's dividers between its lights.
for k in range(1, 14):
    panel_box("dark", "dark", (-175.0 + 25.0 * k - 1.25, -125.0, 1.0, 22.0), 0.0015, 0.0, PLATE)

# The displays: a bezel round each screen standing out of the panel (BEZEL), the screen in its
# black recess (in front of the panel's plate, the bezel's face 4.5 mm further out); twenty buttons round it with ridges between them, the rockers at the corners
# (BRT and CONT under it, the ON/OFF top right; the BIT button top left).
for key, behind in (("left", "trackcam_left"), ("right", "trackcam"), ("third", "trackcam_third"), ("fourth", "trackcam_fourth")):
    x, y, w, h = scr[key]
    outer = (x - 21.0, y - 21.0, w + 42.0, h + 47.0)
    hole = (x - 3.0, y - 3.0, w + 6.0, h + 6.0)
    frame("dark", outer, hole, -0.006, BEZEL - 0.002)
    frame("black", (outer[0] + 1.5, outer[1] + 1.5, outer[2] - 3.0, outer[3] - 3.0), hole, BEZEL - 0.002, BEZEL)
    frame("black", hole, (x - 0.5, y - 0.5, w + 1.0, h + 1.0), 0.0, BEZEL - 0.001)
    panel_box("black", "black", (x - 3.0, y - 3.0, w + 6.0, h + 6.0), 0.0004)
    for k in range(1, 5):
        for by in (y - 16.5, y + h + 6.5):
            panel_box("black", "black", (x + w * k / 5 - 1.0, by - 4.0, 2.0, 8.0), 0.003, 0.0, BEZEL)
        for bx in (x - 9.0, x + w + 9.0):
            panel_box("black", "black", (bx - 4.0, y + h * k / 5 - 1.0, 8.0, 2.0), 0.003, 0.0, BEZEL)
    for bx, by in ((x - 9.0, y + h + 16.0), (x + w + 9.0, y + h + 16.0), (x + w + 9.0, y - 13.0)):
        panel_box("dark", "dark", (bx - 4.5, by - 6.5, 9.0, 13.0), 0.003, 0.0, BEZEL)
        panel_box("black", "black", (bx - 1.5, by - 5.0, 3.0, 10.0), 0.003, 0.0, BEZEL + 0.003)
    panel_box("dark", "dark", (x - 13.0, y - 17.0, 9.0, 8.0), 0.004, 0.0, BEZEL)
    # The bezel's screws at its corners.
    for sx, sy in ((outer[0] + 4.0, outer[1] + 4.0), (outer[0] + outer[2] - 4.0, outer[1] + 4.0),
                   (outer[0] + 4.0, outer[1] + outer[3] - 4.0), (outer[0] + outer[2] - 4.0, outer[1] + outer[3] - 4.0)):
        knob(sx, sy, 0.0022, 0.002, "metal", BEZEL)
    screen("screen_" + key, scr[key], 0.004, behind)

# Faces and controls.
for f in layout["faces"]:
    key, r, ctl, kind = f["key"], f["rect"], f["control"], f["kind"]
    if ctl is None:
        face(key, r, PLATE + 0.0005, f["round"])
    elif kind == "osb":
        control(key, r, BEZEL, ctl, "osb")
    else:
        control(key, r, PLATE, ctl, kind, round=f["round"])

# Dressing round the faces: the altimeter's and the clock's knobs, the attitude indicator's
# cage knob; the hook switch, the emergency gear handle; the emergency brake handle (a yellow
# and black striped T), the rudder pedal adjustment's PULL knob; the checklist card.
screen("adi", scr["adi"], PLATE)
knob(28.0, 178.0, 0.0055, 0.010, "dark", PLATE)
toggle(-352.0, 120.0, PLATE, up=True)
coloured("stripes", "yellow", (0.65, 0.45, 0.03), 0.6)
p, rq = point(-350.0, 160.0, PLATE), rot_at(-350.0, 160.0)
mesh_object("dark", cylinder_mesh("dark", 0.008, 0.010, "dark", n=KNOB), p, rq)
mesh_object("stripes", box_mesh("stripes", (0.016, 0.030, 0.040), "stripes", (0.0, -0.022, -0.012)), p, rq)
for dz in (-0.024, -0.010, 0.004):
    mesh_object("black", box_mesh("black", (0.0165, 0.006, 0.026), "black", (0.0, -0.022, dz), Euler((0.0, 0.6, 0.0)).to_quaternion()), p, rq)
pb = point(-49.0, 284.0, PLATE)
mesh_object("dark", cylinder_mesh("dark", 0.006, 0.020, "dark", n=KNOB), pb, rot_at(-49.0, 284.0))
mesh_object("stripes", box_mesh("stripes", (0.060, 0.012, 0.016), "stripes", (0.0, -0.024, 0.0)), pb, rot_at(-49.0, 284.0))
mesh_object("metal", cylinder_mesh("metal", 0.011, 0.014, "metal", n=ROUND), point(49.0, 272.0, PLATE), rot_at(49.0, 272.0))
panel_box("white", "white", (-243.0, 132.0, 32.0, 42.0), 0.0006)

# --- the UFC: its plate on its box, the display's black frame, the radio channel and
# brightness knobs, the command selector valve's handle right of it on the side
ux, uy, uw, uh = scr["ded"]
UFC_BOX = (ux - 40.0, uy - 16.0, uw + 80.0, uh + 16.0 + 10.0 + 64.0 + 26.0)
plate_body("black", "black", UFCP, [(UFC_BOX[0], UFC_BOX[1]), (UFC_BOX[0] + UFC_BOX[2], UFC_BOX[1]),
           (UFC_BOX[0] + UFC_BOX[2], UFC_BOX[1] + UFC_BOX[3]), (UFC_BOX[0], UFC_BOX[1] + UFC_BOX[3])], UFC_OUT + 0.03)
screen("ded", scr["ded"], PLATE + 0.0005)
frame("dark", (ux - 4.0, uy - 4.0, uw + 8.0, uh + 8.0), (ux, uy, uw, uh), 0.0, PLATE + 0.005)
for kx in (ux - 22.0, ux + uw + 22.0):
    mesh_object("metal", cylinder_mesh("metal", 0.0075, 0.010, "metal", n=ROUND), point(kx, uy + uh - 4.0, PLATE), UFCP.rot)
    mesh_object("dark", cylinder_mesh("dark", 0.0045, 0.013, "dark", n=KNOB), point(kx, uy + uh - 4.0, PLATE), UFCP.rot)
knob(ux - 21.0, uy + uh + 62.0, 0.007, 0.012, "dark", PLATE)
knob(ux - 21.0, uy + uh + 62.0, 0.003, 0.016, "metal", PLATE)
# Screws round the plate.
for sx in (UFC_BOX[0] + 5.0, UFC_BOX[0] + UFC_BOX[2] - 5.0):
    for sy in (UFC_BOX[1] + 5.0, UFC_BOX[1] + UFC_BOX[3] - 5.0, UFC_BOX[1] + UFC_BOX[3] / 2):
        knob(sx, sy, 0.002, 0.002, "metal", PLATE)
# The command selector valve: an orange-striped plate with its lever, right of the UFC.
csv = WINGS[1].point(382.0, 150.0, 0.004)
box("black", "black", csv, (0.034, 0.008, 0.06), WINGS[1].rot)
mesh_object("stripes", box_mesh("stripes", (0.010, 0.012, 0.048), "stripes", (0.0, -0.010, 0.0)), csv, WINGS[1].rot)

# --- the canopy's arch between the seats, from inside: its band round the glass from sill to
# sill (the exterior's F15E_FRAMES s 5.75 .. 5.80), on down the walls to the consoles, a row of
# bolts round its face; the rear frame behind the seat
ARCH_BAND = 0.036
ARCH_DEEP = 0.060
ARCH_FOOT = 0.98


def arch_outline(s, inset, n_extra=4):
    """The arch's edge at s: up the left wall from its foot, over the glass `inset` m inside
    it, down the right wall (x, z)."""
    ring = glass_ring(s, inset)
    # More points along the curve (Catmull-Rom through the section's points, mirrored over the
    # top so it crosses the centre line square).
    pts = [Vector(p) for p in ring]
    ext = [pts[0] * 2 - pts[1]] + pts + [Vector((-pts[-2].x, pts[-2].y))]
    fine = []
    for i in range(len(pts) - 1):
        p0, p1, p2, p3 = ext[i], ext[i + 1], ext[i + 2], ext[i + 3]
        for k in range(n_extra):
            t = k / n_extra
            q = 0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3)
            fine.append((q.x, q.y))
    fine.append(ring[-1])
    sill = ring[0]
    # Below the sill the wall bows in a little to the console.
    legs = [(sill[0] - 0.02, ARCH_FOOT), (sill[0] - 0.006, (ARCH_FOOT + sill[1]) / 2)]
    right = legs + fine
    left = [(-x, z) for x, z in right[:-1]]
    return left + right[::-1]


def arch(s0, width, band, deep, mat="arch", bolts=0):
    outer = arch_outline(s0 + width / 2, 0.004)
    inner = arch_outline(s0 + width / 2, 0.004 + band)
    bm = bmesh.new()
    rows = []
    for s in (s0 + width / 2 - deep / 2, s0 + width / 2 + deep / 2):
        rows.append([(bm.verts.new(C(o[0], s, o[1])), bm.verts.new(C(i[0], s, i[1]))) for o, i in zip(outer, inner)])
    a_, b_ = rows
    for k in range(len(outer) - 1):
        j = k + 1
        bm.faces.new((a_[k][0], a_[j][0], a_[j][1], a_[k][1]))
        bm.faces.new((b_[k][1], b_[j][1], b_[j][0], b_[k][0]))
        bm.faces.new((a_[k][1], a_[j][1], b_[j][1], b_[k][1]))
        bm.faces.new((b_[k][0], b_[j][0], a_[j][0], a_[k][0]))
    for k in (0, len(outer) - 1):
        bm.faces.new((a_[k][0], a_[k][1], b_[k][1], b_[k][0]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    mesh_object(mat, finish(mat, bm, mat), (0, 0, 0))
    if bolts:
        # Evenly along the band's middle line.
        mid = [((o[0] + i[0]) / 2, (o[1] + i[1]) / 2) for o, i in zip(outer, inner)]
        lens = [0.0]
        for a, b in zip(mid, mid[1:]):
            lens.append(lens[-1] + math.hypot(b[0] - a[0], b[1] - a[1]))
        face_s = s0 + width / 2 + deep / 2 + 0.002
        for k in range(1, bolts):
            d = lens[-1] * k / bolts
            for a, b, la, lb in zip(mid, mid[1:], lens, lens[1:]):
                if la <= d <= lb:
                    t = (d - la) / (lb - la)
                    x, z = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
                    mesh_object("metal", cylinder_mesh("metal", 0.0055, 0.004, "metal", n=6), C(x, face_s, z))
                    break


arch(ARCH[0], ARCH[1], ARCH_BAND, ARCH_DEEP, bolts=56)
arch(AFT_FRAME[0], AFT_FRAME[1], 0.03, 0.05)
arch(BOW[0], BOW[1], 0.04, 0.06)

# --- the tub: the floor; the walls up to the glass's sill with the sill rails (the canopy's
# side frames, black, with the canopy handle and the chart light on the right one); the bulkhead
# behind the back seat; the deck between the front cockpit's back and the panel
cbox("dark", (-0.46, 0.46), (FRONT_S, REAR_S + 0.05), (FLOOR - 0.02, FLOOR))
STATIONS = [FRONT_S, 4.15, 4.40, 4.70, 5.00, 5.26, 5.50, 5.75, 6.00, 6.30, 6.55, 6.80, REAR_S]
for side in (-1, 1):
    wall, rail = [], []
    for s in STATIONS:
        sill, hw, _ = canopy(s)
        xi = hw - WALL_IN
        wall.append([C(side * a, s, b) for a, b in ((xi, FLOOR - 0.02), (xi, sill + 0.004), (xi + 0.03, sill + 0.004), (xi + 0.03, FLOOR - 0.02))])
        rail.append([C(side * a, s, b) for a, b in ((xi - 0.035, sill - 0.05), (xi - 0.035, sill + 0.03), (xi + 0.01, sill + 0.03), (xi + 0.01, sill - 0.05))])
    loft("panel_f15", "panel_f15", wall)
    loft("arch", "arch", rail)
    # A white strip along the rail's top edge (the canopy seal).
    for a, b in zip(STATIONS, STATIONS[1:]):
        sa, ha, _ = canopy(a)
        sb, hb, _ = canopy(b)
        rod("panel_grey", C(side * (ha - WALL_IN - 0.012), a, sa + 0.032), C(side * (hb - WALL_IN - 0.012), b, sb + 0.032), 0.006, "panel_grey", n=6)
# The canopy handle on the right rail ahead of the back seat, the chart light over it, the
# hand hold on the left rail; air vents on the rails' faces by the panel.
s_h = 5.92
sh, hh_, _ = canopy(s_h)
rod("metal", C(hh_ - 0.07, s_h, sh + 0.0), C(hh_ - 0.12, s_h - 0.10, sh + 0.01), 0.008, "metal")
mesh_object("metal", cylinder_mesh("metal", 0.012, 0.03, "metal", axis="Z", n=KNOB), C(hh_ - 0.12, s_h - 0.10, sh - 0.005))
rod("dark", C(hh_ - 0.06, 5.86, sh + 0.06), C(hh_ - 0.10, 5.90, sh + 0.10), 0.014, "dark")
for side, s in ((-1, 6.10), (1, 6.55)):
    sl, hl, _ = canopy(s)
    tube("metal", [C(side * (hl - 0.07), s - 0.12, sl + 0.02), C(side * (hl - 0.09), s - 0.10, sl + 0.06), C(side * (hl - 0.09), s + 0.10, sl + 0.06), C(side * (hl - 0.07), s + 0.12, sl + 0.02)], 0.009, "metal")
for side in (-1, 1):
    sl, hl, _ = canopy(5.82)
    p = C(side * (hl - 0.08), 5.82, sl - 0.01)
    box("black", "black", p, (0.06, 0.05, 0.05))
    for k in range(4):
        box("dark", "dark", p + Vector((0.0, -0.026, -0.016 + 0.011 * k)), (0.05, 0.003, 0.004))
# The bulkhead behind the back seat, up to the glass; the deck over it to the aft frame.
sr, hr, tr = canopy(REAR_S)
cbox("panel_f15", (-(hr - WALL_IN), hr - WALL_IN), (REAR_S, REAR_S + 0.03), (FLOOR, sr + 0.10))
cbox("dark", (-(hr - WALL_IN), hr - WALL_IN), (REAR_S, AFT_FRAME[0] + 0.12), (sr + 0.08, sr + 0.10))
# The deck from the front cockpit's back (behind the pilot's seat) to the panel, under the
# shield, and the panel's sides' backs down to the consoles.
for side in (-1, 1):
    a = WINGS[side].point(side * SIDE_OUT, SIDE_BOTTOM_V) + Vector((0, 0, 0))
    s_a = EYE[1] - a.y
    cbox("black", tuple(sorted((side * 0.405, side * 0.44))), (5.45, s_a + 0.01), (CONSOLE[4] - 0.02, canopy(5.6)[0]))

# --- under the panel: the leg wells either side of the centre stack, the pedestal from the stack
# down to the floor, the rudder pedals in the wells
low_s = EYE[1] - low_r.y
low_z = low_r.z + EYE[2]
foot_s, foot_z = EYE[1] - foot.y, foot.z + EYE[2]
cbox("dark", (-WING_U / 1000, WING_U / 1000), (5.50, low_s), (low_z - 0.012, low_z))
cbox("panel_f15", (-STACK / 1000, STACK / 1000), (5.50, foot_s - 0.003), (FLOOR, foot_z))
# Its grille under the brake handle.
cbox("black", (-0.042, 0.042), (foot_s - 0.003, foot_s), (0.70, 0.84))
for k in range(6):
    cbox("dark", (-0.038, 0.038), (foot_s, foot_s + 0.004), (0.71 + 0.022 * k, 0.72 + 0.022 * k))
for side in (-1, 1):
    # Under the side's foot back to the panel's body; the wells' outer sides (the
    # consoles' front ends' bulkheads) up to it.
    wb = WINGS[side].point(side * 240.0, SIDE_BOTTOM_V)
    wb_s, wb_z = EYE[1] - wb.y, wb.z + EYE[2]
    cbox("dark", tuple(sorted((side * WING_U / 1000, side * 0.40))), (5.50, wb_s - 0.002), (wb_z - 0.012, wb_z))
    cbox("dark", tuple(sorted((side * 0.235, side * 0.245))), (5.50, CONSOLE[2] + 0.02), (FLOOR, wb_z - 0.012))
    # The pedals: a plate on an arm, the footrest under it with its microphone button.
    px = side * 0.15
    cbox("dark", (px - 0.045, px + 0.045), (5.62, 5.64), (FLOOR + 0.08, FLOOR + 0.20))
    cbox("metal", (px - 0.012, px + 0.012), (5.55, 5.63), (FLOOR + 0.15, FLOOR + 0.17))
    cbox("dark", (px - 0.06, px + 0.06), (5.66, 5.92), (FLOOR, FLOOR + 0.025))
    for k in range(3):
        cbox("black", (px - 0.04 + 0.04 * k - 0.006, px - 0.04 + 0.04 * k + 0.006), (5.70, 5.85), (FLOOR + 0.025, FLOOR + 0.03))

# --- the consoles: boxes either side of the seat from the floor to their tops, black plates on
# them with their fittings; the walls' circuit breaker panels over them
xin, xout, s0, s1, top_c = CONSOLE
CONSOLE_FACE = top_c + 0.004
for side in (-1, 1):
    cbox("panel_f15", tuple(sorted((side * xin, side * xout))), (s0, s1), (FLOOR, top_c))


def fitting(c, p):
    """A console fitting at p (on a panel's top): k / K small / large knob, t / T toggle leaning
    forward / back, g red guard, r red button, b a key, o a gauge, l a light."""
    if c in "kK":
        r, h = (0.0055, 0.010) if c == "k" else (0.008, 0.013)
        mesh_object("dark", cylinder_mesh("dark", r + 0.003, 0.002, "dark", axis="Z", n=KNOB), p)
        mesh_object("metal", cylinder_mesh("metal", r, h, "metal", axis="Z", n=KNOB), p + Vector((0.0, 0.0, 0.002)))
    elif c in "tT":
        mesh_object("dark", cylinder_mesh("dark", 0.005, 0.004, "dark", axis="Z", n=KNOB), p)
        lean = Euler((math.radians(-30.0 if c == "t" else 30.0), 0.0, 0.0)).to_quaternion()
        mesh_object("metal", box_mesh("metal", (0.0035, 0.0035, 0.015), "metal", lean @ Vector((0.0, 0.0, 0.0075)), lean), p + Vector((0.0, 0.0, 0.003)))
    elif c == "g":
        mesh_object("red", box_mesh("red", (0.014, 0.024, 0.012), "red", (0.0, 0.0, 0.006)), p)
    elif c == "r":
        mesh_object("red", cylinder_mesh("red", 0.005, 0.006, "red", axis="Z", n=KNOB), p)
    elif c == "b":
        mesh_object("dark", box_mesh("dark", (0.011, 0.009, 0.005), "dark", (0.0, 0.0, 0.0025)), p)
    elif c == "o":
        mesh_object("black", cylinder_mesh("black", 0.012, 0.006, "black", axis="Z", n=ROUND), p)
        mesh_object("panel_grey", cylinder_mesh("panel_grey", 0.009, 0.0005, "panel_grey", axis="Z", n=ROUND), p + Vector((0, 0, 0.006)))
    elif c == "l":
        mesh_object("olive", box_mesh("olive", (0.012, 0.010, 0.003), "olive", (0.0, 0.0, 0.0015)), p)


def console_panel(x0, x1, sa, sb, rows, h=0.005):
    """A black plate over x0..x1 (cabin), s from sa to sb on a console, its fittings in rows
    from the front."""
    cbox("black", (x0, x1), (sa, sb), (top_c, top_c + h))
    for i, row in enumerate(rows):
        s = sa + (sb - sa) * (i + 0.5) / len(rows)
        for j, ch in enumerate(row):
            fitting(ch, C(x0 + (x1 - x0) * (j + 0.5) / len(row), s, top_c + h))


# The right console (p91-97): the oxygen panel inboard ahead (the hand controller on it), the
# lights panel outboard of it; the TEWS panel (its ICS switch, fail lights: the layout's), the
# countermeasures dispenser panel with the flare jettison guard; the utility light, the
# oxygen and the anti-g hoses' connectors aft.
console_panel(0.245, 0.345, 5.81, 5.95, ["oT", "tg"])
console_panel(0.35, 0.435, 5.81, 6.10, ["kk", "kt", "kk", "tk"])
console_panel(0.245, 0.435, 5.95, 6.02, [""])
console_panel(0.245, 0.345, 6.02, 6.12, ["ttt", "tt"])
console_panel(0.35, 0.435, 6.10, 6.20, ["g", "k"])
console_panel(0.245, 0.435, 6.20, 6.48, ["", "", ""])
console_panel(0.245, 0.435, 6.48, 6.70, ["kk", "", "k"])
mesh_object("dark", cylinder_mesh("dark", 0.018, 0.09, "dark", axis="Z", n=KNOB), C(0.40, 6.32, top_c + 0.02), Euler((math.radians(90.0), 0.0, 0.0)))
for k in range(3):
    rod("olive", C(0.30 + 0.01 * k, 6.25 + 0.04 * k, top_c + 0.012), C(0.33 - 0.02 * k, 6.40 + 0.03 * k, top_c + 0.02), 0.009, "olive", n=6)
# The left console (p111-121): the throttle quadrant outboard ahead, the video recorder inboard
# ahead of the left hand controller, the nuclear consent guard and the playback switch beside
# it; the pod's, the radios' and the crypto panels aft; the seat adjustment switch.
console_panel(-0.345, -0.245, 5.81, 5.93, [""])
cbox("black", (-0.335, -0.255), (5.815, 5.92), (top_c + 0.005, top_c + 0.075))
cbox("dark", (-0.330, -0.260), (5.812, 5.817), (top_c + 0.020, top_c + 0.060))
cbox("olive", (-0.322, -0.290), (5.810, 5.813), (top_c + 0.040, top_c + 0.052))
console_panel(-0.345, -0.245, 5.93, 6.10, ["rg", "t"])
console_panel(-0.345, -0.245, 6.10, 6.30, ["tkt", "", "tt"])
console_panel(-0.435, -0.345, THROTTLE[1] + 0.06, 6.30, ["t", "kk"])
console_panel(-0.435, -0.245, 6.30, 6.56, ["tkk", "tkt", "kk", "ttk"])
console_panel(-0.435, -0.245, 6.56, 6.72, ["kt", "kk"])
# The circuit breaker panels on the walls over the consoles: black plates of rows of buttons.
for side, spans in ((1, ((5.95, 6.20), (6.22, 6.45), (6.47, 6.62))), (-1, ((6.10, 6.32), (6.34, 6.55), (6.57, 6.72)))):
    for sa, sb in spans:
        sl, hl, _ = canopy(sb)
        xw = side * (hl - WALL_IN - 0.002)
        za, zb = top_c + 0.10, sl - 0.06
        cbox("black", tuple(sorted((xw, xw - side * 0.006))), (sa, sb), (za, zb))
        for i in range(5):
            for j in range(int((sb - sa) / 0.032)):
                p = C(xw - side * 0.006, sa + 0.016 + 0.032 * j, za + 0.012 + (zb - za - 0.024) * i / 4)
                mesh_object("dark", cylinder_mesh("dark", 0.004, 0.010, "dark", axis="Z", n=6), p, Euler((0.0, math.radians(-90.0 * side), 0.0)))

# --- the hand controllers: a boot on the console, the column leaning forward, the head with
# its castle switch, coolie, the target designation control's round pad and the trigger under
# it (the right one slews the sensors; both are dressing: the game's slew is the keys')
coloured("grip_black", "panel_grey", (0.02, 0.02, 0.022), 0.6)


def hand_controller(x, s):
    base = C(x, s, top_c + 0.005)
    mesh_object("black", cylinder_mesh("black", 0.045, 0.012, "black", axis="Z", n=ROUND), base)
    mesh_object("rubber", cylinder_mesh("rubber", 0.030, 0.030, "rubber", axis="Z", n=ROUND), base + Vector((0, 0, 0.010)))
    top = base + Vector((0.0, 0.030, 0.090))
    rod("grip_black", base + Vector((0, 0, 0.03)), top, 0.017, "grip_black", n=10)
    head = top + Vector((0.0, 0.012, 0.01))
    lean = Euler((math.radians(-25.0), 0.0, 0.0))
    box("grip_black", "grip_black", head, (0.040, 0.085, 0.030), lean)
    d = lean.to_matrix()
    for off, r, mat in ((Vector((0.0, -0.015, 0.016)), 0.011, "dark"), (Vector((0.0, 0.020, 0.016)), 0.006, "metal"), (Vector((0.010, 0.032, 0.016)), 0.005, "white")):
        mesh_object(mat, cylinder_mesh(mat, r, 0.004, mat, axis="Z", n=10), head + d @ off, lean)
    box("red", "red", head + d @ Vector((0.0, 0.03, -0.02)), (0.010, 0.008, 0.012), lean)


hand_controller(*RHC)
hand_controller(*LHC)

# --- the seats: the back seat's (kept) under the eye, the pilot's a copy ahead under his eye
# (seen from behind: its back, the ACES II's headbox with its horns, the pitot tubes out either
# side, the drogue's canister); the yellow ejection handles either side of the seat's front
seat = [o for o in old if o.name.startswith(SEAT)]
bpy.context.view_layer.update()
cushion = min((o for o in seat if o.name.startswith("cushion_")), key=lambda o: o.location.z)
cushion_top = max((cushion.matrix_world @ v.co).z for v in cushion.data.vertices)
for o in seat:
    o.location.z += SEAT_TOP - cushion_top
bpy.context.view_layer.update()
bottom = min((o.matrix_world @ v.co).z for o in seat if o.type == "MESH" for v in o.data.vertices)
back_top = max((o.matrix_world @ v.co).z for o in seat if o.type == "MESH" for v in o.data.vertices)
back_y = min((o.matrix_world @ v.co).y for o in seat if o.type == "MESH" for v in o.data.vertices)
to_pilot = C(*PILOT_EYE) - C(*EYE)


def copy_of(o, loc):
    c = o.copy()
    bpy.context.scene.collection.objects.link(c)
    c.parent = root
    c.location = loc
    return c


for o in seat:
    if o.type == "MESH":
        copy_of(o, o.location + to_pilot)
coloured("curtain", "yellow", (0.62, 0.42, 0.02), 0.6)
for shift in (Vector((0.0, 0.0, 0.0)), to_pilot):
    floor_z = FLOOR - EYE[2]
    box("dark", "dark", Vector((shift.x, shift.y - 0.06, (bottom + shift.z + floor_z) / 2)), (0.34, 0.30, bottom + shift.z - floor_z))
    hw_, front_, back_, top_ = HEADBOX
    lo_ = back_top - 0.02
    # The seat's back shell from the pan up to the headbox, the headbox on it.
    box("dark", "dark", shift + Vector((0.0, back_y - 0.035, (bottom + lo_) / 2 + 0.05)), (0.46, 0.07, lo_ - bottom - 0.10))
    # The headbox: its narrow top (the headrest between the horns) on the wider back with the
    # parachute's container; a frame of rails round the back, a strap across it.
    neck = top_ - 0.13
    deep = front_ - back_
    mid_y = (front_ + back_) / 2
    box("dark", "dark", shift + Vector((0.0, mid_y, (neck + top_) / 2)), (2 * hw_ * 0.8, deep, top_ - neck))
    box("dark", "dark", shift + Vector((0.0, mid_y, (lo_ + neck) / 2)), (2 * hw_ + 0.08, deep, neck - lo_))
    for sx in (-1, 1):
        box("seat_back", "seat_back", shift + Vector((sx * (hw_ + 0.03), back_ - 0.008, (lo_ + neck) / 2)), (0.022, 0.016, neck - lo_))
        box("seat_back", "seat_back", shift + Vector((sx * (hw_ * 0.8 - 0.01), back_ - 0.006, (neck + top_) / 2)), (0.02, 0.012, top_ - neck))
    box("seat_back", "seat_back", shift + Vector((0.0, back_ - 0.008, neck)), (2 * hw_ + 0.08, 0.016, 0.022))
    box("olive", "olive", shift + Vector((0.0, back_ - 0.010, lo_ + 0.06)), (2 * hw_ + 0.09, 0.008, 0.035))
    box("cushion", "cushion", shift + Vector((0.0, front_ + 0.008, (neck + top_) / 2 - 0.01)), (2 * hw_ * 0.8 - 0.04, 0.016, top_ - neck - 0.03))
    # The horns at the headrest's top corners, the pitot tubes out of the back's sides.
    for sx in (-1, 1):
        box("seat_back", "seat_back", shift + Vector((sx * (hw_ * 0.8 - 0.012), mid_y, top_ + 0.025)), (0.024, deep, 0.05), Euler((0.0, sx * 0.25, 0.0)))
        rod("metal", shift + Vector((sx * (hw_ + 0.04), mid_y, neck - 0.03)), shift + Vector((sx * (hw_ + 0.17), mid_y + 0.02, neck)), 0.006, "metal", n=6)
    # The drogue's canister and the parachute's container on the back, the catapult's tube.
    for dz in (0.06, -0.06):
        mesh_object("black", cylinder_mesh("black", 0.04, 0.012, "black", n=ROUND), shift + Vector((0.0, back_ - 0.004, neck + dz)))
    rod("metal", shift + Vector((0.0, back_y - 0.075, bottom + 0.05)), shift + Vector((0.0, back_y - 0.075, lo_)), 0.03, "metal", n=10)
    # The ejection handles: yellow loops either side of the seat's front edge.
    for sx in (-1, 1):
        a = shift + Vector((sx * 0.17, 0.05, SEAT_TOP + 0.02))
        tube("curtain", [a, a + Vector((sx * 0.015, 0.03, 0.05)), a + Vector((sx * 0.015, 0.09, 0.05)), a + Vector((0.0, 0.12, 0.0))], 0.007, "curtain", n=6)
# The deck behind the pilot's seat forward of the back seat's panel, under its shield.
deck_s = PILOT_EYE[1] - (back_y - 0.075) + 0.04
cbox("dark", (-0.44, 0.44), (deck_s, SHIELD_BACK_S + 0.10), (FLOOR, MAIN.point(0, TOP_V).z + EYE[2] - 0.05))

# --- the centre stick: the pivot on the floor between his knees, the kept grip raised on a
# shaft, a boot at its foot; it follows the pilot's stick (`follows`)
stick = objs["stick"]
pivot = C(0.0, STICK_S, FLOOR + 0.01)
stick.location = pivot
for c in stick.children:
    c.location.z += STICK_RAISE
stick["grip"] = float(stick["grip"]) + STICK_RAISE
stick["follows"] = True
rod("metal", (0, 0, 0), (0, 0, STICK_RAISE + 0.02), 0.012, "metal", stick)
rod("rubber", pivot, pivot + Vector((0, 0, 0.08)), 0.045, "rubber")
cbox("panel_f15", (-0.07, 0.07), (STICK_S - 0.08, STICK_S + 0.08), (FLOOR, FLOOR + 0.012))

# --- the throttles: two levers swinging together about a pivot sunk in the left console, up
# through the slots of the quadrant's brown drums; a big grip on each (the left one's ahead and
# higher), the microphone and speed brake switches on the inboard one's face. Built upright (x
# outboard to inboard, y forward, z up the lever, the hand's place at the origin, metres), then
# leant aft to idle about the pivot.
throttle = objs["throttle"]
full = objs["throttle_full"]
for c in list(throttle.children):
    drop(c)
throttle.location = C(*THROTTLE)
full.location = throttle.location + Vector((0.0, THROTTLE_TRAVEL, 0.0))
up = THROTTLE[2] - top_c + THROTTLE_PIVOT
tpivot = Vector((0.0, THROTTLE_TRAVEL / 2, -up))
swing = math.atan2(THROTTLE_TRAVEL / 2, up)
arm = math.hypot(THROTTLE_TRAVEL / 2, up)
empty("throttle_pivot", throttle.location + tpivot, props={"anchor": "throttle_pivot"})
IDLE = Matrix.Translation(tpivot) @ Matrix.Rotation(swing, 4, "X") @ Matrix.Translation((0.0, 0.0, arm))


def part(name, me, m=Matrix.Identity(4)):
    me.transform(IDLE @ m)
    return mesh_object(name, me, (0, 0, 0), parent=throttle)


for k, sx in enumerate((-1, 1)):
    lx = sx * LEVER_X
    # The lever: a blade from the pivot up into the grip.
    me = box_mesh("metal", (0.008, 0.022, arm + 0.01), "metal", (lx, 0.0, -arm / 2 - 0.005))
    part("metal", me)
    # The grip: a rounded block lying along the hand, the left (outboard) one ahead and higher.
    gy, gz = (0.012, 0.012) if sx < 0 else (-0.006, 0.0)
    part("grip_black", box_mesh("grip_black", (0.034, 0.075, 0.046), "grip_black", (lx + sx * 0.004, gy, gz)))
    part("grip_black", box_mesh("grip_black", (0.030, 0.060, 0.012), "grip_black", (lx + sx * 0.004, gy - 0.004, gz + 0.028)))
    part("grip_black", box_mesh("grip_black", (0.030, 0.020, 0.040), "grip_black", (lx + sx * 0.004, gy + 0.040, gz - 0.006), Euler((0.4, 0.0, 0.0)).to_quaternion()))
# The inboard grip's switches on its inboard face: the microphone's, the speed brake's.
for dy, dz, r in ((0.015, 0.010, 0.007), (-0.015, -0.006, 0.006)):
    part("metal", cylinder_mesh("metal", r, 0.008, "metal", axis="Z", n=KNOB), Matrix.Translation((LEVER_X + 0.021, dy, dz)) @ Matrix.Rotation(math.radians(90.0), 4, "Y"))
# The quadrant: two brown drums either side of the slots, a black cover, the OFF/IDLE/MAX stops.
qs0, qs1 = THROTTLE[1] - THROTTLE_TRAVEL - 0.05, THROTTLE[1] + 0.06
qx = THROTTLE[0]
cbox("black", (qx - 0.055, qx + 0.055), (qs0, qs1), (top_c, top_c + 0.008))
for dx in (-0.040, 0.0, 0.040):
    me = cylinder_mesh("brown", 0.075, 0.016, "brown", axis="Z", n=24)
    mesh_object("brown", me, C(qx + dx - 0.008, (qs0 + qs1) / 2, top_c - 0.045), Euler((0.0, math.radians(90.0), 0.0)))
cbox("black", (qx - 0.056, qx - 0.046), (qs0, qs1), (top_c, top_c + 0.040))
cbox("black", (qx + 0.046, qx + 0.056), (qs0, qs1), (top_c, top_c + 0.040))
cbox("white", (qx - 0.057, qx - 0.0565), (qs1 - 0.06, qs1 - 0.03), (top_c + 0.02, top_c + 0.03))

# --- the front cockpit as far as it shows from the back seat: the pilot's consoles, his panel's
# top under the glare shield with the HUD's body and frame on it, the windscreen's foot
cbox("panel_f15", (-0.44, -0.25), (4.40, 5.35), (FLOOR, PILOT_CONSOLE_TOP))
cbox("panel_f15", (0.25, 0.44), (4.40, 5.35), (FLOOR, PILOT_CONSOLE_TOP))
for side in (-1, 1):
    cbox("black", tuple(sorted((side * 0.26, side * 0.43))), (4.45, 5.30), (PILOT_CONSOLE_TOP, PILOT_CONSOLE_TOP + 0.005))
s_f, s_b, z_s = SHIELD
cbox("dark", (-0.40, 0.40), (s_f, s_b + 0.10), (0.80, z_s - 0.05))
cbox("black", (-0.36, 0.36), (s_f, s_b), (z_s - 0.05, z_s))
# The pilot's panel's face under the shield (its displays dark from here).
cbox("panel_f15", (-0.40, 0.40), (s_b + 0.10, s_b + 0.11), (0.80, z_s - 0.04))
for x0, x1 in ((-0.30, -0.12), (0.12, 0.30), (-0.08, 0.08)):
    cbox("black", (x0, x1), (s_b + 0.11, s_b + 0.115), (z_s - 0.25, z_s - 0.07))
# The HUD: its body on the shield, the combiner's frame over it.
cbox("dark", (-0.09, 0.09), (4.30, s_b), (z_s, z_s + 0.06))
for sx in (-1, 1):
    rod("frame", C(sx * 0.085, 4.36, z_s + 0.06), C(sx * 0.085, 4.33, z_s + 0.20), 0.006, "frame", n=6)
rod("frame", C(-0.085, 4.33, z_s + 0.20), C(0.085, 4.33, z_s + 0.20), 0.006, "frame", n=6)
# Between the windscreen's foot and the shield.
cbox("black", (-0.42, 0.42), (FRONT_S, s_f), (0.80, canopy(4.10)[0]))

# --- the kept flood lamps: over his shoulders, under the shield's lip
objs["lamp"].location = C(-0.30, 6.25, 1.40)
objs["lamp.001"].location = C(0.30, 6.25, 1.40)
objs["lamp.002"].location = MAIN.point(0.0, -150.0, 0.06)

bpy.data.orphans_purge(do_recursive=True)
bpy.context.view_layer.update()
print(f"panel top {EYE[1] - MAIN.point(0, TOP_V).y:.3f} s, z {MAIN.point(0, TOP_V).z + EYE[2]:.3f}; bottom s {low_s:.3f} z {low_z:.3f}; "
      f"stick grip {stick['grip']:.3f} at {tuple(round(c, 3) for c in stick.location)}; throttle swing {math.degrees(2 * swing):.1f} deg on {arm:.3f} m; "
      f"seat bottom {bottom:.3f} back top {back_top:.3f} back y {back_y:.3f}; UFC at {tuple(round(c, 3) for c in UFCP.origin)} n {tuple(round(c, 2) for c in UFCP.normal)}")
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
