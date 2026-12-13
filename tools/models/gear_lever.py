# Replaces the gear lever's parts in a cockpit .blend master and saves it:
#   blender -b assets-src/blend/cockpit_f16.blend --python-exit-code 1 --python tools/models/gear_lever.py
# The lever (the control Empty `control_Action_Gear_.001`, kind `gear`, and its `moving` child,
# which the game leans +-0.5 rad about the pivot) keeps its place, its control properties and its
# highlight frame; what it draws is rebuilt under `moving`: a red wheel on an axle across the panel
# (40 mm across, 15 mm thick, a groove round its rim), a round metal shaft out from the panel and a
# dark collar at the pivot. The touch face (`half`) and the
# highlight frame grow with the knob. Every cockpit with a gear lever but the classic one gets it;
# cockpit_base.blend too, so the builders that copy it from there keep it.
import math

import bmesh
import bpy

NAME = "control_Action_Gear_.001"
# The knob: its centre out from the pivot along -Y, its radius, half its thickness.
KNOB_Y, KNOB_R, KNOB_H = -0.062, 0.020, 0.0075
SHAFT_R, SHAFT_END = 0.0042, -0.058
COLLAR_R, COLLAR_L = 0.0075, 0.008
HALF = 0.022
SEGMENTS = 16
# The knob's axis: "X" across the panel (a wheel on its axle), "Y" along the shaft (facing the
# pilot) or "Z" up the panel (the old puck's).
KNOB_AXIS = "X"
RED = (0.55, 0.04, 0.03, 1.0)

# The knob's profile from one face's centre round the rim to the other's: (radius, height).
PROFILE = [
    (0.0, KNOB_H),
    (0.014, KNOB_H),
    (0.018, 0.0055),
    (KNOB_R, 0.0022),
    (0.0185, 0.0),
    (KNOB_R, -0.0022),
    (0.018, -0.0055),
    (0.014, -KNOB_H),
    (0.0, -KNOB_H),
]


def material(name):
    mat = bpy.data.materials.get(name)
    if mat is None:
        mat = bpy.data.materials.new(name)
        mat.use_nodes = True
        b = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        b.inputs["Base Color"].default_value = RED
        b.inputs["Roughness"].default_value = 0.6
    return mat


def place(axis, x, w, h):
    return {"X": (h, x, w), "Y": (x, h, w), "Z": (x, w, h)}[axis]


def lathe(name, profile, mat, axis, n):
    """A mesh turned about `axis` ("X", "Y" or "Z") from (radius, height) points; zero radii close
    it."""
    bm = bmesh.new()
    rings = []
    for r, h in profile:
        if r == 0.0:
            rings.append([bm.verts.new(place(axis, 0.0, 0.0, h))])
            continue
        ring = []
        for k in range(n):
            a = 2.0 * math.pi * k / n
            x, w = r * math.cos(a), r * math.sin(a)
            ring.append(bm.verts.new(place(axis, x, w, h)))
        rings.append(ring)
    for a, b in zip(rings, rings[1:]):
        for k in range(n):
            k1 = (k + 1) % n
            if len(a) == 1:
                quad = (a[0], b[k1], b[k])
            elif len(b) == 1:
                quad = (a[k], a[k1], b[0])
            else:
                quad = (a[k], a[k1], b[k1], b[k])
            bm.faces.new(quad)
    bm.normal_update()
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    # Outward normals whichever way the profile runs.
    centre = sum((v.co for v in me.vertices), me.vertices[0].co * 0.0) / len(me.vertices)
    flip = sum((p.center - centre).dot(p.normal) for p in me.polygons) < 0.0
    if flip:
        for p in me.polygons:
            p.flip()
    # Smooth round the turn; the flat caps and the sharp corners stay crisp.
    for p in me.polygons:
        p.use_smooth = abs(p.normal["XYZ".index(axis)]) < 0.97
    me.materials.append(mat)
    return me


def obj(name, data, parent, loc=(0.0, 0.0, 0.0)):
    o = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(o)
    o.parent = parent
    o.location = loc
    return o


lever = bpy.data.objects[NAME]
if lever.get("kind") != "gear":
    raise SystemExit(f"{NAME} is not a gear lever")
moving = next(c for c in lever.children if c.get("moving"))
highlight = next(c for c in moving.children if c.get("highlight"))
for o in [c for c in moving.children if c is not highlight]:
    bpy.data.objects.remove(o)

knob = obj("red_gear_knob", lathe("gear_knob", PROFILE, material("red"), KNOB_AXIS, SEGMENTS), moving, (0.0, KNOB_Y, 0.0))
shaft = [(0.0, -0.002), (SHAFT_R, -0.002), (SHAFT_R, SHAFT_END), (0.0, SHAFT_END)]
obj("metal_gear_shaft", lathe("gear_shaft", shaft, bpy.data.materials["metal"], "Y", 8), moving)
collar = [(0.0, 0.0), (COLLAR_R, 0.0), (COLLAR_R, -COLLAR_L), (0.0, -COLLAR_L)]
obj("dark_gear_collar", lathe("gear_collar", collar, bpy.data.materials["dark"], "Y", 8), moving)

# The touch face and its highlight frame round the bigger knob (bars 2 mm wide).
lever["half"] = [HALF, HALF]
t = 0.001
bars = list(highlight.children)
if len(bars) != 4:
    raise SystemExit(f"{NAME}: {len(bars)} highlight bars, not 4")
for o in bars:
    x, y, z = o.location
    if abs(z) > abs(x):  # top or bottom
        o.location = (0.0, y, math.copysign(HALF, z))
        o.scale = (2 * HALF + 4 * t, 0.001, 2 * t)
    else:
        o.location = (math.copysign(HALF, x), y, 0.0)
        o.scale = (2 * t, 0.001, 2 * HALF - 2 * t)

print(f"{bpy.path.basename(bpy.data.filepath)}: new gear lever")
bpy.ops.wm.save_mainfile()
