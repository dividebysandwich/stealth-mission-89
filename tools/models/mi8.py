"""The Mi-8MT / Mi-17 Hip (`drones_107`) with three detail levels: the glazed nose of the
two-pilot cockpit, the long cabin with its round windows and the clamshell doors at the back,
the external fuel tanks on its sides, the two TV3 engines on the roof with their dust filters
in front, the five-blade main rotor turning clockwise seen from above, the tail boom up to the
pylon with the three-blade tail rotor on its left, the fixed tricycle gear. Called by
drones.py, which exports it with the Gerans and the Hind into drones.glb.

Proportions from the Wikimedia three-view of the Mi-8 (13.66 px/m: fuselage 18.17 m, rotor
21.29 m, cabin 2.5 m wide, hub 4.55 m above the ground); the tail rotor is on the left as on
the Mi-8MT. The origin is on the ground under the rotor mast, so the wheels touch at z 0. The
Hind's (mi24.py) green camouflage over a pale underside. Built in metres and scaled to
aircraft units (K per metre). Model space: x right, y forward, z up.
"""

import math

from mathutils import Vector

import heli
import mi24
import mklib
from mklib import Geo, Ramp, frustum, loft

K = mi24.K
LOD_DISTS = mi24.LOD_DISTS
CAMO = mi24.CAMO
GLASS, WINDOW = mi24.GLASS, mi24.WINDOW
DARK, METAL, BLADE = mi24.DARK, mi24.METAL, mi24.BLADE
TYRE, SEAM = mi24.TYRE, mi24.SEAM
RED, GREEN = mi24.RED, mi24.GREEN
TANK = Ramp(0xE6, 0xEB)

# The mast's station aft of the nose (s): stations are given as s and turned into y = MAST_S - s.
MAST_S = 5.80
# Fuselage stations (see heli.py) by s: the glazed nose, the cockpit, the cabin, the clamshell
# doors sloping up at the back, the tail boom.
STATIONS_S = [
    # s     zb    zl    zu    zs    zt     wb    wl    wu    ws    wt
    (0.00, 1.55, 1.65, 2.20, 2.32, 2.36, 0.10, 0.20, 0.20, 0.12, 0.06),
    (0.30, 1.05, 1.20, 2.45, 2.72, 2.82, 0.45, 0.70, 0.70, 0.50, 0.25),
    (1.00, 0.80, 0.95, 2.55, 2.98, 3.08, 0.75, 1.05, 1.05, 0.80, 0.40),
    (2.00, 0.72, 0.85, 2.65, 3.05, 3.12, 0.90, 1.20, 1.20, 0.95, 0.50),
    (3.00, 0.70, 0.82, 2.70, 3.08, 3.12, 0.95, 1.24, 1.24, 1.00, 0.55),
    (9.00, 0.70, 0.82, 2.70, 3.08, 3.12, 0.95, 1.24, 1.24, 1.00, 0.55),
    (10.00, 0.95, 1.15, 2.70, 3.05, 3.10, 0.90, 1.18, 1.20, 0.98, 0.55),
    (10.80, 1.75, 1.95, 2.72, 3.00, 3.05, 0.60, 0.85, 0.95, 0.80, 0.45),
    (11.50, 2.35, 2.45, 3.00, 3.10, 3.12, 0.38, 0.45, 0.45, 0.38, 0.25),
    (17.40, 2.85, 2.90, 3.30, 3.38, 3.40, 0.17, 0.22, 0.22, 0.18, 0.12),
]
STATIONS = [(MAST_S - s[0],) + s[1:] for s in STATIONS_S]
# The glazing: the nose segments, their ring quads (the chin windows in the first).
NOSE_GLASS = {0: {1, 2, 3, 4, 5, 6, 7}, 1: {2, 3, 4, 5, 6}, 2: {3, 4, 5}}

