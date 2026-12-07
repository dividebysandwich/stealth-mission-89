"""Builds the escort ships of the carrier groups into their own model file
assets/models/ships.glb:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/ships.py -- assets/models/ships.glb

`ships_000` is an Arleigh Burke class destroyer with the bow north (+y), `ships_001` the same
meshes turned about (as carrier.glb's two carriers: tile objects are drawn unturned, and a
theater's ships point the way its carrier does). The game draws them in place of the classic
destroyers escorting a carrier from 1991 on (src/ship_models.rs), so they are tile models of
the theaters' level 2: 4 world units (1.953 m) to the model unit, the waterline at z 0, the
origin amidships. The ship is a contributed model (assets-src/blend/burke.blend, by JustMob),
drawn at about a fifth of its size with the bow towards -y; turned round and scaled to the
class's 153.9 m here, at its true size (the classic ships are shrunk to theirs,
`REAL_SCALE` in src/models.rs).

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


def build(out):
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_cuba.ron"))
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    ship = burke()
    top = max((p for f, _ in ship.faces for p in f), key=lambda p: p.z)
    stern = min(p.y for f, _ in ship.faces for p in f)
    bow = max(p.y for f, _ in ship.faces for p in f)
    trail = carrier.wake(stern, bow - stern)
    radius = math.ceil(max(heli.radius(ship), max(Vector(p).length for segs in trail.lines.values() for s in segs for p in s)))
    # Lights at night: the masthead, the bridge wings, the bow and the stern, the hangar.
    deck = BURKE_DECK * BURKE_LENGTH_M / (BURKE_STERN - BURKE_BOW) * U
    lights = [top + Vector((0, 0, 0.3)), Vector((0, bow - 1.0, deck * 0.9)), Vector((0, stern + 1.0, deck * 0.5))]
    for sx in (-1, 1):
        lights.append(Vector((sx * 4.2, bow * 0.42, deck * 1.9)))
        lights.append(Vector((sx * 3.6, stern * 0.55, deck * 1.1)))

    root = bpy.data.objects.new(BURKE[1], None)
    bpy.context.scene.collection.objects.link(root)
    root["attr"] = ATTR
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
    carrier.turned(root, BURKE[-1])
    r = lambda p: tuple(round(c, 2) for c in burke_metres(p))  # noqa: E731
    print("BURKE_VLS", [r(p) for p in BURKE_CELLS])
    print(f"{out}: {len(ship.faces)} faces, {len(lod['planes'])} planes, radius {radius}, "
          f"{(bow - stern) / U:.1f} m long, masthead {top.z / U:.1f} m")
    bpy.ops.export_scene.gltf(
        filepath=out, export_format="GLB", export_extras=True, export_yup=True, export_texcoords=False,
        export_normals=False, export_materials="EXPORT", use_visible=False, export_animations=False,
        use_mesh_edges=True, use_mesh_vertices=True,
    )


if __name__ == "__main__":
    build(sys.argv[sys.argv.index("--") + 1])
