"""Builds the remake's ground units in Blender: the low-level air defences (ZSU-23-4 Shilka (a
contributed model, assets-src/blend/zsu234.blend), S-60 gun,
MANPADS team, ZSU-57-2 (a contributed model, assets-src/blend/zsu572.blend), and the friendly
Patriot launcher and radar, the Gepard, the drone command center and the NASAMS launcher and
Sentinel radar, and a carrier's catapult officer and jet blast deflector)
and the campaign's strategic facilities (tools/models/facilities.py: models 137 to 142)
and the armour (T-90A and BMP-2 for the red side, Leopard 2A6 and M2A2 Bradley for the blue), for
the air defence option and the campaign (crates/stealth-sim/src/aaa.rs), and the eras' units (models 144 to 152: KS-19,
M163 VADS, I-Hawk launcher and radar, T-55, BTR-60, T-72, M48 Patton, M113; 153: the KS-19
battery's SON-9 Fire Can radar; 154: the M48 Chaparral, a contributed model,
assets-src/blend/chaparral.blend; 155, 156: the SA-9 and SA-13 infrared SAM vehicles):

    blender -b --factory-startup --python-exit-code 1 --python tools/models/air_defence.py -- assets/models/aaa.glb

Nodes follow aircraft.glb's conventions: a root `aaa_NNN` with `attr` and `_lodN` levels. In the
detailed level the intact model is `_s1v0` and the wreck `_s1v1` (state slot 1, the destroyed
variant); the intact model's moving parts are `_part1` (turret or crew, yaw, state slot 21),
`_part2` (guns or launcher, elevation, slot 22, a child of part 1) and on the Shilka `_part3`
(the Gun Dish radar, or the Gepard's search radar, turning with the global radar angle, slot 16).
The tanks and IFVs have just the turret (part 1) and the main gun (part 2, pivoting at its
trunnions); their wrecks may have the turret blown off beside the hull. Model space: x right,
y forward, z up, aircraft model units (WU / 8 m); built in metres and scaled.
"""

import math
import os
import sys

import bpy
from bpy_extras import anim_utils

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import facilities  # noqa: E402
import mklib  # noqa: E402
import stores  # noqa: E402
from mklib import Geo, Ramp, block, frustum, wheel  # noqa: E402

# Model numbers (after the drones' 100 and 101).
ZSU = 110
S60 = 111
MANPADS = 112
PATRIOT_LN = 113
PATRIOT_RADAR = 114
GEPARD = 115
DRONES = 116
T90 = 117
LEOPARD2 = 118
BRADLEY = 119
BMP2 = 120
NASAMS_LN = 121
NASAMS_RADAR = 122
# Sandbag wall round a defensive position (not a unit: drawn round dug-in guns and MANPADS).
POSITION = 123
# A carrier's catapult officer, the "shooter" (not a unit: drawn beside each catapult).
SHOOTER = 124
# The fleet's war (crates/stealth-sim/src/naval.rs): a ship's Phalanx mount, the enemy's
# unmanned attack boat, a submarine up on the surface.
PHALANX = 125
USV = 126
SUBMARINE = 127
# A paratrooper (crates/stealth-sim/src/paradrop.rs): hanging under his chute, then standing.
PARATROOPER = 128
# The missile launchers (crates/stealth-sim/src/strike_missiles.rs): the enemy's Iskander TEL,
# the friendly FP-7 and Flamingo launchers.
ISKANDER_TEL = 129
FP7_LN = 130
FLAMINGO_LN = 131
# The enemy's supply trucks on the roads (crates/stealth-sim/src/ground.rs supply convoys): a
# civilian box truck, an army cargo truck, and the pickup with a machine gun that escorts them.
CIV_TRUCK = 132
ARMY_TRUCK = 133
TECHNICAL = 134
# The ZSU-57-2: twin 57 mm guns on a tracked hull, in the S-60 batteries and the enemy's columns.
ZSU572 = 135
# The Phalanx mount on its pedestal alone: on a carrier, its sponsons are the ship's.
PHALANX_DECK = 136
# A carrier's jet blast deflector (not a unit: drawn behind each catapult; models 137 to 142
# are the facilities').
DEFLECTOR = 143
# The eras' units (crates/stealth-sim/src/aaa.rs, appended): the enemy's KS-19 heavy flak gun, the
# friendly M163 VADS and I-Hawk launcher and radar, the T-55, BTR-60, T-72, M48 Patton and M113.
KS19 = 144
M163 = 145
HAWK_LN = 146
HAWK_RADAR = 147
T55 = 148
BTR60 = 149
T72 = 150
M48 = 151
M113 = 152
# The KS-19 battery's SON-9 Fire Can gun laying radar (appended after the eras' units).
FIRE_CAN = 153
# The friendly M48 Chaparral: four MIM-72 on a turning, elevating launch station on an M730.
CHAPARRAL = 154
# The red side's infrared SAM vehicles in the towns' defences: SA-9 Gaskin (9P31 on a BRDM-2),
# SA-13 Gopher (9A35 on an MT-LB).
SA9 = 155
SA13 = 156

# Model units per metre (a unit is WU / 8 = 0.061 m).
K = 8.0 * 1_048_576 / 512_000

OLIVE = Ramp(0xA6, 0xAF)
OLIVE_DARK = Ramp(0xAA, 0xAF)
KHAKI = Ramp(0xA1, 0xA5)
STEEL = Ramp(0xEB, 0xEF)
RUBBER = Ramp(0xED, 0xEF)
BURNT = Ramp(0xEC, 0xEF)
SKIN = Ramp(0xC2, 0xC5)
GLASS = 0x0B
CONCRETE = Ramp(0xE3, 0xEA)
EARTH = Ramp(0xA4, 0xA9)
# NATO green: the darker end of the olive ramp, so the blue armour reads a shade deeper than the red.
NATO = Ramp(0xA9, 0xAF)
NATO_DARK = Ramp(0xAC, 0xAF)
LENS = 0xDF
HOLE = 0x00

# Civilian paint: a blue cab, a white box, a white pickup.
CAB_BLUE = Ramp(0xF5, 0xFC)
VAN_WHITE = Ramp(0xE0, 0xE6)

TURRET_SLOT, GUN_SLOT, RADAR_SLOT = 21, 22, 16
# The shooter's pose (`_s23vN`) and his signalling hand's circling (slot 24: the frame).
POSE_SLOT, HAND_SLOT = 23, 24


def empty(name, parent=None, loc=(0, 0, 0)):
    ob = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(ob)
    ob.parent = parent
    ob.location = tuple(c * K for c in loc)
    return ob


def mesh_obj(name, g, parent, loc=(0, 0, 0)):
    ob = bpy.data.objects.new(name, mklib.faces_mesh(name, g.scaled(K)))
    bpy.context.scene.collection.objects.link(ob)
    ob.parent = parent
    ob.location = tuple(c * K for c in loc)
    return ob


def part(name, g, parent, loc, slot, axis):
    ob = mesh_obj(name, g, parent, loc)
    ob["state_slot"] = slot
    ob["axis"] = axis
    return ob


def barrel(y0, y1, r, x=0.0, z=0.0, paint=STEEL, n=6):
    return frustum((x, y0, z), (x, y1, z), r, r, paint, n=n)


def sandbag_ring(r, h, n, gap=None, z0=0.0):
    """A ring of sandbags (a low wall), open over the arc `gap` (radians, around +y)."""
    g = Geo()
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        mid = (a0 + a1) / 2
        if gap is not None and abs(math.atan2(math.sin(mid), math.cos(mid))) < gap / 2:
            continue
        inner, outer = r - 0.25, r + 0.25
        pts = lambda rr, a: (rr * math.sin(a), rr * math.cos(a))  # noqa: E731
        (x0, y0), (x1, y1) = pts(inner, a0), pts(inner, a1)
        (x2, y2), (x3, y3) = pts(outer, a1), pts(outer, a0)
        g.add(mklib.hexa(
            [(x0, y0, z0), (x1, y1, z0), (x2, y2, z0), (x3, y3, z0),
             (x0 * 0.98, y0 * 0.98, z0 + h), (x1 * 0.98, y1 * 0.98, z0 + h), (x2 * 0.96, y2 * 0.96, z0 + h * 0.9), (x3 * 0.96, y3 * 0.96, z0 + h * 0.9)],
            KHAKI,
        ))
    return g


# ------------------------------------------------------------------------------------ ZSU-23-4


# Contributed model (assets-src/blend/zsu234.blend, by JustMob): the hull, its two tracks, the
# turret, the four barrels and the Gun Dish radar on the turret's roof, modelled at about 0.6
# size with the guns towards -y. Turned round and scaled to the Shilka's 6.54 m hull here.
ZSU_BLEND = os.path.join(ROOT, "assets-src", "blend", "zsu234.blend")
ZSU_SCALE = 6.54 / 3.951
# Pivots in the contributed file's frame: the turret ring's centre on the hull's top, the guns'
# trunnions (the barrels' origin), the middle of the Gun Dish's base on the turret roof.
ZSU_TURRET = (0.0, 0.0, 1.17)
ZSU_TRUNNION = (0.0, -0.56, 1.3575)
ZSU_DISH = (0.0, 0.778, 1.64)


def contributed_frame(blend, names, tracks, scale):
    """A contributed vehicle's faces by object (`mklib.contributed`) and the map from its file's
    frame (front towards -y, its own scale) to this model's metres: nose +y, the lowest point
    of its `tracks` on the ground."""
    faces = mklib.contributed(blend, names)
    ground = min(p.z for n in tracks for pts, _ in faces[n] for p in pts)

    def metres(p):
        return mklib.v3((-p[0] * scale, -p[1] * scale, (p[2] - ground) * scale))

    return faces, metres


def zsu_parts(paint=OLIVE, dark=OLIVE_DARK, steel=STEEL, rubber=RUBBER):
    """The contributed hull with its tracks, the turret, the guns and the Gun Dish in metres,
    each about its pivot; then the turret's place on the hull and the guns' and the dish's on
    the turret."""
    faces, metres = contributed_frame(ZSU_BLEND, ["Shilka", "L Track", "R Track", "Turret", "Barrels", "Radar"],
                                      ["L Track", "R Track"], ZSU_SCALE)
    turret_at, trunnion_at, dish_at = (metres(p) for p in (ZSU_TURRET, ZSU_TRUNNION, ZSU_DISH))
    body = {168: paint, 171: dark, 175: dark, 239: rubber}
    hull = Geo()
    for n in ("Shilka", "L Track", "R Track"):
        hull.add(mklib.painted(faces[n], body, metres))
    turret = mklib.painted(faces["Turret"], body, lambda p: metres(p) - turret_at)
    dish = mklib.painted(faces["Radar"], body, lambda p: metres(p) - dish_at)
    guns = mklib.painted(faces["Barrels"], {168: dark, 239: steel}, lambda p: metres(p) - trunnion_at)
    return hull, turret, guns, dish, turret_at, trunnion_at - turret_at, dish_at - turret_at


def zsu():
    root, lod0, lod1 = levels(ZSU, 16000)
    hull, turret, guns, dish, turret_at, trunnion, dish_at = zsu_parts()
    intact = mesh_obj("aaa_110_lod0_s1v0", hull, lod0)
    t = part("aaa_110_lod0_s1v0_part1", turret, intact, turret_at, TURRET_SLOT, 0)
    part("aaa_110_lod0_s1v0_part2", guns, t, trunnion, GUN_SLOT, 1)
    part("aaa_110_lod0_s1v0_part3", dish, t, dish_at, RADAR_SLOT, 0)
    # The wreck: burnt hull, the turret knocked askew, the guns drooping, the dish thrown down.
    hull, turret, guns, dish, turret_at, trunnion, dish_at = zsu_parts(BURNT, BURNT, BURNT, BURNT)
    w = hull
    top = turret.add(guns.rotated_x(-0.25).transformed(lambda p: p + trunnion))
    w.add(top.rotated_z(0.45).transformed(lambda p: p + turret_at + mklib.v3((0.2, 0.1, -0.05))))
    w.add(dish.rotated_x(1.3).rotated_z(2.0).transformed(lambda p: p + mklib.v3((-2.6, -1.4, 0.5))))
    mesh_obj("aaa_110_lod0_s1v1", w, lod0)
    far(lod1, "aaa_110", [(-1.78, 1.78, -3.08, 3.46, 0.2, 2.0), (-1.73, 1.73, -1.75, 1.95, 2.0, 2.7)])


# ----------------------------------------------------------------------------------------- S-60


def s60_carriage(paint=OLIVE, wheels=RUBBER):
    """Four-wheeled carriage on its jacks, outriggers out, inside a sandbag ring."""
    g = Geo()
    g.add(block(-0.75, 0.75, -2.0, 2.0, 0.55, 0.85, paint))
    for sx in (-1, 1):
        for y in (-1.3, 1.3):
            g.add(wheel((sx * 1.0, y, 0.48), 0.45, 0.3, wheels, n=8))
    # Outriggers to the ground, each with a jack pad.
    for a in (45, 135, 225, 315):
        t = math.radians(a)
        dx, dy = math.sin(t), math.cos(t)
        ex, ey = dx * 2.6, dy * 2.6
        g.add(frustum((dx * 0.6, dy * 0.6, 0.7), (ex, ey, 0.15), 0.08, 0.08, paint, n=4))
        g.add(block(ex - 0.2, ex + 0.2, ey - 0.2, ey + 0.2, 0.0, 0.12, STEEL))
    # Towbar and the ready ammunition crate beside the gun.
    g.add(frustum((0, 2.0, 0.65), (0, 3.0, 0.35), 0.05, 0.05, paint, n=4))
    g.add(block(1.4, 2.0, -0.6, 0.2, 0.0, 0.45, OLIVE_DARK))
    g.add(sandbag_ring(4.0, 0.7, 14, gap=0.9))
    return g


def s60_mount(paint=OLIVE):
    """Cradle and the shield around the traverse pivot."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.25), 0.55, 0.5, paint, n=8))
    for sx in (-1, 1):
        g.add(block(sx * 0.25 - 0.08, sx * 0.25 + 0.08, -0.4, 0.4, 0.2, 0.75, paint))
        # Gunner's seats and sights.
        g.add(block(sx * 0.75 - 0.18, sx * 0.75 + 0.18, -0.5, -0.1, 0.35, 0.5, OLIVE_DARK))
    # Shield: a front plate with angled wings.
    g.face2([(-0.6, 0.55, 0.35), (0.6, 0.55, 0.35), (0.6, 0.55, 1.25), (-0.6, 0.55, 1.25)], paint)
    for sx in (-1, 1):
        g.face2([(sx * 0.6, 0.55, 0.35), (sx * 1.0, 0.25, 0.35), (sx * 1.0, 0.25, 1.1), (sx * 0.6, 0.55, 1.25)], paint)
    return g


def s60_gun():
    """The 57 mm barrel with its muzzle brake and recoil cylinders (pivot at the trunnions)."""
    g = Geo()
    g.add(block(-0.16, 0.16, -0.9, 0.5, -0.14, 0.14, OLIVE_DARK))
    g.add(barrel(0.5, 4.2, 0.055))
    g.add(barrel(4.1, 4.45, 0.09, n=6))
    for sx in (-1, 1):
        g.add(barrel(0.0, 1.6, 0.04, x=sx * 0.12, z=0.17, paint=OLIVE_DARK))
    return g


def s60():
    root, lod0, lod1 = levels(S60, 16000)
    intact = mesh_obj("aaa_111_lod0_s1v0", s60_carriage(), lod0)
    mount = part("aaa_111_lod0_s1v0_part1", s60_mount(), intact, (0, 0, 0.85), TURRET_SLOT, 0)
    part("aaa_111_lod0_s1v0_part2", s60_gun(), mount, (0, 0.1, 0.8), GUN_SLOT, 1)
    w = s60_carriage(BURNT, BURNT).rotated_x(0.05)
    w.add(s60_mount(BURNT).rotated_z(-0.6).transformed(lambda p: p + mklib.v3((0, 0, 0.8))))
    w.add(s60_gun().recolour(BURNT).rotated_x(-0.12).rotated_z(-0.6).transformed(lambda p: p + mklib.v3((0, 0, 1.55))))
    mesh_obj("aaa_111_lod0_s1v1", w, lod0)
    far(lod1, "aaa_111", [(-1.2, 1.2, -2.0, 2.0, 0.1, 0.9), (-0.1, 0.1, 0.0, 4.4, 1.5, 1.8)])


# -------------------------------------------------------------------------------------- MANPADS


def soldier(kneel, paint=OLIVE):
    """A low-poly soldier facing +y, standing or kneeling, around his feet."""
    g = Geo()
    hip = 0.55 if kneel else 0.95
    if kneel:
        # Kneeling: one shin on the ground, the other leg up.
        g.add(block(-0.22, -0.04, -0.45, 0.05, 0.0, 0.16, paint))
        g.add(block(-0.22, -0.04, -0.05, 0.12, 0.0, hip, paint))
        g.add(block(0.04, 0.22, 0.15, 0.45, 0.0, 0.5, paint))
        g.add(block(0.04, 0.22, -0.05, 0.45, 0.42, hip, paint))
    else:
        for sx in (-1, 1):
            g.add(block(sx * 0.13 - 0.08, sx * 0.13 + 0.08, -0.08, 0.1, 0.0, hip, paint))
    g.add(block(-0.22, 0.22, -0.13, 0.13, hip, hip + 0.6, paint, taper=0.03))
    g.add(frustum((0, 0, hip + 0.6), (0, 0, hip + 0.86), 0.1, 0.11, SKIN, n=6))
    # Helmet.
    g.add(frustum((0, 0, hip + 0.86), (0, 0, hip + 0.98), 0.15, 0.1, OLIVE_DARK, n=6))
    return g


def launcher():
    """SA-14 tube with its grip stock and sight, the shooter's shoulder at the origin."""
    g = Geo()
    g.add(barrel(-0.45, 1.05, 0.045, paint=OLIVE_DARK))
    g.add(frustum((0, 1.05, 0), (0, 1.12, 0), 0.06, 0.05, OLIVE_DARK, n=6))
    g.add(block(-0.04, 0.04, 0.05, 0.3, -0.25, -0.04, STEEL))
    g.add(block(-0.12, -0.04, 0.3, 0.42, 0.03, 0.12, STEEL))
    return g


def manpads_position(burnt=False):
    g = sandbag_ring(1.6, 0.5, 9, gap=2.2)
    if burnt:
        g = g.recolour(BURNT)
    return g


def manpads():
    root, lod0, _ = levels(MANPADS, 32769, far_level=False)
    intact = mesh_obj("aaa_112_lod0_s1v0", manpads_position().add(
        soldier(False).rotated_z(2.6).transformed(lambda p: p + mklib.v3((-0.9, -0.6, 0)))
        .add(barrel(-0.5, 0.5, 0.045, x=0.0, z=0.0, paint=OLIVE_DARK).rotated_x(1.2).transformed(lambda p: p + mklib.v3((-0.95, -0.45, 1.2))))
    ), lod0)
    shooter = part("aaa_112_lod0_s1v0_part1", soldier(True), intact, (0.3, 0.2, 0), TURRET_SLOT, 0)
    part("aaa_112_lod0_s1v0_part2", launcher(), shooter, (0.16, -0.05, 1.32), GUN_SLOT, 1)
    mesh_obj("aaa_112_lod0_s1v1", manpads_position(True), lod0)


# ---------------------------------------------------------------------------- defensive position


def position():
    """A sandbag wall 10 m round, chest high, its foot buried (for sloping ground),
    open to the rear for a way in. The client scales it across to fit the units inside; `_cold`:
    not warm in the FLIR picture like the units."""
    root, lod0, _ = levels(POSITION, 32769, far_level=False)
    lod0["radius"] = int(11 * K)
    g = sandbag_ring(10.0, 1.9, 40, gap=0.35, z0=-0.8)
    # A top course of lighter bags, so the wall's line shows from above.
    top = Geo()
    for k in range(40):
        a = 2 * math.pi * (k + 0.5) / 40
        if abs(math.atan2(math.sin(a), math.cos(a))) < 0.175:
            continue
        top.add(block(-0.75, 0.75, -0.35, 0.35, 1.05, 1.3, Ramp(0xA1, 0xA2)).rotated_z(-a)
                .transformed(lambda p, a=a: p + mklib.v3((9.7 * math.sin(a), 9.7 * math.cos(a), 0))))
    mesh_obj("aaa_123_lod0_cold", g.add(top), lod0)


# ------------------------------------------------------------------------------ Patriot launcher


def semitrailer(length, paint=OLIVE, wheels=RUBBER):
    """A flatbed semitrailer (front at +y, deck at 1.3 m) on two rear axles, legs down."""
    g = Geo()
    y0, y1 = -length / 2, length / 2
    g.add(block(-1.25, 1.25, y0, y1, 1.05, 1.3, paint))
    for sx in (-1, 1):
        g.add(block(sx * 0.6 - 0.12, sx * 0.6 + 0.12, y0 + 0.3, y1 - 0.3, 0.8, 1.05, OLIVE_DARK))
        for y in (y0 + 0.9, y0 + 2.0):
            g.add(wheel((sx * 1.0, y, 0.5), 0.5, 0.45, wheels, n=8))
        # Levelling jacks at the corners.
        for y in (y0 + 0.25, y1 - 0.4):
            g.add(block(sx * 1.35 - 0.1, sx * 1.35 + 0.1, y - 0.1, y + 0.1, 0.0, 1.1, STEEL))
            g.add(block(sx * 1.35 - 0.25, sx * 1.35 + 0.25, y - 0.25, y + 0.25, 0.0, 0.06, STEEL))
    return g


def tractor(paint=OLIVE, wheels=RUBBER):
    """A heavy truck tractor (HEMTT-ish) with its cab forward, around its rear axles."""
    g = Geo()
    g.add(block(-1.2, 1.2, -2.6, 3.4, 0.9, 1.25, OLIVE_DARK))
    g.add(block(-1.25, 1.25, 1.6, 3.6, 1.25, 2.9, paint, taper=0.1, taper_y=0.15))
    g.add(block(-1.05, 1.05, 3.55, 3.62, 2.1, 2.75, GLASS))
    for sx in (-1, 1):
        g.add(block(sx * 1.25 - 0.02 * sx, sx * 1.26, 2.3, 3.3, 2.1, 2.7, GLASS))
        for y in (-2.0, -0.7, 2.6):
            g.add(wheel((sx * 1.05, y, 0.6), 0.6, 0.5, wheels, n=8))
    g.add(block(-1.0, 1.0, 0.2, 1.5, 1.25, 1.9, paint))
    return g


def canisters(paint=OLIVE):
    """Four launch canisters in a 2 x 2 box, pivot at the rear lower edge, pointing +y."""
    g = Geo()
    g.add(block(-1.05, 1.05, 0.0, 5.8, 0.0, 2.1, paint))
    for sx in (-1, 1):
        for z in (0.5, 1.6):
            # The canister lids (darker squares on the front face).
            g.face([(sx * 0.95, 5.81, z - 0.42), (sx * 0.1, 5.81, z - 0.42), (sx * 0.1, 5.81, z + 0.42), (sx * 0.95, 5.81, z + 0.42)], OLIVE_DARK, (0, 0, 1.05))
    # Stiffening ribs along the sides.
    for y in (1.0, 2.9, 4.8):
        g.add(block(-1.1, 1.1, y, y + 0.2, -0.05, 2.15, OLIVE_DARK))
    return g


def patriot_turntable(paint=OLIVE):
    """Traverse ring and the elevation cradle on the trailer bed."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.3), 1.0, 0.95, paint, n=8))
    for sx in (-1, 1):
        g.add(block(sx * 1.0 - 0.1, sx * 1.0 + 0.1, -0.5, 0.4, 0.2, 0.8, OLIVE_DARK))
    return g


def launcher_body(paint=OLIVE, wheels=RUBBER):
    """Trailer and tractor, the cab to the rear (-y): the canisters fire over the trailer's tail."""
    g = semitrailer(9.0, paint, wheels).add(tractor(paint, wheels).transformed(lambda p: p + mklib.v3((0, 7.2, 0))))
    # A generator set behind the gooseneck.
    g.add(block(-1.0, 1.0, 3.2, 4.4, 1.3, 2.3, OLIVE_DARK if paint is OLIVE else paint))
    return g.rotated_z(math.pi)


