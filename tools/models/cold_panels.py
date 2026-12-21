# The cold start panels' controls (src/cold), shared by the cockpit builders: a toggle switch
# and a pointer knob standing on an engraved plate (the plate's face is the layout's atlas face;
# the legends are engraved on it, so the controls have no face of their own).
#
# Each function takes the builder's namespace `b` (its globals: empty, mesh_object,
# cylinder_mesh (name, r, h, mat, n=), box_mesh, rect_point, rect_rotation, bpy, mats) so it builds with the builder's
# own placement (`rect_point` knows the builder's panel sections) and materials ("metal",
# "dark", "highlight").
import math

import bmesh
from mathutils import Quaternion


def _name(effect):
    return "control_" + "".join(ch if ch.isalnum() else "_" for ch in effect)


def _highlight(b, c, hw, hh, z=-0.001, t=0.0015):
    hl = b["empty"]("highlight", (0, 0, 0), parent=c, props={"highlight": True})
    for (cx, cz, sx, sz) in ((0, hh + t, 2 * hw + 2 * t, t), (0, -hh - t, 2 * hw + 2 * t, t), (hw + t, 0, t, 2 * hh), (-hw - t, 0, t, 2 * hh)):
        b["mesh_object"]("highlight", b["box_mesh"]("highlight", (sx, t, sz), "highlight"), (cx, z, cz), parent=hl, props={"no_shadow": True})


def toggle_control(b, r, offset, effect):
    """A toggle switch: a round nut, the lever (the `moving` part, leaning about the control's X
    to its position) with a round tip."""
    x, y, w, h = r
    hw, hh = w / 2000, h / 2000
    cyl, mo = b["cylinder_mesh"], b["mesh_object"]
    c = b["empty"](_name(effect), b["rect_point"](r, offset), b["rect_rotation"](r), props={"control": effect, "kind": "toggle", "half": [hw, hh], "height": 0.018, "travel": 0.0})
    mo("metal", cyl("metal", 0.0056, 0.0020, "metal", n=12), (0, 0, 0), parent=c)
    mo("dark", cyl("dark", 0.0034, 0.0040, "dark", n=12), (0, 0, 0), parent=c)
    moving = b["empty"]("moving", (0, 0, 0), parent=c, props={"moving": True})
    mo("metal", cyl("metal", 0.0016, 0.0140, "metal", n=8), (0, 0, 0), parent=moving)
    # (The tip: its own object off the lever's end, not every builder's cylinder takes a centre.)
    mo("metal", cyl("metal", 0.0026, 0.0035, "metal", n=10), (0.0, -0.0140, 0.0), parent=moving)
    _highlight(b, c, hw, hh)


def pointer_control(b, r, offset, effect, sweep=None, mount=None):
    """A pointer knob: a round skirt and a bar across it narrowing to its pointing end (the
    `moving` part, turned about the control's face normal; the control turned `mount` rad
    clockwise so its middle position points there)."""
    x, y, w, h = r
    d = min(w, h) / 1000
    rad = d / 2 - 0.0005
    props = {"control": effect, "kind": "pointer", "half": [rad, rad], "height": 0.014, "travel": 0.0}
    if sweep is not None:
        props["sweep"] = sweep
    rot = b["rect_rotation"](r)
    rot = rot if isinstance(rot, Quaternion) else rot.to_quaternion()
    if mount:
        rot = rot @ Quaternion((0.0, 1.0, 0.0), mount)
    c = b["empty"](_name(effect), b["rect_point"](r, offset), rot, props=props)
    moving = b["empty"]("moving", (0, 0, 0), parent=c, props={"moving": True})
    b["mesh_object"]("dark", b["cylinder_mesh"]("dark", rad, 0.0045, "dark", n=16), (0, 0, 0), parent=moving)
    bw, top = 0.40 * d, 0.014
    tail, tip = -0.42 * d, 0.47 * d
    outline = [(-bw / 2, tail), (bw / 2, tail), (bw * 0.36, tip), (-bw * 0.36, tip)]
    me = b["bpy"].data.meshes.new("dark")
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
        for lp in f.loops:
            lp[uv].uv = (0.0, 0.0)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(b["mats"]["dark"])
    b["mesh_object"]("dark", me, (0, 0, 0), parent=moving)
    # The white index line along the bar to its tip.
    b["mesh_object"]("metal", b["box_mesh"]("metal", (0.0008, 0.0004, tip * 0.9), "metal", (0.0, -top - 0.0002, tip * 0.45)), (0, 0, 0), parent=moving)
    _highlight(b, c, rad, rad)


def button_control(b, r, offset, effect):
    """A round push button (the `moving` part goes in when pressed) in a dark ring."""
    x, y, w, h = r
    rad = min(w, h) / 2000
    c = b["empty"](_name(effect), b["rect_point"](r, offset), b["rect_rotation"](r), props={"control": effect, "kind": "button", "half": [rad, rad], "height": 0.006, "travel": 0.003})
    b["mesh_object"]("dark", b["cylinder_mesh"]("dark", rad + 0.0012, 0.0012, "dark", n=16), (0, 0, 0), parent=c)
    moving = b["empty"]("moving", (0, 0, 0), parent=c, props={"moving": True})
    b["mesh_object"]("metal", b["cylinder_mesh"]("metal", rad - 0.0006, 0.006, "metal", n=16), (0, 0, 0), parent=moving)
    _highlight(b, c, rad, rad)


def build(b, f, offset):
    """Builds layout face `f` if it is a cold start control; returns whether it was."""
    if not (f["control"] or "").startswith("Cold("):
        return False
    if f["kind"] == "toggle":
        toggle_control(b, f["rect"], offset, f["control"])
    elif f["kind"] == "button":
        button_control(b, f["rect"], offset, f["control"])
    elif f["kind"] == "pointer":
        pointer_control(b, f["rect"], offset, f["control"], f.get("sweep"), f.get("mount"))
    else:
        return False
    return True
