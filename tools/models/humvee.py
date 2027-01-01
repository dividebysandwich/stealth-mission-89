"""Builds the HMMWV M1151 (the up-armoured Humvee armament carrier, the first drivable ground
vehicle) in Blender:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/humvee.py -- \
        assets/models/vehicles.glb [--source assets-src/blend/humvee_m1151.blend]

* `vehicles.glb` holds the game's model `vehicles_300` (`src/model_files.rs`): the near mesh
  as `_lod0`, two coarser levels for the distance, the gunner's turret
  (`_part1`, state slot 30, turning about z) with its M2 (`_part1_part2`, slot 31, elevating
  about x) and the four wheels (`_part3`..`_part6`, slot 17, rolling about x).
* The near mesh comes from the hand-made model in the source .blend: its collection
  `M1151 Vehicle` (what is hidden there stays out), with the turret `tourelle`, its gun
  `mitrailleuse` and the four tires turning about their own origins. The source is only read.
  `--variants` can still save a separate procedural reference .blend.

Proportions after the AM General M1151 data sheet and a three-view drawing: 4.93 m long over
the bumpers, 2.18 m wide over the body (2.31 m with the mirrors), 1.91 m over the roof, wheelbase
3.30 m, track 1.82 m, 37 x 12.5R16.5 tyres (0.94 m). The gunner protection kit's shields stand
about 2.6 m over the ground. The origin is on the ground midway between the axles, so the
tyres touch at z 0. Model space: x right, y forward, z up; built in metres, scaled to aircraft
model units (K per metre) for the game.
"""

import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import mklib  # noqa: E402
from mklib import Geo, Ramp, block, cut, frustum, hexa, normal, tube, v3  # noqa: E402

# Model units per metre (aircraft units: a unit is WU / 8).
K = 8.0 * 1_048_576 / 512_000
# The game's model number (vehicles.glb, src/model_files.rs `VEHICLE_MODELS`).
HUMVEE = 300
NAME = "vehicles_%03d" % HUMVEE
# max_dist of each level (the game draws them 4x further): about 1 km and 4 km.
LOD_DISTS = [4000, 16000, 32769]
# The state slots the game sets on the player's vehicle (src/aircraft.rs `HUMVEE_*_SLOT`).
TURRET_SLOT = 30
GUN_SLOT = 31
WHEEL_SLOT = 17



class Shades:
    """A paint from an explicit list of palette colours, lit to shadowed (as `mklib.Ramp`)."""

    def __init__(self, *colours):
        self.colours = colours
        self.hi = colours[-1]

    def pick(self, n):
        t = (1.0 - n.dot(mklib.LIGHT)) / 2.0
        t = min(max((t - 0.05) / 0.9, 0.0), 1.0)
        return self.colours[min(int(t * len(self.colours)), len(self.colours) - 1)]


# Desert tan: the palette has no tan ramp (its khaki one turns green in the desert theaters'
# palettes), so the lit faces take the sand ramp's palest colours and the shadowed ones its
# greys, the same in every theater. The darker underside, black rubber and fittings.
TAN = Shades(0xC2, 0xC1, 0xE2, 0xE4, 0xE6)
TAN_DARK = Shades(0xC1, 0xE3, 0xE5, 0xE7)
UNDER = Ramp(0xE7, 0xEC)
RUBBER = Ramp(0xED, 0xEF)
BLACK = RUBBER
RIVET = Ramp(0xE9, 0xEC)  # rivet heads, painted flat
RIM = Ramp(0xEB, 0xEF)  # black rims (the reference M1151's photographs)
STEEL = Ramp(0xE9, 0xEE)
GUNMETAL = Ramp(0xEB, 0xEF)
INTERIOR = Ramp(0xE6, 0xEC)
SEAT = Ramp(0xA8, 0xAD)
DARK = 0xEE
DARK_FILL = Ramp(0xEC, 0xEF)
GLASS_FRONT = 144
GLASS_SIDE = 145
LAMP = 0xE1
RED = 147
# Local paint IDs outside the byte palette. The GLB materials retain a palette
# fallback in their names for the game's flat tactical views.
UNDER_TEXTURE = 256
TREAD_TEXTURE = 257
TREAD_REPEATS = 28
RIM_TEXTURE = 258
TAIL_TEXTURE = 259
SHIELD_TEXTURE = 260
HEAD_TEXTURE = 261
AMBER_TEXTURE = 262
GRILLE_TEXTURE = 263
NOSE_Y = 2.409
HEAD_X = 0.483
HEAD_Z = 0.942
HEAD_RADIUS = 0.110
INDICATOR_X = 0.884
INDICATOR_Z = 1.031
INDICATOR_RADIUS = 0.074
TAIL_X = 0.863
TAIL_Z = 1.022
TAIL_RADIUS = 0.112
SHIELD_ATLAS = {}


class ShieldPaint:
    """One planar shield face and its cell in the bolt texture atlas."""

    def __init__(self, index, vertices, fasteners, direction):
        self.index = index
        self.direction = direction
        self.horizontal = Vector((direction.y, -direction.x, 0)).normalized()
        self.vertical = self.horizontal.cross(direction).normalized()
        if self.vertical.z < 0:
            self.vertical.negate()
        u = [p.dot(self.horizontal) for p in vertices]
        v = [p.dot(self.vertical) for p in vertices]
        self.origin = (min(u) - 0.012, min(v) - 0.012)
        self.span = (max(u) - min(u) + 0.024, max(v) - min(v) + 0.024)
        self.fasteners = [self.project(p) for p in fasteners]

    def project(self, point):
        return ((point.dot(self.horizontal) - self.origin[0]) / self.span[0],
                (point.dot(self.vertical) - self.origin[1]) / self.span[1])

    def pick(self, _normal):
        return self

TEXTURE_NAMES = {
    UNDER_TEXTURE: "humvee_texture_underbody_pal_237",
    TREAD_TEXTURE: "humvee_texture_tread_pal_238",
    RIM_TEXTURE: "humvee_texture_rim_pal_236",
    TAIL_TEXTURE: "humvee_texture_tail_pal_147",
    SHIELD_TEXTURE: "humvee_texture_shield_pal_194",
    HEAD_TEXTURE: "humvee_texture_headlamp_pal_225",
    AMBER_TEXTURE: "humvee_texture_indicator_pal_201",
    GRILLE_TEXTURE: "humvee_texture_grille_pal_238",
}
AMBER = 0xC9
OLIVE = Ramp(0xAB, 0xAF)

# Axles: y of the front and rear wheel centres, wheel centre height, track half width.
AXLE_Y = 1.65
WHEEL_Z = 0.47
TRACK_X = 0.91
TYRE_R = 0.47
ARCH_R = 0.60
# The turret ring's centre on the roof.
RING = Vector((0.0, -0.18, 1.856))
RING_R = 0.66
RING_OPENING = 0.51
# The M2's trunnion in the turret's frame, and its bore line height there.
TRUNNION = Vector((0.0, 0.662, 0.353))

# The detail of each level: q 2 is the near mesh, -1 and -2 are the far levels.
DETAIL = {
    2: dict(arch=13, rings=3, wheel_n=44, tyre=7, rim_n=20, ring_n=48, gun_n=12, cyl_n=12, extras=2, back=6),
    -1: dict(arch=2, rings=0, wheel_n=10, tyre=3, rim_n=6, ring_n=10, gun_n=4, cyl_n=5, extras=-1, back=2),
    -2: dict(arch=0, rings=-1, wheel_n=6, tyre=2, rim_n=0, ring_n=6, gun_n=3, cyl_n=4, extras=-2, back=0),
}


# ---------------------------------------------------------------------------------------------
# The body shell: a loft through cross-sections along y


def station(y, zb, hw, zbelt, zs, hws, zt, hwt, zc, hwc):
    return dict(y=y, zb=zb, hw=hw, zbelt=zbelt, zs=zs, hws=hws, zt=zt, hwt=hwt, zc=zc, hwc=hwc)


# Front to back: the grille face, the hood, the cowl and the windshield's foot, the roof from
# the windshield's top to the rear doors, the sloping rear deck and the tailgate.
KEY = [
    station(2.30, 0.78, 1.00, 0.95, 1.08, 0.99, 1.13, 0.93, 1.17, 0.62),
    station(2.22, 0.78, 1.07, 0.98, 1.12, 1.06, 1.16, 1.00, 1.20, 0.62),
    station(0.92, 0.70, 1.09, 1.10, 1.26, 1.08, 1.31, 1.02, 1.37, 0.62),
    station(0.86, 0.70, 1.09, 1.12, 1.27, 1.08, 1.32, 1.02, 1.38, 0.62),
    station(0.76, 0.455, 1.09, 1.255, 1.73, 1.08, 1.795, 1.03, 1.849, 0.62),
    station(-1.06, 0.455, 1.09, 1.255, 1.73, 1.08, 1.795, 1.03, 1.849, 0.62),
    station(-1.12, 0.47, 1.09, 1.255, 1.725, 1.08, 1.788, 1.03, 1.845, 0.62),
    station(-2.32, 0.80, 1.06, 1.10, 1.42, 1.04, 1.47, 0.98, 1.50, 0.62),
]


def interpolate(y):
    for a, b in zip(KEY, KEY[1:]):
        if b["y"] <= y <= a["y"]:
            t = 0.0 if a["y"] == b["y"] else (a["y"] - y) / (a["y"] - b["y"])
            s = {k: a[k] + (b[k] - a[k]) * t for k in a}
            s["y"] = y
            return s
    raise ValueError(y)


# The near model has a rolled centre lid, two flat corner caps and a common
# horizontal joint above the lamp panel. The distant loft uses the simpler roll.
REAR_Y = -2.32
REAR_R = 0.14
REAR_LID_X = (0.62, 0.72)
LID_RADIUS = 0.248
CAP_RADIUS = 0.054
REAR_JOINT_Z = 1.271
DECK_SLOPE = 0.30
DECK_ANGLE = math.atan(DECK_SLOPE)
# Lower tailgate underneath the separate rolled cargo-shell lid.
TAILGATE_WIDTH = 0.705
TAILGATE_BOTTOM = 0.835
TAILGATE_TOP = REAR_JOINT_Z
TAILGATE_PIVOT = Vector((0, REAR_Y - 0.046, 0.853))
TAILGATE_HINGES = (-0.55, 0.55)
CARGO_HALF_WIDTH = TAILGATE_WIDTH * 0.986
# Right elevation of the glazed variant. Pixel coordinates are relative to the
# unscaled profile crop; the axle centres set the scale and the axle midpoint
# sets the longitudinal origin. The rows follow actual corners of the doors.
def right_elevation(u, v):
    return ((u - 941.0) / 336.667, (861.73 - v) / 336.667)


# The arch lips follow two different pressed profiles in the right elevation.
# The controls are ordered from the back to the front of the vehicle.
ARCH_PROFILES = [
    [right_elevation(u, v) for u, v in
     ((200, 597), (223, 583), (252, 535), (269, 519), (286, 508),
      (312, 506), (394, 506), (450, 509), (476, 520), (497, 536),
      (516, 560), (540, 607), (559, 646), (583, 679), (607, 697))],
    [right_elevation(u, v) for u, v in
     ((1316, 552), (1330, 538), (1363, 538), (1375, 534), (1390, 522),
      (1415, 514), (1451, 508), (1500, 505), (1533, 503), (1555, 507),
      (1580, 518), (1602, 539), (1624, 563), (1642, 571), (1669, 571))],
]


SIDE_DOORS = [
    [right_elevation(u, v) for u, v in
     ((1184, 640), (1180, 651), (1168, 655), (922, 655),
      (903, 653), (898, 644), (897, 631), (896, 591),
      (896, 442), (896, 305), (902, 289), (937, 285), (1175, 283), (1183, 292))],
    [right_elevation(u, v) for u, v in
     ((881, 641), (874, 652), (865, 658), (693, 658),
      (650, 654), (621, 633), (601, 603), (588, 566),
      (554, 452), (588, 321), (601, 288), (634, 285), (865, 285), (875, 294))],
]
SIDE_WINDOW_Y = [(0.679, 0.091), (-0.389, -0.968)]
SIDE_WINDOW_Z = (1.309, 1.602)
SHOULDER_Y = -1.419
LID_START_Y = SHOULDER_Y - 0.018
CARGO_BULKHEAD_Y = LID_START_Y + 0.021
INTAKE_XY = (0.879, 0.954)
INTAKE_FLOOR_Z = 1.245

# Clear windshield outline traced from the front elevation.
FRONT_PANE = [(0.078, 1.398), (0.940, 1.398), (0.952, 1.424), (0.922, 1.685),
              (0.881, 1.713), (0.079, 1.713), (0.071, 1.699), (0.071, 1.413)]


def side_pane(front, rear):
    """The almost rectangular glass, with radiused corners in the side elevation."""
    low, high = SIDE_WINDOW_Z
    radius = 0.014
    return [(front, low + radius), (front - 0.004, low + 0.004), (front - radius, low),
            (rear + 0.061, low), (rear + radius, low), (rear + 0.004, low + 0.004),
            (rear + 0.0016, low + 0.0075), (rear + 0.0004, low + 0.011),
            (rear, low + radius), (rear, high - radius), (rear + radius, high),
            (rear + 0.105, high), (front - radius, high), (front, high - radius)]


def rear_drop(y):
    """How far the deck's rounded rear edge falls at `y`."""
    s = REAR_Y + REAR_R - y
    if s <= 0:
        return 0.0
    return REAR_R - math.sqrt(max(REAR_R * REAR_R - s * s, 0.0))


def arch_z(y, q=2):
    """The wheel arches' edge over the tyres (the shell's underside there)."""
    if q == 2:
        for profile in ARCH_PROFILES:
            for (a, low), (b, high) in zip(profile, profile[1:]):
                if a - 0.00005 <= y <= b + 0.00005:
                    return low + (high - low) * (y - a) / (b - a) - 0.030
        return 0.0
    z = 0.0
    for ya in (AXLE_Y, -AXLE_Y):
        d = y - ya
        if abs(d) < ARCH_R:
            z = max(z, WHEEL_Z + 0.84 * math.sqrt(ARCH_R * ARCH_R - d * d))
    return z


def stations(q):
    """The loft's stations: the key ones, and the arches sampled `arch` times each."""
    ys = {round(s["y"], 4) for s in KEY}
    if q == 2:
        ys.add(LID_START_Y)
        for radius, divisions in ((LID_RADIUS, 10), (CAP_RADIUS, 5)):
            for k in range(divisions):
                angle = DECK_ANGLE + (math.pi / 2 - DECK_ANGLE) * k / divisions
                ys.add(round(REAR_Y + radius * (1 - math.sin(angle)), 4))
    if q == 2:
        ys.update(round(y, 4) for profile in ARCH_PROFILES for y, _ in profile)
    else:
        n = DETAIL[q]["arch"]
        for ya in (AXLE_Y, -AXLE_Y):
            for k in range(n + 2):
                a = math.pi * k / (n + 1)
                ys.add(round(ya + ARCH_R * math.cos(a) * 0.999, 4))
    nb = DETAIL[q]["back"]
    if q != 2:
        for k in range(nb + 1):
            ys.add(round(REAR_Y + REAR_R - REAR_R * math.sin(math.pi / 2 * k / nb), 4) if nb else REAR_Y)
    out = []
    for y in sorted(ys, reverse=True):
        if y > KEY[0]["y"] or y < KEY[-1]["y"]:
            continue
        s = interpolate(y)
        s["drop"] = rear_drop(y) if q != 2 and nb else 0.0
        s["zb"] = max(s["zb"], arch_z(y, q))
        s["zbelt"] = max(s["zbelt"], s["zb"] + 0.10)
        s["zs"] = max(s["zs"], s["zbelt"] + 0.04)
        out.append(s)
    return out


