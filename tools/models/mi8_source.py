"""Converts the Sketchfab "Mi-8MTV (USSR)" by 42manako (CC BY-NC 4.0, https://skfb.ly/pLV7A,
7.3k triangles, textured) into the game's source mesh assets-src/blend/mi8.blend, which
tools/models/mi8.py builds the Hip (`drones_107`) from:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/mi8_source.py -- <dir>/mi-8mtv_ussr.glb

The source is a triangle soup (no shared vertices) in its own units (`UNITS_PER_M`, from the
rotor's 10.645 m radius), nose along +x, left along +y. It is welded, turned into the game's
frame (metres, x right, y forward, z up; the origin on the ground under the rotor hub, all
wheels on the ground) and split into:

- `mi8_body`: everything that does not turn. Each face takes the colour of its texture at its
  corners and middle, snapped to a paint role (its material `pal_NNN`, NNN the role's colour
  byte; mi8.py maps them to paints). The painted round windows and red stars become their own
  faces lying on the skin (`decals`), traced from the texture. The glazing is its own mesh in
  the source (a transparent material): it becomes glass faces turned outwards. Open sheets
  (the source draws both sides of every face, the game only the front) get back faces.
- `mi8_rotor`: the main rotor's hub and five blades about the hub (the origin), the blades
  straightened from their droop at rest to a slight upward coning, since the game spins them.
- `mi8_tail_rotor`: the tail rotor about its hub, which `mi8_frame` places.
- `mi8_body_lod1`, `mi8_body_lod2`: the body decimated for the far detail levels.
- `mi8_frame`: an empty holding the hub, tail hub and light positions (custom properties).
"""

import collections
import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(ROOT, "assets-src", "blend", "mi8.blend")

# Source units per metre: the main rotor's blade tips lie 99.9 units from the hub (10.645 m).
UNITS_PER_M = 99.9 / 10.645
WELD = 0.005
# The main rotor's axis (source x, y) and the height above which parts on it turn.
HUB_XY = (-1.5, -0.1)
HUB_Z = 22.0  # the blade sleeves' height
HUB_TURNS_Z = 16.5
HUB_REACH = 25.0
BLADE_ROOT = 19.0  # the blades' roots lie this far from the axis
BLADE_MIN_SIZE = 40.0
# The tail rotor: parts aft of TAIL_X on the pylon's left (source +y), above TAIL_Z.
TAIL_X, TAIL_Y, TAIL_Z = -104.0, 2.0, 4.0
# Main blades: coning (degrees) they are straightened to.
CONING_DEG = 1.5
# The cockpit's middle (source units): the glazing faces away from it.
COCKPIT = Vector((42.0, 0.0, -4.0))
# Paint roles (colour bytes; mi8.py maps them to paints).
GREEN_L, GREEN_D, BELLY, METAL, DARK, BLACK, GLASS, WINDOW, RED, BLADE = 164, 170, 241, 232, 235, 239, 144, 145, 147, 236
# Parts this many faces or more, green on the whole: their bright grey faces looking up are the
# camouflage's palest patches, not the underside's grey.
PAINTED_PART_FACES = 20
UP_NZ = 0.3
# Decals: minimum blob areas (texture pixels of the 1024 atlas) and the windows' colour test.
WINDOW_MIN_PX, STAR_MIN_PX = 150, 300
DECAL_LIFT_M = 0.012
# Triangle budgets of the far levels.
LOD_TRIS = (1800, 450)


def role(c):
    """Paint role of a texture colour (the image's stored sRGB, 0..1; the texture is dark)."""
    r, g, b = (v * 255 for v in c)
    lum = 0.2126 * r + 0.7152 * g + 0.0722 * b
    if r > 100 and r > 2.0 * g and r > 2.0 * b:
        return RED
    if lum < 15:
        return BLACK
    if lum < 38:
        return DARK
    # Green: the camouflage's two tones; grey: the underside and the metal parts.
    green = g - (r + b) / 2
    if green >= GREEN_MIN:
        return GREEN_D if green >= DARK_GREEN or lum < 62 else GREEN_L
    return BELLY if lum > 75 else METAL


def greenness(c):
    r, g, b = (v * 255 for v in c)
    return g - (r + b) / 2


# Greenness (G over the mean of R and B) of the camouflage, and of its dark tone.
GREEN_MIN = 4.0
DARK_GREEN = 10.5


def image_array(im):
    a = np.empty(im.size[0] * im.size[1] * 4, np.float32)
    im.pixels.foreach_get(a)
    return a.reshape(im.size[1], im.size[0], 4)


def texture_of(mat):
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    n = bsdf.inputs["Base Color"].links[0].from_node
    while n.type != "TEX_IMAGE":
        n = [link.from_node for i in n.inputs for link in i.links][0]
    return n.image


