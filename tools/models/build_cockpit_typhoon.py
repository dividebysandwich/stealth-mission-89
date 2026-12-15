# Builds the Eurofighter Typhoon's cockpit master (assets-src/blend/cockpit_typhoon.blend) from the
# free model's cockpit and the panel layout:
#   blender -b assets-src/blend/cockpit_base.blend --python-exit-code 1 \
#       --python tools/models/build_cockpit_typhoon.py -- \
#       assets-src/blend/cockpit_typhoon_layout.json assets-src/blend/cockpit_typhoon.blend
# then tools/models/export.sh cockpit_typhoon. The layout JSON is written by
# `UPDATE_LAYOUT=1 cargo test layout_files` from `PanelLayout::typhoon`
# (src/cockpit3d/typhoon_layout.rs).
#
# The cockpit itself is the free model's (assets-src/blend/typhoon_cockpit.blend, which
# tools/models/typhoon_source.py `--cockpit` makes of its Cockpit object): the tub, the panel,
# the consoles, the seat and the canopy's arch, low-poly, in flat paints of its picture's
# colours (no picture); its centre stick and its throttles, which become the game's levers (the
# stick tilting about its foot, which is on the centre line, so VR moves it by the hand, set
# STICK_DROP lower than the model has it; the throttles sliding THROTTLE_TRAVEL aft from
# THROTTLE_FORWARD in front of where the model has them, full thrust); its HUD combiner, which
# takes the HUD glass's material; its gear lever on the lower panel below the keypad (a hex
# wheel on an axle across, on a shaft out of a hex collar), whose wheel and shaft become the
# game's gear lever, leaning about where the shaft leaves the collar.
#
# Modelled here where the picture had them: the bezels of the three MHDDs (their keys on them,
# a knob at each lower corner), of the up-front display, the engine panel and the standby
# attitude display, the plate of the HUD's keys, on the model's own blocks either side the
# radios' and small displays with a knob by the keypad and the TACAN and identification panel's
# displays (the TACAN channel, the data link's nets, the three tall NIS, IFF and XPDR columns),
# and the dedicated warning panel's housing on the right console.
#
# What the game works is put on it here: every face of the layout (the MHDDs' keys and the
# panel's, `Key::survey`) and every display stands where the source step's survey of the
# model's picture found it (an empty `key_<name>` or `screen_<role>` in its frame: local -Y out
# of the face, Z up it, its size), just over the model's surface; the layout's millimetres only
# give their sizes. The keys are caps (the pushable ones controls) standing out of the panel.
#
# From the parts file (cockpit_base.blend, at the F-117A cockpit's size, brought to life size):
# the ejection handle on the model's seat, the gear lever's control (its own parts dropped for
# the model's lever), the flood lamps; the HUD glass's material. (No approach indexer: the
# Typhoon has none.)
#
# Blender frame: eye at the origin, x right, y forward, z up, metres.
import json
import math
import os
import re
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree

layout_path, out = sys.argv[sys.argv.index("--") + 1:][:2]
layout = json.load(open(layout_path))
root = bpy.data.objects["cockpit"]
SOURCE = os.path.join(os.path.dirname(os.path.abspath(layout_path)), "typhoon_cockpit.blend")

F117_SCALE = 1.4706

# --- the parts file: keep, drop
KEEP = ("control_Action_Eject_", "lamp", "hud_glass", "control_Action_Gear_.001")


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


hud = next(o for o in old if o.name.startswith("hud_glass"))
for o in old:
    if o is not hud:
        scale(o, 1.0 / F117_SCALE)
objs = {o.name: o for o in root.children}
mats = bpy.data.materials


def material(name, like):
    m = mats.get(name)
    if m is None:
        m = mats[like].copy()
        m.name = name
    return m


material("screen_aux", "screen_right")


def coloured(name, like, rgb, roughness=None):
    """A material of its own colour (sRGB): the game takes its look from the model."""
    m = material(name, like)
    lin = tuple(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb)
    m.diffuse_color = (*lin, 1.0)
    for nd in m.node_tree.nodes if m.node_tree else ():
        if nd.type == "BSDF_PRINCIPLED":
            nd.inputs["Base Color"].default_value = m.diffuse_color
            if roughness is not None:
                nd.inputs["Roughness"].default_value = roughness
    return m