MAST = (0.0, 0.0, 4.55)
ROTOR_R, ROTOR_CHORD = 10.65, 0.52
TAIL_HUB = (-0.38, MAST_S - 18.05, 4.72)
TAIL_R, TAIL_CHORD = 1.95, 0.26
NOSE_WHEEL = (0.22, MAST_S - 2.55, 0.30)
MAIN_WHEEL = (2.25, MAST_S - 7.10, 0.40)
# The round cabin windows (s of their centres) and their height, the cockpit's sliding windows.
WINDOWS_S = (2.90, 3.90, 4.70, 7.40, 8.20)
WINDOW_Z, WINDOW_R = 2.05, 0.21


def y(s):
    return MAST_S - s


def engines(level):
    """The two engines on the roof with the dust filters ahead of them, the gearbox fairing
    behind, the exhausts bent out, the mast."""
    g = Geo()
    n = 8 if level == 0 else 6
    for sx in (-1, 1):
        x = sx * 0.45
        st = [(y(2.10), 3.42, 0.30, 0.28), (y(2.40), 3.50, 0.42, 0.40), (y(4.50), 3.55, 0.44, 0.44),
              (y(7.20), 3.50, 0.42, 0.40), (y(7.80), 3.40, 0.32, 0.28)]
        g.add(loft(st if level < 2 else [st[0], st[2], st[4]], CAMO, n=n, x=x))
        if level < 2:
            # The dust filter's dome ahead of the intake, the exhaust behind.
            g.add(loft([(y(1.55), 3.42, 0.10, 0.10), (y(1.70), 3.42, 0.26, 0.24), (y(2.15), 3.42, 0.32, 0.30)],
                       CAMO, n=n, x=x))
            g.add(frustum((sx * 0.60, y(7.40), 3.50), (sx * 1.05, y(8.20), 3.40), 0.22, 0.24, DARK, n=6))
    g.add(mklib.block(-0.60, 0.60, y(9.80), y(4.80), 3.05, 3.80, CAMO, taper=0.20, taper_y=0.60))
    mx, my, mz = MAST
    g.add(frustum((mx, my, 3.75), (mx, my, mz - 0.10), 0.22, 0.16, METAL, n=n))
    return g


def tail(level):
    """The tail pylon up to the hub on its left, the stabilizer, the tail skid."""
    g = mklib.wing((0, y(16.90), 3.25), 1.30, (0, y(17.85), 5.00), 0.75, CAMO, t=0.14 if level < 2 else 0.08,
                   vertical=True, mirror=False)
    hx, hy, hz = TAIL_HUB
    g.add(mklib.block(hx + 0.10, 0.05, hy - 0.30, hy + 0.30, hz - 0.25, hz + 0.20, CAMO))
    g.add(mklib.wing((0, y(15.40), 2.95), 0.85, (1.35, y(15.50), 2.95), 0.60, CAMO, t=0.10 if level < 2 else 0.06))
    if level == 0:
        g.add(frustum((0, y(16.60), 2.85), (0, y(16.90), 2.30), 0.04, 0.04, DARK, n=4))
    return g


def tanks(level):
    """The external fuel tanks on the cabin's sides (the right one longer, as on the Hip)."""
    g = Geo()
    n = 8 if level == 0 else 6
    for sx, s1 in ((-1, 6.40), (1, 7.20)):
        x = sx * 1.50
        g.add(loft([(y(2.30), 1.30, 0.05, 0.05), (y(2.60), 1.30, 0.30, 0.32), (y(s1 - 0.40), 1.30, 0.31, 0.33),
                    (y(s1), 1.30, 0.10, 0.10)], TANK, n=n, x=x))
    return g