def patriot_launcher():
    root, lod0, lod1 = levels(PATRIOT_LN, 20000)
    intact = mesh_obj("aaa_113_lod0_s1v0", launcher_body(), lod0)
    table = part("aaa_113_lod0_s1v0_part1", patriot_turntable(), intact, (0, 1.2, 1.3), TURRET_SLOT, 0)
    part("aaa_113_lod0_s1v0_part2", canisters(), table, (0, -0.9, 0.7), GUN_SLOT, 1)
    w = launcher_body(BURNT, BURNT)
    w.add(canisters(BURNT).rotated_x(0.15).rotated_z(0.3).transformed(lambda p: p + mklib.v3((0.4, 0.0, 1.1))))
    mesh_obj("aaa_113_lod0_s1v1", w, lod0)
    far(lod1, "aaa_113", [(-1.25, 1.25, -10.8, 4.5, 0.4, 1.3), (-1.25, 1.25, -10.8, -8.8, 1.3, 2.9), (-1.05, 1.05, 0.3, 5.5, 1.6, 4.3)])


# --------------------------------------------------------------------------------- Patriot radar


def phased_array(paint=OLIVE):
    """The AN/MPQ-53 shelter with its big slanted array face to the front (+y)."""
    g = Geo()
    g.add(block(-1.2, 1.2, -2.2, 1.0, 0.0, 2.3, paint))
    # The array: an octagonal plate leaning back 22 degrees, on a frame on the front of the shelter.
    face = Geo()
    n = 8
    pts = [(1.25 * math.cos(2 * math.pi * (k + 0.5) / n), 0.0, 1.25 * math.sin(2 * math.pi * (k + 0.5) / n)) for k in range(n)]
    back = [(x, -0.25, z) for x, _, z in pts]
    face.add(mklib.tube([[mklib.v3(p) for p in back], [mklib.v3(p) for p in pts]], OLIVE_DARK))
    g.add(face.rotated_x(-0.38).transformed(lambda p: p + mklib.v3((0, 1.35, 1.9))))
    # Three small arrays below the main one, and the IFF bar along its top.
    for x in (-0.8, 0.0, 0.8):
        g.add(block(x - 0.25, x + 0.25, 1.0, 1.2, 0.35, 0.65, OLIVE_DARK))
    g.add(block(-1.0, 1.0, 1.75, 1.9, 3.15, 3.3, STEEL))
    return g


def patriot_radar():
    root, lod0, lod1 = levels(PATRIOT_RADAR, 20000)
    intact = mesh_obj("aaa_114_lod0_s1v0", semitrailer(7.0), lod0)
    part("aaa_114_lod0_s1v0_part1", phased_array(), intact, (0, 0.2, 1.3), TURRET_SLOT, 0)
    w = semitrailer(7.0, BURNT, BURNT)
    w.add(phased_array(BURNT).recolour(BURNT).rotated_z(-0.25).rotated_x(-0.1).transformed(lambda p: p + mklib.v3((0, 0.2, 1.2))))
    mesh_obj("aaa_114_lod0_s1v1", w, lod0)
    far(lod1, "aaa_114", [(-1.25, 1.25, -3.5, 3.5, 0.4, 1.3), (-1.2, 1.2, -2.0, 1.2, 1.3, 3.6), (-1.2, 1.2, 1.2, 1.7, 2.0, 4.4)])


# ---------------------------------------------------------------------------------------- Gepard


def gepard_hull(paint=OLIVE, wheels=RUBBER, dark=OLIVE_DARK, steel=STEEL):
    """Leopard 1 hull, 7.1 x 3.3 m, seven road wheels and four return rollers a side, the
    tracks round the rear sprocket and front idler, the wedge glacis in front."""
    g = Geo()
    g.add(mklib.side_prism([(-3.5, 0.5), (3.0, 0.5), (3.55, 1.05), (3.2, 1.55), (-3.5, 1.6)], -1.4, 1.4, paint))
    for sx in (-1, 1):
        x = sx * 1.5
        g.add(running_gear(x, 0.36, [-2.75 + k * 0.85 for k in range(7)], 0.33, (3.28, 0.6, 0.28), (-3.35, 0.62, 0.3),
                           dark, rollers=(-2.0, -0.6, 0.8, 2.2), track=wheels, hub=steel))
        # Side skirts.
        g.add(block(x + sx * 0.21 - 0.03, x + sx * 0.21 + 0.03, -3.3, 3.25, 0.7, 1.25, paint))
    g.add(block(-1.2, 1.2, -3.45, -1.8, 1.6, 1.7, dark))
    g.add(block(-1.1, -0.5, 2.3, 2.8, 1.55, 1.65, paint))
    return g


def gepard_turret(paint=OLIVE, dark=OLIVE_DARK, glass=GLASS):
    """The big boxy turret with its gun housings to the sides and the tracking radar in front."""
    g = Geo()
    g.add(block(-1.25, 1.25, -1.6, 1.5, 0.0, 1.15, paint, taper=0.1, taper_y=0.2))
    # Turret bustle and the cheek housings that carry the guns.
    g.add(block(-1.1, 1.1, -2.1, -1.5, 0.15, 1.0, dark))
    for x0 in (-1.33, 1.25):
        g.add(block(x0, x0 + 0.08, -0.6, 0.9, 0.3, 1.0, dark))
    # Tracking radar: a round dish on the turret front.
    g.add(frustum((0, 1.45, 0.75), (0, 1.75, 0.75), 0.5, 0.42, dark, n=10))
    g.add(block(0.5, 0.9, 0.4, 0.9, 1.15, 1.35, glass))
    return g


def gepard_guns():
    """The two 35 mm Oerlikons in their housings outside the turret (pivot at the trunnions)."""
    g = Geo()
    for sx in (-1, 1):
        x = sx * 1.6
        g.add(block(x - 0.22, x + 0.22, -1.0, 0.9, -0.3, 0.3, OLIVE))
        g.add(barrel(0.9, 3.4, 0.05, x=x))
        g.add(barrel(3.2, 3.55, 0.08, x=x))
    # The cross shaft through the turret.
    g.add(barrel(-0.1, 0.1, 0.12, x=0.0).rotated_z(math.pi / 2))
    return g


def gepard_search():
    """The search radar folded up on the turret's rear: a wide flat dish on a mast."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.45), 0.1, 0.08, STEEL, n=6))
    g.add(block(-1.0, 1.0, -0.1, 0.05, 0.45, 0.95, OLIVE_DARK, taper=0.25))
    return g


def gepard():
    root, lod0, lod1 = levels(GEPARD, 16000)
    intact = mesh_obj("aaa_115_lod0_s1v0", gepard_hull(), lod0)
    turret = part("aaa_115_lod0_s1v0_part1", gepard_turret(), intact, (0, 0.2, 1.6), TURRET_SLOT, 0)
    part("aaa_115_lod0_s1v0_part2", gepard_guns(), turret, (0, 0.2, 0.65), GUN_SLOT, 1)
    part("aaa_115_lod0_s1v0_part3", gepard_search(), turret, (0, -1.8, 1.0), RADAR_SLOT, 0)
    w = gepard_hull(BURNT, BURNT, BURNT, BURNT)
    w.add(gepard_turret(BURNT, BURNT, BURNT).rotated_z(-0.5).transformed(lambda p: p + mklib.v3((-0.2, 0.2, 1.55))))
    guns = gepard_guns().recolour(BURNT).rotated_x(-0.2)
    w.add(guns.rotated_z(-0.5).transformed(lambda p: p + mklib.v3((-0.1, 0.4, 2.15))))
    mesh_obj("aaa_115_lod0_s1v1", w, lod0)
    far(lod1, "aaa_115", [(-1.6, 1.6, -3.5, 3.5, 0.2, 1.6), (-1.8, 1.8, -1.6, 1.8, 1.6, 2.8)])


# ----------------------------------------------------------------------- drone command center

# The launch rail (crates/stealth-sim/src/uav.rs RAMP_*): its rear end where a drone sits, metres
# forward of the bunker's centre and up, its length and its rise (radians).
RAMP_Y = 7.0
RAMP_Z = 1.3
RAMP_LEN = 7.0
RAMP_RISE = 0.21


def bunker(paint=CONCRETE, earth=EARTH, door=STEEL):
    """An earth-covered concrete bunker, 9 x 7 m, its blast door and wing walls to the front
    (+y), the vents and the antenna mast on the mound."""
    g = Geo()
    # The mound: earth heaped over the roof and against the sides and back.
    g.add(mklib.hexa(
        [(-7.5, -7.0, 0.0), (7.5, -7.0, 0.0), (7.5, 3.4, 0.0), (-7.5, 3.4, 0.0),
         (-4.6, -4.2, 3.4), (4.6, -4.2, 3.4), (4.6, 2.6, 3.4), (-4.6, 2.6, 3.4)],
        earth,
    ))
    # The front wall with its blast door, the wing walls splaying out to the ramp.
    g.add(block(-4.6, 4.6, 2.5, 3.6, 0.0, 3.1, paint))
    g.add(block(-1.1, 1.1, 3.6, 3.75, 0.0, 2.2, door))
    g.add(block(-1.3, 1.3, 3.6, 3.7, 2.2, 2.4, paint))
    g.add(block(2.0, 3.2, 3.6, 3.65, 1.7, 1.9, GLASS))
    for sx in (-1, 1):
        # A wall 0.5 m thick from the front wall's corner out to the side, falling to the front.
        a, b = sorted((sx * 4.6, sx * 5.1))
        c, d = sorted((sx * 6.3, sx * 6.8))
        g.add(mklib.hexa(
            [(a, 3.2, 0.0), (b, 3.2, 0.0), (d, 6.0, 0.0), (c, 6.0, 0.0),
             (a, 3.2, 3.1), (b, 3.2, 3.1), (d, 6.0, 0.6), (c, 6.0, 0.6)],
            paint,
        ))
    # Vents on the mound, a generator set to the side.
    for x in (-2.5, 2.5):
        g.add(frustum((x, -1.0, 3.3), (x, -1.0, 4.1), 0.25, 0.25, STEEL, n=6))
        g.add(frustum((x, -1.0, 4.1), (x, -1.0, 4.3), 0.4, 0.1, STEEL, n=6))
    g.add(block(7.0, 8.4, 0.5, 2.6, 0.0, 1.5, OLIVE))
    g.add(block(7.15, 8.25, 2.6, 2.65, 0.3, 1.2, OLIVE_DARK))
    return g


def antenna(paint=STEEL):
    """The mast on the mound: a lattice-like pole, the datalink dish and two whips."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 9.0), 0.16, 0.07, paint, n=6))
    for z in (2.5, 5.0, 7.5):
        g.add(block(-0.35, 0.35, -0.04, 0.04, z, z + 0.08, paint))
    # The datalink dish facing forward, and the whips either side.
    g.add(frustum((0, 0.1, 8.0), (0, 0.45, 8.0), 0.15, 0.6, OLIVE_DARK, n=10))
    for sx in (-1, 1):
        g.add(frustum((sx * 0.35, 0, 7.5), (sx * 0.35, 0, 10.5), 0.03, 0.015, paint, n=4))
    return g


def ramp(paint=STEEL, legs=OLIVE_DARK):
    """The pneumatic launch rail: a beam rising RAMP_RISE over RAMP_LEN on an A-frame, the
    cylinder under it and the cradle at its rear end (its origin)."""
    rail = Geo()
    rail.add(block(-0.12, 0.12, -0.3, RAMP_LEN, -0.22, 0.0, paint))
    for sx in (-1, 1):
        rail.add(block(sx * 0.2 - 0.04, sx * 0.2 + 0.04, -0.3, RAMP_LEN, -0.05, 0.06, paint))
    rail.add(block(-0.3, 0.3, 0.0, 0.8, 0.0, 0.12, OLIVE_DARK))
    rail.add(frustum((0, 0.3, -0.38), (0, RAMP_LEN - 1.2, -0.38), 0.13, 0.13, OLIVE, n=8))
    g = rail.rotated_x(RAMP_RISE).transformed(lambda p: p + mklib.v3((0, RAMP_Y, RAMP_Z)))
    # The A-frame at the front, a trestle at the back, the compressor beside it.
    top = RAMP_Z + (RAMP_LEN - 1.0) * math.sin(RAMP_RISE) - 0.2
    yf = RAMP_Y + (RAMP_LEN - 1.0) * math.cos(RAMP_RISE)
    for sx in (-1, 1):
        g.add(frustum((sx * 1.3, yf, 0.0), (sx * 0.1, yf, top), 0.07, 0.06, legs, n=4))
        g.add(frustum((sx * 0.9, RAMP_Y + 0.5, 0.0), (sx * 0.1, RAMP_Y + 0.5, RAMP_Z - 0.1), 0.07, 0.06, legs, n=4))
    g.add(block(-1.5, 1.5, yf - 0.05, yf + 0.05, 0.4, 0.5, legs))
    g.add(block(1.2, 2.2, RAMP_Y - 0.5, RAMP_Y + 0.9, 0.0, 0.9, OLIVE))
    return g


def drone_center():
    root, lod0, lod1 = levels(DRONES, 24000)
    g = bunker()
    g.add(antenna().transformed(lambda p: p + mklib.v3((0, -2.5, 3.4))))
    g.add(ramp())
    mesh_obj("aaa_116_lod0_s1v0", g, lod0)
    # Wrecked: the door blown in, the mast down across the mound, the rail fallen off its legs.
    w = bunker(BURNT, EARTH, BURNT)
    w.add(block(-1.1, 1.1, 3.7, 3.8, 0.0, 2.2, 0x00))
    w.add(antenna(BURNT).rotated_x(-1.35).transformed(lambda p: p + mklib.v3((0.5, -2.5, 3.6))))
    w.add(ramp(BURNT, BURNT).rotated_z(0.25).rotated_x(-0.12).transformed(lambda p: p + mklib.v3((0.8, -0.6, -0.6))))
    mesh_obj("aaa_116_lod0_s1v1", w, lod0)
    far(lod1, "aaa_116", [(-6.5, 6.5, -6.0, 3.6, 0.0, 2.6), (-0.4, 0.4, RAMP_Y, RAMP_Y + RAMP_LEN, 0.5, 2.6)])


# ---------------------------------------------------------------------------------- armour common


def moved(g, d):
    return g.transformed(lambda p: p + mklib.v3(d))


def rotated_y(g, a):
    """Roll about the y axis (positive tips +x down)."""
    c, s = math.cos(a), math.sin(a)
    return g.transformed(lambda p: mklib.v3((p.x * c + p.z * s, p.y, -p.x * s + p.z * c)))


def on_ground(g, x, y, sink=0.05):
    """`g` moved to (x, y), resting on the ground (sunk in a little)."""
    lo, _ = g.bounds()
    return moved(g, (x, y, -lo.z - sink))


def inset(poly, t):
    """A convex (y, z) polygon shrunk by `t` (each edge moved inwards)."""
    n = len(poly)
    area = sum(poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1] for i in range(n))
    sgn = 1.0 if area > 0 else -1.0
    lines = []
    for i in range(n):
        (ay, az), (by, bz) = poly[i], poly[(i + 1) % n]
        dy, dz = by - ay, bz - az
        ln = math.hypot(dy, dz)
        ny, nz = -dz / ln * sgn, dy / ln * sgn
        lines.append(((ay + ny * t, az + nz * t), (dy, dz)))
    out = []
    for i in range(n):
        (p, d), (q, e) = lines[i - 1], lines[i]
        den = d[0] * e[1] - d[1] * e[0]
        if abs(den) < 1e-9:
            out.append(q)
            continue
        u = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / den
        out.append((p[0] + d[0] * u, p[1] + d[1] * u))
    return out


def track_belt(x, w, ys, r, front, rear, t=0.07, paint=RUBBER):
    """A track loop centred on x (width w): the bottom run under the road wheels at `ys` (radius
    r), round the front and rear wheels ((y, z, radius) each) and the top run between them."""
    pts = [(min(ys), 0.0), (max(ys), 0.0)]
    for (cy, cz, cr), angles in ((front, (-35, 25, 80)), (rear, (100, 155, 215))):
        pts += [(cy + (cr + t) * math.cos(math.radians(a)), cz + (cr + t) * math.sin(math.radians(a))) for a in angles]
    inner = inset(pts, t)
    g = Geo()
    x0, x1 = x - w / 2, x + w / 2
    for i in range(len(pts)):
        j = (i + 1) % len(pts)
        quad = [pts[i], pts[j], inner[j], inner[i]]
        g.add(mklib.hexa([(x0, y, z) for y, z in quad] + [(x1, y, z) for y, z in quad], paint))
    return g


def running_gear(x, w, ys, r, front, rear, paint, rollers=(), t=0.07, track=RUBBER, hub=STEEL):
    """Track, road wheels with their hubs, drive sprocket / idler and return rollers on one side."""
    sx = 1 if x > 0 else -1
    g = track_belt(x, w, ys, r, front, rear, t, track)
    for y in ys:
        g.add(wheel((x, y, r + t), r, w * 0.85, paint, n=8))
        g.add(frustum((x + sx * w * 0.42, y, r + t), (x + sx * (w * 0.42 + 0.05), y, r + t), r * 0.35, r * 0.3, hub, n=6))
    for cy, cz, cr in (front, rear):
        g.add(wheel((x, cy, cz), cr, w * 0.75, hub, n=8))
    (fy, fz, fr), (ry, rz, rr) = front, rear
    for y in rollers:
        top = rz + rr + (fz + fr - rz - rr) * (y - ry) / (fy - ry)
        g.add(wheel((x, y, top - 0.11), 0.11, w * 0.6, paint, n=6))
    return g


def plate(x0, x1, a, b, th, paint):
    """A plate of thickness `th` lying on the sloped line a-b ((y, z) points), across x0..x1."""
    (ya, za), (yb, zb) = a, b
    dy, dz = yb - ya, zb - za
    ln = math.hypot(dy, dz)
    ny, nz = -dz / ln, dy / ln
    if nz < 0:
        ny, nz = -ny, -nz
    q = [(ya, za), (yb, zb), (yb + ny * th, zb + nz * th), (ya + ny * th, za + nz * th)]
    return mklib.hexa([(x0, y, z) for y, z in q] + [(x1, y, z) for y, z in q], paint)


def plan_tube(plan, levels, paint):
    """A turret from a plan-view outline ((x, y) points) at levels (z, x scale, y scale, y shift)."""
    return mklib.tube([[(x * kx, y * ky + dy, z) for x, y in plan] for z, kx, ky, dy in levels], paint)


def mirror_half(half):
    """Full outline from its right half, front centre first, running clockwise to the rear."""
    return half + [(-x, y) for x, y in reversed(half[1:])]


def both_sides(f):
    """Geometry built by f(sx) for the right (sx=1) and the left (sx=-1) side."""
    g = Geo()
    for sx in (-1, 1):
        g.add(f(sx))
    return g


def x_span(sx, a, b):
    return (sx * a, sx * b) if sx > 0 else (sx * b, sx * a)


# ----------------------------------------------------------------------------------------- T-90A


def t90_glacis(y):
    return 1.0 + (3.43 - y) * 0.45 / 1.23


def t90_hull():
    """Hull 6.9 x 3.8 m: six road wheels a side under rubber-flapped skirts, the long flat glacis
    with its Kontakt-5 blocks, the fuel drums and unditching log on the rear."""
    g = Geo()
    g.add(mklib.side_prism([(-3.43, 0.6), (-3.25, 0.42), (2.85, 0.42), (3.43, 0.95), (-3.43, 0.95)], -1.12, 1.12, OLIVE))
    g.add(mklib.side_prism([(-3.43, 0.92), (3.43, 0.92), (3.43, 1.0), (2.2, 1.45), (-3.3, 1.45), (-3.43, 1.3)], -1.62, 1.62, OLIVE))

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.5, 0.58, [2.45 - k * 0.97 for k in range(6)], 0.37, (3.05, 0.55, 0.26), (-3.12, 0.55, 0.28), OLIVE_DARK))
        s.add(block(*x_span(sx, 1.62, 1.87), -3.35, 3.3, 0.92, 0.97, OLIVE))
        # Skirt: rubber panels with flaps along the bottom, armoured panels in front.
        s.add(block(*x_span(sx, 1.83, 1.87), -3.0, 1.9, 0.65, 0.95, OLIVE))
        for k in range(7):
            y0 = -3.0 + k * 0.7
            s.add(block(*x_span(sx, 1.84, 1.86), y0 + 0.04, y0 + 0.64, 0.5, 0.65, RUBBER))
        s.add(block(*x_span(sx, 1.81, 1.92), 1.9, 3.3, 0.52, 0.95, OLIVE))
        # Fender stowage: boxes on the right, the fuel tanks on the left.
        if sx > 0:
            s.add(block(1.62, 1.84, -2.7, -0.9, 0.97, 1.25, OLIVE_DARK))
        else:
            for y0 in (-2.9, -1.9, -0.9):
                s.add(block(-1.84, -1.62, y0, y0 + 0.9, 0.97, 1.32, OLIVE))
        # Glacis ERA either side of the driver's vision block.
        s.add(plate(*x_span(sx, 0.18, 1.4), (3.32, t90_glacis(3.32)), (2.35, t90_glacis(2.35)), 0.12, OLIVE_DARK))
        # Fuel drums across the rear plate.
        s.add(wheel((sx * 0.62, -3.66, 1.18), 0.28, 0.95, OLIVE_DARK, n=8))
        return s

    g.add(both_sides(side))
    g.add(wheel((0, -3.62, 1.6), 0.12, 3.1, KHAKI, n=6))
    g.add(block(-1.25, 1.25, -3.2, -1.6, 1.45, 1.5, OLIVE_DARK))
    g.add(block(-0.3, 0.3, 1.75, 2.15, 1.45, 1.53, OLIVE_DARK))
    g.add(block(-0.2, 0.2, 2.12, 2.17, 1.47, 1.52, GLASS))
    return g


def t90_turret():
    """The low, rounded welded turret (pivot at the ring's centre on the roof), Kontakt-5
    wedges and Shtora emitters on its front, the cupola right, the sight left, the stowage box and
    snorkel on the rear."""
    plan = mirror_half([(0.0, 1.35), (0.8, 1.3), (1.35, 0.85), (1.52, 0.1), (1.42, -0.7), (1.1, -1.25), (0.5, -1.5)])
    g = plan_tube(plan, [(0.0, 1.0, 1.0, 0.0), (0.38, 1.0, 1.0, 0.0), (0.6, 0.9, 0.92, -0.03), (0.75, 0.72, 0.75, -0.08)], OLIVE)

    def side(sx):
        s = Geo()
        # The ERA "brows": wedges sloping down to the front.
        s.add(mklib.hexa([(sx * 0.28, 1.3, 0.08), (sx * 1.3, 0.95, 0.08), (sx * 1.48, 1.45, 0.08), (sx * 0.28, 2.0, 0.08),
                          (sx * 0.28, 1.3, 0.7), (sx * 1.3, 0.95, 0.62), (sx * 1.48, 1.45, 0.36), (sx * 0.28, 2.0, 0.4)], OLIVE))
        # Shtora emitter boxes with their red lenses.
        s.add(block(*x_span(sx, 0.45, 0.9), 1.5, 1.92, 0.42, 0.74, OLIVE_DARK))
        s.add(block(*x_span(sx, 0.5, 0.85), 1.92, 1.95, 0.47, 0.7, LENS))
        # Smoke grenade tubes on the turret sides.
        for k in range(3):
            s.add(frustum((sx * 1.3, 0.4 - k * 0.22, 0.5), (sx * 1.5, 0.55 - k * 0.22, 0.7), 0.06, 0.06, OLIVE_DARK, n=6))
        return s

    g.add(both_sides(side))
    g.add(block(-0.98, -0.55, 0.55, 1.0, 0.68, 0.98, OLIVE_DARK))
    g.add(block(-0.93, -0.6, 1.0, 1.03, 0.75, 0.93, GLASS))
    g.add(frustum((-0.55, -0.35, 0.68), (-0.55, -0.35, 0.8), 0.32, 0.3, OLIVE_DARK, n=8))
    g.add(frustum((0.6, -0.2, 0.66), (0.6, -0.2, 0.9), 0.4, 0.34, OLIVE_DARK, n=8))
    g.add(barrel(-0.1, 1.0, 0.03, x=0.6, z=1.0))
    g.add(block(0.5, 0.7, -0.1, 0.3, 0.9, 1.05, OLIVE_DARK))
    g.add(block(-1.05, 1.05, -2.0, -1.4, 0.12, 0.55, OLIVE_DARK))
    g.add(frustum((-0.95, -1.75, 0.66), (0.95, -1.75, 0.66), 0.11, 0.11, OLIVE, n=6))
    return g