# The bezels' and plates' near black.
coloured("typhoon_bezel", "dark", (0.07, 0.072, 0.075), 0.7)

# --- the free model's cockpit, its levers, its combiner and the survey
with bpy.data.libraries.load(SOURCE) as (src, dst):
    dst.objects = [n for n in src.objects]
loaded = {o.name: o for o in dst.objects if o is not None}
shell = loaded["typhoon_cockpit"]
stick_mesh, throttle_mesh, hud_source = loaded["typhoon_stick"], loaded["typhoon_throttle"], loaded["typhoon_hud_glass"]
for o in (shell, stick_mesh, throttle_mesh):
    bpy.context.scene.collection.objects.link(o)
    o.parent = root
    # The source's paints, but the game's own where it has one (its yellow); the levers black.
    for slot in o.material_slots:
        name = slot.material.name.split(".")[0]
        if o is not shell:
            slot.material = mats["dark"]
        elif name in mats and mats[name] is not slot.material:
            slot.material = mats[name]
shell.name = "tub"

# --- the model's gear lever, on the lower panel below the keypad: its wheel and shaft (loose
# parts, found by their middles) out of the tub, under the gear lever's moving part (the collar
# they stand out of stays); the lever's axis out of the shaft's end, its pivot where the axis
# through the wheel meets the collar.
GEAR_WHEEL, GEAR_SHAFT = Vector((-0.3284, 0.4753, -0.5599)), Vector((-0.3321, 0.4955, -0.5751))


def gear_lever(bm):
    """The lever's faces in the shell's bmesh, the wheel's, and the lever's axis."""
    found = {}
    seen = set()
    for f in bm.faces:
        if f in seen:
            continue
        isl, todo = {f}, [f]
        while todo:
            for e in todo.pop().edges:
                for y in e.link_faces:
                    if y not in isl:
                        isl.add(y)
                        todo.append(y)
        seen |= isl
        vs = {v for y in isl for v in y.verts}
        mid = sum((v.co for v in vs), Vector()) / len(vs)
        for name, at in (("wheel", GEAR_WHEEL), ("shaft", GEAR_SHAFT)):
            if (mid - at).length < 0.004:
                if name in found:
                    raise SystemExit(f"gear lever: two parts at its {name}")
                found[name] = isl
    if len(found) != 2:
        raise SystemExit(f"gear lever: found only {sorted(found)}")
    # (The shaft's end: its largest face looking aft.)
    end = max((f for f in found["shaft"] if f.normal.y < 0.0), key=lambda f: f.calc_area())
    return found["wheel"] | found["shaft"], found["wheel"], end.normal.normalized()


# The lever alone (the shell's materials), then the shell without it.
lever_me = shell.data.copy()
lever_me.name = "typhoon_gear_lever"
lb = bmesh.new()
lb.from_mesh(lever_me)
lever_faces, wheel, axis = gear_lever(lb)
wheel_verts = [v.co.copy() for v in {v for f in wheel for v in f.verts}]
wheel_mid = sum(wheel_verts, Vector()) / len(wheel_verts)
bmesh.ops.delete(lb, geom=[f for f in lb.faces if f not in lever_faces], context="FACES")
bmesh.ops.delete(lb, geom=[v for v in lb.verts if not v.link_faces], context="VERTS")
gm = bmesh.new()
gm.from_mesh(shell.data)
bmesh.ops.delete(gm, geom=list(gear_lever(gm)[0]), context="FACES")
bmesh.ops.delete(gm, geom=[v for v in gm.verts if not v.link_faces], context="VERTS")
gm.to_mesh(shell.data)
pivot = BVHTree.FromBMesh(gm).ray_cast(wheel_mid, -axis, 0.1)[0]
gm.free()
if pivot is None:
    raise SystemExit("gear lever: no collar behind it")
# The control's frame: -Y out along the lever, Z up, X across (the lean's axis).
g = objs["control_Action_Gear_.001"]
g_up = (Vector((0.0, 0.0, 1.0)) - axis * axis.z).normalized()
g_rot = Matrix(((-axis).cross(g_up), -axis, g_up)).transposed()
g.location = pivot
g.rotation_mode = "QUATERNION"
g.rotation_quaternion = g_rot.to_quaternion()
to_lever = g_rot.to_4x4().inverted() @ Matrix.Translation(-pivot)
lb.transform(to_lever)
lb.to_mesh(lever_me)
lb.free()
moving = next(c for c in g.children if c.get("moving"))
highlight = next(c for c in moving.children if c.get("highlight"))
for c in [c for c in moving.children if c is not highlight]:
    drop(c)
