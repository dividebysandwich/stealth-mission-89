"""Builds the "SS missile" missions' target into the special targets' master, and saves it:

    blender -b --python-exit-code 1 --python tools/models/ss_missile.py

then export the master to a temporary file and splice models 35 and 36 into the shipped file
(tools/models/export.py, tools/models/splice_model.py).

A ballistic missile about to be fired, at real size: the 9P117 launcher (a MAZ-543) with its
R-17 "Scud-B" raised on the launch table behind it, the erector still up against it; its fuel
tanker on the left, the hoses laid to the missile, and the crew's truck on the right.
special_targets_035 is in the forest paint, special_targets_036 in the desert theaters' sand
(`ShapeHandles::new` in src/world.rs picks it). Destroyed: the three burnt out, the missile
broken on the ground.

Model space, levels and states as sam_sites.py's launchers: x east, y north (the launcher's
nose), z up, built in metres.
"""

import math
import os
import random
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import mklib  # noqa: E402
import sam_sites as sam  # noqa: E402
import sites  # noqa: E402
from mklib import Geo, block, frustum  # noqa: E402

FILE = "special_targets"
MODELS = {f"{FILE}_035": sam.FOREST, f"{FILE}_036": sam.DESERT}
# It stands alone in the open: its details last a little longer than a SAM site's launcher.
DISTS = (1024, 4096, 32769)
ATTR = 162  # special_targets_035's: a target with a wreck of its own

# The missile's axis behind the launcher, the launch table's top.
AXIS_Y = -7.5
TABLE_Z = 0.95
TANKER = (-8.5, -4.5, 0.0)
TANKER_HEADING = 20.0
TRUCK = (8.0, 1.5, 0.0)
TRUCK_HEADING = -25.0


def missile(p):
    """The R-17 standing on its fins: 11.2 m, white with a dark nose and band."""
    y, z = AXIS_Y, TABLE_Z
    g = frustum((0, y, z), (0, y, z + 6.6), 0.44, 0.44, sam.MISSILE, n=10)
    g.add(frustum((0, y, z + 6.6), (0, y, z + 6.9), 0.45, 0.45, sam.DARK, n=10))
    g.add(frustum((0, y, z + 6.9), (0, y, z + 8.6), 0.44, 0.44, sam.MISSILE, n=10))
    g.add(frustum((0, y, z + 8.6), (0, y, z + 11.2), 0.44, 0.03, sam.DARK, n=10))
    for k in range(4):
        a = math.radians(45 + 90 * k)
        c, s = math.cos(a), math.sin(a)
        g.face2([(0.42 * c, y + 0.42 * s, z + 0.05), (0.95 * c, y + 0.95 * s, z + 0.05),
                 (0.95 * c, y + 0.95 * s, z + 0.45), (0.42 * c, y + 0.42 * s, z + 1.4)], sam.STEEL)
    return g


def table():
    """The launch table on its four feet."""
    y = AXIS_Y
    g = frustum((0, y, 0.6), (0, y, TABLE_Z), 0.75, 0.6, sam.STEEL, n=8)
    for sx in (-1, 1):
        for sy in (-1, 1):
            g.add(sam.beam((sx * 0.4, y + sy * 0.4, 0.7), (sx * 0.9, y + sy * 0.9, 0.0), 0.16, sam.STEEL))
    return g


def erector(p):
    """The erector raised between the launcher and the missile, its clamps round the missile, and
    the rams that lift it."""
    y0, y1 = AXIS_Y + 0.55, AXIS_Y + 0.95
    g = Geo()
    for sx in (-1, 1):
        x0, x1 = sorted((sx * 0.35, sx * 0.62))
        g.add(block(x0, x1, y0, y1, 1.5, 9.4, p.camo_dark))
        g.add(sam.beam((sx * 0.75, -4.2, 1.9), (sx * 0.55, y1, 5.0), 0.18, sam.STEEL))
    for z in (2.2, 3.7, 5.2, 6.7, 8.2):
        g.add(block(-0.36, 0.36, y0 + 0.08, y1 - 0.08, z, z + 0.2, p.camo_dark))
    for z in (3.4, 6.2, 9.0):
        for sx in (-1, 1):
            x0, x1 = sorted((sx * 0.46, sx * 0.62))
            g.add(block(x0, x1, AXIS_Y - 0.35, y0, z, z + 0.3, p.camo_dark))
    return g


