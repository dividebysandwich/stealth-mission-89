# Builds the Rafale C's cockpit master (assets-src/blend/cockpit_rafale.blend) from the contributed
# cockpit model and the panel layout:
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_rafale.py -- \
#       assets-src/blend/cockpit_rafale_layout.json assets-src/blend/cockpit_rafale.blend
# then tools/models/export.sh cockpit_rafale. The layout JSON is written by
# `UPDATE_LAYOUT=1 cargo test layout_files` from `PanelLayout::rafale`
# (src/cockpit3d/rafale_layout.rs).
#
# The cockpit itself is the contributed model's (assets-src/blend/rafale_cockpit.blend, which
# tools/models/rafale_source.py `--cockpit` makes of the Sketchfab "Rafale Fighter Jet" by
# ALI1388, CC BY 4.0): the tub with its consoles and their switches, the panel with the displays'
# bezels, the coaming with the HUD's frame and the canopy's inner frame with its mirrors, in the
# game's cockpit materials and without the source's pictures; its side stick and its throttle,
# which become the game's levers (the stick tilting about the foot of its column on the right
# console, the throttle sliding THROTTLE_TRAVEL aft from where the model has it, full thrust,
# along the left console); its HUD combiner, which takes the HUD glass's material. Its seat and
# gear handle are left out there.
#
# What the game works is put on it here, from `PanelLayout::rafale`: the layout's millimetres lie
# on the panel's plane (PANEL: the side wings' faces, leaning back), x right of the centre line,
# y down it from its origin; each face is stood on whatever the model has under it, on the
# highest of it, as that surface lies (`seat`): the displays on their glasses (the head-level
# display's in the centre column, well in front of the plane), the caps and lamps on the model's
# lamps and plates. Where the model's own parts are in the way they go first (`CLEAR`: a knob
# where MENU goes, the jettison pushbutton where its stripes go, the knob under the standby
# display where the target buttons go).
#
# From the parts file (cockpit_base.blend, at the F-117A cockpit's size, brought to life size):
# the seat with the ejection handle (leaning back as the Rafale's does, on a pedestal), the gear
# handle beside the model's GEAR lamp, the five target buttons under the standby display, the
# approach indexer on the glare shield left of the HUD and the flood lamps; the HUD glass's
# material.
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
from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import instrument_ref  # noqa: E402

layout_path, out = sys.argv[sys.argv.index("--") + 1:][:2]
layout = json.load(open(layout_path))
INSTRUMENTS = instrument_ref.of_layout(layout)
root = bpy.data.objects["cockpit"]
SOURCE = os.path.join(os.path.dirname(os.path.abspath(layout_path)), "rafale_cockpit.blend")

F117_SCALE = 1.4706
# Segments of the round parts: low-poly.
KNOB = 8

# The panel's plane: its normal towards the pilot (the side wings' faces lean back 16.7
# degrees), the layout's origin on it (on the centre line, at the glare shield's lip's level).
PANEL_N = Vector((0.0, -0.957, 0.288)).normalized()
PANEL_O = Vector((0.0, 0.5776, -0.1943))
RIGHT = Vector((1.0, 0.0, 0.0))
PANEL_UP = PANEL_N.cross(RIGHT).normalized()
if PANEL_UP.z < 0:
    PANEL_UP = -PANEL_UP


def point(u, v, offset=0.0):
    """A panel point: layout millimetres (u right, v down), `offset` m off the plane."""
    return PANEL_O + RIGHT * (u / 1000) - PANEL_UP * (v / 1000) + PANEL_N * offset


def layout_uv(p):
    """A point's layout millimetres and its height off the plane (m)."""
    d = p - PANEL_O
    return d.dot(RIGHT) * 1000, -d.dot(PANEL_UP) * 1000, d.dot(PANEL_N)


# --- the parts file: keep, drop
KEEP = (
    "seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_", "lamp", "hud_glass", "approach",
    "control_Action_Gear_.001", "button_NEAR", "button_NEXT", "button_NONE", "button_WPN", "button_DTL",
)
SEAT = ("seat_", "cushion_", "metal_98", "metal_99", "control_Action_Eject_")
TARGETS = ["button_NEAR", "button_NEXT", "button_NONE", "button_WPN", "button_DTL"]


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