def half_profile(s, q):
    """The right half of a cross-section, from the bottom's centre round to the top's."""
    rings = DETAIL[q]["rings"]
    lo, hi = REAR_LID_X

    def top(x, z):
        # The deck's rounded rear edge pulls the middle of the deck down, not the corner blocks.
        w = min(max((hi - x) / (hi - lo), 0.0), 1.0)
        return (x, z - s.get("drop", 0.0) * w)

    if rings < 0:
        # The far level's box: bottom, side, roof edge, roof.
        return [(0.0, s["zb"]), (s["hw"], s["zb"]), top(s["hws"], s["zs"]), top(s["hwt"], s["zt"]), top(0.0, s["zc"])]
    pts = [(0.0, s["zb"]), (s["hw"] - 0.05, s["zb"]), (s["hw"], s["zb"] + 0.06), (s["hw"], s["zbelt"])]
    if rings >= 2:
        # The door's crease under the windows.
        pts.append((s["hw"] - 0.005, (s["zbelt"] + s["zs"]) / 2))
    pts.append(top(s["hws"], s["zs"]))
    if rings >= 1:
        # The roof's (the fenders') rounded edge.
        pts.append(top((s["hws"] + s["hwt"]) / 2 + 0.008, (s["zs"] + s["zt"]) / 2 + 0.008))
    pts.append(top(s["hwt"], s["zt"]))
    if rings >= 3:
        pts.append(top((s["hwt"] + s["hwc"]) / 2, (s["zt"] + s["zc"]) / 2 + 0.006))
    pts.append(top(s["hwc"], s["zc"]))
    pts.append(top(0.0, s["zc"] + (0.004 if rings >= 1 else 0.0)))
    return pts


def ring_points(s, q):
    half = half_profile(s, q)
    right = [Vector((x, s["y"], z)) for x, z in half]
    left = [Vector((-x, s["y"], z)) for x, z in reversed(half[1:-1])]
    return right + left


def roll_drop(y, radius):
    """Difference between a tangent circular return and the unrolled deck."""
    start = REAR_Y + radius * (1 - math.sin(DECK_ANGLE))
    run = max(0.0, start - y)
    sine = min(1.0, math.sin(DECK_ANGLE) + run / radius)
    return radius * (math.cos(DECK_ANGLE) - math.sqrt(1 - sine * sine)) - DECK_SLOPE * run


def lid_height(s, x):
    """The skin of the lid flows into a vertical return at the joint."""
    y = s["y"]
    drop = roll_drop(y, LID_RADIUS)
    total_drop = roll_drop(REAR_Y, LID_RADIUS)
    t = drop / total_drop
    crown = profile_height(s, 0)
    end = KEY[-1]["zc"] + 0.004 - total_drop
    return (crown - drop + t * (REAR_JOINT_Z - end)
            + (profile_height(s, x) - crown) * (1 - t))


def rear_ring(s):
    """Cross-section with independent tracks for the lid, gutter and corner cap."""
    half = half_profile(s, 2)
    y = s["y"]
    blend = min(1.0, max(0.0, (LID_START_Y - y) / 0.038))
    cap = roll_drop(y, CAP_RADIUS)
    outer = [(x, z - cap * weight) for (x, z), weight in zip(
        half[:9], (0, 0, 0, 0, 0, 0.12, 0.52, 0.9, 1.0))]
    # The seams are cut below the surface. The lid and caps stay flush along
    # the sloping deck and diverge only where their different radii roll over.
    for x, depth in ((0.708, None), (0.680, None), (0.676, 0.004),
                     (0.666, 0.004), (0.662, 0.0)):
        z = profile_height(s, x)
        target = z - cap if depth is None else max(REAR_JOINT_Z, lid_height(s, x) - depth)
        outer.append((x, z + (target - z) * blend))
    outer.extend((x, lid_height(s, x)) for x, _ in half[9:])
    return [Vector((x, y, z)) for x, z in outer] + [Vector((-x, y, z)) for x, z in reversed(outer[1:-1])]


def rear_panel(ring):
    """The flat lamp panel and the vertical faces of the two corner caps."""
    g = Geo()
    inside = (0, 0, 1)
    z = Vector((0, 0, REAR_JOINT_Z)).z

    def above(p):
        return p.z - z

    def at_joint(p):
        return Vector((p.x, p.y, z))

    lower = mklib.clip(ring, above, False)
    joint = {round(p.x, 6) for p in ring if abs(above(p)) < 1e-6}
    for a, b in zip(ring, ring[1:] + ring[:1]):
        if max(a.z, b.z) <= z + 1e-6:
            continue
        if min(a.z, b.z) < z:
            p = a.lerp(b, (z - a.z) / (b.z - a.z))
            a, b = (p, b) if a.z < z else (a, p)
        contour = [a, b]
        for p in (b, a):
            joint.add(round(p.x, 6))
            if p.z > z + 1e-6:
                contour.append(at_joint(p))
        g.face(contour, TAN, inside)
    result = []
    for a, b in zip(lower, lower[1:] + lower[:1]):
        result.append(a)
        if abs(a.z - z) < 1e-6 and abs(b.z - z) < 1e-6:
            xs = sorted(joint, reverse=a.x > b.x)
            result.extend(Vector((x, a.y, z)) for x in xs if min(a.x, b.x) + 1e-6 < x < max(a.x, b.x) - 1e-6)
    return g, result


def near_shell(sections, lid_skin=None):
    """Join the rear panel loops to the unmodified body loft."""
    start = next(i for i, s in enumerate(sections) if s["y"] == LID_START_Y)
    fore = [ring_points(s, 2) for s in sections[:start + 1]]
    aft = [rear_ring(s) for s in sections[start:]]
    front = tube(fore, TAN, cap1=False, wound=True)
    # Insert the extra groove vertices into the front face sharing that edge.
    for i, (pts, paint) in enumerate(front.faces):
        outline = []
        for a, b in zip(pts, pts[1:] + pts[:1]):
            outline.append(a)
            if abs(a.y - LID_START_Y) < 1e-6 and abs(b.y - LID_START_Y) < 1e-6:
                shared = [p for p in aft[0]
                          if min(a.x, b.x) + 1e-6 < p.x < max(a.x, b.x) - 1e-6
                          and (p - a).cross(b - a).length < 1e-7]
                outline.extend(sorted(shared, key=lambda p: p.x, reverse=a.x > b.x))
        front.faces[i] = (outline, paint)
    rear = tube(aft, TAN, cap0=False, cap1=False, wound=True)
    for i, (pts, paint) in enumerate(rear.faces):
        if all(0.665 < abs(p.x) < 0.677 for p in pts):
            paint = mklib.colour(TAN_DARK, normal(pts))
        outline = []
        for a, b in zip(pts, pts[1:] + pts[:1]):
            outline.append(a)
            if (abs(a.y - REAR_Y) < 1e-6 and abs(b.y - REAR_Y) < 1e-6
                    and min(a.z, b.z) + 1e-6 < REAR_JOINT_Z < max(a.z, b.z) - 1e-6):
                outline.append(a.lerp(b, (REAR_JOINT_Z - a.z) / (b.z - a.z)))
        rear.faces[i] = (outline, paint)
    if lid_skin is not None:
        stationary = []
        for pts, paint in rear.faces:
            if all(abs(p.x) <= 0.66201 and p.z >= REAR_JOINT_Z - 1e-5 for p in pts):
                lid_skin.faces.append((pts, paint))
            else:
                stationary.append((pts, paint))
        rear.faces = stationary
    caps, lower = rear_panel(aft[-1])
    return front.add(rear).add(caps), lower


def hood_intake_well(body):
    """Cut the right-hand hood skin and draw it down around the raised air intake."""
    x0, y0 = INTAKE_XY
    x_min, x_max, y_min, y_max = 0.724, 1.056, 0.866, 1.119
    # The plan view has a broad radius towards the centre and nose of the
    # hood, with smaller returns next to the fender and windshield.
    outline = []
    for (x, sx), (y, sy), radius, start in (
        ((x_max, 1), (y_max, 1), 0.022, 0),
        ((x_min, -1), (y_max, 1), 0.116, 90),
        ((x_min, -1), (y_min, -1), 0.030, 180),
        ((x_max, 1), (y_min, -1), 0.017, 270),
    ):
        for i in range(6):
            angle = math.radians(start + i * 18)
            outline.append((x - sx * radius + radius * math.cos(angle),
                            y - sy * radius + radius * math.sin(angle)))

    planes = mklib.half_planes("top", outline)
    remaining = Geo()
    rim = {}
    splits = {}

    def key(p):
        return tuple(round(v, 6) for v in p)

    for pts, paint in body.faces:
        if (min(p.x for p in pts) > x_max or max(p.x for p in pts) < x_min
                or min(p.y for p in pts) > y_max or max(p.y for p in pts) < y_min
                or max(p.z for p in pts) > 1.43 or normal(pts).z <= 0):
            remaining.faces.append((pts, paint))
            continue
        inside, outside = cut(pts, [[("top", outline)]])
        if not inside:
            remaining.faces.append((pts, paint))
            continue
        original = {key(p) for p in pts}
        for piece in outside:
            if mklib.area(piece) > 1e-8:
                remaining.faces.append((piece, paint))
                splits.update((key(p), p) for p in piece if key(p) not in original)
        for p in inside[0]:
            if any(abs(plane(p)) < 1e-7 for plane in planes):
                rim[key(p)] = p

    # The clipping lines can end at another panel edge. Insert the same
    # vertices on that edge so the editable mesh welds without T-junctions.
    for i, (pts, paint) in enumerate(remaining.faces):
        bounds = [(min(p[j] for p in pts) - 1e-6, max(p[j] for p in pts) + 1e-6) for j in range(3)]
        local = [p for p in splits.values()
                 if all(lo <= v <= hi for v, (lo, hi) in zip(p, bounds))]
        if not local:
            continue
        face = []
        for a, b in zip(pts, pts[1:] + pts[:1]):
            face.append(a)
            edge = b - a
            shared = [p for p in local if (p - a).dot(edge) > 0 and (b - p).dot(edge) > 0
                      and min((p - a).length, (p - b).length) > 1e-5
                      and (p - a).cross(edge).length < 1e-6 * edge.length]
            face.extend(sorted(shared, key=lambda p: (p - a).dot(edge)))
        remaining.faces[i] = (face, paint)

    outer = sorted(rim.values(), key=lambda p: math.atan2(p.y - y0, p.x - x0))
    shoulder = [(x0 + (p.x - x0) * 0.94, y0 + (p.y - y0) * 0.94, p.z - 0.008) for p in outer]
    floor = [(x0 + (p.x - x0) * 0.85, y0 + (p.y - y0) * 0.85, INTAKE_FLOOR_Z) for p in outer]
    for i in range(len(outer)):
        j = (i + 1) % len(outer)
        remaining.face([outer[i], outer[j], shoulder[j], shoulder[i]], TAN)
        remaining.face([shoulder[i], shoulder[j], floor[j], floor[i]], TAN_DARK)
    remaining.face(floor, TAN_DARK)
    return remaining


def shell(q, lid_skin=None):
    """The body shell, its windows cut: (body faces, glass faces) as Geos."""
    sections = stations(q)
    if q == 2:
        g, rear_face = near_shell(sections, lid_skin)
    else:
        g = tube([ring_points(s, q) for s in sections], TAN, wound=True)
        rear_face = None
    roof_opening = ring_outline(0, RING_OPENING)
    # Windows: the doors' (side view) and the windshield's two panes (front view).
    side = [
        [("side", [(0.56, 1.36), (0.15, 1.36), (0.15, 1.66), (0.56, 1.66)])],
        [("side", [(-0.36, 1.36), (-0.77, 1.36), (-0.77, 1.66), (-0.36, 1.66)])],
    ]
    front = [
        [("front", [(-1.00, 1.43), (-0.06, 1.43), (-0.06, 1.82), (-0.98, 1.82)])],
        [("front", [(0.06, 1.43), (1.00, 1.43), (0.98, 1.82), (0.06, 1.82)])],
    ]
    if q == 2:
        side = [[("side", side_pane(*bounds))] for bounds in SIDE_WINDOW_Y]
        front = [[("front", [(sx * x, z) for x, z in FRONT_PANE])] for sx in (-1, 1)]
    body, glass = Geo(), Geo()
    for pts, c in g.faces:
        n = normal(pts)
        centre = sum(pts, Vector()) / len(pts)
        windows = None
        # The opening crosses only the two centre faces of the cab roof. Replace
        # their shared edge with one semicircle on each half, leaving the rest of
        # the loft's edges intact.
        if (q == 2 and n.z > 0.9 and centre.z > 1.82 and max(abs(p.x) for p in pts) <= 0.621
                and min(p.y for p in pts) < RING.y - RING_OPENING
                and max(p.y for p in pts) > RING.y + RING_OPENING):
            half = [p for p in roof_opening if p.x * centre.x >= -1e-8]
            outline = []
            for a, b in zip(pts, pts[1:] + pts[:1]):
                outline.append(a)
                if abs(a.x) < 1e-6 and abs(b.x) < 1e-6:
                    for p in sorted(half, key=lambda p: p.y, reverse=a.y > b.y):
                        z = a.z - (n.x * (p.x - a.x) + n.y * (p.y - a.y)) / n.z
                        outline.append(Vector((p.x, p.y, z)))
            body.face(outline, TAN)
            continue
        if abs(n.x) > 0.8 and abs(centre.x) > 0.9 and -1.06 <= centre.y <= 0.76:
            windows, paint = side, GLASS_SIDE
        elif n.y > 0.6 and 0.74 <= centre.y <= 0.88 and centre.z > 1.4:
            windows, paint = front, GLASS_FRONT
        if windows is None:
            body.faces.append((pts, c))
            continue
        panes, rest = cut(pts, windows)
        for p in rest:
            if mklib.area(p) > 1e-6:
                body.face(p, TAN)
        if q != 2:
            for p in panes:
                if mklib.area(p) > 1e-6:
                    glass.face(p, paint)
    if rear_face is not None:
        outline = clipped_rect(-TAILGATE_WIDTH, TAILGATE_WIDTH, TAILGATE_BOTTOM,
                               TAILGATE_TOP, 0.029, 0.025)
        # Extend the cut through the top edge of the flat fascia.
        outline[4:7] = [(TAILGATE_WIDTH, TAILGATE_TOP), (-TAILGATE_WIDTH, TAILGATE_TOP)]
        _, rest = cut(rear_face, [[("front", outline[3:] + outline[:3])]])
        for p in rest:
            if mklib.area(p) > 1e-6:
                body.face(p, TAN, (0, 0, 1))
        # The loft raises the belly across the entire width at the rear
        # wheel arches. Cut its centre so it cannot intrude into the cargo bay.
        footprint = [(-CARGO_HALF_WIDTH, REAR_Y), (CARGO_HALF_WIDTH, REAR_Y),
                     (CARGO_HALF_WIDTH, CARGO_BULKHEAD_Y), (-CARGO_HALF_WIDTH, CARGO_BULKHEAD_Y)]
        skin = []
        for pts, paint in body.faces:
            bounds_y = [p.y for p in pts]
            if normal(pts).z < -0.5 and min(bounds_y) < CARGO_BULKHEAD_Y and max(bounds_y) > REAR_Y:
                _, remaining = cut(pts, [[("top", footprint)]])
                skin.extend((piece, paint) for piece in remaining if mklib.area(piece) > 1e-8)
            else:
                skin.append((pts, paint))
        body.faces = skin
        body.add(cargo_bay(outline))
        body = hood_intake_well(body)
    return body, glass


# ---------------------------------------------------------------------------------------------
# Parts


def disc(c, r, n, axis, paint, centre_from):
    """A flat n-gon facing away from `centre_from`."""
    c = v3(c)
    pts = mklib.ring(c, r, r, n, axis=axis)
    g = Geo()
    g.face(pts, paint, centre_from)
    return g


def band(g, outer, inner, paint, inside, inward=False):
    """Connect two matching contours with a row of quads."""
    for i, point in enumerate(outer):
        j = (i + 1) % len(outer)
        face = [point, outer[j], inner[j], inner[i]]
        centre = inside
        if inward:
            centre = sum((v3(p) for p in face), Vector()) / 2 - v3(inside)
        g.face(face, paint, centre)


