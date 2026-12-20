# Builds the F-16C cockpit master (assets-src/blend/cockpit_f16.blend) from the F-117A's modern
# cockpit and the F-16 panel layout:
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_f16.py -- assets-src/blend/cockpit_f16_layout.json \
#       assets-src/blend/cockpit_f16.blend
# then tools/models/export.sh cockpit_f16.
#
# Kept from the modern cockpit (with their materials, labels and control properties): the seat,
# the ejection and gear handles, five side panel buttons (the target buttons), the flood lamps
# and the HUD glass. Everything else is built here, low-poly: the tub and
# side consoles, the glare shield, the up-front controls' pedestal with its round override
# buttons and keypad, the data entry display, the round instruments in their bezels and cases
# with their setting knobs, the MFD bezels with their rocker switches, the main
# panel with the faces and displays of `PanelLayout::f16` (src/cockpit3d/layout.rs; the layout
# JSON is written by `UPDATE_LAYOUT=1 cargo test layout_files`), the side stick and the
# throttle, the centre pedestal between the legs with the knee wall's air vents, and the side
# consoles' switch panels and yellow handles (dressing, after the F-16's).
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

# The canopy is narrow (+-0.37 m at its sill): the cockpit stays inside that.
PANEL_TILT = math.radians(20.0)  # top of the panel leaning away
PANEL_CENTRE = Vector((0.0, 0.66, -0.30))
# Low enough for the VR hands on the stick and throttle to stay clear of the arm rests.
CONSOLE_TOP = -0.685
CONSOLE_X = (0.20, 0.36)
# The consoles end here; sloped panels rise from their ends to the main panel's lower edge
# (layout x <= -600 left, centred on -700; x >= 1100 right, centred on 1200; y down the slope).
CONSOLE_END = 0.42
# They meet the wings' lower edge (WING_BOTTOM), under the MFDs' bottom bezel buttons.
SLOPE_TOP = (0.6175, -0.4175)  # (y, z)
SLOPE_X = (0.17, 0.37)
# Their outer edges come in this much (mm) at the top.
SLOPE_BEVEL = 40.0
SILL = -0.45
WALL_X = 0.37
# The panel's centre column (|x| <= HINGE) and its wings out to WING either side (flat, in the
# panel's plane).
HINGE = 85.0
WING = 335.0
WING_ANGLE = 0.0
# The up-front controls (layout y < ICP_BOTTOM) stand out of the panel on a pedestal; the
# instruments under them are flush.
ICP_BOTTOM = -46.0
ICP_DEPTH = 0.055
CENTRE_DEPTH = 0.0
# The wings' upper outer corners are bevelled (layout mm along the top and down the side).
BEVEL = 55.0
# The right console's flat top ahead of the stick, by the pilot's knee, read looking forward
# (layout x >= CONSOLE_U, its middle at x 700, y 0): the SNSR PWR and HUD panels.
CONSOLE_U = 600.0
KNEE_CENTRE = Vector((0.28, 0.345, CONSOLE_TOP + 0.004))
TOP = -160.0
WING_BOTTOM = 125.0
CENTRE_BOTTOM = 196.0
# HUD combiner glass: half width, bottom and top (m), at HUD_Y in front of the eye.
HUD_Y = 0.70
HUD_GLASS = (0.1675, -0.12, 0.095)
# Segments of the round parts (bezels, buttons, knobs): low-poly.
ROUND = 16
KNOB = 8

RIGHT = Vector((1.0, 0.0, 0.0))
UP = Vector((0.0, math.sin(PANEL_TILT), math.cos(PANEL_TILT)))
NORMAL = Vector((0.0, -math.cos(PANEL_TILT), math.sin(PANEL_TILT)))


# The consoles' flat tops aft of the stick and the throttle, read by the pilot looking down at
# them (layout x >= CONSOLE_TOP_U right, <= -CONSOLE_TOP_U left): on the right console layout x
# grows aft from CONSOLE_TOP_MID at CONSOLE_TOP_Y, layout y grows inboard from the console's
# middle (the panels' tops outboard, their rows along the aircraft); the left console mirrored.
# The power panels.
CONSOLE_TOP_U = 2000.0
CONSOLE_TOP_MID = 2280.0
CONSOLE_TOP_Y = -0.20
# The left console's top read looking forward (layout x <= -LEFT_TOP_U: across the console from
# its middle at -LEFT_TOP_MID, layout y aft from LEFT_TOP_Y): the ENG & JET START and ELEC panels.
LEFT_TOP_U = 3000.0
LEFT_TOP_MID = 3500.0
LEFT_TOP_Y = 0.060


def section(u):
    """-4 / 4 left / right slope, 3 right console, -1 / 1 left / right wing, 0 centre column,
    -5 / 5 the left / right console's flat top, -6 the left one's read looking forward."""
    if u <= -LEFT_TOP_U:
        return -6
    if u >= CONSOLE_TOP_U:
        return 5
    if u <= -CONSOLE_TOP_U:
        return -5
    if u >= 1100.0:
        return 4
    if u <= -CONSOLE_U:
        return -4
    if u >= CONSOLE_U:
        return 3
    if abs(u) > HINGE:
        return int(math.copysign(1, u))
    return 0


def basis(sec):
    """(across, normal towards the pilot, up) of a section."""
    if sec == 0:
        return RIGHT, NORMAL, UP
    s = math.copysign(1, sec)
    if abs(sec) == 1:
        c, n = math.cos(WING_ANGLE), math.sin(WING_ANGLE)
        return RIGHT * c + NORMAL * n * s, NORMAL * c - RIGHT * n * s, UP
    if abs(sec) == 4:
        d = Vector((0.0, SLOPE_TOP[0] - CONSOLE_END, SLOPE_TOP[1] - CONSOLE_TOP)).normalized()
        return RIGHT, Vector((0.0, -d.z, d.y)), d
    if abs(sec) == 5:
        # Facing up; up the layout = outboard, across it = aft (right) or forward (left).
        s = math.copysign(1, sec)
        return Vector((0.0, -s, 0.0)), Vector((0.0, 0.0, 1.0)), Vector((s, 0.0, 0.0))
    if sec == -6:
        return RIGHT, Vector((0.0, 0.0, 1.0)), Vector((0.0, 1.0, 0.0))
    # Console: facing up; up the layout = forward.
    return RIGHT, Vector((0.0, 0.0, 1.0)), Vector((0.0, 1.0, 0.0))


def point(u, v, offset=0.0, plane=False):
    """A panel point: layout millimetres (u right, v down), raised `offset` m off its surface (the
    panel plane with `plane`, not the pedestal's raised face)."""
    sec = section(u)
    d, n, up = basis(sec)
    s = math.copysign(1, u)
    if sec == 0:
        p = PANEL_CENTRE + RIGHT * (u / 1000) - UP * (v / 1000)
        if not plane:
            p += NORMAL * (ICP_DEPTH if v < ICP_BOTTOM else CENTRE_DEPTH)
    elif abs(sec) == 1:
        hinge = PANEL_CENTRE + RIGHT * (s * HINGE / 1000) - UP * (v / 1000)
        p = hinge + d * ((u - s * HINGE) / 1000)
    elif abs(sec) == 5:
        mid = Vector((s * sum(CONSOLE_X) / 2, CONSOLE_TOP_Y, CONSOLE_TOP + 0.004))
        p = mid + d * ((u - s * CONSOLE_TOP_MID) / 1000) - up * (v / 1000)
    elif sec == -6:
        p = Vector((-sum(CONSOLE_X) / 2 + (u + LEFT_TOP_MID) / 1000, LEFT_TOP_Y - v / 1000, CONSOLE_TOP + 0.004))
    elif abs(sec) == 4:
        mid = Vector((s * sum(SLOPE_X) / 2, (CONSOLE_END + SLOPE_TOP[0]) / 2, (CONSOLE_TOP + SLOPE_TOP[1]) / 2))
        p = mid + d * ((u - s * (700.0 if s < 0 else 1200.0)) / 1000) - up * (v / 1000)
    else:
        p = KNEE_CENTRE + d * ((u - 700.0) / 1000) - up * (v / 1000)
    return p + n * offset


def rotation(u):
    d, n, up = basis(section(u))
    return Matrix((d, -n, up)).transposed().to_quaternion()


def rect_point(r, offset=0.0):
    x, y, w, h = r
    return point(x + w / 2.0, y + h / 2.0, offset)


# --- keep, drop
def kept(o):
    n = o.name
    keep = ("control_Action_Eject_", "control_Action_Gear_.001", "button_NEAR", "button_NEXT", "button_NONE", "button_WPN", "button_DTL", "seat_", "cushion_", "lamp", "hud_glass", "metal_98", "metal_99")
    return n.startswith(keep)