lever_obj = bpy.data.objects.new("typhoon_gear_lever", lever_me)
bpy.context.scene.collection.objects.link(lever_obj)
lever_obj.parent = moving
# The touch face: round the wheel seen along the lever, 3 mm larger; the highlight frame round
# it, its bars 2 mm wide (their mesh is at the parts file's size: scaled by what it is).
wheel_local = [to_lever @ v for v in wheel_verts]
g["height"] = max(-v.co.y for v in lever_me.vertices)
half = [max(abs(v.x) for v in wheel_local) + 0.003, max(abs(v.z) for v in wheel_local) + 0.003]
g["half"] = half
t = 0.001
bars = list(highlight.children)
if len(bars) != 4:
    raise SystemExit(f"gear lever: {len(bars)} highlight bars, not 4")
highlight.location = (0.0, 0.0, 0.0)
for o in bars:
    x, _, z = o.location
    size = [max(v.co[k] for v in o.data.vertices) - min(v.co[k] for v in o.data.vertices) for k in range(3)]
    if abs(z) > abs(x):  # top or bottom
        o.location = (0.0, -g["height"] - t, math.copysign(half[1], z))
        want = (2 * half[0] + 4 * t, 0.001, 2 * t)
    else:
        o.location = (math.copysign(half[0], x), -g["height"] - t, 0.0)
        want = (2 * t, 0.001, 2 * half[1] - 2 * t)
    o.scale = [w / d for w, d in zip(want, size)]
print("gear lever at", tuple(round(c, 4) for c in pivot), "axis", tuple(round(c, 3) for c in axis),
      "height", round(g["height"], 4), "half", [round(h, 4) for h in half])
glass = hud.data.materials[0]
hud.data = hud_source.data
hud.data.materials.clear()
hud.data.materials.append(glass)
hud.location = (0.0, 0.0, 0.0)
hud.rotation_mode = "QUATERNION"
hud.rotation_quaternion = (1.0, 0.0, 0.0, 0.0)
survey = {n: o for n, o in loaded.items() if o.type == "EMPTY" and "w" in o.keys()}
print(len(survey), "surveyed keys and displays")
bm = bmesh.new()
bm.from_mesh(shell.data)
surface = BVHTree.FromBMesh(bm)
# (The shell's faces' corners, by the tree's indices: `edge_aligned`.)
bm.faces.ensure_lookup_table()
shell_tree = surface
shell_faces = [[v.co.copy() for v in f.verts] for f in bm.faces]
bm.free()


class Frame:
    """A surveyed place: its middle, the directions across (h) and up its face, the normal
    towards the pilot (n)."""

    def __init__(self, o):
        # (Appended and not in the scene: their own transform, they have no parent.)
        m = o.matrix_basis.to_3x3()
        self.at = o.matrix_basis.translation.copy()
        self.h, self.n, self.up = m.col[0].normalized(), -m.col[1].normalized(), m.col[2].normalized()
        self.w, self.ht = o["w"], o["h"]
        self.rot = Matrix((self.h, -self.n, self.up)).transposed().to_quaternion()

    def point(self, du=0.0, dv=0.0, off=0.0):
        return self.at + self.h * (du / 1000) - self.up * (dv / 1000) + self.n * off


def edge_aligned(f):
    """`f` turned in its face's plane so its up runs along the model's edge nearest that way
    on the face under it (a panel's side): the picture is a little skewed against them."""
    hit = shell_tree.find_nearest(f.at)
    face = shell_faces[hit[2]]
    edges = [(face[(i + 1) % len(face)] - face[i]).normalized() for i in range(len(face))]
    up = max(edges, key=lambda e: abs(e.dot(f.up)))
    up = up if up.dot(f.up) > 0 else -up
    f.up = (up - f.n * up.dot(f.n)).normalized()
    f.h = f.up.cross(f.n)
    f.rot = Matrix((f.h, -f.n, f.up)).transposed().to_quaternion()
    return f


