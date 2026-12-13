"""The ambient birds' poses (src/birds.rs) from the rigged and animated "Bird flying animation"
by megam969 (https://sketchfab.com/megam969, CC BY 4.0; an FBX with a 6-bone armature and its
1024 px diffuse texture), baked into assets/models/birds.glb:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/birds.py -- \
        <Bird flying.fbx> <Bird_diffuse.png> assets/models/birds.glb

The source's 501-frame action flaps (frames 1-130, 187-310, 373-500) and glides with its wings
held level in between. One wingbeat (`FLAP_START`, `FLAP_PERIOD` frames) is sampled at
`FLAP_POSES` even steps into `birds_000`.. (pose 0: the wings level on the upstroke, where a glide
turns into flapping and back), and the glide pose (`GLIDE_FRAME`) is the last model. The game
swaps a bird's mesh between these models; nothing else in them moves.

Each face takes the palette colour nearest its texture (sampled over the face's UVs): brown
plumage, the darker flight feathers, the yellow beak. The wings and the tail are open sheets in
the source, so their faces are doubled back to back (the renderer culls back faces). Scaled to a
wingspan of `SPAN_M` (a buzzard; the game varies each bird's size a little) in aircraft model
units. Model space: x right, y forward (the beak), z up, the origin at the body's middle.
"""

import math
import os
import sys

import bmesh
import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import mklib  # noqa: E402
from mklib import Geo  # noqa: E402

# One wingbeat of the source action: starts with the wings level on the upstroke (frame 63) and
# lasts 18.5 frames (two beats from 63 to 100).
FLAP_START = 63.0
FLAP_PERIOD = 18.5
FLAP_POSES = 16
# The wings held level (the glides' frames 133-185 barely move).
GLIDE_FRAME = 150
# Wingspan (metres) of the model as built; the source's is 8.7 units.
SPAN_M = 1.2
# Model units per metre (a unit is WU / 8).
K = 8.0 * 1_048_576 / 512_000

# Palette colours: the brown plumage and head (index 6, the same in every theater), and the
# darker underparts and flight-feather bands (0x2B, near black). A face is dark when its
# texture's red is below `DARK_RED` (the plumage is 67, the bands 41..49).
BROWN, DARK = 6, 0x2B
DARK_RED = 55


def load_source(fbx):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=fbx)
    arm = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    body = next(o for o in bpy.data.objects if o.type == "MESH")
    return arm, body


def texture(path):
    img = bpy.data.images.load(path)
    w, h = img.size
    px = list(img.pixels)

    def at(u, v):
        # 8-bit PNG pixels are the file's sRGB values / 255; rows start at the bottom.
        x = min(max(int((u % 1.0) * w), 0), w - 1)
        y = min(max(int((v % 1.0) * h), 0), h - 1)
        i = (y * w + x) * 4
        return Vector(px[i:i + 3])

    return at


def face_colours(body, tex):
    """Each polygon's palette colour from its texture: the mean of samples over the face (a
    few of the source's faces are degenerate, black in the texture: they are dropped later)."""
    me = body.data
    uv = me.uv_layers.active.data
    out = []
    for p in me.polygons:
        corners = [Vector(uv[li].uv) for li in p.loop_indices]
        mid = sum(corners, Vector((0, 0))) / len(corners)
        samples = [mid] + [mid.lerp(c, t) for c in corners for t in (0.35, 0.7)]
        rgb = sum((tex(s.x, s.y) for s in samples), Vector()) / len(samples)
        out.append(DARK if rgb.x * 255.0 < DARK_RED else BROWN)
    return out


def open_faces(body):
    """Polygons of the mesh's open sheets (on a boundary edge): the wings and the tail."""
    bm = bmesh.new()
    bm.from_mesh(body.data)
    open_ = {f.index for f in bm.faces if any(e.is_boundary for e in f.edges)}
    bm.free()
    return open_


def pose_geo(body, frame, colours, doubled, scale, centre):
    """The body as posed at a (fractional) source frame, in model units."""
    scene = bpy.context.scene
    scene.frame_set(int(math.floor(frame)), subframe=frame - math.floor(frame))
    deps = bpy.context.evaluated_depsgraph_get()
    ev = body.evaluated_get(deps)
    me = ev.to_mesh()
    mw = body.matrix_world
    pts = [(mw @ v.co - centre) * scale for v in me.vertices]
    g = Geo()
    for p, c in zip(me.polygons, colours):
        face = [pts[i] for i in p.vertices]
        g.face(face, c)
        if p.index in doubled:
            g.face(list(reversed(face)), c)
    ev.to_mesh_clear()
    return g


def model(name, geo):
    root = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(root)
    # Size class 0: the smallest thing in the haze.
    root["attr"] = 0
    root["lod_dists"] = [32769]
    lod = bpy.data.objects.new(name + "_lod0", mklib.faces_mesh(name + "_lod0", geo))
    bpy.context.scene.collection.objects.link(lod)
    lod.parent = root
    lod["max_dist"] = 32769
    lod["radius"] = int(math.ceil(max(p.length for f, _ in geo.faces for p in f)))


def main():
    fbx, png, out = sys.argv[sys.argv.index("--") + 1:][:3]
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_central_europe.ron"))
    arm, body = load_source(fbx)
    colours = face_colours(body, texture(png))
    doubled = open_faces(body)
    # Scale by the rest pose's span; the origin at the middle of the body's length.
    rest = [body.matrix_world @ v.co for v in body.data.vertices]
    span = max(p.x for p in rest) - min(p.x for p in rest)
    centre = Vector((0.0, (max(p.y for p in rest) + min(p.y for p in rest)) / 2, 0.0))
    scale = SPAN_M * K / span
    poses = [FLAP_START + FLAP_PERIOD * k / FLAP_POSES for k in range(FLAP_POSES)] + [GLIDE_FRAME]
    geos = [pose_geo(body, f, colours, doubled, scale, centre) for f in poses]
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    for k, g in enumerate(geos):
        model("birds_%03d" % k, g)
    counts = {c: colours.count(c) for c in set(colours)}
    print("birds: %d poses, %d faces (%d doubled), colours %s" % (len(geos), len(geos[0].faces), len(doubled), counts))
    bpy.ops.export_scene.gltf(
        filepath=out, export_format="GLB", export_extras=True, export_yup=True, export_texcoords=False,
        export_normals=False, export_materials="EXPORT", use_visible=False, export_animations=False,
        use_mesh_edges=True, use_mesh_vertices=True,
    )


main()