def drop(o):
    for c in list(o.children):
        drop(c)
    bpy.data.objects.remove(o, do_unlink=True)


for o in list(root.children):
    if not kept(o):
        drop(o)
old = list(root.children)
# The seat back up by as much as the F-117A's was lowered after the F-16's was set.
F117_SEAT_DROP = 0.22
for o in old:
    if o.name.startswith(("seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_")):
        o.location.z += F117_SEAT_DROP
bpy.context.view_layer.update()

# --- materials
mats = bpy.data.materials


def material(name, like):
    m = mats.get(name)
    if m is None:
        m = mats[like].copy()
        m.name = name
    return m


for n, like in (("hsi", "adi"), ("screen_rwr", "adi"), ("ded", "adi"), ("trackcam_left", "trackcam")):
    material(n, like)
# Guard covers and red buttons, the AVIONICS POWER panel's grey pointer knobs with their white
# index lines and its chrome toggle switches (not shared materials: the game takes their colours
# from the model).
def own_material(name, like, colour, metallic=None, roughness=None):
    m = material(name, like)
    m.diffuse_color = colour
    for nd in m.node_tree.nodes if m.use_nodes else ():
        if nd.type == "BSDF_PRINCIPLED":
            nd.inputs["Base Color"].default_value = colour
            if metallic is not None:
                nd.inputs["Metallic"].default_value = metallic
            if roughness is not None:
                nd.inputs["Roughness"].default_value = roughness
    return m


red = own_material("red", "yellow", (0.55, 0.04, 0.03, 1.0))
own_material("knob_grey", "yellow", (0.16, 0.165, 0.17, 1.0), 0.0, 0.7)
own_material("knob_white", "yellow", (0.85, 0.85, 0.85, 1.0), 0.0, 0.6)
own_material("button_white", "yellow", (0.78, 0.78, 0.74, 1.0), 0.0, 0.6)
own_material("steel", "metal", (0.40, 0.39, 0.37, 1.0), 1.0, 0.38)
own_material("chrome", "metal", (0.62, 0.63, 0.65, 1.0), 1.0, 0.18)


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


def disc_mesh(name, r, mat, y=0.0, n=ROUND):
    """A ROUND-gon in the local XZ plane at local y (faces -Y); its UVs map the 0..1 square's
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


def cylinder_mesh(name, r, h, mat, axis="-Y", centre=(0.0, 0.0, 0.0), n=KNOB, r2=None):
    """A closed cylinder (or truncated cone with `r2` at its far end) of radius r and height h
    from `centre` along `axis` (local)."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    rot = {"Z": Matrix.Identity(4), "-Y": Matrix.Rotation(math.radians(90.0), 4, "X"), "Y": Matrix.Rotation(math.radians(-90.0), 4, "X"), "X": Matrix.Rotation(math.radians(90.0), 4, "Y"), "-X": Matrix.Rotation(math.radians(-90.0), 4, "Y")}[axis]
    m = Matrix.Translation(centre) @ rot @ Matrix.Translation((0.0, 0.0, h / 2))
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=n, radius1=r, radius2=r if r2 is None else r2, depth=h, matrix=m)
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats[mat])
    return me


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
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats[mat])
    return me


def box(name, mat, centre, size, rot=Euler((0, 0, 0)), parent=root):
    return mesh_object(name, box_mesh(name, size, mat), centre, rot, parent=parent)


def panel_box(name, mat, r, raise_m, margin=0.0, base=0.0):
    """A plate from `base` to `base + raise_m` off the panel over the rectangle r (mm, within one
    section) grown by `margin` mm."""
    x, y, w, h = r
    c = rect_point(r, base + raise_m / 2)
    return box(name, mat, c, ((w + 2 * margin) / 1000, abs(raise_m), (h + 2 * margin) / 1000), rotation(x + w / 2))


def bezel(r, offset, height=0.008, lip=0.003):
    """A round black bezel standing `height` out of the panel at `offset` round the rectangle r's
    inscribed circle."""
    x, y, w, h = r
    me = cylinder_mesh("black", min(w, h) / 2000 + lip, height, "black", n=ROUND)
    mesh_object("black", me, rect_point(r, offset), rotation(x + w / 2))
    # The instrument's case behind it, from the panel's surface: an octagon, flats 2 mm outside
    # the bezel.
    flat = min(w, h) / 2000 + lip + 0.002
    me = cylinder_mesh("dark", flat / math.cos(math.pi / 8), offset + 0.003, "dark", n=8)
    me.transform(Matrix.Rotation(math.pi / 8, 4, "Y"))
    mesh_object("dark", me, rect_point(r, 0.0), rotation(x + w / 2))


def face(key, r, offset, round=False):
    """An atlas face over the rectangle r; round ones are discs in a bezel (the instruments)."""
    x, y, w, h = r
    # A library instrument in the dial's place (tools/models/instrument_ref.py).
    if key in INSTRUMENTS:
        model = INSTRUMENTS[key]
        o = empty("instrument", rect_point(r, offset), rotation(x + w / 2), props=instrument_ref.props(key, model))
        o.scale = instrument_ref.scale3(model, w, h, key)
        return
    if round:
        bezel(r, offset)
        me = disc_mesh("atlas", min(w, h) / 2000, "atlas")
        offset += 0.0085
    else:
        me = quad_mesh("atlas", w / 1000, h / 1000, "atlas")
    mesh_object("atlas", me, rect_point(r, offset), rotation(x + w / 2), props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})


def control(key, r, offset, effect, kind, round=False):
    """A push button: origin on the surface, its face 6 mm out; a dark cap body under the face
    and a highlight frame. Round ones are cylinders (the up-front override buttons)."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    height, travel = 0.006, 0.004
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": kind, "half": [hw, hh], "height": height, "travel": travel})
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    if round:
        mesh_object("atlas", disc_mesh("atlas", min(hw, hh), "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
        mesh_object("dark", cylinder_mesh("dark", min(hw, hh), height - 0.0004, "dark", n=ROUND), (0, 0, 0), parent=moving)
    else:
        mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
        mesh_object("dark", box_mesh("dark", (2 * hw, height - 0.0004, 2 * hh), "dark", (0, -(height - 0.0004) / 2, 0)), (0, 0, 0), parent=moving)
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.002
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -height, cz), parent=hl, props={"no_shadow": True})


def hit_area(r, offset, effect):
    """A place to press with no face of its own (a thumbwheel's half): the control's frame and
    its highlight, nothing that moves."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": "wheel", "half": [hw, hh], "height": 0.004, "travel": 0.0})
    empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.0015
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -0.004, cz), parent=hl, props={"no_shadow": True})