def frame(name):
    f = Frame(survey[name])
    # The TACAN and identification panel's displays square to its edges; its three columns in
    # the middle one's frame, at its height, so their windows' rows line up across the panel.
    if name.startswith("key_tac_"):
        edge_aligned(f)
    if name in ("key_tac_s1", "key_tac_s3"):
        ref = edge_aligned(Frame(survey["key_tac_s2"]))
        d = f.at - ref.at
        f.at = ref.at + ref.h * d.dot(ref.h) + ref.n * d.dot(ref.n)
        f.h, f.n, f.up, f.rot = ref.h, ref.n, ref.up, ref.rot
    return f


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
# A key's cap: how far its face stands out of the panel, how far it travels in.
KEY_HEIGHT, KEY_TRAVEL = 0.004, 0.003


def face(key, r, at, off, cut=False):
    """An atlas face the size of the rectangle r at `at`; `cut`: see-through where the atlas
    has index 0 (the face cut to its picture's shape)."""
    x, y, w, h = r
    props = {"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True}
    if cut:
        props["atlas_cut"] = True
    mesh_object("atlas", quad_mesh("atlas", w / 1000, h / 1000, "atlas"), at.point(off=off), at.rot, props=props)


def control(key, r, at, effect, kind, base=0.0):
    """A key: origin on the surface (`base` m out of it: on a bezel), its face KEY_HEIGHT out;
    a dark cap body under the face and a highlight frame."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    height, travel = KEY_HEIGHT, KEY_TRAVEL
    name = "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)
    c = empty(name, at.point(off=base), at.rot, props={"control": effect, "kind": kind, "half": [hw, hh], "height": height, "travel": travel})
    moving = empty("moving", (0, 0, 0), parent=c, props={"moving": True})
    mesh_object("atlas", quad_mesh("atlas", 2 * hw, 2 * hh, "atlas", -height), (0, 0, 0), parent=moving, props={"atlas_face": key, "atlas_uv": [0.0, 0.0, 1.0, 1.0], "no_shadow": True})
    mesh_object("dark", box_mesh("dark", (2 * hw, height - 0.0004, 2 * hh), "dark", (0, -(height - 0.0004) / 2, 0)), (0, 0, 0), parent=moving)
    hl = empty("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    t = 0.0015
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        mesh_object("highlight", box_mesh("highlight", (sx, t, sz), "highlight"), (cx, -height, cz), parent=hl, props={"no_shadow": True})


def survey_name(key):
    """The survey's name of a layout face (`Key::survey` in src/typhoon/keys.rs)."""
    if key.startswith("Item(Lamp(Mw,"):
        return "key_mc"
    m = re.fullmatch(r"Item\(Typhoon\((.*)\)\)", key)
    if not m:
        return None
    k = m.group(1)
    mm = re.fullmatch(r"Mhdd\((\w+), (\d+)\)", k)
    if mm:
        side = {"Left": "l", "Third": "c", "Right": "r"}[mm.group(1)]
        return f"key_mhdd_{side}_{mm.group(2)}"
    if k == "Tacan":
        return "key_tac_disp"
    if k == "MidsNet":
        return "key_tac_win"
    mm = re.fullmatch(r"Ident\((\d+)\)", k)
    if mm:
        return f"key_tac_s{int(mm.group(1)) + 1}"
    mm = re.fullmatch(r"(Hud|Ufd|Pad|Rwr)\((\d+)\)", k)
    if mm:
        n = int(mm.group(2))
        kind = mm.group(1)
        if kind == "Ufd":
            n = n + 3 if n < 3 else n - 3
        elif kind == "Pad":
            n = (n % 4) * 5 + n // 4
        return f"key_{kind.lower()}_{n}"
    return "key_" + k.lower()


# The MHDDs' page's shape (`mfd::HIRES`): the tracking camera's picture only behind it.
PAGE_ASPECT = 4.0 / 3.0


def screen(mat, role, behind=None):
    """A display over its glass in the model's picture; the tracking camera's picture just
    behind its page."""
    at = frame("screen_" + role)
    w, h = at.w, at.ht
    mesh_object(mat, quad_mesh(mat, w, h, mat), at.point(off=2 * LIFT), at.rot, props={"no_shadow": True})
    if behind:
        ph = min(h, w / PAGE_ASPECT)
        mesh_object(behind, quad_mesh(behind, w, ph, behind), at.point(off=LIFT), at.rot, props={"no_shadow": True})
    print(f"{mat}: {w * 1000:.1f} x {h * 1000:.1f} mm at {tuple(round(c, 3) for c in at.at)}")


# --- displays
screen("screen_left", "left", "trackcam_left")
screen("screen_right", "right", "trackcam")
screen("screen_third", "third", "trackcam_third")
screen("adi", "adi")
screen("ded", "ded")
screen("screen_aux", "aux")


# --- bezels and plates
def extent(ref, frames):
    """The rectangle (u0, v0, u1, v1: m across and up `ref`'s face from its middle) that holds
    `frames`."""
    us, vs = [], []
    for f in frames:
        d = f.at - ref.at
        cu, cv = d.dot(ref.h), d.dot(ref.up)
        hu = abs(f.h.dot(ref.h)) * f.w / 2 + abs(f.up.dot(ref.h)) * f.ht / 2
        hv = abs(f.h.dot(ref.up)) * f.w / 2 + abs(f.up.dot(ref.up)) * f.ht / 2
        us += [cu - hu, cu + hu]
        vs += [cv - hv, cv + hv]
    return min(us), min(vs), max(us), max(vs)


def slab(ref, u0, v0, u1, v1, thick, mat):
    """A box over (u0, v0)..(u1, v1) of `ref`'s face, `thick` out of it."""
    cu, cv = (u0 + u1) / 2, (v0 + v1) / 2
    centre = ref.at + ref.h * cu + ref.up * cv + ref.n * (thick / 2)
    box("bezel", mat, centre, (u1 - u0, thick, v1 - v0), ref.rot)


def bezel(names, hole=None, margin=0.006, thick=0.005, mat="typhoon_bezel"):
    """A bezel or plate on the face of the first of `names` round all of them (surveyed keys and
    displays), `margin` past them and `thick` out of the surface; open over `hole` (a display's
    survey name, sunk the bezel's depth). Returns the frame and the rectangle."""
    frames = [frame(n) for n in names]
    ref = frames[0]
    u0, v0, u1, v1 = extent(ref, frames)
    u0, v0, u1, v1 = u0 - margin, v0 - margin, u1 + margin, v1 + margin
    if hole is None:
        slab(ref, u0, v0, u1, v1, thick, mat)
    else:
        h0, g0, h1, g1 = extent(ref, [frame(hole)])
        slab(ref, u0, v0, u1, g0, thick, mat)
        slab(ref, u0, g1, u1, v1, thick, mat)
        slab(ref, u0, g0, h0, g1, thick, mat)
        slab(ref, h1, g0, u1, g1, thick, mat)
    for n in names:
        if n != hole:
            RAISED[n] = thick
    return ref, (u0, v0, u1, v1)


def knob(ref, u, v, base, r, h, mat="black", sides=12):
    """A round knob standing `h` out of `ref`'s face at (u, v), on `base`."""
    me = bpy.data.meshes.new("knob")
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=sides, radius1=r, radius2=r * 0.9, depth=h,
                          matrix=Matrix.Translation((0.0, 0.0, h / 2)))
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats[mat])
    at = ref.at + ref.h * u + ref.up * v + ref.n * base
    # (The cone along local z: turned to stand along the face's normal.)
    rot = ref.n.to_track_quat("Z", "Y")
    mesh_object("knob", me, at, rot)