def clipped_rect(x0, x1, z0, z1, corner_x, corner_z):
    return [(x0 + corner_x, z0), (x1 - corner_x, z0), (x1, z0 + corner_z),
            (x1, z1 - corner_z), (x1 - corner_x, z1), (x0 + corner_x, z1),
            (x0, z1 - corner_z), (x0, z0 + corner_z)]


def scale_outline(outline, sx, sy):
    x = sum(p[0] for p in outline) / len(outline)
    y = sum(p[1] for p in outline) / len(outline)
    return [(x + (u - x) * sx, y + (v - y) * sy) for u, v in outline]


def profile_height(s, x):
    """Height of the roof or hood at x on a near-detail loft section."""
    top = half_profile(s, 2)[-5:]
    x = abs(x)
    for (xb, zb), (xa, za) in zip(top, top[1:]):
        if xa <= x <= xb:
            return za + (zb - za) * (x - xa) / (xb - xa)
    return top[0][1]


def rivet_x(g, x, y, z, paint=None, r=0.014):
    """A rivet head on a side panel, painted flat on its face (no volume: the model has no
    textures, a dark square is all a rivet needs at this size)."""
    g.face([(x, y - r, z - r), (x, y + r, z - r), (x, y + r, z + r), (x, y - r, z + r)], paint or RIVET, (0, y, z))


def rivet_y(g, x, y, z, paint=None, r=0.014):
    """A rivet head on a face looking back."""
    g.face([(x - r, y, z - r), (x + r, y, z - r), (x + r, y, z + r), (x - r, y, z + r)], paint or RIVET, (x, 0, z))


def loop(c, axis, r, rod, paint, n=8):
    """A ring of radius `r` round `c` in the plane perpendicular to `axis`, made of `rod`-thick
    bars: a lifting eye, a D-ring, a shackle."""
    c = v3(c)
    pts = []
    for k in range(n):
        a = 2 * math.pi * k / n
        u, w = math.cos(a) * r, math.sin(a) * r
        pts.append(c + {"x": Vector((0, u, w)), "y": Vector((u, 0, w)), "z": Vector((u, w, 0))}[axis])
    g = Geo()
    for a, b in zip(pts, pts[1:] + pts[:1]):
        g.add(frustum(a, b, rod, rod, paint, 4, caps=False))
    return g


def tyre(q):
    """A right-hand wheel round its hub (outer side +x): the tyre and the rim."""
    d = DETAIL[q]
    n = d["wheel_n"]
    g = Geo()
    # The tyre's profile (x, radius) from the inner bead round the tread to the outer one.
    prof = {
        7: [(-0.13, 0.25), (-0.16, 0.33), (-0.165, 0.41), (-0.14, 0.462), (0.14, 0.462), (0.165, 0.41), (0.16, 0.33), (0.13, 0.25)],
        6: [(-0.13, 0.25), (-0.16, 0.35), (-0.15, 0.45), (0.0, 0.468), (0.15, 0.45), (0.16, 0.35), (0.13, 0.25)],
        5: [(-0.13, 0.25), (-0.16, 0.38), (-0.14, 0.462), (0.14, 0.462), (0.16, 0.38), (0.13, 0.25)],
        3: [(-0.15, 0.27), (-0.15, 0.47), (0.15, 0.47), (0.15, 0.27)],
        2: [(-0.15, 0.47), (0.15, 0.47)],
    }[d["tyre"]]
    rings = [[Vector((x, r * math.cos(a), r * math.sin(a))) for x, r in prof]
             for a in (math.tau * (k + 0.5) / n for k in range(n))]
    for k in range(n):
        a, b = rings[k], rings[(k + 1) % n]
        for i in range(len(prof) - 1):
            paint = TREAD_TEXTURE if q == 2 else RUBBER
            g.face([a[i], a[i + 1], b[i + 1], b[i]], paint, Vector((a[i].x + b[i + 1].x, 0, 0)) * 0.5)
    if d["tyre"] == 2:
        # The far levels: the tyre's sides as discs.
        g.add(disc((0.15, 0, 0), 0.47, n, (1, 0, 0), RUBBER, (0, 0, 0)))
        g.add(disc((-0.15, 0, 0), 0.47, n, (1, 0, 0), RUBBER, (0, 0, 0)))
        return g
    rn = d["rim_n"]
    if rn:
        # The two-piece rim (its outer half's flange a little proud), the centre disc dished in,
        # the geared hub's low round cap.
        rim = frustum((-0.12, 0, 0), (0.10, 0, 0), 0.245, 0.245, RIM, rn)
        if q == 2:
            rim.faces = [(pts, RIM_TEXTURE if normal(pts).x > 0.95 else paint)
                         for pts, paint in rim.faces]
        g.add(rim)
        g.add(frustum((0.10, 0, 0), (0.115, 0, 0), 0.245, 0.235, RIM, rn, caps=False))
        g.add(frustum((0.10, 0, 0), (0.12, 0, 0), 0.085, 0.065, RIM, rn))
    else:
        g.add(disc((0.15, 0, 0), 0.27, 6, (1, 0, 0), RIM, (0, 0, 0)))
    return g


def m2(q):
    """The M2 .50 cal heavy machine gun round its trunnion (bore along +y)."""
    d = DETAIL[q]
    n = d["gun_n"]
    g = Geo()
    if d["extras"] <= -2:
        g.add(block(-0.05, 0.05, -0.40, 0.15, -0.05, 0.06, GUNMETAL))
        g.add(block(-0.02, 0.02, 0.15, 1.10, -0.02, 0.02, GUNMETAL))
        return g
    # Receiver, back plate and spade grips, the barrel support and jacket, the barrel and the
    # flash hider.
    g.add(block(-0.07, 0.07, -0.45, 0.13, -0.06, 0.08, GUNMETAL))
    g.add(frustum((0, 0.13, 0.0), (0, 0.32, 0.0), 0.04, 0.04, GUNMETAL, n))
    g.add(frustum((0, 0.32, 0.0), (0, 1.06, 0.0), 0.02, 0.02, GUNMETAL, n))
    g.add(frustum((0, 1.06, 0.0), (0, 1.14, 0.0), 0.03, 0.03, GUNMETAL, n))
    if d["extras"] >= -1:
        for x in (-0.05, 0.05):
            g.add(block(x - 0.015, x + 0.015, -0.56, -0.45, -0.03, 0.05, STEEL))
        # The ammunition can on the left and the feed tray.
        g.add(block(-0.24, -0.08, -0.26, 0.05, -0.14, 0.06, OLIVE))
        g.add(block(-0.09, -0.06, -0.20, 0.00, 0.00, 0.06, STEEL))
    if d["extras"] >= 0:
        # The cradle under it, the rear sight's leaf, the cocking handle.
        g.add(block(-0.05, 0.05, -0.25, 0.10, -0.11, -0.06, STEEL))
        g.add(block(-0.012, 0.012, -0.30, -0.25, 0.08, 0.14, STEEL))
        g.add(block(0.07, 0.10, -0.20, -0.12, -0.01, 0.03, STEEL))
        g.add(block(-0.01, 0.01, 1.00, 1.03, 0.02, 0.06, STEEL))
    if d["extras"] >= 1:
        # The barrel's carrying handle.
        g.add(block(0.020, 0.032, 0.36, 0.42, -0.01, 0.10, STEEL))
        g.add(block(0.020, 0.032, 0.30, 0.48, 0.10, 0.12, STEEL))
    if d["extras"] >= 2:
        # The heat shield's cooling holes as rings on the jacket.
        for y in (0.17, 0.23, 0.29):
            g.add(frustum((0, y, 0.0), (0, y + 0.015, 0.0), 0.043, 0.043, STEEL, n, caps=False))
    return g


def ring_outline(z, radius, n=48):
    return mklib.ring((RING.x, RING.y, z), radius, radius, n, axis=(0, 0, 1), rot=0)


def turret_ring(n):
    """The bearing surround, open over the roof aperture."""
    # The turret's geometry is local to RING, unlike the cut in the roof.
    offset = Vector((RING.x, RING.y, 0))
    loops = [[p - offset for p in ring_outline(z, r, n)]
             for z, r in ((-0.060, RING_OPENING), (-0.059, RING_R), (0.035, RING_R),
                          (0.058, RING_R - 0.018), (0.058, RING_OPENING))]
    g = Geo()
    for i, paint in enumerate((STEEL, BLACK, TAN_DARK, TAN_DARK, UNDER)):
        a, b = loops[i], loops[(i + 1) % len(loops)]
        for k in range(n):
            j = (k + 1) % n
            g.face([a[j], a[k], b[k], b[j]], paint)
    return g


def turret_shields(detail=True):
    """The visible O-GPK panels in the ring's frame, shared with the gunner view."""
    plates, frames, glass = Geo(), Geo(), Geo()
    panel_index = 0

    def panel_paint(vertices, fasteners, direction):
        nonlocal panel_index
        paint = ShieldPaint(panel_index, vertices, fasteners, direction)
        SHIELD_ATLAS[panel_index] = paint
        panel_index += 1
        return paint

    def strip(g, a, b, paint, joined=None):
        for i in range(len(a)):
            j = (i + 1) % len(a)
            if joined is None or not (joined(b[i]) and joined(b[j])):
                g.face([a[i], a[j], b[j], b[i]], paint)

    def panel(at, out, outer, pane, fasteners, joined=None, aperture_at=None):
        front = [at(u, z) for u, z in outer]
        reverse = normal(front).dot(out) < 0
        if reverse:
            front.reverse()
        back = [p - out * 0.033 for p in front]
        strip(plates, back, front, TAN_DARK, joined)
        if not detail:
            plates.face(front, TAN)
            plates.face(back[::-1], TAN)
            return

        window_point = aperture_at or at

        def contour(margin, offset):
            points = [window_point(u, z) + out * offset for u, z in pane(margin)]
            return points[::-1] if reverse else points

        rim = contour(0.026, 0.0)
        trim = contour(0.023, 0.031)
        gasket = contour(0.005, 0.031)
        glazing = contour(0, 0.015)
        opening = contour(0, -0.033)
        paint = panel_paint(front, [window_point(u, z) for u, z in fasteners], out)
        strip(plates, front, rim, paint)
        strip(plates, opening, back, TAN)
        strip(frames, rim, trim, TAN_DARK)
        strip(frames, trim, gasket, TAN)
        strip(frames, gasket, glazing, BLACK)
        strip(frames, glazing, opening, TAN_DARK)
        glass.face(glazing, GLASS_SIDE)

    # Front elevation of the glazed variant: a continuous plate with a
    # radiused U-shaped opening and a pair of L-shaped windows.
    front = [(0.0, 0.091), (0.407, 0.091), (0.407, 0.730),
             (0.075, 0.730), (0.075, 0.385), (0.070, 0.358),
             (0.054, 0.337), (0.030, 0.321), (0.0, 0.314)]

    def front_window(d):
        return [(0.043 - d, 0.137 - d), (0.348 + d, 0.137 - d),
                (0.348 + d, 0.441 + d), (0.165 - d, 0.441 + d),
                (0.165 - d, 0.282 + d), (0.125, 0.282 + d),
                (0.076, 0.282 + d), (0.043 - d, 0.282 + d), (0.043 - d, 0.210)]

    def nose_y(z):
        return 0.858 - 0.245 * (z + 0.012)

    def front_height(z):
        return z - 0.104

    nose_out = Vector((0, 1, 0.245)).normalized()
    for sx in (-1, 1):
        def front_at(x, z):
            z = front_height(z)
            return Vector((sx * x, nose_y(z), z))

        panel(front_at, nose_out, front, front_window,
              ((0.083, 0.111), (0.197, 0.111), (0.319, 0.111), (0.119, 0.386),
               (0.207, 0.479), (0.313, 0.479)), joined=lambda p: abs(p.x) < 1e-6)

    # The two side elevations show one cheek pane on each side, one pane on
    # the left flank and a pair on the longer right flank.
    perimeter = [(0.361, 0.534), (0.596, 0.178), (0.542, -0.700)]
    bottom, top = 0.028, 0.560
    flare = 1.10
    rear_slope = 0.178

    def side_at(a, b, t, z, sx):
        h = (z - bottom) / (top - bottom)
        x = (a[0] + (b[0] - a[0]) * t) * (1 + (flare - 1) * h)
        y = a[1] + (b[1] - a[1]) * t
        y -= rear_slope * h * (perimeter[0][1] - y) / (perimeter[0][1] - perimeter[-1][1])
        # Both right bays use one plane, even though the rear outline rakes out.
        if a == perimeter[1]:
            slope = (b[0] - a[0]) / (b[1] - a[1])
            rise = (flare - 1) * a[0] + slope * rear_slope * (perimeter[0][1] - a[1]) / (perimeter[0][1] - perimeter[-1][1])
            x = a[0] + slope * (y - a[1]) + h * rise
        return Vector((sx * x, y, z))

    for sx in (-1, 1):
        cheek_pane = (0.50, 0.83) if sx < 0 else (0.19, 0.72)
        bays = [(perimeter[0], perimeter[1], 0, 1, *cheek_pane)]
        a, b = perimeter[1:]
        if sx < 0:
            bays.append((a, b, 0, 1, 0.39, 0.64))
        else:
            bays.extend(((a, b, 0, 0.495, 0.14, 0.82), (a, b, 0.495, 1, 0.12, 0.75)))
        for a, b, start, end, left, right in bays:
            width = (end - start) * math.hypot(b[0] - a[0], b[1] - a[1])

            middle = (bottom + top) / 2
            seam_y = side_at(a, b, 0.495, middle, sx).y

            def at(u, z):
                lo_y = side_at(a, b, 0, z, sx).y
                hi_y = side_at(a, b, 1, z, sx).y
                split = (seam_y - lo_y) / (hi_y - lo_y)
                lo = split if start else 0
                hi = split if end < 1 else 1
                return side_at(a, b, lo + (hi - lo) * u / width, z, sx)

            def upright(u, z):
                y_ref = at(u, middle).y
                y0, y1 = at(0, z).y, at(width, z).y
                return at(width * (y_ref - y0) / (y1 - y0), z)

            def side_window(d):
                lo, hi = left * width - d, right * width + d
                return [(lo, 0.204 - d), (hi, 0.204 - d), (hi, 0.455 + d), (lo, 0.455 + d)]

            outer = [(0, bottom), (width, bottom), (width, top), (0, top)]
            out = normal([at(u, z) for u, z in outer])
            if out.x * sx < 0:
                out = -out
            joined = (lambda p: abs(p.y - seam_y) < 1e-6) if start or end < 1 else None
            panel(at, out, outer, side_window,
                  ((width * 0.19, 0.146), (width * 0.70, 0.146),
                   (width * 0.19, 0.543), (width * 0.70, 0.543)),
                  joined=joined, aperture_at=upright)

    a, b = perimeter[-2:]
    rear = [side_at(a, b, 1, z, sx) for sx, z in ((-1, bottom), (1, bottom), (1, top), (-1, top))]
    back_out = normal(rear)
    rear_plate = mklib.extrude(rear, back_out * -0.033, TAN)
    if detail:
        # The shallow box visible on the rear elevation and both side views.
        plates.add(hexa([(-0.299, -0.683, 0.083), (0.299, -0.683, 0.083),
                         (0.299, -0.993, 0.083), (-0.299, -0.993, 0.083),
                         (-0.315, -0.739, 0.302), (0.315, -0.739, 0.302),
                         (0.315, -1.066, 0.302), (-0.315, -1.066, 0.302)], TAN))
        fasteners = [Vector((x, side_at(a, b, 1, z, 1).y, z))
                     for z, span in ((0.11, 0.48), (0.295, 0.51), (0.50, 0.53))
                     for x in (-span, span)]
        paint = panel_paint(rear, fasteners, back_out)
        rear_plate.faces = [(pts, paint if normal(pts).dot(back_out) > 0.95 else colour)
                            for pts, colour in rear_plate.faces]
    plates.add(rear_plate)
    return plates, frames, glass