def switch_control(key, r, offset, effect):
    """A toggle switch: its legend plate (the atlas face) on the surface, a collar and the lever
    (the `moving` part, leaning to its position about the control's X)."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": "switch", "half": [hw, hh], "height": 0.012, "travel": 0.0})
    mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -0.0004), (0, 0, 0), parent=c, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    mesh_object("metal", cylinder_mesh("metal", 0.004, 0.003, "metal", n=KNOB), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("metal", box_mesh("metal", (0.003, 0.014, 0.003), "metal", (0.0, -0.007, 0.0)), (0, 0, 0), parent=moving)
    mesh_object("metal", cylinder_mesh("metal", 0.0024, 0.003, "metal", centre=(0.0, -0.0125, 0.0), n=KNOB), (0, 0, 0), parent=moving)
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.0015
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -0.001, cz), parent=hl, props={"no_shadow": True})


def knob_control(key, r, offset, effect):
    """A rotary knob: a dark skirt, the knob (the `moving` part, turned to its position about
    the control's face normal) with its top the atlas face."""
    x, y, w, h = r
    rad = min(w, h) / 2000
    height = 0.012
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": "knob", "half": [rad, rad], "height": height, "travel": 0.0})
    mesh_object("black", cylinder_mesh("black", rad + 0.002, 0.003, "black", n=ROUND), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("dark", cylinder_mesh("dark", rad, height - 0.0004, "dark", n=ROUND), (0, 0, 0), parent=moving)
    mesh_object("atlas", disc_mesh("atlas", rad, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.0015
    for (cx, cz, sx, sz) in ((0, rad + t, 2 * rad + 2 * t, t), (0, -rad - t, 2 * rad + 2 * t, t), (rad + t, 0, t, 2 * rad), (-rad - t, 0, t, 2 * rad)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -0.001, cz), parent=hl, props={"no_shadow": True})


def highlight_frame(c, hw, hh, z, t=0.0015):
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, z, cz), parent=hl, props={"no_shadow": True})


def toggle_control(r, offset, effect, red_ring=False):
    """A chrome bat toggle switch on a panel plate (its legends the plate's): the knurled nut
    round its bushing (`red_ring`: and a red washer in it, as on the HUD panel), the lever (the
    `moving` part, leaning about the control's X to its position) with the bat's rounded tip."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": "toggle", "half": [hw, hh], "height": 0.019, "travel": 0.0})
    mesh_object("chrome", cylinder_mesh("chrome", 0.0056, 0.0018, "chrome", n=12), (0, 0, 0), parent=c)
    mesh_object("chrome", cylinder_mesh("chrome", 0.0047, 0.0012, "chrome", centre=(0.0, -0.0018, 0.0), n=6), (0, 0, 0), parent=c)
    if red_ring:
        mesh_object("red", cylinder_mesh("red", 0.0036, 0.0034, "red", n=12), (0, 0, 0), parent=c)
        mesh_object("black", cylinder_mesh("black", 0.0024, 0.0036, "black", n=12), (0, 0, 0), parent=c)
    else:
        mesh_object("chrome", cylinder_mesh("chrome", 0.0034, 0.0042, "chrome", n=12), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("chrome", cylinder_mesh("chrome", 0.0015, 0.0135, "chrome", n=8, r2=0.0021), (0, 0, 0), parent=moving)
    mesh_object("chrome", cylinder_mesh("chrome", 0.0026, 0.0035, "chrome", centre=(0.0, -0.0135, 0.0), n=10, r2=0.0016), (0, 0, 0), parent=moving)
    highlight_frame(c, hw, hh, -0.001)


X_AXIS, Z_AXIS = Vector((1.0, 0.0, 0.0)), Vector((0.0, 0.0, 1.0))


def lever_control(r, offset, effect, ball):
    """A big three-position switch on a panel plate: a chrome bushing with its slot, the dark
    lever (the `moving` part, leaning about the control's X to its position) tapering up to a
    grey ball (`ball`: the JFS, AB RESET and MAX POWER switches) or widening to a flat tip (the
    MAIN PWR switch)."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    length = 0.021 if ball else 0.027
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    kind = "ball" if ball else "lever"
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": kind, "half": [hw, hh], "height": length, "travel": 0.0})
    mesh_object("chrome", cylinder_mesh("chrome", 0.0068, 0.0022, "chrome", n=ROUND, r2=0.0062), (0, 0, 0), parent=c)
    mesh_object("black", cylinder_mesh("black", 0.0046, 0.0004, "black", centre=(0.0, -0.0022, 0.0), n=ROUND), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    if ball:
        mesh_object("dark", cylinder_mesh("dark", 0.0032, length - 0.006, "dark", n=12, r2=0.0024), (0, 0, 0), parent=moving)
        # The ball: rings round the lever's axis.
        rad, centre = 0.0052, length - 0.0045
        rings = [(Vector((0.0, -(centre - rad * math.cos(a)), 0.0)), X_AXIS * rad * math.sin(a), Z_AXIS * rad * math.sin(a)) for a in (0.45, 0.9, 1.35, 1.8, 2.25, 2.8)]
        mesh_object("knob_grey", loft_mesh("knob_grey", rings, "knob_grey", n=14), (0, 0, 0), parent=moving)
    else:
        mesh_object("dark", cylinder_mesh("dark", 0.0030, length - 0.004, "dark", n=12, r2=0.0042), (0, 0, 0), parent=moving)
        mesh_object("knob_grey", cylinder_mesh("knob_grey", 0.0046, 0.0034, "knob_grey", centre=(0.0, -(length - 0.004), 0.0), n=14, r2=0.0042), (0, 0, 0), parent=moving)
    highlight_frame(c, hw, hh, -0.001)


def steel_control(r, offset, effect, kind, red_ring=False):
    """A tall steel switch on a panel plate: a chrome collar with its black slot, the lever (the
    `moving` part, leaning about the control's X to its position) with a rounded head (`bat`: the
    SNSR PWR switches, DEPR RET) or square, widening to a flat tip (`paddle`: the HUD's scales
    and flight path switches)."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    length = 0.026 if kind == "bat" else 0.024
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": kind, "half": [hw, hh], "height": length, "travel": 0.0})
    mesh_object("black", cylinder_mesh("black", 0.0070, 0.0006, "black", n=ROUND), (0, 0, 0), parent=c)
    mesh_object("chrome", cylinder_mesh("chrome", 0.0060, 0.0026, "chrome", n=ROUND, r2=0.0054), (0, 0, 0), parent=c)
    if red_ring:
        mesh_object("red", cylinder_mesh("red", 0.0042, 0.0029, "red", n=ROUND), (0, 0, 0), parent=c)
        mesh_object("black", cylinder_mesh("black", 0.0030, 0.0031, "black", n=ROUND), (0, 0, 0), parent=c)
    else:
        # (The slot along the lever's throw.)
        mesh_object("black", box_mesh("black", (0.0042, 0.0004, 0.0094), "black", (0.0, -0.0027, 0.0)), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    if kind == "bat":
        # Rings (distance from the plate, radius): the stem, the head's neck, its rounded end.
        rings = [(0.0, 0.0020), (0.0150, 0.0029), (0.0158, 0.0036), (0.0185, 0.0042), (0.0215, 0.0043), (0.0240, 0.0035), (0.0254, 0.0021), (0.0260, 0.0006)]
        me = loft_mesh("steel", [(Vector((0.0, -d, 0.0)), X_AXIS * q, Z_AXIS * q) for d, q in rings], "steel", n=16)
    else:
        # A square bar: rings of four corners.
        k = math.sqrt(0.5)
        rings = [(0.0, 0.0030, 0.0022), (0.0120, 0.0046, 0.0030), (0.0230, 0.0062, 0.0050), (length, 0.0058, 0.0046)]
        me = loft_mesh("steel", [(Vector((0.0, -d, 0.0)), (X_AXIS * a + Z_AXIS * b) * k, (Z_AXIS * b - X_AXIS * a) * k) for d, a, b in rings], "steel", n=4)
    mesh_object("steel", me, (0, 0, 0), parent=moving)
    highlight_frame(c, hw, hh, -0.001)


def button_control(r, offset, effect):
    """A plain round push button on a panel plate (its legend the plate's): off-white in a dark
    ring."""
    x, y, w, h = r
    rad = min(w, h) / 2000
    height = 0.006
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": "button", "half": [rad, rad], "height": height, "travel": 0.003})
    mesh_object("dark", cylinder_mesh("dark", rad + 0.0012, 0.0012, "dark", n=ROUND), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("button_white", cylinder_mesh("button_white", rad - 0.0004, height, "button_white", n=ROUND, r2=rad - 0.0012), (0, 0, 0), parent=moving)
    highlight_frame(c, rad, rad, -0.001)


def guard_control(r, offset, effect):
    """A red switch guard: its hinge's two ears on the plate, the guard (the `moving` part,
    folding up about the control's X) reaching forward over the switch, its end a fork the
    lever stands in."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, rect_point(r, offset), rotation(x + w / 2), props={"control": effect, "kind": "guard", "half": [hw, hh], "height": 0.009, "travel": 0.0})
    for s in (-1, 1):
        mesh_object("red", box_mesh("red", (0.0012, 0.0065, 0.008), "red", (s * 0.0105, -0.00325, -0.001)), (0, 0, 0), parent=c)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    top = 0.0085  # its back above the plate
    parts = [
        ((0.0195, 0.0012, 0.0125), (0.0, -top, 0.0060)),  # the back over the lever
        ((0.0042, 0.0012, 0.0110), (-0.00765, -top, 0.0175)),  # the fork's prongs
        ((0.0042, 0.0012, 0.0110), (0.00765, -top, 0.0175)),
        ((0.0012, top - 0.001, 0.0230), (-0.00975, -top / 2, 0.0115)),  # the sides
        ((0.0012, top - 0.001, 0.0230), (0.00975, -top / 2, 0.0115)),
    ]
    for size, at in parts:
        mesh_object("red", box_mesh("red", size, "red", at), (0, 0, 0), parent=moving)
    highlight_frame(c, hw, hh, -0.001)


def pointer_control(r, offset, effect, sweep=None, mount=None):
    """A grey pointer knob on a panel plate (its positions engraved round it): a round skirt
    and a bar across it, a white index line along the bar to its pointing end (the `moving`
    part, turned about the control's face normal; the control turned `mount` rad clockwise
    so its middle position points there)."""
    x, y, w, h = r
    d = min(w, h) / 1000
    rad = d / 2 - 0.0005
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    props = {"control": effect, "kind": "pointer", "half": [rad, rad], "height": 0.014, "travel": 0.0}
    if sweep is not None:
        props["sweep"] = sweep
    rot = quat(rotation(x + w / 2))
    if mount:
        rot = rot @ Quaternion((0.0, 1.0, 0.0), mount)
    c = empty(name, rect_point(r, offset), rot, props=props)
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("knob_grey", cylinder_mesh("knob_grey", rad, 0.0045, "knob_grey", n=ROUND), (0, 0, 0), parent=moving)
    mesh_object("knob_grey", cylinder_mesh("knob_grey", rad, 0.0015, "knob_grey", centre=(0.0, -0.0045, 0.0), n=ROUND, r2=rad - 0.0012), (0, 0, 0), parent=moving)
    # The bar: wider at its tail, narrowing to the pointing end (up the control's Z).
    bw, top = 0.40 * d, 0.014
    tail, tip = -0.42 * d, 0.47 * d
    outline = [(-bw / 2, tail), (bw / 2, tail), (bw * 0.36, tip), (-bw * 0.36, tip)]
    me = bpy.data.meshes.new("knob_grey")
    bm = bmesh.new()
    front = [bm.verts.new((u, -top, v)) for u, v in outline]
    back = [bm.verts.new((u, -0.004, v)) for u, v in outline]
    bm.faces.new(front)
    bm.faces.new(back[::-1])
    for i in range(4):
        j = (i + 1) % 4
        bm.faces.new((front[i], back[i], back[j], front[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats["knob_grey"])
    mesh_object("knob_grey", me, (0, 0, 0), parent=moving)
    # The index line: black edged white, from the middle to the pointing end.
    length = tip - 0.002
    mesh_object("black", box_mesh("black", (0.0034, 0.0003, length), "black", (0.0, -top - 0.00015, length / 2)), (0, 0, 0), parent=moving)
    mesh_object("knob_white", box_mesh("knob_white", (0.0018, 0.0004, length - 0.0006), "knob_white", (0.0, -top - 0.0002, length / 2)), (0, 0, 0), parent=moving)
    highlight_frame(c, rad, rad, -0.001)


def fastener(u, v):
    """A slotted quarter-turn fastener at a panel plate's corner."""
    mesh_object("dark", cylinder_mesh("dark", 0.0032, 0.0016, "dark", n=12, r2=0.0026), point(u, v, PLATE), rotation(u))
    mesh_object("black", box_mesh("black", (0.0045, 0.0004, 0.0008), "black", (0.0, -0.0016, 0.0)), point(u, v, PLATE), rotation(u))


def screw(u, v):
    mesh_object("dark", cylinder_mesh("dark", 0.0018, 0.0008, "dark", n=8), point(u, v, PLATE), rotation(u))


def push_light(r, key):
    """A square push-light standing out of a panel plate: its dark body, the atlas face on top."""
    x, y, w, h = r
    body = 0.0035
    mesh_object("dark", box_mesh("dark", (w / 1000, body, h / 1000), "dark", (0.0, -body / 2, 0.0)), rect_point(r, PLATE), rotation(x + w / 2))
    face(key, (x + 0.6, y + 0.6, w - 1.2, h - 1.2), PLATE + body + 0.0003)


def round_light(r, key):
    """A round indicator light: a chrome bezel, the lens the atlas face."""
    x, y, w, h = r
    rad = min(w, h) / 2000
    mesh_object("chrome", cylinder_mesh("chrome", rad + 0.0018, 0.0030, "chrome", n=ROUND, r2=rad + 0.0008), rect_point(r, PLATE), rotation(x + w / 2))
    face(key, r, PLATE + 0.0032, True)


def screen(mat, r, offset, behind=None, round=False):
    """A display over the rectangle r: a quad, or a disc in a bezel (the round instruments)."""
    # A library instrument in the attitude indicator's or the HSI's place.
    if instrument_ref.screen(face, mat, r, max(offset, PLATE + 0.0005)):
        return
    x, y, w, h = r
    rot = rotation(x + w / 2)
    if round:
        bezel(r, offset, 0.010, 0.004)
        mesh_object(mat, disc_mesh(mat, min(w, h) / 2000, mat), rect_point(r, offset + 0.0105), rot, props={"no_shadow": True})
        return
    mesh_object(mat, quad_mesh(mat, w / 1000, h / 1000, mat), rect_point(r, offset), rot, props={"no_shadow": True})
    if behind:
        mesh_object(behind, quad_mesh(behind, w / 1000, h / 1000, behind), rect_point(r, offset - 0.003), rot, props={"no_shadow": True})


def plate(name, mat, pieces, depth):
    """A panel plate `depth` m thick behind the panel plane, from convex outlines (layout mm, one
    section) that together make its shape."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    n = basis(section(pieces[0][0][0]))[1]
    for loop in pieces:
        front = [bm.verts.new(point(u, v, 0.0, True)) for u, v in loop]
        back = [bm.verts.new(point(u, v, 0.0, True) - n * depth) for u, v in loop]
        bm.faces.new(front)
        bm.faces.new(back[::-1])
        for i in range(len(loop)):
            j = (i + 1) % len(loop)
            bm.faces.new((front[i], back[i], back[j], front[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats[mat])
    return mesh_object(name, me, (0, 0, 0))


def plane_box(name, mat, r, d0, d1):
    """A box over the rectangle r (layout mm) from d0 to d1 m off the panel plane."""
    x, y, w, h = r
    c = point(x + w / 2, y + h / 2, (d0 + d1) / 2, True)
    return box(name, mat, c, (w / 1000, abs(d1 - d0), h / 1000), rotation(x + w / 2))


def knob(u, v, r=0.006, h=0.012, mat="metal", offset=0.0):
    """A round knob standing out of the panel at layout (u, v)."""
    mesh_object(mat, cylinder_mesh(mat, r, h, mat, n=KNOB), point(u, v, offset), rotation(u))


def toggle(u, v, offset=0.0, up=True):
    """A toggle switch: a round base and a lever leaning up or down the panel."""
    mesh_object("dark", cylinder_mesh("dark", 0.005, 0.004, "dark", n=KNOB), point(u, v, offset), rotation(u))
    lean = Matrix.Rotation(math.radians(-35.0 if up else 35.0), 3, "X")
    me = box_mesh("metal", (0.004, 0.018, 0.004), "metal", lean @ Vector((0.0, -0.009, 0.0)), lean.to_quaternion())
    mesh_object("metal", me, point(u, v, offset + 0.003), rotation(u))


def wheel(u, v, offset=0.0):
    """A thumb wheel (the up-front controls' brightness and reticle wheels): a ridged drum
    half sunk in the panel, its axis across."""
    mesh_object("metal", cylinder_mesh("metal", 0.009, 0.006, "metal", axis="X", centre=(-0.003, 0.0, 0.0), n=12), point(u, v, offset + 0.001), rotation(u))


def glare_shield(depth=0.28, thickness=0.016, lip=0.01, slope=8.0):
    """The glare shield: one piece over the top of the panel, its front edge along the panel's
    top (the bevelled wing corners, the wings, the up-front controls' pedestal standing out in
    the middle), reaching forward `depth` m to a straight back edge and sloping down `slope`
    degrees; `lip` m overhangs the panel towards the pilot."""
    edge = [
        point(-WING, TOP + BEVEL), point(-(WING - BEVEL), TOP), point(-HINGE, TOP, 0.0, True),
        point(-HINGE, TOP, ICP_DEPTH, True), point(HINGE, TOP, ICP_DEPTH, True),
        point(HINGE, TOP, 0.0, True), point(WING - BEVEL, TOP), point(WING, TOP + BEVEL),
    ]
    a = math.radians(slope)
    fwd = Vector((0.0, math.cos(a), -math.sin(a)))
    up = Vector((0.0, math.sin(a), math.cos(a)))
    front = [e - fwd * lip + up * thickness for e in edge]
    y_back = max(f.y for f in front) + depth
    back = [f + fwd * ((y_back - f.y) / fwd.y) for f in front]
    me = bpy.data.meshes.new("black")
    bm = bmesh.new()
    top_f = [bm.verts.new(v) for v in front]
    top_b = [bm.verts.new(v) for v in back]
    bot_f = [bm.verts.new(v - up * thickness) for v in front]
    bot_b = [bm.verts.new(v - up * thickness) for v in back]
    n = len(front)
    for i in range(n - 1):
        j = i + 1
        bm.faces.new((top_f[i], top_f[j], top_b[j], top_b[i]))
        bm.faces.new((bot_f[j], bot_f[i], bot_b[i], bot_b[j]))
        bm.faces.new((bot_f[i], bot_f[j], top_f[j], top_f[i]))
        bm.faces.new((top_b[i], top_b[j], bot_b[j], bot_b[i]))
    for i in (0, n - 1):
        bm.faces.new((top_f[i], top_b[i], bot_b[i], bot_f[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats["black"])
    mesh_object("black", me, (0.0, 0.0, 0.0))


# --- tub, consoles, glare shield
box("panel_grey", "panel_grey", (0.0, 0.05, -1.0), (2 * WALL_X, 1.4, 0.02))  # floor
for s in (-1, 1):
    box("panel_grey", "panel_grey", (s * WALL_X, 0.05, (SILL - 1.0) / 2), (0.02, 1.4, 1.0 + SILL))  # walls
    box("frame", "frame", (s * (WALL_X - 0.01), 0.05, SILL), (0.04, 1.4, 0.02))  # canopy sills
    cx = s * sum(CONSOLE_X) / 2
    # (Back past the seat's front: the right one's AVIONICS POWER panel.)
    y0, y1 = -0.39, CONSOLE_END
    box("panel_grey", "panel_grey", (cx, (y0 + y1) / 2, (CONSOLE_TOP - 1.0) / 2), (CONSOLE_X[1] - CONSOLE_X[0], y1 - y0, 1.0 + CONSOLE_TOP))
    box("dark", "dark", (cx, (y0 + y1) / 2, CONSOLE_TOP + 0.002), (CONSOLE_X[1] - CONSOLE_X[0] - 0.01, y1 - y0 - 0.02, 0.004))
    # Sloped panel from the console's end to the main panel (the side buttons and gear on it).
    u_mid = -700.0 if s < 0 else 1200.0
    length = (Vector(SLOPE_TOP) - Vector((CONSOLE_END, CONSOLE_TOP))).length * 1000 + 30.0
    # Its outer edge bevelled in towards the top, where the fuselage narrows.
    half = (SLOPE_X[1] - SLOPE_X[0]) * 500
    inner, outer = u_mid - s * half, u_mid + s * half
    top, bottom = -length / 2, length / 2
    shape = [(inner, top), (outer - s * SLOPE_BEVEL, top), (outer, bottom), (inner, bottom)]
    if s > 0:
        shape.reverse()
    plate("dark", "dark", [shape], 0.03)
box("panel_grey", "panel_grey", (0.0, -0.68, -0.55), (2 * WALL_X, 0.03, 0.9))  # rear bulkhead
# Panel: the wings (bevelled upper outer corners, wells for the MFDs), the centre column with
# the up-front controls' pedestal standing out of it, the knee well under it.
scr = layout["screens"]
wells = {}
for key in ("left", "right"):
    x, y, w, h = scr[key]
    wells[key] = (x - 19.0, y - 25.0, w + 38.0, h + 50.0)
for s_, key in ((-1, "left"), (1, "right")):
    x, y, w, h = wells[key]
    # In the right wing's terms (the left one mirrored): above, below, inside and outside the well.
    x0, x1 = (x, x + w) if s_ > 0 else (-(x + w), -x)
    y0, y1 = y, y + h
    pieces = [
        [(HINGE, TOP), (WING - BEVEL, TOP), (WING, TOP + BEVEL), (WING, y0), (HINGE, y0)],
        [(HINGE, y1), (WING, y1), (WING, WING_BOTTOM), (HINGE, WING_BOTTOM)],
        [(HINGE, y0), (x0, y0), (x0, y1), (HINGE, y1)],
        [(x1, y0), (WING, y0), (WING, y1), (x1, y1)],
    ]
    plate("panel_grey", "panel_grey", [[(s_ * u, v) for u, v in piece] for piece in pieces], 0.03)
plane_box("panel_grey", "panel_grey", (-HINGE, ICP_BOTTOM, 2 * HINGE, CENTRE_BOTTOM - ICP_BOTTOM), -0.03, CENTRE_DEPTH)
plane_box("dark", "dark", (-HINGE, TOP, 2 * HINGE, ICP_BOTTOM - TOP), -0.03, ICP_DEPTH)
glare_shield()
low = point(0, WING_BOTTOM, 0.0, True)
# Knee well wall under the panel, with an opening in the middle for the pilot's legs.
LEGS = (0.20, -0.50)  # half width, top (m)
for s_ in (-1, 1):
    box("panel_grey", "panel_grey", (s_ * (LEGS[0] + WALL_X) / 2, low.y + 0.08, (low.z - 1.0) / 2), (WALL_X - LEGS[0], 0.02, 1.0 + low.z))
box("panel_grey", "panel_grey", (0.0, low.y + 0.08, (low.z + LEGS[1]) / 2), (2 * LEGS[0], 0.02, low.z - LEGS[1]))
# The footwell behind the opening: side walls, roof, front wall and floor.
WELL_DEPTH = 0.35
y0 = low.y + 0.08
yc = y0 + WELL_DEPTH / 2
for s_ in (-1, 1):
    box("dark", "dark", (s_ * (LEGS[0] + 0.01), yc, (LEGS[1] - 1.0) / 2), (0.02, WELL_DEPTH, LEGS[1] + 1.0))
box("dark", "dark", (0.0, yc, LEGS[1] + 0.01), (2 * LEGS[0] + 0.04, WELL_DEPTH, 0.02))
box("dark", "dark", (0.0, y0 + WELL_DEPTH, (LEGS[1] - 1.0) / 2), (2 * LEGS[0] + 0.04, 0.02, LEGS[1] + 1.0))
box("dark", "dark", (0.0, yc, -1.0), (2 * LEGS[0] + 0.04, WELL_DEPTH, 0.02))
# HUD frame: posts either side of the combiner glass, a bar on top of them (the glass fills the
# frame's inside: HUD_GLASS; AircraftSpec::hud_scale fits the symbology into it).
post = 0.015
for s_ in (-1, 1):
    x = s_ * (HUD_GLASS[0] + post / 2)
    box("frame", "frame", (x, HUD_Y, (HUD_GLASS[1] - 0.02 + HUD_GLASS[2]) / 2), (post, 0.025, HUD_GLASS[2] - HUD_GLASS[1] + 0.02))
box("frame", "frame", (0.0, HUD_Y, HUD_GLASS[2] + post / 2), (2 * (HUD_GLASS[0] + post), 0.025, post))
# Canopy bow behind the seat.
for k in range(9):
    a0, a1 = math.pi * k / 9, math.pi * (k + 1) / 9
    r = 0.36
    p0 = Vector((r * math.cos(a0), -0.62, SILL + 0.62 * math.sin(a0)))
    p1 = Vector((r * math.cos(a1), -0.62, SILL + 0.62 * math.sin(a1)))
    d = p1 - p0
    rot = Vector((1, 0, 0)).rotation_difference(d.normalized()).to_euler()
    box("frame", "frame", (p0 + p1) / 2, (d.length + 0.01, 0.03, 0.03), rot)

# --- panel plates, instrument bezels, faces and displays
PLATE = 0.004
plates = [
    ("black", (-80.0, -159.0, 160.0, 111.0)),  # up-front controls
    ("dark", (-265.0, -157.0, 56.0, 51.0)),  # left eyebrow: master caution
    ("dark", (-209.0, -157.0, 28.0, 81.0)),  # threat warning prime
    ("black", (-332.0, -100.0, 124.0, 52.0)),  # miscellaneous panel
    ("dark", (217.0, -157.0, 54.0, 56.0)),  # right eyebrow: warning lights
    ("dark", (-750.0, -108.0, 48.0, 40.0)),  # gear lights (left slope)
    ("dark", (-768.0, -66.0, 46.0, 54.0)),  # flaps, brakes and autopilot under them
    ("black", (90.0, -157.0, 126.0, 60.0)),  # data entry display
    ("black", (92.0, -95.0, 124.0, 20.0)),  # the game's keys under it
    ("black", (2210.0, -16.0, 44.0, 46.0)),  # the helmet's symbology knob (right console)
    ("dark", (1146.0, -74.0, 112.0, 75.0)),  # countermeasures (right slope)
    ("black", (1133.0, 19.0, 134.0, 66.0)),  # caution lights under them
    ("black", (-326.0, 14.0, 52.0, 110.0)),  # switches low on the left wing
    ("dark", (-84.0, -46.0, 168.0, 212.0)),  # flight instruments
]
for mat, r in plates:
    panel_box(mat, mat, r, PLATE)
# The AVIONICS POWER panel (`viper::plates`): its plate (the legends its atlas face), a Dzus
# fastener at each corner and three small screws among the switches.
AVIONICS_PLATE = next(f["rect"] for f in layout["faces"] if f["key"] == "Item(ViperPlate(AvionicsPower))")
panel_box("black", "black", AVIONICS_PLATE, PLATE)
ax, ay, aw, ah = AVIONICS_PLATE
for u, v in ((4.5, 4.5), (aw - 4.5, 4.5), (4.5, ah - 4.5), (aw - 4.5, ah - 4.5)):
    fastener(ax + u, ay + v)
for u, v in ((34.9, 31.0), (111.1, 31.0), (94.0, 83.0)):
    screw(ax + u, ay + v)
# The SNSR PWR and the HUD control panels by the pilot's right knee (`viper::plates`).
for key, fasteners, screws in (
    ("SnsrPwr", ((4.5, 21.0), (141.5, 21.0)), ((11.0, 31.8), (131.5, 30.5))),
    ("Hud", ((4.5, 22.0), (4.5, 68.0), (141.8, 33.0), (141.8, 68.0)), ((46.0, 50.0), (106.5, 10.5))),
):
    r = next(f["rect"] for f in layout["faces"] if f["key"] == f"Item(ViperPlate({key}))")
    panel_box("black", "black", r, PLATE)
    for u, v in fasteners:
        fastener(r[0] + u, r[1] + v)
    for u, v in screws:
        screw(r[0] + u, r[1] + v)
# The ELEC and the ENG & JET START panels on the left console (`viper::plates`): their
# fasteners and screws, the bent wires either side of the MAX POWER switch.
for key, fasteners, screws in (
    ("Elec", ((5.0, 9.0), (75.0, 13.9), (7.6, 91.0), (75.0, 91.0)), ((35.2, 28.1), (16.0, 69.0), (21.2, 86.5))),
    ("EngStart", ((5.0, 14.8), (75.0, 14.8), (5.0, 195.0), (75.0, 195.0)), ((39.2, 44.5), (62.4, 106.8), (39.2, 161.6))),
):
    r = next(f["rect"] for f in layout["faces"] if f["key"] == f"Item(ViperPlate({key}))")
    panel_box("black", "black", r, PLATE)
    for u, v in fasteners:
        fastener(r[0] + u, r[1] + v)
    for u, v in screws:
        screw(r[0] + u, r[1] + v)
    if key == "EngStart":
        for u in (22.0, 58.0):
            at = [(u, 178.5, 0.0), (u, 180.0, 0.010), (u, 185.0, 0.014), (u, 193.0, 0.014), (u, 198.0, 0.010), (u, 199.5, 0.0)]
            pts = [point(r[0] + a, r[1] + b, PLATE + d) for a, b, d in at]
            for p0, p1 in zip(pts, pts[1:]):
                turn = Vector((0.0, 0.0, 1.0)).rotation_difference((p1 - p0).normalized()).to_euler()
                box("chrome", "chrome", (p0 + p1) / 2, (0.0018, 0.0018, (p1 - p0).length + 0.0008), turn)
# The ICP's thumbwheels' drums (symbology and brightness left, reticle and contrast right; their
# halves are the controls) and the data control switch's stem among its four caps.
for u in (-77.0, 77.0):
    wheel(u, -118.0, PLATE)
    wheel(u, -84.0, PLATE)
knob(-15.0, -64.5, 0.004, 0.012, offset=PLATE)
# A few switches low on the left of the panel.
for v in (30.0, 56.0, 82.0):
    toggle(-312.0, v, PLATE, up=(v != 56.0))
    toggle(-288.0, v, PLATE, up=(v == 56.0))
knob(-300.0, 108.0, 0.007, 0.012, offset=PLATE)
# A red guard over the top left one, hinged at its top.
mesh_object("red", box_mesh("red", (0.014, 0.012, 0.022), "red", (0.0, -0.006, -0.002)), point(-312.0, 30.0, PLATE), rotation(-312.0))
# Miscellaneous panel: master arm, laser arm and RF switches, the alternate release button;
# the autopilot pitch and roll switches, the advanced mode and TFR buttons.
for u in (-280.0, -258.0, -220.0):
    toggle(u, -84.0, PLATE, up=(u != -220.0))
for u in (-304.0, -282.0):
    toggle(u, -62.0, PLATE, up=(u == -304.0))
for u, v in ((-238.0, -84.0), (-258.0, -62.0), (-236.0, -62.0)):
    mesh_object("dark", cylinder_mesh("dark", 0.005, 0.005, "dark", n=KNOB), point(u, v, PLATE), rotation(u))
# Rims standing out of the panel down the wings' outer edges and along their lower edges.
for s_ in (-1, 1):
    panel_box("dark", "dark", (s_ * (WING - 6.0) - 6.0, TOP + BEVEL, 12.0, WING_BOTTOM - TOP - BEVEL), 0.007)
    panel_box("dark", "dark", (HINGE if s_ > 0 else -WING, WING_BOTTOM - 6.0, WING - HINGE, 6.0), 0.007)
# MFDs: a housing standing out of the well to the bezel's face (BEZEL off the panel), the
# screen back in a black recess; twenty push buttons round it with ridges between them and the
# rocker switches (GAIN, SYM, BRT, CON) at its corners.
BEZEL = 0.006


def frame(mat, outer, inner, d0, d1):
    """A rectangular frame (layout mm, outer and inner rectangles) from d0 to d1 m off the
    panel plane."""
    ox, oy, ow, oh = outer
    ix, iy, iw, ih = inner
    for r in ((ox, oy, ow, iy - oy), (ox, iy + ih, ow, oy + oh - iy - ih), (ox, iy, ix - ox, ih), (ix + iw, iy, ox + ow - ix - iw, ih)):
        plane_box(mat, mat, r, d0, d1)


for key in ("left", "right"):
    x, y, w, h = scr[key]
    wx, wy, ww, wh = wells[key]
    hole = (x - 3.0, y - 3.0, w + 6.0, h + 6.0)
    frame("dark", (wx - 3.0, wy - 3.0, ww + 6.0, wh + 6.0), hole, -0.03, BEZEL - 0.002)
    frame("black", (wx + 1.0, wy + 1.0, ww - 2.0, wh - 2.0), hole, BEZEL - 0.002, BEZEL)
    frame("black", hole, (x - 0.5, y - 0.5, w + 1.0, h + 1.0), -0.006, BEZEL - 0.001)
    for k in range(1, 5):
        for bx in (x - 9.0, x + w + 9.0):
            panel_box("black", "black", (bx - 4.0, y + h * k / 5 - 1.0, 8.0, 2.0), 0.003, 0.0, BEZEL)
        for by in (y - 16.5, y + h + 6.5):
            panel_box("black", "black", (x + w * k / 5 - 1.0, by - 4.0, 2.0, 8.0), 0.003, 0.0, BEZEL)
    for bx in (x - 9.0, x + w + 9.0):
        for by in (y - 16.0, y + h + 16.0):
            panel_box("dark", "dark", (bx - 4.5, by - 6.5, 9.0, 13.0), 0.003, 0.0, BEZEL)
            panel_box("black", "black", (bx - 1.5, by - 5.0, 3.0, 10.0), 0.003, 0.0, BEZEL + 0.003)
# Setting knobs at instrument corners: airspeed and altimeter (index and barometric setting),
# the ADI (pitch trim), the HSI (heading and course) and the clock.
faces = {f["key"]: f["rect"] for f in layout["faces"]}


def corner(r, sx, sy, inset=3.0):
    x, y, w, h = r
    return (x + w - inset if sx > 0 else x + inset, y + h - inset if sy > 0 else y + inset)


for r, sx, sy in (
    (faces["Item(Dial(Airspeed))"], 1, 1),
    (faces["Item(Dial(Altimeter))"], -1, 1),
    (scr["adi"], 1, 1),
    (scr["hsi"], -1, 1),
    (scr["hsi"], 1, 1),
    (faces["Item(Dial(Clock))"], 1, -1),
):
    if instrument_ref.covers(INSTRUMENTS, faces, r):
        continue
    u, v = corner(r, sx, sy)
    knob(u, v, 0.0045, 0.009, "dark", offset=PLATE)
screen("screen_left", scr["left"], -0.004, "trackcam_left")
screen("screen_right", scr["right"], -0.004, "trackcam")
screen("adi", scr["adi"], 0.0, round=True)
screen("hsi", scr["hsi"], 0.0, round=True)
screen("screen_rwr", scr["rwr"], 0.0, round=True)
screen("ded", scr["ded"], PLATE + 0.0005)
for f in layout["faces"]:
    if f["control"] is None and f["key"].startswith("Item(ViperLight(") and f["rect"][0] <= -LEFT_TOP_U:
        (round_light if f["round"] else push_light)(f["rect"], f["key"])
    elif f["control"] is None:
        face(f["key"], f["rect"], PLATE + 0.0005, f["round"])
        if f["key"].startswith("Item(Dial(") and not f["round"] and f["key"] not in INSTRUMENTS:
            # The tapes' black window frames.
            x, y, w, h = f["rect"]
            frame("black", (x - 3.0, y - 3.0, w + 6.0, h + 6.0), (x, y, w, h), 0.0, PLATE + 0.005)
    elif f["kind"] == "osb":
        control(f["key"], f["rect"], BEZEL, f["control"], "osb")
    elif f["kind"] == "wheel":
        # (The throttle's cut-off: on its grip, above the console.)
        hit_area(f["rect"], 0.085 + 0.022 if f["control"] == "Viper(CutOff)" else PLATE, f["control"])
    elif f["kind"] == "switch":
        switch_control(f["key"], f["rect"], PLATE, f["control"])
    elif f["kind"] == "knob":
        knob_control(f["key"], f["rect"], PLATE, f["control"])
    elif f["kind"] == "toggle":
        toggle_control(f["rect"], PLATE, f["control"], f["control"].startswith("Viper(Hud"))
    elif f["kind"] in ("bat", "paddle"):
        steel_control(f["rect"], PLATE, f["control"], f["kind"], f["kind"] == "paddle")
    elif f["kind"] in ("lever", "ball"):
        lever_control(f["rect"], PLATE, f["control"], f["kind"] == "ball")
    elif f["kind"] == "button":
        button_control(f["rect"], PLATE, f["control"])
    elif f["kind"] == "guard":
        guard_control(f["rect"], PLATE, f["control"])
    elif f["kind"] == "pointer":
        pointer_control(f["rect"], PLATE, f["control"], f.get("sweep"), f.get("mount"))
    else:
        control(f["key"], f["rect"], PLATE, f["control"], f["kind"], f["round"])


# --- side console panels: black plates on the consoles' tops round the throttle and the stick,
# with knobs, toggles, red guards and buttons (dressing; none of them is a control)
CONSOLE_FACE = CONSOLE_TOP + 0.004


def fitting(c, p):
    """A console fitting at p (on a panel's top): k / K small / large knob, t / T toggle leaning
    forward / back, g red guard, r red button."""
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


def console_panel(x0, x1, y0, y1, rows, h=0.006):
    """A plate over x0..x1, y0..y1 (m) on a console, its fittings in rows from the front."""
    box("black", "black", ((x0 + x1) / 2, (y0 + y1) / 2, CONSOLE_FACE + h / 2), (x1 - x0, y1 - y0, h))
    for i, row in enumerate(rows):
        y = y1 - (y1 - y0) * (i + 0.5) / len(rows)
        for j, c in enumerate(row):
            fitting(c, Vector((x0 + (x1 - x0) * (j + 0.5) / len(row), y, CONSOLE_FACE + h)))


# (On the left console only: the right one's place aft of the stick has the power panels, the left
# one's inboard behind the throttle the ENG & JET START and the ELEC panels.)
for rows, rect in (
    (["kKk", "tgt"], (-0.352, -0.208, -0.378, -0.262)),  # aft of the ELEC panel
    (["t", "g", "k"], (-0.352, -0.292, -0.257, -0.154)),  # outboard of it
    (["k", "t", "K", "r", "t"], (-0.352, -0.292, -0.150, 0.062)),  # and of the ENG & JET START
    (["k", "t", "r", "k"], (-0.354, -0.320, 0.080, 0.360)),  # outboard of the throttle rails
    (["t", "k", "t"], (-0.242, -0.208, 0.190, 0.360)),  # inboard of them
    (["kk", "tt", "rr", "Kk"], (0.208, 0.260, -0.095, 0.108)),  # inboard of the arm rest
):
    console_panel(*rect, rows)
# Yellow handles on the consoles' inner faces by the pilot's knees (canopy jettison left,
# its emergency release right).
for s, y in ((-1, 0.30), (1, 0.12)):
    x = s * (CONSOLE_X[0] - 0.022)
    box("yellow", "yellow", (x, y, CONSOLE_TOP - 0.075), (0.012, 0.012, 0.08))
    for dz in (-0.03, 0.03):
        box("yellow", "yellow", (s * (CONSOLE_X[0] - 0.011), y, CONSOLE_TOP - 0.075 + dz), (0.022, 0.01, 0.01))

# --- centre pedestal between the legs, under the panel's centre column, and air vents in the
# knee wall either side of it
col = point(0.0, CENTRE_BOTTOM, -0.03, True)
PEDESTAL = 0.06  # half width
front = col.y - 0.004
wall = low.y + 0.08
box("panel_grey", "panel_grey", (0.0, (front + wall + WELL_DEPTH) / 2, (col.z - 1.0) / 2), (2 * PEDESTAL, wall + WELL_DEPTH - front, col.z + 1.0))
# A recessed panel down its face with two knobs and a toggle.
box("dark", "dark", (0.0, front - 0.002, col.z - 0.10), (0.09, 0.004, 0.12))
for z in (-0.06, -0.10):
    mesh_object("metal", cylinder_mesh("metal", 0.008, 0.012, "metal", n=KNOB), (0.0, front - 0.004, col.z + z))
mesh_object("dark", cylinder_mesh("dark", 0.005, 0.004, "dark", n=KNOB), (0.0, front - 0.004, col.z - 0.14))
mesh_object("metal", box_mesh("metal", (0.004, 0.016, 0.004), "metal", (0.0, -0.008, 0.0), Euler((math.radians(-30.0), 0, 0)).to_quaternion()), (0.0, front - 0.007, col.z - 0.14))
for s in (-1, 1):
    x, z = s * (PEDESTAL + LEGS[0]) / 2, (low.z + LEGS[1]) / 2
    box("black", "black", (x, wall - 0.012, z), (0.09, 0.006, 0.05))
    for k in range(3):
        box("dark", "dark", (x, wall - 0.016, z - 0.015 + 0.015 * k), (0.08, 0.004, 0.006))

# --- side stick (right console) and throttle (left console), after the F-16's
# Stick: a base plate and a bellows boot on the console, the pivot above it; a contoured grip
# leaning forward (its centre GRIP_HEIGHT, src/cockpit3d/levers.rs, above the pivot) with the
# trigger and its guard in front, the pinky switch behind, the weapon release (red), trim hat
# and target management switch on top and the display and countermeasures switches under the
# thumb.
# (Far enough aft for the pilot to see the SNSR PWR and HUD panels ahead of it past the grip.)
STICK = Vector((0.28, 0.17, CONSOLE_TOP))
box("dark", "dark", STICK + Vector((0.0, 0.0, 0.006)), (0.10, 0.10, 0.004))
X, Y, Z = Vector((1.0, 0.0, 0.0)), Vector((0.0, 1.0, 0.0)), Vector((0.0, 0.0, 1.0))
boot = [(0.008, 0.042), (0.014, 0.036), (0.019, 0.037), (0.024, 0.029), (0.028, 0.030), (0.033, 0.020), (0.036, 0.014)]
mesh_object("rubber", loft_mesh("rubber", [(STICK + Z * z, X * r, Y * r) for z, r in boot], "rubber", n=12), (0, 0, 0))
stick = empty("stick", STICK + Vector((0.0, 0.0, 0.025)), props={"stick": True})
mesh_object("metal", cylinder_mesh("metal", 0.011, 0.05, "metal", axis="Z"), (0, 0, 0), parent=stick)


def spine(z):
    """The grip's centre line at height z above the pivot, leaning forward."""
    return Vector((0.0, 0.006 + (z - 0.045) * 0.25, z))


# (height, half width, half depth): the neck, the palm swell, the waist and the flared head.
grip = [(0.042, 0.014, 0.016), (0.06, 0.018, 0.022), (0.085, 0.021, 0.026), (0.115, 0.020, 0.025), (0.14, 0.022, 0.028), (0.162, 0.024, 0.031), (0.178, 0.021, 0.027), (0.186, 0.014, 0.018)]
mesh_object("rubber", loft_mesh("rubber", [(spine(z), X * rx, Y * ry) for z, rx, ry in grip], "rubber", n=10), (0, 0, 0), parent=stick)
lean = Euler((math.radians(-14.0), 0.0, 0.0)).to_quaternion()
front = lambda z, d=0.0: spine(z) + Y * (0.026 + d)  # noqa: E731
mesh_object("metal", box_mesh("metal", (0.010, 0.010, 0.026), "metal", front(0.108, 0.004), lean), (0, 0, 0), parent=stick)
# Trigger guard: a bar in front of the trigger on two arms.
mesh_object("metal", box_mesh("metal", (0.006, 0.005, 0.052), "metal", front(0.105, 0.020), lean), (0, 0, 0), parent=stick)
for z in (0.081, 0.13):
    mesh_object("metal", box_mesh("metal", (0.006, 0.022, 0.005), "metal", front(z, 0.008)), (0, 0, 0), parent=stick)
mesh_object("dark", box_mesh("dark", (0.012, 0.010, 0.022), "dark", spine(0.07) - Y * 0.026), (0, 0, 0), parent=stick)
head = spine(0.184)
mesh_object("red", cylinder_mesh("red", 0.0055, 0.008, "red", axis="Z", centre=head + Vector((-0.009, 0.014, -0.004))), (0, 0, 0), parent=stick)
mesh_object("dark", cylinder_mesh("dark", 0.0055, 0.007, "dark", axis="Z", centre=head + Vector((0.007, -0.002, -0.002))), (0, 0, 0), parent=stick)
mesh_object("metal", box_mesh("metal", (0.009, 0.003, 0.003), "metal", head + Vector((0.007, -0.002, 0.006))), (0, 0, 0), parent=stick)
mesh_object("metal", box_mesh("metal", (0.003, 0.009, 0.003), "metal", head + Vector((0.007, -0.002, 0.006))), (0, 0, 0), parent=stick)
mesh_object("dark", box_mesh("dark", (0.010, 0.008, 0.007), "dark", head + Vector((0.010, 0.016, -0.004))), (0, 0, 0), parent=stick)
for z, r in ((0.162, 0.0045), (0.142, 0.004)):
    mesh_object("dark", cylinder_mesh("dark", r, 0.006, "dark", axis="-X", centre=spine(z) - X * 0.021), (0, 0, 0), parent=stick)
# Arm rest behind the stick.
box("cushion", "cushion", (0.31, 0.005, CONSOLE_TOP + 0.015), (0.09, 0.21, 0.03))
# Throttle: two rails in a quadrant along the left console (its cheeks with the idle, military
# and afterburner marks); the handle slides on them from idle (its origin) to full: a slider
# block, a tapered post and the contoured grip across the console sloping up inboard, with the
# cut-off release under its inboard end, the radar cursor and the communications switch on top,
# the antenna elevation wheel and the dogfight switch in front and the speed brake behind.
for x in (-0.294, -0.266):
    box("metal", "metal", (x, 0.21, CONSOLE_TOP + 0.007), (0.005, 0.25, 0.006))
for x in (-0.311, -0.249):
    box("dark", "dark", (x, 0.215, CONSOLE_FACE + 0.012), (0.008, 0.31, 0.024))
for y in (0.125, 0.265, 0.30):
    box("metal", "metal", (-0.311, y, CONSOLE_FACE + 0.0245), (0.009, 0.003, 0.002))
throttle = empty("throttle", (-0.28, 0.125, CONSOLE_TOP + 0.085), props={"throttle": True})
empty("throttle_full", (-0.28, 0.30, CONSOLE_TOP + 0.085), props={"anchor": "throttle_full"})
mesh_object("dark", box_mesh("dark", (0.05, 0.075, 0.03), "dark", (0.0, 0.0, -0.07)), (0, 0, 0), parent=throttle)
mesh_object("metal", loft_mesh("metal", [(Z * -0.056, X * 0.013, Y * 0.017), (Z * -0.012, X * 0.010, Y * 0.012)], "metal"), (0, 0, 0), parent=throttle)
# The grip along x (inboard), its rings (x, half depth, half height), rising inboard.
rings = [(-0.058, 0.012, 0.012), (-0.05, 0.020, 0.018), (-0.025, 0.028, 0.022), (0.01, 0.030, 0.024), (0.04, 0.026, 0.024), (0.056, 0.020, 0.020), (0.063, 0.010, 0.012)]
mid = lambda x: Vector((x, 0.004, 0.004 + x * 0.18))  # noqa: E731
mesh_object("rubber", loft_mesh("rubber", [(mid(x), Y * ry, Z * rz) for x, ry, rz in rings], "rubber", n=10), (0, 0, 0), parent=throttle)
for mat, me in (
    ("dark", cylinder_mesh("dark", 0.006, 0.006, "dark", axis="Z", centre=mid(0.03) + Z * 0.022)),
    ("dark", box_mesh("dark", (0.010, 0.010, 0.007), "dark", mid(0.008) + Vector((0.0, -0.010, 0.024)))),
    ("metal", cylinder_mesh("metal", 0.007, 0.006, "metal", axis="X", centre=mid(0.040) + Vector((0.0, 0.020, 0.010)), n=12)),
    ("dark", box_mesh("dark", (0.008, 0.008, 0.012), "dark", mid(-0.005) + Y * 0.030)),
    ("dark", box_mesh("dark", (0.012, 0.008, 0.008), "dark", mid(0.02) - Y * 0.028)),
    ("metal", box_mesh("metal", (0.014, 0.016, 0.006), "metal", mid(0.05) - Z * 0.020)),
):
    mesh_object(mat, me, (0, 0, 0), parent=throttle)

# --- the kept parts, moved into the F-16's cockpit
objs = {o.name: o for o in root.children}
# Seat back, head rest and rails reclined 15 degrees more (the F-16's 30 degree seat).
hip = Vector((0.0, -0.30, -0.78))
recline = Matrix.Translation(hip) @ Matrix.Rotation(math.radians(15.0), 4, "X") @ Matrix.Translation(-hip)
for o in root.children:
    if o.name.startswith(("seat_95", "cushion_96", "cushion_97", "metal_98", "metal_99")):
        o.matrix_world = recline @ o.matrix_world
# The seat between the consoles (they start CONSOLE_X[0] out, the right one's AVIONICS POWER
# panel beside the seat back): its shell narrowed to their gap, the rails behind it moved in.
for o in root.children:
    if o.name.startswith("seat_95"):
        o.matrix_world = Matrix.Diagonal((0.78, 1.0, 1.0, 1.0)) @ o.matrix_world
    elif o.name.startswith(("metal_98", "metal_99")):
        side = math.copysign(1.0, o.matrix_world.translation.x or sum((o.matrix_world @ v.co).x for v in o.data.vertices))
        o.matrix_world = Matrix.Translation((-side * 0.085, 0.0, 0.0)) @ o.matrix_world
# Target buttons on the left slope, ahead of the throttle, faces up towards the pilot.
for i, n in enumerate(["button_NEAR", "button_NEXT", "button_NONE", "button_WPN", "button_DTL"]):
    o = objs[n]
    col, row = i // 3, i % 3
    # Two columns of three on the lower part of the slope (layout y grows down it).
    u = -700.0 - (-25.0 + 45.0 * col)
    o.location = point(u, 15.0 + 34.0 * row, 0.004)
    o.rotation_quaternion = rotation(u)
# Gear handle on the left slope, right of the gear lights, above the target buttons.
g = objs["control_Action_Gear_.001"]
g.location = point(-672.0, -80.0, 0.002)
g.rotation_quaternion = rotation(-672.0)
# HUD glass: a smaller combiner over the up-front controls (its vertices are absolute).
hud = next(o for o in root.children if o.name.startswith("hud_glass"))
lo = Vector((min(v.co.x for v in hud.data.vertices), 0.0, min(v.co.z for v in hud.data.vertices)))
hi = Vector((max(v.co.x for v in hud.data.vertices), 0.0, max(v.co.z for v in hud.data.vertices)))
for v in hud.data.vertices:
    tx, tz = (v.co.x - lo.x) / (hi.x - lo.x), (v.co.z - lo.z) / (hi.z - lo.z)
    v.co = Vector((-HUD_GLASS[0] + 2 * HUD_GLASS[0] * tx, HUD_Y, HUD_GLASS[1] + (HUD_GLASS[2] - HUD_GLASS[1]) * tz))
# Approach (AOA) indexer left of the HUD: a small live canvas in a dark housing; the
# refuelling / nose wheel steering indexer right of the HUD; flood lamps over the consoles.
mesh_object("approach", quad_mesh("approach", 0.02, 0.056, "approach"), (-0.15, 0.66, -0.09), props={"no_shadow": True})
box("dark", "dark", (-0.15, 0.668, -0.09), (0.028, 0.014, 0.066))
box("dark", "dark", (0.15, 0.665, -0.09), (0.028, 0.014, 0.066))
for z in (-0.073, -0.107):
    mesh_object("black", cylinder_mesh("black", 0.009, 0.003, "black", n=ROUND), (0.15, 0.658, z))
for o in root.children:
    if o.name.startswith("lamp") and abs(o.location.x) > 0.3:
        o.location.x = math.copysign(0.30, o.location.x)

bpy.data.orphans_purge(do_recursive=True)
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