# How far each surveyed key or display stands on a bezel (m); the rest on the model's surface.
RAISED = {}
MHDD_THICK = 0.005
for side, role in (("l", "left"), ("c", "third"), ("r", "right")):
    keys = [f"key_mhdd_{side}_{k}" for k in range(17)]
    ref, (u0, v0, u1, v1) = bezel(["screen_" + role] + keys, hole="screen_" + role, margin=0.007,
                                  thick=MHDD_THICK)
    # The brightness and contrast knobs at its lower corners, clear of the keys.
    for u in (u0 + 0.011, u1 - 0.011):
        knob(ref, u, v0 + 0.011, MHDD_THICK, 0.006, 0.007)
# The up-front display with its keys either side; the HUD's keys over it; the engine panel.
bezel(["screen_ded"] + [f"key_ufd_{k}" for k in range(6)], hole="screen_ded", margin=0.005)
bezel([f"key_hud_{k}" for k in range(5)], margin=0.004, thick=0.004)
bezel(["screen_aux"], hole="screen_aux", margin=0.005)
# The standby attitude display (the master modes', the helmet's and the flaps' keys beside it
# stand on the panel: a plate round them all would overhang its top edge).
bezel(["screen_adi"], hole="screen_adi", margin=0.004)
# The keypad's block (the model's own, leaning in): a knob by the small displays.
k = frame("key_radio_knob")
knob(k, 0.0, 0.0, 0.0, 0.0065, 0.010)
# The dedicated warning panel's housing on the right console.
bezel(["key_dwp"], hole="key_dwp", margin=0.006, thick=0.006)