def turret_mirrors():
    """The small mirrors shown beside the glazed enclosure in plan and elevation."""
    g = Geo()
    outline = clipped_rect(0.642, 0.892, 0.195, 0.489, 0.033, 0.032)
    for sx in (-1, 1):
        frame = [(sx * x, 0.097, z) for x, z in outline]
        for a, b in zip(frame, frame[1:] + frame[:1]):
            g.add(frustum(a, b, 0.009, 0.009, STEEL, 6, caps=False))
        for z in (0.218, 0.470):
            g.add(frustum((sx * 0.58, 0.108, z), (sx * 0.675, 0.097, z), 0.012, 0.012, STEEL, 6))
        mirror = scale_outline(outline, 0.78, 0.85)
        panes = [[(sx * x, y, z) for x, z in mirror] for y in (0.083, 0.114)]
        g.add(tube(panes, BLACK, wound=True))
        g.face([(sx * x, 0.082, z) for x, z in mirror], STEEL, (0, 1, 0.34))
    return g


def turret(q):
    """Build the rotating exterior assembly and its panes."""
    d = DETAIL[q]
    plates, frames, glass = turret_shields(q == 2)
    g = turret_ring(d["ring_n"]).add(plates).add(frames)
    if q == 2:
        g.add(turret_mirrors())
    if q != -2:
        # Keep the existing mount and pivots independent of the visible panels.
        g.add(frustum((0, TRUNNION.y, 0.07), (0, TRUNNION.y, TRUNNION.z - 0.10),
                      0.05, 0.04, STEEL, d["cyl_n"]))
        g.add(block(-0.06, 0.06, TRUNNION.y - 0.06, TRUNNION.y + 0.06,
                    TRUNNION.z - 0.12, TRUNNION.z - 0.08, STEEL))
    if q == 2:
        g.add(block(0.50, 0.55, -0.10, 0.06, 0.07, 0.15, STEEL))
        g.add(block(-0.03, 0.03, 0.62, 0.68, 0.07, 0.30, STEEL))
        g.add(block(0.04, 0.12, TRUNNION.y - 0.30, TRUNNION.y - 0.05, 0.10,
                    TRUNNION.z - 0.12, STEEL))
    return g, glass


