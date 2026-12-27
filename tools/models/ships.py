"""Builds the escort ships of the carrier groups and the Krivak frigate into their own model file
assets/models/ships.glb:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/ships.py -- assets/models/ships.glb

With `--refer` after the file it only makes the Krivaks of the North Cape's master references to
the model here (as carrier.py does the carriers'); then splice that model into the theater file:

    blender -b --python-exit-code 1 --python tools/models/ships.py -- assets/models/ships.glb --refer
    blender -b assets-src/blend/north_cape.blend --python-exit-code 1 --python tools/models/export.py -- /tmp/north_cape.glb
    python3 tools/models/splice_model.py north_cape 077 /tmp/north_cape.glb

`ships_000` is an Arleigh Burke class destroyer with the bow north (+y), `ships_001` the same
meshes turned about (as carrier.glb's two carriers: tile objects are drawn unturned, and a
theater's ships point the way its carrier does). The game draws them in place of the classic
destroyers escorting a carrier from 1991 on (src/ship_models.rs), so they are tile models of
the theaters' level 2: 4 world units (1.953 m) to the model unit, the waterline at z 0, the
origin amidships. The ship is a contributed model (assets-src/blend/burke.blend, by JustMob),
drawn at about a fifth of its size with the bow towards -y; turned round and scaled to the
class's 153.9 m here, at its true size (the classic ships are shrunk to theirs,
`REAL_SCALE` in src/models.rs).

`ships_002` is a Krivak class frigate with the bow north, the North Cape's `north_cape_077` and
a custom mission's frigate (tools/models/placed.py): a contributed model too
(assets-src/blend/krivak.blend, by JustMob), the bow towards +y, scaled to the class's 123.5 m.

Each model has one detail level drawn at every distance: the ship above the waterline, the
wake behind the stern (`_lines_pal_057`), the red masthead light, `_s10v1` its lights at night.
The collision hull (`planes`) is the convex hull of the ship up to its weather decks. Its
missiles rise from the middle of the fore and aft launch cells: `BURKE_VLS` in
crates/stealth-sim/src/naval.rs (printed here, in metres from amidships: to starboard, forward,
up from the waterline).
"""

import math
import os
import sys

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import carrier  # noqa: E402
import heli  # noqa: E402
import mklib  # noqa: E402
from mklib import Ramp  # noqa: E402

BURKE_BLEND = os.path.join(ROOT, "assets-src", "blend", "burke.blend")
# The models of ships.glb by the way the bow points (+1 north, -1 south).
BURKE = {1: "ships_000", -1: "ships_001"}
ATTR = 165  # the classic ships' attribute byte
MAX_DIST = 32769
# Model units per metre: a level 2 tile model's unit is 4 world units.
U = 1.0 / (4.0 * 512_000.0 / 1_048_576.0)

# The file's bow and stern (its own units, the bow towards -y), 153.9 m apart.
BURKE_BOW, BURKE_STERN = -19.718, 13.389
BURKE_LENGTH_M = 153.9
# Paints of the file's materials: the haze grey hull and upperworks, the dark deck grey, the
# red antifouling (what shows above the water), the bridge windows (the classic window colour:
# dark by day, lit at night), black, the white launch cell hatches; the gun and the two Phalanx
# mounts have none (grey).
BURKE_PAINTS = {229: Ramp(225, 232), 236: Ramp(232, 237), 218: Ramp(218, 222), 11: 150, 239: 239,
                225: Ramp(224, 227), None: Ramp(226, 233)}
# The weather decks' height (file units): the collision hull is the ship up to it.
BURKE_DECK = 2.2
# In the file's frame: the middles of the fore and aft launch cells.
BURKE_CELLS = [(0.0, -11.65, 1.86), (0.0, 6.235, 1.55)]
RED, LIGHT = carrier.RED, carrier.LIGHT

KRIVAK_BLEND = os.path.join(ROOT, "assets-src", "blend", "krivak.blend")
KRIVAK = "ships_002"
KRIVAK_ATTR = 131  # the classic Krivak's attribute byte
KRIVAK_TILE = ("north_cape", "north_cape_077")
# The file's stern and bow (the bow towards +y), 123.5 m apart; the waterline z 0.
KRIVAK_STERN, KRIVAK_BOW = -15.838, 16.0
KRIVAK_LENGTH_M = 123.5
# The Soviet navy's dark grey, the red-brown decks and boot topping, the masts and mounts black.
KRIVAK_PAINTS = {235: Ramp(229, 236), 234: Ramp(228, 235), 231: Ramp(227, 233), 230: Ramp(227, 233),
                 223: Ramp(222, 223), 239: Ramp(237, 239), None: Ramp(229, 236)}
KRIVAK_PARTS = ["Krivak", "Aft Gun 1", "Aft Gun 2", "Cube.005", "ForwardLauncher", "L RBU-6000", "R RBU-6000",
                "L Torpedo Tube", "L Torpedo Tube.001", "Radar 1", "Radar 2"]
KRIVAK_WINDOWS = "Bridge Windows"
# The weather deck's height amidships (file units).
KRIVAK_DECK = 1.75


def burke_metres(p):
    """A point of burke.blend in metres: starboard +x, the bow +y, amidships the origin, the
    waterline z 0."""
    k = BURKE_LENGTH_M / (BURKE_STERN - BURKE_BOW)
    return Vector((-p[0] * k, -(p[1] - (BURKE_BOW + BURKE_STERN) / 2) * k, p[2] * k))