def sample(img, uvs):
    h, w, _ = img.shape
    pts = list(uvs) + [np.mean(uvs, axis=0)]
    cs = [img[min(h - 1, int((u[1] % 1.0) * h)), min(w - 1, int((u[0] % 1.0) * w)), :3] for u in pts]
    return np.mean(cs, axis=0)


def islands(faces):
    inside, seen, out = set(faces), set(), []
    for f in faces:
        if f in seen:
            continue
        part, stack = [], [f]
        seen.add(f)
        while stack:
            g = stack.pop()
            part.append(g)
            for e in g.edges:
                for h in e.link_faces:
                    if h in inside and h not in seen:
                        seen.add(h)
                        stack.append(h)
        out.append(part)
    return out


def extent(part):
    vs = {v for f in part for v in f.verts}
    lo = Vector([min(v.co[i] for v in vs) for i in range(3)])
    hi = Vector([max(v.co[i] for v in vs) for i in range(3)])
    return lo, hi


def blobs(mask, min_px):
    """Connected pixel blobs of a boolean mask: lists of (row, col)."""
    h, w = mask.shape
    seen = np.zeros_like(mask)
    out = []
    for r0, c0 in zip(*np.nonzero(mask)):
        if seen[r0, c0]:
            continue
        stack, px = [(r0, c0)], []
        seen[r0, c0] = True
        while stack:
            r, c = stack.pop()
            px.append((r, c))
            for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                rr, cc = r + dr, c + dc
                if 0 <= rr < h and 0 <= cc < w and mask[rr, cc] and not seen[rr, cc]:
                    seen[rr, cc] = True
                    stack.append((rr, cc))
        if len(px) >= min_px:
            out.append(np.array(px, float))
    return out


class UvLookup:
    """The body's triangles in UV space: a UV point -> its 3D point and the face's normal."""

    def __init__(self, tris):
        # tris: [(uv0, uv1, uv2, p0, p1, p2, normal)], each moved into the unit UV tile (the
        # source's UVs lie in the one below it).
        self.tris = []
        for a, b, c, *rest in tris:
            off = Vector((math.floor((a.x + b.x + c.x) / 3), math.floor((a.y + b.y + c.y) / 3)))
            self.tris.append((a - off, b - off, c - off, *rest))

    def find(self, u, v):
        for a, b, c, pa, pb, pc, n in self.tris:
            d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
            if abs(d) < 1e-12:
                continue
            l1 = ((b[1] - c[1]) * (u - c[0]) + (c[0] - b[0]) * (v - c[1])) / d
            l2 = ((c[1] - a[1]) * (u - c[0]) + (a[0] - c[0]) * (v - c[1])) / d
            l3 = 1 - l1 - l2
            if min(l1, l2, l3) >= -1e-4:
                return pa * l1 + pb * l2 + pc * l3, n
        return None


def decals(img, lookup, scale):
    """The texture's painted round windows and red stars as faces on the skin: [(points, role)]."""
    h, w, _ = img.shape
    rgb = img[:, :, :3] * 255
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    lum = 0.2126 * r + 0.7152 * g + 0.0722 * b
    # The windows: blue-grey discs (bluer than the green paint around them); the stars red.
    window = (b > r + 15) & (b >= g + 2) & (lum > 70)
    star = (r > 100) & (r > 2.0 * g) & (r > 2.0 * b)
    out = []
    for mask, min_px, kind in ((window, WINDOW_MIN_PX, WINDOW), (star, STAR_MIN_PX, RED)):
        for px in blobs(mask, min_px):
            cy, cx = px.mean(axis=0)
            dist = np.hypot(px[:, 0] - cy, px[:, 1] - cx)
            rad = dist.max()
            if kind == WINDOW:
                # Round windows only (the cockpit's panes are covered by the glazing).
                if len(px) < 0.6 * math.pi * rad * rad:
                    continue
                ring = [(cx + rad * math.cos(a), cy + rad * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 13)[:-1]]
            else:
                tip = px[dist.argmax()]
                a0 = math.atan2(tip[0] - cy, tip[1] - cx)
                ring = []
                for k in range(10):
                    rr = rad if k % 2 == 0 else rad * 0.4
                    a = a0 + k * math.pi / 5
                    ring.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
            # Blender's pixel rows run up from the image's bottom, like UV v.
            pts = [lookup.find(x / w, y / h) for x, y in [(cx, cy)] + ring]
            if any(p is None for p in pts):
                print("decal off the mesh", kind, round(cx), round(cy))
                continue
            n = sum((p[1] for p in pts), Vector()).normalized()
            lifted = [p[0] + n * DECAL_LIFT_M * scale for p in pts]
            centre, rim = lifted[0], lifted[1:]
            # The ring's turn in the texture says nothing of the skin's side: face along the skin.
            if (rim[1] - rim[0]).cross(rim[2] - rim[0]).dot(n) < 0:
                rim.reverse()
            for k in range(len(rim)):
                out.append(([centre, rim[k], rim[(k + 1) % len(rim)]], kind))
    return out