def gear(level):
    g = Geo()
    n = 8 if level == 0 else 6
    x, yy, z = NOSE_WHEEL
    for sx in (-1, 1):
        g.add(mklib.wheel((sx * x, yy, z), z, 0.18, TYRE, n=n))
    x, yy, z = MAIN_WHEEL
    for sx in (-1, 1):
        g.add(mklib.wheel((sx * x, yy, z), z, 0.30, TYRE, n=n))
    if level == 0:
        ny = NOSE_WHEEL[1]
        g.add(frustum((0, ny, 0.32), (0, ny + 0.15, 0.80), 0.07, 0.07, DARK, n=4))
        for sx in (-1, 1):
            # The main legs: the oleo up to the cabin's side, the struts in under the belly.
            g.add(frustum((sx * (x - 0.10), yy, z + 0.05), (sx * 1.45, yy + 0.10, 1.75), 0.08, 0.10, DARK, n=4))
            g.add(frustum((sx * (x - 0.10), yy, z), (sx * 0.70, yy + 0.30, 0.75), 0.05, 0.05, DARK, n=4))
            g.add(frustum((sx * (x - 0.10), yy, z), (sx * 0.70, yy - 0.50, 0.75), 0.05, 0.05, DARK, n=4))
    return g


def windows(g):
    """The round cabin windows on both sides, the cockpit's side windows, the clamshell doors'
    seams (level 0 only)."""
    for sx in (-1, 1):
        for s in WINDOWS_S:
            yy = y(s)
            if sx < 0 and s > 7.0:
                # The left side's last windows are in the sliding door's place.
                continue
            pts = []
            for k in range(10):
                a = 2 * math.pi * k / 10
                zz = WINDOW_Z + WINDOW_R * math.sin(a)
                yk = yy + WINDOW_R * math.cos(a)
                pts.append((sx * (heli.side_x(STATIONS, yk, zz) + 0.012), yk, zz))
            g.face(pts, WINDOW, (0, yy, WINDOW_Z))
        heli.side_panel(STATIONS, y(1.15), y(1.95), 1.95, 2.45, WINDOW, g)
    # The left side's sliding door, the clamshell doors' seam.
    heli.side_outline(STATIONS, [(y(6.90), 0.85), (y(8.40), 0.85), (y(8.40), 2.55), (y(6.90), 2.55)], SEAM, g)
    for sx in (-1, 1):
        g.line((sx * 0.02, y(9.95), 0.98), (sx * 0.02, y(10.90), 1.90), SEAM)


def body(level):
    g = Geo()
    if level == 0:
        st = STATIONS
    elif level == 1:
        st = [STATIONS[i] for i in (0, 1, 2, 3, 5, 6, 7, 8, 9)]
    else:
        st = [STATIONS[i] for i in (0, 2, 3, 5, 7, 8, 9)]
    g.add(heli.fuselage(st, CAMO, GLASS, level < 2, NOSE_GLASS if level < 2 else {0: {1, 2, 3}}))
    g.add(engines(level))
    g.add(tail(level))
    if level < 2:
        g.add(tanks(level))
        g.add(gear(level))
    if level == 0:
        windows(g)
    return mi24.camouflage(g)


# Lights in metres: navigation lights on the cabin's sides by the cockpit, beacons on the tail
# boom and under the belly.
NAV = {RED: [(-1.25, y(2.60), 2.70)], GREEN: [(1.25, y(2.60), 2.70)]}
BEACONS = [(0.0, y(12.50), 3.25), (0.0, y(6.00), 0.66)]


def levels():
    out = []
    for level, dist in enumerate(LOD_DISTS):
        main = heli.rotor(level, 5, ROTOR_R, ROTOR_CHORD, BLADE, METAL, clockwise=True)
        tail_rotor = heli.tail_rotor(level, 3, TAIL_R, TAIL_CHORD, BLADE, METAL)
        out.append((dist, body(level), main, tail_rotor, (0.0, 0.0, 0.0)))
    return out


def build(name):
    import bpy

    root = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(root)
    root["attr"] = 0x83
    heli.build_levels(root, levels(), K, MAST, TAIL_HUB, (0.0, 0.0, 0.0), NAV, {RED: BEACONS})
    return root


def review_geo():
    """Level 0 for a review: (body, main rotor, tail rotor, hub, tail hub) in metres."""
    _, b, m, t, _ = levels()[0]
    return b, m, t, MAST, TAIL_HUB


def review_build():
    return build("drones_107")
