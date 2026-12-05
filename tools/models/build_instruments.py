# Builds the analog instruments' library (assets-src/blend/instruments.blend), the 3D instruments
# the cockpits place by reference:
#   blender -b --factory-startup --python-exit-code 1 --python tools/models/build_instruments.py \
#       -- assets-src/blend/instruments.blend
# then tools/models/export.sh instruments. The faces' picture is assets/textures/instruments.png
# (tools/models/instrument_faces.py; the game loads it itself, the export leaves it out).
#
# Each instrument (tools/models/instrument_spec.py MODELS) is an empty named by its id
# (`instrument_model` extra) with its parts under it, at its real size: a case standing out of
# the panel with its bezel round a bore, the dial face at the bore's bottom with windows for the
# counter drums and flags behind it, the needles over the face under a hub cap, a cover glass,
# screws, knobs. The game reads the parts' extras: `part` "needle" / "drum" / "flag" and `role`
# (src/cockpit3d/instruments.rs) move; the rest stands still.
#
# Blender frame, like the cockpit builders': x right, z up the panel, the face towards -y (the
# pilot); the origin is the instrument's centre on the panel's surface. The root empties stand
# side by side along x (only for looking at them; the game uses each one's parts).
import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import instrument_spec as S  # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
out = sys.argv[sys.argv.index("--") + 1]

for o in list(bpy.data.objects):
    bpy.data.objects.remove(o)
for m in list(bpy.data.meshes):
    bpy.data.meshes.remove(m)
for m in list(bpy.data.materials):
    bpy.data.materials.remove(m)

# Round parts' segments (low: a cockpit holds many instruments, the Steam Frame draws them):
# the bezel, bore, face and glass; a turning drum's, 2 a digit; a still drum's arc's.
ROUND = 32
DRUM_SEGS = 20
STILL_DRUM_SEGS = 4