def t90_gun(length=5.1):
    """The 125 mm gun in its thermal sleeve (pivot at the trunnions)."""
    g = Geo()
    g.add(block(-0.26, 0.26, -0.3, 0.55, -0.24, 0.24, OLIVE_DARK))
    g.add(barrel(0.5, length, 0.1, paint=OLIVE))
    g.add(barrel(2.1, 2.8, 0.135, paint=OLIVE))
    for y in (1.3, 3.5, 4.3):
        if y < length - 0.2:
            g.add(barrel(y, y + 0.12, 0.12, paint=OLIVE_DARK))
    g.add(barrel(length - 0.15, length + 0.05, 0.085))
    return g


def t90():
    root, lod0, lod1 = levels(T90, 16000)
    intact = mesh_obj("aaa_117_lod0_s1v0", t90_hull(), lod0)
    turret = part("aaa_117_lod0_s1v0_part1", t90_turret(), intact, (0, 0.1, 1.45), TURRET_SLOT, 0)
    part("aaa_117_lod0_s1v0_part2", t90_gun(), turret, (0, 1.05, 0.38), GUN_SLOT, 1)
    # The wreck: the ammunition cooked off, the turret blown off and lying upside down beside the
    # hull with its gun snapped, the turret ring a black hole.
    w = t90_hull().recolour(BURNT)
    w.add(frustum((0, 0.1, 1.45), (0, 0.1, 1.48), 0.95, 0.95, HOLE, n=10))
    tur = t90_turret().add(moved(t90_gun(3.2).rotated_x(0.1), (0, 1.05, 0.38))).recolour(BURNT)
    w.add(on_ground(rotated_y(tur, 2.75).rotated_z(-2.2), 3.8, 0.2))
    mesh_obj("aaa_117_lod0_s1v1", w, lod0)
    far(lod1, "aaa_117", [(-1.87, 1.87, -3.45, 3.45, 0.1, 1.45), (-1.45, 1.45, -1.4, 2.0, 1.45, 2.2), (-0.1, 0.1, 2.0, 6.2, 1.73, 1.93)])


# ------------------------------------------------------------------------------- Leopard 2A6


def leopard2_hull():
    """Hull 7.7 x 3.7 m: seven road wheels and four return rollers a side behind the skirts
    (heavy armoured panels in front), the glacis, the long engine deck."""
    g = Geo()
    g.add(mklib.side_prism([(-3.86, 0.75), (-3.6, 0.52), (3.25, 0.52), (3.86, 1.02), (-3.86, 1.02)], -1.1, 1.1, NATO))
    g.add(mklib.side_prism([(-3.86, 1.0), (3.86, 1.0), (3.86, 1.22), (2.75, 1.75), (-3.72, 1.75), (-3.86, 1.55)], -1.62, 1.62, NATO))

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.5, 0.635, [2.75 - k * 0.88 for k in range(7)], 0.35, (3.3, 0.62, 0.3), (-3.35, 0.62, 0.32),
                           NATO_DARK, rollers=(2.2, 0.75, -0.7, -2.1)))
        s.add(block(*x_span(sx, 1.62, 1.88), -3.75, 3.6, 1.0, 1.04, NATO))
        s.add(block(*x_span(sx, 1.84, 1.88), -3.55, 1.8, 0.58, 1.0, NATO))
        for k in range(1, 5):
            y = -3.55 + k * 1.07
            s.add(block(*x_span(sx, 1.875, 1.9), y - 0.03, y + 0.03, 0.6, 1.0, NATO_DARK))
        s.add(block(*x_span(sx, 1.82, 1.95), 1.8, 3.6, 0.5, 1.0, NATO))
        s.add(block(*x_span(sx, 1.9, 1.96), 2.68, 2.72, 0.52, 0.98, NATO_DARK))
        # Exhaust grilles on the rear plate, headlight guards on the glacis corners.
        s.add(block(*x_span(sx, 0.85, 1.5), -3.9, -3.86, 1.05, 1.45, NATO_DARK))
        s.add(block(*x_span(sx, 1.25, 1.5), 3.25, 3.45, 1.4, 1.6, NATO_DARK))
        return s

    g.add(both_sides(side))
    g.add(block(-1.45, 1.45, -3.65, -2.0, 1.75, 1.8, NATO_DARK))
    g.add(block(-1.0, 1.0, -1.9, -1.2, 1.75, 1.79, NATO_DARK))
    g.add(block(-0.95, -0.4, 2.15, 2.6, 1.75, 1.82, NATO_DARK))
    g.add(block(-0.9, -0.45, 2.6, 2.63, 1.72, 1.8, GLASS))
    return g


def leopard2_turret():
    """Slab-sided turret with the arrowhead wedge armour in front and the long bustle (pivot at
    the ring's centre), the EMES sight and PERI periscope right, the loader's hatch left."""
    g = Geo()
    g.add(block(-1.62, 1.62, -1.45, 1.25, 0.0, 0.88, NATO, taper=0.08, taper_y=0.03))
    g.add(block(-1.5, 1.5, -3.0, -1.4, 0.1, 0.86, NATO, taper=0.06, taper_y=0.06))

    def side(sx):
        s = Geo()
        # The wedge: a pointed spaced-armour module running from the turret's front corner
        # forward and in to the mantlet, its top sloping down to the point.
        s.add(mklib.hexa([(sx * 0.4, 1.25, 0.1), (sx * 1.62, 1.25, 0.1), (sx * 0.8, 2.25, 0.1), (sx * 0.4, 2.45, 0.1),
                          (sx * 0.4, 1.25, 0.86), (sx * 1.56, 1.25, 0.84), (sx * 0.8, 2.25, 0.36), (sx * 0.4, 2.45, 0.34)], NATO))
        # Add-on side armour on the turret cheeks, and the smoke dischargers behind it.
        s.add(block(*x_span(sx, 1.58, 1.7), -0.3, 1.25, 0.12, 0.82, NATO))
        for k in range(4):
            s.add(frustum((sx * 1.55, -0.55 - k * 0.14, 0.62), (sx * 1.72, -0.45 - k * 0.14, 0.82), 0.055, 0.055, NATO_DARK, n=6))
        return s

    g.add(both_sides(side))
    # EMES 15 sight box with its window, the PERI R17 on its stalk, the hatches.
    g.add(block(0.6, 1.2, 0.5, 1.15, 0.86, 1.2, NATO_DARK))
    g.add(block(0.7, 1.1, 1.15, 1.18, 0.93, 1.12, GLASS))
    g.add(frustum((0.55, 0.0, 0.86), (0.55, 0.0, 1.3), 0.12, 0.12, NATO_DARK, n=6))
    g.add(block(0.4, 0.7, -0.15, 0.25, 1.3, 1.5, NATO_DARK))
    g.add(block(0.45, 0.65, 0.25, 0.28, 1.35, 1.45, GLASS))
    g.add(frustum((0.75, -0.75, 0.84), (0.75, -0.75, 0.94), 0.36, 0.33, NATO_DARK, n=8))
    g.add(frustum((-0.7, -0.65, 0.84), (-0.7, -0.65, 0.92), 0.35, 0.33, NATO_DARK, n=8))
    g.add(barrel(-0.4, 0.5, 0.03, x=-0.7, z=1.05))
    # Stowage basket on the bustle.
    g.add(block(-1.4, 1.4, -3.35, -3.0, 0.25, 0.78, NATO_DARK))
    return g


def leopard2_gun(length=5.5):
    """The 120 mm L55 with its slab mantlet, bore evacuator and muzzle reference (pivot at the trunnions)."""
    g = Geo()
    g.add(block(-0.38, 0.38, -0.25, 0.85, -0.32, 0.36, NATO_DARK))
    g.add(barrel(0.85, length, 0.085, paint=NATO))
    g.add(barrel(2.5, 3.1, 0.125, paint=NATO))
    for y in (1.8, 4.0):
        if y < length - 0.2:
            g.add(barrel(y, y + 0.1, 0.1, paint=NATO_DARK))
    g.add(barrel(length - 0.15, length + 0.02, 0.08))
    if length > 5:
        g.add(block(-0.04, 0.04, length - 0.35, length - 0.15, 0.08, 0.16, NATO_DARK))
    return g


def leopard2():
    root, lod0, lod1 = levels(LEOPARD2, 16000)
    intact = mesh_obj("aaa_118_lod0_s1v0", leopard2_hull(), lod0)
    turret = part("aaa_118_lod0_s1v0_part1", leopard2_turret(), intact, (0, 0.5, 1.75), TURRET_SLOT, 0)
    part("aaa_118_lod0_s1v0_part2", leopard2_gun(), turret, (0, 1.1, 0.45), GUN_SLOT, 1)
    # The wreck: burnt out, the turret knocked round on its ring and the gun drooping.
    w = leopard2_hull().recolour(BURNT)
    tur = leopard2_turret().add(moved(leopard2_gun().rotated_x(-0.22), (0, 1.1, 0.45))).recolour(BURNT)
    w.add(moved(rotated_y(tur, 0.06).rotated_z(0.7), (0.15, 0.4, 1.72)))
    mesh_obj("aaa_118_lod0_s1v1", w, lod0)
    far(lod1, "aaa_118", [(-1.88, 1.88, -3.86, 3.86, 0.1, 1.75), (-1.62, 1.62, -2.5, 2.9, 1.75, 2.63), (-0.1, 0.1, 2.9, 7.1, 2.1, 2.3)], NATO)


# --------------------------------------------------------------------------------- M2A2 Bradley


def bradley_glacis(y):
    return 1.25 + (3.28 - y) * 0.73 / 1.13


def bradley_hull():
    """Hull 6.5 x 3.6 m: six road wheels a side, the tall slab sides with their bolted-on
    armour, the sloped upper glacis with the trim vane, the rear ramp."""
    g = Geo()
    g.add(mklib.side_prism([(-3.28, 0.6), (-3.1, 0.45), (2.8, 0.45), (3.28, 1.0), (-3.28, 1.0)], -1.1, 1.1, NATO))
    g.add(mklib.side_prism([(-3.28, 0.97), (3.28, 0.97), (3.28, 1.25), (2.15, 1.98), (-3.28, 1.98)], -1.6, 1.6, NATO))

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.4, 0.53, [2.35 - k * 0.95 for k in range(6)], 0.3, (2.95, 0.62, 0.26), (-2.95, 0.58, 0.27),
                           NATO_DARK, rollers=(1.6, 0.1, -1.4)))
        # The spaced side armour: a tall slab from the roof edge down over the top of the track,
        # its bolt strips, and the rubber skirt along the bottom.
        s.add(block(*x_span(sx, 1.6, 1.68), -3.2, 2.7, 0.75, 1.9, NATO))
        for k in range(6):
            y = -3.0 + k * 1.1
            s.add(block(*x_span(sx, 1.68, 1.7), y - 0.04, y + 0.04, 0.8, 1.85, NATO_DARK))
        s.add(block(*x_span(sx, 1.62, 1.66), -3.2, 2.7, 0.6, 0.75, RUBBER))
        # Headlight guards on the nose.
        s.add(block(*x_span(sx, 1.2, 1.45), 3.28, 3.4, 1.0, 1.3, NATO_DARK))
        return s

    g.add(both_sides(side))
    # Trim vane folded on the glacis, the engine exhaust grille on the roof (engine front right).
    g.add(plate(-1.45, 0.9, (3.15, bradley_glacis(3.15)), (2.4, bradley_glacis(2.4)), 0.05, NATO_DARK))
    g.add(block(0.55, 1.4, 1.2, 2.1, 1.98, 2.03, NATO_DARK))
    # Driver's hatch with its periscopes (front left).
    g.add(frustum((-0.85, 1.75, 1.98), (-0.85, 1.75, 2.1), 0.3, 0.28, NATO_DARK, n=8))
    g.add(block(-1.15, -0.55, 2.0, 2.08, 1.98, 2.08, GLASS))
    # The troop compartment's cargo hatch, and the ramp with its door on the rear.
    g.add(block(-0.95, 0.95, -3.0, -1.7, 1.98, 2.04, NATO_DARK))
    g.add(block(-0.9, 0.9, -3.34, -3.28, 0.5, 1.85, NATO_DARK))
    g.add(block(-0.75, -0.1, -3.37, -3.34, 0.65, 1.7, NATO))
    return g


def bradley_turret():
    """The small angular two-man turret (pivot at the ring's centre), the TOW launcher box on its
    left, the ISU sight on the roof, smoke dischargers on the front corners."""
    g = Geo()
    g.add(mklib.hexa([(-1.0, -1.05, 0.0), (1.0, -1.05, 0.0), (1.0, 0.95, 0.0), (-1.0, 0.95, 0.0),
                      (-0.82, -0.95, 0.7), (0.82, -0.95, 0.7), (0.82, 0.5, 0.7), (-0.82, 0.5, 0.7)], NATO))
    g.add(block(-0.85, 0.85, -1.45, -1.0, 0.12, 0.62, NATO_DARK))
    # TOW launcher, stowed level along the left side on its arm, the two tube mouths in front.
    g.add(block(-1.62, -1.06, -0.75, 0.75, 0.2, 0.68, NATO))
    g.add(block(-1.12, -0.9, -0.3, 0.3, 0.3, 0.5, NATO_DARK))
    for x0 in (-1.56, -1.32):
        g.add(block(x0, x0 + 0.2, 0.75, 0.77, 0.3, 0.58, RUBBER))
    # ISU sight box, the commander's hatch (right), periscopes.
    g.add(block(-0.62, -0.18, 0.1, 0.6, 0.7, 1.0, NATO_DARK))
    g.add(block(-0.55, -0.25, 0.6, 0.62, 0.76, 0.94, GLASS))
    g.add(frustum((0.4, -0.45, 0.7), (0.4, -0.45, 0.82), 0.33, 0.3, NATO_DARK, n=8))
    g.add(frustum((-0.35, -0.55, 0.7), (-0.35, -0.55, 0.77), 0.28, 0.27, NATO_DARK, n=8))
    for k in range(4):
        g.add(frustum((0.85, 0.5 - k * 0.12, 0.35), (1.0, 0.62 - k * 0.12, 0.5), 0.05, 0.05, NATO_DARK, n=6))
    return g


def bradley_gun():
    """The 25 mm Bushmaster with its shroud and muzzle brake, the coaxial MG (pivot at the trunnions)."""
    g = Geo()
    g.add(block(-0.22, 0.22, -0.2, 0.42, -0.2, 0.22, NATO_DARK))
    g.add(barrel(0.4, 0.95, 0.07, paint=NATO_DARK))
    g.add(barrel(0.9, 2.65, 0.038))
    g.add(barrel(2.5, 2.72, 0.06))
    g.add(barrel(0.4, 0.75, 0.025, x=0.3, z=-0.05))
    return g


def bradley():
    root, lod0, lod1 = levels(BRADLEY, 16000)
    intact = mesh_obj("aaa_119_lod0_s1v0", bradley_hull(), lod0)
    turret = part("aaa_119_lod0_s1v0_part1", bradley_turret(), intact, (0.25, 0.35, 1.98), TURRET_SLOT, 0)
    part("aaa_119_lod0_s1v0_part2", bradley_gun(), turret, (0.1, 0.62, 0.38), GUN_SLOT, 1)
    # The wreck: burnt, the turret knocked askew, the gun drooping, the ramp down onto the ground.
    w = bradley_hull().recolour(BURNT)
    tur = bradley_turret().add(moved(bradley_gun().rotated_x(-0.2), (0.1, 0.62, 0.38))).recolour(BURNT)
    w.add(moved(rotated_y(tur, -0.08).rotated_z(-0.55), (0.3, 0.3, 1.97)))
    w.add(block(-0.85, 0.85, -3.36, -3.34, 0.55, 1.8, HOLE))
    w.add(plate(-0.9, 0.9, (-3.32, 0.5), (-4.95, 0.0), 0.08, BURNT))
    mesh_obj("aaa_119_lod0_s1v1", w, lod0)
    far(lod1, "aaa_119", [(-1.7, 1.7, -3.3, 3.3, 0.1, 1.98), (-1.37, 1.25, -1.1, 1.3, 1.98, 2.7)], NATO)


# ---------------------------------------------------------------------------------------- BMP-2

BMP_NOSE = (3.36, 0.88)
BMP_ROOF = (0.9, 1.72)


def bmp_glacis(y):
    (y1, z1), (y0, z0) = BMP_NOSE, BMP_ROOF
    return z0 + (y - y0) * (z1 - z0) / (y1 - y0)


def bmp_section(y, b, f, r, bw, sw, rw):
    """Hull cross-section at y: the lower hull (half width bw from b up to the fenders at f),
    the fenders out to sw and the upper hull's sides leaning in to the roof (half width rw at r)."""
    half = [(bw, b), (bw, f), (sw, f), (rw, r)]
    pts = [(-bw, b)] + half + [(-x, z) for x, z in reversed(half[1:])]
    return [(x, y, z) for x, z in pts]


def bmp2_hull():
    """Hull 6.7 x 3.15 m: the low pointed nose with its very flat ribbed glacis, the engine
    louvres front right, six road wheels and three return rollers a side (no skirts), the leaning
    upper sides, the troop hatches and the two rear doors."""
    g = mklib.tube([
        bmp_section(-3.36, 0.62, 0.95, 1.55, 1.05, 1.57, 1.18),
        bmp_section(-3.2, 0.45, 0.95, 1.66, 1.05, 1.57, 1.18),
        bmp_section(BMP_ROOF[0], 0.42, 0.95, BMP_ROOF[1], 1.05, 1.57, 1.2),
        bmp_section(2.6, 0.42, 0.95, bmp_glacis(2.6), 1.05, 1.57, 1.36),
        bmp_section(BMP_NOSE[0], 0.8, 0.85, BMP_NOSE[1], 1.05, 1.57, 1.45),
    ], OLIVE)

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.34, 0.3, [2.25 - k * 0.93 for k in range(6)], 0.35, (2.95, 0.62, 0.25), (-3.0, 0.58, 0.26),
                           OLIVE_DARK, rollers=(1.5, 0.0, -1.5)))
        # Rear doors (the fuel tanks), bulging out of the rear plate.
        s.add(block(*x_span(sx, 0.08, 0.75), -3.48, -3.36, 0.68, 1.45, OLIVE, taper_y=0.06))
        s.add(block(*x_span(sx, 0.38, 0.48), -3.5, -3.48, 1.15, 1.27, GLASS))
        # Troop hatches on the rear roof, two a side.
        for y0 in (-1.75, -2.85):
            s.add(block(*x_span(sx, 0.12, 0.78), y0, y0 + 0.85, 1.6, 1.7, OLIVE_DARK))
        return s

    g.add(both_sides(side))
    # Ribs across the glacis, the engine louvres right, the driver's hatch left.
    for y in (1.95, 2.3, 2.65, 3.0):
        g.add(plate(-1.3, 1.3, (y - 0.05, bmp_glacis(y - 0.05)), (y + 0.05, bmp_glacis(y + 0.05)), 0.06, OLIVE_DARK))
    g.add(plate(0.25, 1.15, (1.05, bmp_glacis(1.05)), (1.75, bmp_glacis(1.75)), 0.03, OLIVE_DARK))
    g.add(frustum((-0.7, 1.3, bmp_glacis(1.3) - 0.05), (-0.7, 1.3, bmp_glacis(1.3) + 0.08), 0.28, 0.26, OLIVE_DARK, n=8))
    g.add(block(-0.95, -0.45, 1.52, 1.56, bmp_glacis(1.55) - 0.02, bmp_glacis(1.55) + 0.08, GLASS))
    g.add(frustum((-0.7, 0.55, 1.68), (-0.7, 0.55, 1.78), 0.26, 0.25, OLIVE_DARK, n=8))
    return g


def bmp2_turret():
    """The small conical two-man turret (pivot at the ring's centre), the Konkurs launcher on its
    roof, the hatches and the gunner's sight."""
    plan = [(math.sin(2 * math.pi * k / 10), math.cos(2 * math.pi * k / 10)) for k in range(10)]
    g = plan_tube(plan, [(0.0, 1.0, 1.0, 0.0), (0.22, 1.0, 1.0, 0.0), (0.52, 0.74, 0.74, -0.05)], OLIVE)
    g.add(block(-0.3, 0.3, 0.75, 1.02, 0.1, 0.45, OLIVE))
    g.add(block(-0.72, -0.38, 0.15, 0.55, 0.45, 0.72, OLIVE_DARK))
    g.add(block(-0.68, -0.42, 0.55, 0.57, 0.5, 0.66, GLASS))
    for sx in (-1, 1):
        g.add(frustum((sx * 0.38, -0.3, 0.5), (sx * 0.38, -0.3, 0.58), 0.27, 0.25, OLIVE_DARK, n=8))
        for k in range(3):
            g.add(frustum((sx * 0.85, -0.3 - k * 0.15, 0.25), (sx * 1.0, -0.2 - k * 0.15, 0.42), 0.05, 0.05, OLIVE_DARK, n=6))
    # The Konkurs (AT-5) launch tube on its bracket.
    g.add(block(0.0, 0.18, -0.15, 0.15, 0.5, 0.78, OLIVE_DARK))
    g.add(frustum((0.09, -0.65, 0.87), (0.09, 0.6, 0.87), 0.09, 0.09, OLIVE_DARK, n=8))
    return g


def bmp2_gun(length=3.1):
    """The long thin 30 mm 2A42 with its recoil jacket and flash hider, the coaxial PKT (pivot at
    the trunnions)."""
    g = Geo()
    g.add(block(-0.24, 0.24, -0.2, 0.25, -0.18, 0.18, OLIVE_DARK))
    g.add(barrel(0.25, 0.9, 0.065, paint=OLIVE_DARK))
    g.add(barrel(0.9, length - 0.2, 0.033))
    g.add(barrel(length - 0.3, length, 0.05))
    g.add(barrel(0.25, 0.6, 0.022, x=0.17, z=-0.04))
    return g


def bmp2():
    root, lod0, lod1 = levels(BMP2, 16000)
    intact = mesh_obj("aaa_120_lod0_s1v0", bmp2_hull(), lod0)
    turret = part("aaa_120_lod0_s1v0_part1", bmp2_turret(), intact, (0, 0.1, 1.71), TURRET_SLOT, 0)
    part("aaa_120_lod0_s1v0_part2", bmp2_gun(), turret, (0, 0.85, 0.28), GUN_SLOT, 1)
    # The wreck: gutted, the turret blown off and lying on its side by the left track.
    w = bmp2_hull().recolour(BURNT)
    w.add(frustum((0, 0.1, 1.71), (0, 0.1, 1.74), 0.8, 0.8, HOLE, n=10))
    tur = bmp2_turret().add(moved(bmp2_gun().rotated_x(-0.3), (0, 0.85, 0.28))).recolour(BURNT)
    w.add(on_ground(rotated_y(tur, -1.9).rotated_z(0.5), -2.9, -0.6))
    mesh_obj("aaa_120_lod0_s1v1", w, lod0)
    far(lod1, "aaa_120", [(-1.57, 1.57, -3.36, 3.36, 0.1, 1.7), (-1.0, 1.0, -0.9, 1.1, 1.7, 2.3)])


# ------------------------------------------------------------------------------- NASAMS launcher


def nasams_truck(paint=OLIVE, wheels=RUBBER):
    """A 6x6 tactical truck (FMTV-ish), its cab to the rear (-y): the canisters fire over the
    flatbed's tail (+y), as on the Patriot's launcher. Bed at 1.3 m."""
    g = Geo()
    g.add(block(-1.2, 1.2, -3.6, 3.4, 0.85, 1.3, OLIVE_DARK if paint is OLIVE else paint))
    g.add(block(-1.25, 1.25, -1.3, 3.4, 1.05, 1.3, paint))
    # The cab, its windscreen to the rear, and the engine hood behind it.
    g.add(block(-1.2, 1.2, -3.0, -1.5, 1.3, 2.75, paint, taper=0.08, taper_y=0.1))
    g.add(block(-1.0, 1.0, -3.02, -2.95, 2.0, 2.6, GLASS))
    g.add(block(-1.1, 1.1, -3.9, -3.0, 0.9, 1.75, paint))
    for sx in (-1, 1):
        g.add(block(sx * 1.2 - 0.02 * sx, sx * 1.21, -2.6, -1.8, 2.0, 2.55, GLASS))
        for y in (-3.0, 0.9, 2.3):
            g.add(wheel((sx * 1.0, y, 0.55), 0.55, 0.45, wheels, n=8))
        # Outriggers lowered at the bed's rear corners.
        g.add(block(sx * 1.3 - 0.1, sx * 1.3 + 0.1, 3.0, 3.2, 0.0, 1.1, STEEL))
        g.add(block(sx * 1.3 - 0.25, sx * 1.3 + 0.25, 2.85, 3.35, 0.0, 0.06, STEEL))
    # A generator box behind the cab.
    g.add(block(-1.0, 1.0, -1.3, -0.5, 1.3, 2.1, OLIVE_DARK if paint is OLIVE else paint))
    return g