def new_object(name, faces):
    """An object of [(points, role)] with materials pal_NNN by role."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    slots = {}
    for pts, r in faces:
        try:
            f = bm.faces.new([bm.verts.new(p) for p in pts])
        except ValueError:
            continue
        if r not in slots:
            slots[r] = len(slots)
            me.materials.append(bpy.data.materials.get("pal_%03d" % r) or bpy.data.materials.new("pal_%03d" % r))
        f.material_index = slots[r]
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def baked(ob):
    """`ob`'s mesh in world space. The source's nodes scale by a negative factor, which mirrors
    the faces' winding: those are reversed (UVs with them) to keep the fronts outside."""
    me = ob.data
    me.transform(ob.matrix_world)
    if ob.matrix_world.determinant() < 0:
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:])
        bm.to_mesh(me)
        bm.free()
    return me


def decimated(ob, name, tris):
    """A copy of `ob` collapsed to about `tris` triangles."""
    me = ob.data.copy()
    me.name = name
    dup = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(dup)
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.003)
    bm.to_mesh(me)
    bm.free()
    mod = dup.modifiers.new("d", "DECIMATE")
    mod.ratio = min(1.0, tris / max(1, len(me.polygons)))
    bpy.context.view_layer.objects.active = dup
    dup.select_set(True)
    bpy.ops.object.modifier_apply(modifier=mod.name)
    return dup