hud = next(o for o in old if o.name.startswith("hud_glass"))
for o in old:
    if o is not hud:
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
    for nd in m.node_tree.nodes if m.node_tree else ():
        if nd.type == "BSDF_PRINCIPLED":
            nd.inputs["Base Color"].default_value = m.diffuse_color
            if roughness is not None:
                nd.inputs["Roughness"].default_value = roughness
    return m


for n, like in (("screen_third", "screen_right"), ("trackcam_third", "trackcam"), ("trackcam_left", "trackcam"),
                ("screen_lmpd", "screen_right"), ("screen_rmpd", "screen_right"),
                ("screen_aux", "screen_right")):
    material(n, like)
coloured("red", "yellow", (0.55, 0.04, 0.03))

# --- the contributed cockpit, its levers and its HUD glass, in this file's materials
with bpy.data.libraries.load(SOURCE) as (src, dst):
    dst.objects = ["rafale_cockpit", "rafale_stick", "rafale_throttle", "rafale_hud_glass"]
shell, stick_mesh, throttle_mesh, hud_source = dst.objects
for o in (shell, stick_mesh, throttle_mesh):
    bpy.context.scene.collection.objects.link(o)
    for slot in o.material_slots:
        name = slot.material.name.split(".")[0]
        own = mats.get(name) if mats.get(name) is not slot.material else None
        if own is None:
            slot.material.name = name + "_source"
            own = material(name, "dark")
        slot.material = own
    o.parent = root
shell.name = "tub"
# The HUD is drawn in the model's combiner.
glass = hud.data.materials[0]
hud.data = hud_source.data
hud.data.materials.clear()
hud.data.materials.append(glass)
hud.location = (0.0, 0.0, 0.0)
hud.rotation_mode = "QUATERNION"
hud.rotation_quaternion = (1.0, 0.0, 0.0, 0.0)

# --- the model's parts in the way of the game's: the loose parts wholly inside a box (layout mm
# x0, y0, x1, y1), no further than CLEAR_DEPTH m off the plane and no larger than the box's
# limit (m), go.
CLEAR = [
    ((-240.0, 48.0, -203.0, 74.0), 0.04),  # a knob where MENU goes
    ((-264.0, 224.0, -218.0, 268.0), 0.05),  # the jettison pushbutton, where its stripes go
    ((204.0, 162.0, 240.0, 194.0), 0.04),  # the knob under the standby display
]
CLEAR_DEPTH = 0.08


def loose_parts(bm):
    seen, parts = set(), []
    for f in bm.faces:
        if f in seen:
            continue
        seen.add(f)
        part, todo = [], [f]
        while todo:
            g = todo.pop()
            part.append(g)
            for e in g.edges:
                for h in e.link_faces:
                    if h not in seen:
                        seen.add(h)
                        todo.append(h)
        parts.append(part)
    return parts


bm = bmesh.new()
bm.from_mesh(shell.data)
gone = []
for part in loose_parts(bm):
    vs = {v for f in part for v in f.verts}
    lo = Vector([min(v.co[i] for v in vs) for i in range(3)])
    hi = Vector([max(v.co[i] for v in vs) for i in range(3)])
    uvd = [layout_uv(v.co) for v in vs]
    for (x0, y0, x1, y1), limit in CLEAR:
        if (hi - lo).length <= limit and all(x0 <= u <= x1 and y0 <= v <= y1 and abs(d) < CLEAR_DEPTH for u, v, d in uvd):
            gone += part
            break
print(f"cleared {len(gone)} faces")
bmesh.ops.delete(bm, geom=gone, context="FACES")
bm.to_mesh(shell.data)
surface = BVHTree.FromBMesh(bm)
bm.free()


# --- where faces stand
class Seat:
    """A point on the model, the surface's normal there (towards the pilot) and the directions
    across and up it."""

    def __init__(self, at, h, n, up):
        self.at, self.h, self.n, self.up = at, h, n, up
        self.rot = Matrix((h, -n, up)).transposed().to_quaternion()

    def point(self, du=0.0, dv=0.0, off=0.0):
        return self.at + self.h * (du / 1000) - self.up * (dv / 1000) + self.n * off


# How far the model can stand out of the plane under a face (m): the head-level display's glass
# stands a good way out of it.
PROUD = (-0.10, 0.30)
REACH = 0.5
# The model's surface under a face is what stands within TOP m of its highest point there.
TOP = 0.003