def nasams_turntable(paint=OLIVE):
    """The launcher's traverse ring and elevation cradle on the bed."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.25), 0.85, 0.8, paint, n=8))
    for sx in (-1, 1):
        g.add(block(sx * 0.95 - 0.08, sx * 0.95 + 0.08, -0.4, 0.3, 0.15, 0.7, OLIVE_DARK))
    return g


def nasams_canisters(paint=OLIVE):
    """Six AIM-120 canisters, two rows of three, pivot at the rear lower edge, pointing +y."""
    g = Geo()
    g.add(block(-0.95, 0.95, 0.0, 4.2, 0.0, 1.25, paint))
    for x in (-0.6, 0.0, 0.6):
        for z in (0.33, 0.92):
            g.face([(x - 0.25, 4.21, z - 0.25), (x + 0.25, 4.21, z - 0.25), (x + 0.25, 4.21, z + 0.25), (x - 0.25, 4.21, z + 0.25)], OLIVE_DARK, (0, 1, 0))
    for y in (0.6, 2.1, 3.6):
        g.add(block(-1.0, 1.0, y, y + 0.15, -0.04, 1.29, OLIVE_DARK))
    return g


def nasams_launcher():
    root, lod0, lod1 = levels(NASAMS_LN, 16000)
    intact = mesh_obj("aaa_121_lod0_s1v0", nasams_truck(), lod0)
    table = part("aaa_121_lod0_s1v0_part1", nasams_turntable(), intact, (0, 1.2, 1.3), TURRET_SLOT, 0)
    part("aaa_121_lod0_s1v0_part2", nasams_canisters(), table, (0, -1.0, 0.55), GUN_SLOT, 1)
    w = nasams_truck(BURNT, BURNT)
    w.add(nasams_canisters(BURNT).rotated_x(0.1).rotated_z(0.35).transformed(lambda p: p + mklib.v3((0.3, 0.0, 1.35))))
    mesh_obj("aaa_121_lod0_s1v1", w, lod0)
    far(lod1, "aaa_121", [(-1.25, 1.25, -3.9, 3.4, 0.4, 1.3), (-1.2, 1.2, -3.0, -1.5, 1.3, 2.7), (-0.95, 0.95, 0.2, 4.4, 1.6, 2.9)])


# ------------------------------------------------------------------------- NASAMS Sentinel radar


def sentinel_trailer(paint=OLIVE, wheels=RUBBER):
    """The AN/MPQ-64's two-wheel trailer with its drawbar forward (+y) and the pedestal."""
    g = Geo()
    g.add(block(-1.0, 1.0, -1.8, 1.6, 0.6, 1.4, paint))
    g.add(block(-0.08, 0.08, 1.6, 3.2, 0.5, 0.65, STEEL))
    for sx in (-1, 1):
        g.add(wheel((sx * 1.1, -0.3, 0.5), 0.5, 0.35, wheels, n=8))
        for y in (-1.6, 1.4):
            g.add(block(sx * 1.05 - 0.08, sx * 1.05 + 0.08, y - 0.08, y + 0.08, 0.0, 0.7, STEEL))
    g.add(block(-0.12, 0.12, 3.0, 3.2, 0.0, 0.55, STEEL))
    g.add(frustum((0, 0, 1.4), (0, 0, 1.9), 0.45, 0.35, OLIVE_DARK, n=8))
    return g