def main():
    src = sys.argv[sys.argv.index("--") + 1]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=src)
    meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    glass_ob = min(meshes, key=lambda o: len(o.data.polygons))
    body_ob = max(meshes, key=lambda o: len(o.data.polygons))
    img = image_array(texture_of(body_ob.data.materials[0]))

    # The body with each face's role and UV corners, welded.
    me = baked(body_ob)
    uv = me.uv_layers.active.data
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.faces.ensure_lookup_table()
    colours = {}
    uvs = {}
    for p, f in zip(me.polygons, bm.faces):
        cu = [tuple(uv[i].uv) for i in p.loop_indices]
        uvs[f] = cu
        colours[f] = sample(img, cu)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=WELD)
    bm.faces.ensure_lookup_table()
    bm.normal_update()
    roles = {f: role(colours[f]) for f in bm.faces}

    # The frame: ground under the wheels (nose and main gear levelled), hub over the origin.
    s = UNITS_PER_M
    nose_low = min(v.co.z for v in bm.verts if v.co.x > 20)
    main_low = min(v.co.z for v in bm.verts if -25 < v.co.x < -5)
    nose_x = next(v.co.x for v in bm.verts if v.co.z == nose_low)
    main_x = next(v.co.x for v in bm.verts if v.co.z == main_low)
    pitch = math.atan2(main_low - nose_low, nose_x - main_x)
    hx, hy = HUB_XY

    def frame(p):
        # Source (x fwd, y left, z up) -> game (x right, y fwd, z up), metres; pitched nose up
        # about the main wheels' ground point.
        dx, dz = p.x - main_x, p.z - main_low
        c, sn = math.cos(pitch), math.sin(pitch)
        fx, fz = dx * c - dz * sn, dx * sn + dz * c
        return Vector((-(p.y - hy) / s, (fx + main_x - hx) / s, fz / s))

    # Split: main rotor, tail rotor, body.
    parts = islands(list(bm.faces))
    main_rotor, tail_rotor, body, two_sided = [], [], [], set()
    for part in parts:
        lo, hi = extent(part)
        c = (lo + hi) / 2
        size = hi - lo
        on_axis = math.hypot(c.x - hx, c.y - hy) < HUB_REACH and lo.z > HUB_TURNS_Z
        blade = max(size.x, size.y) > BLADE_MIN_SIZE and lo.z > 10 and c.x > -70
        if blade:
            for f in part:
                roles[f] = BLADE
        if on_axis or blade:
            main_rotor += part
        elif c.x < TAIL_X and lo.y > TAIL_Y and c.z > TAIL_Z:
            if max(size.x, size.z) > 8:
                for f in part:
                    roles[f] = BLADE
            tail_rotor += part
        else:
            body += part
            if len(part) >= PAINTED_PART_FACES and np.mean([greenness(colours[f]) for f in part]) > 2:
                for f in part:
                    if roles[f] == BELLY and f.normal.z > UP_NZ:
                        roles[f] = GREEN_L
            if any(len(e.link_faces) == 1 for f in part for e in f.edges):
                two_sided.update(part)

    hub_g = frame(Vector((hx, hy, HUB_Z)))

    # The blades' droop (source units per unit of radius): their points' height against their
    # distance from the axis.
    pts = [(math.hypot(v.co.x - hx, v.co.y - hy), v.co.z) for f in main_rotor for v in f.verts]
    rs, zs = np.array([(r, z) for r, z in pts if r > BLADE_ROOT + 2]).T
    droop = -np.polyfit(rs, zs, 1)[0]
    print("blade droop slope", droop)

    def rotor_point(p):
        """A main rotor point about the hub, the blades' droop turned into a slight coning."""
        r = math.hypot(p.x - hx, p.y - hy)
        q = Vector(p)
        if r > BLADE_ROOT:
            q.z += (r - BLADE_ROOT) * (droop + math.tan(math.radians(CONING_DEG)))
        return frame(q) - hub_g

    # The tail rotor's hub: the middle of its three blades (120 degrees apart).
    blades = [part for part in islands(tail_rotor) if all(roles[f] == BLADE for f in part)]
    tail_hub_src = sum((sum((v.co for f in b for v in f.verts), Vector()) / sum(len(f.verts) for f in b)
                        for b in blades), Vector()) / len(blades)
    tail_hub = frame(tail_hub_src)
    tail_radius = max((v.co - tail_hub_src).length for f in tail_rotor for v in f.verts) / s
    print("tail rotor", len(blades), "blades, radius m", tail_radius)

    faces = []
    for f in body:
        pts = [frame(v.co) for v in f.verts]
        faces.append((pts, roles[f]))
        if f in two_sided:
            faces.append((pts[::-1], roles[f]))
    lookup = UvLookup([(Vector(uvs[f][0]), Vector(uvs[f][1]), Vector(uvs[f][2]), frame(f.verts[0].co),
                        frame(f.verts[1].co), frame(f.verts[2].co), None) for f in body if len(f.verts) == 3])
    # Normals in the game frame for the decals' lift.
    lookup.tris = [(a, b, c, pa, pb, pc, (pb - pa).cross(pc - pa).normalized()) for a, b, c, pa, pb, pc, _ in lookup.tris
                   if (pb - pa).cross(pc - pa).length > 1e-12]
    dec = decals(img, lookup, 1.0)
    print("decal triangles", len(dec))
    faces += dec

    # The glazing, turned away from the cockpit's middle.
    gme = baked(glass_ob)
    cockpit = frame(COCKPIT)
    for p in gme.polygons:
        pts = [frame(gme.vertices[i].co) for i in p.vertices]
        n = (pts[1] - pts[0]).cross(pts[2] - pts[0])
        if n.dot(sum(pts, Vector()) / len(pts) - cockpit) < 0:
            pts.reverse()
        faces.append((pts, GLASS))

    body_ob_new = new_object("mi8_body", faces)
    rotor_faces = []
    for f in main_rotor:
        pts = [rotor_point(v.co) for v in f.verts]
        rotor_faces.append((pts, roles[f]))
    new_object("mi8_rotor", rotor_faces)
    new_object("mi8_tail_rotor", [([frame(v.co) - tail_hub for v in f.verts], roles[f]) for f in tail_rotor])
    lods = [decimated(body_ob_new, "mi8_body_lod%d" % (i + 1), t) for i, t in enumerate(LOD_TRIS)]

    fr = bpy.data.objects.new("mi8_frame", None)
    bpy.context.scene.collection.objects.link(fr)
    shift = Vector((hub_g.x, hub_g.y, 0.0))
    fr["hub"] = list(hub_g - shift)
    fr["tail_hub"] = list(tail_hub - shift)
    fr["rotor_radius"] = 10.645
    fr["tail_radius"] = tail_radius
    for o in [body_ob_new] + lods:
        o.data.transform(Matrix.Translation(-shift))
    for o in (body_ob, glass_ob):
        bpy.data.objects.remove(o)
    for o in list(bpy.data.objects):
        if o.type == "EMPTY" and not o.name.startswith("mi8_"):
            bpy.data.objects.remove(o)
    for o in bpy.data.objects:
        if o.type == "MESH":
            lo = [min(v.co[i] for v in o.data.vertices) for i in range(3)]
            hi = [max(v.co[i] for v in o.data.vertices) for i in range(3)]
            hist = collections.Counter(o.data.materials[p.material_index].name for p in o.data.polygons)
            print("OUT", o.name, len(o.data.polygons), [round(x, 2) for x in lo], [round(x, 2) for x in hi], dict(hist))
    print("OUT frame", dict(fr.items()), "pitch deg", math.degrees(pitch))
    for im in list(bpy.data.images):
        bpy.data.images.remove(im)
    bpy.ops.outliner.orphans_purge(do_recursive=True)
    bpy.ops.wm.save_as_mainfile(filepath=OUT, compress=True)


if __name__ == "__main__":
    main()