def suspension_arm(y, inner_x, outer_x, inner_z, outer_z, spread, width, thickness):
    """Two tapered legs joining the chassis pivots to one upright."""
    arm = Geo()
    for sign in (-1, 1):
        rings = [
            [(x, cy + dy * w, z + dz * thickness)
             for dy, dz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            for x, cy, z, w in (
                (inner_x, y + sign * spread, inner_z, width),
                (outer_x, y + sign * 0.020, outer_z, width * 0.67),
            )
        ]
        arm.add(tube(rings, UNDER))
    return arm


def suspension_spring(x, y, low, high):
    """An open helical coil surrounding the telescopic damper."""
    turns = 5
    steps = 8 * turns
    radius = 0.070
    height = high - low
    rings = []
    for k in range(steps + 1):
        angle = math.tau * turns * k / steps
        c, s = math.cos(angle), math.sin(angle)
        centre = (x + radius * c, y + radius * s, low + height * k / steps)
        tangent = (-radius * s, radius * c, height / (math.tau * turns))
        rings.append(mklib.ring(centre, 0.013, 0.013, 4, axis=tangent))
    return tube(rings, STEEL, wound=True)


def wheel_running_gear(q):
    """Chassis mounts, independent suspension and half shafts at both axles."""
    g = Geo()
    for y in (AXLE_Y, -AXLE_Y):
        roof = max(interpolate(y)["zb"], arch_z(y, q)) + 0.045
        if q == 2 and y < 0:
            roof = min(roof, TAILGATE_BOTTOM - 0.006)
        # Both differentials are carried by a crossmember under the body.
        # The wheel ends overlap the inside rim caps at every detail level.
        end = TRACK_X - 0.105
        shaft_z = WHEEL_Z + 0.065
        g.add(block(-0.385, 0.385, y - 0.21, y + 0.21, 0.60, roof, UNDER))
        if q != 2:
            g.add(block(-0.19, 0.19, y - 0.125, y + 0.125, 0.415, 0.64, UNDER))
            g.add(block(-end, end, y - 0.048, y + 0.048, WHEEL_Z - 0.042, shaft_z + 0.045, UNDER))
            continue
        g.add(frustum((0, y - 0.125, shaft_z), (0, y + 0.125, shaft_z),
                      0.173, 0.173, UNDER, 8, r0b=0.132, r1b=0.132))
        gear = Geo()
        gear.add(frustum((0.15, y, shaft_z), (0.735, y, shaft_z), 0.026, 0.026, UNDER, 8))
        for x in (0.22, 0.71):
            gear.add(frustum((x - 0.038, y, shaft_z), (x + 0.038, y, shaft_z), 0.045, 0.049, STEEL, 8))
        gear.add(frustum((0.75, y, WHEEL_Z), (end, y, WHEEL_Z), 0.102, 0.097, UNDER, 10))
        gear.add(block(0.725, 0.79, y - 0.067, y + 0.067, 0.365, 0.66, UNDER))
        # The lower arms slope down from the chassis towards the geared hub.
        gear.add(suspension_arm(y, 0.34, 0.765, 0.591, 0.394, 0.155, 0.071, 0.032))
        gear.add(suspension_arm(y, 0.37, 0.765, 0.705, 0.641, 0.135, 0.037, 0.021))
        gear.add(block(0.47, 0.679, y - 0.091, y + 0.091, 0.44, 0.48, UNDER))
        gear.add(block(0.345, 0.678, y - 0.094, y + 0.094, 0.77, 0.826, UNDER))
        spring_x = 0.575
        gear.add(frustum((spring_x, y, 0.465), (spring_x, y, 0.66), 0.033, 0.033, UNDER, 8))
        gear.add(frustum((spring_x, y, 0.65), (spring_x, y, 0.79), 0.019, 0.019, STEEL, 8))
        gear.add(suspension_spring(spring_x, y, 0.481, 0.779))
        g.add(gear).add(gear.mirrored())
    return g


def nose():
    """The inset grille, headlamps and bumper of the near model."""
    g = Geo()
    y = NOSE_Y
    rim = clipped_rect(-0.664, 0.664, 0.777, 1.089, 0.026, 0.022)
    mount = clipped_rect(-0.663, 0.663, 0.770, 1.102, 0.031, 0.029)
    band(g, [(x, y, z) for x, z in rim], [(x, 2.298, z) for x, z in mount],
         TAN_DARK, (0, 2.35, 0.93))
    # The radiator sits behind a continuous stamped panel with seven open slots.
    # Split the panel into bays so neighbouring strips meet along their entire edge.
    for k in range(7):
        a = (k - 3.5) * 0.094
        b = a + 0.094
        x = (a + b) / 2
        perimeter = [(a, 0.777), (b, 0.777), (b, 0.858), (b, 1.027),
                     (b, 1.089), (a, 1.089), (a, 1.027), (a, 0.858)]
        slot = clipped_rect(x - 0.035, x + 0.035, 0.839, 1.047, 0.016, 0.025)
        front = [(u, y, z) for u, z in perimeter]
        opening = [(u, y, z) for u, z in slot]
        floor = [(u, 2.362, z) for u, z in slot]
        inside = (x, 2.30, 0.95)
        band(g, front, opening, TAN, inside)
        # Straight recess walls keep each slot's outline through its depth.
        band(g, opening, floor, UNDER, (x, 2.38, 0.95), inward=True)
        g.face(floor, GRILLE_TEXTURE, inside)
    for sx in (-1, 1):
        perimeter = [(0.329, 0.777), (0.638, 0.777), (0.664, 0.799),
                     (0.664, 1.067), (0.638, 1.089), (0.329, 1.089),
                     (0.329, 1.027), (0.329, 0.858)]
        recess = clipped_rect(0.351, 0.628, 0.803, 1.072, 0.029, 0.029)
        well = clipped_rect(0.365, 0.614, 0.818, 1.060, 0.027, 0.027)
        c = sx * HEAD_X
        front = [(sx * u, y, z) for u, z in perimeter]
        lip = [(sx * u, y, z) for u, z in recess]
        back = [(sx * u, y - 0.046, z) for u, z in well]
        band(g, front, lip, TAN, (c, 2.32, HEAD_Z))
        band(g, lip, back, TAN_DARK, (c, y - 0.02, HEAD_Z), inward=True)
        g.face(back, DARK, (c, 2.31, HEAD_Z))
        lamp = frustum((c, y - 0.048, HEAD_Z), (c, y - 0.018, HEAD_Z),
                       HEAD_RADIUS, HEAD_RADIUS, TAN_DARK, 16)
        lamp.faces = [(pts, HEAD_TEXTURE if normal(pts).y > 0.99 else paint)
                      for pts, paint in lamp.faces]
        g.add(lamp)
        # The projecting return below the fender and the marker on its corner.
        xa, xb = sorted((sx * 0.70, sx * 1.03))
        g.add(block(xa, xb, 2.21, 2.326, 0.879, 0.909, TAN))
        c = (sx * INDICATOR_X, 2.279, INDICATOR_Z)
        indicator = frustum(c, (c[0], 2.320, c[2]), INDICATOR_RADIUS, INDICATOR_RADIUS, TAN_DARK, 12)
        indicator.faces = [(pts, AMBER_TEXTURE if normal(pts).y > 0.99 else paint)
                           for pts, paint in indicator.faces]
        g.add(indicator)
        g.add(frustum((sx * 1.043, 2.108, 1.012), (sx * 1.077, 2.108, 1.012),
                      0.041, 0.039, TAN_DARK, 8))
        g.add(frustum((sx * 1.077, 2.108, 1.012), (sx * 1.082, 2.108, 1.012),
                      0.033, 0.030, AMBER, 8))
        # Small raised repeater above the circular reflector.
        profile = [(2.016, 1.057), (2.100, 1.057), (2.115, 1.071),
                   (2.108, 1.106), (2.029, 1.112), (2.013, 1.093)]
        repeater = mklib.side_prism(profile, *sorted((sx * 1.039, sx * 1.075)), TAN_DARK)
        repeater.faces = [(pts, AMBER if normal(pts).x * sx > 0.99 else paint)
                          for pts, paint in repeater.faces]
        g.add(repeater)
        g.add(block(sx * 0.39 - 0.052, sx * 0.39 + 0.052, 2.421, 2.451, 0.65, 0.75, STEEL))
        g.add(loop((sx * 0.39, 2.450, 0.626), "y", 0.055, 0.011, STEEL))
    # The smaller round housing beside the left indicator in the front elevation.
    g.add(frustum((-0.733, 2.282, 1.043), (-0.733, 2.318, 1.043),
                  0.057, 0.050, TAN_DARK, 12))
    g.add(disc((-0.733, 2.322, 1.043), 0.037, 12, (0, 1, 0), DARK, (-0.733, 0, 1.043)))
    # Stamp the square opening through both faces of the bumper plate.
    perimeter = clipped_rect(-0.54, 0.54, 0.50, 0.78, 0.038, 0.028)
    aperture = clipped_rect(-0.105, 0.105, 0.576, 0.697, 0.010, 0.010)
    front = [(x, 2.424, z) for x, z in perimeter]
    back = [(x, 2.388, z) for x, z in perimeter]
    hole_front = [(x, 2.424, z) for x, z in aperture]
    hole_back = [(x, 2.388, z) for x, z in aperture]
    band(g, front, hole_front, BLACK, (0, 2.388, 0.64))
    band(g, back, hole_back, BLACK, (0, 2.424, 0.64))
    band(g, front, back, BLACK, (0, 2.40, 0.64))
    band(g, hole_front, hole_back, BLACK, (0, 2.40, 0.64), inward=True)
    g.add(block(-0.54, 0.54, 2.290, 2.420, 0.769, 0.787, STEEL))
    return g


def hood():
    """A slatted vent on the hood crown plus the latches and lifting eyes."""
    g = Geo()
    def point(x, y, rise):
        return (x, y, profile_height(interpolate(y), x) + rise)

    def skin(y0, y1, half0, half1, rise0, rise1, paint):
        for sx in (-1, 1):
            g.face([point(0, y0, rise0), point(sx * half0, y0, rise0),
                    point(sx * half1, y1, rise1), point(0, y1, rise1)], paint, (0, 1.7, 0))

    # The plan view gives a rectangular vent and paired eyes alongside it.
    skin(2.139, 1.445, 0.368, 0.368, 0.013, 0.013, TAN_DARK)
    skin(2.111, 1.471, 0.331, 0.331, 0.017, 0.017, DARK)
    for k in range(10):
        y = 2.107 - k * 0.064
        skin(y, y - 0.033, 0.331, 0.331, 0.031, 0.021, TAN)
        skin(y, y, 0.331, 0.331, 0.017, 0.031, TAN_DARK)
    for sx in (-1, 1):
        z = point(sx * 0.478, 1.525, 0.017)[2]
        g.add(block(sx * 0.478 - 0.054, sx * 0.478 + 0.054, 1.442, 1.607, z - 0.018, z, TAN_DARK))
        g.add(loop((sx * 0.478, 1.525, z + 0.044), "x", 0.045, 0.010, STEEL))
        g.add(frustum((sx * 1.071, 1.03, 1.12), (sx * 1.066, 0.94, 1.255),
                      0.024, 0.023, BLACK, 6))
        g.add(block(sx * 1.065 - 0.021, sx * 1.065 + 0.021, 0.918, 0.977, 1.238, 1.27, TAN_DARK))
    return g


def front_end(q):
    """The bumper and grille at each distance."""
    if q == 2:
        return nose().add(hood())
    if q == -2:
        return block(-0.95, 0.95, 2.30, 2.40, 0.56, 0.76, STEEL)

    y = 2.30
    g = block(-0.54, 0.54, y, 2.42, 0.50, 0.78, BLACK)
    for k in range(3):
        x = -0.36 + 0.72 * (k + 0.5) / 3
        w = 0.72 / 3 * 0.30
        g.face([(x - w, y + 0.003, 0.86), (x + w, y + 0.003, 0.86),
                (x + w, y + 0.003, 1.07), (x - w, y + 0.003, 1.07)], DARK, (x, 0, 0.96))
    n = DETAIL[q]["cyl_n"]
    for x in (-0.55, 0.55):
        g.add(frustum((x, y, 0.97), (x, y + 0.04, 0.97), 0.135, 0.125, TAN_DARK, n))
        g.add(disc((x, y + 0.043, 0.97), 0.105, n, (0, 1, 0), LAMP, (x, 0, 0.97)))
    return g


def roof_back_y(x):
    """Plan-view outline shared by the roof return and the cargo shoulder."""
    t = min(1.0, max(0.0, (abs(x) - 0.949) / 0.178))
    return -1.065 + 0.047 * t


def roof_edge():
    """The straight sloped eaves and the folded rear edge of the cab roof."""
    g = Geo()
    # Front and top elevations show a single flat slope and a narrow hem.
    section = [(0.856, 1.834), (0.949, 1.842), (1.122, 1.775), (1.127, 1.759)]
    front = [(x, 0.793 + (x - 0.856) * 0.145, z) for x, z in section]
    back = [(x, roof_back_y(x), z) for x, z in section]
    join_y = -0.990
    inner_join = (section[0][0], join_y, section[0][1])
    for i in range(len(section) - 1):
        face = [front[i], back[i], back[i + 1], front[i + 1]]
        if i == 0:
            face.insert(1, inner_join)
        g.face(face, TAN if i < 2 else TAN_DARK, (0.92, 0, 1.77))

    a, b = front[-1], back[-1]
    g.face([a, b, (1.079, b[1], 1.747), (1.079, a[1], 1.747)], BLACK, (0, 0, 2.0))

    # The rear return follows the angled cuts in the plan view.
    rear = [(0.0, roof_back_y(0), 1.841), (0.62, roof_back_y(0.62), 1.837), *back]
    leading = [(0.0, join_y, 1.844), (0.62, join_y, 1.840), inner_join]
    for i in range(len(leading) - 1):
        g.face([leading[i], rear[i], rear[i + 1], leading[i + 1]], TAN, (0, -1.0, 1.5))

    seal = [(x, y - 0.005, z - 0.013) for x, y, z in rear]
    land = [(x, y - 0.010, z - 0.021) for x, y, z in rear]
    for i in range(len(rear) - 1):
        g.face([rear[i], seal[i], seal[i + 1], rear[i + 1]], TAN_DARK, (0, 0, 1.69))
        g.face([seal[i], land[i], land[i + 1], seal[i + 1]], BLACK, (0, 0, 1.69))

    for y in (0.58, 0.27, -0.12, -0.49, -0.82):
        g.add(frustum((1.045, y, 1.802), (1.048, y, 1.811), 0.010, 0.008, TAN_DARK, 6))
    # Trapezoidal reinforcement above the pillar between the two doors.
    tab = [(0.974, -0.231, 1.838), (0.974, -0.022, 1.838), (1.125, -0.098, 1.778),
           (1.125, -0.156, 1.778)]
    g.add(mklib.extrude(tab, (0, 0, -0.008), TAN_DARK))
    for y in (-0.205, -0.051):
        g.add(frustum((0.993, y, 1.827), (0.996, y, 1.833), 0.009, 0.007, TAN_DARK, 6))
    return g.add(g.mirrored())


def quarter_point(y, z, offset=0.0):
    """Project a side-elevation point onto the rear quarter's outer skin."""
    section = interpolate(y)
    section["zb"] = max(section["zb"], arch_z(y))
    section["zbelt"] = max(section["zbelt"], section["zb"] + 0.10)
    section["zs"] = max(section["zs"], section["zbelt"] + 0.04)
    side = half_profile(section, 2)[2:6]
    for (x0, z0), (x1, z1) in zip(side, side[1:]):
        if z <= z1:
            t = min(1.0, max(0.0, (z - z0) / (z1 - z0)))
            return Vector((x0 + t * (x1 - x0) + offset, y, z))
    return Vector((side[-1][0] + offset, y, z))


def rear_shoulder():
    """Overlap across the cargo deck, with a cheek following the rear door."""
    g = Geo()
    # The cheek follows the rear door below the eaves. Its upper edge is set
    # back from the roof return to leave a visible joint between the panels.
    cheek_starts = (-1.087, -1.073, -1.061)
    ends = (-1.349, -1.369, -1.408, -1.447, -1.475, *([SHOULDER_Y] * 5))

    def point(y, index, stand_off):
        p = [Vector(pair) for pair in half_profile(interpolate(y), 2)]
        if index == 0:
            return quarter_point(y, 1.367 + (y + 1.10) * 0.080, stand_off)
        knee = Vector((0.949, profile_height(interpolate(y), 0.949)))
        section = [p[4], p[4].lerp(p[5], 0.53), *p[5:8], knee, *p[8:]]
        x, z = section[index - 1]
        angle = min(1.0, max(0.0, (index - 2) / 4)) * math.pi / 2
        return Vector((x + stand_off * math.cos(angle), y, z + stand_off * math.sin(angle)))

    starts = list(cheek_starts)
    for i in range(len(starts), len(ends)):
        y = roof_back_y(point(-1.10, i, 0.018).x) - 0.027
        starts.append(roof_back_y(point(y, i, 0.018).x) - 0.027)
    foot = [point(y + 0.006, i, 0.001) for i, y in enumerate(starts)]
    start = [point(y, i, 0.018) for i, y in enumerate(starts)]
    lip = [point(y, i, 0.022) for i, y in enumerate(ends)]
    crease = [point(y - 0.006, i, 0.005) for i, y in enumerate(ends)]
    land = [point(y - 0.014, i, 0.0015) for i, y in enumerate(ends)]
    for i in range(len(ends) - 1):
        inside = (0, -1.3, 0.7)
        for a, b, paint in ((foot, start, TAN_DARK), (start, lip, TAN),
                            (lip, crease, TAN_DARK), (crease, land, BLACK)):
            g.face([a[i], b[i], b[i + 1], a[i + 1]], paint, inside)
    g.face([foot[0], start[0], lip[0], crease[0], land[0]], TAN_DARK, (0, -1.22, 1.5))
    return g.add(g.mirrored())


def lid_fittings():
    """The latch and narrow lower edge of the removable cargo lid."""
    g = Geo()
    z = REAR_JOINT_Z
    g.add(block(-0.660, 0.660, REAR_Y - 0.012, REAR_Y + 0.006, z, z + 0.011, TAN_DARK))
    # Hinge leaves at the top and the recessed latch bezel at the rounded end.
    for x in (-0.44, 0.44):
        plate = [(u, y, profile_height(interpolate(y), u) + 0.022)
                 for u, y in ((x - 0.060, SHOULDER_Y + 0.028), (x + 0.060, SHOULDER_Y + 0.028),
                              (x + 0.060, SHOULDER_Y - 0.052), (x - 0.060, SHOULDER_Y - 0.052))]
        g.add(mklib.extrude(plate, (0, 0, 0.013), TAN_DARK))
    g.add(block(-0.099, 0.099, -2.333, -2.28, z + 0.018, z + 0.183, TAN_DARK))
    g.add(block(-0.073, 0.073, -2.340, -2.33, z + 0.043, z + 0.151, BLACK))
    g.add(frustum((-0.072, -2.346, z + 0.100), (0.072, -2.346, z + 0.100),
                  0.013, 0.013, STEEL, 6))
    return g


def cargo_bay(outline):
    """The threshold, cargo liner and fixed halves of the lower hinges."""
    g = Geo()
    flange = [(x, REAR_Y, z) for x, z in outline]
    rim = [(0.986 * x, REAR_Y + 0.039, z) for x, z in outline]
    inner = [(x, CARGO_BULKHEAD_Y, z) for x, _, z in rim]
    center = (0, REAR_Y + 0.08, (TAILGATE_TOP + TAILGATE_BOTTOM) / 2)
    band(g, flange, rim, BLACK, center, inward=True)
    for i, a in enumerate(rim):
        j = (i + 1) % len(rim)
        if a[2] == TAILGATE_TOP and rim[j][2] == TAILGATE_TOP:
            continue
        face = [a, rim[j], inner[j], inner[i]]
        midpoint = sum((v3(p) for p in face), Vector()) / 2
        g.face(face, INTERIOR, midpoint - v3(center))
    # Upper inner quarters follow the side rails of the removable lid.
    for sx in (-1, 1):
        x = sx * CARGO_HALF_WIDTH
        rail = [(x, s["y"], lid_height(s, 0.662) - 0.025) for s in stations(2)
                if REAR_Y <= s["y"] <= LID_START_Y]
        rail = sorted(rail, key=lambda p: p[1])
        for a, b in zip(rail, rail[1:]):
            low = TAILGATE_TOP - 0.008
            g.face([a, b, (x, b[1], low), (x, a[1], low)], INTERIOR, (sx * 2, a[1], low))
    y = CARGO_BULKHEAD_Y
    roof = [(-CARGO_HALF_WIDTH, y, profile_height(interpolate(y), CARGO_HALF_WIDTH) - 0.018),
            (0, y, profile_height(interpolate(y), 0) - 0.018),
            (CARGO_HALF_WIDTH, y, profile_height(interpolate(y), CARGO_HALF_WIDTH) - 0.018)]
    g.face([(-CARGO_HALF_WIDTH, y, TAILGATE_BOTTOM), *roof,
            (CARGO_HALF_WIDTH, y, TAILGATE_BOTTOM)], DARK_FILL, (0, y + 0.1, 1))
    # Cargo floor backing underneath the liner, between the two rear arches.
    g.add(block(-CARGO_HALF_WIDTH, CARGO_HALF_WIDTH, REAR_Y + 0.012, CARGO_BULKHEAD_Y,
                TAILGATE_BOTTOM - 0.033, TAILGATE_BOTTOM - 0.003, UNDER))
    for x in TAILGATE_HINGES:
        y, z = TAILGATE_PIVOT.y, TAILGATE_PIVOT.z
        g.add(block(x - 0.079, x + 0.079, y + 0.003, REAR_Y + 0.019,
                    z - 0.039, z - 0.014, TAN_DARK))
        for a, b in ((x - 0.078, x - 0.047), (x + 0.047, x + 0.078)):
            g.add(frustum((a, y, z), (b, y, z), 0.019, 0.019, TAN_DARK, 8))
    return g


def tailgate():
    """Lower pressed panel, its handle and the rotating halves of the hinges."""
    g = Geo()
    y = REAR_Y - 0.004
    top = TAILGATE_TOP - 0.003
    sheet = [(-0.648, 0.851), (0.648, 0.851), (0.686, 0.882), (0.686, top - 0.006),
             (0.680, top), (-0.680, top), (-0.686, top - 0.006), (-0.686, 0.882)]
    stamp = clipped_rect(-0.538, 0.538, 0.923, 1.179, 0.038, 0.030)
    inset = clipped_rect(-0.502, 0.502, 0.949, 1.153, 0.032, 0.026)
    outer = [(x, y, z) for x, z in sheet]
    rim = [(x, y, z) for x, z in stamp]
    floor = [(x, y + 0.027, z) for x, z in inset]
    back = [(x, y + 0.050, z) for x, z in sheet]
    inside = (0, y + 0.047, 1.03)
    band(g, outer, rim, TAN, inside)
    band(g, rim, floor, TAN_DARK, inside)
    band(g, outer, back, TAN_DARK, inside)
    g.face(floor, TAN, inside)
    g.face(back, TAN_DARK, (0, y, 1.03))
    for x in TAILGATE_HINGES:
        hy, hz = TAILGATE_PIVOT.y, TAILGATE_PIVOT.z
        g.add(block(x - 0.044, x + 0.044, hy + 0.002, y + 0.005, hz, hz + 0.065, TAN_DARK))
        g.add(frustum((x - 0.045, hy, hz), (x + 0.045, hy, hz), 0.019, 0.019, TAN_DARK, 8))
        g.add(block(x - 0.025, x + 0.025, y - 0.015, y + 0.001, 1.172, 1.198, TAN_DARK))
    handle_y = y - 0.024
    for x in (-0.061, 0.061):
        g.add(block(x - 0.012, x + 0.012, handle_y, y + 0.003, 0.895, 0.924, TAN_DARK))
    g.add(frustum((-0.061, handle_y, 0.910), (0.061, handle_y, 0.910), 0.009, 0.009, STEEL, 6))
    for x in (-0.45, -0.30, -0.15, 0, 0.15, 0.30, 0.45):
        rivet_y(g, x, y + 0.025, 0.972, r=0.005)
    return g.transformed(lambda p: p - TAILGATE_PIVOT)


def mud_flap_mount():
    """One pressed, triangular bracket and the flexible flap clamped below."""
    g = Geo()
    y = REAR_Y
    outline = [(0.713, 0.592), (1.053, 0.592), (1.067, 0.619), (1.043, 0.651),
               (1.051, 0.677), (0.922, 0.810), (0.853, 0.810), (0.750, 0.686),
               (0.753, 0.659), (0.711, 0.624)]
    g.add(mklib.extrude([(x, y - 0.155, z) for x, z in outline], (0, 0.057, 0), BLACK))
    flap = clipped_rect(0.726, 1.045, 0.135, 0.608, 0.013, 0.019)
    g.add(mklib.extrude([(x, y - 0.148, z) for x, z in flap], (0, 0.018, 0), RUBBER))
    for x, z in ((0.751, 0.621), (0.818, 0.621), (0.957, 0.621), (1.023, 0.621),
                 (0.884, 0.747), (0.884, 0.785)):
        rivet_y(g, x, y - 0.157, z, paint=STEEL, r=0.009)
    return g


def rear_end(q):
    e = DETAIL[q]["extras"]
    g = Geo()
    if e <= -2:
        return g
    y = REAR_Y
    n = DETAIL[q]["cyl_n"]
    # The black bumper bar across the back (photographs): its raised centre section, the top
    # flange and the bolts along its face.
    g.add(block(-1.00, 1.00, y - 0.10, y, 0.56, 0.78, BLACK))
    for sx in (-1, 1):
        # Tail lights mount to the flat rear panel. The separate side markers
        # sit forward of the corner, below the rectangular grille.
        x = sx * TAIL_X
        lamp = frustum((x, y, TAIL_Z), (x, y - 0.032, TAIL_Z), TAIL_RADIUS, TAIL_RADIUS, STEEL, n)
        lamp.faces = [(pts, TAIL_TEXTURE if normal(pts).y < -0.99 else paint)
                      for pts, paint in lamp.faces]
        g.add(lamp)
        if e >= 0:
            g.add(frustum((sx * 1.018, y, 0.974), (sx * 1.018, y - 0.020, 0.974),
                          0.041, 0.037, RED, 8))
            for yy, z, r in ((-2.235, 0.962, 0.035), (-2.213, 0.873, 0.024)):
                g.add(frustum((sx * 1.055, yy, z), (sx * 1.075, yy, z),
                              r + 0.006, r + 0.004, TAN_DARK, 8))
                g.add(disc((sx * 1.077, yy, z), r, 8, (1, 0, 0), RED, (0, yy, z)))
    if e >= 0:
        g.add(block(-0.40, 0.40, y - 0.115, y - 0.10, 0.60, 0.76, BLACK))
        g.add(block(-1.00, 1.00, y - 0.12, y, 0.78, 0.805, BLACK))
        # The tie-down rings hanging on the bumper's back, the end brackets and the mud flaps
        # bolted under them.
        for x in (-0.86, -0.52, 0.52, 0.86):
            g.add(block(x - 0.04, x + 0.04, y - 0.125, y - 0.10, 0.68, 0.74, STEEL))
            g.add(loop((x, y - 0.135, 0.62), "y", 0.055, 0.012, STEEL))
        mount = mud_flap_mount()
        g.add(mount).add(mount.mirrored())
        # The pintle hook.
        g.add(block(-0.08, 0.08, y - 0.24, y - 0.10, 0.60, 0.72, STEEL))
        g.add(loop((0, y - 0.31, 0.66), "z", 0.05, 0.016, STEEL))
        # The rear deck's lid latch on its rear edge.
        g.add(rear_shoulder())
    if e >= 1:
        # Flat fasteners down the fixed lamp-panel corners.
        yr = y - 0.002
        for sx in (-1, 1):
            for k in range(5):
                rivet_y(g, sx * 0.97, yr, 1.04 + 0.07 * k)
    return g


def wheel_lips():
    """The small returns around the wheel openings."""
    g = Geo()
    sections = stations(2)
    for sx in (-1, 1):
        for a, b in zip(sections, sections[1:]):
            if all(arch_z(s["y"]) > 0 for s in (a, b)) and b["y"] - a["y"] > -0.22:
                def return_edge(s):
                    x, z = half_profile(s, 2)[2]
                    y = s["y"]
                    return [(sx * (x - 0.025), y, z - 0.030),
                            (sx * (x + 0.019), y, z - 0.019),
                            (sx * (x + 0.022), y, z + 0.006),
                            (sx * x, y, z + 0.027)]
                ra, rb = return_edge(a), return_edge(b)
                for i, paint in enumerate((TAN_DARK, TAN, TAN)):
                    g.face([ra[i], rb[i], rb[i + 1], ra[i + 1]], paint, (0, a["y"], a["zb"] + 0.08))

    return g


def quarter_vent():
    """A recessed mesh grille below the cheek plate, with a slim mounting rim."""
    g = Geo()
    front, rear, height = -1.410, -2.266, 0.145
    bottom = 1.085

    def vertex(u, v, depth):
        y = front - u
        return quarter_point(y, bottom + v, depth)

    def rect(inset, depth):
        return [vertex(u, v, depth) for u, v in
                ((inset, inset), (front - rear - inset, inset),
                 (front - rear - inset, height - inset), (inset, height - inset))]

    inside = (0, (front + rear) / 2, 1.24)
    inner = rect(0.014, 0.020)
    recess = rect(0.018, 0.009)
    band(g, rect(0, 0.018), inner, STEEL, inside)
    band(g, inner, recess, UNDER, inside)
    g.face(recess, BLACK, inside)

    # Diagonal strands on staggered planes sit forward of the black backing.
    # Their ends are clipped to the opening so the rim remains clear.
    left, right = 0.020, front - rear - 0.020
    floor, top = 0.020, height - 0.020
    for direction, depth in ((-1, 0.012), (1, 0.014)):
        for row in range(-5, 38):
            u = left + row * 0.023
            stripe = [Vector((x, z, 0)) for x, z in
                      ((u, floor), (u + 0.0026, floor),
                       (u + direction * 0.092 + 0.0026, top), (u + direction * 0.092, top))]
            stripe = mklib.clip(stripe, lambda p: p.x - left, True)
            if stripe:
                stripe = mklib.clip(stripe, lambda p: right - p.x, True)
            if stripe:
                g.face([vertex(p.x, p.y, depth) for p in stripe], STEEL, inside)
    for u in (0.009, (front - rear) / 2, front - rear - 0.009):
        for v in (0.008, height - 0.008):
            p = vertex(u, v, 0.018)
            g.add(disc((p.x + 0.002, p.y, p.z), 0.0048, 6, (1, 0, 0), TAN_DARK, inside))
    return g.add(g.mirrored())


def front_quarter_covers():
    """The polygonal covers between the front wheel openings and door hinges."""
    g = Geo()
    outline = [(0.794, 0.774), (0.754, 0.857), (0.754, 1.096), (0.811, 1.205),
               (0.867, 1.235), (0.986, 1.199), (1.095, 1.113), (1.147, 1.022),
               (1.017, 0.844), (0.920, 0.781)]
    outer = [(quarter_point(y, z, 0.034).x, y, z) for y, z in scale_outline(outline, 0.96, 0.96)]
    root = [quarter_point(y, z, 0.002) for y, z in outline]
    band(g, root, outer, TAN_DARK, (0, 0.93, 1.02))
    g.face(outer, TAN, (0, 0.93, 1.02))
    for y, z in ((0.785, 1.045), (0.864, 1.167), (1.069, 1.049),
                  (0.947, 0.853), (0.806, 0.834)):
        c = quarter_point(y, z, 0.039)
        g.add(frustum(c, c + Vector((0.008, 0, 0)), 0.012, 0.009, TAN_DARK, 6))
    return g.add(g.mirrored())


def mirrors():
    """The offset mirror frames as projected in the plan and front elevation."""
    g = Geo()
    for sx in (-1, 1):
        z = 1.469 if sx > 0 else 1.295
        y = 0.739
        outline = clipped_rect(1.335, 1.537, z - 0.163, z + 0.163, 0.035, 0.036)
        frame = [(sx * x, y, h) for x, h in outline]
        for a, b in zip(frame, frame[1:] + frame[:1]):
            g.add(frustum(a, b, 0.010, 0.010, STEEL, 6, caps=False))
        for dz in (-0.138, 0.138):
            g.add(frustum((sx * 1.105, y - 0.019, z + dz), (sx * 1.355, y, z + dz),
                          0.013, 0.013, STEEL, 6))
        housing = scale_outline(outline, 0.81, 0.86)
        rings = [[(sx * x, yy, h) for x, h in housing] for yy in (y - 0.016, y + 0.020)]
        g.add(tube(rings, BLACK, wound=True))
        g.face([(sx * x, y - 0.017, h) for x, h in scale_outline(housing, 0.88, 0.91)],
               STEEL, (0, 1, z))
    return g


def fuel_recess_trim():
    """The circular trim ahead of the grille on the right elevation."""
    g = Geo()
    y, z = -1.203, 1.072
    x = quarter_point(y, z, 0.023).x
    g.add(disc((x - 0.007, y, z), 0.090, 16, (1, 0, 0), DARK, (0, y, z)))
    loops = [mklib.ring((xx, y, z), r, r, 16, axis=(1, 0, 0))
             for xx, r in ((x - 0.009, 0.103), (x + 0.006, 0.100), (x + 0.005, 0.089))]
    for a, b in zip(loops, loops[1:]):
        band(g, a, b, TAN_DARK, (0, y, z))
    g.add(frustum((x - 0.006, y, z - 0.029), (x + 0.012, y, z - 0.029), 0.037, 0.035, STEEL, 10))
    return g


def sides(q):
    """Mirrors, the windshield-side air intake, and rear quarter trim."""
    e = DETAIL[q]["extras"]
    n = DETAIL[q]["cyl_n"]
    g = Geo()
    if e <= -2:
        return g
    if q != 2:
        for sx in (-1, 1):
            # Two simple blocks keep the distant mirror silhouette.
            a, b = sorted((sx * 1.09, sx * 1.26))
            g.add(block(a, b, 0.80, 0.84, 1.40, 1.43, STEEL))
            g.add(block(sx * 1.22 - 0.03, sx * 1.22 + 0.03, 0.78, 0.86, 1.40, 1.70, STEEL))
    # The engine's air intake up the right of the windshield.
    nn = 20 if q == 2 else n
    x0, y0 = INTAKE_XY
    if q == 2:
        g.add(frustum((x0, y0, INTAKE_FLOOR_Z - 0.006), (x0, y0, 1.330),
                      0.079, 0.069, BLACK, nn))
        g.add(frustum((x0, y0, 1.330), (x0, y0, 1.340), 0.070, 0.067, STEEL, nn))
    else:
        g.add(frustum((x0, y0, 1.26), (x0, y0, 1.34), 0.088, 0.066, TAN_DARK, nn))
    g.add(frustum((x0, y0, 1.34), (x0, y0, 1.86), 0.066, 0.066, TAN_DARK, nn))
    # The mushroom head: the neck flaring out to a rim, then the domed top.
    for za_, zb_, ra_, rb_ in ((1.86, 1.90, 0.066, 0.118), (1.90, 1.93, 0.118, 0.122), (1.93, 1.96, 0.122, 0.095),
                               (1.96, 1.98, 0.095, 0.050)):
        g.add(frustum((x0, y0, za_), (x0, y0, zb_), ra_, rb_, TAN_DARK, nn))
    if q == 2:
        g.add(mirrors()).add(wheel_lips()).add(quarter_vent()).add(roof_edge()).add(front_quarter_covers()).add(fuel_recess_trim())
    return g


def side_window(sx, bounds, travel):
    """Fixed folded cassette and a separate glazed sash on two guides."""
    g = Geo()
    front, rear = bounds
    low, high = SIDE_WINDOW_Z
    mid = (front + rear) / 2

    def fitting(x0, x1, y0, y1, z0, z1, paint):
        xa, xb = sorted((sx * x0, sx * x1))
        g.add(block(xa, xb, y0, y1, z0, z1, paint))

    # Hemmed top and bottom lips. The return folds leave a visible cavity at
    # the back of the cassette, where the rails extend past the outer cover.
    lip = [(1.123, 0.071), (1.166, 0.071), (1.192, 0.063), (1.211, 0.050),
           (1.220, 0.029), (1.220, -0.005), (1.208, -0.005), (1.208, 0.027),
           (1.199, 0.043), (1.181, 0.053), (1.123, 0.056)]
    for edge_z, direction in ((high, 1), (low, -1)):
        sections = [[(sx * x, y, edge_z + direction * dz) for x, dz in lip]
                    for y in (rear + 0.021, front + 0.032)]
        g.add(tube(sections, TAN, wound=True))
        rail_z = edge_z + direction * 0.029
        g.add(frustum((sx * 1.163, rear - travel - 0.026, rail_z),
                      (sx * 1.163, front + 0.024, rail_z), 0.012, 0.012, STEEL, 8))
        z = edge_z + direction * 0.014
        strip = clipped_rect(rear + 0.035, front + 0.015, z - 0.012, z + 0.012, 0.008, 0.005)
        g.add(tube([[(sx * x, y, h) for y, h in strip] for x in (1.219, 1.226)], TAN_DARK))
        for y in (rear + 0.064, mid, front - 0.015):
            g.add(frustum((sx * 1.226, y, z), (sx * 1.234, y, z), 0.011, 0.008, TAN_DARK, 6))
        for y in (rear + 0.067, mid, front - 0.019):
            z = edge_z + direction * 0.052
            fitting(1.126, 1.183, y - 0.016, y + 0.016, z - 0.012, z + 0.012, TAN_DARK)

    fitting(1.168, 1.217, front - 0.011, front + 0.032, low - 0.011, high + 0.011, TAN)
    fitting(1.183, 1.213, rear + 0.021, rear + 0.044, low - 0.007, high + 0.007, TAN)
    for y0, y1, x1, paint in ((rear - 0.043, rear - 0.023, 1.188, TAN_DARK),
                               (rear - 0.066, rear - 0.049, 1.169, TAN)):
        fitting(1.126, x1, y0, y1, low - 0.036, high + 0.035, paint)

    # The sash runs inside the cassette and extends behind it in the open pose.
    # Its frame and glass are independent of the aperture through the door skin.
    yr, yf = rear - travel - 0.008, front - travel + 0.004
    contours = []
    for x, inset, dz in ((1.142, 0.0, 0.024), (1.178, 0.0, 0.024),
                         (1.178, 0.019, 0.005), (1.166, 0.024, 0.0)):
        points = clipped_rect(yr + inset, yf - inset, low - dz, high + dz, 0.008, 0.008)
        contours.append([(sx * x, y, z) for y, z in points])
    inside = (0, (yr + yf) / 2, (low + high) / 2)
    for a, b, paint in zip(contours, contours[1:], (TAN_DARK, TAN, BLACK)):
        band(g, a, b, paint, inside)
    glazing = contours[-1]
    backing = [(sx * 1.142, y, z) for y, z in scale_outline([(y, z) for _, y, z in glazing], 1.016, 1.02)]
    band(g, glazing, backing, TAN_DARK, (sx * 1.153, *inside[1:]), inward=True)
    band(g, backing, contours[0], TAN_DARK, (sx * 2, *inside[1:]))
    rear_glass = [(x - sx * 0.010, y, z) for x, y, z in glazing]
    g.add(tube([glazing, rear_glass], GLASS_SIDE, wound=True))
    for z in (low + 0.017, high - 0.017):
        g.add(frustum((sx * 1.178, yf - 0.010, z), (sx * 1.184, yf - 0.010, z),
                      0.008, 0.006, STEEL, 6))
    return g


def side_door(sx, outline, bounds):
    """Door skin and external fittings around the window aperture."""
    g = Geo()
    front, rear = bounds
    pane = side_pane(front, rear)
    inside = (0, (front + rear) / 2, 1.20)
    rings = [(scale_outline(outline, 1.020, 1.013), 1.080),
             (outline, 1.110),
             (scale_outline(outline, 0.975, 0.989), 1.124),
             (scale_outline(pane, 1.15, 1.18), 1.124),
             (scale_outline(pane, 1.04, 1.05), 1.129),
             (pane, 1.102)]
    contours = [[(sx * x, y, z) for y, z in points] for points, x in rings]
    for k, paint in enumerate((BLACK, TAN_DARK, TAN, TAN_DARK, BLACK)):
        band(g, contours[k], contours[k + 1], paint, inside)

    # Both profiles show the sashes in their closed positions.
    g.add(side_window(sx, bounds, 0.0))

    # Exposed hinge leaf, exterior handle and circular latch cover.
    y = max(u for u, _ in outline) - 0.032
    x0, x1 = sorted((sx * 1.117, sx * 1.135))
    g.add(block(x0, x1, y - 0.024, y + 0.021, 0.686, 1.280, TAN_DARK))
    for z in (0.735, 0.955, 1.195):
        g.add(frustum((sx * 1.143, y, z - 0.058), (sx * 1.143, y, z + 0.058),
                      0.013, 0.013, STEEL, 6))
    for z in (0.754, 0.85, 0.95, 1.05, 1.15, 1.24):
        rivet_x(g, sx * 1.136, y - 0.016, z, TAN, r=0.010)
    y = rear + 0.016
    g.add(frustum((sx * 1.122, y, 1.221), (sx * 1.147, y, 1.221), 0.035, 0.030, TAN_DARK, 8))
    g.add(frustum((sx * 1.149, y - 0.018, 1.221), (sx * 1.173, y + 0.096, 1.205),
                  0.014, 0.010, TAN, 6))
    g.add(frustum((sx * 1.122, y + 0.035, 0.982), (sx * 1.137, y + 0.035, 0.982),
                  0.042, 0.036, TAN_DARK, 10))
    g.add(loop((sx * 1.143, y + 0.077, 0.765), "x", 0.039, 0.008, STEEL))
    return g


def cab_frames():
    """Four door skins and two windshield frames, with recessed glazing."""
    g = Geo()
    def windshield_y(x, z):
        foot = profile_height(interpolate(0.86), x)
        crown = profile_height(interpolate(0.76), x)
        return 0.86 - 0.10 * (z - foot) / (crown - foot)

    for sx in (-1, 1):
        for outline, bounds in zip(SIDE_DOORS, SIDE_WINDOW_Y):
            g.add(side_door(sx, outline, bounds))
        for k in range(12):
            rivet_x(g, sx * 1.091, 0.56 - 0.135 * k, 0.552, r=0.009)

        pane = [(sx * x, z) for x, z in FRONT_PANE]
        rings = [(scale_outline(pane, 1.087, 1.19), 0.009),
                 (scale_outline(pane, 1.045, 1.10), 0.035),
                 (scale_outline(pane, 0.988, 0.984), 0.035),
                 (pane, 0.012)]
        contours = [[(x, windshield_y(x, z) + dy, z) for x, z in outline] for outline, dy in rings]
        inside = (0, -1, 1.5)
        for k, paint in enumerate((TAN_DARK, TAN, BLACK)):
            band(g, contours[k], contours[k + 1], paint, inside)
        g.face(contours[-1], GLASS_FRONT, inside)

        x, z = sx * 0.51, 1.805
        a = (x, windshield_y(x, z) + 0.048, z)
        x, z = sx * 0.51 + 0.30, 1.531
        b = (x, windshield_y(x, z) + 0.050, z)
        g.add(frustum(a, b, 0.009, 0.009, BLACK, 4))
        blade = Vector(b).lerp(Vector(a), 0.56)
        g.add(frustum(b, blade, 0.013, 0.013, BLACK, 4))
        g.add(frustum((a[0], a[1] - 0.020, a[2]), (a[0], a[1] + 0.006, a[2]),
                      0.026, 0.022, STEEL, 8))
    return g


def interior(q):
    """The cab as seen through the glass from outside, kept simple: the interior seen from the
    seats is the cockpit models' (tools/models/build_cockpit_humvee.py), and the game leaves
    this out of the driver's view (src/aircraft.rs `HUMVEE` cut)."""
    e = DETAIL[q]["extras"]
    g = Geo()
    if e <= -1:
        return g
    # Floor, the dashboard, the transmission tunnel between the seats.
    g.face([(-1.05, 0.76, 0.56), (1.05, 0.76, 0.56), (1.05, -1.05, 0.56), (-1.05, -1.05, 0.56)], INTERIOR, (0, 0, 0))
    g.add(block(-1.05, 1.05, 0.58, 0.80, 1.02, 1.30, INTERIOR, 0.0, 0.05))
    g.add(block(-0.24, 0.24, -1.00, 0.58, 0.56, 0.98, INTERIOR))
    # Four seats: cushion and back, with headrests.
    for sx in (-1, 1):
        for yy in (0.05, -0.82):
            g.add(block(sx * 0.48 - 0.24, sx * 0.48 + 0.24, yy - 0.22, yy + 0.26, 0.56, 0.86, SEAT))
            g.add(block(sx * 0.48 - 0.24, sx * 0.48 + 0.24, yy - 0.30, yy - 0.20, 0.86, 1.48, SEAT, 0.0, 0.0))
            if e >= 1:
                g.add(block(sx * 0.48 - 0.12, sx * 0.48 + 0.12, yy - 0.30, yy - 0.22, 1.48, 1.64, SEAT))
    # The gunner on his platform under the ring: a dark shape seen through the glass.
    g.add(block(-0.22, 0.22, RING.y - 0.18, RING.y + 0.18, 0.56, 1.10, DARK_FILL))
    return g


def antennas(q):
    """The two rear whip antennas and their brackets."""
    g = Geo()
    for sx, height in ((-1, 3.49), (1, 3.38)):
        x = sx * 0.966
        y = REAR_Y - 0.057
        base = Vector((x, y, 1.49))
        tip = Vector((x + sx * 0.019, y - 0.082, height))
        if q != 2:
            g.line(base, tip, STEEL.hi)
            continue

        xa, xb = x - 0.057, x + 0.057
        mount = [(xa, REAR_Y + 0.020, 1.30), (xb, REAR_Y + 0.020, 1.30),
                 (xb, REAR_Y - 0.026, 1.30), (xa, REAR_Y - 0.026, 1.30),
                 (xa, REAR_Y + 0.020, 1.43), (xb, REAR_Y + 0.020, 1.43),
                 (xb, y - 0.046, 1.43), (xa, y - 0.046, 1.43)]
        g.add(hexa(mount, TAN_DARK))
        g.add(frustum((x, y, 1.424), base, 0.046, 0.035, TAN, 10))
        shoulder = base + Vector((0, -0.007, 0.158))
        g.add(frustum(base, shoulder, 0.027, 0.017, BLACK, 8))
        for i in range(5):
            z = base.z + 0.024 + i * 0.020
            r = 0.027 - i * 0.0015
            g.add(frustum((x, y - 0.003, z), (x, y - 0.003, z + 0.009), r, r, STEEL, 8, caps=False))
        bend = shoulder.lerp(tip, 0.48) + Vector((sx * 0.006, 0.018, 0))
        g.add(frustum(shoulder, bend, 0.015, 0.008, TAN_DARK, 8))
        g.add(frustum(bend, tip, 0.008, 0.0045, TAN_DARK, 8))
    return g


# ---------------------------------------------------------------------------------------------
# Assembly


WHEELS = [(TRACK_X, AXLE_Y), (-TRACK_X, AXLE_Y), (TRACK_X, -AXLE_Y), (-TRACK_X, -AXLE_Y)]


def build(q, lid_skin=None):
    """The vehicle at detail `q`: its hull (body, glass, fittings, interior) and lines, and its
    parts in their own frames: the turret (ring frame), the gun (trunnion frame), the wheels
    (hub frames)."""
    body, glass = shell(q, lid_skin)
    body.faces = [(pts, UNDER_TEXTURE if normal(pts).z < -0.5
                   and max(p.z for p in pts) < 1.24 else paint) for pts, paint in body.faces]
    hull = Geo().add(body).add(glass)
    if q == 2 and lid_skin is None:
        hull.add(lid_fittings())
    for part in (front_end(q), rear_end(q), sides(q), interior(q), wheel_running_gear(q)):
        hull.add(part)
    aerials = antennas(q)
    if q == 2:
        hull.add(cab_frames()).add(aerials)
    seams = aerials if q != 2 else Geo()
    tur, tur_glass = turret(q)
    tur.add(tur_glass)
    gun = m2(q)
    right = tyre(q)
    left = right.mirrored()
    wheels = [right if x > 0 else left for x, _ in WHEELS]
    return hull, seams, tur, gun, wheels


def triangles(g):
    return sum(len(p) - 2 for p, _ in g.faces)


def count(q):
    hull, _, tur, gun, wheels = build(q)
    door_triangles = triangles(tailgate()) if q == 2 else 0
    return triangles(hull) + triangles(tur) + triangles(gun) + sum(triangles(w) for w in wheels) + door_triangles


def merged(q, include_tailgate=True, lid_skin=None):
    """The whole vehicle in metres, with optional separation of cargo panels."""
    hull, _, tur, gun, wheels = build(q, lid_skin)
    g = Geo().add(hull)
    g.add(tur.transformed(lambda p: p + RING))
    g.add(gun.transformed(lambda p: p + RING + TRUNNION))
    if q == 2 and include_tailgate:
        g.add(tailgate().transformed(lambda p: p + TAILGATE_PIVOT))
    for (x, y), w in zip(WHEELS, wheels):
        g.add(w.transformed(lambda p, x=x, y=y: p + Vector((x, y, WHEEL_Z))))
    return g


# ---------------------------------------------------------------------------------------------
# Blender


def clear():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    for m in list(bpy.data.meshes):
        bpy.data.meshes.remove(m)


def empty(name, parent=None, loc=(0, 0, 0), coll=None):
    ob = bpy.data.objects.new(name, None)
    (coll or bpy.context.scene.collection).objects.link(ob)
    ob.parent = parent
    ob.location = loc
    return ob


def tread_block_distance(x, y, outline):
    """Signed distance to a block in one period of the tread texture."""
    distance = np.full(x.shape, np.inf)
    inside = np.zeros(x.shape, dtype=bool)
    for (ax, ay), (bx, by) in zip(outline, outline[1:] + outline[:1]):
        dx, dy = bx - ax, by - ay
        along = np.clip(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy), 0, 1)
        distance = np.minimum(distance, np.hypot(x - ax - along * dx, y - ay - along * dy))
        if ay != by:
            inside ^= ((y > ay) != (y > by)) & (x < ax + (y - ay) * dx / dy)
    return np.where(inside, distance, -distance)


