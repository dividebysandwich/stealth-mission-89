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
    return (px / S.ATLAS, 1.0 - py / S.ATLAS)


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
    round hole of radius `hole`."""
    bm = bmesh.new()
    front = [bm.verts.new((x, -depth, z)) for x, z in outline]
    back = [bm.verts.new((x, 0.0, z)) for x, z in outline]
    edges = [bm.edges.new((front[i], front[(i + 1) % len(front)])) for i in range(len(front))]
    ring = [bm.verts.new((hole * math.cos(2 * math.pi * i / ROUND), -depth, hole * math.sin(2 * math.pi * i / ROUND))) for i in range(ROUND)]
    edges += [bm.edges.new((ring[i], ring[(i + 1) % ROUND])) for i in range(ROUND)]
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


def glass(parent, ro):
    r = ro + 0.0004
    pts = [(r * math.cos(2 * math.pi * i / ROUND), r * math.sin(2 * math.pi * i / ROUND)) for i in range(ROUND)]
    obj("inst_glass", flat("inst_glass", pts, -S.GLASS_Y, "inst_glass", lambda x, z: (0.5 + x / (2 * r), 0.5 + z / (2 * r))), parent, props={"no_shadow": True})


def hub(parent, ro, radius, mat="black"):
    obj(mat, cylinder(mat, mat, radius * ro, -S.NEEDLE_Y + 0.0002, -S.HUB_Y, 16), parent, props={"no_shadow": True})


def flag(parent, role, strip, ro, window, slide, margin=0.02):
    """A flag plate just behind the face, filling its window (x0, x1, y0, y1 in Ro) when shown;
    the game slides it down by `slide` (metres, up if negative) out of sight."""
    x0, x1, y0, y1 = window
    cx, cz = (x0 + x1) / 2 * ro, (y0 + y1) / 2 * ro
    hw, hh = ((x1 - x0) / 2 + margin) * ro, ((y1 - y0) / 2 + margin * 0.5) * ro
    sx, sy, sw, sh = S.STRIPS[strip]

    def uvs(x, z):
        return uv_of(sx + sw * (0.5 + x / (2 * hw)), sy + sh * (0.5 - z / (2 * hh)))

    me = flat("inst_face", [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)], 0.0, "inst_face", uvs)
    return obj("flag_" + role, me, parent, (cx, -S.FACE_Y + 0.0002, cz), {"part": "flag", "role": role, "slide": slide * ro, "no_shadow": True})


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


def ball(o, ro, spec):
    """The inclinometer's ball: a black sphere at the bottom of its tube, turning about the
    dial's centre with the slip."""
    bm = bmesh.new()
    size = spec["size"] * ro
    bmesh.ops.create_uvsphere(bm, u_segments=10, v_segments=6, radius=size, matrix=Matrix.Translation((0.0, 0.0, -spec["r"] * ro)))
    uv = bm.loops.layers.uv.new()
    for f in bm.faces:
        for l in f.loops:
            l[uv].uv = (0.0, 0.0)
    me = finish(bm, "black", "black")
    obj("ball_" + spec["role"], me, o, (0.0, -S.FACE_Y - size - 0.0002, 0.0), {"part": "needle", "role": spec["role"], "scale": table_prop(spec["table"]), "no_shadow": True})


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


x = 0.0
for model, spec in S.MODELS.items():
    {"alt": altimeter, "radalt": radalt, "dial": scale_dial}[spec["kind"]](model, x)
    x += 0.12

bpy.ops.wm.save_as_mainfile(filepath=out)
print("instruments: saved", out)