# --- the keys: caps (controls where they work something), faces where not; the small
# displays' faces flush in their bezels or on their plates
DISPLAYS = ("Radio", "Baro", "Cmc", "Tacan", "MidsNet", "Ident(", "Dwp")
placed = 0
for f in layout["faces"]:
    key, r = f["key"], f["rect"]
    name = survey_name(key)
    if name is None or name not in survey:
        print("no survey for", key)
        continue
    at = frame(name)
    base = RAISED.get(name, 0.0)
    if any(f"Typhoon({d}" in key for d in DISPLAYS):
        # (The warning panel sunk in its housing like a screen; the identification columns cut
        # to their stepped windows and legends.)
        face(key, r, at, base + 2 * LIFT, cut="Typhoon(Ident(" in key)
    elif f["control"] is None:
        # A key that works nothing: its face on a cap's height all the same.
        box("dark", "dark", at.point(off=base + KEY_HEIGHT / 2), (r[2] / 1000, KEY_HEIGHT, r[3] / 1000), at.rot)
        face(key, r, at, base + KEY_HEIGHT + 0.0002)
    else:
        control(key, r, at, f["control"], f["kind"], base)
    placed += 1
print("keys placed:", placed, "of", len(layout["faces"]))

# --- the centre stick: the model's, tilting about its foot on the centre line, STICK_DROP lower
# (its grip clear of the centre MHDD's lower keys from the eye)
STICK_DROP = 0.035
grip = max(v.co.z for v in stick_mesh.data.vertices) - 0.06
stick = empty("stick", stick_mesh.location - Vector((0.0, 0.0, STICK_DROP)), props={"stick": True, "grip": grip})
stick_mesh.name = "stick_grip"
stick_mesh.parent = stick
stick_mesh.location = (0.0, 0.0, 0.0)

# --- the throttles: the model's grips on their block, at full thrust THROTTLE_FORWARD in front
# of where the model has them, idle THROTTLE_TRAVEL aft along the left console
THROTTLE_TRAVEL = 0.16
THROTTLE_FORWARD = 0.05
full = throttle_mesh.location + Vector((0.0, THROTTLE_FORWARD, 0.0))
idle = full - Vector((0.0, THROTTLE_TRAVEL, 0.0))
throttle = empty("throttle", idle, props={"throttle": True})
empty("throttle_full", full, props={"anchor": "throttle_full"})
throttle_mesh.name = "throttle_grip"
throttle_mesh.parent = throttle
throttle_mesh.location = (0.0, 0.0, 0.0)

# --- the ejection handle on the front of the model's seat pan
EJECT = Vector((0.0, 0.30, -0.60))
pan = surface.ray_cast(EJECT + Vector((0.0, 0.0, 0.3)), Vector((0.0, 0.0, -1.0)), 1.0)[0]
e = objs["control_Action_Eject_"]
e.location = (pan if pan is not None else EJECT) + Vector((0.0, 0.0, 0.01))
print("ejection handle at", tuple(round(c, 3) for c in e.location))

for o in old:
    if o.name.startswith("lamp"):
        print("lamp", o.name, tuple(round(c, 3) for c in o.location))

bpy.data.orphans_purge(do_recursive=True)
bpy.context.view_layer.update()
tris = sum(len(p.vertices) - 2 for o in bpy.data.objects if o.type == "MESH" for p in o.data.polygons)
print(f"throttle {idle} -> {full}; stick {stick.location} grip {grip:.3f}; {tris} triangles")
bpy.ops.wm.save_as_mainfile(filepath=out)
print("built", out, "objects", len(bpy.data.objects))