def sentinel_antenna(paint=OLIVE):
    """The rotating planar array, 2.4 x 1.5 m, tilted back, with the IFF bar along its top."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.3), 0.3, 0.3, STEEL, n=6))
    face = block(-1.2, 1.2, -0.12, 0.12, 0.0, 1.5, paint)
    face.add(block(-1.1, 1.1, 0.12, 0.16, 0.1, 1.4, OLIVE_DARK))
    face.add(block(-1.2, 1.2, -0.08, 0.08, 1.5, 1.66, STEEL))
    g.add(face.rotated_x(-0.3).transformed(lambda p: p + mklib.v3((0, 0.1, 0.3))))
    # The electronics boxes behind it.
    g.add(block(-0.5, 0.5, -0.7, -0.1, 0.25, 0.85, OLIVE_DARK))
    return g


def nasams_radar():
    root, lod0, lod1 = levels(NASAMS_RADAR, 16000)
    intact = mesh_obj("aaa_122_lod0_s1v0", sentinel_trailer(), lod0)
    part("aaa_122_lod0_s1v0_part1", sentinel_antenna(), intact, (0, 0, 1.9), RADAR_SLOT, 0)
    w = sentinel_trailer(BURNT, BURNT)
    w.add(sentinel_antenna(BURNT).recolour(BURNT).rotated_x(0.9).rotated_z(0.4).transformed(lambda p: p + mklib.v3((0.6, -0.4, 0.4))))
    mesh_obj("aaa_122_lod0_s1v1", w, lod0)
    far(lod1, "aaa_122", [(-1.0, 1.0, -1.8, 1.6, 0.4, 1.4), (-1.2, 1.2, -0.4, 0.4, 1.9, 3.6)])


# ------------------------------------------------------------------------------------- shooter

JERSEY = Ramp(199, 202)
TROUSERS = Ramp(0xA1, 0xA4)
CRANIAL = Ramp(0xA9, 0xAD)
GOGGLES = 0xED
GLOVES = Ramp(0xC3, 0xC6)
BOOTS = Ramp(0xEC, 0xEF)


def limb(a, b, r, paint, r1=None):
    return frustum(a, b, r, r if r1 is None else r1, paint, n=5)


def head(neck, top):
    """Neck, head, the cranial helmet and goggles, from the neck's base up to the crown (the
    face towards +y)."""
    neck, top = mklib.v3(neck), mklib.v3(top)
    up = (top - neck).normalized()
    at = lambda d: neck + up * d  # noqa: E731
    g = Geo()
    g.add(limb(at(0.0), at(0.08), 0.06, SKIN))
    g.add(frustum(at(0.08), at(0.27), 0.1, 0.09, SKIN, n=6))
    g.add(frustum(at(0.19), at(0.31), 0.125, 0.09, CRANIAL, n=6))
    # Goggles pushed up on the helmet's front, ear defenders at the sides.
    eye = at(0.22)
    g.add(block(eye.x - 0.07, eye.x + 0.07, eye.y + 0.08, eye.y + 0.12, eye.z - 0.02, eye.z + 0.03, GOGGLES))
    for sx in (-1, 1):
        e = at(0.17)
        g.add(block(e.x + sx * 0.1 - 0.03, e.x + sx * 0.1 + 0.03, e.y - 0.04, e.y + 0.04, e.z - 0.05, e.z + 0.04, CRANIAL))
    return g


def hand(at, paint=GLOVES, s=0.05):
    at = mklib.v3(at)
    return block(at.x - s, at.x + s, at.y - s, at.y + s, at.z - s, at.z + s, paint)


def standing_legs():
    g = Geo()
    for sx in (-1, 1):
        x = sx * 0.12
        g.add(limb((x, 0, 0.1), (x, 0, 0.97), 0.08, TROUSERS, 0.09))
        g.add(block(x - 0.06, x + 0.06, -0.08, 0.16, 0.0, 0.11, BOOTS))
    return g


def standing_body():
    """Legs, torso and head, upright, facing +y (the arms are the poses')."""
    g = standing_legs()
    g.add(block(-0.21, 0.21, -0.12, 0.12, 0.95, 1.48, JERSEY, taper=0.03))
    g.add(head((0, 0, 1.48), (0, 0, 1.8)))
    return g


def shooter_idle():
    g = standing_body()
    for sx in (-1, 1):
        g.add(limb((sx * 0.25, 0, 1.43), (sx * 0.29, 0.03, 0.88), 0.055, JERSEY))
        g.add(hand((sx * 0.29, 0.03, 0.84)))
    return g


# The run-up signal: the right arm up, its hand (the elbow still) circling the two fingers
# held up over the head.
ELBOW = (0.36, 0.06, 1.68)


def shooter_runup():
    g = standing_body()
    g.add(limb((-0.25, 0, 1.43), (-0.29, 0.03, 0.88), 0.055, JERSEY))
    g.add(hand((-0.29, 0.03, 0.84)))
    g.add(limb((0.25, 0, 1.43), ELBOW, 0.055, JERSEY))
    return g


def runup_forearm():
    """The forearm from the elbow (the origin) straight up along +z, two fingers up; the rig
    (`runup_frames`) swings it."""
    g = Geo()
    g.add(limb((0, 0, 0), (0, 0, FOREARM), 0.05, JERSEY, 0.045))
    g.add(hand((0, 0, FOREARM + 0.04), s=0.045))
    for dx in (-0.02, 0.025):
        g.add(block(dx - 0.012, dx + 0.012, -0.012, 0.012, FOREARM + 0.07, FOREARM + 0.16, GLOVES))
    return g


# The hand's circle: frames baked (`_s23v1_s24vN`, slot 24 the frame), its radius over the
# elbow and the forearm's length (m).
HAND_FRAMES = 16
HAND_CIRCLE = 0.1
FOREARM = 0.26


def runup_frames(name, parent):
    """The run-up signal animated in Blender: an empty goes round a circle over the elbow
    (Follow Path, one turn in HAND_FRAMES frames) and the forearm, pivoting at the elbow, keeps
    pointing at it (Damped Track: a swing without twist, so the hand circles, fingers up and
    palm forward, while the elbow stays put). Each frame is baked into a mesh of its own beside
    the elbow (the engine has no skeletal or keyed animation), shown by slot 24's value; the rig
    is removed again."""
    scene = bpy.context.scene
    elbow = mklib.v3(ELBOW)
    top = elbow + mklib.v3((0, 0, math.sqrt(FOREARM ** 2 - HAND_CIRCLE ** 2)))
    curve = bpy.data.curves.new(name + "_rig_circle", "CURVE")
    curve.dimensions = "3D"
    curve.path_duration = HAND_FRAMES
    spline = curve.splines.new("NURBS")
    pts = 8
    spline.points.add(pts - 1)
    for k, p in enumerate(spline.points):
        a = 2 * math.pi * k / pts
        r = HAND_CIRCLE / math.cos(math.pi / pts)  # a closed NURBS runs inside its points
        p.co = (r * math.cos(a) * K, r * math.sin(a) * K, 0.0, 1.0)
    spline.use_cyclic_u = True
    spline.order_u = 4
    circle = bpy.data.objects.new(name + "_rig_circle", curve)
    scene.collection.objects.link(circle)
    circle.parent = parent
    circle.location = tuple(c * K for c in top)
    target = bpy.data.objects.new(name + "_rig_hand", None)
    scene.collection.objects.link(target)
    follow = target.constraints.new("FOLLOW_PATH")
    follow.target = circle
    follow.use_fixed_location = True
    follow.offset_factor = 0.0
    follow.keyframe_insert("offset_factor", frame=0)
    follow.offset_factor = 1.0
    follow.keyframe_insert("offset_factor", frame=HAND_FRAMES)
    anim = target.animation_data
    for fc in anim_utils.action_get_channelbag_for_slot(anim.action, anim.action_slot).fcurves:
        for kp in fc.keyframe_points:
            kp.interpolation = "LINEAR"  # an even pace
    forearm = mesh_obj(name + "_rig_forearm", runup_forearm(), parent, ELBOW)
    track = forearm.constraints.new("DAMPED_TRACK")
    track.target = target
    track.track_axis = "TRACK_Z"
    frames = []
    for f in range(HAND_FRAMES):
        scene.frame_set(f)
        bpy.context.view_layer.update()
        local = parent.matrix_world.inverted() @ forearm.matrix_world
        me = forearm.data.copy()
        me.transform(local)
        me.name = "%s_s24v%d" % (name, f)
        ob = bpy.data.objects.new(me.name, me)
        scene.collection.objects.link(ob)
        ob.parent = parent
        frames.append(ob)
    scene.frame_set(0)
    mesh = forearm.data
    for ob in (forearm, target, circle):
        bpy.data.objects.remove(ob, do_unlink=True)
    bpy.data.meshes.remove(mesh)
    bpy.data.curves.remove(curve)
    return frames


def shooter_lunge():
    """The launch signal: down in a deep lunge towards the bow (+x), the right arm pointing
    along the deck at it, the left hand behind the back."""
    g = Geo()
    hip_r, hip_l = (0.22, 0.0, 0.62), (0.02, 0.0, 0.62)
    knee_r, foot_r = (0.68, 0.06, 0.52), (0.78, 0.04, 0.06)
    knee_l, foot_l = (-0.32, -0.02, 0.32), (-0.72, -0.04, 0.06)
    for hip, knee, foot in ((hip_r, knee_r, foot_r), (hip_l, knee_l, foot_l)):
        g.add(limb(hip, knee, 0.09, TROUSERS, 0.085))
        g.add(limb(knee, foot, 0.08, TROUSERS))
    g.add(block(0.72, 0.9, -0.04, 0.2, 0.0, 0.11, BOOTS))
    g.add(block(-0.82, -0.64, -0.12, 0.08, 0.0, 0.1, BOOTS))
    pelvis, chest = (0.12, 0.0, 0.66), (0.5, 0.06, 1.1)
    g.add(frustum(pelvis, chest, 0.17, 0.2, JERSEY, n=6, r0b=0.12, r1b=0.13))
    neck = (0.55, 0.07, 1.2)
    g.add(head(neck, (0.72, 0.1, 1.48)))
    # Right arm out at the bow, the hand flat; left arm bent behind the back.
    sh_r, sh_l = (0.55, -0.14, 1.12), (0.45, 0.22, 1.08)
    g.add(limb(sh_r, (1.28, -0.1, 0.88), 0.055, JERSEY, 0.045))
    g.add(block(1.26, 1.42, -0.15, -0.05, 0.85, 0.9, GLOVES))
    g.add(limb(sh_l, (0.3, 0.2, 0.86), 0.055, JERSEY))
    g.add(limb((0.3, 0.2, 0.86), (0.12, -0.1, 0.82), 0.05, JERSEY))
    g.add(hand((0.1, -0.13, 0.82)))
    return g


def shooter():
    """The shooter stands at the origin facing +y (the aircraft): idle (`_s23v0`), giving the
    run-up signal (`_s23v1`, the hand circling: forearm frame N on slot 24, `_s24vN`), lunging for the launch towards +x
    (`_s23v2`) or -x (`_s23v3`)."""
    name = "aaa_%03d" % SHOOTER
    root, lod0, _ = levels(SHOOTER, 4000, far_level=False)
    lod0["radius"] = int(2 * K)
    mesh_obj(name + "_lod0_s23v0", shooter_idle(), lod0)
    runup = mesh_obj(name + "_lod0_s23v1", shooter_runup(), lod0)
    runup_frames(name + "_lod0_s23v1", runup)
    mesh_obj(name + "_lod0_s23v2", shooter_lunge(), lod0)
    mesh_obj(name + "_lod0_s23v3", shooter_lunge().mirrored(), lod0)


# A jet blast deflector (m; src/blast_deflectors.rs keeps the same): the panel's breadth (six
# water-cooled modules), its length from the hinge and its thickness; the hinge (the forward
# edge of the panel's back, so nothing of it sinks into the deck as it rises) over the deck;
# the rams' pivots: on the pit's floor (y, z from the hinge's foot) and on the panel's back (y
# along the panel from the hinge); the rams' cylinders and rods.
JBD_BREADTH, JBD_LENGTH, JBD_THICK = 10.8, 4.2, 0.2
JBD_HINGE_Z = 0.06
JBD_RAM_BASE = (-3.9, -0.5)
JBD_RAM_TOP = (-2.4, 0.0)
JBD_CYLINDER, JBD_ROD = 1.6, 2.2
JBD_MODULES, JBD_ROWS = 6, 4
JBD_PANEL = Ramp(229, 235)
JBD_SOOT = Ramp(233, 237)
JBD_PIT = Ramp(236, 239)
JBD_YELLOW = Ramp(199, 201)
JBD_ROD_PAINT = Ramp(224, 227)
DEFLECTOR_SLOTS = (21, 22, 23)


def deflector_pit():
    """The pit in the deck the panel lies in: its dark floor, a yellow border round it."""
    hw, ln, b = JBD_BREADTH / 2, JBD_LENGTH, 0.25
    g = Geo()
    g.add(block(-hw, hw, -ln, 0.0, 0.0, 0.05, JBD_PIT))
    for x0, x1, y0, y1 in ((-hw - b, hw + b, -ln - b, -ln), (-hw - b, hw + b, 0.0, b),
                           (-hw - b, -hw, -ln, 0.0), (hw, hw + b, -ln, 0.0)):
        g.add(block(x0, x1, y0, y1, 0.0, 0.06, JBD_YELLOW))
    return g


def deflector_panel():
    """The panel from its hinge (the origin, on its back) aft along -y, its face (the face the
    jet's blast meets once raised) up at z JBD_THICK: water-cooled tiles on a dark frame, the
    far row sooty; ribs and the rams' brackets on its back."""
    hw, ln, t = JBD_BREADTH / 2, JBD_LENGTH, JBD_THICK
    g = Geo()
    g.add(block(-hw, hw, -ln, 0.0, 0.0, t - 0.02, JBD_PIT))
    w, h, gap = JBD_BREADTH / JBD_MODULES, ln / JBD_ROWS, 0.05
    for i in range(JBD_MODULES):
        for j in range(JBD_ROWS):
            x0, y1 = -hw + i * w, -j * h
            paint = JBD_SOOT if j == JBD_ROWS - 1 else JBD_PANEL
            g.add(block(x0 + gap, x0 + w - gap, y1 - h + gap, y1 - gap, t - 0.04, t, paint))
    for i in range(JBD_MODULES + 1):
        x = -hw + i * w
        g.add(block(x - 0.06, x + 0.06, -ln + 0.1, -0.25, -0.12, 0.0, JBD_PIT))
    for x in deflector_ram_xs():
        y, z = JBD_RAM_TOP
        g.add(block(x - 0.18, x + 0.18, y - 0.15, y + 0.15, z - 0.15, z, STEEL))
    return g


def deflector_ram_xs():
    """The rams across the panel: one under each module."""
    w = JBD_BREADTH / JBD_MODULES
    return [-JBD_BREADTH / 2 + (i + 0.5) * w for i in range(JBD_MODULES)]


def deflector():
    """A jet blast deflector, lowered: the pit (`_s1v0`) and the panel hinged at its forward
    edge (`_part1`, the origin, the aircraft towards +y), raised about x by slot 21; the rams'
    cylinders pivoting on the pit's floor (`_part2`, slot 22) and their rods on the panel's back
    (`_part3`, a child of the panel, slot 23), both laid along the panel at rest (+y and -y);
    src/blast_deflectors.rs turns them."""
    name = "aaa_%03d" % DEFLECTOR
    root, lod0, _ = levels(DEFLECTOR, 16000, far_level=False)
    pit = mesh_obj(name + "_lod0_s1v0", deflector_pit(), lod0)
    panel_slot, cylinder_slot, rod_slot = DEFLECTOR_SLOTS
    panel = part(name + "_lod0_s1v0_part1", deflector_panel(), pit, (0.0, 0.0, JBD_HINGE_Z), panel_slot, 1)
    cylinders, rods = Geo(), Geo()
    for x in deflector_ram_xs():
        cylinders.add(frustum((x, 0.0, 0.0), (x, JBD_CYLINDER, 0.0), 0.13, 0.13, STEEL, n=8))
        rods.add(frustum((x, 0.0, 0.0), (x, -JBD_ROD, 0.0), 0.07, 0.07, JBD_ROD_PAINT, n=6))
    by, bz = JBD_RAM_BASE
    part(name + "_lod0_s1v0_part2", cylinders, pit, (0.0, by, bz), cylinder_slot, 1)
    ty, tz = JBD_RAM_TOP
    part(name + "_lod0_s1v0_part3", rods, panel, (0.0, ty, tz), rod_slot, 1)


# ------------------------------------------------------------------------------------- naval

HAZE = Ramp(0xE3, 0xE8)
HAZE_LIGHT = Ramp(0xE3, 0xE5)
HAZE_DARK = Ramp(0xE6, 0xEA)
HULL_BLACK = Ramp(0xEC, 0xEF)


def phalanx_base(paint=HAZE, under=HAZE_DARK):
    """The Mk 15 mount's pedestal and training base (pivot at its top) on its sponson: a deck
    jutting out from the ship's side (+y out, reaching y -13 inboard so it meets a hull that
    falls back under an overhanging flight deck; what is left over hides in the hull),
    rounded at its outer end, with a rail round it, on a gusset tapering out from the hull."""
    g = Geo()
    # The platform: a slab, half round out board.
    n = 14
    outline = [(-2.6, -13.0), (2.6, -13.0)]
    outline += [(2.6 * math.cos(math.pi * k / n), 2.6 * math.sin(math.pi * k / n)) for k in range(n + 1)]
    outline = outline[:2] + outline[3:-1] + [(-2.6, 0.0)]
    top = [(x, y, 0.0) for x, y in outline]
    bottom = [(x, y, -0.35) for x, y in outline]
    g.face2(top, paint)
    g.face2(bottom, under)
    for a, b in zip(outline, outline[1:] + outline[:1]):
        g.face2([(a[0], a[1], -0.35), (b[0], b[1], -0.35), (b[0], b[1], 0.0), (a[0], a[1], 0.0)], paint)
    # A low coaming round the outer edge.
    for k in range(n):
        a0, a1 = math.pi * k / n, math.pi * (k + 1) / n
        p0 = (2.55 * math.cos(a0), 2.55 * math.sin(a0))
        p1 = (2.55 * math.cos(a1), 2.55 * math.sin(a1))
        g.face2([(p0[0], p0[1], 0.0), (p1[0], p1[1], 0.0), (p1[0], p1[1], 0.5), (p0[0], p0[1], 0.5)], paint)
    # The gusset under it: deep against the hull, tapering to nothing under the gun.
    for x in (-1.6, 1.6):
        g.face2([(x, -13.0, -0.35), (x, 1.0, -0.35), (x, -13.0, -4.5)], under)
    g.face2([(-1.6, 1.0, -0.35), (1.6, 1.0, -0.35), (1.6, -13.0, -4.5), (-1.6, -13.0, -4.5)], under)
    g.add(phalanx_pedestal(paint))
    return g


def phalanx_pedestal(paint=HAZE):
    """The Mk 15 mount's pedestal and training base (from the deck at 0 to its top at 1.15)."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.9), 0.75, 0.7, paint, n=12))
    g.add(frustum((0, 0, 0.9), (0, 0, 1.15), 0.95, 0.95, paint, n=12))
    return g


def phalanx_turret(paint=HAZE):
    """The carriage on the training base: the two arms the gun's cradle swings between and the
    ammunition drum's housing behind (pivot at the base's top)."""
    g = Geo()
    g.add(block(-0.75, 0.75, -0.7, 0.5, 0.0, 0.5, paint))
    for sx in (-1, 1):
        g.add(block(sx * 0.62 - 0.12, sx * 0.62 + 0.12, -0.35, 0.45, 0.5, 1.55, paint))
    return g


def phalanx_gun(paint=HAZE, light=HAZE_LIGHT):
    """The elevating part about its trunnions: the white radome on its stalk (the "R2-D2"
    dome), the drum under it, the six M61 barrels in their shroud with the muzzle clamp."""
    g = Geo()
    # Drum and gun body.
    g.add(frustum((0, -1.3, -0.15), (0, 0.4, -0.15), 0.42, 0.42, paint, n=10))
    # Barrels (a shroud with the clamp at the muzzle).
    g.add(frustum((0, 0.4, -0.15), (0, 2.1, -0.15), 0.14, 0.12, STEEL, n=6))
    g.add(frustum((0, 2.0, -0.15), (0, 2.12, -0.15), 0.17, 0.17, STEEL, n=6))
    # The radome: a cylinder with a domed top, on a stalk above the gun.
    g.add(block(-0.12, 0.12, -0.5, 0.0, 0.25, 0.75, paint))
    g.add(frustum((0, -0.3, 0.75), (0, -0.3, 2.0), 0.62, 0.62, light, n=12))
    g.add(frustum((0, -0.3, 2.0), (0, -0.3, 2.35), 0.62, 0.42, light, n=12))
    g.add(frustum((0, -0.3, 2.35), (0, -0.3, 2.5), 0.42, 0.05, light, n=12))
    return g


def phalanx(index=PHALANX, base_geo=phalanx_base):
    """The Phalanx on its own sponson (an escort's), or (`phalanx_deck`) on its pedestal alone."""
    root, lod0, _ = levels(index, 32769, far_level=False)
    name = "aaa_%03d_lod0" % index
    base = mesh_obj(name + "_s1v0", base_geo(), lod0)
    turret = part(name + "_s1v0_part1", phalanx_turret(), base, (0, 0, 1.15), TURRET_SLOT, 0)
    part(name + "_s1v0_part2", phalanx_gun(), turret, (0, 0.0, 1.15), GUN_SLOT, 1)
    mesh_obj(name + "_s1v1", base_geo(BURNT), lod0)


def phalanx_deck():
    """The Phalanx on a carrier's sponson (the ship draws the sponson)."""
    phalanx(PHALANX_DECK, phalanx_pedestal)


def usv_hull(paint=HULL_BLACK, deck=OLIVE_DARK):
    """A Sea Baby style attack boat (about 6 m by 2 m): a low hard-chined hull riding at the
    waterline, its sharp bow, the flat deck with the sensor and antenna mast aft of the bow."""
    g = Geo()
    # Plan half widths and heights along the hull (y from the stern 0 to the bow).
    stations = [(-3.0, 0.0, 0.9, 0.35), (-1.5, 0.0, 1.0, 0.4), (0.8, 0.0, 0.95, 0.4),
                (2.2, 0.05, 0.55, 0.32), (3.1, 0.15, 0.05, 0.2)]
    g.add(mklib.loft([(y, z, hw, hh) for y, z, hw, hh in stations], paint, n=8, power=6.0))
    # Deck hatch and the mast with its camera ball and antenna.
    g.add(block(-0.45, 0.45, -1.8, 0.4, 0.38, 0.48, deck))
    g.add(block(-0.08, 0.08, 0.8, 0.95, 0.35, 1.25, deck))
    g.add(frustum((0, 0.88, 1.25), (0, 0.88, 1.4), 0.12, 0.12, GLASS, n=6))
    g.add(frustum((0.25, -2.2, 0.4), (0.25, -2.2, 1.6), 0.02, 0.01, STEEL, n=4))
    return g


def usv():
    root, lod0, _ = levels(USV, 32769, far_level=False)
    mesh_obj("aaa_126_lod0_s1v0", usv_hull(), lod0)
    # Sunk: only some burnt wreckage awash.
    w = Geo()
    w.add(block(-0.6, 0.5, -1.5, 0.8, -0.2, 0.1, BURNT))
    w.add(block(-0.3, 0.4, 1.0, 1.6, -0.2, 0.05, BURNT).rotated_z(0.4))
    mesh_obj("aaa_126_lod0_s1v1", w, lod0)


def submarine():
    """A diesel attack submarine (Kilo class, 73 m by 10 m) on the surface: the round hull
    awash with its casing deck a metre or two out of the water, the fin amidships forward with
    its masts, the X-free cruciform tail's upper rudder (model origin at the waterline)."""
    root, lod0, _ = levels(SUBMARINE, 32769, far_level=False)
    lod0["radius"] = int(40 * K)
    g = Geo()
    hull = [(-36.5, -2.0, 0.6, 0.6), (-33.0, -2.2, 2.6, 2.6), (-24.0, -2.4, 4.6, 4.6),
            (20.0, -2.4, 4.9, 4.9), (31.0, -2.4, 4.4, 4.2), (35.5, -2.6, 2.4, 2.2),
            (36.6, -2.8, 0.5, 0.5)]
    g.add(mklib.loft(hull, HULL_BLACK, n=14))
    # The casing deck along the top.
    g.add(block(-1.2, 1.2, -28.0, 30.0, 2.3, 2.6, HULL_BLACK))
    # The fin, its rounded front, the masts above it.
    g.add(mklib.loft([(0.0, 2.6, 0.2, 0.1), (1.0, 2.6, 1.0, 0.1), (3.0, 2.6, 1.4, 0.1),
                      (10.0, 2.6, 1.2, 0.1)], HULL_BLACK, n=8))
    g.add(block(-1.3, 1.3, 0.0, 9.5, 2.6, 9.0, HULL_BLACK, taper=0.15, taper_y=0.4))
    for x, y, h in ((0.0, 6.0, 11.5), (0.3, 4.0, 10.8), (-0.3, 7.2, 10.5)):
        g.add(frustum((x, y, 9.0), (x, y, h), 0.15, 0.12, STEEL, n=6))
    # The upper rudder and the stern planes.
    g.add(block(-0.15, 0.15, -36.0, -31.0, 0.0, 4.5, HULL_BLACK, taper_y=1.5))
    g.add(block(-5.0, 5.0, -35.5, -32.5, -2.6, -2.3, HULL_BLACK))
    mesh_obj("aaa_127_lod0", g, lod0)


def paratrooper():
    """A paratrooper standing (his feet at the origin), his reserve chute on his chest and his
    pack on his back, his rifle slung."""
    root, lod0, _ = levels(PARATROOPER, 32769, far_level=False)
    lod0["radius"] = int(2 * K)
    g = soldier(False)
    g.add(block(-0.16, 0.16, 0.13, 0.25, 1.15, 1.4, OLIVE_DARK))
    g.add(block(-0.2, 0.2, -0.33, -0.13, 1.05, 1.5, OLIVE_DARK))
    g.add(barrel(-0.4, 0.5, 0.025, x=0.24, z=1.2, paint=STEEL).rotated_x(0.0))
    mesh_obj("aaa_128_lod0", g, lod0)


# -------------------------------------------------------------------------------------- common


# ----------------------------------------------------------------------- Missile launchers
# Each lies with its missile(s) along the vehicle, nose forward (+y, towards the cab); the
# erector (part 2, slot 22) pivots at the missile's tail and raises it upright for launch
# (the simulation raises it when the launcher is told to fire). The missiles on it are the
# flight models' (stores.py), each its own child drawn while fewer than its turn have left
# (slot 25: missiles fired, in this order); their centres match `erector()` in
# crates/stealth-sim/src/strike_missiles.rs, where each lifts off.
FIRED_SLOT = 25


def erector_missiles(name, parent, store, centres):
    """The missiles riding the erector `parent` (part `name`): `store`'s body (and its groups
    shown before the launch) at each of `centres` (m from the pivot, erector down)."""
    geo = Geo().add(store.body)
    for slot, value, g in store.groups:
        if value == 0:
            geo.add(g)
    for k, c in enumerate(centres):
        g = geo.transformed(lambda p, c=c: p + mklib.v3(c))
        for v in range(k + 1):
            mesh_obj("%s_m%d%s_s%dv%d" % (name, k, "abcdef"[v], FIRED_SLOT, v), g, parent)


ISKANDER_MISSILES = [(-0.55, 3.8, 0.48), (0.55, 3.8, 0.48)]
FP7_MISSILES = [(-0.62, 4.4, 0.46), (0.62, 4.4, 0.46)]
FLAMINGO_MISSILES = [(0.0, 6.25, 1.0)]


def ballistic_missile(length, r, paint, nose=0.3, fins=True):
    """A ballistic missile along +y from its tail (y 0): the body, the ogive nose, the tail fins."""
    g = Geo()
    body = length * (1.0 - nose)
    g.add(frustum((0, 0, 0), (0, body, 0), r, r, paint, n=10))
    g.add(frustum((0, body, 0), (0, body + length * nose * 0.6, 0), r, r * 0.55, paint, n=10, caps=False))
    g.add(frustum((0, body + length * nose * 0.6, 0), (0, length, 0), r * 0.55, 0.02, paint, n=10, caps=False))
    if fins:
        for a in (45, 135, 225, 315):
            d = mklib.v3((math.cos(math.radians(a)), 0, math.sin(math.radians(a))))
            side = mklib.v3((-d.z, 0, d.x)) * 0.02
            root0, root1 = d * r, d * r + mklib.v3((0, length * 0.12, 0))
            tip0, tip1 = d * (r + 0.35), d * (r + 0.35) + mklib.v3((0, length * 0.05, 0))
            g.add(mklib.hexa([root0 - side, root1 - side, tip1 - side, tip0 - side,
                              root0 + side, root1 + side, tip1 + side, tip0 + side], OLIVE_DARK))
    return g


def heavy_chassis(length, axles, paint=OLIVE, wheels=RUBBER, cab=True):
    """A long multi-axle wheeled chassis, cab forward (+y): its deck at 1.5 m."""
    g = Geo()
    y0, y1 = -length / 2, length / 2
    g.add(block(-1.4, 1.4, y0, y1 - 2.4, 1.0, 1.5, paint))
    g.add(block(-1.3, 1.3, y0, y1, 0.8, 1.05, OLIVE_DARK if paint is OLIVE else paint))
    if cab:
        # The two-piece cab split by the engine, its windscreens to the front.
        for sx in (-1, 1):
            g.add(block(sx * 0.4, sx * 1.45, y1 - 2.4, y1, 1.0, 2.9, paint, taper=0.06, taper_y=0.15))
            g.add(block(sx * 0.5, sx * 1.35, y1 + 0.01, y1 + 0.03, 2.0, 2.7, GLASS))
        g.add(block(-0.4, 0.4, y1 - 2.4, y1 - 0.2, 1.0, 2.3, OLIVE_DARK if paint is OLIVE else paint))
    for sx in (-1, 1):
        for y in axles:
            g.add(wheel((sx * 1.2, y, 0.68), 0.68, 0.5, wheels, n=8))
        # Jacks lowered at the rear for launch.
        g.add(block(sx * 1.45 - 0.12, sx * 1.45 + 0.12, y0 + 0.2, y0 + 0.45, 0.0, 1.0, STEEL))
        g.add(block(sx * 1.45 - 0.3, sx * 1.45 + 0.3, y0 + 0.05, y0 + 0.6, 0.0, 0.06, STEEL))
    return g


def iskander_erector(paint=OLIVE, loaded=True):
    """The Iskander's erector: the cradle with its two 9M723s side by side, tails at the pivot
    (the intact one's missiles are its own children)."""
    g = Geo()
    g.add(block(-1.15, 1.15, 0.0, 7.4, -0.3, 0.0, OLIVE_DARK if paint is OLIVE else paint))
    if loaded:
        for x in (-0.55, 0.55):
            g.add(ballistic_missile(7.3, 0.46, paint).transformed(lambda p, x=x: p + mklib.v3((x, 0.15, 0.48))))
    return g


def iskander_tel():
    root, lod0, lod1 = levels(ISKANDER_TEL, 20000)
    chassis = heavy_chassis(12.7, (-4.9, -3.3, 2.6, 4.2))
    intact = mesh_obj("aaa_129_lod0_s1v0", chassis, lod0)
    table = part("aaa_129_lod0_s1v0_part1", Geo(), intact, (0, 0, 1.5), TURRET_SLOT, 0)
    erector = part("aaa_129_lod0_s1v0_part2", iskander_erector(loaded=False), table, (0, -6.0, 0.4), GUN_SLOT, 1)
    erector_missiles(erector.name, erector, stores.iskander_9m723(), ISKANDER_MISSILES)
    w = heavy_chassis(12.7, (-4.9, -3.3, 2.6, 4.2), BURNT, BURNT)
    w.add(iskander_erector(BURNT).rotated_x(0.08).rotated_z(0.12).transformed(lambda p: p + mklib.v3((0.2, -6.0, 1.9))))
    mesh_obj("aaa_129_lod0_s1v1", w, lod0)
    far(lod1, "aaa_129", [(-1.45, 1.45, -6.35, 6.35, 0.3, 1.5), (-1.45, 1.45, 3.95, 6.35, 1.5, 2.9), (-1.15, 1.15, -6.0, 1.4, 1.5, 2.5)])


def fp7_erector(paint=OLIVE, loaded=True):
    """The FP-7's erector: two missiles side by side in its cradle, tails at the pivot (the
    intact one's missiles are its own children)."""
    g = Geo()
    g.add(block(-1.25, 1.25, 0.0, 8.8, -0.3, 0.0, OLIVE_DARK if paint is OLIVE else paint))
    if loaded:
        for x in (-0.62, 0.62):
            g.add(ballistic_missile(8.6, 0.44, paint, nose=0.25).transformed(lambda p, x=x: p + mklib.v3((x, 0.1, 0.46))))
    return g


def fp7_launcher():
    root, lod0, lod1 = levels(FP7_LN, 20000)
    chassis = heavy_chassis(11.0, (-4.0, -2.6, 3.4))
    intact = mesh_obj("aaa_130_lod0_s1v0", chassis, lod0)
    table = part("aaa_130_lod0_s1v0_part1", Geo(), intact, (0, 0, 1.5), TURRET_SLOT, 0)
    erector = part("aaa_130_lod0_s1v0_part2", fp7_erector(loaded=False), table, (0, -5.2, 0.4), GUN_SLOT, 1)
    erector_missiles(erector.name, erector, stores.fp7_missile(), FP7_MISSILES)
    w = heavy_chassis(11.0, (-4.0, -2.6, 3.4), BURNT, BURNT)
    w.add(fp7_erector(BURNT).rotated_z(-0.15).transformed(lambda p: p + mklib.v3((-0.3, -5.2, 1.9))))
    mesh_obj("aaa_130_lod0_s1v1", w, lod0)
    far(lod1, "aaa_130", [(-1.45, 1.45, -5.5, 5.5, 0.3, 1.5), (-1.45, 1.45, 3.1, 5.5, 1.5, 2.9), (-0.75, 0.75, -5.2, 3.0, 1.5, 2.4)])


def flamingo_missile(paint):
    """The Flamingo (FP-5) along +y from its tail: the round fuselage with its long tapered nose
    and rounded tail cone, the straight wings, the turbofan nacelle on top of the rear fuselage
    (tapered at its intake and to its nozzle), two fins angled down under the tail."""
    g = Geo()
    L, r = 12.5, 0.6
    prof = [(0.0, 0.12), (0.25, r * 0.5), (0.7, r * 0.82), (1.4, r), (L - 1.9, r), (L - 1.0, 0.45),
            (L - 0.35, 0.22), (L, 0.02)]
    for (ya, ra), (yb, rb) in zip(prof, prof[1:]):
        g.add(frustum((0, ya, 0), (0, yb, 0), ra, rb, paint, n=10, caps=False))
    g.add(mklib.wing((0, L / 2 + 1.2, 0), 1.1, (3.0, L / 2 + 0.95, 0), 0.8, paint, t=0.08))
    nz, nr = r + 0.38, 0.5
    nac = [(0.6, nr * 0.6), (0.9, nr * 0.72), (1.6, nr), (4.8, nr), (5.4, nr * 0.55)]
    for (ya, ra), (yb, rb) in zip(nac, nac[1:]):
        g.add(frustum((0, ya, nz), (0, yb, nz), ra, rb, paint, n=10, caps=False))
    g.add(frustum((0, 0.6, nz), (0, 0.59, nz), nr * 0.6, nr * 0.6, STEEL, n=10))
    g.add(block(-0.32, 0.32, 1.5, 4.8, r * 0.6, r + 0.25, paint))
    for sx in (-1, 1):
        g.add(mklib.hexa([(sx * 0.3, 0.35, -0.3), (sx * 0.3, 1.5, -0.3), (sx * 0.85, 0.9, -0.85), (sx * 0.85, 0.4, -0.85),
                          (sx * 0.34, 0.35, -0.26), (sx * 0.34, 1.5, -0.26), (sx * 0.89, 0.9, -0.81), (sx * 0.89, 0.4, -0.81)], paint))
    # Two fins up and out on the fuselage, mirroring the lower pair.
    for sx in (-1, 1):
        g.add(mklib.hexa([(sx * 0.3, 0.35, 0.3), (sx * 0.3, 1.5, 0.3), (sx * 0.85, 0.9, 0.85), (sx * 0.85, 0.4, 0.85),
                          (sx * 0.34, 0.35, 0.26), (sx * 0.34, 1.5, 0.26), (sx * 0.89, 0.9, 0.81), (sx * 0.89, 0.4, 0.81)], paint))
    # The rocket booster slung under the rear fuselage for the launch.
    bz = -(r + 0.34)
    g.add(frustum((0, 0.5, bz), (0, 3.6, bz), 0.24, 0.3, STEEL, n=10))
    g.add(frustum((0, 3.6, bz), (0, 3.9, bz), 0.3, 0.05, STEEL, n=10, caps=False))
    return g


def flamingo_body(paint=OLIVE, wheels=RUBBER):
    """The Flamingo's launcher: a tractor and its semitrailer with the launch rail on it."""
    g = semitrailer(13.0, paint, wheels).add(tractor(paint, wheels).transformed(lambda p: p + mklib.v3((0, 9.0, 0))))
    return g


def flamingo_rail(paint=OLIVE, loaded=True):
    """The launch rail with its missile, raised by the erector at its tail (the intact one's
    missile is its own child)."""
    g = Geo()
    g.add(block(-0.5, 0.5, 0.0, 12.0, -0.25, 0.0, OLIVE_DARK if paint is OLIVE else paint))
    if loaded:
        g.add(flamingo_missile(paint).transformed(lambda p: p + mklib.v3((0, 0.0, 0.62))))
    return g


def flamingo_launcher():
    root, lod0, lod1 = levels(FLAMINGO_LN, 20000)
    intact = mesh_obj("aaa_131_lod0_s1v0", flamingo_body(), lod0)
    table = part("aaa_131_lod0_s1v0_part1", Geo(), intact, (0, 0, 1.3), TURRET_SLOT, 0)
    rail = part("aaa_131_lod0_s1v0_part2", flamingo_rail(loaded=False), table, (0, -6.3, 0.3), GUN_SLOT, 1)
    erector_missiles(rail.name, rail, stores.flamingo_fp5(), FLAMINGO_MISSILES)
    w = flamingo_body(BURNT, BURNT)
    w.add(flamingo_rail(BURNT).rotated_z(0.1).transformed(lambda p: p + mklib.v3((0.2, -6.3, 1.6))))
    mesh_obj("aaa_131_lod0_s1v1", w, lod0)
    far(lod1, "aaa_131", [(-1.3, 1.3, -6.5, 12.6, 0.3, 1.3), (-1.3, 1.3, 10.6, 12.6, 1.3, 2.9), (-3.0, 3.0, -6.3, 5.7, 1.4, 2.6)])


# ---------------------------------------------------------------------------------- supply trucks


def truck_chassis(paint, wheels, glass=GLASS, cab_len=1.9, axles=(-2.6, -1.3, 2.4)):
    """A 6x6 (two rear axles) truck chassis with a forward-control cab at the front (+y),
    7.6 m long: frame rails at 0.9-1.2 m, the cab from y 1.9 to 3.8 m; all of it in the
    vehicle's one colour (the tyres, fuel tank and glass aside)."""
    g = Geo()
    frame = paint
    g.add(block(-0.55, 0.55, -3.6, 3.6, 0.85, 1.15, frame))
    for sx in (-1, 1):
        for y in axles:
            g.add(wheel((sx * 1.0, y, 0.55), 0.55, 0.4, wheels, n=8))
        # Mudguards over the front wheels and a fuel tank under the frame.
        g.add(block(sx * 1.25 - 0.25 * sx, sx * 1.25, 1.9, 2.9, 1.15, 1.25, frame))
        g.add(block(min(sx * 0.6, sx * 1.15), max(sx * 0.6, sx * 1.15), 0.2, 1.3, 0.75, 1.15, STEEL))
    y0, y1 = 3.8 - cab_len, 3.8
    g.add(block(-1.2, 1.2, y0, y1, 1.15, 2.85, paint, taper=0.06, taper_y=0.08))
    g.add(block(-1.05, 1.05, y1 - 0.02, y1 + 0.02, 1.95, 2.65, glass))
    for sx in (-1, 1):
        g.add(block(sx * 1.2 - 0.02 * sx, sx * 1.21, y1 - 1.0, y1 - 0.15, 1.95, 2.6, glass))
    # Bumper and the cab's roof deflector.
    g.add(block(-1.25, 1.25, y1, y1 + 0.2, 0.75, 1.05, frame))
    return g


def box_body(paint=VAN_WHITE, length=5.0):
    """A closed cargo box on the frame behind the cab."""
    g = Geo()
    g.add(block(-1.25, 1.25, -3.6, -3.6 + length, 1.2, 3.6, paint))
    g.add(block(-1.27, 1.27, -3.62, -3.4, 1.2, 3.62, Ramp(0xE6, 0xEC) if paint is VAN_WHITE else paint))
    return g


def civ_truck_body(cab=CAB_BLUE, box=VAN_WHITE, wheels=RUBBER):
    return truck_chassis(cab, wheels).add(box_body(box))


def civ_truck():
    root, lod0, lod1 = levels(CIV_TRUCK, 12000)
    mesh_obj("aaa_132_lod0_s1v0", civ_truck_body(), lod0)
    w = civ_truck_body(BURNT, BURNT, BURNT)
    mesh_obj("aaa_132_lod0_s1v1", w, lod0)
    far(lod1, "aaa_132", [(-1.25, 1.25, -3.6, 1.4, 1.2, 3.6), (-1.2, 1.2, 1.9, 3.8, 0.6, 2.85)], VAN_WHITE)


def tarp_body(paint=OLIVE, canvas=KHAKI):
    """An open cargo bed with drop sides and a canvas tilt over hoops."""
    g = Geo()
    g.add(block(-1.25, 1.25, -3.6, 1.6, 1.15, 1.35, paint))
    for sx in (-1, 1):
        g.add(block(sx * 1.25 - 0.06 * sx, sx * 1.25, -3.6, 1.6, 1.35, 1.95, paint) if sx > 0 else block(-1.25, -1.19, -3.6, 1.6, 1.35, 1.95, paint))
    g.add(block(-1.25, 1.25, -3.6, -3.54, 1.35, 1.95, paint))
    g.add(block(-1.22, 1.22, -3.55, 1.55, 1.95, 3.05, canvas, taper=0.12))
    return g


def army_truck_body(paint=OLIVE, canvas=KHAKI, wheels=RUBBER):
    """An Ural-type cargo truck: long bonnet ahead of the cab, canvas tilt over the bed."""
    g = truck_chassis(paint, wheels, cab_len=1.6, axles=(-2.6, -1.3, 2.6))
    g.add(block(-0.9, 0.9, 3.8, 4.6, 1.0, 1.95, paint, taper=0.1))
    g.add(tarp_body(paint, canvas))
    return g


def army_truck():
    root, lod0, lod1 = levels(ARMY_TRUCK, 12000)
    mesh_obj("aaa_133_lod0_s1v0", army_truck_body(), lod0)
    mesh_obj("aaa_133_lod0_s1v1", army_truck_body(BURNT, BURNT, BURNT), lod0)
    far(lod1, "aaa_133", [(-1.25, 1.25, -3.6, 1.6, 1.15, 3.05), (-1.2, 1.2, 2.2, 4.6, 0.6, 2.85)])


def pickup_body(paint=VAN_WHITE, wheels=RUBBER, glass=GLASS):
    """A four-door pickup, 5.3 m long, front at +y, its open bed behind the cab."""
    g = Geo()
    g.add(block(-0.9, 0.9, -2.65, 2.65, 0.45, 1.05, paint, taper_y=0.05))
    g.add(block(-0.85, 0.85, -0.3, 1.3, 1.05, 1.8, paint, taper=0.12, taper_y=0.15))
    g.add(block(-0.75, 0.75, 1.28, 1.32, 1.1, 1.7, glass))
    for sx in (-1, 1):
        g.add(block(sx * 0.86 - 0.02 * sx, sx * 0.87, -0.2, 1.2, 1.15, 1.7, glass))
        for y in (-1.6, 1.6):
            g.add(wheel((sx * 0.8, y, 0.38), 0.38, 0.28, wheels, n=8))
        # The bed's sides.
        g.add(block(sx * 0.9 - 0.06 * sx, sx * 0.9, -2.65, -0.35, 1.05, 1.35, paint) if sx > 0 else block(-0.9, -0.84, -2.65, -0.35, 1.05, 1.35, paint))
    g.add(block(-0.9, 0.9, -2.65, -2.59, 1.05, 1.35, paint))
    g.add(block(-0.95, 0.95, 2.65, 2.78, 0.5, 0.8, paint))
    return g


def dshk_mount(paint=STEEL):
    """The pintle on the bed: a post with the gunner's shield ring (yaw part)."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.9), 0.08, 0.06, paint, n=6))
    g.add(block(-0.35, 0.35, 0.15, 0.2, 0.75, 1.15, OLIVE_DARK))
    return g


def dshk_gun(paint=STEEL):
    """A DShK heavy machine gun, pivot at its trunnions, pointing +y."""
    g = Geo()
    g.add(block(-0.1, 0.1, -0.55, 0.35, -0.1, 0.12, paint))
    g.add(barrel(0.35, 1.45, 0.035, paint=paint))
    g.add(frustum((0, 1.2, 0), (0, 1.45, 0), 0.06, 0.06, paint, n=6))
    g.add(block(-0.04, 0.04, -0.75, -0.55, -0.15, 0.05, paint))
    g.add(block(-0.12, 0.12, -0.15, 0.1, 0.12, 0.3, OLIVE_DARK))
    return g


def technical():
    root, lod0, lod1 = levels(TECHNICAL, 12000)
    intact = mesh_obj("aaa_134_lod0_s1v0", pickup_body(), lod0)
    mount = part("aaa_134_lod0_s1v0_part1", dshk_mount(), intact, (0, -1.5, 1.05), TURRET_SLOT, 0)
    part("aaa_134_lod0_s1v0_part2", dshk_gun(), mount, (0, 0.0, 1.0), GUN_SLOT, 1)
    w = pickup_body(BURNT, BURNT, BURNT)
    w.add(dshk_gun(BURNT).rotated_z(0.6).transformed(lambda p: p + mklib.v3((0.2, -1.6, 1.2))))
    mesh_obj("aaa_134_lod0_s1v1", w, lod0)
    far(lod1, "aaa_134", [(-0.9, 0.9, -2.65, 2.65, 0.4, 1.05), (-0.85, 0.85, -0.3, 1.3, 1.05, 1.8)], VAN_WHITE)


# ------------------------------------------------------------------------------------ ZSU-57-2

# Contributed model (assets-src/blend/zsu572.blend): the hull, its two tracks, the open-topped
# turret and the twin guns with their shield, modelled at half size with the guns towards -y.
# Turned round and doubled to metres here.
ZSU572_BLEND = os.path.join(ROOT, "assets-src", "blend", "zsu572.blend")
ZSU572_SCALE = 2.0
# The tracks' lowest point in the contributed file, which goes on the ground.
ZSU572_GROUND = 0.055
# Pivots in the contributed file's frame: the turret ring's centre on the hull's top, the guns'
# trunnions on the barrels' axis in the shield.
ZSU572_TURRET = (0.0, 0.0, 0.91)
ZSU572_TRUNNION = (0.0, -0.35, 1.21)
# The file's barrels point 1.7 degrees up; levelled here so the guns' angle 0 is level.
ZSU572_GUN_PITCH = math.radians(1.7)


def zsu572_metres(p):
    """A point of zsu572.blend in this model's metres (nose +y, the tracks on the ground)."""
    return mklib.v3((-p[0] * ZSU572_SCALE, -p[1] * ZSU572_SCALE, (p[2] - ZSU572_GROUND) * ZSU572_SCALE))


def zsu572_parts(paint=OLIVE, steel=STEEL, rubber=RUBBER):
    """The contributed hull with its tracks, turret and guns in metres, each about its pivot (the
    turret's ring centre, the guns' trunnions); their materials `pal_NNN` take the builder's
    paints."""
    groups = [["Hull", "L Track", "L Track.001"], ["Turret"], ["Guns"]]
    names = [n for g in groups for n in g]
    paints = {162: paint, 234: steel, 238: rubber}
    with bpy.data.libraries.load(ZSU572_BLEND) as (src, dst):
        dst.objects = list(names)
    obs = {ob.name: ob for ob in dst.objects}
    # Their world matrices (the hull's scale, the parents') only once they are in a scene.
    for ob in dst.objects:
        bpy.context.scene.collection.objects.link(ob)
    bpy.context.view_layer.update()
    turret_at, trunnion_at = zsu572_metres(ZSU572_TURRET), zsu572_metres(ZSU572_TRUNNION)
    out = []
    for group, pivot in zip(groups, (mklib.v3((0, 0, 0)), turret_at, trunnion_at)):
        g = Geo()
        for name in group:
            ob = obs[name]
            me = ob.data
            mats = list(me.materials)
            pts = [zsu572_metres(ob.matrix_world @ v.co) - pivot for v in me.vertices]
            faces = [(list(f.vertices), [pts[i] for i in f.vertices]) for f in me.polygons]
            # Turning round is a rotation, but the tracks' mirroring scales turn some pieces
            # inside out.
            for f, (_, fpts) in zip(me.polygons, mklib.outward(faces)):
                g.face(fpts, paints[int(mats[f.material_index].name[4:7])])
        out.append(g)
    for ob in dst.objects:
        me = ob.data
        bpy.data.objects.remove(ob)
        if me.users == 0:
            bpy.data.meshes.remove(me)
    for m in list(bpy.data.materials):
        if m.users == 0:
            bpy.data.materials.remove(m)
    hull, turret, guns = out
    return hull, turret, guns.rotated_x(-ZSU572_GUN_PITCH), turret_at, trunnion_at - turret_at


def zsu572():
    root, lod0, lod1 = levels(ZSU572, 16000)
    hull, turret, guns, turret_at, trunnion = zsu572_parts()
    intact = mesh_obj("aaa_135_lod0_s1v0", hull, lod0)
    t = part("aaa_135_lod0_s1v0_part1", turret, intact, turret_at, TURRET_SLOT, 0)
    part("aaa_135_lod0_s1v0_part2", guns, t, trunnion, GUN_SLOT, 1)
    # The wreck: burnt hull, the turret knocked askew, the guns drooping.
    hull, turret, guns, turret_at, trunnion = zsu572_parts(BURNT, BURNT, BURNT)
    w = hull
    w.add(turret.add(guns.rotated_x(-0.12).transformed(lambda p: p + trunnion)).rotated_z(-0.35)
          .transformed(lambda p: p + turret_at + mklib.v3((0.15, -0.1, -0.08))))
    mesh_obj("aaa_135_lod0_s1v1", w, lod0)
    far(lod1, "aaa_135", [(-1.75, 1.75, -3.15, 3.2, 0.2, 1.7), (-1.55, 1.55, -1.8, 1.5, 1.7, 3.0),
                          (-0.4, 0.4, 1.5, 5.8, 2.2, 2.5)])


# ================================================================================ the eras' units
# The Vietnam and Cold War eras' ground units (crates/stealth-sim/src/aaa.rs, appended): the
# enemy's KS-19 100 mm flak gun, T-55, BTR-60 and T-72; the friendly M163 VADS, I-Hawk launcher
# and radar, M48 Patton and M113. Built after the facilities and the deflector, so the older
# models' materials and nodes stay as they were.

# ----------------------------------------------------------------------------------------- KS-19


def ks19_carriage(paint=OLIVE, wheels=RUBBER, bags=True):
    """The big four-wheeled carriage on its jacks (pairs of twin wheels fore and aft, lifted
    clear), the four outriggers out, the ready rounds beside it, in a wide sandbag ring."""
    g = Geo()
    g.add(block(-0.95, 0.95, -2.9, 2.6, 0.6, 1.0, paint))
    g.add(block(-0.7, 0.7, -3.4, -2.9, 0.65, 0.9, paint))
    for sx in (-1, 1):
        for y in (-2.2, 1.9):
            for dx in (0.0, 0.38):
                g.add(wheel((sx * (1.2 + dx), y, 0.62), 0.55, 0.32, wheels, n=8))
            g.add(frustum((sx * 0.9, y, 0.62), (sx * 1.6, y, 0.62), 0.09, 0.09, STEEL, n=6))
    for a in (40, 140, 220, 320):
        t = math.radians(a)
        dx, dy = math.sin(t), math.cos(t)
        ex, ey = dx * 3.6, dy * 3.6
        g.add(frustum((dx * 0.8, dy * 0.8, 0.85), (ex, ey, 0.18), 0.11, 0.09, paint, n=4))
        g.add(block(ex - 0.28, ex + 0.28, ey - 0.28, ey + 0.28, 0.0, 0.16, STEEL))
    # The towbar folded up at the front, the ready rounds in their racks.
    g.add(frustum((0, 2.6, 0.8), (0, 4.0, 0.45), 0.07, 0.07, paint, n=4))
    for x0 in (2.2, -2.9):
        g.add(block(x0, x0 + 0.7, -0.9, 0.3, 0.0, 0.55, OLIVE_DARK))
    if bags:
        g.add(sandbag_ring(5.6, 0.9, 18, gap=0.8))
    return g


def ks19_mount(paint=OLIVE):
    """The top carriage on its traverse ring: the cradle cheeks, the layers' seats and the
    shield, its wings swept back."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.3), 0.85, 0.8, paint, n=10))
    for sx in (-1, 1):
        g.add(block(sx * 0.36 - 0.12, sx * 0.36 + 0.12, -0.8, 0.7, 0.25, 1.05, paint))
        g.add(block(sx * 1.0 - 0.22, sx * 1.0 + 0.22, -0.9, -0.3, 0.35, 0.6, OLIVE_DARK))
        g.add(block(sx * 1.0 - 0.1, sx * 1.0 + 0.1, -0.1, 0.2, 0.6, 1.1, OLIVE_DARK))
    # Shield: the front plate, the wings and a flat top over the breech.
    g.face2([(-0.9, 0.85, 0.35), (0.9, 0.85, 0.35), (0.9, 0.85, 1.75), (-0.9, 0.85, 1.75)], paint)
    for sx in (-1, 1):
        g.face2([(sx * 0.9, 0.85, 0.35), (sx * 1.35, 0.1, 0.35), (sx * 1.35, 0.1, 1.55), (sx * 0.9, 0.85, 1.75)], paint)
    g.face2([(-0.9, 0.85, 1.75), (0.9, 0.85, 1.75), (0.8, 0.2, 1.8), (-0.8, 0.2, 1.8)], paint)
    return g


def ks19_gun(length=6.2, paint=OLIVE):
    """The 100 mm barrel with its muzzle brake, the breech block and the recoil and recuperator
    cylinders above it (pivot at the trunnions)."""
    g = Geo()
    g.add(block(-0.22, 0.22, -1.6, 0.6, -0.2, 0.2, OLIVE_DARK))
    g.add(barrel(0.6, length, 0.075, paint=paint))
    g.add(barrel(0.6, 1.6, 0.11, paint=paint))
    g.add(barrel(length - 0.45, length, 0.13, n=8))
    for sx in (-1, 1):
        g.add(barrel(-0.6, 1.9, 0.06, x=sx * 0.12, z=0.24, paint=OLIVE_DARK))
    return g


def ks19():
    root, lod0, lod1 = levels(KS19, 16000)
    intact = mesh_obj("aaa_144_lod0_s1v0", ks19_carriage(), lod0)
    mount = part("aaa_144_lod0_s1v0_part1", ks19_mount(), intact, (0, -0.2, 1.0), TURRET_SLOT, 0)
    part("aaa_144_lod0_s1v0_part2", ks19_gun(), mount, (0, 0.0, 1.0), GUN_SLOT, 1)
    w = ks19_carriage(BURNT, BURNT).rotated_x(0.04)
    w.add(ks19_mount(BURNT).recolour(BURNT).rotated_z(0.5).transformed(lambda p: p + mklib.v3((0, -0.2, 0.95))))
    w.add(ks19_gun(4.4, BURNT).recolour(BURNT).rotated_x(-0.1).rotated_z(0.5).transformed(lambda p: p + mklib.v3((0, -0.2, 1.9))))
    mesh_obj("aaa_144_lod0_s1v1", w, lod0)
    far(lod1, "aaa_144", [(-1.7, 1.7, -2.9, 2.6, 0.1, 1.0), (-1.3, 1.3, -1.0, 0.9, 1.0, 2.8), (-0.12, 0.12, 0.9, 6.0, 1.9, 2.1)])


# ----------------------------------------------------------------------------------------- M113


def m113_hull(paint=NATO, dark=NATO_DARK, wheels=RUBBER, steel=STEEL):
    """The aluminium box, 4.9 x 2.7 m: five road wheels a side under the hull's flat sides, the
    sloped nose with its trim vane, the rear ramp."""
    g = Geo()
    g.add(mklib.side_prism([(-2.43, 0.45), (1.95, 0.45), (2.43, 0.98), (-2.43, 0.98)], -0.95, 0.95, paint))
    g.add(mklib.side_prism([(-2.43, 0.95), (2.43, 0.95), (2.43, 1.15), (1.35, 1.85), (-2.43, 1.85)], -1.34, 1.34, paint))

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.12, 0.38, [1.45 - k * 0.66 for k in range(5)], 0.3, (2.05, 0.7, 0.27), (-1.95, 0.6, 0.3),
                           dark, track=wheels, hub=steel))
        # The rubber track skirt along the hull's lower edge, the headlight guards.
        s.add(block(*x_span(sx, 1.3, 1.34), -2.4, 2.0, 0.82, 0.96, wheels))
        s.add(block(*x_span(sx, 0.9, 1.2), 2.4, 2.5, 1.0, 1.25, dark))
        return s

    g.add(both_sides(side))
    # Trim vane folded on the nose, the driver's hatch (front left), the cargo hatch, the ramp.
    g.add(plate(-1.25, 1.25, (2.35, 1.2), (1.6, 1.68), 0.05, dark))
    g.add(frustum((-0.75, 1.0, 1.85), (-0.75, 1.0, 1.95), 0.28, 0.26, dark, n=8))
    g.add(block(-1.0, -0.5, 1.3, 1.33, 1.85, 1.95, GLASS))
    g.add(block(-0.85, 0.85, -2.25, -0.8, 1.85, 1.9, dark))
    g.add(block(-0.95, 0.95, -2.49, -2.43, 0.5, 1.75, dark))
    g.add(block(-0.8, -0.2, -2.52, -2.49, 0.65, 1.55, paint))
    return g


def m113_cupola(paint=NATO, dark=NATO_DARK):
    """The commander's cupola ring with the M2's gun shield (pivot at the ring's centre)."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.22), 0.42, 0.4, dark, n=8))
    g.face2([(-0.4, 0.42, 0.22), (0.4, 0.42, 0.22), (0.4, 0.42, 0.75), (-0.4, 0.42, 0.75)], paint)
    for sx in (-1, 1):
        g.face2([(sx * 0.4, 0.42, 0.22), (sx * 0.55, 0.15, 0.22), (sx * 0.55, 0.15, 0.65), (sx * 0.4, 0.42, 0.75)], paint)
    return g


def m2_gun(paint=STEEL):
    """The .50 M2 heavy machine gun on its pintle (pivot at the trunnions), pointing +y."""
    g = Geo()
    g.add(block(-0.08, 0.08, -0.6, 0.25, -0.09, 0.09, paint))
    g.add(barrel(0.25, 1.3, 0.03, paint=paint))
    g.add(barrel(0.2, 0.55, 0.05, paint=paint))
    g.add(block(-0.1, 0.1, -0.7, -0.6, -0.05, 0.12, paint))
    return g


def m113():
    root, lod0, lod1 = levels(M113, 16000)
    intact = mesh_obj("aaa_152_lod0_s1v0", m113_hull(), lod0)
    cup = part("aaa_152_lod0_s1v0_part1", m113_cupola(), intact, (0.15, 0.05, 1.85), TURRET_SLOT, 0)
    part("aaa_152_lod0_s1v0_part2", m2_gun(), cup, (0.0, 0.25, 0.55), GUN_SLOT, 1)
    # The wreck: burnt out, the ramp down, the gun knocked off its pintle.
    w = m113_hull().recolour(BURNT)
    w.add(m113_cupola().recolour(BURNT).rotated_z(1.1).transformed(lambda p: p + mklib.v3((0.15, 0.05, 1.85))))
    w.add(block(-0.85, 0.85, -2.5, -2.49, 0.55, 1.7, HOLE))
    w.add(plate(-0.9, 0.9, (-2.47, 0.5), (-3.85, 0.0), 0.06, BURNT))
    w.add(on_ground(m2_gun(BURNT).rotated_z(0.9), 1.9, -0.6))
    mesh_obj("aaa_152_lod0_s1v1", w, lod0)
    far(lod1, "aaa_152", [(-1.34, 1.34, -2.45, 2.45, 0.1, 1.85), (-0.45, 0.6, -0.5, 0.6, 1.85, 2.5)], NATO)


# -------------------------------------------------------------------------------------- M163 VADS


def m163_turret(paint=NATO, dark=NATO_DARK, glass=GLASS):
    """The open-backed one-man turret on the M113's roof (pivot at the ring's centre), the
    gunner's sight and the range-only radar on its right."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.15), 0.85, 0.82, dark, n=10))
    g.add(block(-0.85, 0.45, -0.7, 0.75, 0.15, 0.95, paint, taper=0.06, taper_y=0.1))
    g.add(block(-0.6, -0.2, 0.3, 0.72, 0.95, 1.15, dark))
    g.add(block(-0.55, -0.25, 0.72, 0.74, 1.0, 1.1, glass))
    # The VPS-2 radar: a small dish on an arm out on the turret's right.
    g.add(block(0.45, 1.0, -0.2, 0.1, 0.6, 0.75, dark))
    g.add(frustum((1.05, 0.0, 0.95), (1.05, 0.18, 0.95), 0.28, 0.22, dark, n=8))
    g.add(block(1.0, 1.1, -0.1, 0.05, 0.75, 0.95, steel_of(paint)))
    return g


def steel_of(paint):
    return BURNT if paint is BURNT else STEEL


def vulcan(paint=STEEL, housing=NATO_DARK):
    """The six-barrelled 20 mm M168 Vulcan in its housing, the ammunition chute (pivot at the
    trunnions), pointing +y."""
    g = Geo()
    g.add(block(-0.2, 0.2, -0.6, 0.45, -0.2, 0.22, housing))
    for k in range(6):
        a = 2 * math.pi * k / 6
        g.add(barrel(0.45, 2.0, 0.022, x=0.07 * math.cos(a), z=0.07 * math.sin(a), paint=paint, n=5))
    g.add(barrel(0.9, 1.0, 0.11, paint=paint))
    g.add(barrel(1.85, 1.95, 0.11, paint=paint))
    return g


def m163():
    root, lod0, lod1 = levels(M163, 16000)
    intact = mesh_obj("aaa_145_lod0_s1v0", m113_hull(), lod0)
    tur = part("aaa_145_lod0_s1v0_part1", m163_turret(), intact, (0.0, -0.35, 1.85), TURRET_SLOT, 0)
    part("aaa_145_lod0_s1v0_part2", vulcan(), tur, (0.05, 0.5, 0.65), GUN_SLOT, 1)
    w = m113_hull().recolour(BURNT)
    t = m163_turret(BURNT, BURNT, BURNT).add(moved(vulcan(BURNT, BURNT).rotated_x(-0.25), (0.05, 0.5, 0.65)))
    w.add(moved(t.recolour(BURNT).rotated_z(-0.6), (0.0, -0.35, 1.83)))
    mesh_obj("aaa_145_lod0_s1v1", w, lod0)
    far(lod1, "aaa_145", [(-1.34, 1.34, -2.45, 2.45, 0.1, 1.85), (-0.9, 1.3, -1.0, 0.5, 1.85, 2.8), (-0.1, 0.1, 0.2, 2.0, 2.4, 2.6)], NATO)


# ----------------------------------------------------------------------------- I-Hawk launcher


def hawk_trailer(paint=OLIVE, wheels=RUBBER):
    """The M192's two-wheel trailer, its drawbar to the rear (-y), the jacks down at the
    corners, the traverse pedestal."""
    g = Geo()
    g.add(block(-1.1, 1.1, -1.9, 1.7, 0.55, 0.95, paint))
    g.add(frustum((0, -1.9, 0.7), (0, -3.6, 0.5), 0.07, 0.07, STEEL, n=4))
    for sx in (-1, 1):
        g.add(wheel((sx * 1.28, -0.3, 0.48), 0.48, 0.3, wheels, n=8))
        for y in (-1.75, 1.55):
            g.add(frustum((sx * 1.1, y, 0.75), (sx * 1.65, y, 0.1), 0.06, 0.06, STEEL, n=4))
            g.add(block(sx * 1.65 - 0.18, sx * 1.65 + 0.18, y - 0.18, y + 0.18, 0.0, 0.08, STEEL))
    g.add(frustum((0, 0, 0.95), (0, 0, 1.35), 0.55, 0.5, OLIVE_DARK if paint is OLIVE else paint, n=8))
    return g


def hawk_turntable(paint=OLIVE):
    """The launcher's traverse head and the elevation yoke's cheeks."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.2), 0.6, 0.55, paint, n=8))
    for sx in (-1, 1):
        g.add(block(sx * 0.45 - 0.08, sx * 0.45 + 0.08, -0.35, 0.35, 0.1, 0.75, OLIVE_DARK if paint is OLIVE else paint))
    return g


def hawk_missile(paint=VAN_WHITE, fins=STEEL):
    """A MIM-23B, 5.1 m long and 0.36 m across, nose at +y, its long-chord wings and the tail
    fins (crosswise)."""
    g = Geo()
    g.add(frustum((0, -2.5, 0), (0, 1.8, 0), 0.18, 0.18, paint, n=8))
    g.add(frustum((0, 1.8, 0), (0, 2.6, 0), 0.18, 0.02, paint, n=8))
    g.add(frustum((0, -2.55, 0), (0, -2.5, 0), 0.14, 0.18, fins, n=8))
    for a in (0.25, 0.25 + math.pi / 2, 0.25 + math.pi, 0.25 + 1.5 * math.pi):
        ca, sa = math.cos(a), math.sin(a)
        r0, r1 = 0.17, 0.6
        g.face2([(ca * r0, -0.2, sa * r0), (ca * r0, -2.1, sa * r0), (ca * r1, -2.0, sa * r1), (ca * r1, -1.4, sa * r1)], fins)
        g.face2([(ca * r0, -2.2, sa * r0), (ca * r0, -2.5, sa * r0), (ca * 0.42, -2.5, sa * 0.42), (ca * 0.42, -2.35, sa * 0.42)], fins)
    return g


def hawk_beam(paint=OLIVE, loaded=True):
    """The launcher beam with its three missiles side by side on their rails (pivot at the
    trunnions, mid-length), pointing +y."""
    g = Geo()
    g.add(block(-1.1, 1.1, -0.3, 0.3, -0.15, 0.1, paint))
    for x in (-0.82, 0.0, 0.82):
        g.add(block(x - 0.06, x + 0.06, -2.2, 1.6, 0.1, 0.18, OLIVE_DARK if paint is OLIVE else paint))
        if loaded:
            g.add(moved(hawk_missile(), (x, 0.0, 0.38)))
    return g


def hawk_launcher():
    root, lod0, lod1 = levels(HAWK_LN, 16000)
    intact = mesh_obj("aaa_146_lod0_s1v0", hawk_trailer(), lod0)
    table = part("aaa_146_lod0_s1v0_part1", hawk_turntable(), intact, (0, 0, 1.35), TURRET_SLOT, 0)
    part("aaa_146_lod0_s1v0_part2", hawk_beam(), table, (0, 0.0, 0.6), GUN_SLOT, 1)
    w = hawk_trailer(BURNT, BURNT)
    w.add(hawk_beam(BURNT, False).recolour(BURNT).rotated_x(-0.15).rotated_z(0.4).transformed(lambda p: p + mklib.v3((0, 0, 1.85))))
    mesh_obj("aaa_146_lod0_s1v1", w, lod0)
    far(lod1, "aaa_146", [(-1.5, 1.5, -1.9, 1.7, 0.1, 1.35), (-1.1, 1.1, -2.6, 2.6, 1.8, 2.5)])


# -------------------------------------------------------------------------------- I-Hawk radar


def hpi_trailer(paint=OLIVE, wheels=RUBBER):
    """The AN/MPQ-46 high power illuminator's two-wheel trailer, its electronics box and the
    pedestal."""
    g = Geo()
    g.add(block(-1.0, 1.0, -1.6, 1.4, 0.55, 1.05, paint))
    g.add(block(-0.9, 0.9, -1.5, -0.4, 1.05, 1.9, OLIVE_DARK if paint is OLIVE else paint))
    g.add(frustum((0, 1.4, 0.7), (0, 3.0, 0.45), 0.07, 0.07, STEEL, n=4))
    for sx in (-1, 1):
        g.add(wheel((sx * 1.15, 0.0, 0.45), 0.45, 0.3, wheels, n=8))
        for y in (-1.45, 1.25):
            g.add(frustum((sx * 1.0, y, 0.7), (sx * 1.45, y, 0.1), 0.05, 0.05, STEEL, n=4))
    g.add(frustum((0, 0.5, 1.05), (0, 0.5, 1.6), 0.35, 0.3, OLIVE_DARK if paint is OLIVE else paint, n=8))
    return g


def hpi_dishes(paint=OLIVE):
    """The transmitting and receiving dishes side by side on their yoke (pivot at the pedestal's
    top), facing +y."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.25), 0.3, 0.3, STEEL if paint is OLIVE else paint, n=6))
    g.add(block(-1.3, 1.3, -0.25, 0.1, 0.25, 0.45, OLIVE_DARK if paint is OLIVE else paint))
    for sx in (-1, 1):
        g.add(block(sx * 0.66 - 0.06, sx * 0.66 + 0.06, -0.2, 0.0, 0.45, 1.0, OLIVE_DARK if paint is OLIVE else paint))
        g.add(frustum((sx * 0.66, -0.05, 1.0), (sx * 0.66, 0.45, 1.0), 0.18, 0.62, paint, n=10))
        g.add(frustum((sx * 0.66, 0.45, 1.0), (sx * 0.66, 0.5, 1.0), 0.62, 0.6, OLIVE_DARK if paint is OLIVE else paint, n=10))
    return g


def hawk_radar():
    root, lod0, lod1 = levels(HAWK_RADAR, 16000)
    intact = mesh_obj("aaa_147_lod0_s1v0", hpi_trailer(), lod0)
    part("aaa_147_lod0_s1v0_part1", hpi_dishes(), intact, (0, 0.5, 1.6), TURRET_SLOT, 0)
    w = hpi_trailer(BURNT, BURNT)
    w.add(hpi_dishes(BURNT).recolour(BURNT).rotated_x(-0.5).rotated_z(0.3).transformed(lambda p: p + mklib.v3((0.2, 0.6, 1.3))))
    mesh_obj("aaa_147_lod0_s1v1", w, lod0)
    far(lod1, "aaa_147", [(-1.3, 1.3, -1.6, 1.4, 0.1, 1.9), (-1.3, 1.3, -0.1, 0.9, 1.9, 3.3)])


# ------------------------------------------------------------------------------------------ T-55


def t55_glacis(y):
    return 0.95 + (3.1 - y) * 0.5 / 1.1


def t55_hull(paint=OLIVE, dark=OLIVE_DARK):
    """Hull 6.2 x 3.3 m: five big road wheels a side with the gap behind the first, no return
    rollers, the flat fenders with their fuel tanks, the pointed glacis, the drums on the rear."""
    g = Geo()
    g.add(mklib.side_prism([(-3.1, 0.55), (-2.95, 0.42), (2.55, 0.42), (3.1, 0.95), (-3.1, 0.95)], -1.08, 1.08, paint))
    g.add(mklib.side_prism([(-3.1, 0.92), (3.1, 0.92), (3.1, 0.98), (2.0, 1.45), (-3.0, 1.45), (-3.1, 1.3)], -1.45, 1.45, paint))

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.35, 0.58, [2.0, 0.85, 0.05, -0.8, -1.65], 0.4, (2.75, 0.55, 0.27), (-2.8, 0.58, 0.3), dark))
        s.add(block(*x_span(sx, 1.45, 1.64), -3.0, 2.95, 0.92, 0.96, paint))
        # The fender stowage: fuel tanks on the right, boxes on the left.
        if sx > 0:
            for y0 in (-2.6, -1.6, -0.6):
                s.add(block(1.45, 1.63, y0, y0 + 0.85, 0.96, 1.3, paint))
        else:
            s.add(block(-1.63, -1.45, -2.0, -0.8, 0.96, 1.2, dark))
        s.add(wheel((sx * 0.55, -3.35, 1.15), 0.28, 0.9, dark, n=8))
        return s

    g.add(both_sides(side))
    g.add(wheel((0, -3.3, 1.55), 0.11, 2.8, KHAKI, n=6))
    g.add(block(-1.2, 1.2, -2.9, -1.4, 1.45, 1.5, dark))
    g.add(block(-0.95, -0.45, 1.85, 2.15, t55_glacis(2.0), t55_glacis(2.0) + 0.08, dark))
    g.add(block(-0.9, -0.5, 2.15, 2.18, t55_glacis(2.15), t55_glacis(2.15) + 0.06, GLASS))
    return g


def t55_turret(paint=OLIVE, dark=OLIVE_DARK):
    """The round cast dome (pivot at the ring's centre), the loader's and commander's hatches,
    the IR searchlight right of the gun and the snorkel on the rear."""
    plan = [(1.12 * math.sin(2 * math.pi * k / 12), 1.12 * math.cos(2 * math.pi * k / 12)) for k in range(12)]
    g = plan_tube(plan, [(0.0, 1.0, 1.0, 0.0), (0.3, 1.0, 1.0, -0.03), (0.6, 0.85, 0.85, -0.1), (0.8, 0.55, 0.55, -0.18), (0.88, 0.22, 0.22, -0.2)], paint)
    g.add(frustum((-0.5, -0.35, 0.72), (-0.5, -0.35, 0.86), 0.3, 0.28, dark, n=8))
    g.add(frustum((0.45, -0.3, 0.72), (0.45, -0.3, 0.84), 0.33, 0.3, dark, n=8))
    g.add(frustum((0.55, 0.85, 0.65), (0.55, 1.1, 0.65), 0.16, 0.16, dark, n=8))
    g.add(block(0.5, 0.6, 0.85, 1.05, 0.45, 0.6, dark))
    g.add(frustum((-0.9, -1.15, 0.5), (0.9, -1.15, 0.5), 0.1, 0.1, paint, n=6))
    return g


def t55_gun(length=5.0, paint=OLIVE):
    """The 100 mm D-10T with the bore evacuator near the muzzle (pivot at the trunnions)."""
    g = Geo()
    g.add(block(-0.24, 0.24, -0.3, 0.5, -0.22, 0.22, OLIVE_DARK))
    g.add(barrel(0.5, length, 0.075, paint=paint))
    g.add(barrel(length * 0.78, length * 0.78 + 0.45, 0.115, paint=paint))
    g.add(barrel(length - 0.06, length + 0.02, 0.085))
    return g


def t55():
    root, lod0, lod1 = levels(T55, 16000)
    intact = mesh_obj("aaa_148_lod0_s1v0", t55_hull(), lod0)
    turret = part("aaa_148_lod0_s1v0_part1", t55_turret(), intact, (0, 0.65, 1.45), TURRET_SLOT, 0)
    part("aaa_148_lod0_s1v0_part2", t55_gun(), turret, (0, 0.95, 0.4), GUN_SLOT, 1)
    # The wreck: burnt out, the turret blown off and lying beside the hull.
    w = t55_hull().recolour(BURNT)
    w.add(frustum((0, 0.65, 1.45), (0, 0.65, 1.48), 0.9, 0.9, HOLE, n=10))
    tur = t55_turret().add(moved(t55_gun(3.0).rotated_x(0.1), (0, 0.95, 0.4))).recolour(BURNT)
    w.add(on_ground(rotated_y(tur, -2.6).rotated_z(2.0), -3.4, 0.6))
    mesh_obj("aaa_148_lod0_s1v1", w, lod0)
    far(lod1, "aaa_148", [(-1.64, 1.64, -3.1, 3.1, 0.1, 1.45), (-1.1, 1.1, -0.5, 1.75, 1.45, 2.3), (-0.08, 0.08, 1.75, 6.0, 1.77, 1.93)])


# ----------------------------------------------------------------------------------------- T-72


def t72_hull(paint=OLIVE, dark=OLIVE_DARK):
    """The T-90's hull without the Kontakt-5 (6.9 x 3.6 m): six road wheels a side under the
    rubber skirts, the plain glacis with its splash board, fuel tanks and drums."""
    g = Geo()
    g.add(mklib.side_prism([(-3.43, 0.6), (-3.25, 0.42), (2.85, 0.42), (3.43, 0.95), (-3.43, 0.95)], -1.12, 1.12, paint))
    g.add(mklib.side_prism([(-3.43, 0.92), (3.43, 0.92), (3.43, 1.0), (2.2, 1.45), (-3.3, 1.45), (-3.43, 1.3)], -1.62, 1.62, paint))

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.5, 0.58, [2.45 - k * 0.97 for k in range(6)], 0.37, (3.05, 0.55, 0.26), (-3.12, 0.55, 0.28), dark,
                           rollers=(1.9, 0.4, -1.1)))
        s.add(block(*x_span(sx, 1.62, 1.82), -3.35, 3.3, 0.92, 0.97, paint))
        s.add(block(*x_span(sx, 1.78, 1.82), -3.0, 3.1, 0.65, 0.95, paint))
        for k in range(9):
            y0 = -3.0 + k * 0.68
            s.add(block(*x_span(sx, 1.79, 1.81), y0 + 0.04, y0 + 0.62, 0.5, 0.65, RUBBER))
        if sx > 0:
            s.add(block(1.62, 1.8, -2.7, -0.9, 0.97, 1.25, dark))
        else:
            for y0 in (-2.9, -1.9, -0.9):
                s.add(block(-1.8, -1.62, y0, y0 + 0.9, 0.97, 1.3, paint))
        s.add(wheel((sx * 0.62, -3.66, 1.18), 0.28, 0.95, dark, n=8))
        return s

    g.add(both_sides(side))
    g.add(plate(-1.5, 1.5, (3.3, t90_glacis(3.3) + 0.02), (3.2, t90_glacis(3.2) + 0.12), 0.04, dark))
    g.add(wheel((0, -3.62, 1.6), 0.12, 3.1, KHAKI, n=6))
    g.add(block(-1.25, 1.25, -3.2, -1.6, 1.45, 1.5, dark))
    g.add(block(-0.3, 0.3, 1.75, 2.15, 1.45, 1.53, dark))
    g.add(block(-0.2, 0.2, 2.12, 2.17, 1.47, 1.52, GLASS))
    return g


def t72_turret(paint=OLIVE, dark=OLIVE_DARK):
    """The cast dome (pivot at the ring's centre), higher in front than the T-55's, the
    IR searchlight left of the gun, the commander's cupola with its NSVT, the smoke tubes and
    the snorkel and stowage on the rear."""
    plan = mirror_half([(0.0, 1.4), (0.75, 1.3), (1.3, 0.8), (1.45, 0.05), (1.32, -0.75), (0.95, -1.25), (0.4, -1.45)])
    g = plan_tube(plan, [(0.0, 1.0, 1.0, 0.0), (0.4, 1.0, 1.0, -0.02), (0.65, 0.86, 0.86, -0.08), (0.8, 0.6, 0.62, -0.15), (0.86, 0.3, 0.32, -0.2)], paint)

    def side(sx):
        s = Geo()
        for k in range(4):
            s.add(frustum((sx * 1.2, 0.5 - k * 0.2, 0.48), (sx * 1.42, 0.62 - k * 0.2, 0.68), 0.055, 0.055, dark, n=6))
        return s

    g.add(both_sides(side))
    g.add(frustum((-0.6, 1.05, 0.6), (-0.6, 1.3, 0.6), 0.17, 0.17, dark, n=8))
    g.add(block(-0.62, -0.52, 1.05, 1.25, 0.4, 0.55, dark))
    g.add(frustum((0.55, -0.3, 0.72), (0.55, -0.3, 0.9), 0.36, 0.32, dark, n=8))
    g.add(barrel(-0.1, 0.9, 0.025, x=0.55, z=1.02))
    g.add(block(0.45, 0.65, -0.1, 0.3, 0.9, 1.05, dark))
    g.add(frustum((-0.5, -0.4, 0.72), (-0.5, -0.4, 0.82), 0.3, 0.28, dark, n=8))
    g.add(block(-1.0, 1.0, -1.9, -1.35, 0.15, 0.55, dark))
    g.add(frustum((-0.9, -1.65, 0.62), (0.9, -1.65, 0.62), 0.11, 0.11, paint, n=6))
    return g


def t72():
    root, lod0, lod1 = levels(T72, 16000)
    intact = mesh_obj("aaa_150_lod0_s1v0", t72_hull(), lod0)
    turret = part("aaa_150_lod0_s1v0_part1", t72_turret(), intact, (0, 0.1, 1.45), TURRET_SLOT, 0)
    part("aaa_150_lod0_s1v0_part2", t90_gun(), turret, (0, 1.05, 0.38), GUN_SLOT, 1)
    # The wreck: the ammunition cooked off, the turret thrown off upside down beside the hull.
    w = t72_hull().recolour(BURNT)
    w.add(frustum((0, 0.1, 1.45), (0, 0.1, 1.48), 0.95, 0.95, HOLE, n=10))
    tur = t72_turret().add(moved(t90_gun(3.4).rotated_x(0.1), (0, 1.05, 0.38))).recolour(BURNT)
    w.add(on_ground(rotated_y(tur, -2.8).rotated_z(2.4), -3.8, -0.4))
    mesh_obj("aaa_150_lod0_s1v1", w, lod0)
    far(lod1, "aaa_150", [(-1.82, 1.82, -3.45, 3.45, 0.1, 1.45), (-1.45, 1.45, -1.4, 1.9, 1.45, 2.3), (-0.1, 0.1, 2.0, 6.2, 1.73, 1.93)])


# ------------------------------------------------------------------------------------ BTR-60PB


def btr_section(y, b, m, r, bw, sw, rw):
    """The hull's cross-section at y: the belly (half width bw at b), the widest line (sw at m)
    and the roof's edge (rw at r), the upper sides leaning in."""
    half = [(bw, b), (sw, m), (rw, r)]
    pts = [(-x, z) for x, z in reversed(half)] + half
    return [(x, y, z) for x, z in pts]


def btr60_hull(paint=OLIVE, dark=OLIVE_DARK, wheels=RUBBER):
    """The boat-shaped hull, 7.6 x 2.8 m, on eight wheels, the long pointed nose, the leaning
    upper sides with their vision blocks, the engine deck on the rear."""
    g = mklib.tube([
        btr_section(-3.78, 0.95, 1.4, 1.8, 0.9, 1.25, 0.95),
        btr_section(-3.2, 0.5, 1.25, 2.0, 1.0, 1.41, 1.0),
        btr_section(1.6, 0.5, 1.25, 2.05, 1.0, 1.41, 1.0),
        btr_section(2.6, 0.55, 1.2, 1.8, 0.9, 1.38, 0.95),
        btr_section(3.78, 0.85, 0.95, 1.05, 0.5, 0.7, 0.55),
    ], paint)

    def side(sx):
        s = Geo()
        for y in (2.2, 0.85, -0.85, -2.2):
            s.add(wheel((sx * 1.2, y, 0.55), 0.55, 0.32, wheels, n=10))
            s.add(frustum((sx * 1.36, y, 0.55), (sx * 1.4, y, 0.55), 0.25, 0.22, STEEL if paint is OLIVE else paint, n=6))
        # Vision blocks along the leaning upper side, the side hatch.
        for y in (1.2, 0.2, -0.8):
            s.add(block(*x_span(sx, 1.22, 1.32), y, y + 0.22, 1.55, 1.7, GLASS))
        s.add(block(*x_span(sx, 1.3, 1.38), -0.5, 0.4, 0.95, 1.4, dark))
        return s

    g.add(both_sides(side))
    # The commander's and driver's windscreens with their armoured flaps, the engine louvres.
    for sx in (-1, 1):
        g.add(block(*x_span(sx, 0.1, 0.8), 2.75, 2.8, 1.62, 1.75, GLASS))
    g.add(block(-0.8, 0.8, -3.0, -1.6, 2.0, 2.04, dark))
    return g


def btr60_turret(paint=OLIVE, dark=OLIVE_DARK):
    """The BTR-60PB's small conical turret (pivot at the ring's centre)."""
    g = frustum((0, 0, 0), (0, 0, 0.45), 0.55, 0.38, paint, n=10)
    g.add(block(-0.18, 0.18, 0.35, 0.6, 0.12, 0.38, paint))
    g.add(block(-0.42, -0.2, 0.05, 0.3, 0.4, 0.5, dark))
    return g


def kpvt(paint=STEEL, jacket=OLIVE_DARK):
    """The 14.5 mm KPVT in its jacket and the coaxial PKT (pivot at the trunnions)."""
    g = Geo()
    g.add(block(-0.12, 0.12, -0.2, 0.2, -0.1, 0.1, jacket))
    g.add(barrel(0.2, 1.1, 0.055, paint=jacket))
    g.add(barrel(1.1, 1.75, 0.025, paint=paint))
    g.add(barrel(0.2, 0.55, 0.02, x=0.16, z=-0.02, paint=paint))
    return g


def btr60():
    root, lod0, lod1 = levels(BTR60, 16000)
    intact = mesh_obj("aaa_149_lod0_s1v0", btr60_hull(), lod0)
    turret = part("aaa_149_lod0_s1v0_part1", btr60_turret(), intact, (0, 0.9, 2.04), TURRET_SLOT, 0)
    part("aaa_149_lod0_s1v0_part2", kpvt(), turret, (0, 0.5, 0.25), GUN_SLOT, 1)
    # The wreck: burnt out on its rims, the turret blown off beside it.
    w = btr60_hull(BURNT, BURNT, BURNT).recolour(BURNT)
    w.add(frustum((0, 0.9, 2.04), (0, 0.9, 2.07), 0.5, 0.5, HOLE, n=10))
    tur = btr60_turret().add(moved(kpvt(BURNT, BURNT).rotated_x(-0.3), (0, 0.5, 0.25))).recolour(BURNT)
    w.add(on_ground(rotated_y(tur, 1.7).rotated_z(0.8), 2.2, 1.6))
    mesh_obj("aaa_149_lod0_s1v1", w.rotated_x(-0.02), lod0)
    far(lod1, "aaa_149", [(-1.41, 1.41, -3.78, 3.78, 0.1, 2.0), (-0.55, 0.55, 0.35, 1.45, 2.0, 2.5)])


# ----------------------------------------------------------------------------------- M48 Patton


def m48_hull(paint=NATO, dark=NATO_DARK):
    """The boat-shaped cast hull, 6.9 x 3.6 m: six road wheels and five return rollers a side,
    the fenders over the tracks, the rounded nose, the engine deck and its grilles."""
    g = mklib.tube([
        btr_section(-3.45, 0.55, 0.95, 1.55, 1.1, 1.15, 1.25),
        btr_section(-3.3, 0.45, 0.95, 1.65, 1.1, 1.15, 1.3),
        btr_section(2.2, 0.45, 0.95, 1.7, 1.1, 1.15, 1.35),
        btr_section(3.1, 0.6, 0.95, 1.3, 1.0, 1.1, 1.25),
        btr_section(3.45, 0.85, 0.95, 1.0, 0.95, 1.0, 1.05),
    ], paint)

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.45, 0.6, [2.15 - k * 0.83 for k in range(6)], 0.33, (2.95, 0.6, 0.28), (-3.05, 0.65, 0.3), dark,
                           rollers=(2.0, 1.0, 0.0, -1.0, -2.0)))
        # The fenders over the tracks with their stowage boxes, the headlight guards.
        s.add(block(*x_span(sx, 1.12, 1.81), -3.4, 3.3, 1.08, 1.13, paint))
        s.add(block(*x_span(sx, 1.78, 1.81), -3.4, 3.3, 0.95, 1.13, paint))
        for y0 in (-2.4, -0.6):
            s.add(block(*x_span(sx, 1.3, 1.78), y0, y0 + 1.1, 1.13, 1.4, dark))
        s.add(block(*x_span(sx, 0.85, 1.15), 3.1, 3.3, 1.2, 1.45, dark))
        return s

    g.add(both_sides(side))
    g.add(block(-1.1, 1.1, -3.2, -1.6, 1.62, 1.68, dark))
    g.add(frustum((0, 1.9, 1.65), (0, 1.9, 1.75), 0.3, 0.28, dark, n=8))
    g.add(block(-0.25, 0.25, 2.15, 2.18, 1.6, 1.7, GLASS))
    return g


def m48_turret(paint=NATO, dark=NATO_DARK):
    """The big elliptical cast turret (pivot at the ring's centre), the tall M1 commander's
    cupola with its .50 right, the loader's hatch left, the stowage rack on the bustle."""
    plan = [(1.5 * math.sin(2 * math.pi * k / 12), 1.85 * math.cos(2 * math.pi * k / 12)) for k in range(12)]
    g = plan_tube(plan, [(0.0, 1.0, 1.0, 0.0), (0.3, 1.0, 1.0, -0.05), (0.62, 0.86, 0.86, -0.15), (0.82, 0.55, 0.6, -0.25), (0.9, 0.25, 0.3, -0.3)], paint)
    g.add(frustum((0.55, -0.6, 0.7), (0.55, -0.6, 1.25), 0.45, 0.42, dark, n=8))
    g.add(block(0.2, 0.9, -0.2, -0.1, 0.95, 1.15, GLASS))
    g.add(barrel(-0.3, 0.9, 0.03, x=0.55, z=1.1))
    g.add(frustum((-0.6, -0.45, 0.78), (-0.6, -0.45, 0.9), 0.3, 0.28, dark, n=8))
    g.add(block(-1.3, 1.3, -2.2, -1.75, 0.2, 0.6, dark))
    # The rangefinder's blisters either side.
    for sx in (-1, 1):
        g.add(frustum((sx * 1.15, 0.3, 0.62), (sx * 1.35, 0.3, 0.62), 0.12, 0.1, dark, n=6))
    return g


def m48_gun(length=4.9, paint=NATO):
    """The 90 mm M41 with its bore evacuator and the T-shaped blast deflector (pivot at the
    trunnions)."""
    g = Geo()
    g.add(block(-0.42, 0.42, -0.3, 0.7, -0.3, 0.32, NATO_DARK))
    g.add(barrel(0.7, length, 0.07, paint=paint))
    g.add(barrel(2.7, 3.1, 0.1, paint=paint))
    g.add(block(-0.16, 0.16, length - 0.25, length, -0.06, 0.06, NATO_DARK))
    return g


def m48():
    root, lod0, lod1 = levels(M48, 16000)
    intact = mesh_obj("aaa_151_lod0_s1v0", m48_hull(), lod0)
    turret = part("aaa_151_lod0_s1v0_part1", m48_turret(), intact, (0, 0.2, 1.68), TURRET_SLOT, 0)
    part("aaa_151_lod0_s1v0_part2", m48_gun(), turret, (0, 1.45, 0.45), GUN_SLOT, 1)
    # The wreck: burnt out, the turret knocked round on its ring and the gun drooping.
    w = m48_hull().recolour(BURNT)
    tur = m48_turret().add(moved(m48_gun().rotated_x(-0.2), (0, 1.45, 0.45))).recolour(BURNT)
    w.add(moved(rotated_y(tur, 0.07).rotated_z(-0.8), (0.1, 0.15, 1.65)))
    mesh_obj("aaa_151_lod0_s1v1", w, lod0)
    far(lod1, "aaa_151", [(-1.81, 1.81, -3.45, 3.45, 0.1, 1.68), (-1.5, 1.5, -1.65, 2.05, 1.68, 2.9), (-0.1, 0.1, 2.0, 6.3, 2.05, 2.25)], NATO)


# ------------------------------------------------------------------------------ SON-9 Fire Can


def fire_can_van(paint=OLIVE, wheels=RUBBER, dark=OLIVE_DARK):
    """The SON-9's van on its two-axle trailer (towbar +y), up on its four levelling jacks: the
    doors and steps, the vents and the cable reels, the dish's pedestal on the roof's front half;
    its generator trailer beside it with the cable across the ground."""
    g = Geo()
    # The trailer's frame and the van body, its roof edge a little proud.
    g.add(block(-0.9, 0.9, -3.0, 3.0, 0.62, 0.95, dark))
    g.add(block(-1.25, 1.25, -3.2, 3.2, 0.95, 3.0, paint))
    g.add(block(-1.3, 1.3, -3.25, 3.25, 3.0, 3.08, dark))
    for sx in (-1, 1):
        for y in (-1.9, 1.9):
            g.add(wheel((sx * 1.05, y, 0.52), 0.5, 0.3, wheels, n=8))
        # The levelling jacks at the corners, their feet on the ground.
        for y in (-2.9, 2.9):
            g.add(frustum((sx * 1.1, y, 0.9), (sx * 1.5, y, 0.12), 0.06, 0.06, STEEL, n=4))
            g.add(block(sx * 1.5 - 0.2, sx * 1.5 + 0.2, y - 0.2, y + 0.2, 0.0, 0.12, STEEL))
    g.add(frustum((0, 3.0, 0.8), (0, 4.6, 0.45), 0.07, 0.07, STEEL, n=4))
    # The door on the left side with its steps, the rear door, the vents along the right.
    g.add(block(-1.27, -1.25, -2.4, -1.5, 1.0, 2.6, dark))
    for k in range(3):
        g.add(block(-1.7 + k * 0.15, -1.25, -2.35, -1.55, 0.25 + k * 0.25, 0.32 + k * 0.25, STEEL))
    g.add(block(-0.8, 0.8, -3.22, -3.2, 1.0, 2.7, dark))
    for y in (-1.8, -0.6, 0.6):
        g.add(block(1.25, 1.28, y, y + 0.6, 2.2, 2.6, dark))
    # The roof: the pedestal under the dish, an air intake and the cable reels at the back.
    g.add(frustum((0, 1.2, 3.08), (0, 1.2, 3.35), 0.55, 0.5, dark, n=10))
    g.add(block(-0.6, 0.6, -2.6, -1.6, 3.08, 3.45, dark))
    for x in (-0.7, 0.7):
        g.add(frustum((x - 0.2, -0.8, 3.33), (x + 0.2, -0.8, 3.33), 0.25, 0.25, dark, n=8))
    # The generator trailer off the right side, its cable to the van.
    gx, gy = 4.2, -1.2
    g.add(block(gx - 0.8, gx + 0.8, gy - 1.2, gy + 1.2, 0.5, 1.7, paint))
    g.add(block(gx - 0.82, gx + 0.82, gy + 0.3, gy + 1.0, 1.0, 1.5, dark))
    g.add(frustum((gx, gy - 1.2, 0.6), (gx, gy - 2.4, 0.35), 0.05, 0.05, STEEL, n=4))
    for sx in (-1, 1):
        g.add(wheel((gx + sx * 0.95, gy, 0.42), 0.42, 0.25, wheels, n=8))
    g.add(block(1.25, gx - 0.8, -1.25, -1.17, 0.0, 0.05, RUBBER))
    return g


def fire_can_mount(paint=OLIVE, dark=OLIVE_DARK):
    """The antenna's turntable and the yoke that holds the dish (pivot at the turntable's
    centre, on the pedestal)."""
    g = Geo()
    g.add(frustum((0, 0, 0), (0, 0, 0.22), 0.5, 0.5, dark, n=10))
    g.add(block(-1.0, 1.0, -0.2, 0.2, 0.22, 0.38, paint))
    for sx in (-1, 1):
        g.add(block(sx * 0.95 - 0.07, sx * 0.95 + 0.07, -0.14, 0.14, 0.38, 1.2, paint))
    # The receiver box behind the dish.
    g.add(block(-0.3, 0.3, -0.75, -0.25, 0.22, 0.75, dark))
    return g


def fire_can_dish(paint=OLIVE, steel=STEEL, rim=1.0):
    """The 1.6 m paraboloid on its trunnions, facing +y (pivot at the trunnions), its feed horn
    out on the axis on a strut, and the counterweight behind; `rim` < 1 a dented, torn one."""
    g = Geo()
    radius, depth, n = 0.8, 0.34, 12
    rings = []
    for k in range(4):
        r = radius * (0.12 + 0.88 * k / 3)
        y = 0.16 - depth * (1 - (r / radius) ** 2)
        rr = r * (rim if k == 3 else 1.0)
        rings.append([(rr * math.cos(2 * math.pi * a / n), y, rr * math.sin(2 * math.pi * a / n)) for a in range(n)])
    for a, b in zip(rings, rings[1:]):
        for k in range(n):
            k1 = (k + 1) % n
            g.face2([a[k], a[k1], b[k1], b[k]], paint)
    g.face2(list(reversed(rings[0])), paint)
    # The trunnions out to the yoke, the hub behind the dish and the counterweight.
    g.add(frustum((-0.92, 0, 0), (0.92, 0, 0), 0.06, 0.06, steel, n=6))
    g.add(frustum((0, -0.18, 0), (0, -0.5, 0), 0.14, 0.12, steel, n=8))
    g.add(block(-0.18, 0.18, -0.75, -0.5, -0.18, 0.18, steel))
    # The feed: a strut from the vertex out to the horn at the focus.
    focus = 0.16 - depth + radius * radius / (4 * depth)
    g.add(frustum((0, -0.17, 0), (0, focus, 0), 0.025, 0.025, steel, n=4))
    g.add(frustum((0, focus - 0.06, 0), (0, focus + 0.04, 0), 0.05, 0.08, steel, n=6))
    return g


def fire_can():
    root, lod0, lod1 = levels(FIRE_CAN, 16000)
    intact = mesh_obj("aaa_153_lod0_s1v0", fire_can_van(), lod0)
    mount = part("aaa_153_lod0_s1v0_part1", fire_can_mount(), intact, (0, 1.2, 3.35), TURRET_SLOT, 0)
    part("aaa_153_lod0_s1v0_part2", fire_can_dish(), mount, (0, 0, 1.15), GUN_SLOT, 1)
    # The wreck: the van burnt out and settled on a burst tyre, the mount knocked askew and the
    # torn dish thrown down beside it.
    w = fire_can_van(BURNT, BURNT, BURNT).rotated_x(0.03).rotated_z(0.02)
    w.add(moved(fire_can_mount(BURNT, BURNT).recolour(BURNT).rotated_z(0.7), (0, 1.2, 3.3)))
    dish = fire_can_dish(BURNT, BURNT, 0.8).recolour(BURNT)
    w.add(moved(dish.rotated_x(1.25).rotated_z(2.2), (-2.6, 2.0, 0.55)))
    mesh_obj("aaa_153_lod0_s1v1", w, lod0)
    far(lod1, "aaa_153", [(-1.25, 1.25, -3.2, 3.2, 0.3, 3.1), (-0.9, 0.9, 0.9, 1.6, 3.1, 5.3), (3.4, 5.0, -2.4, 0.0, 0.2, 1.7)])


# ------------------------------------------------------------------------------- M48 Chaparral

# Contributed model (assets-src/blend/chaparral.blend, by JustMob): the M730 carrier with its
# cab in front, its two tracks, the launch station on the rear deck and the launch rails either
# side of it, modelled at about half size with the cab towards -y. Turned round and scaled to
# the M730's 6.06 m here. The four MIM-72 on the rails are the Sidewinder's flight model
# (stores.py), each drawn until it has left (slot 25, `erector_missiles`).
CHAPARRAL_BLEND = os.path.join(ROOT, "assets-src", "blend", "chaparral.blend")
CHAPARRAL_SCALE = 6.06 / 2.976
# Pivots in the contributed file's frame: the launch station's ring on the deck, the rails'
# trunnions.
CHAPARRAL_TURRET = (0.0, 0.399, 0.765)
CHAPARRAL_TRUNNION = (0.0, 0.366, 1.282)
# The missile mounts, one each side of the station outboard of its (fixed) side plates: an
# upright round plate on the trunnion (its inner and outer face from the centre line, its
# radius, m) carrying two launch rails, one above and one below the trunnion, the upper
# missile on top of its rail and the lower one hung under its own.
CHAPARRAL_PLATE = (0.99, 1.04, 0.34)
CHAPARRAL_RAIL = (1.09, 0.2)
# The missiles' centres from the trunnions (m, rails level and forward), in firing order: the
# upper pair, then the lower. `CHAPARRAL_*` in crates/stealth-sim/src/aaa.rs match these and
# the pivots (printed by `chaparral`).
CHAPARRAL_MISSILES = [(-1.09, 0.35, 0.33), (1.09, 0.35, 0.33), (-1.09, 0.35, -0.33), (1.09, 0.35, -0.33)]


def chaparral_parts(paint=NATO, dark=NATO_DARK, steel=STEEL, rubber=RUBBER, glass=GLASS):
    """The contributed carrier with its tracks, the launch station and the rails in metres, each
    about its pivot; then the station's place on the hull and the trunnions' on the station."""
    faces, metres = contributed_frame(
        CHAPARRAL_BLEND, ["M48 Chapparel", "Track Left", "Track Right", "Turret", "Launchers"],
        ["Track Left", "Track Right"], CHAPARRAL_SCALE)
    turret_at, trunnion_at = metres(CHAPARRAL_TURRET), metres(CHAPARRAL_TRUNNION)
    body = {172: paint, 175: dark, 235: steel, 239: steel, 11: glass}
    hull = mklib.painted(faces["M48 Chapparel"], body, metres)
    for n in ("Track Left", "Track Right"):
        hull.add(mklib.painted(faces[n], {239: rubber}, metres))
    # The file has the station in its travel position, turned to the rear: here it rests
    # facing ahead (the gunner's windows and the missiles' noses forward), so it is turned
    # half round about its ring.
    def about(p):
        return mklib.v3((-p[0], -p[1], p[2]))

    turret = mklib.painted(faces["Turret"], body, lambda p: about(metres(p) - turret_at))
    # The grey side plates are the station's own: they turn with it and do not pitch.
    turret.add(mklib.painted(faces["Launchers"], body, lambda p: about(metres(p) - turret_at)))
    return hull, turret, chaparral_mounts(steel, dark), turret_at, about(trunnion_at - turret_at)


def chaparral_mounts(steel=STEEL, dark=NATO_DARK):
    """The pitching missile mounts about the trunnions (see `CHAPARRAL_PLATE`): each side's
    axle through the side plate's hub, its round plate and its two launch rails."""
    inner, outer, r = CHAPARRAL_PLATE
    x, dz = CHAPARRAL_RAIL
    g = Geo()
    for s in (-1, 1):
        g.add(frustum((s * 0.8, 0, 0), (s * inner, 0, 0), 0.11, 0.11, steel, n=8))
        g.add(frustum((s * inner, 0, 0), (s * outer, 0, 0), r, r, dark, n=16))
        for z in (dz, -dz):
            x0, x1 = sorted((s * outer, s * (x + 0.05)))
            g.add(block(x0, x1, -0.75, 0.95, z - 0.045, z + 0.045, steel))
    return g


def chaparral():
    root, lod0, lod1 = levels(CHAPARRAL, 16000)
    hull, turret, rails, turret_at, trunnion = chaparral_parts()
    print("CHAPARRAL_TURRET", tuple(round(c, 3) for c in turret_at),
          "CHAPARRAL_TRUNNION", tuple(round(c, 3) for c in trunnion), "CHAPARRAL_MISSILES", CHAPARRAL_MISSILES)
    intact = mesh_obj("aaa_154_lod0_s1v0", hull, lod0)
    t = part("aaa_154_lod0_s1v0_part1", turret, intact, turret_at, TURRET_SLOT, 0)
    r = part("aaa_154_lod0_s1v0_part2", rails, t, trunnion, GUN_SLOT, 1)
    erector_missiles("aaa_154_lod0_s1v0_part2", r, stores.aim9(), CHAPARRAL_MISSILES)
    # The wreck: burnt out, the station knocked round, the bare rails drooping.
    hull, turret, rails, turret_at, trunnion = chaparral_parts(BURNT, BURNT, BURNT, BURNT, BURNT)
    w = hull
    top = turret.add(rails.rotated_x(-0.3).transformed(lambda p: p + trunnion))
    w.add(top.rotated_z(0.6).transformed(lambda p: p + turret_at + mklib.v3((0.1, 0.05, -0.05))))
    mesh_obj("aaa_154_lod0_s1v1", w, lod0)
    far(lod1, "aaa_154", [(-1.3, 1.3, -2.7, 3.36, 0.3, 1.58), (-1.25, 1.25, 1.7, 3.36, 1.58, 2.9),
                          (-0.95, 0.95, -1.9, 0.55, 1.58, 3.1)], NATO)


# --------------------------------------------------------------------------- SA-9 Gaskin (9P31)


def brdm2_hull(paint=OLIVE, dark=OLIVE_DARK, wheels=RUBBER):
    """The BRDM-2 scout car's boat hull, 5.75 x 2.35 m, on four wheels (the belly wheels
    stowed), the sloped nose with the driver's and commander's armoured windscreens, the engine
    deck on the rear."""
    g = mklib.tube([
        btr_section(-2.87, 0.7, 1.25, 1.62, 0.85, 1.12, 0.92),
        btr_section(-2.3, 0.45, 1.2, 1.72, 0.9, 1.17, 0.98),
        btr_section(1.0, 0.45, 1.2, 1.78, 0.9, 1.17, 0.98),
        btr_section(1.85, 0.5, 1.15, 1.78, 0.85, 1.15, 0.95),
        btr_section(2.87, 0.8, 0.95, 1.15, 0.5, 0.8, 0.6),
    ], paint)

    def side(sx):
        s = Geo()
        for y in (1.45, -1.6):
            s.add(wheel((sx * 1.0, y, 0.5), 0.5, 0.3, wheels, n=10))
            s.add(frustum((sx * 1.14, y, 0.5), (sx * 1.18, y, 0.5), 0.22, 0.2, STEEL if paint is OLIVE else paint, n=6))
        # The wheel arches, the side vision block, the stowed belly wheel's bulge.
        s.add(block(*x_span(sx, 1.1, 1.2), 1.0, 1.9, 0.85, 1.05, dark))
        s.add(block(*x_span(sx, 1.1, 1.2), -2.05, -1.15, 0.85, 1.05, dark))
        s.add(block(*x_span(sx, 1.05, 1.14), 0.4, 0.62, 1.45, 1.58, GLASS))
        return s

    g.add(both_sides(side))
    # The windscreens under their raised flaps, the engine deck's louvres.
    for sx in (-1, 1):
        g.add(block(*x_span(sx, 0.12, 0.75), 2.05, 2.1, 1.48, 1.68, GLASS))
        g.add(plate(*x_span(sx, 0.1, 0.78), (2.1, 1.7), (2.35, 1.98), 0.03, dark))
    g.add(block(-0.75, 0.75, -2.7, -1.5, 1.72, 1.76, dark))
    return g


def sa9_turret(paint=OLIVE, dark=OLIVE_DARK, glass=GLASS):
    """The 9P31's small turret (pivot at the ring's centre): the gunner's sighting window ahead,
    the launcher's trunnion arms either side."""
    g = frustum((0, 0, 0), (0, 0, 0.42), 0.62, 0.5, paint, n=10)
    g.add(block(-0.22, 0.22, 0.38, 0.6, 0.12, 0.36, paint))
    g.add(block(-0.16, 0.16, 0.6, 0.62, 0.18, 0.32, glass))
    for sx in (-1, 1):
        g.add(block(*x_span(sx, 0.4, 0.6), -0.18, 0.18, 0.2, 0.62, dark))
    return g


def canister_pair(sx, x, ys, zs, side, paint, cap):
    """Two launch canisters (square, `side` across) one above the other on side sx, running
    along y from ys[0] to ys[1] at the heights zs, their front caps dark."""
    g = Geo()
    h = side / 2
    for z in zs:
        g.add(block(*x_span(sx, x - h, x + h), ys[0], ys[1], z - h, z + h, paint))
        g.add(block(*x_span(sx, x - h + 0.03, x + h - 0.03), ys[1], ys[1] + 0.02, z - h + 0.03, z + h - 0.03, cap))
        g.add(block(*x_span(sx, x - h + 0.03, x + h - 0.03), ys[0] - 0.02, ys[0], z - h + 0.03, z + h - 0.03, cap))
    return g


def sa9_launcher(paint=OLIVE, dark=OLIVE_DARK):
    """The four Strela-1 canisters, two a side one above the other, on the cross beam through the
    turret's arms (pivot at the trunnions)."""
    g = Geo()
    g.add(frustum((-0.95, 0, 0), (0.95, 0, 0), 0.06, 0.06, STEEL if paint is OLIVE else paint, n=6))
    for sx in (-1, 1):
        g.add(canister_pair(sx, 0.85, (-0.85, 0.95), (-0.13, 0.15), 0.26, paint, dark))
        g.add(block(*x_span(sx, 0.68, 1.02), -0.2, 0.2, -0.3, 0.32, dark))
    return g


def sa9():
    root, lod0, lod1 = levels(SA9, 16000)
    ring = (0, -0.2, 1.76)
    intact = mesh_obj("aaa_155_lod0_s1v0", brdm2_hull(), lod0)
    t = part("aaa_155_lod0_s1v0_part1", sa9_turret(), intact, ring, TURRET_SLOT, 0)
    part("aaa_155_lod0_s1v0_part2", sa9_launcher(), t, (0, 0.0, 0.45), GUN_SLOT, 1)
    # The wreck: burnt out on its rims, the launcher torn off and lying beside it.
    w = brdm2_hull(BURNT, BURNT, BURNT).recolour(BURNT)
    w.add(frustum((0, -0.2, 1.76), (0, -0.2, 1.79), 0.55, 0.55, HOLE, n=10))
    w.add(sa9_turret(BURNT, BURNT, BURNT).recolour(BURNT).rotated_z(0.7).transformed(lambda p: p + mklib.v3(ring)))
    w.add(on_ground(sa9_launcher(BURNT, BURNT).recolour(BURNT).rotated_z(1.2), -1.9, -0.4))
    mesh_obj("aaa_155_lod0_s1v1", w.rotated_x(-0.02), lod0)
    far(lod1, "aaa_155", [(-1.17, 1.17, -2.87, 2.87, 0.1, 1.78), (-1.05, 1.05, -1.1, 0.8, 1.9, 2.5)])


# -------------------------------------------------------------------------- SA-13 Gopher (9A35)


def mtlb_hull(paint=OLIVE, dark=OLIVE_DARK, wheels=RUBBER, steel=STEEL):
    """The MT-LB's low flat hull, 6.45 x 2.85 m: six road wheels a side and no return rollers,
    the sloped nose, the cab's two windows up front, the roof hatches."""
    g = Geo()
    g.add(mklib.side_prism([(-3.22, 0.45), (2.65, 0.45), (3.22, 0.98), (-3.22, 0.98)], -1.05, 1.05, paint))
    g.add(mklib.side_prism([(-3.22, 0.95), (3.22, 0.95), (3.22, 1.2), (2.45, 1.6), (-3.22, 1.6)], -1.42, 1.42, paint))

    def side(sx):
        s = Geo()
        s.add(running_gear(sx * 1.2, 0.36, [2.05 - k * 0.8 for k in range(6)], 0.28, (2.75, 0.68, 0.28),
                           (-2.85, 0.55, 0.3), dark, track=wheels, hub=steel))
        # The thin track guards along the hull's lower edge.
        s.add(block(*x_span(sx, 1.36, 1.42), -3.0, 2.6, 0.88, 0.95, dark))
        return s

    g.add(both_sides(side))
    # The cab's windows in the sloped front, the driver's and commander's hatches, the stern
    # doors, the front towing eyes.
    for sx in (-1, 1):
        g.add(block(*x_span(sx, 0.25, 0.95), 2.78, 2.84, 1.32, 1.46, GLASS))
        g.add(frustum((sx * 0.6, 2.0, 1.6), (sx * 0.6, 2.0, 1.68), 0.3, 0.28, dark, n=8))
        g.add(block(*x_span(sx, 0.15, 0.9), -3.26, -3.22, 0.55, 1.45, dark))
    g.add(block(-1.2, 1.2, 0.9, 1.3, 1.6, 1.64, dark))
    return g


def sa13_turret(paint=OLIVE, dark=OLIVE_DARK, glass=GLASS):
    """The 9A35's turret (pivot at the ring's centre): a squat box with the gunner's window
    ahead and the trunnion arms either side."""
    g = Geo()
    g.add(block(-0.65, 0.65, -0.7, 0.55, 0.0, 0.55, paint, taper=0.08))
    g.add(block(-0.3, 0.3, 0.55, 0.58, 0.22, 0.45, glass))
    g.add(frustum((0.25, -0.25, 0.55), (0.25, -0.25, 0.62), 0.24, 0.22, dark, n=8))
    for sx in (-1, 1):
        g.add(block(*x_span(sx, 0.6, 0.78), -0.22, 0.22, 0.15, 0.75, dark))
    return g


def sa13_launcher(paint=OLIVE, dark=OLIVE_DARK, steel=STEEL):
    """The four Strela-10 launch boxes, two a side one above the other, on the cross beam, with
    the range-only radar's small dish over the beam's middle (pivot at the trunnions)."""
    g = Geo()
    g.add(frustum((-1.3, 0, 0), (1.3, 0, 0), 0.07, 0.07, steel, n=6))
    for sx in (-1, 1):
        g.add(canister_pair(sx, 1.07, (-1.05, 1.15), (-0.2, 0.2), 0.36, paint, dark))
        g.add(block(*x_span(sx, 0.85, 1.3), -0.25, 0.25, -0.42, 0.44, dark))
    # The Snap Shot range finder: a small dish on its post.
    g.add(block(-0.04, 0.04, -0.04, 0.04, 0.0, 0.45, steel))
    g.add(frustum((0, 0.05, 0.62), (0, 0.18, 0.62), 0.2, 0.08, dark, n=10))
    return g


def sa13():
    root, lod0, lod1 = levels(SA13, 16000)
    ring = (0, -0.9, 1.6)
    intact = mesh_obj("aaa_156_lod0_s1v0", mtlb_hull(), lod0)
    t = part("aaa_156_lod0_s1v0_part1", sa13_turret(), intact, ring, TURRET_SLOT, 0)
    part("aaa_156_lod0_s1v0_part2", sa13_launcher(), t, (0, 0.0, 0.5), GUN_SLOT, 1)
    # The wreck: burnt out, the turret knocked round, the launch boxes drooping.
    w = mtlb_hull().recolour(BURNT)
    top = sa13_turret(BURNT, BURNT, BURNT).add(
        sa13_launcher(BURNT, BURNT, BURNT).rotated_x(-0.35).transformed(lambda p: p + mklib.v3((0, 0, 0.5))))
    w.add(top.recolour(BURNT).rotated_z(0.8).transformed(lambda p: p + mklib.v3(ring) + mklib.v3((0.1, 0.05, -0.05))))
    mesh_obj("aaa_156_lod0_s1v1", w, lod0)
    far(lod1, "aaa_156", [(-1.42, 1.42, -3.22, 3.22, 0.1, 1.6), (-1.3, 1.3, -2.0, 0.3, 1.6, 2.7)])


def era_units():
    """The eras' units (models 144 to 154) and the towns' infrared SAM vehicles (155, 156)."""
    ks19()
    m163()
    hawk_launcher()
    hawk_radar()
    t55()
    btr60()
    t72()
    m48()
    m113()
    fire_can()
    chaparral()
    sa9()
    sa13()


def levels(index, near, far_level=True):
    """The root, its detailed level (within `near` model units) and a far level (boxes)."""
    name = "aaa_%03d" % index
    root = empty(name)
    root["attr"] = 0x01
    dists = [near, 32769] if far_level else [near]
    root["lod_dists"] = dists
    lod0 = empty(name + "_lod0", root)
    lod0["max_dist"] = near
    lod0["radius"] = int(8 * K)
    lod1 = None
    if far_level:
        lod1 = empty(name + "_lod1", root)
        lod1["max_dist"] = 32769
        lod1["radius"] = int(8 * K)
    return root, lod0, lod1


def far(lod, name, boxes, colour=OLIVE):
    """Far level: a few boxes, olive (or `colour`), and black once destroyed."""
    for variant, paint in (("s1v0", colour), ("s1v1", BURNT)):
        g = Geo()
        for b in boxes:
            g.add(block(*b, paint))
        mesh_obj("%s_lod1_%s" % (name, variant), g, lod)


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_central_europe.ron"))
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    zsu()
    s60()
    manpads()
    patriot_launcher()
    patriot_radar()
    gepard()
    drone_center()
    t90()
    leopard2()
    bradley()
    bmp2()
    nasams_launcher()
    nasams_radar()
    position()
    shooter()
    phalanx()
    usv()
    submarine()
    paratrooper()
    iskander_tel()
    fp7_launcher()
    flamingo_launcher()
    civ_truck()
    army_truck()
    technical()
    zsu572()
    phalanx_deck()
    deflector()
    facilities.build_all(levels, mesh_obj, far, K)
    era_units()
    bpy.ops.export_scene.gltf(
        filepath=out, export_format="GLB", export_extras=True, export_yup=True, export_texcoords=False,
        export_normals=False, export_materials="EXPORT", use_visible=False, export_animations=False,
        use_mesh_edges=True, use_mesh_vertices=True,
    )


if __name__ == "__main__":
    main()