def burke():
    """The ship above the waterline (model units), its masthead."""
    faces = mklib.contributed(BURKE_BLEND, ["Burke", "5in Gun", "Cube.004", "Phalanx Starboard", "Cube.005",
                                            "Phalanx Aft", "Cube.006"])
    above = [f for n in faces for f in faces[n] if max(p.z for p in f[0]) > 0.001]
    return mklib.painted(above, BURKE_PAINTS, lambda p: burke_metres(p) * U)


def krivak():
    """The frigate above the waterline (model units)."""
    faces = mklib.contributed(KRIVAK_BLEND, KRIVAK_PARTS + [KRIVAK_WINDOWS])
    # The bridge windows in the classic window colour: dark by day, lit at night.
    faces[KRIVAK_WINDOWS] = [(pts, 150) for pts, _ in faces[KRIVAK_WINDOWS]]
    above = [f for n in faces for f in faces[n] if max(p.z for p in f[0]) > 0.001]
    k = KRIVAK_LENGTH_M / (KRIVAK_BOW - KRIVAK_STERN) * U
    mid = (KRIVAK_BOW + KRIVAK_STERN) / 2
    return mklib.painted(above, {**KRIVAK_PAINTS, 150: 150}, lambda p: Vector((p[0], p[1] - mid, p[2])) * k)


def model(name, attr, ship, deck, bridge, quarter):
    """The model `name` of `ship`, its weather decks at `deck`: `bridge` and `quarter` are the
    lights at its bridge wings and by its quarters (to the side, along the bow or the stern's
    distance from amidships, up in decks)."""
    top = max((p for f, _ in ship.faces for p in f), key=lambda p: p.z)
    stern = min(p.y for f, _ in ship.faces for p in f)
    bow = max(p.y for f, _ in ship.faces for p in f)
    trail = carrier.wake(stern, bow - stern)
    radius = math.ceil(max(heli.radius(ship), max(Vector(p).length for segs in trail.lines.values() for s in segs for p in s)))
    # Lights at night: the masthead, the bridge wings, the bow and the stern, the hangar.
    lights = [top + Vector((0, 0, 0.3)), Vector((0, bow - 1.0, deck * 0.9)), Vector((0, stern + 1.0, deck * 0.5))]
    for sx in (-1, 1):
        lights.append(Vector((sx * bridge[0], bow * bridge[1], deck * bridge[2])))
        lights.append(Vector((sx * quarter[0], stern * quarter[1], deck * quarter[2])))

    root = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(root)
    root["attr"] = attr
    root["lod_dists"] = [MAX_DIST]
    lod = heli.mesh_with_lines(root, f"{root.name}_lod0", ship)
    lod["max_dist"] = MAX_DIST
    lod["radius"] = radius
    lod["planes"] = carrier.planes(ship, deck, 0.15)
    for c, segs in trail.lines.items():
        ln = f"{lod.name}_lines_pal_{c:03}"
        mklib.link_child(lod, ln, mklib.lines_mesh(ln, segs, c))
    dn = f"{lod.name}_dots_pal_{RED:03}"
    mklib.link_child(lod, dn, mklib.points_mesh(dn, [top + Vector((0, 0, 0.3))], RED))
    heli.lights(lod, 10, {LIGHT: lights})
    print(f"{name}: {len(ship.faces)} faces, {len(lod['planes'])} planes, radius {radius}, "
          f"{(bow - stern) / U:.1f} m long, masthead {top.z / U:.1f} m")
    return root


def build(out):
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_cuba.ron"))
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    deck = BURKE_DECK * BURKE_LENGTH_M / (BURKE_STERN - BURKE_BOW) * U
    root = model(BURKE[1], ATTR, burke(), deck, (4.2, 0.42, 1.9), (3.6, 0.55, 1.1))
    carrier.turned(root, BURKE[-1])
    r = lambda p: tuple(round(c, 2) for c in burke_metres(p))  # noqa: E731
    print("BURKE_VLS", [r(p) for p in BURKE_CELLS])
    deck = KRIVAK_DECK * KRIVAK_LENGTH_M / (KRIVAK_BOW - KRIVAK_STERN) * U
    model(KRIVAK, KRIVAK_ATTR, krivak(), deck, (3.7, 0.27, 1.75), (3.2, 0.4, 1.4))
    bpy.ops.export_scene.gltf(
        filepath=out, export_format="GLB", export_extras=True, export_yup=True, export_texcoords=False,
        export_normals=False, export_materials="EXPORT", use_visible=False, export_animations=False,
        use_mesh_edges=True, use_mesh_vertices=True,
    )


def refer():
    """The North Cape master's Krivak becomes a reference to the model here."""
    blend, name = KRIVAK_TILE
    bpy.ops.wm.open_mainfile(filepath=os.path.join(ROOT, "assets-src", "blend", f"{blend}.blend"))
    root = bpy.data.objects[name]
    for c in list(root.children):
        mklib.delete_tree(c)
    if "lod_dists" in root:
        del root["lod_dists"]
    root["attr"] = KRIVAK_ATTR
    root["ref"] = KRIVAK
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_mainfile()


if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--") + 1:]
    if "--refer" in args:
        refer()
    else:
        build(args[0])