def launcher(p):
    """The MAZ-543 with its deck cleared, on its rear jacks."""
    g = sites.maz543(p.camo)
    for sx in (-1, 1):
        g.add(sam.beam((sx * 1.3, -6.3, 1.4), (sx * 1.3, -6.3, 0.0), 0.2, sam.STEEL))
        g.add(block(sx * 1.3 - 0.25, sx * 1.3 + 0.25, -6.55, -6.05, 0.0, 0.1, sam.STEEL))
    return g


def tanker(p):
    """A Ural with a fuel tank on its bed."""
    g = sites.ural(p.camo, burnt=True)
    g.face([(-1.0, 2.41, 1.95), (1.0, 2.41, 1.95), (0.95, 2.36, 2.45), (-0.95, 2.36, 2.45)], sites.GLASS, (0, 1.6, 1.8))
    g.add(frustum((0, -3.6, 2.15), (0, 0.6, 2.15), 0.95, 0.95, p.camo, n=10))
    g.add(block(-0.3, 0.3, -2.0, -1.2, 3.05, 3.25, sam.STEEL))
    return g


def site(p):
    rng = random.Random(35)
    truck = launcher(p)
    column = missile(p).add(table()).add(erector(p))
    tank = sam.turned(tanker(p), TANKER_HEADING, TANKER)
    crew = sam.turned(sites.ural(p.camo), TRUCK_HEADING, TRUCK)
    intact = Geo().add(truck).add(column).add(tank).add(crew)

    hoses = Geo()
    a = sam.turned_point((0.0, -3.8, 0.05), TANKER_HEADING, TANKER)
    for dy in (0.0, 0.35):
        mid = (-4.0, AXIS_Y - 1.6 + dy, 0.05)
        hoses.line((a.x + dy, a.y, 0.05), mid, sam.CABLE)
        hoses.line(mid, (-0.8, AXIS_Y - 0.2 + dy, 0.05), sam.CABLE)

    wreck = sam.wreck_of(truck)
    lying = missile(p).recolour(sam.BURNT).rotated_x(math.radians(85), (0, AXIS_Y, TABLE_Z))
    lying = sam.moved(lying, (0, 0, -lying.bounds()[0].z))
    wreck.add(sam.turned(lying, 25, (0.5, 0.0, 0.0)))
    wreck.add(table().recolour(sam.BURNT))
    wreck.add(sam.turned(sam.wreck_of(tanker(p)), TANKER_HEADING + 10, TANKER))
    wreck.add(sam.turned(sam.wreck_of(sites.ural(p.camo, burnt=True), sink=0.3), TRUCK_HEADING, TRUCK))
    wreck.add(sam.scorch(8.0, rng))
    wreck.add(sam.moved(sam.scorch(4.0, rng), (TANKER[0], TANKER[1], 0.02)))

    lights = {sites.LIGHT: [(-1.0, 6.65, 1.6), (1.0, 6.65, 1.6),
                            sam.turned_point((-0.8, 3.75, 1.3), TRUCK_HEADING, TRUCK),
                            sam.turned_point((0.8, 3.75, 1.3), TRUCK_HEADING, TRUCK)]}
    return {"ground": Geo(), "lines": hoses, "intact": intact, "destroyed": wreck,
            "hull": Geo().add(truck).add(column), "lights": lights}


def main():
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_central_europe.ron"))
    bpy.ops.wm.open_mainfile(filepath=os.path.join(ROOT, "assets-src", "blend", f"{FILE}.blend"))
    for name, paints in MODELS.items():
        bpy.data.objects[name]["attr"] = ATTR
        sam.build(name, site(paints), DISTS, sam.SAMS_DOT)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_mainfile()


if __name__ == "__main__":
    main()