def material(name, colour, rough=0.8, metal=0.0, alpha=1.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = (*colour, 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    if alpha < 1.0:
        bsdf.inputs["Alpha"].default_value = alpha
        try:
            m.surface_render_method = "BLENDED"
        except AttributeError:
            pass
    return m


# The shared cockpit materials (bound by name in the game: src/cockpit3d/mod.rs
# CockpitMaterials) and the instruments' own.
mats = {
    "black": material("black", (0.02, 0.02, 0.02), 0.9),
    "dark": material("dark", (0.09, 0.10, 0.11), 0.85),
    "metal": material("metal", (0.45, 0.46, 0.48), 0.4, 0.8),
    "rubber": material("rubber", (0.05, 0.05, 0.05), 0.95),
    "inst_glass": material("inst_glass", (0.0, 0.0, 0.0), 0.05, 0.0, 0.05),
}
face_mat = material("inst_face", (1.0, 1.0, 1.0), 0.7)
tex = os.path.join(ROOT, "assets", "textures", "instruments.png")
if os.path.exists(tex):
    nodes = face_mat.node_tree.nodes
    img = nodes.new("ShaderNodeTexImage")
    img.image = bpy.data.images.load(tex)
    # Its alpha is the night glow's share, not coverage.
    img.image.alpha_mode = "NONE"
    img.interpolation = "Linear"
    bsdf = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    face_mat.node_tree.links.new(img.outputs["Color"], bsdf.inputs["Base Color"])
mats["inst_face"] = face_mat


def uv_of(px, py):
    """Atlas texel (x right, y down) to UV (v up)."""
    return (px / S.ATLAS, 1.0 - py / S.ATLAS_H)


def patch_uv(name):
    x, y, w, h = S.STRIPS[name]
    return uv_of(x + w / 2, y + h / 2)


def obj(name, me, parent, loc=(0.0, 0.0, 0.0), props=None):
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    o.parent = parent
    o.location = loc
    for k, v in (props or {}).items():
        o[k] = v
    return o


def finish(bm, name, mat):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mats[mat])
    return me


def orient(bm, faces, want):
    """Turns the faces whose normal points away from `want(face centre)`."""
    for f in faces:
        f.normal_update()
        if f.normal.dot(want(f.calc_center_median())) < 0.0:
            f.normal_flip()


def revolve(name, profile, mat, segs=ROUND):
    """A ring: the (r, h) profile (h out of the panel, -y) turned about the y axis. The profile
    goes round the solid counter-clockwise (r right, h up): each face's normal is its segment's
    outward one."""
    bm = bmesh.new()
    rings = []
    for r, h in profile:
        rings.append([bm.verts.new((r * math.cos(2 * math.pi * i / segs), -h, r * math.sin(2 * math.pi * i / segs))) for i in range(segs)])
    for k, (r0, r1) in enumerate(zip(rings, rings[1:])):
        (ra, ha), (rb, hb) = profile[k], profile[k + 1]
        n2 = (hb - ha, -(rb - ra))
        faces = []
        for i in range(segs):
            j = (i + 1) % segs
            faces.append(bm.faces.new((r0[i], r0[j], r1[j], r1[i])))

        def want(c, n2=n2):
            radial = Vector((c.x, 0.0, c.z)).normalized()
            return radial * n2[0] + Vector((0.0, -1.0, 0.0)) * n2[1]

        orient(bm, faces, want)
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    return finish(bm, name, mat)


def outline_square(half, corner, n=6):
    """A square's outline with rounded corners (x, z), counter-clockwise from the right."""
    pts = []
    for cx, cz, a0 in ((half - corner, half - corner, 0), (-half + corner, half - corner, 90), (-half + corner, -half + corner, 180), (half - corner, -half + corner, 270)):
        for i in range(n + 1):
            a = math.radians(a0 + 90 * i / n)
            pts.append((cx + corner * math.cos(a), cz + corner * math.sin(a)))
    return pts


def outline_octagon(half, chamfer, corner=0.002, n=3):
    """A square with its corners cut off at 45 degrees (the cut `chamfer` along each side), the
    eight corners rounded a little."""
    c = half - chamfer
    sharp = [(half, -c), (half, c), (c, half), (-c, half), (-half, c), (-half, -c), (-c, -half), (c, -half)]
    pts = []
    for k, p in enumerate(sharp):
        a, b = Vector(sharp[k - 1]), Vector(sharp[(k + 1) % 8])
        p = Vector(p)
        da, db = (a - p).normalized(), (b - p).normalized()
        p0, p1 = p + da * corner, p + db * corner
        for i in range(n + 1):
            t = i / n
            # A quadratic curve through the cut corner.
            q = p0 * (1 - t) ** 2 + p * 2 * t * (1 - t) + p1 * t * t
            pts.append((q.x, q.y))
    return pts


def case(name, outline, hole, depth, mat="black"):
    """The case: the outline's prism from the panel out to `depth`, its front a plate with a
    round hole of radius `hole` (or a hole of that outline)."""
    bm = bmesh.new()
    front = [bm.verts.new((x, -depth, z)) for x, z in outline]
    back = [bm.verts.new((x, 0.0, z)) for x, z in outline]
    edges = [bm.edges.new((front[i], front[(i + 1) % len(front)])) for i in range(len(front))]
    if not isinstance(hole, list):
        hole = outline_round(hole)
    ring = [bm.verts.new((x, -depth, z)) for x, z in hole]
    edges += [bm.edges.new((ring[i], ring[(i + 1) % len(ring)])) for i in range(len(ring))]
    fill = bmesh.ops.triangle_fill(bm, use_beauty=True, use_dissolve=False, edges=edges, normal=(0.0, -1.0, 0.0))
    faces = [f for f in fill["geom"] if isinstance(f, bmesh.types.BMFace)]
    orient(bm, faces, lambda c: Vector((0.0, -1.0, 0.0)))
    sides = []
    n = len(outline)
    for i in range(n):
        j = (i + 1) % n
        sides.append(bm.faces.new((front[i], front[j], back[j], back[i])))
    orient(bm, sides, lambda c: Vector((c.x, 0.0, c.z)))
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    return finish(bm, name, mat)


def face(model, ro, holes):
    """The dial face: a disc at the bore's bottom with rectangular windows (x0, x1, y0, y1 in
    Ro), its UVs on the model's slot."""
    bm = bmesh.new()
    r = ro * 1.01
    y = -S.FACE_Y
    edges = []

    def loop(pts):
        vs = [bm.verts.new((x, y, z)) for x, z in pts]
        return [bm.edges.new((vs[i], vs[(i + 1) % len(vs)])) for i in range(len(vs))]

    edges += loop([(r * math.cos(2 * math.pi * i / ROUND), r * math.sin(2 * math.pi * i / ROUND)) for i in range(ROUND)])
    for x0, x1, y0, y1 in holes:
        edges += loop([(x0 * ro, y0 * ro), (x1 * ro, y0 * ro), (x1 * ro, y1 * ro), (x0 * ro, y1 * ro)])
    fill = bmesh.ops.triangle_fill(bm, use_beauty=True, use_dissolve=False, edges=edges, normal=(0.0, -1.0, 0.0))
    faces = [f for f in fill["geom"] if isinstance(f, bmesh.types.BMFace)]
    orient(bm, faces, lambda c: Vector((0.0, -1.0, 0.0)))
    sx, sy, sw, sh = S.slot_rect(model)
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            p = l.vert.co
            l[uv].uv = uv_of(sx + sw * (0.5 + p.x / (2 * ro)), sy + sh * (0.5 - p.z / (2 * ro)))
    return finish(bm, "inst_face", "inst_face")


def flat(name, outline, y, mat, uvs, thickness=0.0):
    """A flat plate in the xz plane at y, facing -y (thickness: an extruded slab behind it),
    UVs from `uvs(x, z)`."""
    bm = bmesh.new()
    vs = [bm.verts.new((x, y, z)) for x, z in outline]
    top = bm.faces.new(vs)
    top.normal_update()
    if top.normal.y > 0:
        top.normal_flip()
    if thickness > 0.0:
        back = [bm.verts.new((x, y + thickness, z)) for x, z in outline]
        n = len(outline)
        for i in range(n):
            j = (i + 1) % n
            f = bm.faces.new((vs[i], vs[j], back[j], back[i]))
            f.normal_update()
            c = f.calc_center_median()
            if f.normal.dot(Vector((c.x, 0.0, c.z)) - Vector((sum(p[0] for p in outline) / n, 0.0, sum(p[1] for p in outline) / n))) < 0:
                f.normal_flip()
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = uvs(l.vert.co.x, l.vert.co.z)
    return finish(bm, name, mat)


def patch(name):
    u = patch_uv(name)
    return lambda x, z: u


def drum(name, strip, ro, width, radius, mat="inst_face", digit=None):
    """A counter drum about the x axis, centred on the origin: its side shows the strip's ten
    cells, cell d centred d * 36 degrees down from the front (-y) (turning the drum by -d * 36
    degrees about +x brings digit d to the front). Open ended: the face hides its ends. A still
    drum (`digit`) is only the arc round that digit's cell, all its window shows."""
    sx, sy, sw, sh = S.STRIPS[strip]
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new()
    hw = width * ro / 2
    r = radius * ro
    cols = []
    # Angle down from the front, from half a cell above cell 0's centre (a still drum's: its
    # digit's cell; its window is no taller).
    a0, sweep, segs = (-18.0, 360.0, DRUM_SEGS) if digit is None else (36.0 * digit - 18.0, 36.0, STILL_DRUM_SEGS)
    for i in range(segs + 1):
        deg = a0 + sweep * i / segs
        a = math.radians(deg)
        y, z = -r * math.cos(a), -r * math.sin(a)
        cols.append((bm.verts.new((-hw, y, z)), bm.verts.new((hw, y, z)), (deg + 18.0) / 360.0))
    for (a0, a1, t0), (b0, b1, t1) in zip(cols, cols[1:]):
        f = bm.faces.new((a0, a1, b1, b0))
        f.normal_update()
        c = f.calc_center_median()
        if f.normal.dot(Vector((0.0, c.y, c.z))) < 0:
            f.normal_flip()
        for l in f.loops:
            t = t0 if l.vert in (a0, a1) else t1
            u = sx + (0.0 if l.vert.co.x < 0 else sw)
            l[uv].uv = uv_of(u, sy + t * sh)
    me = finish(bm, name, mat)
    return me


def cylinder(name, mat, r, y0, y1, segs=24, knurl=0.0):
    """A cylinder along y from y0 to y1 (closed at y1, the end facing -y if y1 < y0), its side
    knurled (alternate vertices `knurl` further out)."""
    bm = bmesh.new()
    def ring(y):
        return [bm.verts.new(((r + (knurl if i % 2 else 0.0)) * math.cos(2 * math.pi * i / segs), y, (r + (knurl if i % 2 else 0.0)) * math.sin(2 * math.pi * i / segs))) for i in range(segs)]
    a, b = ring(y0), ring(y1)
    for i in range(segs):
        j = (i + 1) % segs
        f = bm.faces.new((a[i], a[j], b[j], b[i]))
        f.normal_update()
        c = f.calc_center_median()
        if f.normal.dot(Vector((c.x, 0.0, c.z))) < 0:
            f.normal_flip()
    cap = bm.faces.new(b)
    cap.normal_update()
    if cap.normal.y * (y1 - y0) < 0:
        cap.normal_flip()
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    return finish(bm, name, mat)


def screw(parent, x, z, y, r=0.0021):
    """A slotted screw head on a surface at y (facing -y)."""
    obj("metal", cylinder("metal", "metal", r, y + 0.0002, y - 0.0007, 8), parent, (x, 0.0, z))
    slot = flat("black", [(-r * 0.9, -0.00025), (r * 0.9, -0.00025), (r * 0.9, 0.00025), (-r * 0.9, 0.00025)], y - 0.00072, "black", patch("hub"))
    o = obj("black", slot, parent, (x, 0.0, z))
    o.rotation_euler = (0.0, math.radians(35.0 + 70.0 * (x > 0) + 20.0 * (z > 0)), 0.0)


def table_prop(table):
    """A scale table [(value, degrees)] as a flat list (an extra): v0, a0, v1, a1, ..."""
    return [float(x) for pair in table for x in pair]


def needle(parent, role, ro, outline, table=None, lift=0.0, props=None, at=(0.0, 0.0), name=None):
    """A needle lying on the face at NEEDLE_Y (+ `lift`), pointing up (+z) at rest, its outline
    (along, across) in Ro; it turns about the dial's centre to its scale `table`'s angle."""
    pts = [(w * ro, a * ro) for w, a in outline]
    me = flat("inst_face", pts, 0.0, "inst_face", patch("ink"), S.NEEDLE_T)
    extras = {"part": "needle", "role": role, "no_shadow": True}
    if table is not None:
        extras["scale"] = table_prop(table)
    extras.update(props or {})
    return obj(name or "needle_" + role, me, parent, (at[0] * ro, -S.NEEDLE_Y - lift, at[1] * ro), extras)


def mirrored(half):
    """A symmetric needle outline from its right half [(along, across)] tip last: (across,
    along) points round it."""
    right = [(w, a) for a, w in half]
    left = [(-w, a) for a, w in reversed(half) if w > 0.0]
    return right + left


def lip(ro):
    """The bezel ring's width round the dial: in proportion, so a 2 inch instrument's stays
    inside its case."""
    return 0.09 * ro


def bezel(parent, ro):
    """The bezel ring standing out of the case's front, and the bore down to the face."""
    lip_w = lip(ro)
    prof = [
        (ro + lip_w, S.CASE_Y - 0.0002),
        (ro + lip_w - 0.0010, S.BEZEL_Y),
        (ro, S.BEZEL_Y - 0.0005),
        (ro, S.FACE_Y - 0.0002),
    ]
    obj("black", revolve("black", prof, "black"), parent)


def glass(parent, ro, y=S.GLASS_Y):
    r = ro + 0.0004
    pts = [(r * math.cos(2 * math.pi * i / ROUND), r * math.sin(2 * math.pi * i / ROUND)) for i in range(ROUND)]
    obj("inst_glass", flat("inst_glass", pts, -y, "inst_glass", lambda x, z: (0.5 + x / (2 * r), 0.5 + z / (2 * r))), parent, props={"no_shadow": True})


def hub(parent, ro, radius, mat="black"):
    obj(mat, cylinder(mat, mat, radius * ro, -S.NEEDLE_Y + 0.0002, -S.HUB_Y, 16), parent, props={"no_shadow": True})


def flag(parent, role, strip, ro, window, slide, margin=0.02, y=None):
    """A flag plate just behind the face, filling its window (x0, x1, y0, y1 in Ro) when shown;
    the game slides it down by `slide` (metres, up if negative) out of sight."""
    x0, x1, y0, y1 = window
    cx, cz = (x0 + x1) / 2 * ro, (y0 + y1) / 2 * ro
    hw, hh = ((x1 - x0) / 2 + margin) * ro, ((y1 - y0) / 2 + margin * 0.5) * ro
    sx, sy, sw, sh = S.STRIPS[strip]

    def uvs(x, z):
        return uv_of(sx + sw * (0.5 + x / (2 * hw)), sy + sh * (0.5 - z / (2 * hh)))

    me = flat("inst_face", [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)], 0.0, "inst_face", uvs)
    y = -S.FACE_Y + 0.0002 if y is None else y
    return obj("flag_" + role, me, parent, (cx, y, cz), {"part": "flag", "role": role, "slide": slide * ro, "no_shadow": True})