def tread_colour(x, y, grain):
    """Four staggered rows traced from the front reference photo."""
    across = abs(x - 0.5) * 2
    phase = np.where(x < 0.5, 0.0, 0.5)
    along = (y - phase + 0.5) % 1 - 0.5
    # The central blocks have a long circumferential edge and stepped ends.
    # Their diagonals stagger against both the other centre row and the shoulders.
    centre = (
        (0.036, -0.20), (0.143, -0.21), (0.318, -0.45), (0.449, -0.42),
        (0.470, -0.31), (0.459, 0.09), (0.421, 0.10), (0.401, 0.15),
        (0.253, 0.32), (0.119, 0.44), (0.045, 0.39), (0.037, 0.30),
    )
    shoulder = (
        (0.522, -0.35), (0.638, -0.35), (0.743, -0.41), (0.865, -0.41),
        (0.924, -0.30), (0.923, -0.12), (0.942, -0.10), (0.941, 0.22),
        (0.886, 0.36), (0.763, 0.36), (0.647, 0.29), (0.554, 0.29),
        (0.501, 0.19), (0.503, -0.25),
    )
    inner = tread_block_distance(across, along, centre)
    # Sweep each shoulder groove across the tread edge in one continuous
    # diagonal. On the forward face of the tyre, rising V points upward.
    shoulder_phase = 0.33 - 1.05 * (across - 0.54)
    outer_along = (along - shoulder_phase + 0.5) % 1 - 0.5
    outer = tread_block_distance(across, outer_along, shoulder)
    edge = np.maximum(inner, outer)
    relief = np.clip((edge + 0.007) * 38, 0, 1)
    bevel = np.exp(-((edge - 0.015) / 0.014)**2)
    height = np.where(inner > outer, along, outer_along)
    edge_light = bevel * np.clip(0.55 + 2.2 * height, 0, 1)
    # Fade the pattern across the shoulder before it reaches the main sidewall.
    fade = np.clip((0.865 - across) * 30, 0, 1)
    grey = (33 + grain) * (1 - 0.10 * fade)
    grey += fade * 0.84 * (33 * relief + 11 * edge_light)
    return grey, grey + 1, grey + 2