def seat(r, inset=1.5, step=4.0):
    """The model's surface under the rectangle r (layout mm, less `inset`): the highest of what
    is there, as it lies."""
    x, y, w, h = r
    hits = []
    nu = max(2, int((w - 2 * inset) / step) + 1)
    nv = max(2, int((h - 2 * inset) / step) + 1)
    for i in range(nu):
        for j in range(nv):
            fu, fv = i / (nu - 1) - 0.5, j / (nv - 1) - 0.5
            p = point(x + w / 2 + (w - 2 * inset) * fu, y + h / 2 + (h - 2 * inset) * fv, REACH)
            hit, normal, _, _ = surface.ray_cast(p, -PANEL_N, REACH - PROUD[0])
            if hit is not None and (hit - PANEL_O).dot(PANEL_N) <= PROUD[1]:
                if normal.dot(PANEL_N) < 0:
                    normal = -normal
                hits.append(((hit - PANEL_O).dot(PANEL_N), hit, normal))
    centre = point(x + w / 2, y + h / 2)
    if not hits:
        print("nothing under", r)
        return Seat(centre, RIGHT, PANEL_N, PANEL_UP)
    top = max(d for d, _, _ in hits)
    layer = [(q, m) for d, q, m in hits if d >= top - TOP]
    normal = sum((m for _, m in layer), Vector()).normalized()
    if normal.dot(PANEL_N) < 0.7:
        normal = PANEL_N
    mid = sum((q for q, _ in layer), Vector()) / len(layer)
    at = centre + PANEL_N * ((mid - centre).dot(normal) / PANEL_N.dot(normal))
    across = (RIGHT - normal * RIGHT.dot(normal)).normalized()
    upward = normal.cross(across)
    return Seat(at, across, normal, upward if upward.dot(PANEL_UP) > 0 else -upward)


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


def box(name, mat, centre, size, rot=Euler((0, 0, 0)), parent=root):
    return mesh_object(name, box_mesh(name, size, mat), centre, rot, parent=parent)


LIFT = 0.0015  # a face, a display over the model's surface
PLATE = 0.003  # the lamps' and stripes' plates