def root(model, x):
    spec = S.MODELS[model]
    o = bpy.data.objects.new(model, None)
    bpy.context.scene.collection.objects.link(o)
    o.location = (x, 0.0, 0.0)
    o.empty_display_size = spec["d"] / 2
    o["instrument_model"] = model
    o["d"] = spec["d"]
    return o, spec["d"] / 2


def altimeter(model, x):
    """AAU-34/A: the hundreds' needle over 0-9, the 10,000 / 1000 / 100 ft drums, the
    barometric setting's drums, the STBY flag, the setting knob and the reset lever."""
    o, ro = root(model, x)
    spec = S.MODELS[model]
    half = spec["side"] * spec["d"] / 2
    obj("black", case("black", outline_square(half, 0.004), ro + lip(ro), S.CASE_Y), o)
    bezel(o, ro)
    holes = [(x - w / 2, x + w / 2, lo, hi) for _, x, w, lo, hi, _, _ in S.ALT_DRUMS]
    holes.append((S.BARO_X[0] - S.BARO_W / 2, S.BARO_X[-1] + S.BARO_W / 2, *S.BARO_WINDOW))
    holes.append(S.STBY_WINDOW)
    # The 10k and 1k drums share one window (a bar of face between them: two windows).
    obj("inst_face", face(model, ro, holes), o, props={"backlit": True})
    for role, dx, w, lo, hi, r, strip in S.ALT_DRUMS:
        at = (dx * ro, -S.FACE_Y + r * ro + 0.0003, (lo + hi) / 2 * ro)
        obj("drum_" + role, drum("inst_face", strip, ro, w * 1.1, r), o, at, {"part": "drum", "role": role, "no_shadow": True})
    # The barometric setting: still drums set to the model's standard setting.
    zc = sum(S.BARO_WINDOW) / 2 * ro
    for dx, digit in zip(S.BARO_X, spec["baro"]):
        at = (dx * ro, -S.FACE_Y + S.BARO_R * ro + 0.0003, zc)
        d = obj("inst_face", drum("inst_face", "baro", ro, S.BARO_W * 0.94, S.BARO_R, digit=int(digit)), o, at)
        d.rotation_euler = (math.radians(-36.0 * int(digit)), 0.0, 0.0)
    flag(o, "stby", "flag_stby", ro, S.STBY_WINDOW, S.STBY_SLIDE)
    # The pointer: a thin shaft out to a long pointed blade, a short tail.
    needle(o, "alt_100", ro, mirrored(S.NEEDLES["sword"]))
    hub(o, ro, 0.065)
    glass(o, ro)
    # Screws in three corners; the barometric setting knob in the lower left one, the reset /
    # standby lever by the lower right one.
    c = half - 0.0045
    for sx, sz in ((-1, 1), (1, 1), (1, -1)):
        screw(o, sx * c, sz * c, -S.CASE_Y)
    obj("rubber", cylinder("rubber", "rubber", 0.0058, -S.CASE_Y + 0.0005, -S.CASE_Y - 0.0105, 16, 0.0004), o, (-half + 0.003, 0.0, -half + 0.003))
    obj("dark", cylinder("dark", "dark", 0.0028, -S.CASE_Y + 0.0002, -S.CASE_Y - 0.003, 8), o, (half - 0.0075, 0.0, -half + 0.0075))
    lever = flat("black", [(-0.0018, 0.0), (0.0018, 0.0), (0.0013, 0.012), (-0.0013, 0.012)], 0.0, "black", patch("hub"), 0.0025)
    lv = obj("black", lever, o, (half - 0.0075, -S.CASE_Y - 0.0035, -half + 0.0075))
    lv.rotation_euler = (0.0, math.radians(150.0), 0.0)
    return o


def radalt(model, x):
    """AN/APN-194 height indicator: the needle over the spread out 0-5000 ft scale, parking
    under the mask; the OFF flag, the low altitude index, the push-to-test / set knob."""
    o, ro = root(model, x)
    spec = S.MODELS[model]
    half = spec["side"] * spec["d"] / 2
    obj("black", case("black", outline_octagon(half, half * 0.42), ro + lip(ro), S.CASE_Y), o)
    bezel(o, ro)
    obj("inst_face", face(model, ro, [S.RADALT_OFF_WINDOW]), o, props={"backlit": True})
    flag(o, "off", "flag_off", ro, S.RADALT_OFF_WINDOW, S.OFF_SLIDE)
    needle(o, "radalt", ro, mirrored(S.NEEDLES["bar"]), S.RADALT_SCALE, props={"park": S.RADALT_PARK})
    hub(o, ro, 0.17, "dark")
    # The mask the needle parks under: a dark sector over the needle.
    a0, a1, r0, r1 = S.RADALT_MASK
    pts = []
    n = 10
    for i in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * i / n)
        pts.append((math.sin(a) * r1 * ro, math.cos(a) * r1 * ro))
    for i in range(n + 1):
        a = math.radians(a1 - (a1 - a0) * i / n)
        pts.append((math.sin(a) * r0 * ro, math.cos(a) * r0 * ro))
    obj("dark", flat("dark", pts, -S.MASK_Y, "dark", patch("mask"), 0.0004), o)
    # The low altitude index: a white wedge at the rim pointing in.
    a = math.radians(S.radalt_angle(S.RADALT_INDEX))
    d, n2 = Vector((math.sin(a), math.cos(a))), Vector((math.cos(a), -math.sin(a)))
    tip, b0, b1 = d * 0.905 * ro, (d * 0.99 + n2 * 0.045) * ro, (d * 0.99 - n2 * 0.045) * ro
    obj("inst_face", flat("inst_face", [(tip.x, tip.y), (b0.x, b0.y), (b1.x, b1.y)], -S.FACE_Y - 0.0004, "inst_face", patch("ink"), 0.0003), o)
    glass(o, ro)
    c = (half - half * 0.42 / 2) * 0.97
    for sx, sz in ((-1, 1), (1, 1), (1, -1)):
        screw(o, sx * c * 0.92, sz * c * 0.92, -S.CASE_Y)
    obj("rubber", cylinder("rubber", "rubber", 0.0062, -S.CASE_Y + 0.0005, -S.CASE_Y - 0.0115, 16, 0.0004), o, (-c * 0.9, 0.0, -c * 0.9))
    return o