def texture_material(paint):
    if paint not in TEXTURE_NAMES:
        return mklib.material(paint)
    name = TEXTURE_NAMES[paint]
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing

    width, height = {
        UNDER_TEXTURE: (256, 512),
        TREAD_TEXTURE: (512, 512),
        RIM_TEXTURE: (256, 256),
        TAIL_TEXTURE: (128, 128),
        SHIELD_TEXTURE: (768, 768),
        HEAD_TEXTURE: (128, 128),
        AMBER_TEXTURE: (128, 128),
        GRILLE_TEXTURE: (64, 64),
    }[paint]
    x, y = np.meshgrid((np.arange(width) + 0.5) / width, (np.arange(height) + 0.5) / height)
    grain = np.random.default_rng(paint).normal(0, 1.7, x.shape)
    if paint == UNDER_TEXTURE:
        # Subtle variation in matte black underseal.
        grey = 37 + 3 * np.cos(x * math.tau) + 2 * np.cos(y * 3 * math.tau) + grain
        rgb = (grey, grey + 1, grey + 2)
    elif paint == TREAD_TEXTURE:
        rgb = tread_colour(x, y, grain)
    elif paint in (TAIL_TEXTURE, AMBER_TEXTURE, HEAD_TEXTURE):
        rgb = lamp_texture(x, y, paint)
    elif paint == GRILLE_TEXTURE:
        wires = np.maximum(np.exp(-((x - 0.5) / 0.12)**4), np.exp(-((y - 0.5) / 0.12)**4))
        grey = 24 + 63 * wires
        rgb = (grey, grey * 0.95, grey * 0.84)
    elif paint == SHIELD_TEXTURE:
        rgb = shield_atlas(x, y)
    else:
        # Eight hub nuts and twelve flange bolts, with flat highlights and shadows.
        x, y = (x - 0.5) * 0.5, (y - 0.5) * 0.5
        radius = np.hypot(x, y)
        grey = 48 + 14 * np.exp(-((radius - 0.22) / 0.018)**2) + grain
        for count, distance, size, phase in ((8, 0.125, 0.014, 0), (12, 0.20, 0.010, 0.5)):
            for k in range(count):
                angle = math.tau * (k + phase) / count
                dx, dy = x - distance * math.cos(angle), y - distance * math.sin(angle)
                washer = np.clip((size * 1.45 - np.hypot(dx, dy)) * 700, 0, 1)
                hexagon = np.maximum(abs(dx), 0.5 * abs(dx) + 0.866 * abs(dy))
                nut = np.clip((size - hexagon) * 850, 0, 1)
                grey = grey * (1 - 0.38 * washer) + nut * (37 + 22 * np.clip(dy / size + 0.2, 0, 1))
        rgb = (grey + 1, grey, grey - 2)

    image = bpy.data.images.new(name, width=width, height=height, alpha=False)
    pixels = np.dstack((*rgb, np.full(x.shape, 255))).astype(np.float32)
    image.pixels.foreach_set(np.clip(pixels / 255, 0, 1).ravel())
    image.pack()
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    shader = material.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Roughness"].default_value = 0.82
    texture = material.node_tree.nodes.new("ShaderNodeTexImage")
    texture.image = image
    material.node_tree.nodes.active = texture
    material.node_tree.links.new(texture.outputs["Color"], shader.inputs["Base Color"])
    base = {
        UNDER_TEXTURE: (0.02, 0.02, 0.02),
        TREAD_TEXTURE: (0.029, 0.029, 0.029),
        RIM_TEXTURE: (0.039, 0.039, 0.039),
        TAIL_TEXTURE: (0.55, 0.025, 0.012),
        SHIELD_TEXTURE: (0.40, 0.37, 0.32),
        HEAD_TEXTURE: (0.31, 0.36, 0.43),
        AMBER_TEXTURE: (0.62, 0.22, 0.02),
        GRILLE_TEXTURE: (0.05, 0.047, 0.041),
    }[paint]
    material.diffuse_color = (*base, 1)
    return material


def lamp_texture(x, y, paint):
    x, y = x - 0.5, y - 0.5
    radius = np.hypot(x, y)
    rim = np.exp(-((radius - 0.445) / 0.031)**2)
    if paint == HEAD_TEXTURE:
        glass = radius < 0.395
        rgb = np.where(glass[:, :, None], (43.0, 51.0, 61.0), (93.0, 86.0, 72.0))
        rgb += (32 * rim)[:, :, None]
        for cx, cz, size in ((0, 0.15, 0.177), (0, -0.183, 0.116),
                             (-0.245, -0.03, 0.064), (0.245, -0.03, 0.064)):
            r = np.hypot(x - cx, y - cz) / size
            bright = np.clip((1 - r) * 4, 0, 1) * (48 + 55 * np.clip(1 - r**2, 0, 1))
            shine = np.exp(-(((x - cx + size * 0.26) / (size * .29))**2 +
                             ((y - cz - size * 0.34) / (size * .40))**2))
            rgb += ((bright + 63 * shine) * glass)[:, :, None] * (0.84, 0.92, 1)
    else:
        rear = paint == TAIL_TEXTURE
        lens = (radius < 0.389) & (y > -0.112)
        fresnel = 0.5 + 0.5 * np.cos(104 * np.hypot(x, y + 0.083))
        tint = np.array((186, 23, 16) if rear else (233, 128, 14), dtype=float)
        brightness = 0.73 + 0.20 * fresnel + 0.16 * np.exp(-((x + 0.09) / 0.10)**2)
        dark = (58 + 28 * rim)[:, :, None] * np.array((1, 0.97, 0.88))
        cutout = (np.abs(x) < 0.23) & (abs(y + 0.175) < 0.026)
        if rear:
            cutout |= (np.abs(x) < 0.15) & (abs(y + 0.285) < 0.026)
        dark[cutout] *= 0.46
        rgb = np.where(lens[:, :, None], brightness[:, :, None] * tint, dark)
        for cx, cz in ((0, 0.445), (-0.389, 0.16), (0.389, 0.16),
                       (-0.33, -0.265), (0.33, -0.265)):
            screw = np.hypot(x - cx, y - cz) < 0.021
            rgb[screw] = (119, 113, 101)
    return tuple(rgb[:, :, i] for i in range(3))


def shield_atlas(x, y):
    rgb = np.full((*x.shape, 3), (164, 157, 141), dtype=np.float64)
    for index, panel in SHIELD_ATLAS.items():
        local_u, local_v = x * 3 - index % 3, y * 3 - index // 3
        cell = (local_u >= 0) & (local_u < 1) & (local_v >= 0) & (local_v < 1)
        u, v = local_u[cell], local_v[cell]
        base = np.array(mklib.PALETTE.get(mklib.colour(TAN, panel.direction),
                                        (0.64, 0.61, 0.55))) * 255
        shade = np.ones_like(u)
        for cx, cz in panel.fasteners:
            dx = (u - cx) * panel.span[0]
            dz = (v - cz) * panel.span[1]
            washer = np.clip((0.013 - np.hypot(dx, dz)) * 450, 0, 1)
            hexagon = np.maximum(abs(dx), 0.5 * abs(dx) + 0.866 * abs(dz))
            cap = np.clip((0.0085 - hexagon) * 620, 0, 1)
            shade += -0.37 * washer + cap * (0.30 + 0.11 * np.clip(dz / 0.0085, -1, 1))
        rgb[cell] = shade[:, None] * base
    return tuple(rgb[:, :, i] for i in range(3))


