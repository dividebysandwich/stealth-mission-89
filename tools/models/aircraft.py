"""Builds the aircraft of the aircraft blends from their builders and saves it:

    blender -b assets-src/blend/aircraft_blue.blend --python-exit-code 1 --python tools/models/aircraft.py
    blender -b assets-src/blend/aircraft_blue.blend --python-exit-code 1 --python tools/models/anticollision.py
    tools/models/export.sh aircraft_blue

The aircraft family is split by faction (tools/models/model_files.py): aircraft_blue.blend holds the
western aircraft, aircraft_red.blend the Soviet and Russian ones, aircraft.blend the stores, their
racks, the missiles in flight and the wreck. Run on one of them, this builds only that file's
models (the stores table, assets/models/stores.json, keeps the jets of the other runs).

Each aircraft builder returns a `Craft` built from three-view proportions in metres (nose along +y,
z up): the airframe, optional afterburner flames, the anchors for the navigation light dots (147
red / left, 151 green / right). The stores and the wreck are built the same way. Every model is
drawn at its real size (`K` model units per metre) with one detail level: the airframe, its hot
nozzle exits in `_exhaust` and the afterburner flames in `_s13v1` (the game flickers both), a
missile's motor flame in `_s14v1`, the landing gear down in `_s5v1` (the F-16's, F/A-18's, F-15's and
MiG-23's), the navigation lights in `_s12v1`; anticollision.py adds the flashing lights
afterwards. The F-117A (24, f117.py), the UH-60 (25, uh60.py), the AH-1Z (43, ah1z.py), the RAH-66 (46,
comanche.py) and the OH-58D (48, kiowa.py) have generators of their own (the eras' Mi-8, drones.glb's 107,
mi8.py). The flyable F-16 (23), A-10 (32) and Tornado (45) set the eye, lift,
exhaust and the A-10's muzzle in src/aircraft.rs: change them with their builders; the gear's depth below the origin is in
`gear_depth` there too. The Tornado's outer wings are parts (`_part1` right, `_part2` left)
turning about their pivots with state slots 21 and 22 (the sweep). The flyable AV-8B Harrier
(47) sits nose up on its bicycle gear (`HARRIER_GROUND_PITCH`); its four nozzles are parts
(`_part1`..`_part4`) pitching down about their pivots with state slot 25 (the nozzle angle).
"""

import math
import os
import sys

import bpy
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import c130 as c130mod  # noqa: E402
import heli  # noqa: E402
import mklib  # noqa: E402
import model_files  # noqa: E402

from mklib import Geo, Ramp, area, block, cut, frustum, hexa, loft, ring, tube, v3, wing  # noqa: E402

GREY_L = Ramp(224, 234)
GREY = Ramp(226, 236)
GREY_D = Ramp(229, 239)
GREY_B = Ramp(225, 235)
# The flyable jets' paint, darker: modern shading lights the ramp's sunlit end again.
F16_GREY = Ramp(231, 237)
TORNADO_GREY = Ramp(232, 238)
A10_GREY = Ramp(233, 239)
CANOPY = Ramp(144, 145)
DARK = Ramp(235, 239)
RADOME = Ramp(230, 236)
OLIVE = Ramp(165, 173)
FLAME = 13
BLACK = 239


class Craft:
    def __init__(self, body, red, green, white=(), flames=None, part=None, pivot=False, gear=None, parts=(),
                 stations=None, groups=()):
        # `parts`: (geometry about its pivot, pivot, state slot[, axis[, rotation]]) of parts turning
        # about their up axis (the Tornado's outer wings), or axis 1 (pitch: the Harrier's nozzles);
        # a part's rotation turns its frame (the C-5's flaps about their swept hinge lines).
        # `stations`: (loadout table, [Station]) of the jets hanging stores (stores.py), their
        # pylons built by `hang_stations`; `groups`: (conditions, geometry) shown on conditions.
        self.body, self.flames, self.part, self.gear, self.parts = body, flames, part, gear, list(parts)
        self.stations, self.groups = stations, list(groups)
        # Pylons shown only on a condition (the F-35C's wing pylons, slot 26): `hang_stations`
        # builds them here instead of on the body.
        self.pylons = None
        # Parts on parts: (parent part's index, geometry about its pivot, pivot, state slot).
        self.subparts = []
        # Light dots sit just outboard of the wingtips so the tip itself doesn't hide them.
        out = Vector((0.25, 0, 0))
        self.lights = {147: [Vector(red) - out], 151: [Vector(green) + out]}


def mirror(g):
    return Geo().add(g).add(g.mirrored())


def canopy(y0, y1, z, hw, hh, n=6):
    """Bubble from front windscreen (y0) to aft fairing (y1) sitting at height z."""
    L = y0 - y1
    return loft(
        [(y0, z, 0.02, 0.02), (y0 - 0.25 * L, z + 0.6 * hh, 0.8 * hw, 0.7 * hh), (y0 - 0.55 * L, z + 0.75 * hh, hw, hh),
         (y1, z, 0.5 * hw, 0.2)],
        CANOPY, n=n, power=2.0,
    )


def nozzle(x, y, z, r, length, n=8):
    """Engine nozzle with the hot exit glowing."""
    g = frustum((x, y, z), (x, y - length, z), r * 1.05, r * 0.9, DARK, n, caps=False)
    g.add(frustum((x, y, z), (x, y - length + 0.15, z), r * 0.75, r * 0.75, FLAME, n, caps=True))
    return g


def flame(x, y, z, r, length, n=6):
    """Exhaust glow behind a nozzle (drawn whenever the aircraft is airborne)."""
    return frustum((x, y + 0.3, z), (x, y - length * 0.45, z), r * 0.85, 0.05, FLAME, n, caps=True)


def missile(x, y, z, length=3.0, r=0.08):
    g = frustum((x, y, z), (x, y - length, z), r, r, GREY_L, 4)
    g.add(frustum((x, y + 0.4, z), (x, y, z), 0.01, r, GREY_L, 4))
    return g


def box_intake(x, y0, y1, z, hw, hh, slant=0.6, paint=GREY):
    """Rectangular intake trunk with a raked mouth (top lip ahead by `slant`)."""
    g = hexa([(x - hw, y0 - slant, z - hh), (x + hw, y0 - slant, z - hh), (x + hw, y1, z - hh), (x - hw, y1, z - hh),
              (x - hw, y0, z + hh), (x + hw, y0, z + hh), (x + hw, y1, z + hh), (x - hw, y1, z + hh)], paint)
    # dark mouth just inside the lip
    lip = lambda t: y0 - slant * t + 0.04
    g.face2([(x - hw * 0.85, lip(0.925), z - hh * 0.85), (x + hw * 0.85, lip(0.925), z - hh * 0.85),
             (x + hw * 0.85, lip(0.075), z + hh * 0.85), (x - hw * 0.85, lip(0.075), z + hh * 0.85)], BLACK)
    return g


def nacelle(x, y0, y1, z, r, paint=GREY_L, n=8, inlet=BLACK):
    """Podded engine: lip ring, body, tapered exhaust."""
    L = y0 - y1
    g = loft([(y0, z, r * 0.9, r * 0.9), (y0 - 0.15 * L, z, r, r), (y1 + 0.2 * L, z, r * 0.9, r * 0.9), (y1, z, r * 0.55, r * 0.55)],
             paint, n=n, x=x)
    g.add(frustum((x, y0 + 0.01, z), (x, y0 - 0.05, z), r * 0.75, r * 0.75, inlet, n))
    return g


def pylon(x, y0, y1, z0, z1, w=0.12, paint=GREY):
    return hexa([(x - w, y0, z0), (x + w, y0, z0), (x + w, y1, z0), (x - w, y1, z0),
                 (x - w, y0 - 0.3 * (y0 - y1), z1), (x + w, y0 - 0.3 * (y0 - y1), z1), (x + w, y1, z1), (x - w, y1, z1)], paint)


# ---------------------------------------------------------------------------------------------
# Stations: the pylons and rails the flyable jets hang their stores on (stores.py)


class Station:
    """How a loadout station's stores hang: under a pylon `depth` m deep and `chord` long, `w`
    half wide (`depth` 0: straight off the structure there, a rail of its own); `part`: under
    that outer wing part (the pylon a part of its own on it, turning back against the sweep);
    `side`: on a rail on the side of that station's pylon, `out` m from its middle. `kind`
    "bay": inside a weapon bay (the F-35C's), no pylon, the stores' lugs `depth` m under the
    belly (negative: up in the bay); src/stores.rs shows them while the bay doors are open."""

    def __init__(self, depth, chord=1.4, w=0.07, kind="pylon", part=None, side=None, out=0.32, rail=None, top=None,
                 edge=False, outboard=False):
        # `top`: z of the structure the pylon hangs from, where its surface is not the lowest
        # above the station (the Harrier's outrigger fairings). `edge`: a wingtip launcher
        # rail on the tip's edge, the missile lying on its side against it (its lugs inboard,
        # its axis at the station's x and level with the wing at z `top`).
        self.depth, self.chord, self.w, self.kind, self.part = depth, chord, w, kind, part
        self.side, self.out, self.rail, self.top, self.edge = side, out, rail, top, edge
        # `outboard`: the side rail on the pylon's outboard side (the F-14's shoulder rails).
        self.outboard = outboard


def underside(geos, x, y, top=10.0):
    """z of the lowest surface of `geos` above (x, y): where a pylon there meets it."""
    from mathutils.bvhtree import BVHTree

    verts, polys = [], []
    for g in geos:
        for pts, _ in g.faces:
            polys.append(list(range(len(verts), len(verts) + len(pts))))
            verts.extend(Vector(p) for p in pts)
    tree = BVHTree.FromPolygons(verts, polys)
    hit = tree.ray_cast(Vector((x, y, -top)), Vector((0, 0, 1)))
    if hit[0] is None:
        raise ValueError(f"no structure above station ({x:.2f}, {y:.2f})")
    return hit[0].z


def pylon_top(geos, x, y, chord, w, z):
    """z of a pylon's top at (x, y) under `geos`, their underside there at z: 0.06 m inside
    the structure, but no higher than halfway through it at any of the top's corners (a thin
    wing: the top stays inside it out to its edges, at any sweep of a pylon turning in it)."""
    from mathutils.bvhtree import BVHTree

    verts, polys = [], []
    for g in geos:
        for pts, _ in g.faces:
            polys.append(list(range(len(verts), len(verts) + len(pts))))
            verts.extend(Vector(p) for p in pts)
    tree = BVHTree.FromPolygons(verts, polys)
    top = z + 0.06
    for dx in (-w, w):
        for dy in (-0.5 * chord, 0.5 * chord):
            over = tree.ray_cast(Vector((x + dx, y + dy, 50.0)), Vector((0, 0, -1)))[0]
            under = tree.ray_cast(Vector((x + dx, y + dy, -50.0)), Vector((0, 0, 1)))[0]
            if over is not None and under is not None:
                top = min(top, (over.z + max(under.z, z)) / 2 if over.z > z else z)
    return top


def store_pylon(x, y, chord, z0, z1, w, paint):
    """A pylon from z0 (inside the structure) down to z1, its bottom under the store's lugs at y."""
    c = chord
    return hexa([(x - w, y - 0.40 * c, z1), (x + w, y - 0.40 * c, z1), (x + w, y + 0.32 * c, z1), (x - w, y + 0.32 * c, z1),
                 (x - w, y - 0.50 * c, z0), (x + w, y - 0.50 * c, z0), (x + w, y + 0.50 * c, z0), (x - w, y + 0.50 * c, z0)],
                paint)


def hang_stations(craft, paint):
    """Builds `craft`'s pylons at its loadout stations and returns where each station's stores
    hang: [(station, parent: None (the body) or (part, subpart), (x, y, z) in its frame, roll)]."""
    import stores

    table, stations, _ = craft.stations
    nose = craft.body.bounds()[1].y
    spots = stores.loadout_stations(table)
    assert len(spots) == len(stations), table
    hung = []
    pylons = {}
    # Where the pylons go: the body, or the craft's conditional pylons.
    target = craft.body if craft.pylons is None else craft.pylons
    for i, ((x, aft, _), st) in enumerate(zip(spots, stations)):
        if st.side is not None:
            continue
        y = nose - aft
        if st.kind == "bay":
            hung.append((i, None, (x, y, underside([craft.body], x, y) - st.depth), 0.0))
            continue
        if st.edge:
            s = 1.0 if x > 0 else -1.0
            hung.append((i, None, (x - s * TIP_RAIL_INSET, y, st.top), -90.0 * s))
        elif st.part is None:
            z = underside([craft.body], x, y) if st.top is None else st.top
            if st.depth > 0:
                top = pylon_top([craft.body], x, y, st.chord, st.w, z)
                if top < z + 0.059:
                    print(f"{table} station {i + 1}: pylon top {top - z:.3f} m into the structure")
                target.add(store_pylon(x, y, st.chord, top, z - st.depth, st.w, paint))
                # A pylon on the body: rails on its sides hang from the body too.
                pylons[i] = (None, Vector((x, y, z)))
            if st.rail is not None:
                target.add(st.rail(x, y, z - st.depth))
                hung.append((i, None, (x, y, z - st.depth - st.rail.depth), 0.0))
            else:
                hung.append((i, None, (x, y, z - st.depth), 0.0))
        else:
            geo, pivot, slot, *_ = craft.parts[st.part]
            at = geo.transformed(lambda p: p + Vector(pivot))
            z = underside([at], x, y)
            local = Vector((x, y, z))
            top = pylon_top([at], x, y, st.chord, st.w, z)
            print(f"{table} station {i + 1}: pylon top {top - z:.3f} m into the wing")
            g = store_pylon(0.0, 0.0, st.chord, top - z, -st.depth, st.w, paint)
            pylons[i] = (len(craft.subparts), local)
            other = TORNADO_WING_SLOTS[1] if slot == TORNADO_WING_SLOTS[0] else TORNADO_WING_SLOTS[0]
            craft.subparts.append([st.part, g, tuple(local), other])
            hung.append((i, (st.part, pylons[i][0]), (0.0, 0.0, -st.depth), 0.0))
    for i, ((x, aft, _), st) in enumerate(zip(spots, stations)):
        if st.side is None or st.kind == "bay":
            continue
        # A rail on the pylon's side toward the centreline, the missile beside it lying on its
        # side (its lugs on the rail).
        sub, local = pylons[st.side]
        inboard = -1.0 if local.x > 0 else 1.0
        if st.outboard:
            inboard = -inboard
        z = -stations[st.side].depth * 0.5
        rail = block(min(0, inboard * st.out), max(0, inboard * st.out), -0.9, 0.9, z - 0.035, z + 0.035, DARK)
        rail.add(block(min(0, inboard * stations[st.side].w), max(0, inboard * stations[st.side].w), -1.0, 1.0,
                       z - 0.05, z + 0.05, paint))
        if sub is None:
            # On a pylon of the body's: the rail at the pylon's place, the store hung from the body.
            target.add(rail.transformed(lambda q: q + local))
            hung.append((i, None, tuple(local + Vector((inboard * st.out, 0.0, z))), -90.0 * inboard))
            continue
        craft.subparts[sub][1].add(rail)
        hung.append((i, (stations[st.side].part, sub), (inboard * st.out, 0.0, z), -90.0 * inboard))
    return sorted(hung)


# Wingtip rails: the rail's outboard face this far inboard of the station's x (the AIM-9's
# radius, so a Sidewinder's axis is on the station; an AMRAAM's lies a little further out).
TIP_RAIL_INSET = 0.0635


def tip_rail(s, edge, x, y0, y1, z, paint):
    """A wingtip launcher rail (`s` -1 left, 1 right) from the tip's edge at x `edge` out to
    its face under a station at x `x` (a missile's axis there, level with the wing at z), from
    y0 forward to y1, the dark rail slot along its face."""
    def box(xa, xb, ya, yb, za, zb, p):
        return block(min(s * xa, s * xb), max(s * xa, s * xb), min(ya, yb), max(ya, yb), za, zb, p)
    face = x - TIP_RAIL_INSET
    g = box(edge, face - 0.012, y0, y1, z - 0.04, z + 0.04, paint)
    g.add(box(face - 0.012, face, y0 - 0.15, y1, z - 0.022, z + 0.022, DARK))
    return g


class RailPylon:
    """A launcher rail of its own (the F-16's stations 2 and 8): its lugs `depth` m under
    the pylon or the wingtip, reaching `aft` m behind them (short of a missile's tail fins)."""
    def __init__(self, paint, depth=0.11, aft=1.30):
        self.paint, self.depth, self.aft = paint, depth, aft

    def __call__(self, x, y, z):
        d, a = self.depth, self.aft
        g = block(x - 0.05, x + 0.05, y - a, y + 1.10, z - d + 0.01, z + 0.02, self.paint)
        g.add(block(x - 0.022, x + 0.022, y - a, y + 0.95, z - d, z - d + 0.02, DARK))
        return g


# ---------------------------------------------------------------------------------------------
# Fighters


# The F-15C Eagle from its three-view (19.43 m long, 13.05 m span, all three views 54.2 px/m):
# points as (x, s m aft of the nose, z), z 0 the nose tip's height (1.92 m above the ground).
# The long radome, the bubble canopy high on the narrow forward fuselage, the raked box intakes
# either side of it, the wide flat body under the shoulder wing, the engines' humps, and the
# booms outboard of the nozzles carrying the fins and the stabilators.
F15_NOSE = 9.70
F15_GROUND = -1.92
# The round nose: (s, top, bottom, half width).
F15_RADOME = [(0.28, 0.18, -0.07, 0.11), (0.55, 0.31, -0.15, 0.20), (0.83, 0.42, -0.20, 0.28), (1.11, 0.54, -0.24, 0.35),
              (1.66, 0.70, -0.30, 0.46), (2.21, 0.85, -0.30, 0.54), (2.77, 1.00, -0.30, 0.60), (3.04, 1.07, -0.28, 0.64)]
# The forward fuselage under the canopy and between the intakes: (s, half width, bottom); its
# top is the canopy's sill.
F15_FORWARD = [(3.30, 0.64, -0.28), (3.80, 0.65, -0.28), (4.70, 0.66, -0.28), (5.26, 0.70, -0.30), (6.40, 0.74, -0.30),
               (7.47, 0.76, -0.33)]
# The wide body, right half from the spine round to the keel: (s, ten (x, z) points: the top,
# the spine's foot, the deck's break (aft: the engine's hump), the deck's edge, the wing root
# fairing's edge (aft: the boom's), back in under it, the flank, the lower flank, the bottom
# corner (aft: under the engine), the keel).
F15_BODY = [
    (7.60, [(0.0, 1.28), (0.42, 1.26), (0.80, 1.03), (1.55, 0.99), (1.75, 0.86), (1.72, 0.70), (1.70, 0.30), (1.68, -0.18),
            (1.45, -0.39), (0.0, -0.38)]),
    (8.30, [(0.0, 1.18), (0.40, 1.17), (0.85, 1.00), (1.65, 0.96), (1.90, 0.84), (1.75, 0.72), (1.70, 0.30), (1.68, -0.28),
            (1.45, -0.48), (0.0, -0.45)]),
    (9.13, [(0.0, 1.07), (0.38, 1.07), (0.90, 0.97), (1.70, 0.93), (1.96, 0.82), (1.76, 0.70), (1.70, 0.30), (1.68, -0.34),
            (1.45, -0.54), (0.0, -0.48)]),
    (10.50, [(0.0, 0.96), (0.32, 0.96), (0.90, 0.94), (1.70, 0.92), (1.96, 0.81), (1.76, 0.69), (1.70, 0.30), (1.68, -0.36),
             (1.45, -0.55), (0.0, -0.48)]),
    (12.20, [(0.0, 0.86), (0.30, 0.87), (0.69, 0.88), (1.60, 0.87), (1.96, 0.80), (1.76, 0.68), (1.68, 0.30), (1.64, -0.36),
             (1.40, -0.55), (0.0, -0.48)]),
    (13.60, [(0.0, 0.84), (0.25, 0.86), (0.69, 0.92), (1.45, 0.84), (1.97, 0.78), (1.78, 0.62), (1.60, 0.25), (1.52, -0.32),
             (1.25, -0.53), (0.0, -0.44)]),
    (14.90, [(0.0, 0.80), (0.22, 0.84), (0.69, 0.96), (1.32, 0.74), (1.97, 0.66), (1.90, 0.42), (1.42, 0.18), (1.34, -0.25),
             (0.95, -0.46), (0.0, -0.34)]),
    (16.05, [(0.0, 0.68), (0.20, 0.78), (0.69, 0.93), (1.28, 0.58), (1.97, 0.50), (1.95, 0.20), (1.36, 0.08), (1.27, -0.15),
             (0.80, -0.38), (0.0, -0.22)]),
    (16.60, [(0.0, 0.60), (0.18, 0.72), (0.69, 0.84), (1.25, 0.50), (1.93, 0.46), (1.93, 0.12), (1.30, 0.08), (1.20, -0.05),
             (0.75, -0.32), (0.0, -0.15)]),
]
# The canopy: (s, sill z, half width at the sill, top), the windscreen's bow at s 4.15; the spine
# behind it (s, foot z, half width, top) starts on the glass' last ring and sinks into the deck.
F15_CANOPY = [(3.10, 1.04, 0.12, 1.07), (3.45, 0.99, 0.36, 1.27), (3.80, 1.00, 0.43, 1.45), (4.15, 1.03, 0.46, 1.64),
              (4.70, 1.07, 0.47, 1.79), (5.26, 1.11, 0.47, 1.79), (6.09, 1.19, 0.46, 1.68), (6.80, 1.25, 0.44, 1.55),
              (7.47, 1.28, 0.40, 1.40)]
F15_SPINE = [(7.47, 1.28, 0.40, 1.40), (7.75, 1.25, 0.40, 1.37), (8.30, 1.17, 0.40, 1.29), (9.13, 1.07, 0.38, 1.18),
             (10.50, 0.96, 0.32, 1.03), (11.60, 0.90, 0.22, 0.93), (12.20, 0.87, 0.10, 0.89)]
# The intakes: the lips' corners (x, s, z), the upper lip far ahead of the lower one, and the
# box's corners where it runs into the wide body: top inner, top outer, bottom outer, bottom inner.
F15_LIP = [(0.62, 5.24, 0.83), (1.44, 5.24, 0.81), (1.60, 7.47, -0.15), (0.78, 7.47, -0.15)]
F15_TRUNK = [(0.62, 7.66, 1.04), (1.68, 7.66, 0.92), (1.66, 7.66, -0.36), (0.78, 7.66, -0.36)]
F15_ENGINE = (0.69, 0.22)
F15_FIN_X = 1.73
# The fins' tips (z of their tops) and the pods along them (radius).
F15_FIN_TOP = 3.73
F15_FIN_POD_R = 0.083

# The F-15E Strike Eagle (model 34) from the user's three-view (~/f15e_blueprint.gif: side
# 74.5 px/m, plan 75.6, front 76.2): the F-15C's airframe with the two-seat canopy, the conformal
# fuel tanks and the LANTIRN pods under the intakes. The drawing has the cockpit and the intakes'
# lips 0.35 m further aft than the F-15C's (its wings and tails agree): the E keeps the C's, its
# canopy shaped from the drawing relative to the windscreen's bow: higher, staying high over the
# back seat, the arch between the seats 1.6 m behind the bow.
F15E_CANOPY = [(3.10, 1.04, 0.12, 1.07), (3.45, 0.99, 0.36, 1.27), (3.80, 1.00, 0.43, 1.45), (4.15, 1.03, 0.46, 1.64),
               (4.70, 1.07, 0.47, 1.83), (5.26, 1.11, 0.47, 1.90), (5.75, 1.157, 0.47, 1.92), (6.30, 1.20, 0.46, 1.90),
               (6.80, 1.25, 0.44, 1.82), (7.20, 1.27, 0.416, 1.68), (7.47, 1.28, 0.40, 1.52)]
F15E_SPINE = [(7.47, 1.28, 0.40, 1.52), (7.75, 1.25, 0.40, 1.46), (8.30, 1.17, 0.40, 1.34), (9.13, 1.07, 0.38, 1.20),
              (10.50, 0.96, 0.32, 1.03), (11.60, 0.90, 0.22, 0.93), (12.20, 0.87, 0.10, 0.89)]
# The frames across the glass (s, width): the windscreen's bow, the arch between the seats, the
# canopy's back edge.
F15E_FRAMES = [(4.15, 0.06), (5.75, 0.05), (7.41, 0.06)]
# The conformal fuel tanks along the intakes' and the body's flanks under the wing roots:
# (s, inner x, outer x, bottom z, top z), the inner side inside the body, the top in the wing.
F15E_CFT = [(7.05, 1.52, 1.80, 0.50, 0.68), (7.40, 1.52, 2.10, 0.34, 0.80), (8.00, 1.56, 2.34, 0.16, 0.82),
            (8.80, 1.58, 2.48, 0.04, 0.82), (9.60, 1.58, 2.54, 0.00, 0.82), (13.80, 1.56, 2.54, 0.00, 0.80),
            (14.80, 1.40, 2.44, 0.08, 0.76), (15.50, 1.38, 2.20, 0.22, 0.70), (15.95, 1.38, 1.84, 0.38, 0.62)]
# How square the tanks' sections are (the exponent of their superellipse's sine and cosine).
F15E_CFT_ROUND = 0.3
# The LANTIRN pods under the intakes (x, s of the nose, s of the tail, z of the axis, radius):
# the targeting pod (AAQ-14) on the left, the navigation pod (AAQ-13) on the right.
F15E_TGP = (-1.15, 6.45, 8.95, -0.66, 0.19)
F15E_NVP = (1.15, 6.75, 8.80, -0.62, 0.16)
# The F-15E's stations (src/loadout.rs `F15E_STATIONS`): the wing pylons with their missile rails
# either side, the conformal tanks' rows of tangential stations (a row's stubs are its rack) and
# missile stations, the centreline pylon.
F15E_STATIONS = [Station(0.0, side=1, out=0.32, outboard=True), Station(0.70, chord=1.8, w=0.07),
                 Station(0.0, side=1, out=0.32), Station(0.08, chord=0.6, w=0.05, kind="cft"),
                 Station(0.08, chord=0.6, w=0.05, kind="cft"), Station(0.14, chord=0.8, w=0.05),
                 Station(0.14, chord=0.8, w=0.05), Station(0.30, chord=1.8, w=0.07), Station(0.14, chord=0.8, w=0.05),
                 Station(0.14, chord=0.8, w=0.05), Station(0.08, chord=0.6, w=0.05, kind="cft"),
                 Station(0.08, chord=0.6, w=0.05, kind="cft"), Station(0.0, side=13, out=0.32),
                 Station(0.70, chord=1.8, w=0.07), Station(0.0, side=13, out=0.32, outboard=True)]


def f15_p(x, s, z):
    return Vector((x, F15_NOSE - s, z))


def f15_ring(right):
    left = [(-x, z) for x, z in reversed(right[1:-1])]
    return right + left


def f15_sill(s):
    """The canopy sill's (z, half width) at s."""
    for (s0, z0, w0, _), (s1, z1, w1, _) in zip(F15_CANOPY, F15_CANOPY[1:]):
        if s <= s1:
            t = (s - s0) / (s1 - s0)
            return z0 + (z1 - z0) * t, w0 + (w1 - w0) * t
    return F15_CANOPY[-1][1:3]


def f15_rings():
    rings = [(0.0, [(0.0, 0.0)] * 10)]
    for s, top, bottom, hw in F15_RADOME:
        zc = 0.5 * (top + bottom)
        right = []
        for a in (90, 68, 46, 24, 8, -8, -30, -52, -72, -90):
            r = math.radians(a)
            right.append((hw * abs(math.cos(r)) ** (2 / 2.2),
                          zc + math.copysign(abs(math.sin(r)) ** (2 / 2.2), r) * (top - bottom) / 2))
        rings.append((s, right))
    for s, hw, bottom in F15_FORWARD:
        sill, sw = f15_sill(s)
        sill -= 0.01
        rings.append((s, [(0.0, sill + 0.01), (sw, sill), (0.93 * hw, sill - 0.22), (hw, sill - 0.50), (hw, 0.35), (hw, 0.10),
                          (0.97 * hw, -0.08), (0.85 * hw, bottom + 0.10), (0.55 * hw, bottom), (0.0, bottom)]))
    return rings + F15_BODY


def f15_glass(s, sill, hw, top):
    right = [(hw * w, sill + (top - sill) * t) for t, w in FA18E_GLASS]
    left = [(-x, z) for x, z in reversed(right[:-1])]
    return [f15_p(x, s, z) for x, z in right + left]


def f15_panel(sections, paint):
    """A wing from streamwise sections (x, s of the leading edge, s of the trailing edge, z,
    thickness), its ridge at 35% of the chord."""
    rings = []
    for x, le, te, z, t in sections:
        mid = le + 0.35 * (te - le)
        d = Vector((0, 0, t / 2))
        rings.append([f15_p(x, le, z), f15_p(x, mid, z) + d, f15_p(x, te, z), f15_p(x, mid, z) - d])
    return tube(rings, paint)


def f15_canopy_at(table, s):
    """The canopy's (sill z, half width, top) at s along `table`."""
    for (s0, *a), (s1, *b) in zip(table, table[1:]):
        if s <= s1:
            t = (s - s0) / (s1 - s0)
            return tuple(u + (v - u) * t for u, v in zip(a, b))
    return tuple(table[-1][1:])


def f15_cft():
    """The right conformal fuel tank: rounded box sections along the flank, closed at the nose
    and the tail."""
    rings = []
    for s, x0, x1, z0, z1 in F15E_CFT:
        cx, cz, hx, hz = (x0 + x1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2
        ring = []
        for k in range(12):
            a = 2 * math.pi * k / 12
            c, n = math.cos(a), math.sin(a)
            e = F15E_CFT_ROUND
            ring.append(f15_p(cx + hx * math.copysign(abs(c) ** e, c), s, cz + hz * math.copysign(abs(n) ** e, n)))
        rings.append(ring)
    return tube(rings, GREY, wound=True)


def f15_pod(x, s0, s1, z, r, nav):
    """A LANTIRN pod on its pylon under an intake: the targeting pod's turret window at its nose,
    the navigation pod's terrain following radar's square nose over its FLIR window."""
    g = loft([(F15_NOSE - s0 - 0.10, z, 0.55 * r, 0.55 * r), (F15_NOSE - s0 - 0.30, z, r, r),
              (F15_NOSE - s1 + 0.30, z, r, r), (F15_NOSE - s1, z, 0.50 * r, 0.50 * r)], GREY_L, n=10, x=x)
    if nav:
        g.add(block(x - 0.15, x + 0.15, F15_NOSE - s0 - 0.40, F15_NOSE - s0 + 0.05, z - 0.13, z + 0.17, GREY_L))
        g.face([f15_p(x - 0.12, s0 - 0.06, z + 0.03), f15_p(x + 0.12, s0 - 0.06, z + 0.03),
                f15_p(x + 0.12, s0 - 0.06, z + 0.15), f15_p(x - 0.12, s0 - 0.06, z + 0.15)], DARK,
               f15_p(x, s0 + 1.0, z))
    else:
        g.add(frustum(tuple(f15_p(x, s0 - 0.02, z)), tuple(f15_p(x, s0 + 0.12, z)), 0.42 * r, 0.62 * r, DARK, n=10))
    # The pylon up into the intake's floor.
    top = -0.30
    g.add(hexa([(x - 0.05, F15_NOSE - 7.70, z + 0.5 * r), (x + 0.05, F15_NOSE - 7.70, z + 0.5 * r),
                (x + 0.05, F15_NOSE - 8.60, z + 0.5 * r), (x - 0.05, F15_NOSE - 8.60, z + 0.5 * r),
                (x - 0.05, F15_NOSE - 7.75, top), (x + 0.05, F15_NOSE - 7.75, top),
                (x + 0.05, F15_NOSE - 8.55, top), (x - 0.05, F15_NOSE - 8.55, top)], GREY))
    return g


def f15(strike=False):
    """The F-15C; `strike`: the F-15E (two seats, conformal tanks, LANTIRN, stations)."""
    canopy, spine = (F15E_CANOPY, F15E_SPINE) if strike else (F15_CANOPY, F15_SPINE)
    table = f15_rings()
    rings = [[f15_p(x, s, z) for x, z in f15_ring(right)] for s, right in table]
    # The radome as far as the windscreen's foot.
    paints = [RADOME if s < 3.0 else GREY for s, _ in table[:-1]]
    g = Geo().add(tube(rings, GREY, cap1=False, paints=paints, wound=True))
    g.face(rings[-1], DARK, f15_p(0, 15.0, 0.2))
    g.add(tube([f15_glass(*r) for r in canopy], CANOPY, cap1=False))
    for s, w in F15E_FRAMES if strike else [(4.15, 0.06)]:
        sill, hw, top = f15_canopy_at(canopy, s)
        bow = [p + Vector((0, 0, 0.012)) for p in f15_glass(s, sill, hw + 0.01, top + 0.01)]
        g.add(tube([bow, [p - Vector((0, w, 0)) for p in bow]], DARK, cap0=False, cap1=False))
    g.add(tube([f15_glass(*r) for r in spine], GREY, cap0=False))
    # A skirt from the glass' and the spine's sills down into the fuselage.
    sills = canopy + spine[1:]
    for sx in (-1, 1):
        edge = [(f15_p(sx * hw, s, sill), f15_p(sx * hw, s, sill - 0.10)) for s, sill, hw, _ in sills]
        for (a, b), (c, d) in zip(edge, edge[1:]):
            g.face([a, c, d, b], GREY, Vector((0, 0.5 * (a.y + c.y), a.z)))
    # The intakes: the boxes' walls from the raked lips back into the wide body, grey outside,
    # dark inside, the mouth a black plane just inside the lips.
    for sx in (-1, 1):
        lip = [f15_p(sx * x, s, z) for x, s, z in F15_LIP]
        aft = [f15_p(sx * x, s, z) for x, s, z in F15_TRUNK]
        inside = f15_p(sx * 1.15, 7.0, 0.40)
        for a, b in ((0, 1), (1, 2), (2, 3), (3, 0)):
            wall = [lip[a], lip[b], aft[b], aft[a]]
            g.face(wall, GREY if (a, b) != (3, 0) else DARK, inside)
            g.face(wall, DARK, sum(wall, Vector()) / 2 - inside)
        g.face([p + Vector((0, -0.04, -0.02)) for p in lip], BLACK, inside + Vector((0, -1.0, 3.0)))
    # The wings with their raked tips, the stabilators with their dogteeth, the upright fins.
    g.add(mirror(f15_panel([(1.50, 8.68, 14.87, 0.80, 0.22), (1.96, 9.13, 14.87, 0.80, 0.20), (3.97, 11.11, 14.87, 0.70, 0.13),
                            (5.87, 12.99, 15.24, 0.61, 0.07), (6.20, 13.32, 14.57, 0.595, 0.05),
                            (6.46, 13.60, 14.04, 0.58, 0.03), (6.52, 13.75, 13.92, 0.58, 0.02)], GREY)))
    g.add(mirror(f15_panel([(1.60, 15.70, 18.93, 0.20, 0.14), (2.67, 16.85, 19.12, 0.19, 0.10)], GREY)))
    g.add(mirror(f15_panel([(2.67, 16.46, 19.12, 0.19, 0.10), (3.80, 17.75, 19.39, 0.175, 0.06),
                            (4.10, 18.08, 19.15, 0.17, 0.04), (4.26, 18.27, 18.85, 0.17, 0.03),
                            (4.31, 18.42, 18.62, 0.17, 0.02)], GREY)))
    g.add(wing(tuple(f15_p(F15_FIN_X, 14.76, 0.45)), 3.15, tuple(f15_p(F15_FIN_X, 17.15, F15_FIN_TOP)), 1.01, GREY, t=0.05,
               vertical=True))
    # The fin tips' pods, alike on both fins (both drawings): pencils from s 16.70 to 18.25 resting
    # on the tips (their bottoms 2 cm into the fins' tops at z 3.73), the fronts pointed, the
    # backs rounded off.
    r = F15_FIN_POD_R
    z = F15_FIN_TOP + r - 0.02
    for x in (-F15_FIN_X, F15_FIN_X):
        g.add(frustum(tuple(f15_p(x, 17.05, z)), tuple(f15_p(x, 18.17, z)), r, r, GREY, n=8, caps=False))
        g.add(frustum(tuple(f15_p(x, 16.70, z)), tuple(f15_p(x, 17.05, z)), 0.008, r, GREY, n=8, caps=False))
        g.add(frustum(tuple(f15_p(x, 18.17, z)), tuple(f15_p(x, 18.25, z)), r, 0.55 * r, GREY, n=8))
    # The booms outboard of the nozzles and the fairing between them.
    boom = [(16.60, 1.25, 1.93, 0.10, 0.46), (17.55, 1.24, 1.85, 0.08, 0.45), (18.20, 1.50, 1.81, 0.10, 0.40),
            (18.93, 1.74, 1.80, 0.15, 0.20)]
    g.add(mirror(tube([[f15_p(x0, s, z0), f15_p(x1, s, z0), f15_p(x1, s, z1), f15_p(x0, s, z1)]
                       for s, x0, x1, z0, z1 in boom], GREY, cap0=False)))
    g.add(tube([[f15_p(-hw, s, z0), f15_p(hw, s, z0), f15_p(hw, s, z1), f15_p(-hw, s, z1)]
                for s, hw, z0, z1 in ((16.60, 0.17, -0.05, 0.62), (17.30, 0.14, 0.10, 0.52), (17.93, 0.02, 0.28, 0.34))],
               GREY, cap0=False))
    # The nozzles: petals round the hot exit.
    ex, ez = F15_ENGINE
    for sx in (-1, 1):
        g.add(frustum(tuple(f15_p(sx * ex, 16.55, ez)), tuple(f15_p(sx * ex, 17.90, ez)), 0.56, 0.42, DARK, n=12,
                      caps=False))
        g.face([f15_p(sx * ex + 0.37 * math.cos(a), 17.75, ez + 0.37 * math.sin(a))
                for a in (2 * math.pi * k / 12 for k in range(12))], FLAME, f15_p(sx * ex, 15.0, ez))
    fl = Geo()
    for sx in (-1, 1):
        fl.add(flame(sx * ex, F15_NOSE - 18.0, ez, 0.42, 3.2))
    gear = tricycle(F15_GROUND, (F15_NOSE - 6.56, -0.28, 0.28, False), (F15_NOSE - 11.77, 1.30, -0.50, 1.375, 0.44), GREY)
    tip = lambda sx: (sx * 6.50, F15_NOSE - 13.85, 0.58)
    fin = lambda sx: (sx * F15_FIN_X, F15_NOSE - 17.6, 3.80)
    if not strike:
        return Craft(g, tip(-1), tip(1), [fin(-1), fin(1)], fl, gear=gear)
    g.add(mirror(f15_cft()))
    g.add(f15_pod(*F15E_TGP, nav=False))
    g.add(f15_pod(*F15E_NVP, nav=True))
    return Craft(g, tip(-1), tip(1), [fin(-1), fin(1)], fl, gear=gear, stations=("F15E_STATIONS", F15E_STATIONS, GREY))


# The F-16C from the three-view in "Aviatsiya i Vremya" 3/99 (Block 50/52): stations along y,
# heights above the chine (the plane of the strakes, wing and stabilizers, z 0).
# Fuselage: (y, top, chine z, chine half width, bottom, half width below the chine, the flanks'
# shape above and below the chine: superellipse powers, under 2 hollow, over 2 boxy). Forward
# the chine is the round nose's widest line; from the cockpit aft it is the strakes' edge,
# then the wing root's and the stabilizer booms'.
F16_BODY = [
    (7.30, -0.20, -0.20, 0.00, -0.20, 0.00, 2.0, 2.0),
    (6.96, 0.02, -0.15, 0.10, -0.31, 0.10, 2.0, 2.0),
    (6.33, 0.24, -0.10, 0.28, -0.37, 0.28, 2.0, 2.0),
    (5.71, 0.37, -0.06, 0.44, -0.39, 0.44, 2.0, 2.2),
    (4.96, 0.52, -0.03, 0.55, -0.38, 0.54, 1.9, 2.4),
    (4.46, 0.56, -0.01, 0.62, -0.36, 0.56, 1.7, 2.4),
    (3.84, 0.58, 0.0, 0.72, -0.34, 0.56, 1.5, 2.4),
    (3.20, 0.60, 0.0, 0.79, -0.36, 0.55, 1.4, 2.4),
    (2.60, 0.62, 0.0, 0.88, -0.62, 0.50, 1.3, 2.6),
    (2.00, 0.66, 0.0, 1.01, -0.80, 0.55, 1.3, 2.8),
    (1.40, 0.74, 0.0, 1.07, -0.92, 0.66, 1.3, 3.0),
    (0.80, 0.82, 0.0, 1.07, -0.92, 0.68, 1.4, 3.0),
    (0.10, 0.81, 0.0, 1.07, -0.91, 0.70, 1.4, 3.0),
    (-1.50, 0.79, 0.0, 1.07, -0.86, 0.70, 1.4, 3.0),
    (-2.70, 0.80, 0.0, 1.07, -0.83, 0.70, 1.4, 3.0),
    (-3.40, 0.79, 0.0, 1.05, -0.78, 0.68, 1.5, 2.8),
    (-4.60, 0.77, 0.02, 0.86, -0.72, 0.64, 1.7, 2.6),
    (-5.80, 0.70, 0.03, 0.70, -0.60, 0.58, 1.9, 2.4),
    (-6.25, 0.58, 0.04, 0.58, -0.50, 0.55, 2.0, 2.0),
]
# The canopy's glass and the fairing behind it: (y, sill z, half width, top).
F16_CANOPY = [(5.00, 0.50, 0.05, 0.52), (4.70, 0.53, 0.30, 0.74), (4.30, 0.55, 0.40, 0.98), (3.80, 0.57, 0.44, 1.16),
              (3.20, 0.59, 0.45, 1.25), (2.60, 0.61, 0.44, 1.20), (2.10, 0.63, 0.40, 1.08)]
F16_FAIRING = [(2.10, 0.63, 0.40, 1.08), (1.40, 0.70, 0.36, 0.97), (0.60, 0.76, 0.30, 0.87), (-0.20, 0.76, 0.18, 0.81)]
# The fin's base: (y, top, half width), from the spine to the drag chute housing past the nozzle.
F16_DORSAL = [(-1.20, 0.80, 0.12), (-2.40, 0.89, 0.20), (-3.60, 1.12, 0.23), (-6.40, 1.17, 0.21), (-7.10, 1.12, 0.15)]


def f16_section(y, top, zc, wc, bottom, wl, pu, pl, m=4):
    """A fuselage ring: hollow or full flanks from the spine out to the chine, a ledge in to the
    lower flanks and round to the keel."""
    right = []
    for k in range(m + 1):
        a = math.pi / 2 * (1 - k / m)
        right.append((wc * math.cos(a) ** (2 / pu), y, zc + (top - zc) * math.sin(a) ** (2 / pu)))
    zl = zc - 0.03 if wl < wc else zc
    for k in range(m + 1):
        a = math.pi / 2 * k / m
        right.append((wl * math.cos(a) ** (2 / pl), y, zl - (zl - bottom) * math.sin(a) ** (2 / pl)))
    left = [(-x, y, z) for x, y, z in reversed(right[1:-1])]
    return right + left


def f16_arch(y, sill, hw, top, n=8):
    """An arch over a flat base (the canopy and its fairing)."""
    return [(hw * math.cos(math.pi * k / n), y, sill + (top - sill) * math.sin(math.pi * k / n)) for k in range(n + 1)]


def f16():
    rings = [f16_section(*s) for s in F16_BODY]
    g = tube(rings, F16_GREY, paints=[RADOME, RADOME] + [F16_GREY] * (len(rings) - 3), wound=True)
    g.add(tube([f16_arch(*s) for s in F16_CANOPY], CANOPY))
    g.add(tube([f16_arch(*s) for s in F16_FAIRING], F16_GREY))
    g.add(tube([f16_section(y, top, top - 0.3, hw, top - 0.42, hw, 3.0, 3.0, m=2) for y, top, hw in F16_DORSAL], F16_GREY))
    # The chin intake: its mouth raked back from the upper lip, its trunk running into the
    # fuselage's underside.
    def mouth(y, zc, hw, hh, rake=0.0):
        return [(x, y + rake * (z - zc) / hh, z) for x, _, z in ring((0, 0, zc), hw, hh, 12, 2.4)]
    g.add(tube([mouth(3.0, -0.64, 0.60, 0.29, 0.1), mouth(2.5, -0.64, 0.62, 0.30), mouth(1.4, -0.62, 0.64, 0.28)],
               F16_GREY))
    g.face2(mouth(2.96, -0.64, 0.53, 0.24, 0.1), BLACK)
    # The strakes' last stretch to the wing's leading edge, the wing (straight trailing edge,
    # tip rails), the stabilizers on their booms (10 degrees anhedral).
    g.add(wing((1.0, 2.0, 0.0), 1.3, (1.36, 0.42, 0.0), 0.05, F16_GREY, t=0.03))
    g.add(wing((1.0, 0.69, 0.0), 4.10, (4.60, -2.19, 0.0), 1.22, F16_GREY, t=0.04))
    g.add(wing((0.6, -3.3, 0.0), 3.5, (1.05, -3.5, 0.0), 3.35, F16_GREY, t=0.06, t_tip=0.04))
    g.add(wing((1.0, -4.70, 0.02), 2.39, (2.83, -6.19, -0.30), 0.90, F16_GREY, t=0.04))
    # The wingtip launch rails; the AI's F-16s carry their Sidewinders on them always (state
    # slot 28 is 1 on the flyable one, its stores hung by the game: `F16_STATIONS`).
    tips = Geo()
    for s in (-1, 1):
        g.add(tip_rail(s, 4.56, F16_TIP_X, -1.55, -3.30, 0.0, F16_GREY))
        tips.add(missile(s * (F16_TIP_X - TIP_RAIL_INSET + 0.08), -0.9, 0.0, 3.0))
    # The fin on its base, the ventral fins canted out.
    g.add(wing((0, -3.87, 1.1), 2.58, (0, -6.77, 3.27), 0.71, F16_GREY, t=0.05, vertical=True, mirror=False))
    g.add(wing((0.5, -2.96, -0.72), 1.31, (0.67, -3.34, -1.33), 0.3, F16_GREY, t=0.05, vertical=True))
    g.add(nozzle(0, -6.15, 0.04, 0.52, 1.05, n=12))
    fl = flame(0, -7.2, 0.04, 0.45, 3.2)
    return Craft(g, (-4.70, -3.3, 0.05), (4.70, -3.3, 0.05), [(0, -7.0, 3.27)], fl, gear=f16_gear(),
                 stations=("F16_STATIONS", F16_STATIONS, F16_GREY), groups=[([(STORES_SLOT, 0)], tips)])


# The wingtip launchers (LAU-129): x of a Sidewinder's axis, outboard of the tip's edge (x
# 4.60), level with the wing.
F16_TIP_X = 4.80


# The F-16's stations 1 to 9: the wingtip launchers, the outer wing's launcher rails on short
# pylons, the wing pylons, the centreline pylon under the intake.
F16_STATIONS = [Station(0.0, top=0.0, edge=True),
                Station(0.18, chord=1.3, w=0.05, rail=RailPylon(F16_GREY)), Station(0.40, chord=1.6),
                Station(0.42, chord=1.7), Station(0.09, chord=1.5)]
F16_STATIONS = F16_STATIONS + F16_STATIONS[3::-1]
# State slot 1 on the flyable jets (their stores hung by the game), 0 on the AI's.
STORES_SLOT = 28


# z of the ground under the wheels (`F16_LIFT` and `gear_depth` in src/aircraft.rs).
F16_GROUND = -1.75
F18_GROUND = -1.65
MIG23_GROUND = -1.7


def tricycle(ground, nose, main, paint):
    """The gear down: a nose leg leaning forward to its wheel (or twin wheels), braced from
    behind, its door beside it; two main legs, braced, their doors outboard. `nose` is (y, z where
    the leg meets the body, wheel radius, twin), `main` (y, x and z where a leg meets the body, x
    of its wheel, wheel radius)."""
    g = Geo()
    y, z, r, twin = nose
    axle = (0.0, y + 0.25, ground + r)
    for x in (-0.13, 0.13) if twin else (0.0,):
        g.add(mklib.wheel((x, axle[1], axle[2]), r, 0.12 if twin else 0.16, BLACK, n=8))
    g.add(frustum((0.0, y, z), (0.0, axle[1] - 0.02, axle[2] + 0.1), 0.07, 0.06, GREY_L, n=5))
    g.add(frustum((0.0, y - 0.6, z), (0.0, y + 0.12, (z + axle[2]) / 2), 0.035, 0.035, GREY_L, n=4))
    g.face2([(-0.3, y + 0.7, z), (-0.3, y - 0.5, z), (-0.34, y - 0.5, z - 0.38), (-0.34, y + 0.7, z - 0.38)], paint)
    y, ax, az, wx, r = main
    for s in (-1, 1):
        axle = (s * wx, y, ground + r)
        g.add(mklib.wheel(axle, r, 0.22, BLACK, n=8))
        g.add(frustum((s * ax, y + 0.15, az), (s * (wx - 0.13), y, axle[2] + 0.12), 0.08, 0.07, GREY_L, n=5))
        g.add(frustum((s * ax, y + 0.8, az), (s * (wx - 0.1), y + 0.1, axle[2] + 0.45), 0.04, 0.04, GREY_L, n=4))
        d = s * (ax + 0.2)
        g.face2([(d, y + 0.9, az), (d, y - 0.9, az), (d + s * 0.05, y - 0.9, az - 0.6), (d + s * 0.05, y + 0.9, az - 0.6)],
                paint)
    return g


def f16_gear():
    """The gear down: the nose leg under the intake trunk with its door, the main legs from the
    fuselage's underside below the wing roots with their doors outboard."""
    g = Geo()
    keel = -0.92  # the intake trunk's underside
    r, w = 0.23, 0.16
    axle = (0.0, 2.40, F16_GROUND + r)
    g.add(mklib.wheel(axle, r, w, BLACK, n=8))
    # The leg leans forward down to the wheel, braced from behind.
    g.add(frustum((0.0, 2.15, keel), (0.0, 2.38, axle[2] + 0.1), 0.07, 0.06, GREY_L, n=5))
    g.add(frustum((0.0, 1.55, keel), (0.0, 2.25, (keel + axle[2]) / 2), 0.035, 0.035, GREY_L, n=4))
    g.face2([(-0.3, 2.5, keel + 0.02), (-0.3, 1.3, keel + 0.02), (-0.34, 1.3, keel - 0.36), (-0.34, 2.5, keel - 0.36)], F16_GREY)
    r, w = 0.34, 0.22
    for s in (-1, 1):
        axle = (s * 1.18, -1.76, F16_GROUND + r)
        g.add(mklib.wheel(axle, r, w, BLACK, n=8))
        g.add(frustum((s * 0.62, -1.6, -0.74), (s * 1.05, -1.76, axle[2] + 0.12), 0.08, 0.07, GREY_L, n=5))
        g.add(frustum((s * 0.62, -0.9, -0.76), (s * 1.0, -1.66, axle[2] + 0.4), 0.04, 0.04, GREY_L, n=4))
        g.face2([(s * 0.86, -0.9, -0.1), (s * 0.86, -2.7, -0.1), (s * 0.9, -2.7, -0.72), (s * 0.9, -0.9, -0.72)], F16_GREY)
    return g


# The Tornado IDS from its three-view (16.72 m long with the nose probe, 13.91 m span at 25
# degrees of sweep, 8.60 m at 67): stations along y, heights above the fuselage datum (z 0,
# the intakes' middle a little below it, the wings' plane 0.3 m above). Fuselage rings as the
# F-16's (`f16_section`): the slim nose and cockpit, widening over the two RB199s side by side.
TORNADO_BODY = [
    (7.83, -0.22, -0.24, 0.00, -0.26, 0.00, 2.0, 2.0),
    (7.50, -0.04, -0.24, 0.18, -0.44, 0.18, 2.0, 2.0),
    (7.00, 0.12, -0.22, 0.32, -0.56, 0.32, 2.0, 2.0),
    (6.40, 0.26, -0.20, 0.42, -0.66, 0.42, 2.0, 2.0),
    (5.90, 0.40, -0.18, 0.50, -0.72, 0.50, 1.9, 2.2),
    (5.30, 0.50, -0.12, 0.56, -0.76, 0.56, 1.7, 2.4),
    (4.50, 0.52, -0.08, 0.62, -0.78, 0.60, 1.5, 2.6),
    (3.60, 0.53, -0.04, 0.66, -0.80, 0.64, 1.4, 2.8),
    (2.80, 0.55, 0.0, 0.70, -0.80, 0.68, 1.4, 2.8),
    (1.80, 0.62, 0.0, 0.76, -0.80, 0.74, 1.4, 3.0),
    (1.20, 0.80, 0.0, 0.80, -0.80, 0.78, 1.5, 3.0),
    (0.00, 1.02, 0.0, 0.90, -0.80, 0.88, 1.6, 3.0),
    # Aft of the wings the fuselage is a flat topped box round the two engines (the blueprint's
    # side and plan views, a photo from dead astern): its deck sinks to just over the nozzles,
    # its sides stay slabs and barely close in, and only the narrow spine (`TORNADO_DORSAL`)
    # stands over it.
    (-1.50, 0.96, 0.0, 1.10, -0.80, 1.06, 2.2, 3.0),
    (-3.00, 0.72, 0.0, 1.16, -0.88, 1.12, 3.6, 3.2),
    (-4.50, 0.56, 0.0, 1.16, -0.92, 1.12, 5.0, 3.4),
    (-6.00, 0.45, -0.05, 1.08, -0.76, 1.06, 5.0, 3.6),
    (-7.00, 0.38, -0.10, 1.00, -0.62, 0.98, 5.0, 4.0),
]
# The tandem canopy's glass (pilot ahead, navigator behind) and its fairing into the spine:
# (y, sill z, half width, top). The windscreen starts low on the nose and rises in a long
# shallow ramp (about 23 degrees) to the pilot's head.
TORNADO_CANOPY = [(6.15, 0.33, 0.06, 0.36), (5.70, 0.44, 0.30, 0.62), (5.20, 0.49, 0.40, 0.86),
                  (4.70, 0.51, 0.45, 1.08), (4.10, 0.52, 0.47, 1.24), (3.40, 0.54, 0.48, 1.30),
                  (2.60, 0.56, 0.48, 1.30), (1.90, 0.60, 0.44, 1.22), (1.40, 0.66, 0.38, 1.12)]
TORNADO_FAIRING = [(1.40, 0.66, 0.38, 1.12), (0.60, 0.85, 0.40, 1.12), (0.00, 0.95, 0.42, 1.10)]
# The spine from the canopy's fairing to the fin, and the fin's base on it: (y, top, half
# width, foot). The spine is narrow and a little lower than the canopy's fairing; the fin's
# base steps up from it (the heat exchanger's intake) and thins to a blade over the nozzles,
# its foot sunk in the fuselage's deck all the way.
TORNADO_DORSAL = [(0.20, 1.06, 0.26, 0.70), (-1.40, 1.06, 0.25, 0.66), (-3.40, 1.06, 0.25, 0.40),
                  (-3.48, 1.44, 0.25, 0.40), (-4.60, 1.44, 0.25, 0.30), (-5.60, 1.40, 0.20, 0.25),
                  (-6.60, 1.34, 0.10, 0.20), (-7.10, 1.32, 0.05, 0.20)]
# The pointed fairing under the rudder's foot, reaching back between the nozzles' tops.
TORNADO_STING = [(-6.20, 0.74, 0.18, 0.30), (-7.00, 0.72, 0.15, 0.34), (-7.52, 0.68, 0.04, 0.58)]
# The nozzles: (x, z), the shroud's start, its radius and length. They are nearly as deep as
# the fuselage's end and all but touch on the centreline (src/aircraft.rs `TORNADO.nozzles`).
TORNADO_NOZZLE = ((0.52, -0.10), -6.85, 0.44, 0.50)
# The fin (root on the dorsal fairing, tip; leading edge y, chord): its leading edge swept 54
# degrees, its trailing edge 32 (a photo of a GR4 side on), the rudder's foot just ahead of the
# nozzles' exits, the tip overhanging them.
TORNADO_FIN = ((-3.40, 1.30), 3.75, (-7.37, 4.15), 1.56)
# The outer wing's pivot in the glove (x, y; the wings' plane z), its sweep in the model
# (fully forward, 25 degrees at the leading edge) and the game's sweep slots: right, left
# (src/aircraft.rs `TORNADO_*`).
TORNADO_PIVOT = (1.55, -0.65)
TORNADO_WING_Z = 0.30
TORNADO_WING_SLOTS = (21, 22)
TORNADO_GROUND = -1.90


def tornado_wing():
    """The right outer wing, swept fully forward, about its pivot (the left one mirrored): its
    root slides into the glove and the fuselage's side as it sweeps back."""
    px, py = TORNADO_PIVOT
    z = TORNADO_WING_Z
    g = wing((1.75, -0.05, z), 2.20, (6.95, -2.45, z), 0.95, TORNADO_GREY, t=0.045, t_tip=0.035, mirror=False)
    # The tip's fairing (the swivelling pylon under it is a part of its own: `TORNADO_STATIONS`).
    g.add(block(6.93, 7.00, -2.40, -3.30, z - 0.03, z + 0.03, TORNADO_GREY))
    return g.transformed(lambda p: Vector((p.x - px, p.y - py, p.z - z)))


def tornado():
    rings = [f16_section(*s) for s in TORNADO_BODY]
    g = tube(rings, TORNADO_GREY, paints=[RADOME] * 4 + [TORNADO_GREY] * (len(rings) - 5))
    # The nose probe.
    g.add(frustum((0, 7.83, -0.24), (0, 8.36, -0.24), 0.04, 0.015, GREY_L, n=4))
    g.add(tube([f16_arch(*s) for s in TORNADO_CANOPY], CANOPY))
    g.add(tube([f16_arch(*s) for s in TORNADO_FAIRING], TORNADO_GREY))
    g.add(tube([f16_section(y, top, top - 0.3, hw, foot, hw, 3.0, 3.0, m=2) for y, top, hw, foot in TORNADO_DORSAL],
               TORNADO_GREY))
    g.add(tube([f16_section(y, top, top - 0.2, hw, foot, hw, 3.0, 3.0, m=2) for y, top, hw, foot in TORNADO_STING],
               TORNADO_GREY))
    (nx, nz), ny, nr, nl = TORNADO_NOZZLE
    # The keel between the nozzles.
    g.add(block(-0.06, 0.06, ny - 0.05, ny - nl + 0.08, nz - 0.42, nz + 0.44, DARK))
    for s in (-1, 1):
        # The intakes under the gloves, their trunks running back into the engine bay.
        g.add(box_intake(s * 1.05, 2.95, 1.5, -0.25, 0.36, 0.52, slant=0.5, paint=TORNADO_GREY))
        g.add(loft([(1.5, -0.25, 0.36, 0.52), (-1.0, -0.22, 0.30, 0.50), (-3.6, -0.20, 0.12, 0.45)], TORNADO_GREY, n=8,
                   power=2.8, x=s * 1.05))
        # The engines' nozzles side by side, glowing.
        g.add(nozzle(s * nx, ny, nz, nr, nl, n=12))
    # The fixed gloves (thicker than the outer wings sliding into them), the tailerons with
    # a little anhedral, the fin on its dorsal fairing.
    g.add(wing((1.05, 2.90, TORNADO_WING_Z), 4.50, (2.35, -0.25, TORNADO_WING_Z), 1.35, TORNADO_GREY, t=0.08))
    g.add(wing((1.00, -4.10, -0.05), 3.25, (3.43, -6.15, -0.15), 1.25, TORNADO_GREY, t=0.045, t_tip=0.035))
    (ry, rz), rc, (ty, tz), tc = TORNADO_FIN
    g.add(wing((0, ry, rz), rc, (0, ty, tz), tc, TORNADO_GREY, t=0.05, vertical=True, mirror=False))
    fl = Geo().add(flame(nx, ny - nl, nz, 0.38, 3.0)).add(flame(-nx, ny - nl, nz, 0.38, 3.0))
    right = tornado_wing()
    px, py = TORNADO_PIVOT
    parts = [(right, (px, py, TORNADO_WING_Z), TORNADO_WING_SLOTS[0]),
             (right.mirrored(), (-px, py, TORNADO_WING_Z), TORNADO_WING_SLOTS[1])]
    # The navigation lights on the gloves' tips (the outer wings move), the white one on the
    # fin's tip.
    return Craft(g, (-2.40, -0.70, TORNADO_WING_Z), (2.40, -0.70, TORNADO_WING_Z), [(0, ty - tc + 0.05, tz)], fl,
                 gear=tornado_gear(), parts=parts, stations=("TORNADO_STATIONS", TORNADO_STATIONS, TORNADO_GREY))


# The Tornado's stations: the Sidewinders on rails on the wing pylons' inner sides, the wing
# pylons (parts of their own on the outer wings, turned back by the other wing's sweep slot so
# they stay lined up with the airflow), the shoulder pylons fore and aft.
TORNADO_STATIONS = [Station(0.0, side=1), Station(0.62, chord=1.5, w=0.08, part=1), Station(0.36, chord=1.7),
                    Station(0.24, chord=1.7), Station(0.24, chord=1.7), Station(0.36, chord=1.7),
                    Station(0.62, chord=1.5, w=0.08, part=0), Station(0.0, side=6)]


def tornado_gear():
    """The gear down: twin nose wheels under the cockpit, the main legs from the fuselage's
    underside below the gloves, their wheels outboard."""
    return tricycle(TORNADO_GROUND, (3.85, -0.78, 0.25, True), (-1.18, 0.95, -0.62, 1.55, 0.42), TORNADO_GREY)


# Contributed model (assets-src/blend/mig29.blend, by JustMob): one mesh, drawn at about a
# quarter size with the nose towards -y; turned round and scaled to the MiG-29's 17.32 m here
# (its span then comes out about a tenth wide).
MIG29_SCALE = 17.32 / 4.259


def mig29():
    faces = mklib.contributed(os.path.join(ROOT, "assets-src", "blend", "mig29.blend"), ["Cube"])["Cube"]
    k = MIG29_SCALE
    # Paints: the two greys of its camouflage, the dark intakes and nozzles, the canopy, black.
    g = mklib.painted(faces, {227: GREY_B, 225: GREY_L, 234: DARK, 144: CANOPY, 239: BLACK},
                      lambda p: Vector((-p.x * k, -p.y * k, p.z * k)))
    fl = Geo()
    for s in (-1, 1):
        fl.add(flame(s * 0.23 * k, -1.88 * k, -0.055 * k, 0.1 * k, 3.0))
    tip = (1.561 * k, -0.994 * k, 0.0)
    fins = [(s * 0.552 * k, -1.70 * k, 0.806 * k) for s in (-1, 1)]
    return Craft(g, (-tip[0], tip[1], tip[2]), tip, fins, fl)


# Contributed models (assets-src/blend/su27.blend, by JustMob): the Su-27 family side by side
# in one file, each one mesh at about a seventh of its size with the nose towards -y, the
# variants' canards in their own paint. All are drawn at one scale, the Su-27's 21.94 m (the
# Su-33 then comes out at its 21.2 m, the Su-35 about 4% long).
FLANKER_BLEND = os.path.join(ROOT, "assets-src", "blend", "su27.blend")
FLANKER_SCALE = 21.94 / 3.135
# Each variant's object in the file, and its nozzles' exits (y, centre's height, radius in the
# file's units: the Su-35's AL-41F1S are wider).
FLANKERS = {"su27": ("Su-27", 1.314, -0.024, 0.061), "su35": ("Su-35", 1.299, -0.025, 0.077),
            "su33": ("Su-33", 1.314, -0.024, 0.061), "su30": ("Su-30MKI India/SM", 1.314, -0.024, 0.061)}
# The right wingtip (its launch rail's end), the fin tips (x, y, z of the file).
FLANKER_TIP = (1.027, 0.923, 0.031)
FLANKER_NOZZLE_X = 0.168


def flanker(variant):
    """The Su-27 (`su27`), Su-35, Su-33 or Su-30SM (`su30`) from the contributed file."""
    name, ny, nz, nr = FLANKERS[variant]
    faces = mklib.contributed(FLANKER_BLEND, [name])[name]
    # The variants stand side by side: each about its own centre line.
    cx = (min(p.x for pts, _ in faces for p in pts) + max(p.x for pts, _ in faces for p in pts)) / 2
    k = FLANKER_SCALE
    # Paints: the blue-grey body and the canards, the darker nacelles and tunnel, the canopy,
    # the black intake throats and nozzle insides.
    g = mklib.painted(faces, {227: GREY_B, 230: GREY_B, 233: GREY_D, 144: CANOPY, 239: BLACK},
                      lambda p: Vector((-(p.x - cx) * k, -p.y * k, p.z * k)))
    fl = Geo()
    for s in (-1, 1):
        fl.add(flame(s * FLANKER_NOZZLE_X * k, -ny * k, nz * k, nr * k, 3.4))
    tip = (FLANKER_TIP[0] * k, -FLANKER_TIP[1] * k, FLANKER_TIP[2] * k)
    top = max(p.z for pts, _ in faces for p in pts)
    fins = [(s * 0.285 * k, -1.03 * k, top * k) for s in (-1, 1)]
    return Craft(g, (-tip[0], tip[1], tip[2]), tip, fins, fl)


def su27():
    return flanker("su27")


def narrowed(x, root, k):
    """`x` with what is beyond `root` of the centreline drawn in by `k`: a contributed model's
    wing wider than the aircraft's."""
    return x if abs(x) <= root else math.copysign(root + (abs(x) - root) * k, x)


# Contributed model (assets-src/blend/f18c.blend, by JustMob): the F/A-18C in the game's model
# units about a tenth long, with its nose forward and its landing gear beside it; scaled to
# 17.07 m here. Its wing (alone: the tail's span is right) is drawn a good third too wide and is
# drawn in to 11.43 m over the launch rails, which gives the leading edge its 20 degrees too.
F18_BLEND = os.path.join(ROOT, "assets-src", "blend", "f18c.blend")
F18_SCALE = 17.07 / 312.256
F18_WING = (24.0, -80.0, 0.638)
# The lowest wheel (z of the file), and the right nozzle's exit (x, y, centre's height, radius).
F18_WHEELS = -17.388
F18_NOZZLE = (7.3, -155.0, 20.5, 5.7)
# The gear's paints: its legs, the tyres and the hubs.
F18_GEAR = {None: GREY_B, "Material.014": GREY_B, **{f"Material.{n:03}": DARK for n in (17, 19, 21, 23)},
            **{f"Material.{n:03}": GREY_L for n in (18, 20, 22, 24)}}


def f18():
    """The F/A-18C, and the F/A-18D drawn as it."""
    k = F18_SCALE
    root, aft, narrow = F18_WING
    # On its wheels at `F18_GROUND`.
    to = lambda p: Vector((p.x * k, p.y * k, (p.z - F18_WHEELS) * k + F18_GROUND))
    wing_in = lambda p: Vector((narrowed(p.x, root, narrow), p.y, p.z)) if p.y > aft else p
    nose, right = ["FrontLandingGear", "Wheels"], ["Right Landing Gear", "Wheel"]
    faces = mklib.contributed(F18_BLEND, ["aircraft_026_lod0"] + nose + right, named=True)
    g = mklib.painted(faces["aircraft_026_lod0"], {227: GREY_B, 144: CANOPY, 238: DARK, 239: BLACK},
                      lambda p: to(wing_in(p)))
    gear = Geo()
    for name in nose:
        gear.add(mklib.painted(faces[name], F18_GEAR, to))
    # The file's left main leg stands further in than its right one: the right one for both.
    for name in right:
        gear.add(mirror(mklib.painted(faces[name], F18_GEAR, to)))
    fl = Geo()
    nx, ny, nz, nr = F18_NOZZLE
    c = to(Vector((nx, ny, nz)))
    for s in (-1, 1):
        # The hot turbine face inside the nozzle, and the afterburner's plume behind it.
        g.add(frustum((s * c.x, c.y + 0.4, c.z), (s * c.x, c.y + 0.3, c.z), nr * k * 0.8, nr * k * 0.8, FLAME, 8, caps=True))
        fl.add(flame(s * c.x, c.y, c.z, nr * k, 3.0))
    tip = to(wing_in(Vector((150.3, -60.0, 23.0))))
    fins = [(s * 37 * k, -107 * k, to(Vector((0, 0, 69))).z) for s in (-1, 1)]
    return Craft(g, (-tip.x, tip.y, tip.z), tuple(tip), fins, fl, gear=gear)


# Contributed model (assets-src/blend/a4e.blend, by JustMob): the A-4E Skyhawk at about a fifth of
# its size with the nose towards -y; turned round and scaled to 12.22 m here, its wing and
# tailplane, drawn a seventh too wide, drawn in to the wing's 8.38 m.
A4_BLEND = os.path.join(ROOT, "assets-src", "blend", "a4e.blend")
A4_SCALE = 12.22 / 2.537
A4_WING = (0.25, 0.835)
# z of the ground under the wheels (`gear_depth` in src/aircraft.rs), the nose wheel's lowest
# point and how far the main wheels hang above it (z of the file).
A4_GROUND = -2.45
A4_WHEELS = -0.363
A4_MAIN_UP = 0.029
# The tail pipe's end (y, centre's height, radius of the file).
A4_NOZZLE = (1.30, 0.21, 0.075)
A4_GEAR = {228: GREY, 238: DARK}


def a4():
    k = A4_SCALE
    to = lambda p: Vector((-narrowed(p.x, *A4_WING) * k, -p.y * k, (p.z - A4_WHEELS) * k + A4_GROUND))
    nose = ["Cube.002", "Cube.005", "Cube.006"]
    main = ["Cube.001", "Cube.003", "Cube.004", "Cube.007", "Cube.008", "Cube.009"]
    faces = mklib.contributed(A4_BLEND, ["Cube"] + nose + main)
    g = mklib.painted(faces["Cube"], {228: GREY, 144: CANOPY, 238: DARK, 239: BLACK}, to)
    # The J52 has no afterburner: only its hot turbine face up the tail pipe.
    ny, nz, nr = A4_NOZZLE
    c = to(Vector((0, ny - 0.06, nz)))
    g.add(frustum((0, c.y + 0.1, c.z), (0, c.y, c.z), nr * k * 0.7, nr * k * 0.7, FLAME, 8, caps=True))
    gear = Geo()
    for name in nose:
        gear.add(mklib.painted(faces[name], A4_GEAR, to))
    # The main legs down to the nose wheel's ground.
    for name in main:
        gear.add(mklib.painted(faces[name], A4_GEAR, lambda p: to(p - Vector((0, 0, A4_MAIN_UP)))))
    tip = max((to(p) for pts, _ in faces["Cube"] for p in pts), key=lambda p: p.x)
    fin = max((to(p) for pts, _ in faces["Cube"] for p in pts), key=lambda p: p.z)
    return Craft(g, (-tip.x, tip.y, tip.z), tuple(tip), [tuple(fin)], gear=gear)


def mig25():
    g = loft([(9.9, 0.3, 0, 0), (8.6, 0.3, 0.45, 0.45), (6.5, 0.35, 0.7, 0.7), (4.8, 0.4, 0.75, 0.75), (2.0, 0.4, 1.0, 0.6),
              (-4.0, 0.3, 1.0, 0.55), (-8.2, 0.3, 1.0, 0.55)], GREY_L, n=8, power=2.4)
    g.add(loft([(9.9, 0.3, 0, 0), (8.6, 0.3, 0.45, 0.45), (7.8, 0.32, 0.6, 0.6)], RADOME, n=8))
    for s in (-1, 1):
        # huge wedge intakes merging into the engine trunks
        g.add(hexa([(s * 1.0, 4.6, -0.9), (s * 2.3, 3.8, -0.9), (s * 2.3, -6.0, -0.6), (s * 1.0, -6.0, -0.6),
                    (s * 1.0, 4.6, 1.0), (s * 2.3, 4.6, 1.0), (s * 2.0, -6.0, 0.8), (s * 1.0, -6.0, 0.8)], GREY_L))
        g.face2([(s * 1.1, 4.54, -0.8), (s * 2.2, 3.89, -0.8), (s * 2.2, 4.64, 0.9), (s * 1.1, 4.64, 0.9)], BLACK)
        g.add(loft([(-6.0, 0.1, 0.75, 0.75), (-8.6, 0.1, 0.72, 0.72)], GREY_L, n=8, x=s * 0.95))
        g.add(nozzle(s * 0.95, -8.6, 0.1, 0.7, 1.2))
    g.add(canopy(6.6, 4.4, 1.0, 0.4, 0.35))
    g.add(wing((2.3, 0.6, 0.9), 6.2, (7.0, -4.3, 0.6), 2.0, GREY_L, t=0.04))
    g.add(wing((1.6, -5.9, 0.2), 3.2, (4.4, -8.1, 0.1), 1.6, GREY_L, t=0.05))
    for s in (-1, 1):
        g.add(wing((s * 1.6, -3.6, 0.9), 4.4, (s * 2.4, -6.6, 4.2), 1.8, GREY_L, t=0.05, vertical=True, mirror=False))
        g.add(wing((s * 1.7, -5.2, -0.6), 2.4, (s * 2.1, -6.4, -1.6), 1.2, GREY_L, t=0.05, vertical=True, mirror=False))
    fl = Geo().add(flame(0.95, -9.8, 0.1, 0.62, 3.6)).add(flame(-0.95, -9.8, 0.1, 0.62, 3.6))
    return Craft(g, (-7.0, -5.3, 0.6), (7.0, -5.3, 0.6), [(-2.4, -7.6, 4.2), (2.4, -7.6, 4.2)], fl)


# The F-14 Tomcat from its three-view (an F-14A drawing; 19.10 m long with the pitot, 19.54 m
# span at 20 degrees of sweep, 11.65 m at 68, 4.88 m high; all three views ~154.5 px/m): points
# as (x, s m aft of the radome's tip, z), z 0 the radome tip's height (1.80 m above the ground).
# The long nose and tandem cockpit ahead of the flat "pancake" centre body, the box intakes under
# the gloves running back into the widely spaced nacelles, the tunnel between them, the outer
# wings pivoting in the gloves, the twin fins canted out on the nacelles, the tailerons on
# shelves outboard of them.
F14_NOSE = 9.40
F14_GREY = Ramp(230, 236)
F14_GROUND = -1.80
# Fuselage rings, right half from the spine round to the keel: (s, nine (x, z) points: the top,
# the deck's edge under the canopy's sill, the shoulder, the side, the chine, the lower side,
# the bottom corner, the keel's side, the keel); "round" rings ahead of the cockpit (top,
# bottom, half width, centre). Aft of the intakes the bottom is the tunnel's roof between the
# nacelles, the sides inside the nacelles and the gloves.
F14_BODY = [
    (0.00, [(0.0, 0.0)] * 9),
    (0.30, "round", 0.13, -0.13, 0.17, 0.00),
    (0.60, "round", 0.31, -0.25, 0.28, 0.03),
    (1.00, "round", 0.47, -0.34, 0.40, 0.06),
    (1.40, "round", 0.61, -0.40, 0.48, 0.10),
    (1.94, "round", 0.76, -0.45, 0.57, 0.15),
    (2.40, "round", 0.87, -0.50, 0.65, 0.18),
    (2.95, [(0.0, 0.98), (0.30, 0.97), (0.55, 0.86), (0.69, 0.60), (0.72, 0.25), (0.70, -0.15), (0.60, -0.42),
            (0.38, -0.51), (0.0, -0.53)]),
    (3.40, [(0.0, 0.97), (0.47, 0.97), (0.64, 0.84), (0.74, 0.55), (0.76, 0.20), (0.74, -0.22), (0.64, -0.48),
            (0.40, -0.55), (0.0, -0.57)]),
    (4.30, [(0.0, 0.97), (0.50, 0.97), (0.68, 0.85), (0.78, 0.55), (0.80, 0.20), (0.78, -0.22), (0.68, -0.50),
            (0.42, -0.57), (0.0, -0.59)]),
    (5.60, [(0.0, 0.97), (0.51, 0.97), (0.70, 0.86), (0.80, 0.58), (0.81, 0.22), (0.79, -0.22), (0.70, -0.52),
            (0.44, -0.61), (0.0, -0.63)]),
    (6.40, [(0.0, 0.97), (0.51, 0.97), (0.72, 0.86), (0.82, 0.60), (0.82, 0.22), (0.80, -0.20), (0.74, -0.50),
            (0.46, -0.58), (0.0, -0.60)]),
    (7.55, [(0.0, 0.97), (0.48, 0.97), (0.80, 0.86), (0.92, 0.62), (0.94, 0.22), (0.94, -0.15), (0.92, -0.38),
            (0.50, -0.41), (0.0, -0.42)]),
    (10.50, [(0.0, 0.84), (0.20, 0.84), (0.80, 0.80), (0.96, 0.62), (0.98, 0.22), (0.98, -0.15), (0.96, -0.38),
             (0.50, -0.40), (0.0, -0.40)]),
    (13.00, [(0.0, 0.70), (0.30, 0.70), (0.80, 0.66), (0.96, 0.55), (0.98, 0.22), (0.98, -0.15), (0.96, -0.38),
             (0.50, -0.40), (0.0, -0.40)]),
    (15.50, [(0.0, 0.52), (0.30, 0.52), (0.70, 0.50), (0.85, 0.42), (0.88, 0.20), (0.88, -0.15), (0.86, -0.38),
             (0.50, -0.42), (0.0, -0.42)]),
    (17.20, [(0.0, 0.42), (0.30, 0.42), (0.50, 0.40), (0.56, 0.32), (0.58, 0.15), (0.58, -0.10), (0.56, -0.30),
             (0.40, -0.36), (0.0, -0.37)]),
    (18.85, [(0.0, 0.12), (0.30, 0.12), (0.45, 0.11), (0.50, 0.08), (0.51, 0.04), (0.51, -0.02), (0.50, -0.06),
             (0.35, -0.08), (0.0, -0.08)]),
]
# The canopy's glass, (s, sill z, half width at the sill, top): the windscreen from s 2.95 to its
# bow at s 3.88, the one-piece bubble over both seats to s 7.55; the spine behind it (s, foot z,
# half width, top) down onto the centre body.
F14_CANOPY = [(2.95, 0.97, 0.20, 0.99), (3.30, 0.97, 0.36, 1.14), (3.60, 0.97, 0.44, 1.29),
              (3.88, 0.97, 0.48, 1.44), (4.30, 0.97, 0.50, 1.62), (4.80, 0.97, 0.51, 1.74),
              (5.40, 0.97, 0.51, 1.79), (6.20, 0.97, 0.51, 1.79), (6.80, 0.97, 0.50, 1.74),
              (7.20, 0.97, 0.48, 1.63), (7.55, 0.97, 0.46, 1.49)]
F14_GLASS = [(0.0, 1.0), (0.25, 0.99), (0.45, 0.95), (0.62, 0.87), (0.76, 0.75), (0.87, 0.59), (0.95, 0.36),
             (1.0, 0.0)]
F14_SPINE = [(7.55, 0.97, 0.46, 1.49), (8.00, 0.95, 0.45, 1.33), (8.50, 0.93, 0.43, 1.21), (9.00, 0.91, 0.40, 1.11),
             (9.50, 0.89, 0.36, 1.01), (10.00, 0.86, 0.30, 0.93), (10.50, 0.84, 0.16, 0.86)]
# The nacelles from the intakes' lips back to the nozzles: (s, centre x, centre z, half width,
# half height, squareness). The box intakes stand off the fuselage's sides (the splitter's gap).
F14_NACELLE = [(6.10, 1.32, 0.075, 0.34, 0.50, 8.0), (6.80, 1.35, 0.06, 0.37, 0.50, 6.0),
               (8.00, 1.39, -0.02, 0.43, 0.54, 4.0), (9.50, 1.42, -0.12, 0.48, 0.62, 3.2),
               (11.50, 1.42, -0.20, 0.55, 0.77, 2.6), (14.00, 1.38, -0.27, 0.60, 0.78, 2.4),
               (16.00, 1.30, -0.28, 0.60, 0.72, 2.3), (16.90, 1.24, -0.28, 0.60, 0.64, 2.1)]
# The intake lips' rake: the top lip at s 6.10, the bottom one at s 6.37.
F14_LIP_S = (6.10, 6.37)
# The nozzles: (s of the base, s of the exit, radius at the base, at the exit), on the engines'
# axes at the nacelles' last ring.
F14_NOZZLE = (16.90, 18.10, 0.60, 0.36)
# The gloves and the upper skin over the nacelles: streamwise sections (x, s of the leading
# edge, s of the trailing edge, z at the leading edge, z of the top at the ridge, z at the
# trailing edge, z of the bottom at the ridge).
# The glove's leading edge is straight (`F14_GLOVE_LE`), the swept outer wing's lining up with it.
F14_GLOVE = [(0.70, 5.40, 16.50, 0.80, 0.86, 0.55, 0.20), (1.00, 6.00, 16.60, 0.70, 0.80, 0.55, 0.45),
             (1.66, 6.00, 13.40, 0.66, 0.76, 0.58, 0.50), (2.05, 7.10, 12.40, 0.64, 0.73, 0.60, 0.52),
             (2.70, 8.94, 11.60, 0.63, 0.70, 0.62, 0.55), (3.209, 10.384, 10.60, 0.63, 0.65, 0.63, 0.61)]
# The shelves outboard of the nacelles carrying the tailerons: (x, s of the front, s of the back,
# z, thickness).
F14_SHELF = [(1.60, 12.40, 17.60, -0.18, 0.18), (2.22, 12.90, 17.40, -0.18, 0.14)]
# The tailerons: (x, s of the leading edge, s of the trailing edge, z, thickness).
F14_TAILERON = [(2.10, 14.62, 17.55, -0.18, 0.10), (4.45, 17.70, 18.70, -0.18, 0.05), (4.80, 18.05, 18.55, -0.18, 0.03)]
# The outer wing's pivot in the glove (x, s; the wings' plane z), its sweep in the model (fully
# forward, 20 degrees) and the sweep slots: right, left (src/aircraft.rs `F14_*`). The pivot is
# where turning the wing's leading edge (21.6 degrees in the drawing) back by 48.9 degrees lays
# it on the glove's (70.5): fully swept, wing and glove make one straight leading edge.
F14_PIVOT = (2.345, 11.216)
F14_WING_Z = 0.62
F14_WING_SLOTS = (21, 22)
# The right outer wing at 20 degrees: (x, s of the leading edge, s of the trailing edge, z,
# thickness), the root deep in the glove and back to the nacelle (no gap behind it when forward;
# swept, it slides into the centre body), the tip rounded.
F14_WING = [(2.00, 9.905, 13.45, F14_WING_Z, 0.12), (3.209, 10.384, 13.50, F14_WING_Z, 0.13),
            (8.93, 12.65, 13.88, F14_WING_Z, 0.07), (9.45, 13.05, 13.92, F14_WING_Z, 0.05),
            (9.66, 13.55, 13.94, F14_WING_Z, 0.03)]
# The F-14's stations 1A to 8A (src/loadout.rs `F14_STATIONS`): the Sidewinder rails on the glove
# pylons' outboard sides, the glove pylons, the nacelles, the tunnel's four (pallets for the
# Phoenix, fore and aft).
F14_STATIONS = [Station(0.0, side=1, out=0.30, outboard=True), Station(0.65, chord=1.6, w=0.09),
                Station(0.36, chord=1.3, w=0.06), Station(0.28, chord=2.2, w=0.08), Station(0.28, chord=2.2, w=0.08)]
F14_STATIONS = F14_STATIONS + [Station(0.28, chord=2.2, w=0.08), Station(0.28, chord=2.2, w=0.08),
                               Station(0.36, chord=1.3, w=0.06), Station(0.65, chord=1.6, w=0.09),
                               Station(0.0, side=8, out=0.30, outboard=True)]


def f14_p(x, s, z):
    return Vector((x, F14_NOSE - s, z))


def f14_ring(s, *spec):
    if spec[0] == "round":
        top, bottom, hw, zc = spec[1:]
        right = []
        for a in (90, 66, 42, 14, 0, -24, -48, -70, -90):
            r = math.radians(a)
            c, sn = math.cos(r), math.sin(r)
            h = top - zc if sn > 0 else zc - bottom
            right.append((hw * abs(c) ** (2 / 2.3), zc + math.copysign(abs(sn) ** (2 / 2.3), sn) * h))
    else:
        right = spec[0]
    left = [(-x, z) for x, z in reversed(right[1:-1])]
    return [f14_p(x, s, z) for x, z in right + left]


def f14_glass(s, sill, hw, top):
    right = [(hw * w, sill + (top - sill) * t) for t, w in F14_GLASS]
    left = [(-x, z) for x, z in reversed(right[:-1])]
    return [f14_p(x, s, z) for x, z in right + left]


def f14_panel(sections, paint):
    """A wing from streamwise sections (x, s of the leading edge, s of the trailing edge, z,
    thickness), its ridge at 35% of the chord."""
    rings = []
    for x, le, te, z, t in sections:
        mid = le + 0.35 * (te - le)
        d = Vector((0, 0, t / 2))
        rings.append([f14_p(x, le, z), f14_p(x, mid, z) + d, f14_p(x, te, z), f14_p(x, mid, z) - d])
    return tube(rings, paint)


def f14_glove(paint):
    """The right glove and the upper skin inboard of it, from `F14_GLOVE`'s sections."""
    rings = []
    for x, le, te, zl, zt, zte, zb in F14_GLOVE:
        mid = le + 0.30 * (te - le)
        rings.append([f14_p(x, le, zl), f14_p(x, mid, zt), f14_p(x, te, zte), f14_p(x, mid, zb)])
    return tube(rings, paint)


def f14_nacelle(sx, paint):
    """A nacelle (`sx` -1 left, 1 right): the box intake's lip raked back from the top, the
    walls grey outside and dark inside, the black mouth, the body rounding back to the nozzle."""
    n = 16
    rings = []
    for s, x, z, hw, hh, sq in F14_NACELLE:
        rings.append(ring((sx * x, F14_NOSE - s, z), hw, hh, n=n, power=sq))
    s0, s1 = F14_LIP_S
    zt, zb = F14_NACELLE[0][2] + F14_NACELLE[0][4], F14_NACELLE[0][2] - F14_NACELLE[0][4]
    lip = [Vector((p.x, F14_NOSE - (s0 + (zt - p.z) / (zt - zb) * (s1 - s0)), p.z)) for p in rings[0]]
    g = tube([lip] + rings[1:], paint, cap0=False, wound=True)
    # The inside: the same walls a little in, dark and turned inwards, to the black mouth.
    inner = [ring((sx * x, F14_NOSE - s, z), hw - 0.04, hh - 0.04, n=n, power=sq) for s, x, z, hw, hh, sq in
             F14_NACELLE[:2]]
    lip_in = [Vector((p.x, q.y - 0.01, p.z)) for p, q in zip(inner[0], lip)]
    walls = tube([lip_in, inner[1]], DARK, cap0=False, cap1=False, wound=True)
    walls.faces = [(list(reversed(pts)), c) for pts, c in walls.faces]
    g.add(walls)
    # The lip's thickness between the outer and inner walls.
    for k in range(n):
        k1 = (k + 1) % n
        g.face([lip[k], lip_in[k], lip_in[k1], lip[k1]], paint, f14_p(sx * F14_NACELLE[0][1], s0 + 2.0, 0.0))
    # The mouth faces forward (its normal away from a point behind it).
    g.face(inner[1], BLACK, f14_p(sx * 1.3, 10.0, 0.0))
    return g


def f14_nozzle(sx):
    s0, s1, r0, r1 = F14_NOZZLE
    _, x, z, *_ = F14_NACELLE[-1]
    g = frustum(tuple(f14_p(sx * x, s0, z)), tuple(f14_p(sx * x, s1, z)), r0, r1, DARK, n=14, caps=False)
    g.face([f14_p(sx * x + (r1 - 0.04) * math.cos(a), s1 - 0.12, z + (r1 - 0.04) * math.sin(a))
            for a in (2 * math.pi * k / 14 for k in range(14))], FLAME, f14_p(sx * x, s0, z))
    return g


def f14_wing():
    """The right outer wing at 20 degrees of sweep, about its pivot (the left one mirrored): its
    root slides into the glove and over the nacelle as it sweeps back."""
    px, ps = F14_PIVOT
    g = f14_panel(F14_WING, F14_GREY)
    return g.transformed(lambda p: p - f14_p(px, ps, F14_WING_Z))


def f14_lantirn():
    """The LANTIRN targeting pod on station 8B (the right glove pylon), the flown F-14B's (slot
    28): the long body, the dark window of the turret at its nose."""
    x, s, z = 2.85, 9.50, 0.05
    g = loft([(F14_NOSE - s + 1.05, z, 0.12, 0.12), (F14_NOSE - s + 0.85, z, 0.19, 0.19),
              (F14_NOSE - s - 1.00, z, 0.19, 0.19), (F14_NOSE - s - 1.25, z, 0.10, 0.10)], GREY_L, n=10, x=x)
    g.add(frustum(tuple(f14_p(x, s - 1.05, z)), tuple(f14_p(x, s - 1.30, z)), 0.15, 0.13, DARK, n=10))
    # The pylon adapter up to the glove pylon.
    g.add(block(x - 0.05, x + 0.05, F14_NOSE - s - 0.50, F14_NOSE - s + 0.50, z + 0.15, z + 0.30, GREY_L))
    return g


def f14():
    p = F14_GREY
    rings = [f14_ring(s, *spec) if spec[0] == "round" else f14_ring(s, spec[0]) for s, *spec in F14_BODY]
    g = Geo().add(tube(rings, p, paints=[RADOME] * 5 + [p] * (len(rings) - 6), wound=True))
    # The pitot probe on the radome's tip.
    g.add(frustum(tuple(f14_p(0, 0.02, 0.0)), tuple(f14_p(0, -0.32, 0.0)), 0.025, 0.008, GREY_L, n=5))
    # The chin pod (TCS) under the nose, its dark window ahead.
    g.add(loft([(F14_NOSE - 1.86, -0.60, 0.05, 0.05), (F14_NOSE - 2.05, -0.62, 0.14, 0.15),
                (F14_NOSE - 2.95, -0.60, 0.14, 0.15), (F14_NOSE - 3.10, -0.52, 0.08, 0.08)], p, n=8))
    g.face2([f14_p(-0.07, 1.90, -0.55), f14_p(0.07, 1.90, -0.55), f14_p(0.07, 1.92, -0.68), f14_p(-0.07, 1.92, -0.68)],
            BLACK)
    # The canopy, the windscreen's bow and the sills' frames, the spine behind.
    g.add(tube([f14_glass(*r) for r in F14_CANOPY], CANOPY, cap1=False))
    bow = [q + Vector((0, 0, 0.012)) for q in f14_glass(3.88, 0.97, 0.49, 1.45)]
    g.add(tube([bow, [q - Vector((0, 0.07, 0)) for q in bow]], DARK, cap0=False, cap1=False))
    g.add(tube([f14_glass(*r) for r in F14_SPINE], p, cap0=False))
    sills = F14_CANOPY + F14_SPINE[1:]
    for sx in (-1, 1):
        edge = [(f14_p(sx * hw, s, sill), f14_p(sx * hw, s, sill - 0.10)) for s, sill, hw, _ in sills]
        for (a, b), (c, d) in zip(edge, edge[1:]):
            g.face([a, c, d, b], p, Vector((0, 0.5 * (a.y + c.y), a.z)))
    for sx in (-1, 1):
        g.add(f14_nacelle(sx, p))
        g.add(f14_nozzle(sx))
    g.add(mirror(f14_glove(p)))
    g.add(mirror(f14_panel(F14_SHELF, p)))
    g.add(mirror(f14_panel(F14_TAILERON, p)))
    # The fins canted out on the nacelles, their feet running on down into them (the nacelles'
    # tops fall away aft) and cut away over the nozzles; the ventral fins under them.
    for sx in (-1, 1):
        g.add(wing(tuple(f14_p(sx * 1.47, 14.99, 0.50)), 2.91, tuple(f14_p(sx * 1.70, 17.54, 3.05)), 1.18, p, t=0.05,
                   vertical=True, mirror=False))
        g.add(wing(tuple(f14_p(sx * 1.43, 14.54, 0.05)), 2.41, tuple(f14_p(sx * 1.47, 14.99, 0.50)), 2.91, p, t=0.05,
                   vertical=True, mirror=False))
        g.add(wing(tuple(f14_p(sx * 1.40, 13.40, -0.95)), 1.70, tuple(f14_p(sx * 1.44, 14.40, -1.30)), 0.70, p, t=0.06,
                   vertical=True, mirror=False))
    # The arresting hook stowed under the beaver tail.
    g.add(block(-0.05, 0.05, F14_NOSE - 18.30, F14_NOSE - 16.60, -0.47, -0.40, DARK))
    fl = Geo()
    for sx in (-1, 1):
        _, x, z, *_ = F14_NACELLE[-1]
        fl.add(flame(sx * x, F14_NOSE - 18.20, z, 0.34, 3.6))
    right = f14_wing()
    px, ps = F14_PIVOT
    parts = [(right, tuple(f14_p(px, ps, F14_WING_Z)), F14_WING_SLOTS[0]),
             (right.mirrored(), tuple(f14_p(-px, ps, F14_WING_Z)), F14_WING_SLOTS[1])]
    # The navigation lights on the gloves' tips (the outer wings move), the white ones on the fins.
    tip = lambda sx: tuple(f14_p(sx * 3.20, 10.45, F14_WING_Z))
    fin = lambda sx: tuple(f14_p(sx * 1.70, 18.70, 3.05))
    return Craft(g, tip(-1), tip(1), [fin(-1), fin(1)], fl, gear=f14_gear(), parts=parts,
                 stations=("F14_STATIONS", F14_STATIONS, p), groups=[([(STORES_SLOT, 1)], f14_lantirn())])


def f14_gear():
    """The gear down: the nose leg with its twin wheels and launch bar, the main legs from the
    gloves' undersides slanting out to the wheels, their doors."""
    g = Geo()
    r = 0.29
    axle = f14_p(0, 5.10, F14_GROUND + r)
    for x in (-0.15, 0.15):
        g.add(mklib.wheel((x, axle.y, axle.z), r, 0.15, BLACK, n=8))
    g.add(frustum(tuple(f14_p(0, 4.85, -0.70)), tuple(axle + Vector((0, 0, 0.08))), 0.08, 0.07, GREY_L, n=5))
    g.add(frustum(tuple(f14_p(0, 4.20, -0.70)), tuple(f14_p(0, 4.80, -1.15)), 0.04, 0.04, GREY_L, n=4))
    # The launch bar, down and forward to the deck.
    g.add(frustum(tuple(axle + Vector((0, 0.05, 0.12))), tuple(f14_p(0, 4.30, F14_GROUND + 0.08)), 0.03, 0.03, GREY_L,
                  n=4))
    for sx in (-1, 1):
        g.face2([f14_p(sx * 0.30, 4.30, -0.70), f14_p(sx * 0.30, 5.70, -0.72), f14_p(sx * 0.32, 5.70, -1.10),
                 f14_p(sx * 0.32, 4.30, -1.08)], F14_GREY)
    r = 0.47
    for sx in (-1, 1):
        axle = f14_p(sx * 2.45, 12.15, F14_GROUND + r)
        g.add(mklib.wheel(tuple(axle), r, 0.28, BLACK, n=10))
        g.add(frustum(tuple(f14_p(sx * 2.05, 11.90, 0.45)), tuple(axle + Vector((-sx * 0.18, 0, 0.12))), 0.10, 0.09,
                      GREY_L, n=5))
        g.add(frustum(tuple(f14_p(sx * 1.95, 11.00, 0.10)), tuple(axle + Vector((-sx * 0.18, 0, 0.55))), 0.05, 0.05,
                      GREY_L, n=4))
        g.face2([f14_p(sx * 2.28, 11.10, 0.45), f14_p(sx * 2.28, 12.60, 0.45), f14_p(sx * 2.36, 12.60, -0.25),
                 f14_p(sx * 2.36, 11.10, -0.25)], F14_GREY)
    return g


# The F-4E Phantom II from J. Temma's side view (205 px/m) and W. Jaworski's 1:72 plan and front
# views (164 px/m): points as (x, s m aft of the radome's tip, z), z 0 the radome tip's height
# (1.54 m above the ground). The long gun nose with the M61's fairing under the chin, the tandem
# cockpits under the fixed windscreen and the two clamshell canopies, the spine behind them, the
# side intakes with their splitter plates standing off the fuselage, the deep body over the four
# semi-recessed Sparrow wells, the wing (the inner panels flat, the outer ones from the fold at 12
# degrees of dihedral with the dogtooth), the J79s' nozzles low under the tail, the stabilators at
# 23 degrees of anhedral, the fin with its tip fairing.
F4_NOSE = 9.00
F4_GREY = Ramp(231, 237)
F4_GROUND = -1.54
# Fuselage rings, right half from the top round to the keel (14 points): "round" rings ahead of
# the windscreen (top, bottom, half width, centre); `f4_cockpit` rings under the canopy (the deck at
# the sills' height, the sides' half width, the bottom); `f4_wide` rings from behind the canopy
# (the deck under the spine, the shoulders over the intake ducts, the sides, the belly with the
# Sparrow wells' troughs up to `roof`); explicit rings round the engines and the tail.
F4_ROUND = (90, 74, 58, 42, 27, 12, 0, -12, -27, -42, -57, -72, -84, -90)


def f4_cockpit(sill, deck, side, bottom, upper=None):
    """A ring under the canopy: the deck at the sills' height `sill`, `deck` half wide, the sides
    `upper` out under the sills, `side` out lower down (behind the splitter plates, where the
    fuselage fills the gap behind them), the bottom at `bottom`."""
    up = side if upper is None else upper
    z4 = min(sill - 0.30, 1.10)
    return [(0.0, sill), (deck, sill), (up - 0.05, sill - 0.06), (up, sill - 0.20),
            (up + 0.005, z4), (side, z4 - 0.10), (side + 0.01, 0.40), (side, 0.02),
            (side - 0.04, bottom + 0.14), (side - 0.10, bottom + 0.05), (side - 0.15, bottom + 0.015),
            (0.28, bottom), (0.26, bottom), (0.0, bottom)]


def f4_wide(top, spine, duct, hw, belly, roof=None, keel=None):
    """A ring of the centre body: the deck at `top` under the spine (half width `spine`), the
    shoulders down to the ducts' tops at `duct`, the sides `hw` out, the belly at `belly` with
    the wells' troughs (x 0.26 to 1.06) up to `roof`, the keel between them at `keel`."""
    roof = belly if roof is None else roof
    keel = belly if keel is None else keel
    wo = min(1.08, hw - 0.06)
    return [(0.0, top), (spine, top), (spine + 0.17, top - 0.10), (spine + 0.34, duct + 0.06),
            (hw - 0.16, duct), (hw - 0.02, duct - 0.20), (hw, 0.45), (hw - 0.01, 0.05),
            (hw - 0.12, belly + 0.03), (wo, belly), (wo - 0.02, roof), (0.28, roof), (0.26, keel), (0.0, keel)]


F4_BODY = [
    (0.00, [(0.0, 0.0)] * 14),
    (0.10, "round", 0.065, -0.050, 0.065, 0.005),
    (0.35, "round", 0.215, -0.135, 0.195, 0.030),
    (0.70, "round", 0.390, -0.215, 0.330, 0.070),
    (1.16, "round", 0.545, -0.270, 0.440, 0.120),
    (1.59, "round", 0.635, -0.300, 0.490, 0.160),
    (2.30, "round", 0.770, -0.290, 0.555, 0.220),
    (2.90, "round", 0.880, -0.280, 0.590, 0.270),
    (3.20, f4_cockpit(0.94, 0.42, 0.60, -0.28)),
    (3.80, f4_cockpit(1.02, 0.46, 0.61, -0.28)),
    (4.60, f4_cockpit(1.18, 0.48, 0.62, -0.27)),
    (5.60, f4_cockpit(1.39, 0.48, 0.62, -0.22)),
    (6.20, f4_cockpit(1.49, 0.47, 0.70, -0.21, upper=0.60)),
    (6.71, f4_cockpit(1.585, 0.45, 0.77, -0.20, upper=0.58)),
    (7.20, f4_wide(1.57, 0.42, 1.10, 1.39, -0.20, roof=0.10)),
    (7.70, f4_wide(1.57, 0.42, 1.11, 1.40, -0.20, roof=0.10)),
    (10.50, f4_wide(1.57, 0.40, 1.12, 1.39, -0.22, roof=0.10)),
    (12.60, f4_wide(1.58, 0.38, 1.12, 1.27, -0.24, roof=0.10)),
    (13.50, f4_wide(1.60, 0.36, 1.10, 1.07, -0.25, roof=0.10)),
    (14.10, f4_wide(1.60, 0.33, 1.06, 1.00, -0.24, roof=0.10)),
    (14.70, [(0.0, 1.60), (0.30, 1.60), (0.46, 1.52), (0.56, 1.38), (0.62, 1.20), (0.64, 1.00), (0.64, 0.82),
             (0.60, 0.70), (0.48, 0.62), (0.30, 0.50), (0.18, 0.20), (0.14, 0.00), (0.10, -0.14), (0.0, -0.16)]),
    (15.50, [(0.0, 1.60), (0.27, 1.60), (0.40, 1.53), (0.49, 1.40), (0.53, 1.22), (0.54, 1.04), (0.53, 0.88),
             (0.49, 0.74), (0.42, 0.62), (0.32, 0.50), (0.22, 0.38), (0.14, 0.27), (0.07, 0.20), (0.0, 0.18)]),
    (16.50, [(0.0, 1.58), (0.22, 1.58), (0.33, 1.52), (0.40, 1.42), (0.43, 1.28), (0.43, 1.14), (0.42, 1.00),
             (0.39, 0.88), (0.35, 0.79), (0.29, 0.72), (0.22, 0.67), (0.15, 0.64), (0.07, 0.62), (0.0, 0.62)]),
    (17.50, [(0.0, 1.53), (0.15, 1.53), (0.22, 1.49), (0.27, 1.42), (0.29, 1.33), (0.29, 1.24), (0.28, 1.15),
             (0.26, 1.08), (0.23, 1.01), (0.19, 0.97), (0.14, 0.94), (0.09, 0.92), (0.04, 0.91), (0.0, 0.91)]),
    (18.20, "round", 1.52, 1.14, 0.19, 1.34),
    (18.40, "round", 1.38, 1.32, 0.03, 1.35),
]
# The glass, (s, sill z, half width at the sill, top): the fixed windscreen from its foot at s
# 3.20 to its bow (s 4.17 at the top, 4.27 at the sill), the front canopy back to its rear frame
# (s 5.60 to 5.70), the rear one to its frame at s 6.71; the spine behind (s, foot z, half width,
# top).
F4_CANOPY = [(3.20, 0.94, 0.40, 0.955), (3.40, 0.965, 0.43, 1.065), (3.80, 1.02, 0.46, 1.27),
             (4.20, 1.085, 0.47, 1.47), (4.60, 1.18, 0.48, 1.60), (5.10, 1.29, 0.48, 1.715),
             (5.65, 1.39, 0.48, 1.785), (6.20, 1.49, 0.47, 1.81), (6.71, 1.585, 0.45, 1.81)]
# The windscreen's sections are flat across the top (the bullet-resistant front pane) this far
# out either side, the side quarter panels curving down from it to the sills.
F4_PANE_FLAT = {3.20: 0.19, 3.40: 0.20, 3.80: 0.21}
# The glass's section (fraction of the height, of the half width): a round arch, a quarter
# ellipse from the upright sill to the top (Jaworski's front view; rounder than F14_GLASS's
# square shoulders), points every 9 degrees round it.
F4_GLASS = [(round(math.sin(math.radians(a)), 4), round(math.cos(math.radians(a)), 4)) for a in range(0, 91, 9)]
# The front pane's plane (z at s on the centreline) and its oval: the frame's outer outline (the
# straight foot at s 3.24, the sides widening to the round top) and the glass inside it, as (half
# width at the foot, at the top's start, s of the foot, s where the top starts, s of the top).
F4_PANE_Z = (3.20, 0.955, 0.52)
F4_PANE_OVAL = [(0.13, 0.18, 3.24, 3.77, 4.12), (0.11, 0.16, 3.265, 3.77, 4.095)]
F4_SPINE = [(6.71, 1.585, 0.45, 1.81), (6.95, 1.58, 0.44, 1.80), (7.60, 1.57, 0.42, 1.765), (8.50, 1.57, 0.41, 1.75),
            (12.00, 1.58, 0.38, 1.75), (13.60, 1.60, 0.34, 1.75), (14.60, 1.60, 0.26, 1.69)]
# The frames across the glass: (s at the sill, s at the top, width).
F4_FRAMES = [(4.27, 4.17, 0.075), (5.70, 5.60, 0.045), (6.75, 6.70, 0.05)]
# The intake ducts from the cowl's lip (its top at s 5.56, its bottom at 5.76) back into the body:
# (s, centre x, centre z, half width, half height, squareness); the splitter plates standing off
# the fuselage's sides ahead of them: (x, s of the leading edge at the top, at the bottom, top z,
# bottom z).
F4_DUCT = [(5.56, 1.07, 0.49, 0.29, 0.63, 4.0), (6.30, 1.08, 0.49, 0.31, 0.645, 3.6),
           (7.00, 1.08, 0.48, 0.32, 0.65, 3.2), (7.60, 1.06, 0.48, 0.30, 0.62, 3.0)]
F4_LIP_S = (5.56, 5.76)
F4_SPLITTER = (0.765, 4.71, 4.88, 1.10, -0.16)
# The wing: streamwise sections (x, s of the leading edge, s of the trailing edge, z, thickness);
# the inner panels flat, the outer panels from the fold (x 4.04) at 12 degrees of dihedral, their
# leading edge 0.30 m ahead of the inner one's at the fold (the dogtooth).
F4_WING_Z = 0.03
F4_FOLD = 4.04
F4_DIHEDRAL = math.tan(math.radians(12.0))
F4_WING = [(1.10, 6.57, 12.52, F4_WING_Z, 0.34), (1.37, 6.91, 12.585, F4_WING_Z, 0.34),
           (2.70, 8.59, 12.90, F4_WING_Z, 0.21), (F4_FOLD, 10.28, 13.225, F4_WING_Z, 0.15)]
F4_OUTER = [(F4_FOLD, 9.98, 13.225, 0.15), (5.75, 12.27, 13.64, 0.05), (5.87, 12.43, 13.67, 0.03)]
# The stabilators at 23 degrees of anhedral: (x, s of the leading edge, s of the trailing edge, z,
# thickness), their roots in the tail at the pivot's height.
F4_STAB = [(0.25, 15.40, 17.95, 1.22, 0.14), (0.53, 15.67, 18.02, 1.10, 0.13), (2.42, 17.64, 18.29, 0.30, 0.03)]
# The fin from horizontal sections (z, s of the leading edge, s of the trailing edge, thickness):
# its root in the spine and the tail cone, the rudder's foot standing clear over the tail cone at
# z 1.66, its trailing edge straight up to the tip (s 18.29 to 18.37), the tip under the cap.
F4_FIN = [(1.50, 12.97, 17.40, 0.17), (1.66, 13.32, 18.29, 0.16), (3.18, 16.63, 18.37, 0.08),
          (3.40, 17.11, 18.33, 0.07)]
# The tip's cap along the top (z, s of its front, of its back), the radar warning receiver's pod
# under its back end (z of the axis, s of its front, of its back, radius).
F4_FIN_CAP = (3.42, 17.02, 18.34)
F4_RWR = (3.275, 17.88, 18.52, 0.065)
# The engines' axes (x; s, z at the nozzle's base and exit, radius at each).
F4_NOZZLE = (0.63, 14.00, 0.36, 0.50, 14.72, 0.28, 0.46)
# The F-4E's stations (src/loadout.rs `F4_STATIONS`): the outboard pylons, the inboard pylons with
# their LAU-7 rails either side, the semi-recessed Sparrow wells (the missiles' lugs at z -0.16,
# their upper fins in the troughs), the centreline pylon.
F4_WELL_Z = -0.16
F4_STATIONS = [Station(0.40, chord=1.9, w=0.08), Station(0.0, side=2, out=0.32, outboard=True),
               Station(0.58, chord=2.0, w=0.08), Station(0.0, side=2, out=0.32),
               Station(0.0, top=F4_WELL_Z), Station(0.0, top=F4_WELL_Z), Station(0.25, chord=2.0, w=0.08),
               Station(0.0, top=F4_WELL_Z), Station(0.0, top=F4_WELL_Z), Station(0.0, side=10, out=0.32),
               Station(0.58, chord=2.0, w=0.08), Station(0.0, side=10, out=0.32, outboard=True),
               Station(0.40, chord=1.9, w=0.08)]


def f4_p(x, s, z):
    return Vector((x, F4_NOSE - s, z))


def f4_ring(s, *spec):
    if spec[0] == "round":
        top, bottom, hw, zc = spec[1:]
        right = []
        for a in F4_ROUND:
            r = math.radians(a)
            c, sn = math.cos(r), math.sin(r)
            h = top - zc if sn > 0 else zc - bottom
            right.append((hw * abs(c) ** (2 / 2.3), zc + math.copysign(abs(sn) ** (2 / 2.3), sn) * h))
    else:
        right = spec[0]
    left = [(-x, z) for x, z in reversed(right[1:-1])]
    return [f4_p(x, s, z) for x, z in right + left]


def f4_glass(s, sill, hw, top):
    flat = F4_PANE_FLAT.get(s)
    if flat is None:
        right = [(hw * w, sill + (top - sill) * t) for t, w in F4_GLASS]
    else:
        # The side quarter panel up to the flat front pane's edge, then across it.
        t6, w6 = F4_GLASS[-2]
        right = [(flat + (hw - flat) * (w - w6) / (1.0 - w6), sill + (top - sill) * t / t6) for t, w in F4_GLASS[:-1]]
        right.append((0.0, top))
    left = [(-x, z) for x, z in reversed(right[:-1])]
    return [f4_p(x, s, z) for x, z in right + left]


def f4_glass_at(s):
    """The glass's section (sill, half width, top) at s, between the table's."""
    for (s0, *a), (s1, *b) in zip(F4_CANOPY, F4_CANOPY[1:]):
        if s0 <= s <= s1:
            t = (s - s0) / (s1 - s0)
            return [u + (v - u) * t for u, v in zip(a, b)]
    raise ValueError(s)


def f4_oval(hw0, hw1, s0, s1, s2, n=7):
    """The right half of an oval on the front pane, (x, s) from the foot's middle round to the
    top: the straight foot, the sides widening up to s1, the round top (an ellipse) to s2."""
    pts = [(0.0, s0), (hw0 - 0.03, s0), (hw0, s0 + 0.03), (0.5 * (hw0 + hw1), 0.5 * (s0 + s1)), (hw1, s1)]
    for k in range(1, n + 1):
        a = math.radians(90.0 * k / n)
        pts.append((hw1 * math.cos(a), s1 + (s2 - s1) * math.sin(a)))
    return pts


def f4_pane_frame():
    """The front pane's oval frame, a band between the outer and the inner outline lying just
    over the flat glass (its plane's normal out of the windscreen)."""
    s0, z0, slope = F4_PANE_Z
    n = Vector((0, slope, 1)).normalized()
    at = lambda x, s: f4_p(x, s, z0 + slope * (s - s0)) + n * 0.016
    outer, inner = [f4_oval(*o) for o in F4_PANE_OVAL]
    g = Geo()
    for sx in (-1, 1):
        for (xa, sa), (xb, sb), (xc, sc), (xd, sd) in zip(outer, outer[1:], inner[1:], inner):
            g.face([at(sx * xa, sa), at(sx * xb, sb), at(sx * xc, sc), at(sx * xd, sd)], DARK,
                   at(0, 3.7) - n)
    return g


def f4_panel(sections, paint):
    """A wing from streamwise sections (x, s of the leading edge, s of the trailing edge, z,
    thickness), its ridge at 35% of the chord."""
    rings = []
    for x, le, te, z, t in sections:
        mid = le + 0.35 * (te - le)
        d = Vector((0, 0, t / 2))
        rings.append([f4_p(x, le, z), f4_p(x, mid, z) + d, f4_p(x, te, z), f4_p(x, mid, z) - d])
    return tube(rings, paint)


def f4_intake(sx, paint):
    """An intake (`sx` -1 left, 1 right): the duct's walls from the raked lip back into the body,
    dark inside to the black mouth; the splitter plate standing off the fuselage ahead of it."""
    n = 16
    rings = [ring((sx * x, F4_NOSE - s, z), hw, hh, n=n, power=sq) for s, x, z, hw, hh, sq in F4_DUCT]
    s0, s1 = F4_LIP_S
    zt, zb = F4_DUCT[0][2] + F4_DUCT[0][4], F4_DUCT[0][2] - F4_DUCT[0][4]
    lip = [Vector((p.x, F4_NOSE - (s0 + (zt - p.z) / (zt - zb) * (s1 - s0)), p.z)) for p in rings[0]]
    g = tube([lip] + rings[1:], paint, cap0=False, wound=True)
    inner = [ring((sx * x, F4_NOSE - s, z), hw - 0.04, hh - 0.04, n=n, power=sq) for s, x, z, hw, hh, sq in F4_DUCT[:2]]
    lip_in = [Vector((p.x, q.y - 0.01, p.z)) for p, q in zip(inner[0], lip)]
    walls = tube([lip_in, inner[1]], DARK, cap0=False, cap1=False, wound=True)
    walls.faces = [(list(reversed(pts)), c) for pts, c in walls.faces]
    g.add(walls)
    for k in range(n):
        k1 = (k + 1) % n
        g.face([lip[k], lip_in[k], lip_in[k1], lip[k1]], paint, f4_p(sx * F4_DUCT[0][1], s0 + 2.0, 0.0))
    g.face(inner[1], BLACK, f4_p(sx * 1.07, 9.0, 0.0))
    # The splitter plate: its leading edge raked back from the top, the corners rounded, back to
    # the lip (the variable ramp inside the duct carries on from it).
    x, lt, lb, top, bot = F4_SPLITTER
    edge = []
    for k in range(9):
        t = k / 8
        z = top + (bot - top) * t
        s = lt + (lb - lt) * t
        # Round the leading edge's corners: 0.16 m radius at the top and the bottom.
        for zc, sign in ((top - 0.16, 1.0), (bot + 0.16, -1.0)):
            d = (z - zc) * sign
            if d > 0:
                s += 0.16 - math.sqrt(max(0.0, 0.16 ** 2 - d ** 2))
        edge.append((s, z))
    back = 6.10
    outline = edge + [(back, bot), (back, top)]
    for xx, out in ((x - 0.02, -1.0), (x + 0.02, 1.0)):
        g.face([f4_p(sx * xx, s, z) for s, z in outline], paint, f4_p(sx * (xx - out), 5.3, 0.5))
    for (sa, za), (sb, zb) in zip(edge, edge[1:]):
        g.face([f4_p(sx * (x - 0.02), sa, za), f4_p(sx * (x + 0.02), sa, za), f4_p(sx * (x + 0.02), sb, zb),
                f4_p(sx * (x - 0.02), sb, zb)], paint, f4_p(sx * x, 6.0, 0.5))
    for s0_, z0_, s1_, z1_ in ((edge[0][0], top, back, top), (edge[-1][0], bot, back, bot)):
        g.face2([f4_p(sx * (x - 0.02), s0_, z0_), f4_p(sx * (x + 0.02), s0_, z0_), f4_p(sx * (x + 0.02), s1_, z1_),
                 f4_p(sx * (x - 0.02), s1_, z1_)], paint)
    # The variable ramp's perforated panel on the plate's face, from its slanted front line back
    # into the duct.
    rt, rb = 5.20, 5.40
    g.face([f4_p(sx * (x + 0.025), rt, top - 0.03), f4_p(sx * (x + 0.025), rb, bot + 0.03),
            f4_p(sx * (x + 0.025), back, bot + 0.03), f4_p(sx * (x + 0.025), back, top - 0.03)], GREY_D,
           f4_p(sx * (x - 1.0), 5.6, 0.5))
    # The diverter between the plate and the fuselage's side, behind the gap.
    g.add(hexa([f4_p(sx * 0.60, 5.55, bot + 0.05), f4_p(sx * x, 5.20, bot + 0.05), f4_p(sx * x, 6.10, bot + 0.05),
                f4_p(sx * 0.70, 6.10, bot + 0.05), f4_p(sx * 0.60, 5.55, top - 0.05), f4_p(sx * x, 5.20, top - 0.05),
                f4_p(sx * x, 6.10, top - 0.05), f4_p(sx * 0.70, 6.10, top - 0.05)], DARK))
    return g


def f4_nozzle(sx):
    x, s0, z0, r0, s1, z1, r1 = F4_NOZZLE
    g = frustum(tuple(f4_p(sx * x, s0, z0)), tuple(f4_p(sx * x, s1, z1)), r0, r1, DARK, n=14, caps=False)
    g.face([f4_p(sx * x + (r1 - 0.04) * math.cos(a), s1 - 0.12, z1 + (r1 - 0.04) * math.sin(a))
            for a in (2 * math.pi * k / 14 for k in range(14))], FLAME, f4_p(sx * x, s0, z0))
    return g


def f4e():
    p = F4_GREY
    rings = [f4_ring(s, *spec) if spec[0] == "round" else f4_ring(s, spec[0]) for s, *spec in F4_BODY]
    g = Geo().add(tube(rings, p, paints=[RADOME] * 5 + [p] * (len(rings) - 6), wound=True))
    # The pitot probe on the radome's tip.
    g.add(frustum(tuple(f4_p(0, 0.03, 0.0)), tuple(f4_p(0, -0.62, 0.0)), 0.03, 0.012, GREY_L, n=5))
    # The M61's fairing under the chin, the muzzle at its front.
    g.add(loft([(F4_NOSE - 0.95, -0.405, 0.05, 0.05), (F4_NOSE - 0.98, -0.400, 0.15, 0.125),
                (F4_NOSE - 1.15, -0.400, 0.21, 0.135), (F4_NOSE - 3.00, -0.395, 0.22, 0.14),
                (F4_NOSE - 4.20, -0.320, 0.17, 0.07), (F4_NOSE - 4.90, -0.240, 0.09, 0.03)], p, n=10))
    g.face(ring(tuple(f4_p(0, 0.965, -0.43)), 0.055, 0.055, n=8, axis=(0, 1, 0)), BLACK, f4_p(0, 2.0, -0.43))
    # The canopy: the windscreen and the two canopies' glass, the frames across it, the sills'
    # rails; the spine behind.
    g.add(tube([f4_glass(*r) for r in F4_CANOPY], CANOPY, cap1=False))
    up = Vector((0, 0, 0.012))
    for s_sill, s_top, w in F4_FRAMES:
        def hoop(ds):
            out = []
            for t, wv in F4_GLASS:
                s = s_sill + (s_top - s_sill) * t + ds
                sill, hw, top = f4_glass_at(min(max(s, F4_CANOPY[0][0]), F4_CANOPY[-1][0]))
                out.append((hw * wv + 0.012, sill + (top - sill) * t + 0.012, s))
            right = [f4_p(x, s, z) for x, z, s in out]
            left = [Vector((-q.x, q.y, q.z)) for q in reversed(right[:-1])]
            return right + left
        g.add(tube([hoop(-w / 2), hoop(w / 2)], DARK, cap0=False, cap1=False))
    # The windscreen's front pane: its oval frame lying on the flat glass, the glass inside it.
    g.add(f4_pane_frame())
    g.add(tube([f4_glass(*r) for r in F4_SPINE], p, cap0=False))
    sills = F4_CANOPY + F4_SPINE[1:3]
    for sx in (-1, 1):
        edge = [(f4_p(sx * (hw + 0.01), s, sill + 0.03), f4_p(sx * (hw + 0.01), s, sill - 0.06)) for s, sill, hw, _ in sills]
        for (a, b), (c, d) in zip(edge, edge[1:]):
            g.face([a, c, d, b], DARK, Vector((0, 0.5 * (a.y + c.y), a.z)))
    for sx in (-1, 1):
        g.add(f4_intake(sx, p))
        g.add(f4_nozzle(sx))
    # The wing: the inner panels, the outer ones from the fold at 12 degrees of dihedral.
    outer = [(x, le, te, F4_WING_Z + (x - F4_FOLD) * F4_DIHEDRAL, t) for x, le, te, t in F4_OUTER]
    g.add(mirror(f4_panel(F4_WING, p)))
    g.add(mirror(f4_panel(outer, p)))
    g.add(mirror(f4_panel(F4_STAB, p)))
    # The fin, its ridge at 35% of the chord.
    rings = []
    for z, le, te, th in F4_FIN:
        mid = le + 0.35 * (te - le)
        d = Vector((th / 2, 0, 0))
        rings.append([f4_p(0, le, z), f4_p(0, mid, z) + d, f4_p(0, te, z), f4_p(0, mid, z) - d])
    g.add(tube(rings, p))
    # The tip's cap, the radar warning receiver's pod under its back end, the small boom under
    # the rudder's foot over the tail cone.
    cz, c0, c1 = F4_FIN_CAP
    g.add(loft([(F4_NOSE - c0, cz - 0.03, 0.01, 0.01), (F4_NOSE - c0 - 0.25, cz, 0.045, 0.03),
                (F4_NOSE - c1 + 0.04, cz, 0.045, 0.03), (F4_NOSE - c1, cz - 0.01, 0.04, 0.025)], p, n=8))
    rz, r0, r1, rr = F4_RWR
    g.add(loft([(F4_NOSE - r0, rz, 0.01, 0.01), (F4_NOSE - r0 - 0.12, rz, rr * 0.8, rr * 0.8),
                (F4_NOSE - r0 - 0.30, rz, rr, rr), (F4_NOSE - r1 + 0.10, rz, rr * 0.95, rr * 0.95),
                (F4_NOSE - r1, rz, 0.02, 0.02)], p, n=8))
    g.add(loft([(F4_NOSE - 18.00, 1.635, 0.035, 0.035), (F4_NOSE - 18.52, 1.625, 0.035, 0.035),
                (F4_NOSE - 18.57, 1.625, 0.012, 0.012)], p, n=6))
    # The UHF blade on the spine, the stub antenna behind the rear canopy.
    g.add(wing(tuple(f4_p(0, 10.34, 1.74)), 0.13, tuple(f4_p(0, 10.39, 1.82)), 0.06, p, t=0.10, vertical=True,
               mirror=False))
    g.add(frustum(tuple(f4_p(0, 7.19, 1.76)), tuple(f4_p(0, 7.19, 1.89)), 0.025, 0.022, DARK, n=6))
    # The arresting hook stowed under the tail, its point aft.
    g.add(block(-0.05, 0.05, F4_NOSE - 16.62, F4_NOSE - 15.40, 0.50, 0.60, DARK))
    g.add(block(-0.06, 0.06, F4_NOSE - 16.68, F4_NOSE - 16.45, 0.46, 0.62, DARK))
    fl = Geo()
    x, _, _, _, s1, z1, r1 = F4_NOZZLE
    for sx in (-1, 1):
        fl.add(flame(sx * x, F4_NOSE - s1 - 0.10, z1, r1 * 0.9, 3.4))
    tip_z = F4_WING_Z + (5.87 - F4_FOLD) * F4_DIHEDRAL
    tip = lambda sx: tuple(f4_p(sx * 5.87, 12.95, tip_z))
    return Craft(g, tip(-1), tip(1), [tuple(f4_p(0, 18.45, 1.35))], fl, gear=f4_gear(),
                 stations=("F4_STATIONS", F4_STATIONS, p))


def f4_gear():
    """The gear down: the tall nose leg with its twin wheels behind the gun's fairing, its doors;
    the main legs from the wings' undersides to the single wheels, their doors."""
    g = Geo()
    r = 0.23
    axle = f4_p(0, 3.68, F4_GROUND + r)
    for x in (-0.14, 0.14):
        g.add(mklib.wheel((x, axle.y, axle.z), r, 0.13, BLACK, n=10))
    g.add(frustum(tuple(f4_p(0, 3.60, -0.40)), tuple(axle + Vector((0, 0.05, 0.10))), 0.08, 0.065, GREY_L, n=6))
    g.add(frustum(tuple(axle + Vector((0, 0.0, 0.06))), tuple(axle + Vector((0, 0.06, 0.30))), 0.06, 0.06, GREY_L, n=5))
    g.add(frustum(tuple(f4_p(0, 4.35, -0.36)), tuple(f4_p(0, 3.66, -0.95)), 0.04, 0.04, GREY_L, n=4))
    for sx in (-1, 1):
        g.face2([f4_p(sx * 0.20, 3.30, -0.45), f4_p(sx * 0.20, 4.20, -0.40), f4_p(sx * 0.22, 4.20, -0.64),
                 f4_p(sx * 0.22, 3.30, -0.68)], F4_GREY)
    r = 0.38
    for sx in (-1, 1):
        axle = f4_p(sx * 2.72, 10.77, F4_GROUND + r)
        g.add(mklib.wheel(tuple(axle), r, 0.26, BLACK, n=12))
        top = f4_p(sx * 2.55, 10.60, F4_WING_Z - 0.08)
        g.add(frustum(tuple(top), tuple(axle + Vector((-sx * 0.17, 0, 0.10))), 0.10, 0.085, GREY_L, n=6))
        g.add(frustum(tuple(f4_p(sx * 2.62, 11.35, F4_WING_Z - 0.06)), tuple(top + Vector((0, 0, -0.55))), 0.045, 0.045,
                      GREY_L, n=4))
        # The leg's door outboard of it: its leading edge down from the wing, its foot slanting
        # back up to the leg.
        g.face2([f4_p(sx * 2.92, 9.98, F4_WING_Z - 0.10), f4_p(sx * 2.92, 10.95, F4_WING_Z - 0.10),
                 f4_p(sx * 2.92, 10.95, -0.30), f4_p(sx * 2.92, 9.98, -0.78)], F4_GREY)
    return g


def modelled(path, name, paints):
    """Geometry of a mesh modelled by hand in Blender (object `name` in the .blend at `path`:
    metres, x right, y forward, z up, normals out): each face takes the paint its material
    `pal_NNN` maps to in `paints` (a Ramp shades the face by its normal, like the builders')."""
    with bpy.data.libraries.load(path) as (src, dst):
        dst.objects = [name]
    ob = dst.objects[0]
    me = ob.data
    mats = list(me.materials)
    g = Geo()
    for p in me.polygons:
        pts = [ob.matrix_world @ me.vertices[i].co for i in p.vertices]
        g.face(pts, paints[int(mats[p.material_index].name[4:7])])
    bpy.data.objects.remove(ob)
    bpy.data.meshes.remove(me)
    for m in mats:
        if m.users == 0:
            bpy.data.materials.remove(m)
    return g


def mig21():
    # Contributed model (assets-src/blend/mig21.blend); paints: body, canopy, nozzle lip, black
    # intake and nozzle walls, the nozzle's glowing exit.
    g = modelled(os.path.join(ROOT, "assets-src", "blend", "mig21.blend"), "mig21",
                 {224: GREY_L, 144: CANOPY, 235: DARK, 239: BLACK, 13: FLAME})
    g.add(wing((0, -4.3, -0.2), 1.5, (0, -4.95, -0.75), 0.85, GREY_L, t=0.06, vertical=True, mirror=False))  # ventral fin
    fl = flame(0, -7.0, 0.43, 0.42, 2.8)
    return Craft(g, (-3.46, -2.67, 0.06), (3.46, -2.67, 0.06), (), fl)


def mig23():
    g = loft([(8.4, 0.1, 0, 0), (7.4, 0.1, 0.4, 0.4), (5.5, 0.2, 0.6, 0.65), (3.5, 0.3, 0.7, 0.75), (0.0, 0.2, 0.9, 0.7),
              (-5.0, 0.15, 0.75, 0.65), (-7.3, 0.15, 0.6, 0.6)], GREY_D, n=8, power=2.4)
    g.add(loft([(8.4, 0.1, 0, 0), (7.4, 0.1, 0.4, 0.4), (6.8, 0.12, 0.5, 0.5)], RADOME, n=8))
    for s in (-1, 1):
        g.add(box_intake(s * 1.15, 3.6, -1.5, 0.15, 0.45, 0.65, slant=0.3, paint=GREY_D))
    g.add(canopy(5.0, 2.6, 0.75, 0.38, 0.45))
    # fixed glove, outer panels at mid sweep
    g.add(wing((0.9, 1.4, 0.45), 4.4, (2.2, -0.6, 0.45), 2.6, GREY_D, t=0.04))
    g.add(wing((2.2, -0.4, 0.45), 2.6, (6.2, -3.6, 0.45), 1.3, GREY_D, t=0.05))
    g.add(wing((0.7, -5.1, 0.1), 2.6, (3.3, -6.8, -0.2), 1.1, GREY_D, t=0.05))
    g.add(wing((0, -2.4, 0.75), 4.2, (0, -5.8, 3.8), 1.6, GREY_D, t=0.05, vertical=True, mirror=False))
    g.add(wing((0, -5.2, -0.6), 1.8, (0, -6.0, -1.6), 1.1, GREY_D, t=0.06, vertical=True, mirror=False))
    g.add(nozzle(0, -7.3, 0.15, 0.6, 0.8))
    fl = flame(0, -8.1, 0.15, 0.55, 3.0)
    gear = tricycle(MIG23_GROUND, (4.6, -0.45, 0.3, True), (-1.0, 1.2, -0.5, 1.33, 0.4), GREY_D)
    return Craft(g, (-6.2, -4.2, 0.45), (6.2, -4.2, 0.45), [(0, -6.6, 3.8)], fl, gear=gear)


def f5():
    g = loft([(7.2, 0.0, 0, 0), (6.0, 0.05, 0.3, 0.3), (4.4, 0.15, 0.5, 0.55), (2.5, 0.2, 0.6, 0.65), (0.0, 0.1, 0.75, 0.6),
              (-5.0, 0.05, 0.75, 0.55), (-6.6, 0.05, 0.7, 0.5)], GREY_B, n=8, power=2.4)
    for s in (-1, 1):
        g.add(box_intake(s * 0.85, 1.6, -1.2, 0.05, 0.3, 0.4, slant=-0.2, paint=GREY_B))
        g.add(nozzle(s * 0.38, -6.6, 0.05, 0.34, 0.6))
        g.add(missile(s * 4.1, -0.6, 0.0, 2.8))
    g.add(canopy(4.6, 2.2, 0.62, 0.36, 0.42))
    g.add(wing((0.3, 2.6, 0.0), 2.0, (0.7, 0.8, 0.0), 1.0, GREY_B, t=0.03))
    g.add(wing((0.7, 0.9, 0.0), 3.6, (4.05, -1.6, 0.0), 1.2, GREY_B, t=0.045))
    g.add(wing((0.6, -5.0, 0.15), 1.8, (2.4, -6.4, 0.15), 0.8, GREY_B, t=0.05))
    g.add(wing((0, -3.4, 0.6), 3.0, (0, -6.0, 3.1), 1.1, GREY_B, t=0.05, vertical=True, mirror=False))
    fl = Geo().add(flame(0.38, -7.2, 0.05, 0.3, 2.4)).add(flame(-0.38, -7.2, 0.05, 0.3, 2.4))
    return Craft(g, (-4.1, -2.4, 0.0), (4.1, -2.4, 0.0), [(0, -6.6, 3.1)], fl)


def mirage_f1():
    g = loft([(7.6, 0.1, 0, 0), (6.6, 0.1, 0.35, 0.35), (4.8, 0.2, 0.55, 0.6), (2.6, 0.25, 0.65, 0.7), (0.0, 0.2, 0.75, 0.7),
              (-5.0, 0.15, 0.7, 0.65), (-6.8, 0.15, 0.6, 0.6)], GREY_B, n=8, power=2.3)
    g.add(frustum((0, 7.6, 0.1), (0, 8.4, 0.1), 0.04, 0.02, BLACK, 4))
    for s in (-1, 1):
        g.add(loft([(3.0, 0.25, 0.0, 0.0), (2.2, 0.25, 0.4, 0.5), (-1.0, 0.25, 0.45, 0.55)], GREY_B, n=6, x=s * 0.75))
    g.add(canopy(4.8, 2.4, 0.72, 0.36, 0.42))
    g.add(wing((0.6, 0.0, 0.62), 3.8, (4.2, -2.8, 0.45), 1.6, GREY_B, t=0.04))
    g.add(wing((0.6, -4.8, 0.0), 2.2, (2.6, -6.4, 0.0), 1.0, GREY_B, t=0.05))
    g.add(wing((0, -2.6, 0.7), 3.6, (0, -5.6, 3.4), 1.3, GREY_B, t=0.05, vertical=True, mirror=False))
    g.add(nozzle(0, -6.8, 0.15, 0.6, 0.7))
    fl = flame(0, -7.5, 0.15, 0.55, 3.0)
    return Craft(g, (-4.2, -3.6, 0.45), (4.2, -3.6, 0.45), [(0, -6.2, 3.4)], fl)


def mig17():
    g = loft([(5.6, 0.0, 0.42, 0.45), (4.6, 0.05, 0.6, 0.65), (2.0, 0.1, 0.68, 0.72), (-1.5, 0.1, 0.6, 0.65), (-4.6, 0.15, 0.4, 0.45),
              (-5.6, 0.15, 0.36, 0.4)], GREY_L, n=8)
    g.add(frustum((0, 5.62, 0), (0, 5.55, 0), 0.36, 0.36, BLACK, 8))
    g.add(canopy(3.9, 2.0, 0.55, 0.32, 0.38))
    g.add(wing((0.6, 1.6, -0.1), 3.4, (4.8, -2.6, -0.3), 1.5, GREY_L, t=0.06))
    for s in (-1, 1):
        for fx in (2.0, 3.4):
            f = fx * s
            g.add(hexa([(f - 0.02, 1.6 - (fx - 0.6), -0.05), (f + 0.02, 1.6 - (fx - 0.6), -0.05), (f + 0.02, -0.9 - (fx - 0.6) * 0.75, -0.05),
                        (f - 0.02, -0.9 - (fx - 0.6) * 0.75, -0.05), (f - 0.02, 1.4 - (fx - 0.6), 0.2), (f + 0.02, 1.4 - (fx - 0.6), 0.2),
                        (f + 0.02, -0.8 - (fx - 0.6) * 0.75, 0.2), (f - 0.02, -0.8 - (fx - 0.6) * 0.75, 0.2)], GREY_D))
    g.add(wing((0, -2.4, 0.4), 3.4, (0, -5.0, 3.0), 1.6, GREY_L, t=0.06, vertical=True, mirror=False))
    g.add(wing((0.1, -3.9, 1.8), 1.9, (1.8, -5.0, 1.7), 0.9, GREY_L, t=0.05))
    g.add(nozzle(0, -5.6, 0.15, 0.36, 0.4))
    fl = flame(0, -6.0, 0.15, 0.32, 2.2)
    return Craft(g, (-4.8, -3.4, -0.3), (4.8, -3.4, -0.3), [(0, -5.8, 3.0)], fl)


def yak38():
    g = loft([(8.2, 0.1, 0, 0), (7.2, 0.1, 0.35, 0.35), (5.2, 0.2, 0.6, 0.65), (3.0, 0.3, 0.7, 0.8), (0.0, 0.2, 0.95, 0.85),
              (-5.0, 0.2, 0.75, 0.7), (-8.0, 0.3, 0.35, 0.4)], GREY_D, n=8, power=2.3)
    for s in (-1, 1):
        g.add(box_intake(s * 1.05, 2.4, -1.4, 0.2, 0.42, 0.65, slant=0.3, paint=GREY_D))
        g.add(frustum((s * 1.15, -1.0, -0.2), (s * 1.15, -1.9, -0.3), 0.45, 0.4, DARK, 8))
    g.add(canopy(5.6, 3.4, 0.75, 0.38, 0.45))
    g.add(wing((0.9, 0.0, 0.7), 3.6, (3.65, -2.0, 0.45), 1.6, GREY_D, t=0.05))
    g.add(wing((0.4, -5.2, 0.4), 1.9, (2.0, -6.4, 0.4), 0.9, GREY_D, t=0.05))
    g.add(wing((0, -3.6, 0.9), 3.4, (0, -6.6, 3.2), 1.4, GREY_D, t=0.05, vertical=True, mirror=False))
    return Craft(g, (-3.65, -2.8, 0.45), (3.65, -2.8, 0.45), [(0, -7.2, 3.2)])


# ---------------------------------------------------------------------------------------------
# The eras' enemy aircraft (assets/mission/eras.ron), AI only: the MiG-19S (2), the Il-28 (4),
# the Su-22M4 (17), the Su-24M (31) and the Su-25 (33), drawn from three-view drawings (the
# Wikimedia line drawings) at their published sizes. Points as (x, s m aft of the nose, z), z 0
# the fuselage's datum; `Era(nose)` maps them into the builder frame (y = nose - s).


class Era:
    """A builder's frame: its nose at y `nose`, points (x, s aft of the nose, z)."""

    def __init__(self, nose):
        self.nose = nose

    def p(self, x, s, z):
        return Vector((x, self.nose - s, z))

    def body(self, rows, paint, n=12, power=2.2, x=0.0, paints=None):
        """A loft through rows (s, top, bottom, half width)."""
        st = [(self.nose - s, (top + bottom) / 2, hw, (top - bottom) / 2) for s, top, bottom, hw in rows]
        return loft(st, paint, n=n, power=power, x=x, paints=paints)

    def canopy(self, rows, n=8):
        """Glass arches through rows (s, sill z, half width at the sill, top)."""
        return tube([f16_arch(self.nose - s, sill, hw, top, n) for s, sill, hw, top in rows], CANOPY)

    def wing(self, root, tip, paint, t=0.06, t_tip=None, mirror=True, peak=0.35):
        """A panel between (x, s of the leading edge, chord, z) at its root and its tip."""
        (xr, sr, cr, zr), (xt, st, ct, zt) = root, tip
        return wing((xr, self.nose - sr, zr), cr, (xt, self.nose - st, zt), ct, paint, t=t, t_tip=t_tip, mirror=mirror,
                    peak=peak)

    def fin(self, root, tip, paint, t=0.06, x=0.0, t_tip=None):
        """A vertical panel between (s of the leading edge, chord, z) at its root and its tip."""
        (sr, cr, zr), (st, ct, zt) = root, tip
        xt = x if not isinstance(x, tuple) else x[1]
        xr = x if not isinstance(x, tuple) else x[0]
        return wing((xr, self.nose - sr, zr), cr, (xt, self.nose - st, zt), ct, paint, t=t, t_tip=t_tip, vertical=True,
                    mirror=False)

    def cone(self, a, b, r0, r1, paint, n=8, caps=True):
        return frustum(self.p(*a), self.p(*b), r0, r1, paint, n, caps=caps)

    def fence(self, x, s0, s1, z, h, paint, lean=0.0):
        """A wing fence: a plate from round the leading edge at s0 to the trailing edge at s1."""
        g = Geo()
        g.face2([self.p(x, s0 - 0.06, z - 0.04), self.p(x + lean * 0.3, s0 + 0.12, z + h * 0.8),
                 self.p(x + lean, s1 - 0.15, z + h), self.p(x, s1, z + 0.02)], paint)
        return g

    def mouth(self, s, zc, hw, hh, paint=BLACK, n=12, power=2.2, x=0.0):
        """A dark intake face just ahead of a ring (s, centre z, half width, half height)."""
        g = Geo()
        g.face(ring((x, self.nose - s, zc), hw, hh, n, power), paint, (x, self.nose - s - 1.0, zc))
        return g


# The MiG-19S Farmer (J-6) from its three-view (12.54 m long without the probe, 9.0 m span; side
# 50.6 px/m, plan 52.6 px/m): the oval nose intake split by a vertical plate, the bubble canopy
# far forward, the 57 degree mid wing with one big fence on each side and anhedral, the two
# RD-9s side by side exhausting under the swept fin, the low swept stabilators, a ventral fin.
MIG19 = Era(6.27)
MIG19_GROUND = -1.27
MIG19_BODY = [(0.0, 0.50, -0.50, 0.41), (0.30, 0.60, -0.56, 0.50), (1.00, 0.66, -0.62, 0.60), (2.00, 0.70, -0.70, 0.70),
              (3.50, 0.83, -0.72, 0.80), (5.00, 0.85, -0.72, 0.81), (7.00, 0.84, -0.70, 0.79), (8.50, 0.78, -0.60, 0.74),
              (9.60, 0.60, -0.46, 0.66), (10.95, 0.38, -0.24, 0.62)]
MIG19_CANOPY = [(1.30, 0.58, 0.32, 0.64), (1.90, 0.62, 0.42, 1.03), (2.30, 0.64, 0.44, 1.09), (2.90, 0.70, 0.42, 1.08),
                (3.30, 0.75, 0.37, 1.00), (3.70, 0.79, 0.26, 0.88)]
# The wing: (x, s of the leading edge, chord, z) at its root inside the fuselage and its tip.
MIG19_WING = ((0.40, 1.85, 3.95, 0.20), (4.46, 8.04, 1.46, -0.15))
MIG19_FENCE_X = 2.60


def mig19():
    e, p = MIG19, GREY_L
    g = e.body(MIG19_BODY, p)
    # The intake: its dark face, the splitter plate across it, the probe under its lip.
    g.add(e.mouth(-0.005, 0.0, 0.36, 0.44))
    g.add(hexa([e.p(-0.025, -0.03, -0.44), e.p(0.025, -0.03, -0.44), e.p(0.025, 0.4, -0.44), e.p(-0.025, 0.4, -0.44),
                e.p(-0.025, -0.03, 0.44), e.p(0.025, -0.03, 0.44), e.p(0.025, 0.4, 0.44), e.p(-0.025, 0.4, 0.44)], GREY))
    g.add(e.cone((0.0, 0.1, -0.42), (0.0, -1.1, -0.42), 0.03, 0.02, DARK, n=4))
    g.add(e.canopy(MIG19_CANOPY))
    # The spine behind the canopy down to the fin.
    g.add(e.body([(3.60, 0.90, 0.70, 0.22), (5.50, 0.93, 0.70, 0.20), (8.80, 0.88, 0.66, 0.14), (9.60, 0.70, 0.55, 0.10)],
                 p, n=8))
    root, tip = MIG19_WING
    g.add(e.wing(root, tip, p, t=0.08, t_tip=0.06))
    # The big fence round the leading edge to the flaps, the root cannons in the wing roots.
    xf = MIG19_FENCE_X
    t = (xf - root[0]) / (tip[0] - root[0])
    s0 = root[1] + t * (tip[1] - root[1])
    s1 = s0 + root[2] + t * (tip[2] - root[2])
    zf = root[3] + t * (tip[3] - root[3])
    for s in (-1, 1):
        f = e.fence(xf, s0, s1, zf + 0.04, 0.22, p)
        g.add(f if s > 0 else f.mirrored())
        g.add(e.cone((s * 0.98, 2.35, 0.20), (s * 0.98, 1.95, 0.20), 0.05, 0.04, DARK, n=5))
    # The stabilators low on the rear fuselage, the fin and its dorsal fillet, the ventral fin.
    g.add(e.wing((0.45, 8.64, 1.54, 0.30), (2.29, 10.84, 1.33, 0.28), p, t=0.06, t_tip=0.05))
    g.add(e.fin((8.80, 2.20, 0.70), (10.87, 1.72, 2.29), p, t=0.07, t_tip=0.05))
    g.add(e.fin((6.30, 2.60, 0.80), (8.75, 0.30, 0.98), p, t=0.10))
    g.add(e.fin((9.40, 1.25, -0.38), (9.95, 0.70, -0.66), p, t=0.08))
    # The two nozzles side by side under the fin.
    fl = Geo()
    for s in (-1, 1):
        g.add(nozzle(s * 0.29, MIG19.nose - 10.75, 0.07, 0.27, 0.35))
        fl.add(flame(s * 0.29, MIG19.nose - 11.10, 0.07, 0.25, 2.6))
    gear = tricycle(MIG19_GROUND, (MIG19.nose - 1.95, -0.62, 0.24, False),
                    (MIG19.nose - 6.10, 2.05, 0.02, 2.20, 0.33), p)
    tip_l = (-tip[0] - 0.02, MIG19.nose - tip[1] - 0.6, tip[3])
    return Craft(g, tip_l, (-tip_l[0], tip_l[1], tip_l[2]), [(0, MIG19.nose - 12.4, 2.25)], fl, gear=gear)


# The Il-28 Beagle (17.65 m long with the tail turret, 21.45 m span; the drawing's plan is
# squeezed spanwise, so its lengths and spans are scaled each by its own): the glazed
# navigator's nose, the pilot's canopy, the straight shoulder wing, the two VK-1s in long
# nacelles slung under it, the swept fin and tailplane with dihedral, the tail gunner's turret.
IL28 = Era(8.825)
IL28_GROUND = -2.20
IL28_BODY = [(0.0, 0.05, -0.05, 0.05), (0.30, 0.40, -0.40, 0.42), (0.80, 0.60, -0.62, 0.62), (1.60, 0.70, -0.76, 0.75),
             (3.00, 0.78, -0.85, 0.85), (5.00, 0.85, -0.88, 0.88), (9.00, 0.85, -0.88, 0.88), (12.00, 0.82, -0.78, 0.80),
             (14.00, 0.78, -0.62, 0.68), (15.50, 0.70, -0.45, 0.55), (16.80, 0.55, -0.25, 0.42)]
IL28_CANOPY = [(3.10, 0.66, 0.30, 0.74), (3.60, 0.70, 0.45, 1.12), (4.20, 0.76, 0.48, 1.27), (4.80, 0.80, 0.43, 1.22),
               (5.25, 0.82, 0.30, 1.06)]
# The wing: (x, s of the leading edge, chord, z) at the root inside the fuselage and the tip.
IL28_WING = ((0.50, 8.00, 3.60, 0.55), (10.725, 8.00, 1.40, 0.95))
IL28_ENGINE = (3.00, 0.10, 0.76)


def il28():
    e, p = IL28, GREY_L
    # The glazed nose (its frame rings dark), the fuselage.
    g = e.body(IL28_BODY, p, paints=[CANOPY, CANOPY, CANOPY] + [p] * (len(IL28_BODY) - 4))
    g.add(e.body([(0.82, 0.62, -0.64, 0.63), (0.92, 0.65, -0.68, 0.66)], DARK))
    g.add(e.canopy(IL28_CANOPY))
    g.add(e.body([(5.20, 1.07, 0.70, 0.31), (6.20, 0.98, 0.70, 0.26), (7.20, 0.88, 0.70, 0.10)], p, n=8))
    # The tail turret's glazing and its twin cannons.
    g.add(e.body([(16.75, 0.56, -0.26, 0.43), (17.05, 0.52, -0.22, 0.40), (17.30, 0.38, -0.08, 0.26), (17.42, 0.18, 0.06, 0.08)],
                 CANOPY, n=10))
    for s in (-1, 1):
        g.add(e.cone((s * 0.10, 17.10, 0.10), (s * 0.10, 17.65, 0.10), 0.035, 0.03, DARK, n=4))
    root, tip = IL28_WING
    g.add(e.wing(root, tip, p, t=0.13, t_tip=0.10))
    # The tailplane with its dihedral, the fin and its fillet.
    g.add(e.wing((0.40, 14.30, 2.05, 1.00), (3.60, 16.35, 0.90, 1.45), p, t=0.08, t_tip=0.06))
    g.add(e.fin((13.75, 2.25, 0.70), (16.45, 1.15, 4.20), p, t=0.09, t_tip=0.07))
    g.add(e.fin((12.40, 1.80, 0.75), (13.70, 0.40, 1.15), p, t=0.10))
    # The engines: long nacelles under the wing, the intakes well ahead of it.
    x, z, r = IL28_ENGINE
    fl = Geo()
    for s in (-1, 1):
        g.add(e.body([(4.90, z + r * 0.86, z - r * 0.86, r * 0.86), (5.30, z + r, z - r, r), (8.50, z + r * 1.02, z - r * 1.02, r),
                      (10.80, z + r * 0.92, z - r * 0.98, r * 0.92), (11.90, z + r * 0.62, z - r * 0.62, r * 0.62)], p,
                     x=s * x))
        g.add(e.mouth(4.895, z, r * 0.72, r * 0.72, x=s * x))
        g.add(e.cone((s * x, 4.95, z), (s * x, 4.60, z), r * 0.30, 0.05, DARK))
        g.add(nozzle(s * x, IL28.nose - 11.80, z, r * 0.55, 0.35))
        fl.add(flame(s * x, IL28.nose - 12.15, z, r * 0.5, 2.4))
    gear = tricycle(IL28_GROUND, (IL28.nose - 2.90, -0.80, 0.30, False),
                    (IL28.nose - 9.70, x, z - r + 0.05, x, 0.52), p)
    tip_l = (-tip[0] - 0.02, IL28.nose - tip[1] - 0.7, tip[3])
    return Craft(g, tip_l, (-tip_l[0], tip_l[1], tip_l[2]), [(0, IL28.nose - 17.45, 0.15)], fl, gear=gear)


# The Su-22M4 Fitter-K (19.0 m long with the probes, 13.68 m span spread, 10.02 m swept; plan
# 74 px/m on the half-size Wikimedia drawing): the nose intake with its shock cone, the canopy
# under the dorsal spine, the long fixed gloves with fences at the pivots, the outer wings at a
# fixed 45 degrees (between 30 and 63), the swept fin and stabilators, the AL-21's big nozzle.
SU22 = Era(8.00)
SU22_GROUND = -1.85
SU22_BODY = [(0.64, 0.56, -0.56, 0.56), (1.50, 0.78, -0.60, 0.66), (2.50, 0.96, -0.62, 0.75), (4.00, 1.08, -0.63, 0.82),
             (6.00, 1.12, -0.63, 0.90), (10.00, 1.12, -0.63, 0.92), (13.50, 1.10, -0.55, 0.85), (15.00, 1.15, -0.38, 0.76),
             (16.60, 1.18, 0.02, 0.62)]
SU22_SPINE = [(4.70, 1.60, 0.95, 0.36), (8.00, 1.66, 0.95, 0.40), (12.10, 1.64, 0.95, 0.34), (13.70, 1.42, 0.95, 0.24),
              (14.60, 1.28, 0.95, 0.10)]
SU22_CANOPY = [(2.75, 1.00, 0.40, 1.08), (3.30, 1.04, 0.52, 1.46), (3.90, 1.07, 0.55, 1.64), (4.40, 1.09, 0.52, 1.67),
               (4.85, 1.10, 0.42, 1.60)]
# The gloves: (x, s of the leading edge, chord, z) at the root and at the pivot fence; the outer
# wings at 45 degrees from inside the gloves.
SU22_GLOVE = ((0.60, 4.95, 6.55, 0.00), (1.88, 7.41, 4.32, -0.10))
SU22_WING = ((1.70, 9.30, 2.80, -0.10), (6.10, 13.70, 0.80, -0.36))
SU22_NOZZLE = (0.58, 0.56)


def su22():
    e, p = SU22, GREY_D
    g = e.body(SU22_BODY, p)
    # The intake's dark face and the shock cone in it.
    g.add(e.mouth(0.635, 0.0, 0.50, 0.50))
    g.add(e.body([(0.0, 0.01, -0.01, 0.01), (0.45, 0.24, -0.24, 0.24), (0.90, 0.34, -0.34, 0.34)], RADOME, n=10))
    for s in (-1, 1):
        g.add(e.cone((s * 0.28, 1.00, 0.52), (s * 0.28, -0.70, 0.52), 0.04, 0.025, DARK, n=4))
    g.add(e.canopy(SU22_CANOPY))
    g.add(e.body(SU22_SPINE, p, n=8))
    groot, gtip = SU22_GLOVE
    g.add(e.wing(groot, gtip, p, t=0.05, t_tip=0.06))
    root, tip = SU22_WING
    g.add(e.wing(root, tip, p, t=0.06, t_tip=0.05))
    for s in (-1, 1):
        f = e.fence(1.90, 7.35, 11.70, -0.07, 0.24, p)
        g.add(f if s > 0 else f.mirrored())
    # The stabilators, the fin and its root fillet off the spine.
    g.add(e.wing((0.55, 13.30, 3.10, 0.55), (2.46, 16.56, 0.82, 0.45), p, t=0.05, t_tip=0.04))
    g.add(e.fin((14.00, 3.55, 1.20), (16.95, 1.35, 3.70), p, t=0.06, t_tip=0.04))
    g.add(e.fin((12.80, 1.60, 1.40), (13.90, 0.30, 1.62), p, t=0.10))
    # The ventral fin under the rear fuselage.
    g.add(e.fin((13.50, 2.70, -0.45), (14.10, 1.70, -0.95), p, t=0.06))
    z, r = SU22_NOZZLE
    g.add(nozzle(0.0, SU22.nose - 16.50, z, r, 0.55))
    fl = flame(0.0, SU22.nose - 17.05, z, r * 0.9, 3.4)
    gear = tricycle(SU22_GROUND, (SU22.nose - 4.30, -0.60, 0.33, False),
                    (SU22.nose - 10.40, 1.45, -0.30, 1.90, 0.44), p)
    tip_l = (-tip[0] - 0.02, SU22.nose - tip[1] - 0.45, tip[3])
    return Craft(g, tip_l, (-tip_l[0], tip_l[1], tip_l[2]), [(0, SU22.nose - 18.20, 3.62)], fl, gear=gear)


# The Su-24M Fencer (22.67 m long, 17.64 m span spread, 10.37 m swept; the drawing's views at
# different scales, so its points are taken as fractions of the length and span): the long
# radome, the wide side-by-side cockpit, the box intakes either side, the flat rear fuselage
# between the big fixed gloves, the shoulder wings at a fixed 35 degrees (of 16 to 69), the tall
# fin, the stabilators, the two AL-21s' nozzles and the brake chute fairing between them.
SU24 = Era(11.10)
SU24_GROUND = -1.95
SU24_BODY = [(0.0, 0.02, -0.02, 0.02), (0.50, 0.30, -0.30, 0.32), (1.20, 0.50, -0.48, 0.52), (2.20, 0.64, -0.60, 0.68),
             (3.00, 0.72, -0.68, 0.84), (4.00, 0.78, -0.72, 0.95), (5.50, 0.82, -0.74, 1.00), (7.00, 0.82, -0.76, 1.05),
             (9.00, 0.84, -0.78, 1.42), (13.00, 0.84, -0.78, 1.52), (16.00, 0.78, -0.70, 1.42), (18.50, 0.64, -0.58, 1.24),
             (20.60, 0.56, -0.52, 1.08)]
SU24_CANOPY = [(3.95, 0.70, 0.62, 0.78), (4.60, 0.74, 0.86, 1.32), (5.40, 0.77, 0.89, 1.46), (6.20, 0.79, 0.84, 1.42),
               (6.85, 0.80, 0.62, 1.24)]
SU24_SPINE = [(6.80, 1.25, 0.70, 0.60), (9.00, 1.12, 0.70, 0.62), (13.00, 0.98, 0.70, 0.55), (15.50, 0.92, 0.70, 0.32)]
# The gloves and the outer wings: (x, s of the leading edge, chord, z) at root and tip.
SU24_GLOVE = ((1.30, 8.40, 7.20, 0.46), (2.62, 13.10, 2.55, 0.50))
SU24_WING = ((2.40, 13.20, 3.10, 0.50), (8.00, 17.10, 1.20, 0.42))
SU24_NOZZLE = (0.62, -0.05, 0.55)


def su24():
    e, p = SU24, GREY_B
    paints = [RADOME, RADOME, RADOME] + [p] * (len(SU24_BODY) - 4)
    g = e.body(SU24_BODY, p, power=2.6, paints=paints)
    g.add(e.cone((0.0, 0.05, 0.0), (0.0, -0.30, 0.0), 0.04, 0.02, DARK, n=4))
    g.add(e.canopy(SU24_CANOPY))
    g.add(e.body(SU24_SPINE, p, n=8))
    # The intakes: raked boxes off the fuselage's sides, their ducts back into the flat body.
    for s in (-1, 1):
        g.add(box_intake(s * 1.30, SU24.nose - 7.70, SU24.nose - 13.50, -0.05, 0.30, 0.56, slant=0.45, paint=p))
    groot, gtip = SU24_GLOVE
    g.add(e.wing(groot, gtip, p, t=0.05, t_tip=0.07))
    root, tip = SU24_WING
    g.add(e.wing(root, tip, p, t=0.07, t_tip=0.05))
    # The stabilators, the fin with its dorsal fillet, two ventral fins.
    g.add(e.wing((1.00, 18.10, 3.30, 0.05), (4.15, 20.55, 0.95, -0.10), p, t=0.05, t_tip=0.04))
    g.add(e.fin((15.90, 5.80, 0.75), (20.90, 1.40, 4.15), p, t=0.06, t_tip=0.04))
    g.add(e.fin((14.20, 1.90, 0.90), (15.80, 0.40, 1.15), p, t=0.10))
    for s in (-1, 1):
        g.add(e.fin((18.20, 1.60, -0.50), (18.90, 0.90, -0.95), p, t=0.06, x=(s * 0.75, s * 0.85)))
    # The nozzles, the brake chute fairing between them.
    x, z, r = SU24_NOZZLE
    fl = Geo()
    for s in (-1, 1):
        g.add(e.body([(19.80, z + r, z - r, r), (20.70, z + r, z - r, r)], p, n=10, x=s * x))
        g.add(nozzle(s * x, SU24.nose - 20.65, z, r * 0.95, 0.55))
        fl.add(flame(s * x, SU24.nose - 21.20, z, r * 0.85, 3.4))
    g.add(e.body([(20.50, 0.55, 0.05, 0.30), (21.60, 0.48, 0.12, 0.22), (22.30, 0.36, 0.22, 0.08)], p, n=8))
    gear = tricycle(SU24_GROUND, (SU24.nose - 4.60, -0.72, 0.33, True),
                    (SU24.nose - 13.00, 1.35, -0.72, 1.65, 0.46), p)
    tip_l = (-tip[0] - 0.02, SU24.nose - tip[1] - 0.6, tip[3])
    return Craft(g, tip_l, (-tip_l[0], tip_l[1], tip_l[2]), [(0, SU24.nose - 22.20, 4.12)], fl, gear=gear)


# The Su-25 Frogfoot (15.53 m long with the probes, 14.36 m span; the half-size Wikimedia
# drawing, 88.7 px/m): the narrow armoured nose with a small canopy, the straight shoulder wing
# with the split-airbrake pods at its tips and five pylons under each side, the two engines in
# nacelles along the fuselage's sides under the wing roots, the fin and stabilizer on the tail
# boom above the nozzles.
SU25 = Era(7.20)
SU25_GROUND = -1.71
SU25_BODY = [(0.0, -0.20, -0.36, 0.03), (0.50, 0.05, -0.55, 0.25), (1.20, 0.25, -0.68, 0.38), (1.90, 0.36, -0.72, 0.45),
             (3.00, 0.60, -0.74, 0.47), (4.00, 0.86, -0.74, 0.47), (6.00, 0.98, -0.74, 0.47), (10.00, 0.98, -0.70, 0.45),
             (11.00, 1.00, -0.40, 0.42), (12.50, 1.05, 0.30, 0.30), (13.60, 1.02, 0.45, 0.20), (14.20, 0.90, 0.60, 0.08)]
SU25_CANOPY = [(1.85, 0.32, 0.36, 0.38), (2.40, 0.42, 0.42, 0.82), (3.00, 0.55, 0.43, 1.03), (3.50, 0.66, 0.42, 1.06),
               (3.95, 0.80, 0.34, 0.96)]
SU25_NACELLE = [(4.50, 0.55, -0.80, 0.37), (5.50, 0.60, -0.82, 0.38), (9.00, 0.55, -0.80, 0.38), (10.40, 0.40, -0.55, 0.32),
                (11.10, 0.25, -0.35, 0.24)]
SU25_NACELLE_X = 0.905
# The wing: (x, s of the leading edge, chord, z) at the root inside the fuselage and at the pods.
SU25_WING = ((0.45, 5.65, 3.35, 0.80), (6.70, 7.87, 1.05, 0.70))
SU25_PYLONS = (1.75, 2.65, 3.55, 4.45, 5.35)


def su25():
    e, p = SU25, GREY
    g = e.body(SU25_BODY, p, n=10, power=2.6)
    # The laser rangefinder's window in the nose, the probes.
    g.add(e.body([(-0.01, -0.21, -0.35, 0.025), (0.06, -0.15, -0.40, 0.08)], BLACK, n=6))
    for s in (-1, 1):
        g.add(e.cone((s * 0.18, 0.40, -0.12), (s * 0.18, -1.10, -0.12), 0.03, 0.02, DARK, n=4))
    g.add(e.canopy(SU25_CANOPY))
    root, tip = SU25_WING
    g.add(e.wing(root, tip, p, t=0.12, t_tip=0.09))
    fl = Geo()
    for s in (-1, 1):
        x = s * SU25_NACELLE_X
        g.add(e.body(SU25_NACELLE, p, n=10, power=2.4, x=x))
        g.add(e.mouth(4.495, -0.12, 0.25, 0.53, x=x))
        g.add(nozzle(x, SU25.nose - 11.00, -0.05, 0.22, 0.30))
        fl.add(flame(x, SU25.nose - 11.30, -0.05, 0.20, 2.0))
        # The wingtip pods with the split airbrakes at their tails.
        g.add(e.body([(7.33, 0.72, 0.68, 0.02), (7.60, 0.86, 0.54, 0.17), (8.10, 0.94, 0.46, 0.24), (9.20, 0.92, 0.48, 0.22),
                      (9.45, 0.82, 0.58, 0.10)], p, n=8, x=s * 6.93))
        # The pylons.
        for px in SU25_PYLONS:
            t = (px - root[0]) / (tip[0] - root[0])
            le = root[1] + t * (tip[1] - root[1])
            z = root[3] + t * (tip[3] - root[3]) - 0.08
            g.add(block(s * px - 0.05, s * px + 0.05, SU25.nose - le - 1.70, SU25.nose - le - 0.30, z - 0.28, z, DARK))
    # The stabilizer with its dihedral, the fin, the tail boom's fairing.
    g.add(e.wing((0.25, 11.27, 1.78, 1.10), (2.30, 12.18, 0.77, 1.28), p, t=0.06, t_tip=0.05))
    g.add(e.fin((10.20, 2.63, 0.95), (11.50, 1.00, 3.57), p, t=0.08, t_tip=0.06))
    gear = tricycle(SU25_GROUND, (SU25.nose - 3.85, -0.70, 0.28, False),
                    (SU25.nose - 7.25, 1.00, -0.75, 1.25, 0.41), p)
    tl = (-6.93, SU25.nose - 8.4, 0.70)
    return Craft(g, tl, (6.93, tl[1], tl[2]), [(0, SU25.nose - 14.15, 0.75)], fl, gear=gear)


# The A-6 Intruder from its three-view (16.4 m long on the drawing, 16.2 m span, all views 100 px
# per metre): points as (x, s m aft of the nose, z), z 0 the nose tip's height (1.95 m above the
# ground). The round radome, the deep forward fuselage with the engines in its cheeks under the
# mid wing (intakes at s 2.33, exhausts at s 8.7), the wide side-by-side canopy flowing into the spine,
# the slim tail boom.
A6_NOSE = 8.20
A6_GREY = Ramp(230, 236)
A6_GROUND = -1.95
# The fuselage's sections: (s, top, bottom, half width and height of the widest point of the round
# section, half width over the nacelles or 0 where there are none). The top is the canopy's line
# from s 1.92 to 4.05 and the spine's behind it: one skin, the glass a part of it.
A6_BODY = [
    (0.13, 0.28, -0.29, 0.30, 0.00, 0), (0.38, 0.50, -0.47, 0.52, 0.00, 0), (0.63, 0.66, -0.59, 0.66, 0.02, 0),
    (1.13, 0.88, -0.73, 0.83, 0.05, 0), (1.63, 1.03, -0.80, 0.92, 0.08, 0), (1.92, 1.09, -0.83, 0.95, 0.10, 0),
    (2.13, 1.271, -0.85, 0.96, 0.10, 0), (2.33, 1.443, -0.86, 0.97, 0.10, 0), (2.34, 1.451, -0.87, 0.97, 0.10, 1.27),
    (2.42, 1.52, -0.88, 0.98, 0.12, 1.276), (2.75, 1.63, -0.92, 1.01, 0.22, 1.30), (3.13, 1.73, -0.96, 1.04, 0.30, 1.33), (3.63, 1.79, -0.99, 1.05, 0.30, 1.37),
    (4.05, 1.81, -1.01, 1.06, 0.30, 1.40), (4.63, 1.77, -1.00, 1.05, 0.30, 1.43), (5.13, 1.67, -1.00, 1.05, 0.30, 1.45),
    (5.88, 1.54, -0.98, 1.03, 0.30, 1.48), (6.38, 1.40, -0.95, 1.02, 0.30, 1.49), (6.88, 1.27, -0.91, 1.00, 0.30, 1.50),
    (7.40, 1.22, -0.84, 0.98, 0.30, 1.48), (7.90, 1.20, -0.76, 0.96, 0.30, 1.45), (8.50, 1.17, -0.63, 0.91, 0.30, 1.36),
    (8.75, 1.165, -0.585, 0.89, 0.30, 1.28), (8.92, 1.16, -0.56, 0.87, 0.30, 1.22), (9.06, 1.16, -0.555, 0.855, 0.305, 1.16),
    (9.20, 1.16, -0.55, 0.84, 0.31, 1.10), (9.33, 1.157, -0.54, 0.83, 0.312, 1.04), (9.66, 1.15, -0.52, 0.80, 0.32, 0), (11.20, 1.07, -0.36, 0.68, 0.36, 0),
    (12.40, 1.10, -0.23, 0.55, 0.44, 0), (12.94, 1.08, -0.16, 0.48, 0.46, 0), (14.00, 1.02, 0.00, 0.38, 0.51, 0),
    (15.40, 0.92, 0.22, 0.23, 0.57, 0), (16.38, 0.80, 0.62, 0.06, 0.71, 0)]
# The nacelles run back into the round boom between these stations: full to the tailpipes, the
# boom narrowing behind them.
A6_FADE = (8.60, 9.45)
# The round section's points: degrees up from the widest point.
A6_ANGLES = (90, 70, 50, 32, 14, 0, -18, -38, -58, -76, -90)
# The glass: the canopy's panes (tools/models/a6_canopy.json: the two eye-shaped front panes, the
# quarter panes round them, the canopy's two halves; their outlines from the reference model
# credited there) cut along the skin's faces and laid on them this far out. The frames between
# them are the skin itself.
A6_PANES = "a6_canopy.json"
A6_PANE_LIFT = 0.012
# The height the panes are laid round: a point of a pane and the skin's point under it are at
# the same s and the same angle about the fuselage's axis at this height.
A6_PANE_AXIS = 0.50
# The sill (s, z): the sections' fourth point lies on it, level beside the windscreen and
# rising aft to the canopy's rear frame; ahead of it and behind it that point is back at
# `A6_ANGLES`' own by `A6_SILL_EASE`.
A6_SILL = [(1.92, 0.80), (2.13, 0.75), (2.42, 0.73), (2.75, 0.75), (3.13, 0.86), (3.63, 1.05), (4.05, 1.18)]
A6_SILL_EASE = 0.30
# The windscreen: a hood leaning back from its foot to its top at these stations, one smooth
# arch from sill to sill (the sections' second and third points on it, degrees up from the sill).
A6_SCREEN = (1.92, 2.42)
A6_SCREEN_ARCH = (62.0, 34.0)
# The intakes' lips stand this far ahead of the nacelles' front (s), drawn in a little.
A6_LIP = (2.20, 0.95)
# The nose's lower flanks are scalloped in ahead of the intakes, from this station to the mouths:
# how far in each of the section's points under the widest one is drawn there.
A6_SCALLOP_S = (1.13, 2.33)
A6_SCALLOP = (0.72, 0.52, 0.40, 0.35)
# The tailpipes, straight aft on the nacelles' axes where they start to narrow (`a6_lobe`): from
# deep inside the nacelle, uncovered as it runs back into the boom, to the exit; the exit's radius.
A6_EXHAUST = (8.30, 9.30, 0.26)
A6_WING_Z = 0.36
# Streamwise sections (x, s of the leading edge, of the trailing edge, z, thickness).
A6_WING = [(0.80, 3.25, 8.52, A6_WING_Z, 0.34), (2.04, 4.85, 8.66, A6_WING_Z, 0.28), (8.00, 7.96, 9.33, 0.38, 0.12),
           (8.14, 8.30, 9.28, 0.38, 0.05)]
A6_TAILPLANE = [(0.30, 12.70, 14.72, 0.57, 0.14), (2.95, 14.44, 15.42, 0.57, 0.06), (3.26, 14.95, 15.35, 0.57, 0.03)]
# The fin's sections (z, s of the leading edge, of the trailing edge, thickness).
A6_FIN = [(1.00, 12.55, 16.20, 0.18), (2.65, 14.06, 15.99, 0.12), (3.10, 14.55, 15.95, 0.08), (3.23, 14.95, 15.93, 0.04)]
# The A-6C's stations 1, 2, 4 and 5 (src/loadout.rs `A6_STATIONS`): the wing pylons; the TRIM pod
# is on the centreline station.
A6_STATIONS = [Station(0.42, chord=2.0), Station(0.42, chord=2.2), Station(0.42, chord=2.2), Station(0.42, chord=2.0)]


def a6_p(x, s, z):
    return Vector((x, A6_NOSE - s, z))


def a6_ring(s, right):
    left = [(-x, z) for x, z in reversed(right[1:-1])]
    return [a6_p(x, s, z) for x, z in right + left]


def a6_arc(top, bottom, hw, zc, a):
    """The round section's point `a` degrees up from its widest point."""
    r = math.radians(a)
    c, sn = math.cos(r), math.sin(r)
    h = top - zc if sn > 0 else zc - bottom
    return hw * abs(c) ** (2 / 2.3), zc + math.copysign(abs(sn) ** (2 / 2.3), sn) * h


def a6_angles(s, top, zc):
    """The section's points at s: `A6_ANGLES`, the fourth on the glass' sill."""
    s0, s1 = A6_SILL[0][0], A6_SILL[-1][0]
    q = min(max(s, s0), s1)
    z = next(za + (zb - za) * (q - sa) / (sb - sa) for (sa, za), (sb, zb) in zip(A6_SILL, A6_SILL[1:]) if q <= sb)
    a = math.degrees(math.asin(min(1.0, max(0.05, (z - zc) / (top - zc))) ** (2.3 / 2)))
    a = min(a, A6_ANGLES[2] - 6.0)
    out = max(s0 - s, s - s1, 0.0) / A6_SILL_EASE
    a += (A6_ANGLES[3] - a) * min(1.0, out)
    return A6_ANGLES[:3] + (a, a * A6_ANGLES[4] / A6_ANGLES[3]) + A6_ANGLES[5:]


def a6_half(s, top, bottom, hw, zc, nac):
    """A section's right half from the top round to the keel: round, and where the nacelles are
    a pear, the nacelle's round lobe under the same arch, running back into the round boom; the
    top the windscreen's hood from its foot to its bow."""
    right = [a6_arc(top, bottom, hw, zc, a) for a in a6_angles(s, top, zc)]
    if A6_SCREEN[0] <= s <= A6_SCREEN[1]:
        xs, zs = right[3]
        for i, a in enumerate(A6_SCREEN_ARCH):
            r = math.radians(a)
            right[1 + i] = (xs * math.cos(r) ** (2 / 2.3), zs + (top - zs) * math.sin(r) ** (2 / 2.3))
    if nac == 0 and A6_SCALLOP_S[0] < s <= A6_SCALLOP_S[1]:
        k = (s - A6_SCALLOP_S[0]) / (A6_SCALLOP_S[1] - A6_SCALLOP_S[0])
        for i, m in enumerate(A6_SCALLOP):
            x, z = right[6 + i]
            right[6 + i] = (x * (1 - (1 - m) * k), z)
    if nac > 0:
        f = -bottom
        cx, cz, rx, rz = nac - 0.50, -0.44 * f, 0.50, 0.50 * f
        lobe = [(cx + rx * math.cos(math.radians(a)), cz + rz * math.sin(math.radians(a)))
                for a in (50, 20, -10, -45, -75)]
        k = min(1.0, max(0.0, (s - A6_FADE[0]) / (A6_FADE[1] - A6_FADE[0])))
        k = k * k * (3 - 2 * k)
        for i, (x, z) in enumerate(lobe):
            rx_, rz_ = right[5 + i]
            right[5 + i] = (x + (rx_ - x) * k, z + (rz_ - z) * k)
    return right


def a6_lobe(s):
    """The nacelle lobe's centre (x, z) and half height at s, as `a6_half` places it."""
    r = next((a, b) for a, b in zip(A6_BODY, A6_BODY[1:]) if a[0] <= s <= b[0])
    t = (s - r[0][0]) / (r[1][0] - r[0][0])
    nac, bottom = (r[0][i] + (r[1][i] - r[0][i]) * t for i in (5, 2))
    return nac - 0.50, -0.44 * -bottom, 0.50 * -bottom


def a6_section(*r):
    return a6_ring(r[0], a6_half(*r))


def a6_intake(sx):
    """An intake: the lip standing ahead of the nacelle's front round its crescent mouth (the
    nacelle's lobe outside, the round fuselage inside), the mouth dark."""
    k = next(i for i, r in enumerate(A6_BODY) if r[5] > 0)
    front = A6_BODY[k]
    s1 = front[0]
    s0, draw = A6_LIP
    lobe = a6_half(*front)[5:10]
    inner = a6_half(*A6_BODY[k - 1])[5:10]
    cx = sum(x for x, _ in lobe + inner) / 10
    cz = sum(z for _, z in lobe + inner) / 10
    lip = [(cx + (x - cx) * draw, cz + (z - cz) * draw) for x, z in lobe]
    at = lambda q, s: a6_p(sx * q[0], s, q[1])
    mid = a6_p(sx * cx, (s0 + s1) / 2, cz)
    g = Geo()
    for k in range(4):
        g.face([at(lip[k], s0), at(lip[k + 1], s0), at(lobe[k + 1], s1), at(lobe[k], s1)], A6_GREY, mid)
        g.face([at(lip[k], s0 + 0.03), at(lip[k + 1], s0 + 0.03), at(inner[k + 1], s0 + 0.03), at(inner[k], s0 + 0.03)],
               BLACK, a6_p(sx * cx, s1 + 1.0, cz))
    for k in (0, 4):
        g.face([at(lip[k], s0), at(inner[k], s0), at(inner[k], s1), at(lobe[k], s1)], A6_GREY, mid)
    return g


def a6_skin(s, u):
    """The skin's point at s, `u` points down the right half of the section from its top."""
    a, b = next((a, b) for a, b in zip(A6_BODY, A6_BODY[1:]) if a[0] <= s <= b[0])
    f = (s - a[0]) / (b[0] - a[0])
    k = min(int(u), len(A6_ANGLES) - 2)
    out = []
    for r in (a, b):
        h = a6_half(*r)
        (x0, z0), (x1, z1) = h[k], h[k + 1]
        out.append((x0 + (x1 - x0) * (u - k), z0 + (z1 - z0) * (u - k)))
    (xa, za), (xb, zb) = out
    return xa + (xb - xa) * f, za + (zb - za) * f


def a6_split_skin(g):
    """Splits the skin's four-sided faces round the cockpit into triangles, so that the panes
    are laid on the very faces drawn (a four-sided face of the skin is not flat). Each is split
    along the diagonal that folds it outwards, so that both sides of the canopy bulge alike."""
    faces = []
    for pts, c in g.faces:
        mid = sum(pts, Vector()) / len(pts)
        if len(pts) == 4 and 1.4 < A6_NOSE - mid.y < 4.4 and mid.z > 0.3:
            axis = Vector((0, mid.y, A6_PANE_AXIS))
            if ((pts[0] + pts[2]) / 2 - axis).length >= ((pts[1] + pts[3]) / 2 - axis).length:
                faces += [([pts[0], pts[1], pts[2]], c), ([pts[0], pts[2], pts[3]], c)]
            else:
                faces += [([pts[0], pts[1], pts[3]], c), ([pts[1], pts[2], pts[3]], c)]
        else:
            faces.append((pts, c))
    g.faces = faces


def a6_round_axis(x, s, z):
    """(s, the angle about the fuselage's axis from straight up, right positive)."""
    return s, math.atan2(x, z - A6_PANE_AXIS)


def a6_clip(poly, a, b):
    """`poly` (2D points) cut to the left of the line from a to b."""
    def side(p):
        return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    out = []
    for p, q in zip(poly, poly[1:] + poly[:1]):
        sp, sq = side(p), side(q)
        if sp >= 0:
            out.append(p)
        if (sp > 0 > sq) or (sp < 0 < sq):
            f = sp / (sp - sq)
            out.append((p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f))
    return out


def a6_panes(skin):
    """The canopy's glass: each of the skin's triangles round the cockpit cut to the panes'
    outlines (both seen round the fuselage's axis), the pieces laid flat on it."""
    import json

    def area2(q):
        return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(q, q[1:] + q[:1]))

    with open(os.path.join(HERE, A6_PANES)) as f:
        panes = [[a6_round_axis(*v) for v in tri] for tri in json.load(f)["glass"]]
    panes = [q if area2(q) > 0 else q[::-1] for q in panes]
    boxes = [(min(p[0] for p in q), max(p[0] for p in q), min(p[1] for p in q), max(p[1] for p in q)) for q in panes]
    lo, hi = min(b[0] for b in boxes), max(b[1] for b in boxes)
    g = Geo()
    for pts, _ in skin.faces:
        if len(pts) != 3 or not all(lo - 0.6 < A6_NOSE - p.y < hi + 0.6 for p in pts):
            continue
        if min(p.z for p in pts) < A6_PANE_AXIS - 0.2:
            continue
        flat = [a6_round_axis(p.x, A6_NOSE - p.y, p.z) for p in pts]
        det = area2(flat)
        if abs(det) < 1e-9:
            continue
        n = mklib.normal(pts)
        mid = sum(pts, Vector()) / 3
        if n.dot(mid - Vector((0, mid.y, A6_PANE_AXIS))) < 0:
            n = -n
        box = (min(p[0] for p in flat), max(p[0] for p in flat), min(p[1] for p in flat), max(p[1] for p in flat))
        edges = list(zip(flat, flat[1:] + flat[:1])) if det > 0 else list(zip(flat[::-1], flat[::-1][1:] + flat[::-1][:1]))
        (s0, w0), (s1, w1), (s2, w2) = flat
        for pane, b in zip(panes, boxes):
            if b[0] > box[1] or b[1] < box[0] or b[2] > box[3] or b[3] < box[2]:
                continue
            piece = pane
            for a, c in edges:
                piece = a6_clip(piece, a, c)
                if len(piece) < 3:
                    break
            if len(piece) < 3 or abs(area2(piece)) < 2e-4:
                continue
            out = []
            for s, w in piece:
                # The piece's corner in the triangle's own plane.
                l1 = ((s - s0) * (w2 - w0) - (s2 - s0) * (w - w0)) / det
                l2 = ((s1 - s0) * (w - w0) - (s - s0) * (w1 - w0)) / det
                out.append(pts[0] + (pts[1] - pts[0]) * l1 + (pts[2] - pts[0]) * l2 + n * A6_PANE_LIFT)
            g.face(out, CANOPY, Vector((0, mid.y, A6_PANE_AXIS)))
    return g


def a6_panel(sections, paint):
    """A wing from streamwise sections (x, s of the leading edge, of the trailing edge, z,
    thickness): a round-nosed section, thickest at 40% of the chord."""
    rings = []
    for x, le, te, z, t in sections:
        c = te - le
        d = Vector((0, 0, t / 2))
        rings.append([a6_p(x, le, z), a6_p(x, le + 0.12 * c, z) + 0.72 * d, a6_p(x, le + 0.40 * c, z) + d,
                      a6_p(x, te, z), a6_p(x, le + 0.40 * c, z) - d, a6_p(x, le + 0.12 * c, z) - 0.72 * d])
    return tube(rings, paint)


def a6_trim_pod():
    """The A-6C's TRIM pod on the centreline: the long fairing, the sensor turret under its
    front with its dark window."""
    y = lambda s: A6_NOSE - s
    g = loft([(y(4.30), -1.05, 0.05, 0.05), (y(4.70), -1.22, 0.34, 0.26), (y(5.60), -1.27, 0.40, 0.30),
              (y(7.20), -1.22, 0.38, 0.28), (y(8.10), -1.05, 0.10, 0.10)], A6_GREY, n=10)
    g.add(frustum(tuple(a6_p(0, 5.05, -1.42)), tuple(a6_p(0, 5.05, -1.66)), 0.24, 0.20, DARK, n=10, caps=False))
    g.add(frustum(tuple(a6_p(0, 5.05, -1.66)), tuple(a6_p(0, 5.05, -1.74)), 0.20, 0.10, DARK, n=10))
    g.face2([a6_p(-0.10, 4.83, -1.50), a6_p(0.10, 4.83, -1.50), a6_p(0.10, 4.85, -1.66), a6_p(-0.10, 4.85, -1.66)],
            BLACK)
    return g


def a6():
    """The A-6 Intruder; the flown one (slot 28) carries the A-6C's TRIM pod."""
    p = A6_GREY
    rings = [a6_ring(0.0, [(0.0, 0.0)] * len(A6_ANGLES))] + [a6_section(*r) for r in A6_BODY]
    g = Geo().add(tube(rings, p, wound=True))
    a6_split_skin(g)
    g.add(a6_panes(g))
    for sx in (-1, 1):
        # The intakes' mouths just ahead of the nacelles' front faces, the exhausts at their ends.
        g.add(a6_intake(sx))
        s0, s1, er = A6_EXHAUST
        x1, z1, _ = a6_lobe(A6_FADE[0] + 0.2)
        g.add(frustum(tuple(a6_p(sx * x1, s0, z1)), tuple(a6_p(sx * x1, s1, z1)), er + 0.02, er, DARK, n=12,
                      caps=False))
        g.face([a6_p(sx * x1 + (er - 0.03) * math.cos(a), s1 - 0.06, z1 + (er - 0.03) * math.sin(a))
                for a in (2 * math.pi * k / 12 for k in range(12))], BLACK, a6_p(sx * x1, s0, z1))
    # The refuelling probe ahead of the windscreen.
    g.add(frustum(tuple(a6_p(0, 1.75, 1.02)), tuple(a6_p(0, 1.05, 1.72)), 0.05, 0.045, p, n=6))
    g.add(frustum(tuple(a6_p(0, 1.08, 1.72)), tuple(a6_p(0, 0.55, 1.72)), 0.045, 0.04, p, n=6))
    g.add(frustum(tuple(a6_p(0, 0.55, 1.72)), tuple(a6_p(0, 0.42, 1.72)), 0.055, 0.03, DARK, n=6))
    # The wings, the tailplanes, the fin with its antenna fairing and the bar ahead of it.
    g.add(mirror(a6_panel(A6_WING, p)))
    g.add(mirror(a6_panel(A6_TAILPLANE, p)))
    fin = []
    for z, le, te, t in A6_FIN:
        mid = le + 0.35 * (te - le)
        fin.append([a6_p(0, le, z), a6_p(t / 2, mid, z), a6_p(0, te, z), a6_p(-t / 2, mid, z)])
    g.add(tube(fin, p))
    y = lambda s: A6_NOSE - s
    g.add(loft([(y(15.00), 2.45, 0.02, 0.02), (y(15.30), 2.45, 0.11, 0.13), (y(16.10), 2.45, 0.11, 0.13),
                (y(16.35), 2.45, 0.05, 0.06)], p, n=8))
    g.add(frustum(tuple(a6_p(0, 14.00, 2.64)), tuple(a6_p(0, 12.75, 2.64)), 0.025, 0.02, DARK, n=4))
    tip = lambda sx: (sx * 8.14, A6_NOSE - 8.60, 0.38)
    return Craft(g, tip(-1), tip(1), [(0, A6_NOSE - 16.40, 0.71)], gear=a6_gear(),
                 stations=("A6_STATIONS", A6_STATIONS, A6_GREY), groups=[([(STORES_SLOT, 1)], a6_trim_pod())])


def a6_gear():
    """The gear down: the nose leg with its twin wheels and catapult tow bar, the main legs from
    the nacelles out to the wheels, their doors."""
    g = Geo()
    r = 0.235
    axle = a6_p(0, 2.15, A6_GROUND + r)
    for x in (-0.13, 0.13):
        g.add(mklib.wheel((x, axle.y, axle.z), r, 0.14, BLACK, n=8))
    g.add(frustum(tuple(a6_p(0, 2.30, -0.80)), tuple(axle + Vector((0, 0, 0.06))), 0.07, 0.06, GREY_L, n=5))
    g.add(frustum(tuple(a6_p(0, 2.90, -0.88)), tuple(a6_p(0, 2.25, -1.30)), 0.035, 0.035, GREY_L, n=4))
    g.add(frustum(tuple(axle + Vector((0, 0.05, 0.08))), tuple(a6_p(0, 1.55, -1.80)), 0.025, 0.025, GREY_L, n=4))
    for sx in (-1, 1):
        g.face2([a6_p(sx * 0.22, 1.70, -0.80), a6_p(sx * 0.22, 2.70, -0.90), a6_p(sx * 0.25, 2.70, -1.25),
                 a6_p(sx * 0.25, 1.70, -1.15)], A6_GREY)
    r = 0.40
    for sx in (-1, 1):
        axle = a6_p(sx * 1.68, 7.22, A6_GROUND + r)
        g.add(mklib.wheel(tuple(axle), r, 0.26, BLACK, n=10))
        g.add(frustum(tuple(a6_p(sx * 1.38, 7.05, -0.55)), tuple(axle + Vector((-sx * 0.16, 0, 0.10))), 0.09, 0.08,
                      GREY_L, n=5))
        g.add(frustum(tuple(a6_p(sx * 1.25, 6.30, -0.75)), tuple(axle + Vector((-sx * 0.16, 0, 0.35))), 0.04, 0.04,
                      GREY_L, n=4))
        g.face2([a6_p(sx * 1.52, 6.60, -0.70), a6_p(sx * 1.52, 7.80, -0.62), a6_p(sx * 1.60, 7.80, -1.20),
                 a6_p(sx * 1.60, 6.60, -1.25)], A6_GREY)
    return g


# The F-111F Aardvark from its three-view (22.40 m long from the radome's tip to the fin tip's
# fairing, 19.20 m span at 16 degrees of sweep, 9.74 m at 72.5, 5.22 m high; all three views
# ~172.9 px/m): points as (x, s m aft of the radome's tip, z), z 0 the radome tip's height (1.53 m
# above the ground). The long nose and the wide side-by-side cockpit (the crew module), the gloves
# running back from its sides over the quarter-round intakes, the broad flat body round the two
# TF30s with the spine on top, the shoulder wings pivoting in the gloves, the tall fin and the
# all-moving tailplanes on the body's sides. The AI's (state slot 28 at 0) is the EF-111A Raven,
# with the receivers' pod on the fin and the jammers' canoe under the bay; the flown one (1)
# carries the Pave Tack pod in its bay's cradle.
F111_NOSE = 11.00
F111_GREY = Ramp(232, 238)
F111_GROUND = -1.53
# Fuselage rings, right half from the top round to the keel: (s, nine (x, z) points); "round"
# rings ahead of the cockpit (top, bottom, half width, centre). Under the canopy and the spine
# the top is the deck at the sills' height. From the intakes' lips (s 10.90) the body is as wide
# as the nacelles, their undersides round; aft of the wings' roots its deck steps down under the
# swept wings' trailing edges.
F111_BODY = [
    (0.00, [(0.0, 0.0)] * 9),
    (0.34, "round", 0.13, -0.145, 0.15, 0.00),
    (0.80, "round", 0.29, -0.25, 0.27, 0.02),
    (1.50, "round", 0.45, -0.345, 0.40, 0.05),
    (2.20, "round", 0.59, -0.40, 0.52, 0.09),
    (2.83, "round", 0.70, -0.42, 0.61, 0.12),
    (3.81, "round", 0.885, -0.41, 0.71, 0.18),
    (4.70, [(0.0, 1.06), (0.30, 1.03), (0.62, 0.86), (0.74, 0.55), (0.77, 0.20), (0.76, -0.12), (0.66, -0.34),
            (0.38, -0.40), (0.0, -0.405)]),
    (5.20, [(0.0, 0.96), (0.50, 0.96), (0.74, 0.90), (0.79, 0.55), (0.80, 0.20), (0.79, -0.12), (0.69, -0.34),
            (0.40, -0.40), (0.0, -0.405)]),
    (5.95, [(0.0, 1.02), (0.55, 1.02), (0.79, 0.97), (0.82, 0.55), (0.83, 0.20), (0.82, -0.12), (0.72, -0.34),
            (0.40, -0.40), (0.0, -0.405)]),
    (7.00, [(0.0, 1.10), (0.55, 1.10), (0.80, 1.05), (0.83, 0.55), (0.84, 0.20), (0.83, -0.12), (0.73, -0.34),
            (0.40, -0.40), (0.0, -0.405)]),
    (10.80, [(0.0, 1.12), (0.55, 1.12), (0.82, 1.07), (0.85, 0.55), (0.86, 0.20), (0.85, -0.12), (0.75, -0.34),
             (0.40, -0.40), (0.0, -0.405)]),
    (10.90, [(0.0, 1.14), (1.20, 1.16), (1.84, 1.10), (1.80, 0.70), (1.62, 0.33), (1.30, 0.08), (0.90, -0.04),
             (0.74, -0.34), (0.0, -0.405)]),
    (12.50, [(0.0, 1.16), (1.20, 1.18), (1.95, 1.14), (1.92, 0.65), (1.78, 0.22), (1.48, -0.10), (1.00, -0.28),
             (0.60, -0.38), (0.0, -0.405)]),
    (14.80, [(0.0, 1.16), (1.20, 1.18), (1.80, 1.14), (1.80, 0.60), (1.74, 0.15), (1.50, -0.18), (1.05, -0.33),
             (0.50, -0.38), (0.0, -0.40)]),
    (15.40, [(0.0, 0.92), (1.10, 0.93), (1.76, 0.90), (1.77, 0.55), (1.72, 0.13), (1.48, -0.19), (1.03, -0.33),
             (0.50, -0.37), (0.0, -0.39)]),
    (16.65, [(0.0, 0.90), (1.10, 0.91), (1.66, 0.88), (1.68, 0.52), (1.64, 0.12), (1.42, -0.20), (1.00, -0.32),
             (0.50, -0.36), (0.0, -0.37)]),
    (19.40, [(0.0, 0.88), (1.00, 0.88), (1.70, 0.85), (1.72, 0.52), (1.68, 0.15), (1.40, -0.20), (0.90, -0.28),
             (0.40, -0.28), (0.0, -0.28)]),
]
# The canopy's glass, (s, sill z, half width at the sill, top): the windscreen from its foot at
# s 4.70 to the bow at s 5.95, the two hatches to their rear frame at s 7.00; the spine behind
# it (s, foot z, half width, top), as wide as the crew module at first, narrowing to the fin.
F111_CANOPY = [(4.70, 1.055, 0.05, 1.07), (4.78, 1.01, 0.30, 1.102), (4.90, 0.95, 0.50, 1.15),
               (5.30, 0.97, 0.70, 1.31), (5.95, 1.02, 0.76, 1.535), (6.50, 1.06, 0.77, 1.68),
               (7.00, 1.10, 0.76, 1.76)]
# How far the glass's section bulges at s (the rest 1): the windscreen's foot lies on the nose as
# a shallow arch across it (0), swelling to the hatches' section (F14_GLASS) at the bow.
F111_BULGE = {4.70: 0.0, 4.78: 0.0, 4.90: 0.0, 5.30: 0.4}
F111_SPINE = [(7.00, 1.10, 0.76, 1.76), (7.90, 1.10, 0.74, 1.80), (9.50, 1.10, 0.66, 1.70),
              (11.20, 1.12, 0.58, 1.585), (13.30, 1.12, 0.52, 1.39), (15.20, 0.92, 0.46, 1.33),
              (16.50, 0.88, 0.42, 1.30), (19.40, 0.86, 0.30, 1.12), (21.50, 0.80, 0.10, 0.98)]
# The gloves: streamwise sections (x, s of the leading edge, s of the trailing edge, z,
# thickness), their leading edges swept 70 degrees from the crew module's sides to the tips at
# the outer wings' roots.
F111_GLOVE = [(0.70, 6.70, 12.60, 1.10, 0.26), (0.855, 7.11, 12.60, 1.10, 0.26), (1.84, 9.85, 12.60, 1.10, 0.24),
              (2.20, 10.85, 12.05, 1.09, 0.20), (2.47, 11.57, 11.64, 1.08, 0.10)]
# The outer wing's pivot (x, s; the wings' plane z), its sweep in the model (fully forward, 16
# degrees) and the sweep slots: right, left (src/aircraft.rs `F111_*`); it turns 56.5 degrees
# back to 72.5.
F111_PIVOT = (1.764, 12.20)
F111_WING_Z = 1.05
F111_WING_SLOTS = (21, 22)
# The right outer wing at 16 degrees: (x, s of the leading edge, s of the trailing edge, z,
# thickness), its root inside the body (it slides further in as it sweeps).
F111_WING = [(1.50, 11.29, 14.66, F111_WING_Z, 0.12), (2.47, 11.57, 14.70, F111_WING_Z, 0.14),
             (9.30, 13.53, 14.975, F111_WING_Z, 0.07), (9.50, 13.75, 14.98, F111_WING_Z, 0.04)]
# The all-moving tailplanes: (x, s of the leading edge, s of the trailing edge, z, thickness).
F111_TAILPLANE = [(1.55, 16.55, 21.34, 0.62, 0.14), (3.51, 19.63, 21.86, 0.60, 0.07),
                  (4.40, 21.03, 21.21, 0.59, 0.04), (4.48, 21.15, 21.17, 0.59, 0.03)]
# The fin: its root in the spine (s of the leading edge, of the trailing edge, z), its tip.
F111_FIN = ((15.97, 21.59, 0.95), (20.13, 22.27, 3.70))
# The engines' axes (x, z); the nozzles (s of the base, of the exit, radius at each).
F111_ENGINE = (0.815, 0.20)
F111_NOZZLE = (19.25, 20.95, 0.53, 0.45)
# The F-111F's stations (src/loadout.rs `F111_STATIONS`): the four pivoting pylons under the
# outer wings, the Sidewinder rails on the outer pylons' outboard sides.
F111_STATIONS = [Station(0.0, side=1, out=0.30, outboard=True), Station(0.55, chord=1.9, w=0.08, part=1),
                 Station(0.55, chord=1.9, w=0.08, part=1), Station(0.55, chord=1.9, w=0.08, part=0),
                 Station(0.55, chord=1.9, w=0.08, part=0), Station(0.0, side=4, out=0.30, outboard=True)]


def f111_p(x, s, z):
    return Vector((x, F111_NOSE - s, z))


def f111_ring(s, *spec):
    if spec[0] == "round":
        top, bottom, hw, zc = spec[1:]
        right = []
        for a in (90, 66, 42, 14, 0, -24, -48, -70, -90):
            r = math.radians(a)
            c, sn = math.cos(r), math.sin(r)
            h = top - zc if sn > 0 else zc - bottom
            right.append((hw * abs(c) ** (2 / 2.3), zc + math.copysign(abs(sn) ** (2 / 2.3), sn) * h))
    else:
        right = spec[0]
    left = [(-x, z) for x, z in reversed(right[1:-1])]
    return [f111_p(x, s, z) for x, z in right + left]


def f111_glass(s, sill, hw, top, bulge=None):
    k = F111_BULGE.get(s, 1.0) if bulge is None else bulge
    right = [(hw * (math.sqrt(1.0 - t) * (1.0 - k) + w * k), sill + (top - sill) * t) for t, w in F14_GLASS]
    left = [(-x, z) for x, z in reversed(right[:-1])]
    return [f111_p(x, s, z) for x, z in right + left]


def f111_panel(sections, paint):
    """A wing from streamwise sections (x, s of the leading edge, s of the trailing edge, z,
    thickness), its ridge at 35% of the chord."""
    rings = []
    for x, le, te, z, t in sections:
        mid = le + 0.35 * (te - le)
        d = Vector((0, 0, t / 2))
        rings.append([f111_p(x, le, z), f111_p(x, mid, z) + d, f111_p(x, te, z), f111_p(x, mid, z) - d])
    return tube(rings, paint)


def f111_intake(sx, paint):
    """A quarter-round intake under the glove (`sx` -1 left, 1 right): the black mouth in the
    body's step, the cowl's lip standing ahead of it, the quarter cone of the spike in the corner
    between the fuselage's side and the glove."""
    g = Geo()
    cx, cz, r = 0.93, 1.00, 0.84
    arc = [(cx + r * math.cos(math.radians(a)), cz + r * math.sin(math.radians(a))) for a in (0, -22.5, -45, -67.5, -90)]
    back = f111_p(sx * 1.3, 14.0, 0.4)
    g.face([f111_p(sx * cx, 10.88, cz)] + [f111_p(sx * x, 10.88, z) for x, z in arc], BLACK, back)
    # The cowl's lip, raked back from the glove to its lower edge.
    out = [(cx + (r + 0.07) * math.cos(math.radians(a)), cz + (r + 0.07) * math.sin(math.radians(a)))
           for a in (0, -22.5, -45, -67.5, -90)]
    for k, ((xa, za), (xb, zb)) in enumerate(zip(out, out[1:])):
        sa, sb = 10.45 + 0.08 * k, 10.45 + 0.08 * (k + 1)
        g.face2([f111_p(sx * xa, sa, za), f111_p(sx * xb, sb, zb), f111_p(sx * xb, 10.92, zb),
                 f111_p(sx * xa, 10.92, za)], paint)
    # The spike.
    tip = f111_p(sx * (cx + 0.06), 9.95, cz - 0.06)
    base = [f111_p(sx * (cx + 0.42 * math.cos(math.radians(a))), 10.90, cz + 0.42 * math.sin(math.radians(a)))
            for a in (0, -30, -60, -90)]
    for a, b in zip(base, base[1:]):
        g.face([tip, a, b], paint, f111_p(sx * cx, 10.6, cz))
    return g


def f111_nozzle(sx):
    s0, s1, r0, r1 = F111_NOZZLE
    x, z = F111_ENGINE
    g = frustum(tuple(f111_p(sx * x, s0, z)), tuple(f111_p(sx * x, s1, z)), r0, r1, DARK, n=14, caps=False)
    g.face([f111_p(sx * x + (r1 - 0.04) * math.cos(a), s1 - 0.12, z + (r1 - 0.04) * math.sin(a))
            for a in (2 * math.pi * k / 14 for k in range(14))], FLAME, f111_p(sx * x, s0, z))
    return g


def f111_wing():
    """The right outer wing at 16 degrees of sweep, about its pivot (the left one mirrored)."""
    px, ps = F111_PIVOT
    g = f111_panel(F111_WING, F111_GREY)
    return g.transformed(lambda p: p - f111_p(px, ps, F111_WING_Z))


def f111_pave_tack():
    """The Pave Tack pod (AN/AVQ-26) lowered out of the weapons bay on its cradle: the long
    body, the turret's dark head at its rear."""
    z = -0.66
    g = loft([(F111_NOSE - 8.55, z, 0.10, 0.10), (F111_NOSE - 8.85, z, 0.24, 0.24),
              (F111_NOSE - 11.70, z, 0.25, 0.25)], GREY_L, n=10)
    g.add(loft([(F111_NOSE - 11.70, z, 0.25, 0.25), (F111_NOSE - 12.15, z - 0.02, 0.26, 0.27),
                (F111_NOSE - 12.45, z - 0.02, 0.17, 0.18)], DARK, n=10))
    # The window in the head, the cradle up into the bay.
    g.face2([f111_p(-0.10, 12.20, z - 0.24), f111_p(0.10, 12.20, z - 0.24), f111_p(0.09, 12.42, z - 0.14),
             f111_p(-0.09, 12.42, z - 0.14)], BLACK)
    g.add(block(-0.20, 0.20, F111_NOSE - 11.40, F111_NOSE - 9.10, z + 0.15, -0.38, GREY_L))
    return g


def f111_raven(paint):
    """The EF-111A's fairings: the receivers' pod on the fin's tip, the jammers' canoe under the
    weapons bay."""
    g = loft([(F111_NOSE - 19.30, 3.92, 0.06, 0.06), (F111_NOSE - 19.80, 3.94, 0.27, 0.26),
              (F111_NOSE - 21.60, 3.94, 0.32, 0.30), (F111_NOSE - 22.60, 3.92, 0.22, 0.20),
              (F111_NOSE - 22.95, 3.90, 0.05, 0.05)], paint, n=10)
    g.add(loft([(F111_NOSE - 7.40, -0.42, 0.10, 0.04), (F111_NOSE - 8.20, -0.52, 0.34, 0.22),
                (F111_NOSE - 11.60, -0.54, 0.36, 0.24), (F111_NOSE - 12.40, -0.44, 0.12, 0.05)], paint, n=10))
    return g


def f111():
    p = F111_GREY
    rings = [f111_ring(s, *spec) if spec[0] == "round" else f111_ring(s, spec[0]) for s, *spec in F111_BODY]
    g = Geo().add(tube(rings, p, paints=[RADOME] * 5 + [p] * (len(rings) - 6), wound=True))
    # The pitot probe on the radome's tip.
    g.add(frustum(tuple(f111_p(0, 0.03, 0.0)), tuple(f111_p(0, -0.72, 0.0)), 0.03, 0.01, GREY_L, n=5))
    # The canopy: the windscreen's two panes either side of the centre post, the bow, the two
    # hatches hinged on the beam between them, the rear frame; the spine behind.
    g.add(tube([f111_glass(*r) for r in F111_CANOPY], CANOPY, cap1=False))
    up = Vector((0, 0, 0.012))
    for s, w in ((5.95, 0.09), (7.00, 0.10)):
        _, sill, hw, top = next(r for r in F111_CANOPY if r[0] == s)
        hoop = [q + up for q in f111_glass(s - w / 2, sill, hw + 0.01, top + 0.005, 1.0)]
        g.add(tube([hoop, [q - Vector((0, w, 0)) for q in hoop]], DARK, cap0=False, cap1=False))
    for (s0, _, _, t0), (s1, _, _, t1) in zip(F111_CANOPY, F111_CANOPY[1:]):
        hw = 0.035 if s1 <= 5.95 else 0.075
        g.face([f111_p(-hw, s0, t0) + up, f111_p(hw, s0, t0) + up, f111_p(hw, s1, t1) + up, f111_p(-hw, s1, t1) + up],
               DARK, f111_p(0, s0, 0.0))
    g.add(tube([f111_glass(*r) for r in F111_SPINE], p, cap0=False))
    sills = F111_CANOPY + F111_SPINE[1:4]
    for sx in (-1, 1):
        edge = [(f111_p(sx * hw, s, sill), f111_p(sx * hw, s, sill - 0.10)) for s, sill, hw, _ in sills]
        for (a, b), (c, d) in zip(edge, edge[1:]):
            g.face([a, c, d, b], p, Vector((0, 0.5 * (a.y + c.y), a.z)))
    g.add(mirror(f111_panel(F111_GLOVE, p)))
    for sx in (-1, 1):
        g.add(f111_intake(sx, p))
        g.add(f111_nozzle(sx))
        # The tailplanes' fairings outboard of the nozzles.
        g.add(tube([[f111_p(sx * 1.39, s, zb), f111_p(sx * 1.72, s, zb), f111_p(sx * 1.72, s, zt),
                     f111_p(sx * 1.39, s, zt)] for s, zb, zt in ((19.30, 0.30, 0.86), (21.10, 0.42, 0.80),
                                                                 (21.55, 0.52, 0.72))], p))
        # The ventral strakes under the nacelles.
        g.add(wing(tuple(f111_p(sx * 1.05, 15.40, -0.28)), 4.15, tuple(f111_p(sx * 1.22, 15.62, -0.70)), 0.90, p,
                   t=0.03, vertical=True, mirror=False))
    # The fairing between the nozzles, under the rudder's foot.
    g.add(tube([f111_ring(s, "round", top, bottom, hw, (top + bottom) / 2) for s, top, bottom, hw in
                ((19.30, 0.86, -0.20, 0.28), (20.60, 0.84, 0.05, 0.24), (21.50, 0.80, 0.40, 0.10))], p))
    g.add(mirror(f111_panel(F111_TAILPLANE, p)))
    (rl, rt, rz), (tl, tt, tz) = F111_FIN
    g.add(wing(tuple(f111_p(0, rl, rz)), rt - rl, tuple(f111_p(0, tl, tz)), tt - tl, p, t=0.045, vertical=True,
               mirror=False))
    # The fin tip's fairing.
    g.add(loft([(F111_NOSE - 19.95, tz + 0.04, 0.03, 0.03), (F111_NOSE - 20.40, tz + 0.06, 0.09, 0.11),
                (F111_NOSE - 22.10, tz + 0.06, 0.09, 0.11), (F111_NOSE - 22.37, tz + 0.05, 0.05, 0.07)], p, n=8))
    fl = Geo()
    ex, ez = F111_ENGINE
    for sx in (-1, 1):
        fl.add(flame(sx * ex, F111_NOSE - F111_NOZZLE[1] - 0.10, ez, 0.42, 3.6))
    right = f111_wing()
    px, ps = F111_PIVOT
    parts = [(right, tuple(f111_p(px, ps, F111_WING_Z)), F111_WING_SLOTS[0]),
             (right.mirrored(), tuple(f111_p(-px, ps, F111_WING_Z)), F111_WING_SLOTS[1])]
    # The navigation lights on the gloves' tips (the outer wings move), the white one on the fin.
    tip = lambda sx: tuple(f111_p(sx * 2.45, 11.62, 1.08))
    return Craft(g, tip(-1), tip(1), [tuple(f111_p(0, 22.30, tz + 0.06))], fl, gear=f111_gear(), parts=parts,
                 stations=("F111_STATIONS", F111_STATIONS, p),
                 groups=[([(STORES_SLOT, 1)], f111_pave_tack()), ([(STORES_SLOT, 0)], f111_raven(p))])


def f111_gear():
    """The gear down: the twin nose wheels under the crew module, the two big main wheels on
    their common trunnion under the body, close together."""
    g = tricycle(F111_GROUND, (F111_NOSE - 6.78 - 0.25, -0.40, 0.26, True),
                 (F111_NOSE - 14.05, 0.80, -0.33, 1.48, 0.567), F111_GREY)
    return g


# The A-10A from its three-view (16.26 m long, 17.53 m span): stations along y, heights above
# the fuselage datum (z 0, the nose's middle). Fuselage rings as the F-16's (`f16_section`): the
# blunt nose round the cannon, the deep cockpit section with the hump behind the canopy, the
# fuselage tapering in straight lines from the canopy to the tail cone under the fins.
A10_BODY = [
    (8.15, -0.06, -0.06, 0.00, -0.06, 0.00, 2.0, 2.0),
    (8.02, 0.16, -0.06, 0.22, -0.30, 0.22, 2.0, 2.0),
    (7.70, 0.34, -0.06, 0.34, -0.40, 0.34, 2.0, 2.0),
    (7.20, 0.53, -0.05, 0.46, -0.47, 0.46, 2.0, 2.2),
    (6.62, 0.71, -0.03, 0.57, -0.50, 0.56, 2.2, 2.4),
    (5.90, 0.86, 0.0, 0.65, -0.52, 0.64, 2.6, 2.6),
    (5.00, 0.96, 0.0, 0.69, -0.54, 0.68, 2.8, 2.8),
    (4.00, 1.00, 0.0, 0.70, -0.55, 0.69, 2.8, 2.8),
    (3.00, 1.22, 0.0, 0.70, -0.57, 0.69, 2.4, 2.8),
    (0.30, 0.97, 0.0, 0.70, -0.72, 0.69, 2.6, 3.0),
    (-1.40, 0.82, 0.0, 0.66, -0.78, 0.65, 2.6, 3.0),
    (-3.80, 0.61, 0.0, 0.52, -0.42, 0.51, 2.6, 2.8),
    (-5.60, 0.44, 0.0, 0.42, -0.15, 0.41, 2.6, 2.6),
    (-7.50, 0.26, 0.0, 0.32, -0.08, 0.31, 2.4, 2.4),
    (-8.10, 0.12, 0.04, 0.08, -0.02, 0.07, 2.0, 2.0),
]
# The flat-paneled windscreen (a centre panel and two side panels, leaning back from the nose):
# (y, sill z, half width at the sill, half width and z of the top edge).
A10_WINDSCREEN = [(6.66, 0.70, 0.30, 0.18, 0.73), (5.55, 0.90, 0.40, 0.18, 1.46)]
# The frame bow behind it, a band round the glass seen only from outside: front and rear y,
# sill z, half width, top.
A10_BOW = (5.62, 5.48, 0.90, 0.42, 1.54)
# The bubble canopy over the hump: (y, sill z, half width, top).
A10_CANOPY = [(5.50, 0.90, 0.40, 1.50), (4.80, 0.95, 0.40, 1.58), (4.00, 0.98, 0.39, 1.52), (3.50, 1.00, 0.37, 1.40),
              (3.05, 1.02, 0.30, 1.22)]
# The wing (low, through under the fuselage): its plane, the main gear pods' x where the outer
# panels' dihedral starts, the engines' centres on their pylons (x, z), their radius.
A10_WING_Z = -0.42
A10_POD_X = 2.57
A10_ENGINE = (1.44, 0.80)
A10_ENGINE_R = 0.68
A10_FIN_X = 2.87
A10_GROUND = -2.06
# The GAU-8 on the centreline, low in the nose: its axis' height, the muzzle's y (`muzzle` in
# src/aircraft.rs), the barrel cluster's radius, the front of its fairing. Its colours are none of
# the A-10's paint ramp's, so liveries leave it bare metal.
A10_GUN_Z = -0.42
A10_MUZZLE_Y = 8.36
A10_GUN_R = 0.185
A10_GUN_FAIRING_Y = 8.03
# (34 and 38 beside them are the ground's: assets/palettes/special_colours.ron.)
GUNMETAL = Ramp(35, 37)
BORE = 0


def a10_wing_le(x):
    """The wing's leading edge (y, z) at x out from the centreline: straight, the outer panels
    7 degrees up from the pods."""
    t = (x - 0.70) / (8.76 - 0.70)
    z = A10_WING_Z + max(0.0, x - A10_POD_X) * math.tan(math.radians(7.0))
    return 1.37 + t * (0.69 - 1.37), z


def a10_wing_chord(x):
    t = (x - 0.70) / (8.76 - 0.70)
    return 3.17 + t * (1.99 - 3.17)


def a10_gun(p):
    """The GAU-8's seven barrels in their drum, and the fairing that carries them back into the
    belly, with the open scoop under its end."""
    y, z, r = A10_MUZZLE_Y, A10_GUN_Z, A10_GUN_R
    front = A10_GUN_FAIRING_Y
    n = 14
    plate = y - 0.02
    g = frustum((0, front - 0.10, z), (0, plate, z), r, r, GUNMETAL, n)
    # The barrels' ends standing out of the front plate, the bolt between them.
    for k in range(7):
        a = 2 * math.pi * k / 7 + math.pi / 2
        x, zb = 0.125 * math.cos(a), z + 0.125 * math.sin(a)
        g.add(frustum((x, plate - 0.01, zb), (x, y - 0.002, zb), 0.040, 0.040, 35, 8))
        g.face(ring((x, y, zb), 0.029, 0.029, 8), BORE, (x, 0, zb))
    g.add(frustum((0, plate - 0.01, z), (0, y, z), 0.026, 0.022, 35, 6))
    # The lightening holes round the drum, one in each of its flats, in two rows.
    flat = r * math.cos(math.pi / n) + 0.002
    for k in range(n):
        a = 2 * math.pi * k / n
        out, along = Vector((math.cos(a), 0, math.sin(a))), Vector((-math.sin(a), 0, math.cos(a)))
        for yh in (plate - 0.09, plate - 0.21):
            c = Vector((0, yh, z)) + out * flat
            g.face([c + along * (0.024 * math.cos(b)) + Vector((0, 0.038 * math.sin(b), 0))
                    for b in (math.pi * j / 3 for j in range(6))], BORE, (0, yh, z))
    # The fairing: a tube round the drum, sinking into the nose's underside as it runs aft.
    g.add(tube([ring((0, ys, zs), hw, hh, 12)
                for ys, zs, hw, hh in [(front, z, 0.215, 0.215), (7.40, z + 0.01, 0.235, 0.215),
                                       (6.70, z + 0.04, 0.25, 0.20), (5.90, z + 0.10, 0.22, 0.17)]],
               p, cap0=False))
    g.face(ring((0, front, z), 0.215, 0.215, 12), BORE, (0, 0, z))
    # The ridge from the fairing's lip up the nose.
    g.add(hexa([(-0.045, front - 0.01, z + 0.18), (0.045, front - 0.01, z + 0.18), (0.10, 7.60, z + 0.18),
                (-0.10, 7.60, z + 0.18), (-0.015, front - 0.03, z + 0.33), (0.015, front - 0.03, z + 0.33),
                (0.03, 7.60, z + 0.33), (-0.03, 7.60, z + 0.33)], p))
    # The scoop, its mouth open forward round the fairing.
    w, top = 0.27, -0.45
    y0, y1, low, end = 6.85, 5.75, -0.71, -0.53
    g.add(hexa([(-w, y0 - 0.12, low), (w, y0 - 0.12, low), (w, y1, end), (-w, y1, end),
                (-w, y0, top), (w, y0, top), (w, y1, top), (-w, y1, top)], p))
    e = 0.025
    g.face([(-w + e, y0 - 0.108, low + e), (w - e, y0 - 0.108, low + e), (w - e, y0 + 0.004, top),
            (-w + e, y0 + 0.004, top)], BORE, (0, y1, -0.5))
    return g


def a10():
    p = A10_GREY
    rings = [f16_section(*s) for s in A10_BODY]
    g = tube(rings, p)
    g.add(tube([[(hw, y, sill), (tw, y, top), (-tw, y, top), (-hw, y, sill)] for y, sill, hw, tw, top in A10_WINDSCREEN],
               CANOPY))
    y0, y1, sill, hw, top = A10_BOW
    front, rear = f16_arch(y0, sill, hw, top), f16_arch(y1, sill, hw, top)
    for k in range(len(front) - 1):
        g.face([front[k], front[k + 1], rear[k + 1], rear[k]], DARK, (0, (y0 + y1) / 2, sill))
    g.add(tube([f16_arch(*s) for s in A10_CANOPY], CANOPY))
    g.add(a10_gun(p))
    # The refuelling receptacle's fairing ahead of the canopy.
    g.add(loft([(7.50, 0.42, 0.0, 0.0), (7.30, 0.47, 0.10, 0.06), (6.90, 0.60, 0.10, 0.06)], DARK, n=6))
    # The straight wing: the centre section flat between the pods, the outer panels with
    # dihedral and drooped tips.
    xs = [0.40, A10_POD_X, 8.60]
    for a, b in zip(xs, xs[1:]):
        (ya, za), (yb, zb) = a10_wing_le(a), a10_wing_le(b)
        g.add(wing((a, ya, za), a10_wing_chord(a), (b, yb, zb), a10_wing_chord(b), p, t=0.16 if a < 1 else 0.13,
                   t_tip=0.13 if a < 1 else 0.10))
    y8, z8 = a10_wing_le(8.60)
    tip = [(8.60, y8, z8), (8.60, y8 - a10_wing_chord(8.60), z8), (8.80, y8 - a10_wing_chord(8.60) + 0.1, z8 - 0.18),
           (8.80, y8 - 0.1, z8 - 0.18)]
    g.face2(tip, p)
    g.face2([(-x, y, z) for x, y, z in tip], p)
    for s in (-1, 1):
        # The main gear pods under the wing, the half-retracted wheels showing under them.
        g.add(loft([(2.12, -0.55, 0.0, 0.0), (1.80, -0.58, 0.26, 0.26), (1.20, -0.62, 0.33, 0.30),
                    (-0.50, -0.60, 0.33, 0.30), (-1.20, -0.52, 0.12, 0.16)], p, n=8, x=s * A10_POD_X))
        g.add(mklib.wheel((s * A10_POD_X, -0.42, -0.86), 0.40, 0.24, BLACK, n=8))
        # The engines high on the rear fuselage: the big fan intakes, the nacelles tapering to
        # their exhausts, the pylons down to the fuselage's shoulders.
        ex, ez = A10_ENGINE
        r = A10_ENGINE_R
        g.add(loft([(-1.42, ez, r * 0.97, r * 0.97), (-1.62, ez, r, r), (-3.80, ez, r * 0.98, r * 0.98),
                    (-4.55, ez, r * 0.80, r * 0.80), (-4.75, ez, r * 0.62, r * 0.62)], p, n=12, x=s * ex))
        g.add(frustum((s * ex, -1.40, ez), (s * ex, -1.60, ez), r * 0.82, r * 0.82, BLACK, 12))
        g.add(frustum((s * ex, -1.58, ez), (s * ex, -1.70, ez), r * 0.24, r * 0.05, GREY_L, 8))
        g.add(frustum((s * ex, -4.74, ez), (s * ex, -5.02, ez), r * 0.58, r * 0.42, DARK, 10))
        g.add(frustum((s * ex, -4.80, ez), (s * ex, -5.03, ez), r * 0.40, r * 0.40, BLACK, 10))
        g.add(wing((s * 0.30, -1.75, 0.62), 1.75, (s * (ex - 0.25), -1.95, ez - r + 0.10), 1.55, p, t=0.12,
                   mirror=False))
        # The twin fins and rudders at the stabilizer's tips, reaching below it.
        g.add(wing((s * A10_FIN_X, -5.72, -0.85), 1.95, (s * A10_FIN_X, -6.10, 2.25), 1.50, p, t=0.07,
                   vertical=True, mirror=False))
        g.add(block(s * A10_FIN_X - 0.06, s * A10_FIN_X + 0.06, -7.30, -6.10, 2.22, 2.28, p))
    # The pylons (`A10_STATIONS`): one on each centre section, three on each outer panel, three
    # under the fuselage.
    # The stabilizer between the fins.
    g.add(wing((0.30, -5.90, 0.05), 1.40, (A10_FIN_X, -5.95, 0.05), 1.30, p, t=0.06))
    # The navigation lights on the drooped tips, the white one on the tail cone.
    tip_y = y8 - 0.9
    return Craft(g, (-8.80, tip_y, z8 - 0.18), (8.80, tip_y, z8 - 0.18), [(0, -8.15, 0.06)], gear=a10_gear(),
                 stations=("A10_STATIONS", A10_STATIONS, A10_GREY))


# The A-10's stations 1 to 11: the outer panels' pylons, the centre sections', the fuselage's.
A10_STATIONS = [Station(0.30, chord=1.4), Station(0.30, chord=1.4), Station(0.30, chord=1.4), Station(0.30, chord=1.5),
                Station(0.22, chord=1.7), Station(0.22, chord=1.7)]
A10_STATIONS = A10_STATIONS + A10_STATIONS[4::-1]


def a10_gear():
    """The gear down: the nose leg offset right of the cannon, the main legs from the pods, the
    wheels under them."""
    g = Geo()
    r = 0.30
    axle = (0.30, 5.05, A10_GROUND + r)
    g.add(mklib.wheel(axle, r, 0.18, BLACK, n=8))
    g.add(frustum((0.30, 5.15, -0.54), (0.30, 5.08, axle[2] + 0.1), 0.07, 0.06, GREY_L, n=5))
    g.add(frustum((0.30, 4.40, -0.54), (0.30, 5.00, (axle[2] - 0.54) / 2), 0.035, 0.035, GREY_L, n=4))
    g.face2([(0.05, 5.70, -0.54), (0.05, 4.20, -0.54), (0.05, 4.20, -0.92), (0.05, 5.70, -0.92)], A10_GREY)
    r = 0.47
    for s in (-1, 1):
        axle = (s * A10_POD_X, -0.42, A10_GROUND + r)
        g.add(mklib.wheel(axle, r, 0.26, BLACK, n=8))
        g.add(frustum((s * (A10_POD_X - 0.16), -0.25, -0.80), (s * (A10_POD_X - 0.16), -0.42, axle[2] + 0.12), 0.08,
                      0.07, GREY_L, n=5))
        g.add(frustum((s * (A10_POD_X - 0.16), 0.40, -0.84), (s * (A10_POD_X - 0.16), -0.30, axle[2] + 0.40), 0.04,
                      0.04, GREY_L, n=4))
    return g


# The AV-8B Harrier II from its three-view (GR.5/7 drawing, 153 px per metre: 14.4 m long,
# 9.2 m span): stations along y, heights above the fuselage datum. Fuselage rings as the F-16's
# (`f16_section`): the slim nose and cockpit, the wide middle over the Pegasus with the intakes
# either side, the tail cone tapering to the reaction control boom.
HARRIER_GREY = Ramp(232, 238)
HARRIER_BODY = [
    (7.27, -0.08, -0.10, 0.00, -0.12, 0.00, 2.0, 2.0),
    (7.10, 0.02, -0.10, 0.10, -0.22, 0.10, 2.0, 2.0),
    (6.97, 0.10, -0.10, 0.15, -0.29, 0.15, 2.0, 2.0),
    (6.65, 0.25, -0.10, 0.25, -0.44, 0.25, 2.0, 2.2),
    (6.32, 0.34, -0.08, 0.37, -0.47, 0.36, 2.0, 2.4),
    (5.86, 0.50, -0.05, 0.52, -0.52, 0.50, 2.2, 2.6),
    (5.34, 0.55, 0.00, 0.57, -0.56, 0.55, 2.6, 2.8),
    (4.36, 0.57, 0.00, 0.58, -0.58, 0.56, 2.8, 2.8),
    (3.50, 0.68, 0.05, 0.60, -0.63, 0.58, 2.8, 2.8),
    (2.60, 0.96, 0.10, 0.66, -0.65, 0.62, 2.8, 3.0),
    (1.60, 1.10, 0.10, 0.76, -0.65, 0.72, 3.2, 3.0),
    (0.00, 1.14, 0.10, 0.80, -0.63, 0.74, 3.4, 3.0),
    (-1.52, 1.12, 0.10, 0.72, -0.59, 0.68, 3.2, 3.0),
    (-2.83, 1.04, 0.15, 0.60, -0.42, 0.56, 2.8, 2.8),
    (-4.14, 0.98, 0.30, 0.42, -0.23, 0.40, 2.2, 2.6),
    (-5.12, 0.97, 0.45, 0.24, -0.10, 0.22, 2.0, 2.4),
    (-6.10, 0.93, 0.58, 0.16, 0.20, 0.15, 2.0, 2.2),
    (-6.40, 0.93, 0.78, 0.15, 0.63, 0.15, 2.0, 2.0),
]
# The raised bubble canopy's glass (the inner line of the drawing): (y, sill z, half width,
# top), the windscreen from the nose's top, the frame bow between it and the bubble, and the
# fairing behind it into the spine.
HARRIER_CANOPY = [(5.90, 0.49, 0.06, 0.52), (5.40, 0.53, 0.34, 0.82), (4.95, 0.55, 0.46, 1.08),
                  (4.40, 0.57, 0.50, 1.27), (3.90, 0.60, 0.48, 1.31), (3.45, 0.63, 0.42, 1.25),
                  (3.15, 0.66, 0.34, 1.14)]
HARRIER_BOW = (5.00, 4.90, 0.55, 0.47, 1.11)
HARRIER_FAIRING = [(3.15, 0.66, 0.34, 1.14), (2.60, 0.80, 0.42, 1.10), (2.00, 0.90, 0.46, 1.12),
                   (1.40, 0.95, 0.44, 1.14)]
# The wing on top of the fuselage (14 degrees anhedral), flowing into its top: its root inside
# the fuselage near the centreline, the leading edge's root and tip, the chords.
HARRIER_WING_ROOT = (0.30, 1.86, 1.10)
HARRIER_WING_TIP = (4.49, -1.20, 0.08)
HARRIER_CHORDS = (3.73, 0.83)
# The nozzles: front (cold, fan air) and rear (hot) pairs, their pivots (x, y, z) on the
# fuselage's sides, turned down about x by the nozzle angle in state slot 25.
HARRIER_NOZZLES = [((1.10, 1.70, -0.22), 0.27), ((0.94, -0.40, -0.28), 0.29)]
HARRIER_NOZZLE_SLOT = 25
# The ground under the wheels: 5.5 degrees nose up on its short main gear (the side view's
# ground line), through the main wheels' bottom. `HARRIER_GROUND` is its height under the model
# origin (`HARRIER_LIFT`, `gear_depth` in src/aircraft.rs).
HARRIER_GROUND_PITCH = math.radians(5.5)
HARRIER_MAIN = (-0.95, -1.47)
HARRIER_OUTRIGGER_X = 2.60
HARRIER_OUTRIGGER_Y = -2.70


def harrier_ground(y):
    """z of the ground under station y, the aircraft at its ground attitude."""
    return HARRIER_MAIN[1] - (y - HARRIER_MAIN[0]) * math.tan(HARRIER_GROUND_PITCH)


HARRIER_GROUND = harrier_ground(0.0)


def harrier_wing_at(x):
    """The wing's leading edge (y, z) and chord at x out from the centreline."""
    (x0, y0, z0), (x1, y1, z1) = HARRIER_WING_ROOT, HARRIER_WING_TIP
    t = (x - x0) / (x1 - x0)
    c0, c1 = HARRIER_CHORDS
    return y0 + t * (y1 - y0), z0 + t * (z1 - z0), c0 + t * (c1 - c0)


def harrier_nozzle(r, hot):
    """One nozzle about its pivot, pointing aft (nozzle angle 0): the bearing's drum on the
    fuselage's side, the elbow out of it with its vanes and dark mouth."""
    g = frustum((0, 0.18, 0), (0, -0.30, 0), r * 1.02, r * 0.92, DARK, 10, caps=False)
    g.add(frustum((0, -0.30, 0), (0, -0.62, -0.04), r * 0.92, r * 0.86, DARK if hot else HARRIER_GREY, 10, caps=False))
    g.add(frustum((0, -0.60, -0.04), (0, -0.55, -0.04), r * 0.80, r * 0.80, BLACK, 10))
    for k in (-1, 0, 1):
        z = -0.04 + k * r * 0.45
        w = r * (0.8 if k == 0 else 0.6)
        g.face2([(-w, -0.60, z), (w, -0.60, z), (w, -0.40, z + 0.03), (-w, -0.40, z + 0.03)], GREY_D)
    return g


def harrier():
    p = HARRIER_GREY
    rings = [f16_section(*s) for s in HARRIER_BODY]
    g = tube(rings, p, paints=[RADOME] * 3 + [p] * (len(rings) - 4))
    # The reaction control boom aft of the tail cone, its rounded end.
    g.add(loft([(-6.40, 0.78, 0.15, 0.15), (-7.00, 0.78, 0.14, 0.14), (-7.18, 0.78, 0.11, 0.11),
                (-7.27, 0.78, 0.04, 0.04)], p, n=8))
    # The angle rate bombing set's window in the nose's tip.
    g.add(frustum((0, 7.12, -0.10), (0, 7.20, -0.10), 0.07, 0.04, BLACK, 6))
    g.add(tube([f16_arch(*s) for s in HARRIER_CANOPY], CANOPY))
    y0, y1, sill, hw, top = HARRIER_BOW
    front, rear = f16_arch(y0, sill, hw, top), f16_arch(y1, sill, hw, top)
    for k in range(len(front) - 1):
        g.face([front[k], front[k + 1], rear[k + 1], rear[k]], DARK, (0, (y0 + y1) / 2, sill))
    g.add(tube([f16_arch(*s) for s in HARRIER_FAIRING], p))
    for s in (-1, 1):
        # The big semicircular intakes either side behind the cockpit, their trunks running
        # into the fuselage over the fan; the dark mouths.
        x = s * 0.86
        g.add(loft([(3.62, 0.14, 0.37, 0.70), (3.30, 0.15, 0.40, 0.71), (2.40, 0.15, 0.40, 0.70),
                    (1.30, 0.20, 0.30, 0.62), (0.20, 0.30, 0.12, 0.45)], p, n=12, x=x))
        g.add(frustum((x, 3.56, 0.14), (x, 3.63, 0.14), 0.30, 0.30, BLACK, 12, r0b=0.64, r1b=0.64))
        # The blow-in doors' row round the intake's lip.
        for z in (-0.25, 0.15, 0.55):
            g.face2([(s * 1.265, 3.20, z - 0.12), (s * 1.265, 2.95, z - 0.12), (s * 1.265, 2.95, z + 0.12),
                     (s * 1.265, 3.20, z + 0.12)], DARK)
        # The gun and ammunition pods under the fuselage, the strakes on them.
        g.add(loft([(3.00, -0.70, 0.05, 0.05), (2.60, -0.80, 0.17, 0.20), (1.60, -0.88, 0.20, 0.25),
                    (-0.40, -0.86, 0.20, 0.25), (-0.90, -0.78, 0.08, 0.14)], p, n=8, x=s * 0.38))
        g.add(block(s * 0.37, s * 0.39, 1.90, -0.80, -1.25, -1.05, p))
        # The leading edge root extensions.
        g.add(wing((s * 0.70, 2.30, 0.96), 0.95, (s * 1.02, 1.36, 0.96), 0.25, p, t=0.03, mirror=False))
    # The wing; the outrigger fairings; the pylons (three a side and the Sidewinder rails
    # outboard).
    g.add(wing(HARRIER_WING_ROOT, HARRIER_CHORDS[0], HARRIER_WING_TIP, HARRIER_CHORDS[1], p, t=0.07, t_tip=0.05))
    for s in (-1, 1):
        le, z, c = harrier_wing_at(HARRIER_OUTRIGGER_X)
        x = s * HARRIER_OUTRIGGER_X
        g.add(loft([(-0.50, z - 0.06, 0.02, 0.02), (-0.90, z - 0.10, 0.12, 0.14), (-2.90, z - 0.10, 0.12, 0.13),
                    (-3.25, z - 0.08, 0.03, 0.04)], p, n=8, x=x))
    # The pylons and rails (`AV8B_STATIONS`).
    # The anhedral tailplane; the fin on its dorsal fillet with the ram air intake at its base;
    # the ventral fin under the tail cone.
    g.add(wing((0.20, -4.59, 0.82), 1.57, (2.10, -6.03, 0.50), 0.52, p, t=0.045, t_tip=0.035))
    g.add(wing((0, -4.46, 0.97), 1.87, (0, -6.10, 2.95), 0.49, p, t=0.05, vertical=True, mirror=False))
    g.add(wing((0, -2.90, 0.98), 1.60, (0, -4.40, 1.30), 0.25, p, t=0.06, vertical=True, mirror=False))
    g.add(frustum((0, -3.05, 1.06), (0, -2.85, 1.06), 0.06, 0.08, BLACK, 6))
    g.add(wing((0, -4.80, -0.12), 1.10, (0, -5.40, -0.42), 0.55, p, t=0.06, vertical=True, mirror=False))
    # The nozzles, turning down about their pivots (`_part1`.. `_part4`, state slot 25).
    parts = []
    for k, (pivot, r) in enumerate(HARRIER_NOZZLES):
        right = harrier_nozzle(r, hot=k == 1)
        parts.append((right, pivot, HARRIER_NOZZLE_SLOT, 1))
        parts.append((right.mirrored(), (-pivot[0], pivot[1], pivot[2]), HARRIER_NOZZLE_SLOT, 1))
    # The navigation lights on the wingtips, the white one on the boom's end.
    le, z, c = harrier_wing_at(HARRIER_WING_TIP[0])
    tip = (HARRIER_WING_TIP[0] + 0.03, le - c / 2, z)
    return Craft(g, (-tip[0], tip[1], tip[2]), tip, [(0, -7.30, 0.78)], gear=harrier_gear(), parts=parts,
                 stations=("AV8B_STATIONS", AV8B_STATIONS, HARRIER_GREY))


def harrier_station(x, depth, chord, w):
    """A pylon under the Harrier's wing at x, from its plane there (over the outrigger fairing)."""
    return Station(depth, chord=chord, w=w, top=harrier_wing_at(x)[1] - 0.02)


# The AV-8B's stations 1 to 9 (no centreline 5): the Sidewinder rails outboard, the outer,
# intermediate and inboard pylons.
AV8B_STATIONS = [harrier_station(3.90, 0.16, 0.8, 0.04), harrier_station(3.28, 0.30, 1.4, 0.06),
                 harrier_station(2.60, 0.30, 1.5, 0.06), harrier_station(1.88, 0.30, 1.5, 0.06)]
AV8B_STATIONS = AV8B_STATIONS + AV8B_STATIONS[::-1]


def harrier_gear():
    """The bicycle gear down: the nose unit under the intakes, the twin-wheeled main unit behind
    the rear nozzles, the outriggers from their fairings; every wheel on the ground line of the
    nose-up attitude (`harrier_ground`)."""
    g = Geo()
    # The nose unit: the leg raked forward to its wheel, its door beside it.
    y, r = 2.53, 0.30
    axle = (0.0, y, harrier_ground(y) + r)
    g.add(mklib.wheel(axle, r, 0.20, BLACK, n=10))
    g.add(frustum((0.0, y - 0.25, -0.66), (0.0, y - 0.02, axle[2] + 0.08), 0.08, 0.07, GREY_L, n=5))
    g.add(frustum((0.0, y - 0.70, -0.66), (0.0, y - 0.18, (axle[2] - 0.66) / 2), 0.035, 0.035, GREY_L, n=4))
    g.face2([(0.05, y + 0.45, -0.64), (0.05, y - 0.85, -0.64), (0.05, y - 0.85, -1.02), (0.05, y + 0.45, -1.02)],
            HARRIER_GREY)
    # The main unit: two wheels side by side on one axle.
    y, r = HARRIER_MAIN[0], 0.32
    axle_z = harrier_ground(y) + r
    for s in (-1, 1):
        g.add(mklib.wheel((s * 0.17, y, axle_z), r, 0.18, BLACK, n=10))
    g.add(frustum((0.0, y + 0.15, -0.60), (0.0, y, axle_z + 0.05), 0.09, 0.08, GREY_L, n=5))
    g.add(frustum((0.0, y + 0.85, -0.60), (0.0, y + 0.10, axle_z + 0.35), 0.04, 0.04, GREY_L, n=4))
    g.add(block(-0.08, 0.08, y + 0.05, y - 0.05, axle_z - 0.03, axle_z + 0.03, GREY_L))
    # The outriggers: long thin legs down from the fairings' tails, behind the intermediate
    # pylons' stores.
    y, r = HARRIER_OUTRIGGER_Y, 0.17
    _, z, _ = harrier_wing_at(HARRIER_OUTRIGGER_X)
    for s in (-1, 1):
        x = s * HARRIER_OUTRIGGER_X
        axle = (x, y, harrier_ground(y) + r)
        g.add(mklib.wheel(axle, r, 0.10, BLACK, n=8))
        g.add(frustum((x, y + 0.05, z - 0.18), (x, y, axle[2] + 0.06), 0.045, 0.04, GREY_L, n=5))
    return g


# The F-22A Raptor from its three-view (18.92 m long, 13.56 m span, 5.08 m high): points as
# (x, s m aft of the nose, z), heights above the intakes' top lips and the wings' roots (z 0,
# 2.05 m above the ground).
# Chined like the F-117: a sharp chine from the nose along the caret intakes' top lips into the
# wings' leading edges, the diamond wings and stabilators, the canted fins, the 2D nozzles.
F22_NOSE = 9.46
F22_GREY = Ramp(230, 236)
F22_BAY = Ramp(224, 230)
F22_BOMB = Ramp(0xA8, 0xAE)
F22_GROUND = -2.05
# Fuselage rings, right half from the spine round to the keel: (s, top, upper flank x z, chine
# x z, lower flank x z, bottom corner x z). Over the intakes' mouths (s 4.86 to 6.26) the chine
# follows their top lips out, the lower flank is their inner walls' foot; from s 6.7 the chine is
# the intake trunks' outer top edge, the lower flank their outer bottom edge: the flanks slope in
# about 40 degrees to the keel.
F22_BODY = [
    (0.00, -0.36, 0.00, -0.36, 0.00, -0.36, 0.00, -0.36, 0.00, -0.36),
    (0.25, -0.19, 0.08, -0.22, 0.13, -0.32, 0.10, -0.42, 0.05, -0.50),
    (0.60, -0.08, 0.19, -0.14, 0.31, -0.28, 0.24, -0.45, 0.11, -0.62),
    (1.13, 0.05, 0.29, -0.03, 0.49, -0.24, 0.38, -0.49, 0.17, -0.74),
    (2.10, 0.30, 0.39, 0.16, 0.71, -0.18, 0.54, -0.52, 0.25, -0.85),
    (2.55, 0.42, 0.45, 0.30, 0.76, -0.15, 0.58, -0.53, 0.27, -0.90),
    (3.60, 0.48, 0.56, 0.42, 0.84, -0.09, 0.64, -0.53, 0.30, -0.97),
    (4.70, 0.50, 0.60, 0.46, 0.94, -0.02, 0.70, -0.51, 0.31, -1.02),
    (4.86, 0.52, 0.60, 0.47, 0.95, -0.02, 0.70, -0.51, 0.31, -1.03),
    (5.30, 0.58, 0.62, 0.49, 1.53, -0.07, 0.62, -0.55, 0.32, -1.05),
    (5.56, 0.61, 0.62, 0.50, 1.88, -0.10, 0.40, -0.84, 0.44, -1.03),
    (5.70, 0.63, 0.62, 0.50, 1.90, -0.09, 0.41, -0.87, 0.50, -1.02),
    (6.26, 0.71, 0.62, 0.54, 1.95, -0.04, 0.40, -0.90, 1.12, -1.08),
    (6.70, 0.77, 0.62, 0.56, 2.00, 0.00, 1.22, -0.98, 1.12, -1.10),
    (7.60, 0.66, 0.70, 0.52, 2.10, 0.00, 1.20, -0.98, 1.12, -1.10),
    (9.00, 0.58, 0.80, 0.48, 2.10, 0.00, 1.20, -0.98, 1.12, -1.10),
    (10.40, 0.57, 0.80, 0.48, 2.10, 0.00, 1.20, -0.98, 1.12, -1.10),
    (11.30, 0.57, 0.80, 0.48, 2.20, 0.00, 1.25, -0.95, 1.12, -1.10),
    (12.40, 0.57, 0.80, 0.47, 2.10, 0.00, 1.25, -0.80, 1.05, -1.02),
    (13.50, 0.55, 0.80, 0.46, 1.90, 0.00, 1.20, -0.60, 0.95, -0.90),
    (15.00, 0.42, 0.80, 0.36, 1.50, 0.00, 1.10, -0.35, 0.80, -0.70),
    (16.20, 0.25, 0.70, 0.20, 1.35, 0.00, 1.10, -0.25, 0.75, -0.55),
    (16.90, 0.12, 0.60, 0.10, 1.20, 0.00, 1.15, -0.25, 0.80, -0.45),
]
# The main weapon bay on the keel between the intake trunks (its doors hinged at its sides),
# the side bays low on the trunks' flanks (doors hinged at their top edges): x, s, depth.
F22_BAY_X = 0.90
# The nose's rim (a sharp chine) runs back to here, ahead of the intakes' lips.
F22_RIM_S = 5.0
# The intakes' mouths cut into the rings: the ceiling's inner corner, and the bottom lip's edge
# (s: (ceiling x z, lip x z)), the duct inside them. The lips' corners as the three-view's: top
# inner, top outer, bottom outer, bottom inner (x, s, z).
F22_MOUTH_RINGS = {4.86: ((0.95, -0.02), None), 5.30: ((0.92, -0.06), None), 5.56: ((0.92, -0.06), (0.38, -0.88)),
                   5.70: ((0.92, -0.06), (0.53, -0.89)), 6.26: ((0.92, -0.06), (1.15, -0.95))}
F22_LIP = [(0.95, 4.86, -0.02), (1.88, 5.56, -0.10), (1.15, 6.26, -0.95), (0.38, 5.56, -0.88)]
F22_BAY_S = (7.60, 11.30)
F22_BAY_DEPTH = 0.78
F22_SIDE_S = (7.40, 10.30)
F22_SIDE_Z = (-0.20, -0.85)
# The trunks' outer flank from the chine down to the keel's edge: (x, z) top and bottom.
F22_FLANK = ((2.10, 0.00), (1.20, -0.98))
# The canopy's one-piece glass: (s, sill z, half width at the sill, top), its sill rising aft, on
# a skin band from the fuselage (z `F22_CANOPY_BASE`); the fairing behind it (s, sill z, half
# width, top). The glass tapers up from the sill as the three-view's front view (`F22_GLASS`:
# (height up the glass, half width) as fractions).
F22_CANOPY = [(2.60, 0.42, 0.03, 0.45), (2.80, 0.44, 0.22, 0.60), (3.00, 0.46, 0.34, 0.70), (3.30, 0.50, 0.44, 0.85),
              (3.60, 0.54, 0.47, 0.96), (4.00, 0.59, 0.49, 1.15), (4.40, 0.64, 0.50, 1.22), (4.80, 0.72, 0.49, 1.17),
              (5.20, 0.80, 0.44, 1.08), (5.45, 0.92, 0.12, 1.01)]
F22_CANOPY_BASE = 0.40
F22_GLASS = [(0.0, 1.0), (0.22, 0.90), (0.39, 0.80), (0.56, 0.67), (0.73, 0.55), (0.83, 0.47), (0.92, 0.31), (1.0, 0.0)]
F22_FAIRING = [(5.20, 0.45, 0.46, 1.06), (5.60, 0.48, 0.44, 0.97), (6.00, 0.52, 0.43, 0.92), (6.70, 0.56, 0.45, 0.82),
               (7.60, 0.52, 0.50, 0.66), (8.60, 0.48, 0.55, 0.58)]


def f22_glass(s, sill, hw, top):
    """A ring of the canopy's glass: up one side from the sill over the top and down the other."""
    right = [(hw * w, sill + (top - sill) * t) for t, w in F22_GLASS]
    left = [(-x, z) for x, z in reversed(right[:-1])]
    return [f22_p(x, s, z) for x, z in right + left]


def f22_p(x, s, z):
    return Vector((x, F22_NOSE - s, z))


def f22_ring(s, top, xu, zu, xc, zc, xl, zl, xb, zb):
    keel = F22_BAY_X if F22_BAY_S[0] - 1e-6 <= s <= F22_BAY_S[1] + 1e-6 else xb * 0.5
    if s < F22_RIM_S:
        # The nose's rim, a sharp edge: the upper nose leaves the chine shallow (30 degrees) before
        # rounding up to the top, the lower nose falls away from it steeply in one flat facet.
        up = (xc - 0.35 * (xc - xu) - 0.1 * xu, zc + math.tan(math.radians(30)) * (0.35 * (xc - xu) + 0.1 * xu))
    else:
        up = ((xu + xc) / 2, (zu + zc) / 2)
    under = (xc + 0.3 * (xl - xc), zc + 0.3 * (zl - zc))
    foot = ((xl + xb) / 2, (zl + zb) / 2)
    if s in F22_MOUTH_RINGS:
        ceiling, lip = F22_MOUTH_RINGS[s]
        under, foot = ceiling, lip or foot
    right = [(0.0, top), (xu, zu), up, (xc, zc), under, (xl, zl), foot, (xb, zb), (keel, zb), (0.0, zb)]
    left = [(-x, z) for x, z in reversed(right[1:-1])]
    return [f22_p(x, s, z) for x, z in right + left]


def f22_panel(sections, paint, vertical=False):
    """A wing from streamwise sections (x, s of the leading edge, s of the trailing edge, z,
    thickness), its ridge at 40% of the chord; `vertical`: x and z swapped (the fins)."""
    rings = []
    for x, le, te, z, t in sections:
        mid = le + 0.4 * (te - le)
        d = Vector((t / 2, 0, 0)) if vertical else Vector((0, 0, t / 2))
        rings.append([f22_p(x, le, z), f22_p(x, mid, z) + d, f22_p(x, te, z), f22_p(x, mid, z) - d])
    return tube(rings, paint)


def f22_flank(s, z, out=0.0):
    """A point on the intake trunk's outer flank (the plane from the chine down to the lower
    flank edge), `out` m off it."""
    (xc, zc), (xl, zl) = F22_FLANK
    x = xl + (z - zl) * (xc - xl) / (zc - zl)
    n = Vector((zc - zl, 0, -(xc - xl))).normalized()
    return f22_p(x, s, z) + n * out


def f22():
    rings = [f22_ring(*s) for s in F22_BODY]
    body = tube(rings, F22_GREY, cap1=False)
    # The keel open under the main bay (its doors and inside are in `f22_bay`).
    (s0, s1), x0 = F22_BAY_S, F22_BAY_X
    def in_bay(pts):
        c = sum(pts, Vector()) / len(pts)
        return abs(c.x) < x0 and F22_NOSE - s1 < c.y < F22_NOSE - s0 and c.z < -1.05
    body.faces = [f for f in body.faces if not in_bay(f[0])]
    g = Geo().add(body)
    g.face(rings[-1], DARK, f22_p(0, 15.0, -0.1))
    g.add(tube([f22_glass(*r) for r in F22_CANOPY], CANOPY))
    base = F22_CANOPY_BASE
    g.add(tube([[f22_p(hw + 0.06, s, base), f22_p(hw, s, sill), f22_p(-hw, s, sill), f22_p(-hw - 0.06, s, base)]
                for s, sill, hw, _ in F22_CANOPY], F22_GREY))
    g.add(tube([f16_arch(F22_NOSE - s, *r) for s, *r in F22_FAIRING], F22_GREY))
    # The caret intakes, cut into the rings: parallelograms leaning in 32 degrees seen from ahead,
    # their lips raked back from the top inner corner; the outer walls run from the lips' outer
    # edges into the flanks (dark inside), the mouths dark in the lips (through the rings' points
    # along them: no cracks), so no back face in the ducts shows through.
    flank = F22_BODY[[r[0] for r in F22_BODY].index(6.70)]
    for sx in (-1, 1):
        _, to, bo, _ = F22_LIP
        # (Through the chine's points along its top edge: no cracks.)
        chine = [(r[4], r[0], r[5]) for r in F22_BODY if to[1] < r[0] < 6.70]
        wall = [f22_p(sx * x, s, z) for x, s, z in
                (to, *chine, (flank[4], 6.70, flank[5]), (flank[6], 6.70, flank[7]), bo)]
        g.face(wall, F22_GREY, f22_p(0, 6.4, -0.4))
        g.face(wall, DARK, f22_p(sx * 3.0, 6.4, -0.4))
        # The rings' twisted quad under the wall's bottom edge, split along it.
        lip = F22_MOUTH_RINGS[6.26][1]
        a, b, c, d = (f22_p(sx * x, s, z) for x, s, z in ((0.40, 6.26, -0.90), (lip[0], 6.26, lip[1]),
                                                          (flank[6], 6.70, flank[7]), (1.17, 6.70, -1.04)))
        g.face([b, c, d], F22_GREY, f22_p(0, 6.5, -0.4))
        g.face([a, b, c], F22_GREY, f22_p(sx * 1.0, 6.5, -1.5))
        ti, _, _, bi = F22_LIP
        top = [(r[4], r[0], r[5]) for r in F22_BODY if ti[1] < r[0] < to[1]]
        lips = [(x, s, z) for s, (_, lip) in F22_MOUTH_RINGS.items() if lip and bi[1] < s < bo[1] for x, z in [lip]]
        mouth = [f22_p(sx * x, s, z) for x, s, z in (ti, *top, to, bo, *reversed(lips), bi)]
        g.face(mouth, BLACK, f22_p(sx * 1.0, 8.0, -0.4))
    # Wings (3.25 degrees anhedral, the tips clipped), stabilators, fins canted out 28 degrees.
    g.add(mirror(f22_panel([(1.20, 7.56, 15.90, 0.00, 0.28), (5.95, 11.68, 14.40, -0.26, 0.08),
                            (6.78, 12.40, 13.66, -0.31, 0.04)], F22_GREY)))
    g.add(mirror(f22_panel([(1.30, 12.64, 17.37, -0.20, 0.18), (2.85, 14.64, 18.67, -0.20, 0.12),
                            (4.57, 16.86, 18.18, -0.20, 0.03)], F22_GREY)))
    g.add(wing(tuple(f22_p(1.45, 13.22, 0.15)), 4.2, tuple(f22_p(2.87, 14.59, 2.96)), 1.24, F22_GREY, t=0.05,
               vertical=True))
    # The 2D nozzles: flaps closing to sawtooth edges, the hot throat, the stinger between them.
    for sx in (-1, 1):
        x0n, x1n = 0.14, 1.10
        teeth = [(x0n + (x1n - x0n) * k / 6, 17.70 if k % 2 == 0 else 17.45) for k in range(7)]
        for za, zb, sign in ((0.10, -0.04, 1), (-0.43, -0.30, -1)):
            pts = [f22_p(sx * x0n, 16.90, za)] + [f22_p(sx * x, s, zb) for x, s in teeth] + [f22_p(sx * x1n, 16.90, za)]
            g.face2(pts, DARK)
        for x in (x0n, x1n):
            g.face2([f22_p(sx * x, 16.90, 0.10), f22_p(sx * x, 17.70, -0.04), f22_p(sx * x, 17.70, -0.30),
                     f22_p(sx * x, 16.90, -0.43)], DARK)
        g.face([f22_p(sx * 0.20, 17.05, 0.02), f22_p(sx * 1.04, 17.05, 0.02), f22_p(sx * 1.04, 17.05, -0.36),
                f22_p(sx * 0.20, 17.05, -0.36)], FLAME, f22_p(sx * 0.6, 16.0, -0.17))
    g.add(hexa([tuple(f22_p(x, s, z)) for x, s, z in
                ((-0.13, 16.9, -0.30), (0.13, 16.9, -0.30), (0.05, 17.9, -0.15), (-0.05, 17.9, -0.15),
                 (-0.13, 16.9, 0.06), (0.13, 16.9, 0.06), (0.05, 17.9, -0.07), (-0.05, 17.9, -0.07))], DARK))
    fl = Geo()
    for sx in (-1, 1):
        fl.add(frustum(tuple(f22_p(sx * 0.62, 17.3, -0.17)), tuple(f22_p(sx * 0.62, 20.6, -0.17)), 0.40, 0.06, FLAME,
                       n=6, r0b=0.16, r1b=0.04))
    groups = [([(8, state)], f22_bay(state)) for state in range(3)]
    tip = lambda sx: (sx * 6.78, F22_NOSE - 13.0, -0.31)
    return Craft(g, tip(-1), tip(1), flames=fl, gear=f22_gear(), groups=groups)


def f22_door(hinge0, hinge1, width, angle, out, down=Vector((0, 0, -1))):
    """A bay door hinged along `hinge0`-`hinge1`, `width` m wide, closed towards `out` and
    swung `angle` degrees open towards `down`."""
    a = math.radians(angle)
    d = (out * math.cos(a) + down * math.sin(a)) * width
    g = Geo()
    g.face2([hinge0, hinge1, hinge1 + d, hinge0 + d], F22_GREY)
    return g


def f22_bay(state):
    """The bays at state 0 shut, 1 half open, 2 open, the main bay's inside and loads showing when not shut:
    two GBU-32s and two AIM-120s in the main bay, an AIM-9 out on its trapeze from each side bay."""
    g = Geo()
    (s0, s1), x0, zb = F22_BAY_S, F22_BAY_X, -1.10
    angle = (0, 45, 90)[state]
    for sx in (-1, 1):
        # Main bay door: hinged at the bay's side, closing over its half of the keel.
        h0, h1 = f22_p(sx * x0, s0, zb - 0.004), f22_p(sx * x0, s1, zb - 0.004)
        door = f22_door(h0, h1, x0, angle, Vector((-sx, 0, 0)))
        if state == 0:
            door = Geo()
            door.face([h0, h1, f22_p(0, s1, zb - 0.004), f22_p(0, s0, zb - 0.004)], F22_GREY, f22_p(sx * 0.4, 9, 0))
            for a, b in ((h0, h1), (f22_p(0, s0, zb - 0.01), f22_p(0, s1, zb - 0.01))):
                door.line(a - Vector((0, 0, 0.006)), b - Vector((0, 0, 0.006)), DARK.lo)
        g.add(door)
        # Side bay: the door hinged along its top edge, swinging up and out (built on the right).
        (t0, t1), (zt, zl) = F22_SIDE_S, F22_SIDE_Z
        top0, top1 = f22_flank(t0, zt, 0.01), f22_flank(t1, zt, 0.01)
        low0, low1 = f22_flank(t0, zl, 0.01), f22_flank(t1, zl, 0.01)
        side = Geo()
        if state == 0:
            for a, b in ((top0, top1), (top1, low1), (low1, low0), (low0, top0)):
                side.line(a, b, DARK.lo)
        else:
            (xc, zc), (xl, zl) = F22_FLANK
            out = Vector((zc - zl, 0, -(xc - xl))).normalized()
            along = (low0 - top0).normalized()
            a = math.radians(angle)
            d = (along * math.cos(a) + out * math.sin(a)) * (top0 - low0).length
            side.face2([top0, top1, top1 + d, top0 + d], F22_GREY)
            side.face([top0, top1, low1, low0], BLACK, f22_p(0, 9, 0))
            if state == 2:
                c = (top0 + low0) / 2 + out * 0.35
                side.add(f22_missile(c.x, F22_NOSE - c.y, c.z, 2.87, 0.064, GREY_L, fin=0.16))
        g.add(side if sx > 0 else side.mirrored())
        # Opening or open: the doors show the bay's inside.
        if state > 0:
            g.add(f22_bay_inside(sx))
    return g


def f22_missile(x, s, z, length, r, paint, fin):
    """A missile pointing forward with its nose at station `s`, cruciform fins at the tail."""
    g = Geo()
    y = F22_NOSE - s
    g.add(frustum((x, y + 0.25, z), (x, y, z), 0.01, r, paint, n=6, caps=False))
    g.add(frustum((x, y, z), (x, y - length + 0.25, z), r, r, paint, n=6))
    for a in (45, 135, 225, 315):
        d = Vector((math.cos(math.radians(a)), 0, math.sin(math.radians(a))))
        c = Vector((x, y - length + 0.25, z))
        g.face2([c + d * r, c + Vector((0, 0.35, 0)) + d * r, c + d * (r + fin)], paint)
    return g


def f22_bay_inside(sx):
    """The main bay's half on side `sx`: its walls and roof, a GBU-32 and an AIM-120."""
    g = Geo()
    (s0, s1), x0, zb = F22_BAY_S, F22_BAY_X, -1.10
    zt = zb + F22_BAY_DEPTH
    lo = [f22_p(0, s0, zb), f22_p(sx * x0, s0, zb), f22_p(sx * x0, s1, zb), f22_p(0, s1, zb)]
    hi = [p + Vector((0, 0, F22_BAY_DEPTH)) for p in lo]
    inside = f22_p(sx * x0 / 2, (s0 + s1) / 2, zb + F22_BAY_DEPTH / 2)
    for i in range(3):  # front, side, rear walls (open on the centreline)
        f = [lo[i], lo[i + 1], hi[i + 1], hi[i]]
        g.face(f, F22_BAY, sum(f, Vector()) / 4 * 2 - inside)
    # The roof faces down into the bay (a face points away from its reference point).
    g.face(hi, F22_BAY, inside + Vector((0, 0, 2)))
    # GBU-32: a 1,000 lb JDAM hung from the roof's middle, an AIM-120 on its launcher outboard.
    x, z, y0, y1 = sx * 0.30, zt - 0.28, F22_NOSE - s0 - 0.35, F22_NOSE - s0 - 3.35
    body = [(y0, 0.05), (y0 - 0.4, 0.16), (y0 - 0.9, 0.18), (y1 + 0.8, 0.18), (y1 + 0.3, 0.13), (y1, 0.13)]
    for (ya, ra), (yb, rb) in zip(body, body[1:]):
        g.add(frustum((x, ya, z), (x, yb, z), ra, rb, F22_BOMB, n=6, caps=False))
    for a in (45, 135, 225, 315):
        d = Vector((math.cos(math.radians(a)), 0, math.sin(math.radians(a))))
        g.face2([Vector((x, y1 + 0.5, z)) + d * 0.13, Vector((x, y1, z)) + d * 0.13, Vector((x, y1 + 0.05, z)) + d * 0.3],
                GREY_L)
    g.add(block(min(sx * 0.66, sx * 0.78), max(sx * 0.66, sx * 0.78), F22_NOSE - s0 - 0.8, F22_NOSE - s0 - 3.0,
                zt - 0.12, zt, F22_BAY))
    g.add(f22_missile(sx * 0.72, s0 + 0.15, zt - 0.22, 3.66, 0.09, GREY_L, fin=0.17))
    return g


def f22_gear():
    """The gear down: the nose leg aft of the intakes' lips, the main legs from the fuselage
    sides behind the main bay, their doors."""
    g = Geo()
    r = 0.33
    axle = f22_p(0, 5.65, F22_GROUND + r)
    g.add(mklib.wheel(tuple(axle), r, 0.18, BLACK, n=8))
    g.add(frustum(tuple(f22_p(0, 5.30, -1.02)), tuple(axle + Vector((0, 0.05, 0.1))), 0.07, 0.06, GREY_L, n=5))
    g.add(frustum(tuple(f22_p(0, 4.70, -0.98)), tuple(f22_p(0, 5.40, -1.35)), 0.035, 0.035, GREY_L, n=4))
    for sx in (-1, 1):
        g.face2([f22_p(sx * 0.22, 4.3, -1.0), f22_p(sx * 0.22, 5.5, -1.04), f22_p(sx * 0.24, 5.5, -1.45),
                 f22_p(sx * 0.24, 4.3, -1.41)], F22_GREY)
    r = 0.47
    for sx in (-1, 1):
        axle = f22_p(sx * 1.55, 11.75, F22_GROUND + r)
        g.add(mklib.wheel(tuple(axle), r, 0.30, BLACK, n=8))
        g.add(frustum(tuple(f22_p(sx * 1.15, 11.6, -1.05)), tuple(axle + Vector((-sx * 0.16, 0, 0.12))), 0.09, 0.08,
                      GREY_L, n=5))
        g.add(frustum(tuple(f22_p(sx * 1.08, 12.4, -1.0)), tuple(axle + Vector((-sx * 0.16, 0, 0.3))), 0.045, 0.045,
                      GREY_L, n=4))
        g.face2([f22_p(sx * 1.36, 11.0, -0.75), f22_p(sx * 1.36, 12.6, -0.75), f22_p(sx * 1.44, 12.6, -1.40),
                 f22_p(sx * 1.44, 11.0, -1.40)], F22_GREY)
        g.face2([f22_p(sx * 1.05, 11.4, -1.06), f22_p(sx * 1.05, 12.4, -1.0), f22_p(sx * 1.0, 12.4, -1.5),
                 f22_p(sx * 1.0, 11.4, -1.56)], F22_GREY)
    return g



# The F-35C Lightning II from the Sketchfab "F-35 Lightning II" by CloudHubOmniTeam (CC BY 4.0),
# converted by f35_source.py into assets-src/blend/f35.blend (metres, x right, y forward with the
# nose tip at y 0, z 0 the ground): 15.67 m long, 13.11 m span. Here z is lifted so the nose
# tip's height (`F35_LIFT` above the ground) is z 0. The gear down and its doors shut come from
# the source (simplified there); the weapon bays' doors, their insides and loads, the nozzle's
# glow and the afterburner flame are built here.
F35_BLEND = os.path.join(ROOT, "assets-src", "blend", "f35.blend")
F35_GREY = Ramp(232, 238)
F35_WHITE = Ramp(224, 230)
F35_BAY = Ramp(226, 232)
F35_PAINTS = {232: F35_GREY, 224: F35_WHITE, 235: DARK, 239: BLACK, 144: CANOPY, 145: CANOPY}
F35_LIFT = 2.45
# The weapon bays (each side of the keel): s from the nose, x from the keel strip's edge to the
# bay's outer edge; the outer door hinged at the bay's outer edge, the inner at the keel strip.
F35_BAY_S = (6.20, 10.10)
F35_BAY_X = (0.16, 1.00)
F35_BAY_SPLIT = 0.42
# The nozzle's exit (s, z, radius) and how deep its glow sits.
F35_NOZZLE = (13.55, -0.11, 0.56)


# The stations (src/loadout.rs F35C_STATIONS): the wing pylons (outer ones with launcher rails
# for the air-to-air missiles), the bays' four.
# The bays' stores up in them: the outboard stations' (the bombs) deeper than the AMRAAMs inboard.
F35_STATIONS = [Station(0.22, chord=1.3, rail=RailPylon(F35_GREY)), Station(0.36, chord=1.9),
                Station(-0.10, kind="bay"), Station(-0.05, kind="bay"), Station(-0.05, kind="bay"),
                Station(-0.10, kind="bay"), Station(0.36, chord=1.9), Station(0.22, chord=1.3, rail=RailPylon(F35_GREY))]
F35_PYLON_SLOT = 26


def f35_p(x, s, z):
    return Vector((x, -s, z))


def f35c():
    lift = Vector((0, 0, F35_LIFT))
    def load(name):
        return modelled(F35_BLEND, name, F35_PAINTS).transformed(lambda p: p - lift)
    g = load("f35_body")
    gear = load("f35_gear")
    doors = load("f35_doors")
    s, z, r = F35_NOZZLE
    ring = lambda rad, s1: [f35_p(rad * math.cos(a), s1, z + rad * math.sin(a))
                            for a in (2 * math.pi * k / 10 for k in range(10))]
    g.face(ring(r * 0.82, s - 0.25), FLAME, f35_p(0, s - 1.0, z))
    fl = frustum(tuple(f35_p(0, s - 0.1, z)), tuple(f35_p(0, s + 3.8, z)), r * 0.8, 0.08, FLAME, n=8, r0b=r * 0.35,
                 r1b=0.04)
    groups = [([(5, 0)], doors)] + [([(8, state)], f35_bay(g, state)) for state in range(3)]
    span = max(p.x for pts, _ in g.faces for p in pts)
    tips = [p for pts, _ in g.faces for p in pts if p.x > span - 0.03]
    tip = sum(tips, Vector()) / len(tips)
    craft = Craft(g, (-tip.x, tip.y, tip.z), (tip.x, tip.y, tip.z), flames=fl, gear=gear, groups=groups,
                  stations=("F35C_STATIONS", F35_STATIONS, F35_GREY))
    # The wing pylons show only when they are loaded (slot 26, `F35_PYLON_SLOT`).
    craft.pylons = Geo()
    return craft


def f35_belly(body, x, s):
    """The belly's height under (x, s), just below its skin."""
    return underside([body], x, -s) - 0.008


def f35_bay(body, state):
    """The weapon bays at state 0 shut (their doors' seams), 1 half open, 2 open: each bay dark
    inside, its outer door hinged at its outer edge, the inner at the keel strip, both swinging
    down (the stores loaded in them are hung at the bay stations: `F35_STATIONS`)."""
    g = Geo()
    (s0, s1), (x0, x1), xm = F35_BAY_S, F35_BAY_X, F35_BAY_SPLIT
    steps = [s0 + (s1 - s0) * k / 8 for k in range(9)]
    angle = math.radians((0, 50, 88)[state])
    for sx in (-1, 1):
        def p(x, s):
            return f35_p(sx * x, s, f35_belly(body, sx * x, s))
        if state == 0:
            for xa in (x0, xm, x1):
                for a, b in zip(steps, steps[1:]):
                    g.line(p(xa, a), p(xa, b), DARK.lo)
            for sa in (s0, s1):
                g.line(p(x0, sa), p(x1, sa), DARK.lo)
            continue
        # The dark inside, a skin just under the belly's over the bay.
        for a, b in zip(steps, steps[1:]):
            quad = [p(x0, a), p(x1, a), p(x1, b), p(x0, b)]
            g.face(quad, BLACK, sum(quad, Vector()) / 4 + Vector((0, 0, 1)))
        # The doors: their hinge lines along the belly, swung down.
        for hinge, width, toward in ((x1, x1 - xm, -1), (x0, xm - x0, 1)):
            out = Vector((sx * toward, 0, 0))
            d = (out * math.cos(angle) + Vector((0, 0, -1)) * math.sin(angle)) * width
            for a, b in zip(steps, steps[1:]):
                ha, hb = p(hinge, a), p(hinge, b)
                g.face2([ha, hb, hb + d, ha + d], F35_GREY)
    return g


# The Rafale (C): contributed models (tools/models/rafale_source.py writes assets-src/blend/rafale.blend
# from them): the low-poly airframe, canopy and gear by SIpriv (CC BY 4.0). In metres, x right, y forward, the nose tip at y 0; z 0 the
# fuselage's middle, the wheels `RAFALE_LIFT` below it (the source's `rafale_frame` "lift").
RAFALE_BLEND = os.path.join(ROOT, "assets-src", "blend", "rafale.blend")
RAFALE_GREY = Ramp(231, 237)
RAFALE_LIGHT = Ramp(227, 233)
RAFALE_PAINTS = {232: RAFALE_GREY, 226: RAFALE_LIGHT, 235: DARK, 239: BLACK, 144: CANOPY, 145: CANOPY, 13: FLAME}
RAFALE_LIFT = 2.718
# The afterburner plume's length behind each nozzle (m).
RAFALE_PLUME = 3.6


def rafale():
    def load(name):
        return modelled(RAFALE_BLEND, name, RAFALE_PAINTS)
    g = load("rafale_body")
    gear = load("rafale_gear")
    # The nozzles' glowing turbine faces deep in their tubes (the source paints them FLAME): a
    # plume from each out of its tube's exit (the tail's aftmost point) and on behind it.
    fl = Geo()
    tail = min(p.y for pts, _ in g.faces for p in pts)
    for sx in (-1, 1):
        face_pts = [p for pts, paint in g.faces if paint == FLAME for p in pts if p.x * sx > 0]
        c = sum(face_pts, Vector()) / len(face_pts)
        r = max((Vector((p.x, 0, p.z)) - Vector((c.x, 0, c.z))).length for p in face_pts)
        fl.add(frustum(tuple(c + Vector((0, 0.1, 0))), (c.x, tail - RAFALE_PLUME, c.z), r * 0.8, 0.06,
                       FLAME, n=8, r0b=r * 0.35, r1b=0.04))
    span = max(p.x for pts, _ in g.faces for p in pts)
    tips = [p for pts, _ in g.faces for p in pts if p.x > span - 0.03]
    tip = sum(tips, Vector()) / len(tips)
    # The stations (src/loadout.rs RAFALE_STATIONS): the wingtip rails (the MICAs on their
    # sides against the tips), the outer wing pylons with launcher rails, the middle and inner
    # wing pylons, the fuselage stations under the engines, the centreline pylon.
    stations = [Station(0.0, top=tip.z, edge=True), Station(0.36, chord=1.2, w=0.05,
                                                                rail=RailPylon(RAFALE_GREY, aft=1.0)),
                Station(0.43, chord=1.6), Station(0.42, chord=1.9), Station(0.12, chord=1.4, w=0.05)]
    stations = stations + [Station(0.36, chord=1.8)] + stations[::-1]
    return Craft(g, (-tip.x, tip.y, tip.z), (tip.x, tip.y, tip.z), flames=fl, gear=gear,
                 stations=("RAFALE_STATIONS", stations, RAFALE_GREY))


# The Eurofighter Typhoon: a contributed model (tools/models/typhoon_source.py writes
# assets-src/blend/typhoon.blend from it): the low-poly airframe, canopy and gear, scaled to the
# Typhoon's 15.96 m, its span drawn in to 10.95 m. In metres, x right, y forward, the nose tip at y
# 0 and z 0, the wheels `TYPHOON_LIFT` below it (the source's `typhoon_frame` "lift").
TYPHOON_BLEND = os.path.join(ROOT, "assets-src", "blend", "typhoon.blend")
TYPHOON_GREY = Ramp(227, 233)
TYPHOON_MID = Ramp(231, 237)
TYPHOON_PAINTS = {232: TYPHOON_GREY, 226: TYPHOON_MID, 235: DARK, 239: BLACK, 144: CANOPY, 145: CANOPY, 13: FLAME}
TYPHOON_LIFT = 2.3018
# The afterburner plume's length behind each nozzle (m).
TYPHOON_PLUME = 3.8
# The nozzles' inner radius at their exits (m; src/aircraft.rs `TYPHOON.nozzle_radius`).
TYPHOON_NOZZLE = 0.25


def typhoon():
    def load(name):
        return modelled(TYPHOON_BLEND, name, TYPHOON_PAINTS)
    g = load("typhoon_body")
    gear = load("typhoon_gear")
    # The engines' glowing turbine discs up inside the nozzles (the source paints them FLAME): on
    # each one's axis a plume out of the nozzle's exit (the tail's aftmost point), as `flame`'s.
    fl = Geo()
    tail = min(p.y for pts, _ in g.faces for p in pts)
    for sx in (-1, 1):
        face_pts = [p for pts, paint in g.faces if paint == FLAME for p in pts if p.x * sx > 0]
        c = sum(face_pts, Vector()) / len(face_pts)
        fl.add(frustum((c.x, tail + 0.3, c.z), (c.x, tail - TYPHOON_PLUME, c.z), TYPHOON_NOZZLE * 0.85, 0.06,
                       FLAME, n=8, r0b=TYPHOON_NOZZLE * 0.85, r1b=0.04))
    # The nav lights on the wingtip pods' fronts.
    span = max(p.x for pts, _ in g.faces for p in pts)
    tips = [p for pts, _ in g.faces for p in pts if p.x > span - 0.03]
    front = max(p.y for p in tips)
    tip = Vector((span, front, sum(p.z for p in tips) / len(tips)))
    # The stations (src/loadout.rs TYPHOON_STATIONS), left to right: the outer and the second
    # wing pylons with launcher rails (the air-to-air missiles), the third and the inner (wet)
    # wing pylons, the fuselage stations front and rear (the missiles semi-recessed in the real
    # one, here on short adapters so their fins clear the fuselage), the centreline pylon.
    stations = [Station(0.30, chord=1.3, w=0.05, rail=RailPylon(TYPHOON_GREY, aft=1.0)),
                Station(0.34, chord=1.5, w=0.05, rail=RailPylon(TYPHOON_GREY, aft=1.0)),
                Station(0.40, chord=1.8), Station(0.42, chord=2.0), Station(0.15, chord=1.0, w=0.05),
                Station(0.15, chord=1.0, w=0.05)]
    # The centreline pylon deep enough that its tank clears the main gear's middle doors.
    stations = stations + [Station(0.55, chord=1.4)] + stations[::-1]
    return Craft(g, (-tip.x, tip.y, tip.z), (tip.x, tip.y, tip.z), flames=fl, gear=gear,
                 stations=("TYPHOON_STATIONS", stations, TYPHOON_GREY))


# The F/A-18E Super Hornet from its three-view (18.31 m long, 13.62 m span over the wingtip
# rails, 4.88 m high; the plan view 37.47 px/m, the side 39.65, the front 48.5): points as (x,
# s m aft of the nose, z), z 0 the nose tip's height (1.80 m above the ground).
# Round-nosed, its LEXes running from the windscreen out to the wings' leading edges, the raked
# intakes under them, the trapezoid wings with their dogtooth, the canted fins on the nacelles.
FA18E_NOSE = 9.155
FA18E_GREY = Ramp(230, 236)
FA18E_GROUND = -1.80
# Fuselage rings, right half from the spine round to the keel: (s, nine (x, z) points: the top,
# the canopy's sill or the deck's edge, the shoulder, the chine or the LEX's edge, back in under
# the LEX, the flank, the lower flank, the bottom corner, the keel). Under the LEX the flank is
# narrow as far as the intake trunks; from s 9.65 it is the trunks' outer wall.
FA18E_BODY = [
    (0.00, [(0.0, 0.0)] * 9),
    (0.25, "round", 0.13, -0.17, 0.15, -0.02),
    (0.60, "round", 0.29, -0.25, 0.29, 0.00),
    (1.10, "round", 0.44, -0.30, 0.38, 0.02),
    (1.70, "round", 0.60, -0.33, 0.44, 0.06),
    (2.40, "round", 0.76, -0.36, 0.47, 0.12),
    (3.00, [(0.0, 0.88), (0.30, 0.85), (0.45, 0.70), (0.49, 0.42), (0.49, 0.32), (0.48, 0.05), (0.45, -0.20),
            (0.33, -0.36), (0.0, -0.39)]),
    (3.50, [(0.0, 0.94), (0.46, 0.95), (0.50, 0.76), (0.51, 0.52), (0.51, 0.44), (0.50, 0.10), (0.47, -0.21),
            (0.35, -0.38), (0.0, -0.41)]),
    (4.35, [(0.0, 0.95), (0.47, 0.96), (0.52, 0.82), (0.55, 0.64), (0.53, 0.58), (0.52, 0.15), (0.49, -0.22),
            (0.36, -0.40), (0.0, -0.43)]),
    (4.90, [(0.0, 0.96), (0.47, 0.97), (0.60, 0.85), (0.81, 0.69), (0.56, 0.61), (0.54, 0.15), (0.51, -0.23),
            (0.38, -0.42), (0.0, -0.45)]),
    (5.95, [(0.0, 0.97), (0.47, 0.98), (0.75, 0.87), (1.35, 0.73), (0.60, 0.65), (0.58, 0.15), (0.55, -0.26),
            (0.40, -0.46), (0.0, -0.48)]),
    (7.02, [(0.0, 0.97), (0.47, 0.96), (0.85, 0.86), (1.64, 0.70), (0.63, 0.64), (0.60, 0.20), (0.58, -0.30),
            (0.42, -0.52), (0.0, -0.54)]),
    (8.09, [(0.0, 0.95), (0.47, 0.94), (0.95, 0.85), (1.88, 0.62), (0.66, 0.60), (0.62, 0.25), (0.60, -0.35),
            (0.45, -0.56), (0.0, -0.57)]),
    (8.60, [(0.0, 0.94), (0.47, 0.93), (1.00, 0.84), (1.93, 0.56), (0.85, 0.56), (0.80, 0.30), (0.60, -0.38),
            (0.46, -0.58), (0.0, -0.58)]),
    (9.07, [(0.0, 0.93), (0.47, 0.92), (1.05, 0.84), (1.96, 0.50), (1.05, 0.52), (1.00, 0.32), (0.60, -0.40),
            (0.46, -0.58), (0.0, -0.59)]),
    (9.60, [(0.0, 0.92), (0.47, 0.91), (1.05, 0.84), (1.60, 0.52), (1.38, 0.47), (1.30, 0.33), (0.60, -0.42),
            (0.47, -0.60), (0.0, -0.61)]),
    (9.65, [(0.0, 0.92), (0.47, 0.91), (1.05, 0.84), (1.42, 0.62), (1.42, 0.45), (1.36, 0.32), (1.22, -0.55),
            (0.75, -0.62), (0.0, -0.62)]),
    (11.00, [(0.0, 0.90), (0.47, 0.89), (1.05, 0.84), (1.42, 0.66), (1.42, 0.48), (1.38, 0.30), (1.25, -0.55),
             (0.78, -0.63), (0.0, -0.63)]),
    (12.50, [(0.0, 0.86), (0.45, 0.86), (1.03, 0.83), (1.38, 0.68), (1.40, 0.50), (1.36, 0.28), (1.22, -0.52),
             (0.76, -0.61), (0.0, -0.61)]),
    (13.45, [(0.0, 0.84), (0.45, 0.84), (1.00, 0.82), (1.25, 0.70), (1.30, 0.50), (1.28, 0.25), (1.15, -0.45),
             (0.72, -0.58), (0.0, -0.59)]),
    (14.60, [(0.0, 0.80), (0.40, 0.80), (0.88, 0.79), (1.02, 0.70), (1.05, 0.52), (1.04, 0.25), (0.95, -0.30),
             (0.62, -0.52), (0.0, -0.54)]),
    (15.60, [(0.0, 0.74), (0.35, 0.74), (0.85, 0.74), (0.98, 0.66), (1.01, 0.45), (1.00, 0.24), (0.92, -0.15),
             (0.62, -0.38), (0.0, -0.36)]),
    (16.40, [(0.0, 0.62), (0.35, 0.68), (0.62, 0.69), (0.85, 0.58), (0.97, 0.40), (0.99, 0.24), (0.90, -0.04),
             (0.58, -0.20), (0.0, -0.12)]),
]
# The canopy: (s, sill z, half width at the sill, top), the windscreen's bow at s 4.44; the spine
# behind it (s, foot z, half width, top) running back between the fins.
FA18E_CANOPY = [(3.20, 0.93, 0.28, 0.95), (3.60, 0.95, 0.41, 1.12), (4.00, 0.96, 0.45, 1.30), (4.44, 0.97, 0.46, 1.49),
                (4.90, 0.98, 0.46, 1.59), (5.30, 0.99, 0.45, 1.57), (5.70, 1.00, 0.44, 1.53), (6.10, 1.00, 0.43, 1.47),
                (6.40, 1.00, 0.43, 1.42)]
FA18E_GLASS = [(0.0, 1.0), (0.25, 0.99), (0.45, 0.95), (0.62, 0.86), (0.76, 0.74), (0.87, 0.58), (0.95, 0.35), (1.0, 0.0)]
# The spine starts on the glass' last ring with the glass' section, so the canopy flows into it.
FA18E_SPINE = [(6.40, 1.00, 0.43, 1.42), (6.80, 0.98, 0.45, 1.34), (7.30, 0.95, 0.46, 1.30), (7.70, 0.93, 0.47, 1.29),
               (9.00, 0.89, 0.45, 1.25), (10.50, 0.87, 0.40, 1.19), (11.80, 0.85, 0.36, 1.10), (12.80, 0.83, 0.33, 1.03),
               (14.00, 0.79, 0.28, 0.90), (15.00, 0.73, 0.22, 0.80), (15.90, 0.70, 0.10, 0.73)]
# The intakes' mouths, raked back from the top lip (s 8.2) to the bottom lip (s 9.5): corners
# (x, z) top inner, top outer, bottom outer, bottom inner; the trunk behind them to s 9.65.
FA18E_MOUTH = [(0.58, 0.30), (1.36, 0.33), (1.22, -0.58), (0.50, -0.60)]
FA18E_LIP_S = (8.20, 9.50)
FA18E_TRUNK_S = 9.65
FA18E_TIP_X = 6.78
# The wing's chord plane at the tip.
FA18E_TIP_Z = 0.38
# The F/A-18E's stations 1 to 11 (src/loadout.rs `FA18E_STATIONS`): the wingtip rails, the
# deep wing pylons, the outer ones shorter, the nacelle stations' launchers under the intake
# trunks, the centreline pylon.
FA18E_STATIONS = [Station(0.0, top=FA18E_TIP_Z, edge=True), Station(0.30, chord=1.5), Station(0.42, chord=1.8), Station(0.42, chord=1.9),
                  Station(0.07, chord=1.3, w=0.05)]
FA18E_STATIONS = FA18E_STATIONS + [Station(0.14, chord=1.6)] + FA18E_STATIONS[::-1]
# The EA-18G Growler's: the same without the wingtips (its ALQ-218 receivers' pods are there).
EA18G_STATIONS = FA18E_STATIONS[1:-1]
# The Growler's two-seat canopy (the F model's): the front cockpit's glass as the E's to s 5.30,
# then on over the electronic warfare officer's seat to s 8.00, the spine from there with the
# glass' last section, rejoining the E's at s 10.50.
EA18G_CANOPY = FA18E_CANOPY[:6] + [(5.70, 1.00, 0.45, 1.57), (6.20, 1.00, 0.45, 1.57), (6.70, 0.99, 0.45, 1.56),
                                   (7.20, 0.97, 0.45, 1.51), (7.70, 0.95, 0.46, 1.43), (8.00, 0.94, 0.46, 1.37)]
EA18G_SPINE = [(8.00, 0.94, 0.46, 1.37), (8.50, 0.92, 0.46, 1.31), (9.00, 0.89, 0.45, 1.25)] + FA18E_SPINE[5:]


def fa18e_p(x, s, z):
    return Vector((x, FA18E_NOSE - s, z))


def fa18e_ring(s, *spec):
    if spec[0] == "round":
        top, bottom, hw, zc = spec[1:]
        right = []
        for a in (90, 66, 42, 14, 0, -24, -48, -70, -90):
            r = math.radians(a)
            c, sn = math.cos(r), math.sin(r)
            h = top - zc if sn > 0 else zc - bottom
            right.append((hw * abs(c) ** (2 / 2.3), zc + math.copysign(abs(sn) ** (2 / 2.3), sn) * h))
    else:
        right = spec[0]
    left = [(-x, z) for x, z in reversed(right[1:-1])]
    return [fa18e_p(x, s, z) for x, z in right + left]


def fa18e_glass(s, sill, hw, top):
    right = [(hw * w, sill + (top - sill) * t) for t, w in FA18E_GLASS]
    left = [(-x, z) for x, z in reversed(right[:-1])]
    return [fa18e_p(x, s, z) for x, z in right + left]


def fa18e_panel(sections, paint):
    """A wing from streamwise sections (x, s of the leading edge, s of the trailing edge, z,
    thickness), its ridge at 35% of the chord."""
    rings = []
    for x, le, te, z, t in sections:
        mid = le + 0.35 * (te - le)
        d = Vector((0, 0, t / 2))
        rings.append([fa18e_p(x, le, z), fa18e_p(x, mid, z) + d, fa18e_p(x, te, z), fa18e_p(x, mid, z) - d])
    return tube(rings, paint)


def fa18e_mouth_at(z):
    """s of the raked mouth at height z."""
    (_, zt), (_, zb) = FA18E_MOUTH[1], FA18E_MOUTH[2]
    s0, s1 = FA18E_LIP_S
    return s0 + (zt - z) / (zt - zb) * (s1 - s0)


def fa18e(growler=False):
    """The F/A-18E Super Hornet; `growler`: the EA-18G, the two-seat F's canopy and the ALQ-218
    receivers' pods on the wingtips instead of the Sidewinder rails."""
    canopy, spine = (EA18G_CANOPY, EA18G_SPINE) if growler else (FA18E_CANOPY, FA18E_SPINE)
    rings = [fa18e_ring(s, *spec) if spec[0] == "round" else fa18e_ring(s, spec[0]) for s, *spec in FA18E_BODY]
    g = Geo().add(tube(rings, FA18E_GREY, cap1=False, wound=True))
    g.face(rings[-1], DARK, fa18e_p(0, 15.0, 0.2))
    g.add(tube([fa18e_glass(*r) for r in canopy], CANOPY, cap1=False))
    # The windscreen's bow and the canopy's frame along the sills (the two-seater's bow between
    # its cockpits too).
    bows = [(4.44, 0.97, 0.47, 1.50)] + ([(6.45, 1.00, 0.46, 1.58)] if growler else [])
    for b in bows:
        bow = [p + Vector((0, 0, 0.012)) for p in fa18e_glass(*b)]
        g.add(tube([bow, [p - Vector((0, 0.06, 0)) for p in bow]], DARK, cap0=False, cap1=False))
    g.add(tube([fa18e_glass(*r) for r in spine], FA18E_GREY, cap0=False))
    # The glass and the spine stand open-bottomed on the deck a centimetre or two above it in
    # places: a grey skirt from their sills down into the fuselage closes the slit.
    sills = canopy + spine[1:]
    for sx in (-1, 1):
        edge = [(fa18e_p(sx * hw, s, sill), fa18e_p(sx * hw, s, sill - 0.10)) for s, sill, hw, _ in sills]
        for (a, b), (c, d) in zip(edge, edge[1:]):
            g.face([a, c, d, b], FA18E_GREY, Vector((0, 0.5 * (a.y + c.y), a.z)))
    # The intakes: the trunks' walls from the raked lips back into the fuselage's wide rings,
    # grey outside, dark inside, the mouth a black plane just inside the lips.
    for sx in (-1, 1):
        def corner(k, s=None):
            x, z = FA18E_MOUTH[k]
            return fa18e_p(sx * x, fa18e_mouth_at(z) if s is None else s, z)
        lip = [corner(k) for k in range(4)]
        aft = [corner(k, FA18E_TRUNK_S) for k in range(4)]
        inside = fa18e_p(sx * 0.93, 9.3, -0.12)
        for a, b in ((0, 1), (1, 2), (2, 3), (3, 0)):
            wall = [lip[a], lip[b], aft[b], aft[a]]
            g.face(wall, FA18E_GREY if (a, b) != (3, 0) else DARK, inside)
            g.face(wall, DARK, sum(wall, Vector()) / 2 - inside)
        back = Vector((0, -0.05, 0))
        g.face([p + back for p in lip], BLACK, inside - Vector((0, 3.0, 0)))
    # Wings (a dogtooth at the fold), stabilators, the fins canted out 20 degrees.
    g.add(mirror(fa18e_panel([(1.00, 9.30, 13.46, 0.47, 0.26), (1.96, 9.07, 13.42, 0.45, 0.24),
                              (4.86, 10.47, 13.31, 0.42, 0.13), (4.87, 10.39, 13.31, 0.42, 0.13),
                              (6.55, 11.29, 13.21, 0.38, 0.06)], FA18E_GREY)))
    g.add(mirror(fa18e_panel([(0.80, 13.86, 16.92, 0.20, 0.14), (3.21, 16.36, 18.17, 0.20, 0.06),
                              (3.72, 16.87, 17.96, 0.20, 0.03)], FA18E_GREY)))
    g.add(wing(tuple(fa18e_p(0.98, 12.76, 0.70)), 2.78, tuple(fa18e_p(1.90, 14.83, 3.13)), 1.24, FA18E_GREY,
               t=0.05, vertical=True))
    # The wingtip launchers: a rail on the tip's edge, the Sidewinder on its side against it
    # (its axis at x `FA18E_TIP_X`, level with the wing). The Growler's: a fairing off the
    # tip's edge carrying the ALQ-218 pods, long round pods with dark radomes fore and aft.
    for sx in (-1, 1):
        def box(xa, xb, s0, s1, z0, z1, paint):
            x0, x1 = sorted((sx * xa, sx * xb))
            g.add(block(x0, x1, FA18E_NOSE - s1, FA18E_NOSE - s0, z0, z1, paint))
        if growler:
            box(6.50, FA18E_TIP_X, 11.40, 13.21, 0.35, 0.41, FA18E_GREY)
            x = sx * (FA18E_TIP_X - 0.02)
            # A round body with blunt ends: each slopes in a little to a flat cap (the user's
            # reference photo), two small blades on top.
            g.add(frustum(tuple(fa18e_p(x, 9.95, 0.36)), tuple(fa18e_p(x, 13.65, 0.36)), 0.17, 0.17,
                          FA18E_GREY, n=12, caps=False))
            g.add(frustum(tuple(fa18e_p(x, 9.80, 0.36)), tuple(fa18e_p(x, 9.95, 0.36)), 0.115, 0.17,
                          FA18E_GREY, n=12))
            g.add(frustum(tuple(fa18e_p(x, 13.65, 0.36)), tuple(fa18e_p(x, 13.80, 0.36)), 0.17, 0.115,
                          FA18E_GREY, n=12))
            for s_ in (10.55, 12.85):
                g.add(block(x - 0.012, x + 0.012, FA18E_NOSE - s_ - 0.22, FA18E_NOSE - s_, 0.52, 0.64,
                            FA18E_GREY, taper_y=0.12))
        else:
            g.add(tip_rail(sx, 6.50, FA18E_TIP_X, FA18E_NOSE - 10.27, FA18E_NOSE - 13.21, FA18E_TIP_Z, FA18E_GREY))
    if growler:
        # The blade antennas along the spine and under the nose.
        for s_, z in ((9.6, 1.24), (11.2, 1.13)):
            g.add(block(-0.015, 0.015, FA18E_NOSE - s_ - 0.35, FA18E_NOSE - s_, z, z + 0.28, FA18E_GREY,
                        taper_y=0.25))
    # The nozzles: petals round the hot exit.
    for sx in (-1, 1):
        g.add(frustum(tuple(fa18e_p(sx * 0.55, 16.20, 0.24)), tuple(fa18e_p(sx * 0.55, 17.30, 0.24)), 0.44, 0.39, DARK,
                      n=12, caps=False))
        g.face([fa18e_p(sx * 0.55 + 0.33 * math.cos(a), 17.15, 0.24 + 0.33 * math.sin(a))
                for a in (2 * math.pi * k / 12 for k in range(12))], FLAME, fa18e_p(sx * 0.55, 15.0, 0.24))
    fl = Geo()
    for sx in (-1, 1):
        fl.add(flame(sx * 0.55, FA18E_NOSE - 17.4, 0.24, 0.38, 3.2))
    # The navigation lights at the launch rails' front ends, ahead of the wingtip.
    tip = lambda sx: (sx * (FA18E_TIP_X - TIP_RAIL_INSET - 0.02), FA18E_NOSE - 10.20, FA18E_TIP_Z)
    fin = lambda sx: (sx * 1.90, FA18E_NOSE - 15.9, 3.13)
    stations = ("EA18G_STATIONS", EA18G_STATIONS, FA18E_GREY) if growler else (
        "FA18E_STATIONS", FA18E_STATIONS, FA18E_GREY)
    if growler:
        tip = lambda sx: (sx * (FA18E_TIP_X - 0.02), FA18E_NOSE - 11.5, 0.55)
    return Craft(g, tip(-1), tip(1), [fin(-1), fin(1)], fl, gear=fa18e_gear(), stations=stations)


def fa18e_gear():
    """The gear down: the nose leg with its twin wheels and launch bar, the main legs from the
    trunks' sides out to the wheels, their doors."""
    g = Geo()
    r = 0.28
    axle = fa18e_p(0, 5.52, FA18E_GROUND + r)
    for x in (-0.14, 0.14):
        g.add(mklib.wheel((x, axle.y, axle.z), r, 0.15, BLACK, n=8))
    g.add(frustum(tuple(fa18e_p(0, 5.75, -0.43)), tuple(axle + Vector((0, 0, 0.08))), 0.08, 0.07, GREY_L, n=5))
    g.add(frustum(tuple(fa18e_p(0, 6.30, -0.45)), tuple(fa18e_p(0, 5.70, -1.05)), 0.04, 0.04, GREY_L, n=4))
    g.add(frustum(tuple(axle + Vector((0, 0.05, 0.12))), tuple(fa18e_p(0, 4.90, -1.62)), 0.03, 0.03, GREY_L, n=4))
    for sx in (-1, 1):
        g.face2([fa18e_p(sx * 0.30, 4.70, -0.44), fa18e_p(sx * 0.30, 5.90, -0.45), fa18e_p(sx * 0.32, 5.90, -0.85),
                 fa18e_p(sx * 0.32, 4.70, -0.84)], FA18E_GREY)
    r = 0.34
    for sx in (-1, 1):
        axle = fa18e_p(sx * 1.62, 11.25, FA18E_GROUND + r)
        g.add(mklib.wheel(tuple(axle), r, 0.24, BLACK, n=8))
        g.add(frustum(tuple(fa18e_p(sx * 1.25, 11.0, -0.40)), tuple(axle + Vector((-sx * 0.15, 0, 0.12))), 0.09, 0.08,
                      GREY_L, n=5))
        g.add(frustum(tuple(fa18e_p(sx * 1.10, 10.3, -0.55)), tuple(axle + Vector((-sx * 0.15, 0, 0.35))), 0.045, 0.045,
                      GREY_L, n=4))
        g.face2([fa18e_p(sx * 1.32, 10.4, -0.45), fa18e_p(sx * 1.32, 11.8, -0.45), fa18e_p(sx * 1.40, 11.8, -1.05),
                 fa18e_p(sx * 1.40, 10.4, -1.05)], FA18E_GREY)
    return g

# ---------------------------------------------------------------------------------------------
# Transports, bombers, helicopter


def to_centre(root, root_chord, tip, tip_chord):
    """A wing panel's root (its leading-edge point and chord) carried on along the panel's edges to
    the centreline: a high wing runs through the top of its fuselage, whose skin up there is
    well inboard of the fuselage's widest."""
    t = root[0] / (tip[0] - root[0])
    le = [a - (b - a) * t for a, b in zip(root, tip)]
    return (0.0, le[1], le[2]), root_chord - (tip_chord - root_chord) * t


def high_wing_transport(L, span, engines, t_tail=True, paint=GREY_L, z_wing=2.0):
    k = L / 46.6
    r = 2.0 * k * 1.15
    g = loft([(L / 2, -0.2 * k, 0, 0), (L / 2 - 1.0 * k, -0.1, r * 0.6, r * 0.6), (L / 2 - 4 * k, 0, r, r * 1.05),
              (-L * 0.2, 0, r, r * 1.05), (-L * 0.38, 0.6 * k, r * 0.6, r * 0.7), (-L / 2 + 2 * k, 1.4 * k, r * 0.25, r * 0.35)],
             paint, n=10, power=2.2)
    g.add(loft([(L / 2 - 2.0 * k, r * 0.55, 0.05, 0.05), (L / 2 - 2.8 * k, r * 0.78, r * 0.7, 0.4 * k),
                (L / 2 - 4.5 * k, r * 0.9, r * 0.75, 0.4 * k)], CANOPY, n=6))
    zw = z_wing * k * 1.1
    wing_tip = (span / 2, -6.0 * k, zw - 1.0 * k)
    root, chord = to_centre((r * 0.9, 2.0 * k, zw), 8.0 * k, wing_tip, 2.6 * k)
    g.add(wing(root, chord, wing_tip, 2.6 * k, paint, t=0.1))
    for ex, ey in engines:
        for s in (-1, 1):
            x = s * ex * k
            g.add(nacelle(x, ey * k + 2.5 * k, ey * k - 3.5 * k, zw - 1.6 * k, 0.85 * k, paint))
            g.add(pylon(x, ey * k + 2.0 * k, ey * k - 1.5 * k, zw - 1.0 * k, zw, 0.15 * k, paint))
    if t_tail:
        g.add(wing((0, -L * 0.36, r * 0.9), 6.0 * k, (0, -L / 2 + 2.5 * k, r + 7.0 * k), 3.6 * k, paint, t=0.08, vertical=True,
                   mirror=False))
        g.add(wing((0.2, -L / 2 + 2.2 * k, r + 7.0 * k), 4.2 * k, (8.0 * k, -L / 2 - 1.0 * k, r + 6.6 * k), 2.0 * k, paint, t=0.06))
        tail = (0, -L / 2 + 1.0 * k, r + 7.2 * k)
    else:
        g.add(wing((0, -L * 0.36, r * 0.9), 6.0 * k, (0, -L / 2 + 2.0 * k, r + 6.0 * k), 3.0 * k, paint, t=0.08, vertical=True,
                   mirror=False))
        g.add(wing((0.5, -L * 0.4, r * 0.4), 5.0 * k, (8.0 * k, -L / 2, r * 0.6), 2.0 * k, paint, t=0.06))
        tail = (0, -L / 2, r + 6.0 * k)
    # main gear fairings
    for s in (-1, 1):
        g.add(loft([(3.0 * k, -r * 0.6, 0.0, 0.0), (1.0 * k, -r * 0.7, 0.6 * k, 0.6 * k), (-6.0 * k, -r * 0.7, 0.6 * k, 0.6 * k),
                    (-8.0 * k, -r * 0.6, 0.0, 0.0)], paint, n=6, x=s * r * 0.95))
    tip = (span / 2, -7.3 * k, zw - 1.0 * k)
    return g, tip, tail


def a50():
    g, tip, tail = high_wing_transport(46.6, 50.5, [(8.8, 0.2), (15.5, -4.3)])
    for y in (2.0, -2.0):
        g.add(pylon(0, y + 0.8, y - 0.8, 2.4, 5.0, 0.2))
    part = Geo().add(frustum((0, 0, 5.0), (0, 0, 5.8), 5.3, 5.3, Ramp(232, 238), 12, caps=True)).add(
        frustum((0, 0, 5.8), (0, 0, 6.6), 5.3, 5.3, GREY_L, 12, caps=True))
    return Craft(g, (-tip[0], tip[1], tip[2]), tip, [tail], part=part, pivot=True)


def an72():
    L, span = 28.1, 31.9
    k = 1.0
    r = 1.6
    g = loft([(L / 2, -0.2, 0, 0), (L / 2 - 0.8, -0.1, r * 0.6, r * 0.6), (L / 2 - 3, 0, r, r * 1.05), (-4.0, 0, r, r * 1.05),
              (-9.0, 0.7, r * 0.55, r * 0.6), (-L / 2 + 0.5, 1.6, r * 0.25, r * 0.3)], GREY_L, n=10, power=2.2)
    g.add(loft([(L / 2 - 1.6, r * 0.55, 0.05, 0.05), (L / 2 - 2.2, r * 0.8, r * 0.7, 0.35), (L / 2 - 3.6, r * 0.9, r * 0.75, 0.35)],
               CANOPY, n=6))
    # The wing on the fuselage's top, drooping to the tips.
    wing_tip = (span / 2, -0.6, r - 0.3)
    root, chord = to_centre((r * 0.9, 2.4, r + 0.05), 4.2, wing_tip, 1.8)
    g.add(wing(root, chord, wing_tip, 1.8, GREY_L, t=0.1))
    for s in (-1, 1):
        # engines on the wing and ahead of it (Coanda layout), sunk into its top
        g.add(nacelle(s * 3.2, 6.0, -1.5, r + 0.65, 0.85, GREY_L))
        g.add(loft([(-6.0, -r * 0.6, 0.0, 0.0), (-4.0, -r * 0.7, 0.5, 0.6), (2.0, -r * 0.7, 0.5, 0.6), (3.0, -r * 0.6, 0, 0)],
                   GREY_L, n=6, x=s * r * 0.95))
    g.add(wing((0, -7.0, r * 0.9), 5.0, (0, -11.5, 8.2), 3.0, GREY_L, t=0.08, vertical=True, mirror=False))
    g.add(wing((0.2, -11.3, 8.0), 3.4, (5.2, -13.6, 7.8), 1.6, GREY_L, t=0.06))
    return Craft(g, (-span / 2, -1.5, r - 0.3), (span / 2, -1.5, r - 0.3), [(-5.2, -14.6, 7.8), (5.2, -14.6, 7.8)])


# The C-5 Galaxy from its three-view (16.61 px per metre in the side and plan views; the front
# view's heights are stretched, so heights come from the side view and only its shapes are used).
# y forward from the middle (nose 37.65, tail cone 32.31 aft), z up from the fuselage's axis.
C5_GREY = Ramp(231, 237)
C5_GROUND = -5.72
C5_SEAM = 238
# The fuselage's cross-section (the front view's): (height up from the belly, half width), both
# as fractions of the station's. The points near the top are where the windscreen's posts are.
C5_SECTION = [(0.0, 0.24), (0.028, 0.47), (0.066, 0.65), (0.108, 0.77), (0.151, 0.855), (0.223, 0.94), (0.307, 1.0),
              (0.392, 0.995), (0.476, 0.985), (0.555, 0.96), (0.636, 0.925), (0.741, 0.86), (0.82, 0.78),
              (0.886, 0.68), (0.922, 0.57), (0.937, 0.51), (0.964, 0.41), (0.979, 0.33), (0.993, 0.2), (1.0, 0.11)]
# The flight deck's rounder section (the nose seen head on), blended into the fuselage's aft of the
# windscreen: the same heights as `C5_SECTION`, its half widths.
C5_NOSE_SECTION = [0.24, 0.45, 0.62, 0.76, 0.84, 0.93, 0.985, 1.0, 0.99, 0.96, 0.91, 0.79, 0.66, 0.50, 0.41, 0.37, 0.28,
                   0.21, 0.12, 0.05]
C5_NOSE_BLEND = (31.0, 26.0)
# Stations (y, top, belly, half width): the side view's outline, the plan view's widths. The tail
# cone tapers to a blunt end under the fin.
C5_BODY = [
    (37.65, -0.57, -0.57, 0.0), (37.60, -0.36, -0.80, 0.33), (37.53, -0.24, -0.96, 0.51), (37.41, -0.06, -1.14, 0.69),
    (37.17, 0.12, -1.32, 0.99), (36.93, 0.30, -1.51, 1.23), (36.57, 0.54, -1.75, 1.48), (36.21, 0.78, -1.87, 1.66),
    (35.12, 1.50, -2.35, 2.28), (34.30, 2.00, -2.62, 2.56), (33.62, 2.40, -2.83, 2.76), (33.00, 2.78, -2.98, 2.94),
    (32.10, 3.33, -3.19, 3.22), (31.30, 3.72, -3.33, 3.36), (30.60, 3.97, -3.43, 3.48), (29.10, 4.15, -3.55, 3.58),
    (21.60, 4.10, -4.09, 3.58), (19.00, 4.10, -4.15, 3.58), (-5.50, 4.10, -4.15, 3.58), (-7.00, 4.10, -3.97, 3.58),
    (-10.00, 4.27, -3.43, 3.58), (-13.00, 4.45, -2.83, 3.58), (-16.00, 4.50, -2.23, 3.57), (-17.56, 4.51, -1.87, 3.52),
    (-19.06, 4.43, -1.57, 3.38), (-20.57, 4.39, -1.20, 3.24), (-22.07, 4.27, -0.84, 2.95), (-23.58, 4.15, -0.48, 2.71),
    (-25.08, 3.97, -0.06, 2.43), (-26.59, 3.73, 0.36, 2.13), (-28.09, 3.49, 0.78, 1.79), (-29.60, 3.13, 1.26, 1.45),
    (-31.10, 2.71, 1.75, 1.00), (-31.70, 2.49, 1.99, 0.62), (-32.10, 2.33, 2.17, 0.32), (-32.31, 2.27, 2.25, 0.08),
]
# The windscreen: five panes in a band of even height round the flight deck's front, cut into the
# skin where both the front view's outlines (x, z) and the side view's (y, z) hold them.
C5_SCREEN_Z = (2.58, 3.26)
C5_SCREEN_SIDE = [(34.0, 2.3), (34.0, 3.5), (30.2, 3.5), (30.2, 2.3)]
C5_SCREEN_PANES = [((-0.375, 0.375), (-0.335, 0.335)), ((0.425, 1.025), (0.385, 0.835)), ((1.075, 1.62), (0.885, 1.19))]


def c5_windows():
    lo, hi = C5_SCREEN_Z
    out = []
    for (b0, b1), (t0, t1) in C5_SCREEN_PANES:
        for s in (1, -1) if b0 > 0 else (1,):
            front = [(s * b0, lo), (s * b1, lo), (s * t1, hi), (s * t0, hi)]
            out.append([("front", front), ("side", C5_SCREEN_SIDE)])
    return out


# The fin's root and tip: (leading edge's y, z, trailing edge's y, z), on the side view's lines; the
# fairing along its root (y, z, half width, half height), its top the side view's.
C5_FIN_ROOT = (-21.72, 4.35, -30.10, 2.90)
C5_FIN_TIP = (-27.68, 12.55, -35.65, 12.55)
C5_FIN_FAIRING = [(-19.2, 4.30, 0.05, 0.05), (-20.57, 4.25, 0.35, 0.39), (-22.07, 4.20, 0.60, 0.62),
                  (-23.58, 4.10, 0.70, 0.66), (-25.08, 3.95, 0.72, 0.69), (-26.59, 3.75, 0.70, 0.70),
                  (-28.09, 3.50, 0.60, 0.59), (-29.60, 3.10, 0.35, 0.27), (-30.00, 2.95, 0.05, 0.05)]
C5_FLAP_SLOT = 29
# The aft cargo opening: in the side view (y, z) and seen from ahead (x, z); the skin there is
# the shut ramp and petal doors (state slot 8: 0 shut, 1 moving, 2 down for an airdrop). The
# ramp hinged at the hold floor's end, its half width and length; the petal doors from the
# ramp's end aft; the tail lined inside from to.
C5_HATCH_SIDE = [(-9.6, -6.0), (-9.6, -3.05), (-24.5, 1.35), (-24.5, -6.0)]
C5_HATCH_FRONT = [(-2.85, -6.0), (2.85, -6.0), (2.85, 3.0), (-2.85, 3.0)]
C5_HATCH_Y = (-9.6, -24.5)
C5_RAMP_HINGE = (-9.8, -3.25)
C5_RAMP_HALF_WIDTH = 2.85
C5_RAMP_LENGTH = 7.0
C5_PETALS = (-16.8, -24.0)
C5_LINER = (-2.0, -32.4)
C5_HOLD_END = -4.0
C5_ANHEDRAL = math.tan(math.radians(5.2))
# The wing's plan (x out from the centreline): leading edge, flap hinge line, trailing edge.
C5_ROOT_X = 4.18


def c5_wing_z(x):
    return 3.0 - (x - C5_ROOT_X) * C5_ANHEDRAL


def c5_le(x):
    return 14.89 - (x - C5_ROOT_X) * 0.512


def c5_hinge(x):
    return 4.78 - (x - C5_ROOT_X) * 0.271


def c5_te(x):
    return 2.85 - (x - C5_ROOT_X) * 0.263


# The Fowler flaps' segments (x from, to) between the track fairings, the ailerons outboard.
C5_FLAPS = [(4.0, 8.04), (8.34, 12.07), (12.25, 15.68), (15.86, 18.87), (19.17, 21.76), (22.06, 24.59)]
# The engines: (x, intake's y, z) of the inner and outer TF39s.
C5_ENGINES = [(11.95, 15.25, -0.69), (18.70, 11.60, -1.38)]
# The main gear's bogies (axles' y fore and aft), its legs' x; the nose gear's axle.
C5_BOGIES = [(8.63, 6.83), (3.03, 1.23)]
C5_LEG_X = 3.9
C5_NOSE_GEAR = 26.81
C5_WHEEL_R = 0.55


def c5_section(y):
    """The section's (height, half width) fractions at station y: the flight deck's ahead of the
    windscreen, blending into the fuselage's aft of it."""
    a, b = C5_NOSE_BLEND
    w = min(max((y - b) / (a - b), 0.0), 1.0)
    return [(t, f + (n - f) * w) for (t, f), n in zip(C5_SECTION, C5_NOSE_SECTION)]


def c5_ring(y, top, belly, hw):
    """A fuselage ring: the belly's centre, up the right side, the top's centre, down the left."""
    h = top - belly
    right = [(f * hw, y, belly + t * h) for t, f in c5_section(y)]
    return [(0.0, y, belly)] + right + [(0.0, y, top)] + [(-x, y, z) for x, y, z in reversed(right)]


def c5_fuselage():
    """The fuselage's skin with the windscreen cut into it, and the skin over the aft cargo
    opening apart (the shut ramp and doors, `_s8v0`); the tail lined inside where the opening
    shows into it."""
    rings = [[v3(p) for p in c5_ring(*s)] for s in C5_BODY]
    windows = c5_windows()
    hatch_outline = [[("side", C5_HATCH_SIDE), ("front", C5_HATCH_FRONT)]]
    lo, hi = C5_SCREEN_Z
    g = Geo()
    hatch = Geo()
    m = len(rings[0])
    for i in range(len(rings) - 1):
        a, b = rings[i], rings[i + 1]
        mid = Vector((0, (a[0].y + b[0].y) / 2, (C5_BODY[i][1] + C5_BODY[i][2] + C5_BODY[i + 1][1] + C5_BODY[i + 1][2]) / 4))
        for k in range(m):
            k1 = (k + 1) % m
            quad = [a[k], a[k1], b[k1], b[k]]
            for t in ([quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]):
                if area(t) < 1e-7:
                    continue
                if C5_SCREEN_SIDE[2][0] <= max(p.y for p in t) and min(p.y for p in t) <= C5_SCREEN_SIDE[0][0] \
                        and max(p.z for p in t) > lo - 0.2 and min(p.z for p in t) < hi + 0.2:
                    glass, body = cut(t, windows)
                else:
                    glass, body = [], [t]
                door = []
                if C5_HATCH_Y[1] <= max(p.y for p in t) and min(p.y for p in t) <= C5_HATCH_Y[0]:
                    pieces = []
                    for piece in body:
                        d, rest = cut(piece, hatch_outline)
                        door += d
                        pieces += rest
                    body = pieces
                for piece in glass:
                    if area(piece) > 1e-6:
                        g.face(piece, CANOPY, mid)
                for piece in body:
                    if area(piece) > 1e-6:
                        g.face(piece, C5_GREY, mid)
                for piece in door:
                    if area(piece) > 1e-6:
                        hatch.face(piece, C5_GREY, mid)
                # The tail's inside, dark, where the open ramp shows into it.
                if C5_LINER[1] <= max(p.y for p in t) and min(p.y for p in t) <= C5_LINER[0]:
                    n = mklib.normal(t)
                    c = sum(t, Vector()) / 3
                    g.face(list(reversed(t)) if n.dot(c - mid) > 0 else list(t), DARK)
    return g, hatch


def c5_station(y):
    """(top, belly, half width) of the fuselage at station y."""
    for (ya, ta, ba, wa), (yb, tb, bb, wb) in zip(C5_BODY, C5_BODY[1:]):
        if yb <= y <= ya:
            u = (ya - y) / (ya - yb)
            return ta + (tb - ta) * u, ba + (bb - ba) * u, wa + (wb - wa) * u
    return C5_BODY[-1][1:]


def c5_side_z(y, x):
    """Height of the skin's lower half where it is `x` out from the centre line, at station y."""
    top, belly, hw = c5_station(y)
    section = c5_section(y)
    for (t0, f0), (t1, f1) in zip(section, section[1:]):
        if f0 * hw <= x <= f1 * hw:
            return belly + (t0 + (t1 - t0) * (x - f0 * hw) / max((f1 - f0) * hw, 1e-6)) * (top - belly)
    return belly


def c5_ramp(state):
    """The aft cargo opening's ramp and petal doors, half down (`state` 1) or down for an airdrop
    (2): the ramp hinged at the hold floor's end, the petal doors swung out at the opening's
    sides, the hold's floor and walls inside."""
    g = Geo()
    hy, hz = C5_RAMP_HINGE
    w, length, thick = C5_RAMP_HALF_WIDTH, C5_RAMP_LENGTH, 0.22
    tilt = math.radians(9.0 if state == 1 else -1.5)
    aft = Vector((0, -math.cos(tilt), math.sin(tilt)))
    up = Vector((0, math.sin(tilt), math.cos(tilt)))
    h = Vector((0, hy, hz))
    e = h + aft * length
    corners = []
    for p0 in (h, e):
        for dz in (0.0, -thick):
            corners.append(p0 + up * dz)
    a, b = corners[1], corners[3]
    top0, top1 = corners[0], corners[2]
    box = [Vector((-w, a.y, a.z)), Vector((w, a.y, a.z)), Vector((w, b.y, b.z)), Vector((-w, b.y, b.z)),
           Vector((-w, top0.y, top0.z)), Vector((w, top0.y, top0.z)), Vector((w, top1.y, top1.z)), Vector((-w, top1.y, top1.z))]
    g.add(hexa(box, C5_GREY))
    # Its treads, the toes at its end.
    for k in range(1, 7):
        p = h + aft * (length * k / 7) + up * 0.01
        g.line((-w + 0.1, p.y, p.z), (w - 0.1, p.y, p.z), BLACK)
    for s in (-1, 1):
        g.face2([(s * (w - 0.4), e.y, e.z), (s * (w - 1.0), e.y, e.z),
                 (s * (w - 1.0), e.y - 0.7, e.z - 0.15), (s * (w - 0.4), e.y - 0.7, e.z - 0.15)], GREY_D)
    # The hold's floor and walls, seen through the opening.
    fz = hz + 0.01
    g.face([(-w, hy, fz), (w, hy, fz), (w, hy + 14.0, fz), (-w, hy + 14.0, fz)], GREY_D, (0, hy + 7.0, fz - 1.0))
    # A bulkhead across the hold ahead of the opening: the empty fuselage forward of it.
    top, belly, hw = c5_station(C5_HOLD_END)
    ring_pts = c5_ring(C5_HOLD_END, top - 0.05, belly + 0.05, hw - 0.05)
    g.face(ring_pts, DARK, (0, C5_HOLD_END + 1.0, (top + belly) / 2))
    # The petal doors: hinged along the opening's sides aft of the ramp, swung out.
    swing = math.radians(45.0 if state == 1 else 80.0)
    y0, y1 = C5_PETALS
    for s in (-1, 1):
        x = s * (w + 0.05)
        p0 = Vector((x, y0, c5_side_z(y0, w)))
        p1 = Vector((x, y1, c5_side_z(y1, w)))
        span = w * 1.05
        out = Vector((s * math.sin(math.pi / 2 - swing) * 0.0 + s * (1 - math.cos(swing)) * 0.4, 0, -math.sin(swing)))
        inward = Vector((-s * math.cos(swing), 0, -math.sin(swing) * 0.15))
        q0 = p0 + (out * span) + inward * 0.0
        q1 = p1 + (out * span * 0.8)
        g.face2([p0, p1, q1, q0], C5_GREY)
    return g


def c5_skin(y, z, s):
    """The skin's point at station y, height z on side s (an interpolated ring)."""
    for (ya, ta, ba, wa), (yb, tb, bb, wb) in zip(C5_BODY, C5_BODY[1:]):
        if yb <= y <= ya:
            u = (ya - y) / (ya - yb)
            top, belly, hw = ta + (tb - ta) * u, ba + (bb - ba) * u, wa + (wb - wa) * u
            break
    t = min(max((z - belly) / (top - belly), 0.0), 1.0)
    section = c5_section(y)
    for (t0, f0), (t1, f1) in zip(section, section[1:]):
        if t0 <= t <= t1:
            f = f0 + (f1 - f0) * (t - t0) / (t1 - t0)
            break
    else:
        f = section[-1][1]
    return Vector((s * (f * hw + 0.02), y, z))


def c5_seam(g, path, s, step=0.4):
    """A seam along the skin through side view points (y, z), on side s."""
    for (ya, za), (yb, zb) in zip(path, path[1:]):
        n = max(1, math.ceil(math.hypot(yb - ya, zb - za) / step))
        for k in range(n):
            u0, u1 = k / n, (k + 1) / n
            g.line(c5_skin(ya + (yb - ya) * u0, za + (zb - za) * u0, s), c5_skin(ya + (yb - ya) * u1, za + (zb - za) * u1, s),
                   C5_SEAM)


def c5_seams():
    """The visor's seam (round the nose behind the radome, along the flight deck's sides under the
    windows, down to the belly), the crew door, the troop compartment's windows and the aft doors."""
    g = Geo()
    for s in (-1, 1):
        c5_seam(g, [(34.07, 2.09), (34.07, 1.75), (30.61, 1.75), (29.48, 2.02), (32.04, -3.07)], s)
        for y0, y1, z0, z1 in [(29.46, 28.44, -0.54, -2.32), (22.17, 21.57, 3.43, 2.29), (-5.52, -6.12, 3.37, 2.05),
                               (-5.52, -6.12, -1.14, -2.95)]:
            c5_seam(g, [(y0, z0), (y1, z0), (y1, z1), (y0, z1), (y0, z0)], s)
    # Across the top in front of the windscreen, under the belly.
    for y in (34.07, 32.04):
        top = y == 34.07
        k = [i for i, r in enumerate(C5_BODY) if r[0] < y][0]
        (ya, ta, ba, wa), (yb, tb, bb, wb) = C5_BODY[k - 1], C5_BODY[k]
        u = (ya - y) / (ya - yb)
        ring = c5_ring(y, ta + (tb - ta) * u, ba + (bb - ba) * u, wa + (wb - wa) * u)
        pts = [v3(p) for p in ring if (p[2] >= 1.75 if top else p[2] <= -3.07)]
        pts.sort(key=lambda p: p.x)
        for p0, p1 in zip(pts, pts[1:]):
            g.line(p0 + Vector((0, 0, 0.02 if top else -0.02)), p1 + Vector((0, 0, 0.02 if top else -0.02)), C5_SEAM)
    return g


def c5_flap(x0, x1, s):
    """A flap segment about its hinge: (geometry in its own frame, pivot, rotation). Its frame's x
    runs along the hinge line (inboard to outboard on the right wing, outboard to inboard on the
    left, so that a positive turn lowers both), z up."""
    c0, c1 = c5_hinge(x0) - c5_te(x0) - 0.05, c5_hinge(x1) - c5_te(x1) - 0.05
    root = Vector((x0, c5_hinge(x0) - 0.05, c5_wing_z(x0) - 0.05))
    tip = Vector((x1, c5_hinge(x1) - 0.05, c5_wing_z(x1) - 0.05))
    geo = wing(root, c0, tip, c1, C5_GREY, t=0.12, mirror=False, peak=0.2)
    pivot = (root + tip) / 2 + Vector((0, 0.35, -0.45))
    d = tip - root
    if s < 0:
        geo = geo.mirrored()
        pivot.x = -pivot.x
        d = Vector((d.x, -d.y, -d.z))
    x = d.normalized()
    z = (Vector((0, 0, 1)) - x * x.z).normalized()
    y = z.cross(x)
    rot = Matrix((x, y, z)).transposed()
    inv = rot.transposed()
    local = geo.transformed(lambda p: inv @ (p - pivot))
    return local, pivot, rot.to_quaternion()


def c5_fin_section(y_le, z_le, y_te, z_te, t):
    """A fin section from its leading to its trailing edge, `t` thick for its chord."""
    le, te = Vector((0, y_le, z_le)), Vector((0, y_te, z_te))
    mid = le + (te - le) * 0.35
    d = Vector(((te - le).length * t / 2, 0, 0))
    return [le, mid + d, te, mid - d]


def c5_engine(x, y0, z):
    g = loft([(y0, z, 1.15, 1.15), (y0 - 0.25, z, 1.30, 1.30), (y0 - 1.60, z, 1.32, 1.32), (y0 - 2.90, z, 1.12, 1.12)],
             C5_GREY, n=12, x=x)
    g.add(frustum((x, y0 + 0.01, z), (x, y0 - 0.10, z), 1.02, 1.02, BLACK, 12))
    g.add(frustum((x, y0 - 0.40, z), (x, y0 + 0.08, z), 0.36, 0.04, GREY_L, 8))
    g.add(frustum((x, y0 - 2.89, z), (x, y0 - 2.93, z), 1.08, 1.08, BLACK, 12))
    g.add(frustum((x, y0 - 2.60, z), (x, y0 - 6.40, z), 0.86, 0.60, C5_GREY, 10))
    g.add(frustum((x, y0 - 6.40, z), (x, y0 - 7.40, z), 0.45, 0.08, DARK, 8))
    # The pylon from the nacelle's top up into the wing, its leading edge raked.
    zw = c5_wing_z(x) - 0.1
    w = 0.28
    g.add(hexa([(x - w, y0 - 0.6, z + 1.0), (x + w, y0 - 0.6, z + 1.0), (x + w, y0 - 5.6, z + 0.5),
                (x - w, y0 - 5.6, z + 0.5), (x - w, c5_le(x) - 0.4, zw), (x + w, c5_le(x) - 0.4, zw),
                (x + w, y0 - 6.2, zw), (x - w, y0 - 6.2, zw)], C5_GREY))
    return g


def c5_gear():
    """The gear down: the nose gear's four wheels in a row under twin legs, each main leg's
    bogie under the sponsons, two wheels on its front axle and four on its rear one."""
    g = Geo()
    r = C5_WHEEL_R
    az = C5_GROUND + r
    y = C5_NOSE_GEAR
    for x in (-1.15, -0.35, 0.35, 1.15):
        g.add(mklib.wheel((x, y, az), r, 0.40, BLACK, n=10))
    g.add(frustum((-1.4, y, az), (1.4, y, az), 0.08, 0.08, GREY_L, 6))
    for x in (-0.75, 0.75):
        g.add(frustum((x, y + 0.1, -3.95), (x, y, az + 0.05), 0.14, 0.12, GREY_L, 6))
    for s in (-1, 1):
        g.face2([(s * 1.35, y + 1.6, -4.0), (s * 1.35, y - 1.6, -4.0), (s * 1.40, y - 1.6, -4.9), (s * 1.40, y + 1.6, -4.9)],
                C5_GREY)
    for s in (-1, 1):
        for fwd, aft in C5_BOGIES:
            yc = (fwd + aft) / 2
            g.add(frustum((s * C5_LEG_X, yc, -3.9), (s * C5_LEG_X, yc, az + 0.15), 0.20, 0.17, GREY_L, 6))
            g.add(frustum((s * C5_LEG_X, fwd + 0.2, az + 0.05), (s * C5_LEG_X, aft - 0.2, az + 0.05), 0.13, 0.13, GREY_L, 6))
            g.add(frustum((s * 3.2, fwd, az), (s * 4.6, fwd, az), 0.08, 0.08, GREY_L, 6))
            g.add(frustum((s * 2.3, aft, az), (s * 5.5, aft, az), 0.08, 0.08, GREY_L, 6))
            for x in (3.45, 4.40):
                g.add(mklib.wheel((s * x, fwd, az), r, 0.42, BLACK, n=10))
            for x in (2.50, 3.45, 4.40, 5.30):
                g.add(mklib.wheel((s * x, aft, az), r, 0.42, BLACK, n=10))
            # The leg's doors folded down beside it.
            d = s * 4.45
            g.face2([(d, fwd + 0.9, -3.7), (d, aft - 0.9, -3.7), (d + s * 0.05, aft - 0.9, -4.6),
                     (d + s * 0.05, fwd + 0.9, -4.6)], C5_GREY)
    return g


def c5():
    g, hatch = c5_fuselage()
    p = C5_GREY
    # The main gear's sponsons, the nose gear's blister under the flight deck.
    for s in (-1, 1):
        g.add(loft([(14.95, -2.6, 0.1, 0.1), (14.6, -2.6, 0.55, 0.75), (14.0, -2.6, 0.85, 1.15), (13.0, -2.6, 1.1, 1.5),
                    (11.5, -2.6, 1.3, 1.75), (-1.5, -2.6, 1.3, 1.75), (-3.0, -2.6, 1.15, 1.6), (-4.6, -2.6, 0.8, 1.15),
                    (-5.5, -2.6, 0.4, 0.6), (-5.82, -2.6, 0.1, 0.1)], p, n=10, power=2.5, x=s * 3.1))
    g.add(loft([(29.4, -3.6, 0.1, 0.1), (28.5, -3.75, 1.2, 0.5), (23.0, -3.8, 1.3, 0.5), (21.4, -3.9, 0.1, 0.1)], p, n=8))
    # The high swept wing with its anhedral: ahead of the flaps' hinge line inboard, the whole
    # chord outboard over the ailerons, the rounded tips.
    x0, x1 = 1.5, C5_FLAPS[-1][1]
    g.add(wing((x0, c5_le(x0), c5_wing_z(x0)), c5_le(x0) - c5_hinge(x0), (x1, c5_le(x1), c5_wing_z(x1)),
               c5_le(x1) - c5_hinge(x1), p, t=0.12, t_tip=0.13))
    tips = [(x1, c5_le(x1), c5_te(x1)), (31.8, 0.74, -4.41), (32.9, -0.3, -4.70), (33.6, -1.4, -4.85), (34.0, -2.8, -4.95)]
    for (xa, la, ta), (xb, lb, tb) in zip(tips, tips[1:]):
        g.add(wing((xa, la, c5_wing_z(xa)), la - ta, (xb, lb, c5_wing_z(xb)), lb - tb, p, t=0.10))
    # The flap tracks' canoe fairings under the wing, between the flaps.
    for a, b in zip(C5_FLAPS, C5_FLAPS[1:]):
        x = (a[1] + b[0]) / 2
        z = c5_wing_z(x) - 0.35
        for sx in (x, -x):
            g.add(loft([(c5_hinge(x) + 1.0, z + 0.2, 0.05, 0.05), (c5_hinge(x) - 0.3, z, 0.30, 0.33),
                        (c5_te(x) - 1.0, z, 0.28, 0.30), (c5_te(x) - 2.4, z + 0.1, 0.15, 0.16),
                        (c5_te(x) - 2.8, z + 0.15, 0.03, 0.03)], p, n=6, x=sx))
    for x, y0, z in C5_ENGINES:
        e = c5_engine(x, y0, z)
        g.add(e).add(e.mirrored())
    # The T-tail: the dorsal fairing along the fin's root, the swept fin (its root sloping down
    # the tail cone's top, sunk into the fairing and the skin), the bullet on its top carrying the
    # tailplane.
    g.add(loft(C5_FIN_FAIRING, p, n=10))
    g.add(tube([c5_fin_section(*C5_FIN_ROOT, 0.11), c5_fin_section(*C5_FIN_TIP, 0.08)], p))
    g.add(loft([(-25.4, 13.2, 0.05, 0.05), (-26.5, 13.2, 0.55, 0.6), (-28.5, 13.2, 0.85, 0.9), (-34.0, 13.15, 0.85, 0.85),
                (-36.6, 13.05, 0.5, 0.45), (-37.73, 13.0, 0.05, 0.05)], p, n=10))
    stab = [(0.7, -28.45, 13.0, 6.35), (9.54, -33.27, 12.25, 3.0), (10.4, -34.3, 12.17, 1.8)]
    for (xa, ya, za, ca), (xb, yb, zb, cb) in zip(stab, stab[1:]):
        g.add(wing((xa, ya, za), ca, (xb, yb, zb), cb, p, t=0.09))
    parts = []
    for a, b in C5_FLAPS:
        for s in (1, -1):
            geo, pivot, rot = c5_flap(a, b, s)
            parts.append((geo, pivot, C5_FLAP_SLOT, 1, rot))
    g.add(c5_seams())
    tip = (34.0, -3.6, c5_wing_z(34.0))
    groups = [(((8, 0),), hatch), (((8, 1),), c5_ramp(1)), (((8, 2),), c5_ramp(2))]
    return Craft(g, (-tip[0], tip[1], tip[2]), tip, [(0, -37.8, 13.0)], gear=c5_gear(), parts=parts,
                 groups=groups)


def c130():
    """The AC-130 gunship (c130.py), its four propellers parts on the rotor slot 17."""
    body, gear, parts = c130mod.build()
    red, green, white = c130mod.nav_tips()
    return Craft(body, red, green, white, gear=gear, parts=parts)


def tu95():
    L, span = 46.2, 50.1
    r = 1.45
    p = GREY_L
    g = loft([(L / 2, 0.0, 0, 0), (L / 2 - 1.2, 0.0, 0.8, 0.8), (L / 2 - 4, 0.1, r, r), (-L * 0.3, 0.1, r, r),
              (-L / 2 + 3.0, 0.4, r * 0.55, r * 0.55), (-L / 2, 0.6, 0.3, 0.35)], p, n=8)
    g.add(loft([(L / 2 - 2.4, r * 0.55, 0.05, 0.05), (L / 2 - 3.2, r * 0.85, r * 0.7, 0.35), (L / 2 - 5.0, r * 0.95, r * 0.7, 0.35)],
               CANOPY, n=6))
    g.add(frustum((0, L / 2 - 0.2, 0.3), (0, L / 2 + 1.4, 0.3), 0.06, 0.04, BLACK, 4))
    g.add(wing((r * 0.9, 1.5, -0.2), 7.0, (span / 2, -14.0, 1.4), 2.4, p, t=0.1))

    def le(x):
        t = (x - r * 0.9) / (span / 2 - r * 0.9)
        return 1.5 + t * (-14.0 - 1.5), -0.2 + t * 1.6

    for ex in (6.8, 13.6):
        for s in (-1, 1):
            y, z = le(ex)
            x = s * ex
            g.add(loft([(y + 1.6, z - 0.1, 0.25, 0.25), (y + 1.0, z - 0.1, 0.75, 0.75), (y - 3.0, z, 0.75, 0.8),
                        (y - 6.0, z + 0.1, 0.25, 0.3)], p, n=8, x=x))
            g.add(frustum((x, y + 1.6, z - 0.1), (x, y + 2.6, z - 0.1), 0.25, 0.02, GREY_D, 6))
            # contra-rotating propellers: two four-blade discs
            for py, rot in ((y + 1.45, 0.0), (y + 1.05, 0.785)):
                for b in range(4):
                    a = rot + b * 1.5708
                    dx, dz = math.cos(a), math.sin(a)
                    g.face2([(x + dx * 0.25 - dz * 0.12, py, z - 0.1 + dz * 0.25 + dx * 0.12),
                            (x + dx * 2.8 - dz * 0.15, py, z - 0.1 + dz * 2.8 + dx * 0.15),
                            (x + dx * 2.8 + dz * 0.15, py, z - 0.1 + dz * 2.8 - dx * 0.15),
                            (x + dx * 0.25 + dz * 0.12, py, z - 0.1 + dz * 0.25 - dx * 0.12)], GREY_D)
    g.add(wing((0, -L / 2 + 9.0, r * 0.9), 7.0, (0, -L / 2 + 1.5, r + 8.0), 3.0, p, t=0.08, vertical=True, mirror=False))
    g.add(wing((0.4, -L / 2 + 7.0, 0.6), 5.4, (7.2, -L / 2 + 0.8, 0.6), 2.2, p, t=0.07))
    return Craft(g, (-span / 2, -15.3, 1.4), (span / 2, -15.3, 1.4), [(0, -L / 2 + 0.3, r + 8.0)])


# ---------------------------------------------------------------------------------------------
# Stores and the wreck (each a `Store`: the body and an optional motor flame)


class Store:
    def __init__(self, body, flame=None):
        self.body, self.flame = body, flame


def fins(g, y0, y1, r, span, paint, n=4, rot=45.0, sweep=0.0):
    """`n` fins round a body of radius `r`, root chord from y0 back to y1, tip `span` out."""
    for k in range(n):
        a = math.radians(rot + k * 360.0 / n)
        d = Vector((math.cos(a), 0.0, math.sin(a)))
        root0, root1 = Vector((0, y0, 0)) + d * r, Vector((0, y1, 0)) + d * r
        tip0, tip1 = root0 + d * span + Vector((0, -sweep, 0)), root1 + d * span
        g.face2([root0, root1, tip1, tip0], paint)


def round_body(stations, paint, n=8):
    """A body of revolution from (y, radius) stations, nose first."""
    g = Geo()
    for (ya, ra), (yb, rb) in zip(stations, stations[1:]):
        g.add(frustum((0, ya, 0), (0, yb, 0), max(ra, 0.005), max(rb, 0.005), paint, n, caps=False))
    return g


def air_missile():
    """A slim air-to-air or anti-radar missile (AIM-9 / AIM-7 class): 3.6 m, canards and tail fins."""
    g = round_body([(1.8, 0.0), (1.55, 0.07), (1.3, 0.095), (-1.8, 0.095)], GREY_L)
    fins(g, 1.1, 0.8, 0.095, 0.22, GREY_L)
    fins(g, -1.25, -1.78, 0.095, 0.3, GREY_L)
    flame = frustum((0, -1.8, 0), (0, -2.9, 0), 0.08, 0.02, FLAME, 6)
    return Store(g, flame)


def maverick():
    """AGM-65 class: a stubby 2.5 m missile, its seeker dome, long-chord delta fins."""
    g = round_body([(1.25, 0.0), (1.15, 0.1), (1.0, 0.15), (-1.25, 0.15)], OLIVE)
    g.add(round_body([(1.27, 0.0), (1.2, 0.08)], DARK, n=6))
    fins(g, 0.2, -1.2, 0.15, 0.27, OLIVE, sweep=0.5)
    flame = frustum((0, -1.25, 0), (0, -2.3, 0), 0.12, 0.03, FLAME, 6)
    return Store(g, flame)


def bomb():
    """A 2,000 lb guided bomb: seeker, canards, body and the folded-out tail fins."""
    g = round_body([(1.95, 0.0), (1.8, 0.09), (1.5, 0.14), (1.2, 0.23), (-1.2, 0.23), (-1.7, 0.16), (-1.95, 0.1)], OLIVE)
    fins(g, 1.4, 1.1, 0.14, 0.18, OLIVE)
    fins(g, -1.35, -1.95, 0.16, 0.32, OLIVE, sweep=0.15)
    return Store(g)


def sam_missile():
    """A surface-to-air missile (SA-6 class): 5.8 m, wings mid-body, tail fins, a long flame."""
    g = round_body([(2.9, 0.0), (2.4, 0.12), (2.0, 0.17), (-2.9, 0.17)], GREY_L)
    fins(g, 0.5, -0.6, 0.17, 0.42, GREY_L, sweep=0.3)
    fins(g, -2.1, -2.85, 0.17, 0.38, GREY_L, rot=0.0)
    flame = frustum((0, -2.9, 0), (0, -5.2, 0), 0.14, 0.03, FLAME, 6)
    return Store(g, flame)


def supply_drop():
    """Equipment dropped by parachute: a round canopy in red and white gores, its lines, the crate."""
    g = Geo()
    gores, r, top, rim = 12, 4.2, 9.0, 6.6
    for k in range(gores):
        a0, a1 = 2 * math.pi * k / gores, 2 * math.pi * (k + 1) / gores
        paint = Ramp(208, 215) if k % 2 else Ramp(224, 230)
        p0 = Vector((r * math.cos(a0), r * math.sin(a0), rim))
        p1 = Vector((r * math.cos(a1), r * math.sin(a1), rim))
        m0, m1 = p0 * 0.6 + Vector((0, 0, top - rim)) * 0.75 + Vector((0, 0, rim * 0.4)), p1 * 0.6 + Vector((0, 0, top - rim)) * 0.75 + Vector((0, 0, rim * 0.4))
        g.face2([p0, p1, m1, m0], paint)
        g.face2([m0, m1, Vector((0, 0, top))], paint)
        if k % 3 == 0:
            g.line(p0, Vector((0, 0, 1.2)), 236)
    g.add(block(-0.6, 0.6, -0.6, 0.6, 0.0, 1.2, OLIVE))
    return Store(g)


def wreck():
    """A crashed aircraft: the broken fuselage, a torn wing, the tail and scattered pieces."""
    g = Geo()
    burnt = Ramp(234, 239)
    g.add(frustum((0.0, 3.0, 0.5), (0.3, -2.5, 0.6), 0.7, 0.6, burnt, 6))
    g.add(frustum((0.4, -3.0, 0.4), (1.4, -7.0, 0.9), 0.55, 0.3, burnt, 6))
    g.add(wing((0.6, 0.5, 0.15), 3.2, (5.2, -1.2, 0.1), 1.4, burnt, t=0.06, mirror=False))
    g.add(wing((-0.6, 1.2, 0.2), 2.8, (-2.6, 0.4, 0.05), 2.2, burnt, t=0.06, mirror=False))
    g.add(wing((1.4, -6.0, 1.0), 2.0, (1.6, -7.3, 3.0), 1.0, burnt, t=0.05, vertical=True, mirror=False))
    for x, y, a in ((-3.0, -4.0, 0.3), (3.5, 3.5, 1.1), (-1.5, 5.5, 0.7), (4.0, -5.0, 2.0)):
        c, sn = math.cos(a), math.sin(a)
        g.add(block(x - 0.5 * c, x + 0.5 * c, y - 0.5 * sn - 0.4, y + 0.5 * sn + 0.4, 0.0, 0.3, burnt))
    return Store(g)


# Model index -> builder: aircraft, then stores and the wreck.
BUILDERS = {
    0: mig25,
    2: mig19,
    3: f18,
    4: il28,
    5: f14,
    6: an72,
    7: mig23,
    8: f4e,
    9: a50,
    13: yak38,
    14: tu95,
    16: mig29,
    17: su22,
    18: mig17,
    19: mirage_f1,
    20: f5,
    21: f15,
    22: su27,
    # The Su-27 family's Su-35, Su-33 and Su-30SM (the old unused 38-40).
    38: lambda: flanker("su35"),
    39: lambda: flanker("su33"),
    40: lambda: flanker("su30"),
    23: f16,
    26: f18,
    27: a6,
    28: mig21,
    29: f111,
    30: c5,
    31: su24,
    32: a10,
    34: lambda: f15(strike=True),
    37: f35c,
    33: su25,
    45: tornado,
    47: harrier,
    75: f22,
    76: c130,
    79: fa18e,
    81: lambda: fa18e(growler=True),
    # The first model numbered after the hundred (tools/models/model_files.py).
    200: rafale,
    205: typhoon,
    211: a4,
}
STORES = {1: air_missile, 10: maverick, 11: supply_drop, 12: bomb, 15: sam_missile, 44: wreck}
# The strike missiles the AI flies as aircraft (stores.py): Iskander, Kh-101, FP-7, Flamingo,
# Tomahawk; the ships' SM-6 and the enemy fighters' R-77 in flight.
STRIKE_MISSILES = {87: "iskander_9m723", 88: "kh101", 89: "fp7_missile", 90: "flamingo_fp5",
                   # The carrier groups' Tomahawk, and the SM-6 on its booster as their escorts
                   # fire it (98, the AIM-174B store, is the SM-2MR without one).
                   97: "tomahawk", 99: "sm6",
                   # The enemy fighters' R-77 (AA-12) in flight (the old unused 41).
                   41: "r77"}
# Models no part of the game draws.
UNUSED = []
K = 16.384
MAX_DIST = 32769


def fresh_root(index):
    """The model's root with its children removed (its `attr` kept; a new model gets the stores'
    one), and a new detail level."""
    name = f"aircraft_{index:03}"
    root = bpy.data.objects.get(name)
    if root is None:
        root = bpy.data.objects.new(name, None)
        bpy.context.scene.collection.objects.link(root)
        # The stores' attributes; the aircraft's (45, the Tornado) the F-16's.
        root["attr"] = 0x83 if index in BUILDERS else 0x82
    for c in list(root.children):
        mklib.delete_tree(c)
    root["lod_dists"] = [MAX_DIST]
    return root


def centred(geo, shift):
    return geo.transformed(lambda p: (p + shift) * K)


# Model index -> where its stations' stores hang (`hang_stations`), the centring shift.
HUNG = {}


def build_craft(index, craft):
    root = fresh_root(index)
    if craft.stations is not None:
        HUNG[index] = hang_stations(craft, craft.stations[2])
        if craft.pylons is not None:
            craft.groups.append(([(F35_PYLON_SLOT, 1)], craft.pylons))
    lo, hi = craft.body.bounds()
    shift = Vector((0, -(lo.y + hi.y) / 2, 0))
    body = centred(craft.body, shift)
    hot = Geo()
    hot.faces = [f for f in body.faces if f[1] == FLAME]
    body.faces = [f for f in body.faces if f[1] != FLAME]
    lod = heli.mesh_with_lines(root, f"{root.name}_lod0", body)
    lod["max_dist"] = MAX_DIST
    print(f"{root.name}: centred {shift.y:+.4f} m along y")
    gear = None if craft.gear is None else centred(craft.gear, shift)
    lod["radius"] = heli.radius(body, *[g for g in [gear] if g is not None])
    if hot.faces:
        mklib.link_child(lod, f"{lod.name}_exhaust", mklib.faces_mesh(f"{lod.name}_exhaust", hot))
    if craft.flames is not None:
        group = bpy.data.objects.new(f"{lod.name}_s13v1", None)
        group["conds"] = [[13, 1]]
        for col in lod.users_collection:
            col.objects.link(group)
        group.parent = lod
        mklib.link_child(group, f"{group.name}_body", mklib.faces_mesh(f"{group.name}_body", centred(craft.flames, shift)))
    if gear is not None:
        group = bpy.data.objects.new(f"{lod.name}_s5v1", None)
        group["conds"] = [[5, 1]]
        for col in lod.users_collection:
            col.objects.link(group)
        group.parent = lod
        mklib.link_child(group, f"{group.name}_body", mklib.faces_mesh(f"{group.name}_body", gear))
    if craft.part is not None:
        part = heli.mesh_with_lines(lod, f"{lod.name}_part1", craft.part.scaled(K), tuple(shift * K))
        part["state_slot"] = 17
        part["axis"] = 0
    part_obs = []
    for k, (geo, pivot, slot, *more) in enumerate(craft.parts):
        part = heli.mesh_with_lines(lod, f"{lod.name}_part{k + 1}", geo.scaled(K), tuple((Vector(pivot) + shift) * K))
        part["state_slot"] = slot
        part["axis"] = more[0] if more else 0
        if len(more) > 1:
            # A part turning about a slanted hinge: its frame turned so the hinge is its axis.
            part.rotation_mode = "QUATERNION"
            part.rotation_quaternion = more[1]
        part_obs.append(part)
    sub_names = []
    for k, (parent, geo, pivot, slot) in enumerate(craft.subparts):
        up = part_obs[parent]
        loc = (Vector(pivot) - Vector(craft.parts[parent][1])) * K
        part = heli.mesh_with_lines(up, f"{up.name}_part{len(craft.parts) + k + 1}", geo.scaled(K), tuple(loc))
        part["state_slot"] = slot
        part["axis"] = 0
        sub_names.append(part.name[len(lod.name):])
    for conds, geo in craft.groups:
        group = bpy.data.objects.new(lod.name + "".join(f"_s{c}v{v}" for c, v in conds), None)
        group["conds"] = [list(c) for c in conds]
        for col in lod.users_collection:
            col.objects.link(group)
        group.parent = lod
        heli.mesh_with_lines(group, f"{group.name}_body", centred(geo, shift))
    if index in HUNG:
        HUNG[index] = ([(i, "" if parent is None else sub_names[parent[1]],
                         tuple((Vector(at) + (shift if parent is None else Vector())) * K), roll)
                        for i, parent, at, roll in HUNG[index]], craft.stations)
    heli.lights(lod, 12, {c: [(p + shift) * K for p in pts] for c, pts in craft.lights.items()})
    return lod


def build_store(index, store):
    root = fresh_root(index)
    body = store.body.scaled(K)
    lod = heli.mesh_with_lines(root, f"{root.name}_lod0", body)
    lod["max_dist"] = MAX_DIST
    lod["radius"] = heli.radius(body)
    if store.flame is not None:
        group = bpy.data.objects.new(f"{lod.name}_s14v1", None)
        group["conds"] = [[14, 1]]
        for col in lod.users_collection:
            col.objects.link(group)
        group.parent = lod
        mklib.link_child(group, f"{group.name}_body", mklib.faces_mesh(f"{group.name}_body", store.flame.scaled(K)))
    for slot, value, geo in getattr(store, "groups", ()):
        group = bpy.data.objects.new(f"{lod.name}_s{slot}v{value}", None)
        group["conds"] = [[slot, value]]
        for col in lod.users_collection:
            col.objects.link(group)
        group.parent = lod
        mklib.link_child(group, f"{group.name}_body", mklib.faces_mesh(f"{group.name}_body", geo.scaled(K)))
    return lod


def station_kind(st):
    """How a station hangs its stores (stores.py `rack_for`)."""
    if st.side is not None:
        return "side"
    if st.kind == "cft":
        return "cft"
    if st.kind == "bay":
        return "bay"
    if st.depth == 0 or st.rail is not None:
        return "rail"
    return "pylon"


def write_stores_table(path):
    """Writes where the flyable jets hang each store (assets/models/stores.json, read by
    src/stores.rs): per jet model, per station, its parent node (a suffix of the model's
    `_lod0`), its mount (model units in the parent's frame, x right, y forward, z up) and
    roll (degrees, the store's top turned right), and for each load it takes the rack (model
    index, at the mount) and its rounds' lugs ((x, y, z, roll), the last fired first); and the
    store model of each weapon type."""
    import json

    import stores

    out = {"models": {str(w): m for w, (m, _) in sorted(stores.WEAPON_MODELS.items())},
           "racks": {name: m for name, (m, _) in sorted(stores.RACKS.items())}, "jets": {}}
    # The jets built by the runs on the other blends stay as they were.
    if os.path.exists(path):
        with open(path) as f:
            out["jets"] = {j: v for j, v in json.load(f)["jets"].items() if int(j) not in HUNG}
    racks = {name: make() for name, (_, make) in stores.RACKS.items()}
    for index, (hung, (table, stations, _)) in sorted(HUNG.items()):
        spots = stores.loadout_stations(table)
        qty = stores.station_rounds(table)
        jet = []
        for i, parent, at, roll in hung:
            kind = station_kind(stations[i])
            rot = Matrix.Rotation(math.radians(roll), 4, "Y")
            loads = {}
            for w in spots[i][2]:
                if w not in stores.WEAPON_MODELS:
                    continue
                n = qty[i][w]
                rack = stores.rack_for(kind, w, n)
                mounts = racks[rack].mounts[:n] if rack else [((0.0, 0.0, 0.0), 0.0)]
                # A rocket pod is one store, its rounds the rockets in it.
                if w in stores.ROCKET_PODS:
                    mounts = [((0.0, 0.0, 0.0), 0.0)]
                if rack in ("ter", "lau88") and n == 2:
                    mounts = stores.two_mounts(racks[rack], w, at[0] <= 0.0)
                rounds = []
                for m, r in mounts:
                    p = Vector(at) + rot @ (Vector(m) * K)
                    rounds.append([round(p.x, 3), round(p.y, 3), round(p.z, 3), roll + r])
                loads[str(w)] = {"rack": stores.RACKS[rack][0] if rack else None, "rounds": rounds}
            excludes = sorted(j for p in stores.exclusive_stations(table) if i in p for j in p if j != i)
            entry = {"station": i, "parent": parent, "at": [round(c, 3) for c in at], "roll": roll,
                     "kind": kind, "excludes": excludes, "loads": loads}
            takes = stores.taken_stations(table)[i]
            if takes:
                entry["takes"] = {str(w): js for w, js in sorted(takes.items())}
            # Stores this jet hangs in a model of its own (the Rafale's tanks).
            own = {str(w): m for w, (m, _) in sorted(stores.JET_STORE_MODELS.get(index, {}).items())
                   if str(w) in loads}
            if own:
                entry["models"] = own
            jet.append(entry)
        out["jets"][str(index)] = jet
    out["jets"] = dict(sorted(out["jets"].items(), key=lambda j: int(j[0])))
    with open(path, "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")


def build():
    # This blend's models only (tools/models/model_files.py).
    here = lambda index: model_files.here(index, bpy.data.filepath)
    for index in UNUSED:
        name = f"aircraft_{index:03}"
        if here(index) and name in bpy.data.objects:
            mklib.delete_tree(bpy.data.objects[name])
    for index, make in sorted(BUILDERS.items()):
        if here(index):
            lod = build_craft(index, make())
            print(f"{lod.name}: radius {lod['radius']}")
    for index, make in sorted(STORES.items()):
        if here(index):
            lod = build_store(index, make())
            print(f"{lod.name}: radius {lod['radius']}")
    import stores

    built = set()
    for w, (index, make) in sorted(stores.WEAPON_MODELS.items()):
        # A store drawn as another (the Sidearm as the Sidewinder) is built once.
        if index in built or not here(index):
            continue
        built.add(index)
        lod = build_store(index, make())
        print(f"{lod.name}: radius {lod['radius']} (weapon {w})")
    for jet, models in sorted(stores.JET_STORE_MODELS.items()):
        for w, (index, make) in sorted(models.items()):
            if here(index) and index not in built:
                built.add(index)
                lod = build_store(index, make())
                print(f"{lod.name}: radius {lod['radius']} (weapon {w} on {jet})")
    for name, (index, make) in sorted(stores.RACKS.items()):
        if here(index):
            lod = build_store(index, stores.Store(make().body))
            print(f"{lod.name}: radius {lod['radius']} ({name})")
    for index, name in sorted(STRIKE_MISSILES.items()):
        if here(index):
            lod = build_store(index, getattr(stores, name)())
            print(f"{lod.name}: radius {lod['radius']} ({name})")
    write_stores_table(os.path.join(ROOT, "assets", "models", "stores.json"))


if __name__ == "__main__":
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_central_europe.ron"))
    build()
    bpy.ops.wm.save_mainfile()