def outline_round(r, n=ROUND):
    return [(r * math.cos(2 * math.pi * i / n), r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def knob(o, half, size=0.0055, at=None):
    """A knurled setting knob, in the case's lower left corner unless `at` (x, z)."""
    x, z = at or (-half + 0.003, -half + 0.003)
    obj("rubber", cylinder("rubber", "rubber", size, -S.CASE_Y + 0.0005, -S.CASE_Y - 0.0095, 16, 0.0004), o, (x, 0.0, z))


def mach_card(o, ro, table, radius=0.50):
    """The airspeed / Mach indicator's Mach card: a disc just over the face, under the needle,
    turned by the speed of sound (on the knots scale, `table`); its picture fills its slot."""
    sx, sy, sw, sh = S.slot_rect("mach_card")
    r = radius * ro
    def uvs(x, z):
        return uv_of(sx + sw * (0.5 + x / (2 * r)), sy + sh * (0.5 - z / (2 * r)))
    me = flat("inst_face", outline_round(r), 0.0, "inst_face", uvs)
    obj("card_sound", me, o, (0.0, -S.FACE_Y - 0.0006, 0.0), {"part": "needle", "role": "sound", "scale": table_prop(table), "no_shadow": True})


def ball(o, ro, spec, at=(0.0, 0.0), y=None):
    """The inclinometer's ball: a black sphere at the bottom of its tube, turning about the
    dial's centre (or `at`, Ro) with the slip."""
    bm = bmesh.new()
    size = spec["size"] * ro
    bmesh.ops.create_uvsphere(bm, u_segments=10, v_segments=6, radius=size, matrix=Matrix.Translation((0.0, 0.0, -spec["r"] * ro)))
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    me = finish(bm, "black", "black")
    y = -S.FACE_Y - size - 0.0002 if y is None else y
    obj("ball_" + spec["role"], me, o, (at[0] * ro, y, at[1] * ro), {"part": "needle", "role": spec["role"], "scale": table_prop(spec["table"]), "no_shadow": True})


def scale_dial(model, x):
    """A scale dial (instrument_spec.py DIALS): its case, bezel, face and glass, its needles
    stacked over the face (the last on top), a Mach card, a slip ball, a setting knob."""
    o, ro = root(model, x)
    spec = S.MODELS[model]
    d = S.DIALS[model]
    half = spec["side"] * spec["d"] / 2
    if spec["case"] == "round":
        outline = outline_round(half)
    else:
        outline = outline_square(half, 0.004)
    obj("black", case("black", outline, ro + lip(ro), S.CASE_Y), o)
    bezel(o, ro)
    total = d.get("total")
    holes = []
    if total:
        lo, hi = total["window"]
        holes.append((total["x"][0] - total["w"] / 2, total["x"][-1] + total["w"] / 2, lo, hi))
    obj("inst_face", face(model, ro, holes), o, props={"backlit": True})
    if total:
        # The total's counter drums: thousands of pounds on (the lowest turning on, the others
        # carrying).
        lo, hi = total["window"]
        for dx, place in zip(total["x"], total["places"]):
            at = (dx * ro, -S.FACE_Y + total["r"] * ro + 0.0003, (lo + hi) / 2 * ro)
            props = {"part": "drum", "role": "value", "place": float(place), "lowest": float(total["places"][-1]), "no_shadow": True}
            obj("drum_value", drum("inst_face", "white", ro, total["w"] * 1.1, total["r"]), o, at, props)
    v = d.get("vernier")
    if v:
        # The vernier's needle on its sub-dial and its hub cap, both under the main needle's
        # sweep.
        props = {"divide": v["divide"], "modulo": v["modulo"]}
        needle(o, "value", ro, mirrored(S.NEEDLES["sub"]), S.VERNIER, lift=-0.0012, props=props, at=v["at"], name="needle_vernier")
        cx, cz = v["at"]
        obj("black", cylinder("black", "black", 0.035 * ro, -S.FACE_Y - 0.0002, -S.NEEDLE_Y + 0.0006, 12), o, (cx * ro, 0.0, cz * ro), props={"no_shadow": True})
    if model == "asi_mach":
        mach_card(o, ro, d["table"])
    if "ball" in d:
        ball(o, ro, d["ball"])
    for i, (role, shape, table, *props) in enumerate(d["needles"]):
        needle(o, role, ro, mirrored(S.NEEDLES[shape]), table, lift=0.0006 * i, props=props[0] if props else None, name="needle_%s_%d" % (role, i))
    obj("black", cylinder("black", "black", d["hub"] * ro, -S.NEEDLE_Y + 0.0002, -S.HUB_Y - 0.0006 * (len(d["needles"]) - 1), 16), o, props={"no_shadow": True})
    glass(o, ro)
    if spec["case"] != "round":
        c = half - 0.0045
        for sx, sz in ((-1, 1), (1, 1), (1, -1)):
            screw(o, sx * c, sz * c, -S.CASE_Y)
        if not d.get("knob"):
            screw(o, -c, -c, -S.CASE_Y)
    if d.get("knob"):
        # A round case's on its rim at 7:30.
        knob(o, half, at=(-0.72 * half, -0.72 * half) if spec["case"] == "round" else None)
    return o


# --- The attitude and heading instruments, the tapes, the pointer scales, the slip tube and the
# fuel quantity panels.


def plates(name, polys, y, mat, uvs, thickness=0.0):
    """Flat plates (several outlines (x, z)) in one mesh at y, facing -y."""
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new()
    for outline in polys:
        vs = [bm.verts.new((x, y, z)) for x, z in outline]
        top = bm.faces.new(vs)
        top.normal_update()
        if top.normal.y > 0:
            top.normal_flip()
        if thickness > 0.0:
            back = [bm.verts.new((x, y + thickness, z)) for x, z in outline]
            n = len(outline)
            cx, cz = sum(p[0] for p in outline) / n, sum(p[1] for p in outline) / n
            for i in range(n):
                j = (i + 1) % n
                f = bm.faces.new((vs[i], vs[j], back[j], back[i]))
                f.normal_update()
                c = f.calc_center_median()
                if f.normal.dot(Vector((c.x - cx, 0.0, c.z - cz))) < 0:
                    f.normal_flip()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = uvs(l.vert.co.x, l.vert.co.z)
    return finish(bm, name, mat)


def box_pts(x0, x1, z0, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def holed(name, mat, outer, holes, y, uvs):
    """A plate at y (facing -y): the outline `outer` with `holes` cut out, UVs from uvs(x, z)."""
    bm = bmesh.new()
    edges = []

    def loop(pts):
        vs = [bm.verts.new((x, y, z)) for x, z in pts]
        return [bm.edges.new((vs[i], vs[(i + 1) % len(vs)])) for i in range(len(vs))]

    edges += loop(outer)
    for h in holes:
        edges += loop(h)
    fill = bmesh.ops.triangle_fill(bm, use_beauty=True, use_dissolve=False, edges=edges, normal=(0.0, -1.0, 0.0))
    faces = [f for f in fill["geom"] if isinstance(f, bmesh.types.BMFace)]
    orient(bm, faces, lambda c: Vector((0.0, -1.0, 0.0)))
    # (The holes come out filled too: drop the faces inside them.)
    for f in faces:
        c = f.calc_center_median()
        if any(inside(h, c.x, c.z) for h in holes):
            bm.faces.remove(f)
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = uvs(l.vert.co.x, l.vert.co.z)
    return finish(bm, name, mat)


def inside(poly, x, z):
    """Is (x, z) inside the polygon (even-odd)?"""
    c = False
    for i in range(len(poly)):
        (x0, z0), (x1, z1) = poly[i], poly[i - 1]
        if (z0 > z) != (z1 > z) and x < (x1 - x0) * (z - z0) / (z1 - z0) + x0:
            c = not c
    return c


def slot_uvs(model, ro, H=1.0):
    """UVs of a face over the model's slot (its square, [-Ro, Ro] x [-H Ro, H Ro])."""
    sx, sy, sw, sh = S.slot_rect(model)
    return lambda x, z: uv_of(sx + sw * (0.5 + x / (2 * ro)), sy + sh * (0.5 - z / (2 * H * ro)))


def rect_root(model, x):
    spec = S.MODELS[model]
    o = bpy.data.objects.new(model, None)
    bpy.context.scene.collection.objects.link(o)
    o.location = (x, 0.0, 0.0)
    o.empty_display_size = spec["w"] / 2
    o["instrument_model"] = model
    o["w"] = spec["w"]
    o["h"] = spec["h"]
    return o, spec["w"] / 2, spec["h"] / spec["w"]


# A rectangular instrument's depths (metres out of the panel): its face, glass and case front;
# a tape drum's instrument's face stands further out (its drums' fronts under it).
FLAT = (S.FACE_Y, S.GLASS_Y, S.CASE_Y)
DEEP = (0.0080, 0.0092, 0.0098)


def rect_body(o, model, ro, H, holes, depth=FLAT):
    """A rectangular instrument's case: a black box out of the panel round a rectangular
    opening, the opening's walls down to the face (with its windows `holes`, (x0, x1, y0, y1)
    in Ro) and the cover glass."""
    hw, hh = ro, H * ro
    lip = max(0.0006, 0.05 * ro)
    ow, oh = hw - lip, hh - lip
    fy, gy, cy = depth
    corner = min(0.0015, lip)
    obj("black", case("black", outline_rect(hw, hh, corner), outline_rect(ow, oh, 0.0), cy), o)
    # The opening's walls.
    bm = bmesh.new()
    pts = box_pts(-ow, ow, -oh, oh)
    top = [bm.verts.new((x, -cy, z)) for x, z in pts]
    bot = [bm.verts.new((x, -fy + 0.0002, z)) for x, z in pts]
    walls = [bm.faces.new((top[i], top[(i + 1) % 4], bot[(i + 1) % 4], bot[i])) for i in range(4)]
    orient(bm, walls, lambda c: Vector((-c.x, 0.0, -c.z)))
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    obj("black", finish(bm, "black", "black"), o)
    cut = [box_pts(x0 * ro, x1 * ro, y0 * ro, y1 * ro) for x0, x1, y0, y1 in holes]
    obj("inst_face", holed("inst_face", "inst_face", pts, cut, -fy, slot_uvs(model, ro, H)), o, props={"backlit": True})
    g = box_pts(-ow - 0.0002, ow + 0.0002, -oh - 0.0002, oh + 0.0002)
    obj("inst_glass", plates("inst_glass", [g], -gy, "inst_glass", lambda x, z: (0.5 + x / (2 * ow), 0.5 + z / (2 * oh))), o, props={"no_shadow": True})


def outline_rect(hw, hh, corner, n=3):
    """A rectangle's outline (x, z), counter-clockwise, its corners rounded by `corner`."""
    if corner <= 0.0:
        return [(hw, -hh), (hw, hh), (-hw, hh), (-hw, -hh)]
    pts = []
    for cx, cz, a0 in ((hw - corner, hh - corner, 0), (-hw + corner, hh - corner, 90), (-hw + corner, -hh + corner, 180), (hw - corner, -hh + corner, 270)):
        for i in range(n + 1):
            a = math.radians(a0 + 90 * i / n)
            pts.append((cx + corner * math.cos(a), cz + corner * math.sin(a)))
    return pts


def tape_drum(o, name, role, ro, at, front, extra=None):
    """A tape drum (instrument_spec.py TAPES `name`) about the x axis at (x, z) `at` (Ro), its
    front `front` out of the panel: under a mount squashing it towards the panel, its strip
    round the span of angles (the rest black). It turns to its scale (part "tape")."""
    t = S.TAPES[name]
    r = t["r"] * ro
    hw = t["w"] * ro / 2
    sx, sy, sw, sh = S.STRIPS[name]
    a0, a1 = t["span"]
    segs = 72
    angles = sorted(set([a0 + 360.0 * i / segs for i in range(segs + 1)] + [a1]))
    black = patch_uv("black_patch")
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new()
    cols = []
    for deg in angles:
        a = math.radians(deg)
        y, z = -r * math.cos(a), -r * math.sin(a)
        cols.append((bm.verts.new((-hw, y, z)), bm.verts.new((hw, y, z)), deg))
    for (p0, p1, d0), (q0, q1, d1) in zip(cols, cols[1:]):
        f = bm.faces.new((p0, p1, q1, q0))
        f.normal_update()
        c = f.calc_center_median()
        if f.normal.dot(Vector((0.0, c.y, c.z))) < 0:
            f.normal_flip()
        lit = d1 <= a1 + 1e-6
        for l in f.loops:
            if not lit:
                l[uv].uv = black
                continue
            d = d0 if l.vert in (p0, p1) else d1
            tt = (d - a0) / (a1 - a0)
            left = l.vert.co.x < 0
            l[uv].uv = uv_of(sx + tt * sw, sy + (sh if left else 0.0))
    me = finish(bm, "inst_face", "inst_face")
    s = t["squash"]
    mount = obj("mount", None, o, (at[0] * ro, -(front - s * r), at[1] * ro))
    mount.scale = (1.0, s, 1.0)
    props = {"part": "tape", "role": role, "scale": table_prop(t["scale"]), "no_shadow": True}
    if t.get("modulo"):
        props["modulo"] = t["modulo"]
    props.update(extra or {})
    return obj("tape_" + name, me, mount, props=props)


def belt(o, name, role, ro, at, height, front):
    """A flat tape (instrument_spec.py FLAT_TAPES `name`): its run between the rollers, a flat
    strip `height` (Ro) tall at (x, z) `at` (Ro, the index's height), `front` out of the panel,
    its picture at rest showing the tape's `ref` at the index. The game slides the picture
    (part "belt") along its strip."""
    t = S.FLAT_TAPES[name]
    hw = t["w"] * ro / 2
    sx, sy, sw, sh = S.STRIPS[name]
    hh = height / 2

    def u(z):
        # The value shown at height z (Ro over the index).
        return uv_of(sx + S.flat_u(name, t["ref"] + z / t["per"]), 0.0)[0]

    bm = bmesh.new()
    uv = bm.loops.layers.uv.new()
    vs = [bm.verts.new((x * hw, 0.0, z * ro)) for x, z in ((-1, -hh), (1, -hh), (1, hh), (-1, hh))]
    f = bm.faces.new(vs)
    f.normal_update()
    if f.normal.y > 0:
        f.normal_flip()
    for l in f.loops:
        x, z = l.vert.co.x, l.vert.co.z / ro
        l[uv].uv = (u(z), uv_of(0.0, sy + (sh if x < 0 else 0.0))[1])
    me = finish(bm, "inst_face", "inst_face")
    props = {"part": "belt", "role": role, "scale": table_prop(S.flat_scale(name)), "no_shadow": True}
    if t.get("modulo"):
        props["modulo"] = t["modulo"]
    return obj("belt_" + name, me, o, (at[0] * ro, -front, at[1] * ro), props)


def index_line(o, ro, x0, x1, y, depth, half=0.03, pointer=None):
    """A fixed yellow index across (x0..x1, at y, Ro), a pointer from the left (its length)."""
    polys = [box_pts(x0 * ro, x1 * ro, (y - half) * ro, (y + half) * ro)]
    if pointer:
        polys.append([(x0 * ro, (y - pointer * 0.5) * ro), ((x0 + pointer) * ro, y * ro), (x0 * ro, (y + pointer * 0.5) * ro)])
    obj("inst_face", plates("inst_face", polys, -depth, "inst_face", patch("yellow_patch"), 0.0003), o, props={"no_shadow": True})


def counter_drums(o, ro, cells, lo, hi, places, lowest, role, front):
    """Counter drums in a window (lo..hi, Ro) at the cells' (x centre, width) (white digits),
    their fronts `front` out of the panel."""
    half = (hi - lo) / 2
    r = half / 0.34
    for (cx, cw), place in zip(cells, places):
        at = (cx * ro, -(front - r * ro), (lo + hi) / 2 * ro)
        props = {"part": "drum", "role": role, "place": float(place), "lowest": float(lowest), "no_shadow": True}
        obj("drum_" + role, drum("inst_face", "white", ro, cw * 0.94, r), o, at, props)


def adi(model, x):
    """An attitude indicator: the ball (squashed towards the panel) in the mask's hole turning
    with the aircraft's attitude, the bank scale on the mask with its pointer turning with the
    ball, the fixed orange aircraft, an OFF flag, the pitch trim or caging knob. A two-axis one
    (S.ADI `two_axis`): the ball turning in pitch and roll only, on its own map, the bank
    pointer at the bottom, a white W for the aircraft."""
    o, ro = root(model, x)
    spec, a = S.MODELS[model], S.ADI[model]
    two_axis = a.get("two_axis", False)
    half = spec["side"] * spec["d"] / 2
    cy, gy = a["case"], a["glass"]
    obj("black", case("black", outline_square(half, 0.004), ro + lip(ro), cy), o)
    R, hole, s, front = a["ball"] * ro, a["hole"] * ro, a["squash"], a["front"]
    edge = front - s * (R - math.sqrt(R * R - hole * hole))
    mask_y = edge + 0.0004
    prof = [(ro + lip(ro), cy - 0.0002), (ro + lip(ro) - 0.0010, cy + 0.0013), (ro, cy + 0.0008), (ro, mask_y - 0.0002)]
    obj("black", revolve("black", prof, "black"), o)
    holes = [[(hole * math.cos(2 * math.pi * i / 48), hole * math.sin(2 * math.pi * i / 48)) for i in range(48)]]
    if a["flag"]:
        x0, x1, y0, y1 = a["flag"]
        holes.append(box_pts(x0 * ro, x1 * ro, y0 * ro, y1 * ro))
        flag(o, "off", "flag_off", ro, a["flag"], 0.10, margin=0.01, y=-mask_y + 0.0003)
    rim = outline_round(ro * 1.01, 48)
    obj("inst_face", holed("inst_face", "inst_face", rim, holes, -mask_y, slot_uvs(model, ro)), o, props={"backlit": True})
    # The ball: a sphere (headings round, pitch up and down) on its map.
    bx, by, bw, bh = S.BALL2[model] if two_axis else S.BALL
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new()
    lon, lat = 36, 18
    rows = []
    for j in range(lat + 1):
        pt = 90.0 - 180.0 * j / lat
        row = []
        for i in range(lon + 1):
            hd = 360.0 * i / lon
            cp, sp = math.cos(math.radians(pt)), math.sin(math.radians(pt))
            co = Vector((cp * math.sin(math.radians(hd)), -cp * math.cos(math.radians(hd)), sp)) * R
            row.append((bm.verts.new(co), hd, pt))
        rows.append(row)
    for j in range(lat):
        for i in range(lon):
            quad = [rows[j][i], rows[j][i + 1], rows[j + 1][i + 1], rows[j + 1][i]]
            if j == 0:
                quad = [rows[j][i], rows[j + 1][i + 1], rows[j + 1][i]]
            elif j == lat - 1:
                quad = [rows[j][i], rows[j][i + 1], rows[j + 1][i]]
            f = bm.faces.new([q[0] for q in quad])
            f.normal_update()
            if f.normal.dot(f.calc_center_median()) < 0:
                f.normal_flip()
            info = {q[0]: q for q in quad}
            # (A two-axis ball's map has the nose in its middle and its seam behind: a quad
            # behind takes the far side of 180 degrees.)
            behind = any(q[1] > 180.0 for q in quad)
            for l in f.loops:
                _, hd, pt = info[l.vert]
                if pt in (90.0, -90.0):
                    # (A pole: its column's middle.)
                    hd = (sum(q[1] for q in quad if q[2] not in (90.0, -90.0)) / 2)
                if two_axis:
                    d = hd - 360.0 if hd > 180.0 or (hd == 180.0 and behind) else hd
                    u = S.ball2_u(d)
                else:
                    u = hd / 360.0
                l[uv].uv = uv_of(bx + bw * u, by + bh * (90.0 - pt) / 180.0)
    bmesh.ops.remove_doubles(bm, verts=[v for v in bm.verts if abs(abs(v.co.z) - R) < 1e-7], dist=1e-7)
    me = finish(bm, "inst_face", "inst_face")
    for p in me.polygons:
        p.use_smooth = True
    mount = obj("mount", None, o, (0.0, -(front - s * R), 0.0))
    mount.scale = (1.0, s, 1.0)
    role = "pitch_roll" if two_axis else "attitude"
    obj("ball_attitude", me, mount, props={"part": "ball", "role": role, "no_shadow": True})
    # The bank pointer: a white triangle at the top of the ball (a two-axis one's at the
    # bottom), pointing at the scale.
    rp0, rp1 = a["hole"] - 0.10, a["hole"] - 0.01
    depth = front - s * (R - math.sqrt(max(R * R - (rp0 * ro) ** 2, 0.0))) + 0.0005
    k = -1.0 if two_axis else 1.0
    tri = [(-0.045 * ro, k * rp0 * ro), (0.045 * ro, k * rp0 * ro), (0.0, k * rp1 * ro)]
    obj("needle_roll", plates("inst_face", [tri], 0.0, "inst_face", patch("white_patch"), 0.0003), o, (0.0, -depth, 0.0),
        {"part": "needle", "role": "roll", "scale": table_prop(S.BANK), "no_shadow": True})
    w, t = 0.035, 0.065
    sym = []
    if two_axis:
        # The aircraft: a white W between its wings.
        pts = [(-0.46, 0.0), (-0.17, 0.0), (-0.085, -0.10), (0.0, 0.0), (0.085, -0.10), (0.17, 0.0), (0.46, 0.0)]
        for (ax, az), (bx_, bz) in zip(pts, pts[1:]):
            dx, dz = bx_ - ax, bz - az
            n = math.hypot(dx, dz)
            nx, nz = -dz / n * w / 2, dx / n * w / 2
            # (Each stroke a little longer, so the corners close.)
            ex, ez = dx / n * w / 3, dz / n * w / 3
            sym.append([((ax - ex + nx) * ro, (az - ez + nz) * ro), ((ax - ex - nx) * ro, (az - ez - nz) * ro),
                        ((bx_ + ex - nx) * ro, (bz + ez - nz) * ro), ((bx_ + ex + nx) * ro, (bz + ez + nz) * ro)])
        colour = "white_patch"
    else:
        # The aircraft: orange wings with their tips turned down, a dot in the middle.
        for sx in (-1, 1):
            x0, x1 = sorted((sx * 0.13, sx * 0.48))
            sym.append(box_pts(x0 * ro, x1 * ro, -w * ro / 2, w * ro / 2))
            xi = sx * 0.13
            sym.append(box_pts(min(xi, xi + sx * w) * ro, max(xi, xi + sx * w) * ro, -t * ro, w * ro / 2 - 0.0001))
        sym.append(box_pts(-0.025 * ro, 0.025 * ro, -0.025 * ro, 0.025 * ro))
        colour = "orange_patch"
    obj("inst_face", plates("inst_face", sym, -(front + 0.0007), "inst_face", patch(colour), 0.0004), o, props={"no_shadow": True})
    glass(o, ro, gy)
    c = half - 0.0045
    for sx, sz in ((-1, 1), (1, 1), (-1, -1)):
        screw(o, sx * c, sz * c, -cy)
    obj("rubber", cylinder("rubber", "rubber", 0.0058, -cy + 0.0005, -cy - 0.0095, 16, 0.0004), o, (half - 0.003, 0.0, -half + 0.003))
    return o


def hsi(model, x):
    """The horizontal situation indicator: a square face behind a square glass filling the
    case's front, its bottom corners bevelled clear of the heading and course knobs there; the
    compass card turning against the heading, the bearing pointer and the course arrow (to the
    waypoint) over it, the range and course counters in the face's upper corners, the fixed
    aircraft."""
    o, ro = root(model, x)
    spec = S.MODELS[model]
    half = spec["side"] * spec["d"] / 2
    ow = S.HSI_FACE * ro
    # The knobs in the case's bottom corners (centre in from the corner, radius) and the bevels
    # (45 degrees) KNOB_CLEAR off them.
    knob_in, knob_r = 0.003, 0.0058
    kc = half - knob_in
    t = 2 * kc - (knob_r + KNOB_CLEAR) * math.sqrt(2.0)
    cut_len = 2 * ow - t

    def opening_pts(e=0.0):
        """The opening (grown by e), counter-clockwise from the bottom right."""
        w = ow + e
        c = cut_len - e * (2.0 - math.sqrt(2.0))
        return [(w - c, -w), (w, -w + c), (w, w), (-w, w), (-w, -w + c), (-w + c, -w)]

    opening = opening_pts()
    obj("black", case("black", outline_square(half, 0.004), opening, S.CASE_Y), o)
    # The opening's walls down to the face.
    bm = bmesh.new()
    top = [bm.verts.new((x_, -S.CASE_Y, z)) for x_, z in opening]
    bot = [bm.verts.new((x_, -S.FACE_Y + 0.0002, z)) for x_, z in opening]
    n = len(opening)
    walls = [bm.faces.new((top[i], top[(i + 1) % n], bot[(i + 1) % n], bot[i])) for i in range(n)]
    orient(bm, walls, lambda c: Vector((-c.x, 0.0, -c.z)))
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    obj("black", finish(bm, "black", "black"), o)
    # The face: the slot is the whole square.
    k = S.HSI_COUNTER
    lo, hi = k["window"]
    cut = []
    for spec_c in S.HSI_COUNTERS.values():
        xs = spec_c["x"]
        cut.append(box_pts((xs[0] - k["w"] / 2) * ro, (xs[-1] + k["w"] / 2) * ro, lo * ro, hi * ro))
    sx0, sy0, sw0, sh0 = S.slot_rect(model)
    face_uvs = lambda x_, z: uv_of(sx0 + sw0 * (0.5 + x_ / (2 * ow)), sy0 + sh0 * (0.5 - z / (2 * ow)))
    obj("inst_face", holed("inst_face", "inst_face", opening, cut, -S.FACE_Y, face_uvs), o, props={"backlit": True})
    for role, spec_c in S.HSI_COUNTERS.items():
        cells = [(cx, k["w"]) for cx in spec_c["x"]]
        counter_drums(o, ro, cells, lo, hi, spec_c["places"], spec_c["places"][-1], role, S.FACE_Y - 0.0003)
    # The card.
    r = S.HSI_CARD * ro
    sx, sy, sw, sh = S.slot_rect("hsi_card")
    uvs = lambda x_, z: uv_of(sx + sw * (0.5 + x_ / (2 * r)), sy + sh * (0.5 - z / (2 * r)))
    obj("card_heading", flat("inst_face", outline_round(r, 48), 0.0, "inst_face", uvs), o, (0.0, -S.FACE_Y - 0.0006, 0.0),
        {"part": "needle", "role": "heading", "scale": table_prop(S.HEADING), "no_shadow": True})
    # The pointers and the aircraft, drawn for a card of HSI_CARD_DRAWN, at the card's size.
    g = S.HSI_CARD / S.HSI_CARD_DRAWN

    def pts(p):
        return [(a * g * ro, b * g * ro) for a, b in p]

    # The bearing pointer: a thin white bar with an arrow head, its tail through the centre.
    bp = [(-0.012, -0.60), (0.012, -0.60), (0.012, 0.47), (0.045, 0.47), (0.0, 0.62), (-0.045, 0.47), (-0.012, 0.47)]
    obj("needle_bearing", plates("inst_face", [pts(bp)], 0.0, "inst_face", patch("white_patch"), S.NEEDLE_T), o, (0.0, -S.NEEDLE_Y, 0.0),
        {"part": "needle", "role": "bearing", "scale": table_prop(S.RELATIVE), "park": S.BEARING_PARK, "no_shadow": True})
    # The course arrow: yellow, its head and tail, the deviation bar in the middle.
    ca = [
        [(-0.016, 0.20), (0.016, 0.20), (0.016, 0.40), (0.055, 0.40), (0.0, 0.54), (-0.055, 0.40), (-0.016, 0.40)],
        box_pts(-0.016, 0.016, -0.52, -0.20),
        box_pts(-0.014, 0.014, -0.17, 0.17),
    ]
    obj("needle_course", plates("inst_face", [pts(p) for p in ca], 0.0, "inst_face", patch("yellow_patch"), S.NEEDLE_T), o, (0.0, -S.NEEDLE_Y - 0.0007, 0.0),
        {"part": "needle", "role": "course", "scale": table_prop(S.RELATIVE), "no_shadow": True})
    # The aircraft: orange, fixed over the centre.
    ac = [box_pts(-0.016, 0.016, -0.13, 0.11), box_pts(-0.12, 0.12, 0.0, 0.035), box_pts(-0.055, 0.055, -0.13, -0.10)]
    obj("inst_face", plates("inst_face", [pts(p) for p in ac], -S.HUB_Y - 0.0006, "inst_face", patch("orange_patch"), 0.0004), o, props={"no_shadow": True})
    # The glass over the opening.
    gl = opening_pts(0.0002)
    obj("inst_glass", plates("inst_glass", [gl], -S.GLASS_Y, "inst_glass", lambda x_, z: (0.5 + x_ / (2 * ow), 0.5 + z / (2 * ow))), o, props={"no_shadow": True})
    for sx_ in (-1, 1):
        obj("rubber", cylinder("rubber", "rubber", knob_r, -S.CASE_Y + 0.0005, -S.CASE_Y - 0.0095, 16, 0.0004), o, (sx_ * kc, 0.0, -kc))
    return o


# Case front left between a knob and the HSI's bevelled glass (m).
KNOB_CLEAR = 0.0012


def drum_tape(model, x):
    """The F-16-style tape instrument (AOA, VVI): a drum tape behind a tall window, the yellow
    index across it with its pointer from the left."""
    o, ro, H = rect_root(model, x)
    window = (-0.62, 0.62, -2.25, 2.25)
    rect_body(o, model, ro, H, [window], DEEP)
    tape_drum(o, S.DRUM_TAPE[model], "value", ro, (0.0, 0.0), DEEP[0] - 0.0004)
    index_line(o, ro, -0.62, 0.62, 0.0, DEEP[0] + 0.0005, 0.035, pointer=0.40)
    return o


def bar_tape(model, x):
    """An engine tape instrument (the A-6's, the F-14's): the left and right engines' white bars
    rising in their windows either side of the scale, the red lines across them."""
    name, full, step, div, limit = S.ENGINE_TAPES[model]
    o, ro, H = rect_root(model, x)
    top, bottom = S.ENGINE_SCALE
    windows = [(x0, x1, bottom, top) for x0, x1 in S.ENGINE_BARS]
    rect_body(o, model, ro, H, windows)
    backing = [box_pts((x0 - 0.04) * ro, (x1 + 0.04) * ro, (bottom - 0.04) * ro, (top + 0.04) * ro) for x0, x1 in S.ENGINE_BARS]
    obj("inst_face", plates("inst_face", backing, -0.0008, "inst_face", patch("mask")), o)
    for (x0, x1), role in zip(S.ENGINE_BARS, ("value", "aux")):
        bar = plates("inst_face", [box_pts(x0 * ro, x1 * ro, 0.0, (top - bottom) * ro)], 0.0, "inst_face", patch("white_patch"))
        obj("bar_" + role, bar, o, (0.0, -0.0011, bottom * ro), {"part": "bar", "role": role, "scale": table_prop([(0.0, 0.0), (full, 1.0)]), "no_shadow": True})
    ly = bottom + (top - bottom) * min(limit / full, 1.0)
    reds = [box_pts(x0 * ro, x1 * ro, (ly - 0.025) * ro, (ly + 0.025) * ro) for x0, x1 in S.ENGINE_BARS]
    obj("inst_face", plates("inst_face", reds, -S.FACE_Y - 0.0003, "inst_face", patch("red"), 0.0002), o, props={"no_shadow": True})
    return o


def f111(model, x):
    """The F-111's tape instrument: three flat tapes on rollers behind the window, the yellow
    index line across them, the counters' drums under them."""
    f = S.F111[model]
    o, ro, H = rect_root(model, x)
    top, bottom = S.F111_WINDOW
    chi, clo = S.F111_COUNTER
    holes = [(x0, x1, bottom, top) for _, x0, x1, _, _ in f["columns"]]
    cells = []
    for c in f["counters"]:
        cs = S.counter_cells(c)
        cells.append(cs)
        holes += [(cx - cw / 2 + 0.012, cx + cw / 2 - 0.012, clo + 0.03, chi - 0.03) for cx, cw in cs]
    rect_body(o, model, ro, H, holes, DEEP)
    mid = (top + bottom) / 2
    # The tapes' flat runs (their rollers behind the face), on a black back plate.
    for _, x0, x1, strip, role in f["columns"]:
        belt(o, strip, role, ro, ((x0 + x1) / 2, mid), top - bottom + 0.10, DEEP[0] - 0.0004)
    back = box_pts(-0.97 * ro, 0.97 * ro, (bottom - 0.08) * ro, (top + 0.08) * ro)
    obj("black", plates("black", [back], -(DEEP[0] - 0.0012), "black", lambda x, z: (0.0, 0.0)), o)
    index_line(o, ro, -0.96, 0.96, mid, DEEP[0] + 0.0005, 0.025)
    for c, cs in zip(f["counters"], cells):
        _, _, _, places, _, role, _ = c
        counter_drums(o, ro, cs, clo + 0.03, chi - 0.03, places, places[-1], role, DEEP[0] - 0.0003)
    return o


def pointer_scale(model, x):
    """A pointer scale (the F-14's): the white pointer sliding down the scale to the value, a
    hollow one to the second value."""
    name, top, bottom, step, tick, second = S.POINTER_SCALES[model]
    o, ro, H = rect_root(model, x)
    rect_body(o, model, ro, H, [])
    t0, t1 = S.POINTER_SPAN

    def y_of(v):
        return H - 2 * H * (t0 + (t1 - t0) * (v - top) / (bottom - top))

    table = sorted([(top, y_of(top) * ro), (bottom, y_of(bottom) * ro)])
    tip, back, hh = S.POINTER_SHAPE
    solid = [(tip * ro, 0.0), (back * ro, -hh * ro), (back * ro, hh * ro)]
    obj("slider_value", plates("inst_face", [solid], 0.0, "inst_face", patch("ink"), S.NEEDLE_T), o, (0.0, -S.NEEDLE_Y, 0.0),
        {"part": "slider", "role": "value", "scale": table_prop(table), "no_shadow": True})
    if second:
        # The hollow one: three thin bars round the same triangle.
        pts = [Vector(p) for p in solid]
        bars = []
        for i in range(3):
            a, b = pts[i], pts[(i + 1) % 3]
            n = Vector((-(b - a).y, (b - a).x)).normalized() * 0.03 * ro
            bars.append([(a + n).to_tuple(), (b + n).to_tuple(), (b - n).to_tuple(), (a - n).to_tuple()])
        obj("slider_aux", plates("inst_face", bars, 0.0, "inst_face", patch("ink"), S.NEEDLE_T), o, (0.0, -S.NEEDLE_Y + 0.0007, 0.0),
            {"part": "slider", "role": "aux", "scale": table_prop(table), "no_shadow": True})
    return o


def slip(model, x):
    """The slip tube (the A-6's): the black ball rolling along the tube's arc between the wires."""
    o, ro, H = rect_root(model, x)
    rect_body(o, model, ro, H, [])
    t = S.SLIP_TUBE
    spec = {"role": "value", "table": S.SLIP_ROLL, "r": t["r"], "size": t["ball"]}
    ball(o, ro, spec, at=(0.0, t["y"] + t["r"]), y=-S.FACE_Y - 0.4 * t["ball"] * ro)
    return o


def fuel_panel(model, x):
    """A fuel quantity panel: the total's needle on its dial, the total's and the bingo fuel's
    counter drums, the bingo setting knob."""
    o, ro, H = rect_root(model, x)
    L = S.FUEL_PANEL_LAYOUT
    u = 2 * H / 30
    counters = S.fuel_counters(model)
    holes = []
    for role, cx, cyc, cell, ht in counters:
        x0 = cx - 2.5 * cell
        holes.append((x0 + 0.01, x0 + 3 * cell - 0.005, cyc - ht * 0.42, cyc + ht * 0.42))
    rect_body(o, model, ro, H, holes)
    for (role, cx, cyc, cell, ht), (x0, x1, lo, hi) in zip(counters, holes):
        cells = [(cx - 2.5 * cell + cell * (i + 0.5), cell) for i in range(3)]
        counter_drums(o, ro, cells, lo, hi, [10000, 1000, 100], 100, role, S.FACE_Y - 0.0003)
    cy, R = H - L["dial"] * u, L["radius"] * u
    needle(o, "value", ro * R, mirrored(S.NEEDLES["gauge"]), S.FUEL_PANEL, at=(0.0, cy / R), name="needle_value")
    obj("black", cylinder("black", "black", 0.08 * R * ro, -S.NEEDLE_Y + 0.0002, -S.HUB_Y, 16), o, (0.0, 0.0, cy * ro), props={"no_shadow": True})
    hw, hh = ro, H * ro
    for sx, sz in ((-1, 1), (1, 1), (-1, -1)):
        screw(o, sx * (hw - 0.0035), sz * (hh - 0.0035), -S.CASE_Y, 0.0016)
    obj("rubber", cylinder("rubber", "rubber", 0.0045, -S.CASE_Y + 0.0005, -S.CASE_Y - 0.008, 16, 0.0004), o, (hw - 0.0045, 0.0, -hh + 0.0045))
    return o


def fuel_f15e(model, x):
    """The F-15E's FUEL QTY (instrument_spec.py FUEL_F15E): the internal fuel's pointer and the
    bingo index on its dial, the total's counter drums, the LEFT and RIGHT counters' (the total
    halved, up to the feed tanks' fuel), the tank selector's knob, the BINGO knob."""
    o, ro, H = rect_root(model, x)
    L = S.FUEL_F15E
    tx, lo, hi, cell = L["total"]
    slo, shi, scell = L["side_window"]
    holes = [(tx - 2.5 * cell + 0.01, tx + 0.5 * cell - 0.005, lo + 0.02, hi - 0.02)]
    for sx, _ in L["sides"]:
        holes.append((sx - 2.0 * scell + 0.01, sx - 0.005, slo + 0.02, shi - 0.02))
    rect_body(o, model, ro, H, holes)
    cells = [(tx - 2.5 * cell + cell * (i + 0.5), cell) for i in range(3)]
    counter_drums(o, ro, cells, lo + 0.02, hi - 0.02, [10000, 1000, 100], 100, "value", S.FACE_Y - 0.0003)
    for sx, _ in L["sides"]:
        cells = [(sx - 2.0 * scell + scell * (i + 0.5), scell) for i in range(2)]
        half = (shi - slo - 0.04) / 2
        r = half / 0.34
        for (ccx, cw), place in zip(cells, (1000, 100)):
            at = (ccx * ro, -(S.FACE_Y - 0.0003 - r * ro), (slo + shi) / 2 * ro)
            props = {"part": "drum", "role": "value", "place": float(place), "lowest": 100.0, "divide": 2.0, "limit": L["feed"], "no_shadow": True}
            obj("drum_value", drum("inst_face", "white", ro, cw * 0.94, r), o, at, props)
    (cx, cy), R = L["dial"], L["radius"]
    full = [(0.0, S.interp(S.FUEL_INTL, 0.0)), (S.FUEL_INTL_FULL, S.interp(S.FUEL_INTL, S.FUEL_INTL_FULL))]
    needle(o, "value", ro * R, mirrored(S.NEEDLES["fuel"]), full, at=(cx / R, cy / R), props={"divide": 1000.0}, name="needle_value")
    needle(o, "aux", ro * R, mirrored(S.NEEDLES["bug"]), S.FUEL_INTL, lift=-0.0012, at=(cx / R, cy / R), props={"divide": 1000.0}, name="needle_bingo")
    obj("black", cylinder("black", "black", 0.09 * R * ro, -S.NEEDLE_Y + 0.0002, -S.HUB_Y, 16), o, (cx * ro, 0.0, cy * ro), props={"no_shadow": True})
    hw, hh = ro, H * ro
    for sx, sz in ((-1, 1), (1, -1), (-1, -1)):
        screw(o, sx * (hw - 0.0035), sz * (hh - 0.0035), -S.CASE_Y, 0.0016)
    # The tank selector: a pointer knob over its legends; the BINGO knob.
    kx, ky, kr = L["knob"]
    obj("dark", cylinder("dark", "dark", kr * ro, -S.CASE_Y + 0.0005, -S.CASE_Y - 0.004, 16), o, (kx * ro, 0.0, ky * ro))
    bar = flat("metal", box_pts(-0.25 * kr * ro, 0.25 * kr * ro, -1.25 * kr * ro, 1.25 * kr * ro), 0.0, "metal", patch("hub"), 0.008)
    kn = obj("metal", bar, o, (kx * ro, -S.CASE_Y - 0.004, ky * ro))
    kn.rotation_euler = (0.0, math.radians(-35.0), 0.0)
    bx, by, br = L["bingo"]
    obj("rubber", cylinder("rubber", "rubber", br * ro, -S.CASE_Y + 0.0005, -S.CASE_Y - 0.007, 16, 0.0003), o, (bx * ro, 0.0, by * ro))
    return o


x = 0.0
for model, spec in S.MODELS.items():
    builders = {
        "alt": altimeter,
        "radalt": radalt,
        "dial": scale_dial,
        "adi": adi,
        "hsi": hsi,
        "drum_tape": drum_tape,
        "bar_tape": bar_tape,
        "f111": f111,
        "pointer_scale": pointer_scale,
        "slip": slip,
        "fuel_panel": fuel_panel,
        "fuel_f15e": fuel_f15e,
    }
    builders[spec["kind"]](model, x)
    x += 0.12

bpy.ops.wm.save_as_mainfile(filepath=out)
print("instruments: saved", out)