def texture_uvs(mesh, geo, scale, merged_vehicle):
    if not any(paint in TEXTURE_NAMES or isinstance(paint, ShieldPaint) for _, paint in geo.faces):
        return
    uv = mesh.uv_layers.new(name="UVMap").uv
    for polygon, (pts, paint) in zip(mesh.polygons, geo.faces):
        if paint not in TEXTURE_NAMES and not isinstance(paint, ShieldPaint):
            continue
        coords = [p / scale for p in pts]
        if paint == UNDER_TEXTURE:
            mapping = [(p.x / 2.4 + 0.5, p.y / 5 + 0.5) for p in coords]
        elif paint in (TAIL_TEXTURE, HEAD_TEXTURE, AMBER_TEXTURE):
            pos_x, z, radius = {
                TAIL_TEXTURE: (TAIL_X, TAIL_Z, TAIL_RADIUS),
                HEAD_TEXTURE: (HEAD_X, HEAD_Z, HEAD_RADIUS),
                AMBER_TEXTURE: (INDICATOR_X, INDICATOR_Z, INDICATOR_RADIUS),
            }[paint]
            x = math.copysign(pos_x, sum(p.x for p in coords))
            mapping = [(0.5 + (p.x - x) / (2 * radius),
                        0.5 + (p.z - z) / (2 * radius)) for p in coords]
        elif paint == GRILLE_TEXTURE:
            mapping = [(p.x / 0.010, p.z / 0.010) for p in coords]
        elif isinstance(paint, ShieldPaint):
            points = [p - RING for p in coords] if merged_vehicle else coords
            mapping = [((u + paint.index % 3) / 3, (v + paint.index // 3) / 3)
                       for u, v in (paint.project(p) for p in points)]
        else:
            hub_y = 0.0
            hub_z = 0.0
            hub_x = 0.0
            if merged_vehicle:
                center = sum(coords, Vector()) / len(coords)
                hub_x = math.copysign(TRACK_X, center.x)
                hub_y = math.copysign(AXLE_Y, center.y)
                hub_z = WHEEL_Z
            if paint == RIM_TEXTURE:
                mapping = [(0.5 + (p.y - hub_y) / 0.5, 0.5 + (p.z - hub_z) / 0.5) for p in coords]
            else:
                angles = [math.atan2(p.z - hub_z, p.y - hub_y) for p in coords]
                angles = [angles[0] + (a - angles[0] + math.pi) % math.tau - math.pi for a in angles]
                mapping = []
                for p, angle in zip(coords, angles):
                    radius = math.hypot(p.y - hub_y, p.z - hub_z)
                    across = abs(p.x - hub_x) / 0.20
                    if radius < 0.41 - 1e-5:
                        # Give the sidewall its own unpatterned margin in the tile.
                        across = 0.825 + (0.41 - radius) * (0.175 / 0.16)
                    u = 0.5 + math.copysign(min(across, 0.999) / 2, p.x - hub_x)
                    mapping.append((u, angle * TREAD_REPEATS / math.tau))
        for idx, pair in zip(polygon.loop_indices, mapping):
            uv[idx].vector = pair


def mesh_obj(name, g, parent=None, loc=(0, 0, 0), coll=None, *, scale=K, merged_vehicle=False):
    mesh_geo = Geo()
    mesh_geo.faces = [(pts, SHIELD_TEXTURE if isinstance(paint, ShieldPaint) else paint)
                      for pts, paint in g.faces]
    mesh = mklib.faces_mesh(name, mesh_geo, texture_material)
    texture_uvs(mesh, g, scale, merged_vehicle)
    ob = bpy.data.objects.new(name, mesh)
    (coll or bpy.context.scene.collection).objects.link(ob)
    ob.parent = parent
    ob.location = loc
    return ob


def lines_obj(name, g, parent):
    for c, segs in sorted(g.lines.items()):
        ln = "%s_lines_pal_%03d" % (name, c)
        lo = bpy.data.objects.new(ln, mklib.lines_mesh(ln, segs, c))
        bpy.context.scene.collection.objects.link(lo)
        lo.parent = parent


def radius(*geos):
    pts = [p for g in geos for f, _ in g.faces for p in f]
    return int(math.ceil(max(p.length for p in pts)))


def level(root, k, q):
    """Detail level `k` of the game's model from detail `q`, in model units."""
    lid = Geo() if q == 2 else None
    hull, seams, tur, gun, wheels = build(q, lid)
    s = lambda g: g.scaled(K)  # noqa: E731
    name = "%s_lod%d" % (NAME, k)
    lod = mesh_obj(name, s(hull), root)
    lod["max_dist"] = LOD_DISTS[k]
    lod["radius"] = radius(s(merged(q)))
    lines_obj(name, s(seams), lod)
    if q == 2:
        mesh_obj(name + "_tailgate", s(tailgate()), lod, TAILGATE_PIVOT * K)
        mesh_obj(name + "_cargo_lid", s(lid.add(lid_fittings())), lod)
    t = mesh_obj(name + "_part1", s(tur), lod, tuple(RING * K))
    t["state_slot"] = TURRET_SLOT
    t["axis"] = 0
    gp = mesh_obj(name + "_part1_part2", s(gun), t, tuple(TRUNNION * K))
    gp["state_slot"] = GUN_SLOT
    gp["axis"] = 1
    for i, ((x, y), w) in enumerate(zip(WHEELS, wheels)):
        loc = tuple(Vector((x, y, WHEEL_Z)) * K)
        if k == 0:
            wp = mesh_obj("%s_part%d" % (name, 3 + i), s(w), lod, loc)
            wp["state_slot"] = WHEEL_SLOT
            wp["axis"] = 1
        else:
            mesh_obj("%s_wheel%d" % (name, i + 1), s(w), lod, loc)


# The source's objects that move on their own: the turret, its gun, the tires in the order of
# `WHEELS`, and the material their windows are made of.
TURRET_OBJECT = "tourelle"
GUN_OBJECT = "mitrailleuse"
TIRE_OBJECTS = ("front right tire", "front left tire", "rear right tire", "rear left tire")
SOURCE_GLASS = "M1151 - Vitre blindée"
# The game draws a material's picture where its name starts with `humvee_texture_`, and reads
# the palette colour of its flat views from the name's end.
SOURCE_TEXTURES = {
    "M1151 - Détails carrosserie": "humvee_texture_body_pal_193",
    "M1151 - Détails tourelle": "humvee_texture_turret_pal_193",
    "M1151 - Boulons": "humvee_texture_bolts_pal_193",
    "M1151 - Ressort": "humvee_texture_spring_pal_238",
    "M1151 - Grille arrière gris texturé": "humvee_texture_rear_vent_pal_238",
}


def in_metres(ob):
    """An object's origin in the exterior's frame, metres."""
    return ob.matrix_world.translation / K


def baked_mesh(ob, name, origin, scale):
    """A copy of an object's mesh as shown (its modifiers applied) round `origin` (metres), at
    `scale` units a metre, with only the materials its faces use."""
    evaluated = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = bpy.data.meshes.new_from_object(evaluated, preserve_all_data_layers=True,
                                           depsgraph=bpy.context.evaluated_depsgraph_get())
    mesh.name = name
    materials = list(mesh.materials)
    slots = [p.material_index for p in mesh.polygons]
    used = sorted(set(slots))
    assert all(materials[k] for k in used), f"{ob.name}: faces without a material"
    mesh.materials.clear()
    for k in used:
        mesh.materials.append(materials[k])
    mesh.polygons.foreach_set("material_index", [used.index(k) for k in slots])
    bm = bmesh.new()
    try:
        bm.from_mesh(mesh)
        bm.transform(ob.matrix_world)
        for v in bm.verts:
            v.co = (v.co / K - origin) * scale
        # (A mirrored object's faces are turned over by its matrix.)
        if ob.matrix_world.determinant() < 0:
            bmesh.ops.reverse_faces(bm, faces=list(bm.faces))
        # Loose edges and vertices would be drawn as lines and dots.
        bmesh.ops.delete(bm, geom=[e for e in bm.edges if not e.link_faces], context="EDGES")
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
        bm.to_mesh(mesh)
    finally:
        bm.free()
    mesh.update()
    return mesh


# Directions a vehicle is seen from: all round, from a little below its level to above.
SIGHT = [Vector((math.sqrt(1 - z * z) * math.cos(k * 2.399963), math.sqrt(1 - z * z) * math.sin(k * 2.399963), z))
         for k, z in ((k, -0.25 + 1.25 * (k + 0.5) / 96) for k in range(96))]


def face_outward(parts, everywhere=False):
    """The game culls back faces: turns over the faces of `parts` (rigid together, in place) only
    seen from behind and doubles those seen from both sides (the shields' plates). `everywhere`:
    seen from all directions (a wheel turns)."""
    verts, polygons = [], []
    for ob in parts:
        start = len(verts)
        verts += [ob.matrix_world @ v.co for v in ob.data.vertices]
        polygons += [[start + i for i in p.vertices] for p in ob.data.polygons]
    tree = BVHTree.FromPolygons(verts, polygons)
    sight = SIGHT + [-d for d in SIGHT] if everywhere else SIGHT
    turned = doubled = 0
    for ob in parts:
        frame = ob.matrix_world.to_3x3()
        flip, both = [], []
        for p in ob.data.polygons:
            corners = [ob.matrix_world @ ob.data.vertices[i].co for i in p.vertices]
            middle = sum(corners, Vector()) / len(corners)
            normal = (frame @ p.normal).normalized()
            seen = [0, 0]
            for spot in [middle] + [middle.lerp(c, 0.8) for c in corners]:
                for d in sight:
                    side = d.dot(normal)
                    if abs(side) < 0.05:
                        continue
                    start = spot + normal * math.copysign(0.02, side)
                    if tree.ray_cast(start, d)[0] is None:
                        seen[side < 0] += 1
            if seen[1] and not seen[0]:
                flip.append(p.index)
            elif seen[1] > 0.02 * len(sight) and seen[0]:
                both.append(p.index)
        turned += len(flip)
        doubled += len(both)
        if not flip and not both:
            continue
        bm = bmesh.new()
        try:
            bm.from_mesh(ob.data)
            bm.faces.ensure_lookup_table()
            faces = list(bm.faces)
            if both:
                copies = bmesh.ops.duplicate(bm, geom=[faces[i] for i in both])["geom"]
                flipped = [f for f in copies if isinstance(f, bmesh.types.BMFace)]
            else:
                flipped = []
            bmesh.ops.reverse_faces(bm, faces=flipped + [faces[i] for i in flip])
            bm.to_mesh(ob.data)
        finally:
            bm.free()
    return turned, doubled


def exterior_objects():
    """The source's exterior objects as shown."""
    shown = [o for o in bpy.data.collections["M1151 Vehicle"].all_objects
             if o.type == "MESH" and not o.hide_render and o.visible_get()]
    missing = {TURRET_OBJECT, GUN_OBJECT, *TIRE_OBJECTS} - {o.name for o in shown}
    assert not missing, f"not in the source or hidden: {sorted(missing)}"
    return shown


def editable_level(root):
    """Bake the source's hand-made exterior into the game's articulated near LOD."""
    name = NAME + "_lod0"
    source = exterior_objects()
    for old, new in SOURCE_TEXTURES.items():
        bpy.data.materials[old].name = new
    panes = {}
    for label, colour in (("front", GLASS_FRONT), ("side", GLASS_SIDE)):
        pane = "pal_%03d" % colour
        panes[label] = bpy.data.materials.get(pane) or bpy.data.materials.new(pane)
    lod = empty(name, root)
    lod["max_dist"] = LOD_DISTS[0]
    objects = {o.name: o for o in source}
    ring, trunnion = in_metres(objects[TURRET_OBJECT]), in_metres(objects[GUN_OBJECT])
    # The far levels and the game (src/aircraft.rs `HUMVEE_RING`, `HUMVEE_TRUNNION`) turn about
    # the same points.
    assert (ring - RING).length < 0.002 and (trunnion - RING - TRUNNION).length < 0.002, (ring, trunnion)
    reach = 0.0

    def add(ob, label, parent, origin, at):
        nonlocal reach
        mesh = baked_mesh(ob, label, origin, K)
        for k, m in enumerate(mesh.materials):
            if m.name == SOURCE_GLASS:
                mesh.materials[k] = panes["front" if ob.name == "windshield" else "side"]
        part = bpy.data.objects.new(label, mesh)
        bpy.context.scene.collection.objects.link(part)
        part.parent = parent
        part.location = at * K
        reach = max(reach, max((v.co / K + origin).length for v in mesh.vertices))
        return part

    turret_part = add(objects.pop(TURRET_OBJECT), name + "_part1", lod, ring, ring)
    turret_part["state_slot"], turret_part["axis"] = TURRET_SLOT, 0
    gun_part = add(objects.pop(GUN_OBJECT), name + "_part1_part2", turret_part, trunnion, trunnion - ring)
    gun_part["state_slot"], gun_part["axis"] = GUN_SLOT, 1
    wheels, body = [], []
    for i, tire in enumerate(TIRE_OBJECTS):
        ob = objects.pop(tire)
        hub = in_metres(ob)
        x, y = WHEELS[i]
        assert (hub - Vector((x, y, WHEEL_Z))).length < 0.01, (tire, hub)
        wheel = add(ob, "%s_part%d" % (name, 3 + i), lod, hub, hub)
        wheel["state_slot"], wheel["axis"] = WHEEL_SLOT, 1
        wheels.append(wheel)
    # (The own vehicle's cockpit view draws the parts named so: src/player.rs.)
    for ob in objects.values():
        body.append(add(ob, f"{name}_body_{ob.name}", lod, Vector(), Vector()))
    bpy.context.view_layer.update()
    # (What moves apart is judged apart.)
    for label, parts in (("body", body), ("turret", [turret_part]), ("gun", [gun_part])):
        print("%s: %d faces turned over, %d doubled" % (label, *face_outward(parts)))
    for wheel in wheels:
        print("wheel: %d faces turned over, %d doubled" % face_outward([wheel], everywhere=True))
    lod["radius"] = math.ceil(reach * K)
    triangles = sum(len(p.vertices) - 2 for part in [turret_part, gun_part, *wheels, *body]
                    for p in part.data.polygons)
    print(f"near level: {triangles} triangles, radius {lod['radius']}", flush=True)


def game_model(source):
    bpy.ops.wm.open_mainfile(filepath=source)
    originals = set(bpy.data.objects)
    root = empty(NAME)
    # Size class 1, a target, an aircraft-family object.
    root["attr"] = 0x91
    root["lod_dists"] = LOD_DISTS
    editable_level(root)
    level(root, 1, -1)
    level(root, 2, -2)
    bpy.context.view_layer.update()
    for ob in bpy.context.view_layer.objects:
        ob.select_set(ob not in originals)


def animate_tailgate(door):
    door.rotation_mode = "XYZ"
    for frame, angle in ((1, 0), (35, math.pi / 2)):
        door.rotation_euler.x = angle
        door.keyframe_insert(data_path="rotation_euler", index=0, frame=frame)
    door.animation_data.action.name = "Tailgate | closed to open"
    bpy.context.scene.frame_set(1)


def variants(path):
    """The game's near mesh in metres, with its movable lower tailgate."""
    for q, budget, x in ((2, 10000, 0.0),):
        coll = bpy.data.collections.new("HMMWV_M1151_%d" % budget)
        bpy.context.scene.collection.children.link(coll)
        lid = Geo()
        g = merged(q, include_tailgate=False, lid_skin=lid)
        ob = mesh_obj("HMMWV_M1151_%d" % budget, g, None, (x, 0, 0), coll, scale=1, merged_vehicle=True)
        door = mesh_obj("HMMWV_M1151_Tailgate", tailgate(), ob, TAILGATE_PIVOT, coll, scale=1)
        cover = mesh_obj("HMMWV_M1151_CargoLid", lid.add(lid_fittings()), ob, coll=coll, scale=1)
        # The editable parts have welded edges; the palette exporter uses per-face vertices.
        for part in (ob, door, cover):
            bm = bmesh.new()
            try:
                bm.from_mesh(part.data)
                bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=0.00001)
                bm.to_mesh(part.data)
            finally:
                bm.free()
            part.data.update()
            part.data.calc_loop_triangles()
            part["triangles"] = len(part.data.loop_triangles)
            part["faces"] = len(part.data.polygons)
            print("%s: %d triangles, %d faces" % (part.name, part["triangles"], part["faces"]))
        animate_tailgate(door)
    bpy.ops.wm.save_as_mainfile(filepath=path, compress=True)


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_central_europe.ron"))
    for q in (2, -1, -2):
        print("detail %d: %d triangles" % (q, count(q)))
    if "--count" in args:
        return
    out = os.path.abspath(args[0])
    source = os.path.join(ROOT, "assets-src", "blend", "humvee_m1151.blend")
    if "--source" in args:
        source = os.path.abspath(args[args.index("--source") + 1])
    if "--variants" in args:
        variant = os.path.abspath(args[args.index("--variants") + 1])
        if os.path.normcase(variant) == os.path.normcase(source):
            raise ValueError("--variants must write to a different file than the editable source")
        clear()
        variants(variant)
    game_model(source)
    bpy.ops.export_scene.gltf(
        filepath=out, export_format="GLB", export_extras=True, export_yup=True, export_texcoords=True,
        export_normals=True, export_materials="EXPORT", use_selection=True, export_animations=False,
        use_mesh_edges=True, use_mesh_vertices=True,
    )


if __name__ == "__main__":
    main()