def face(key, r, at, off):
    """An atlas face the size of the rectangle r at `at` (a library instrument in its place)."""
    x, y, w, h = r
    if key in INSTRUMENTS:
        model = INSTRUMENTS[key]
        o = empty("instrument", at.point(off=off), at.rot, props=instrument_ref.props(key, model))
        o.scale = instrument_ref.scale3(model, w, h, key)
        return
    props = {"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True}
    mesh_object("atlas", quad_mesh("atlas", w / 1000, h / 1000, "atlas"), at.point(off=off), at.rot, props=props)


def control(key, r, at, effect, kind):
    """A push button: origin on the surface, its face 6 mm out; a dark cap body under the face
    and a highlight frame."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    height, travel = 0.006, 0.004
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, at.point(), at.rot, props={"control": effect, "kind": kind, "half": [hw, hh], "height": height, "travel": travel})
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    mesh_object("dark", box_mesh("dark", (2 * hw, height - 0.0004, 2 * hh), "dark", (0, -(height - 0.0004) / 2, 0)), (0, 0, 0), parent=moving)
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.002
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -height, cz), parent=hl, props={"no_shadow": True})


def screen(mat, r, behind=None):
    """A display over the rectangle r on the model's glass under it; the tracking camera's
    picture just behind it."""
    if instrument_ref.screen(lambda key, rr: face(key, rr, seat(rr), LIFT), mat, r):
        return
    x, y, w, h = r
    at = seat(r, inset=2.0)
    mesh_object(mat, quad_mesh(mat, w / 1000, h / 1000, mat), at.point(off=2 * LIFT), at.rot, props={"no_shadow": True})
    if behind:
        mesh_object(behind, quad_mesh(behind, w / 1000, h / 1000, behind), at.point(off=LIFT), at.rot, props={"no_shadow": True})
    print(f"{mat}: {w:.1f} x {h:.1f} mm at {tuple(round(c, 3) for c in at.at)}")


# The head-level display: its lens's faces in the hood, `LENS_DEPTH` m in front of the plane
# (the hood's rim 20 mm before it), copied just over it: the game draws its picture collimated
# through it (`cockpit3d::model`, the hood's walls cutting it off as the head moves).
LENS_DEPTH = (0.140, 0.153)
# (Not the slivers in the hood's corners.)
LENS_MIN_AREA = 1e-4


def lens(mat, r, behind=None, margin=6.0):
    x, y, w, h = r
    me = shell.data
    tris = []
    for p in me.polygons:
        u, v, d = layout_uv(p.center)
        if (x - margin < u < x + w + margin and y - margin < v < y + h + margin and LENS_DEPTH[0] < d < LENS_DEPTH[1]
                and p.normal.dot(PANEL_N) > 0.85 and p.area > LENS_MIN_AREA):
            tris.append([me.vertices[i].co.copy() for i in p.vertices])
    for name, off in ((mat, 2 * LIFT), (behind, LIFT)):
        if name is None:
            continue
        m = bpy.data.meshes.new(name)
        verts = [q + PANEL_N * off for t in tris for q in t]
        m.from_pydata(verts, [], [tuple(range(3 * k, 3 * k + 3)) for k in range(len(tris))])
        m.materials.append(mats[name])
        mesh_object(name, m, (0.0, 0.0, 0.0), props={"no_shadow": True})
    pts = [layout_uv(q) for t in tris for q in t]
    print(f"{mat}: the lens, {len(tris)} faces, {min(p[0] for p in pts):.1f}..{max(p[0] for p in pts):.1f} x "
          f"{min(p[1] for p in pts):.1f}..{max(p[1] for p in pts):.1f} mm")


# --- displays
scr = layout["screens"]
screen("screen_left", scr["left"], "trackcam_left")
screen("screen_right", scr["right"], "trackcam")
lens("screen_third", scr["third"], "trackcam_third")
screen("adi", scr["adi"])
screen("screen_lmpd", scr["lmpd"])
screen("screen_rmpd", scr["rmpd"])
screen("screen_aux", scr["aux"])

# --- faces and caps; the glare shield's lamps and JETTISON's stripes on black plates
for f in layout["faces"]:
    key, r = f["key"], f["rect"]
    x, y, w, h = r
    at = seat(r)
    if key.startswith(("Item(Lamp(", "Item(Hazard", "Item(GearLights", 'Item(Label("NVG"')):
        box("black", "black", at.point(off=PLATE / 2), (w / 1000 + 0.003, PLATE, h / 1000 + 0.003), at.rot)
        off = PLATE
    else:
        off = 0.0
    if f["control"] is None:
        face(key, r, at, off + LIFT)
    else:
        at.at = at.point(off=off)
        control(key, r, at, f["control"], f["kind"])

# --- the side stick: the model's, tilting about the foot of its column on the right console
# (well off the centre line: the game moves it by the controller's tilt)
grip = max(v.co.z for v in stick_mesh.data.vertices) - 0.07
stick = empty("stick", stick_mesh.location.copy(), props={"stick": True, "grip": grip})
stick_mesh.name = "stick_grip"
stick_mesh.parent = stick
stick_mesh.location = (0.0, 0.0, 0.0)

# --- the throttle: the model's grip on its block, at full thrust where the model has it, idle
# THROTTLE_TRAVEL aft along the left console; a dark slot under its path
THROTTLE_TRAVEL = 0.16
full = throttle_mesh.location.copy()
idle = full - Vector((0.0, THROTTLE_TRAVEL, 0.0))
throttle = empty("throttle", idle, props={"throttle": True})
empty("throttle_full", full, props={"anchor": "throttle_full"})
throttle_mesh.name = "throttle_grip"
throttle_mesh.parent = throttle
throttle_mesh.location = (0.0, 0.0, 0.0)
# Its track: a dark block on the console under the block's path, up to its foot.
TRACK_W = 0.05
lo_y = idle.y - 0.05
deck = min(surface.ray_cast(Vector((full.x, y, full.z - 0.01)), Vector((0.0, 0.0, -1.0)), 0.3)[0].z
           for y in (lo_y, (lo_y + full.y) / 2, full.y))
box("dark", "dark", (full.x, (lo_y + full.y) / 2, (deck + full.z) / 2 - 0.002), (TRACK_W, full.y - lo_y, full.z - deck - 0.004))
box("black", "black", (full.x, (lo_y + full.y) / 2, full.z - 0.0035), (0.012, full.y - lo_y, 0.002))
print("throttle track on the console at z", round(deck, 3))

# --- the seat: the parts file's, leaning back SEAT_RECLINE degrees as the Rafale's does, its
# cushion's top at SEAT_TOP, its back's front HEAD_REST m behind the eye at the eye's height; on
# a pedestal down to the floor
SEAT_RECLINE = 18.0
SEAT_TOP = -0.52
HEAD_REST = 0.16
FLOOR = -0.77
seat_parts = [o for o in old if o.name.startswith(SEAT)]
pivot = empty("seat", (0.0, 0.0, 0.0))
for o in seat_parts:
    o.parent = pivot
pivot.rotation_mode = "XYZ"
pivot.rotation_euler = (math.radians(SEAT_RECLINE), 0.0, 0.0)
bpy.context.view_layer.update()


def world_points(names):
    return [o.matrix_world @ v.co for o in seat_parts if o.type == "MESH" and o.name.startswith(names) for v in o.data.vertices]


cushion = min((o for o in seat_parts if o.name.startswith("cushion_")), key=lambda o: o.matrix_world.translation.z)
cushion_top = max((cushion.matrix_world @ v.co).z for v in cushion.data.vertices)
back = [p for p in world_points(("cushion_", "seat_")) if abs(p.z - (cushion_top + 0.5)) < 0.05 and abs(p.x) < 0.1]
back_front = max(p.y for p in back) if back else -0.2
pivot.location = Vector((0.0, -HEAD_REST - back_front, SEAT_TOP - cushion_top))
bpy.context.view_layer.update()
bottom = min(p.z for p in world_points(("seat_", "cushion_", "metal_")))
mid_y = sum(p.y for p in world_points(("seat_",))) / max(1, len(world_points(("seat_",))))
if bottom > FLOOR:
    box("dark", "dark", (0.0, mid_y, (bottom + FLOOR) / 2), (0.34, 0.36, bottom - FLOOR))
# (Back on the root, where the pivot put them.)
for o in seat_parts:
    m = o.matrix_world.copy()
    o.parent = root
    o.matrix_world = m
seat_at = pivot.location.copy()
bpy.data.objects.remove(pivot)

# --- the target buttons under the standby display, two rows; the gear handle by the GEAR lamp
for i, n_ in enumerate(TARGETS):
    o = objs[n_]
    u = 226.0 + 25.0 * (i % 3)
    v = 172.0 + 18.0 * (i // 3)
    at = seat((u - 11.0, v - 7.0, 22.0, 14.0))
    o.location = at.point(off=0.001)
    o.rotation_mode = "QUATERNION"
    o.rotation_quaternion = at.rot
    print(n_, "half", list(o["half"]))
GEAR = (-232.5, 292.0)
g = objs["control_Action_Gear_.001"]
at = seat((GEAR[0] - 8.0, GEAR[1] - 8.0, 16.0, 16.0))
g.location = at.point(off=0.002)
g.rotation_mode = "QUATERNION"
g.rotation_quaternion = at.rot

# --- the approach indexer on the glare shield left of the HUD, in a housing
ind = next(o for o in old if o.name.startswith("approach"))
INDEXER = Vector((-0.125, 0.645))
HOUSING = (0.030, 0.012, 0.070)
# (Down from under the canopy's arch.)
shield = surface.ray_cast(Vector((INDEXER.x, INDEXER.y, -0.02)), Vector((0.0, 0.0, -1.0)), 1.0)[0]
print("glare shield under the indexer at", shield)
ind.location = Vector((INDEXER.x, INDEXER.y, shield.z + HOUSING[2] / 2))
ind.rotation_mode = "QUATERNION"
ind.rotation_quaternion = (1.0, 0.0, 0.0, 0.0)
box("dark", "dark", ind.location + Vector((0.0, 0.008, 0.0)), HOUSING)

# --- flood lamps inside the tub
for o in old:
    if o.name.startswith("lamp"):
        print("lamp", o.name, tuple(round(c, 3) for c in o.location))

bpy.data.orphans_purge(do_recursive=True)
bpy.context.view_layer.update()
tris = sum(len(p.vertices) - 2 for o in bpy.data.objects if o.type == "MESH" for p in o.data.polygons)
print(f"throttle {idle} -> {full}; stick {stick.location} grip {grip:.3f}; seat at {seat_at}; {tris} triangles")
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
