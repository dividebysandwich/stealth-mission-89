"""Builds the missions' special targets (assets/mission/missions.ron `model`) into their master,
and saves it:

    blender -b --python-exit-code 1 --python tools/models/special_targets.py [-- 002 009 ...]

then export the master to a temporary file and splice the changed models into the shipped file
(tools/models/export.py, tools/models/splice_model.py).

- 002 the nuclear plant: two domed reactors, the turbine hall, a cooling tower, the switchyard.
- 003 the Kuznetsov: the ski-jump carrier, its bow south as the North Cape's carriers. At the
  game's carrier size (stealth_sim::catapult `WU_PER_M`, `DECK_WU`), not the real one, so its deck
  is the one the simulation flies from.
- 004 the tank farm; 009 the refinery; 008 the armed oil rig, 013 the same unarmed (Desert
  Storm's rigs); 010 the palace (Desert Storm's in Baghdad).
- 014 the armed rig on land, a drilling site (Libya's rigs stand in the desert).
- 005 a stealth fighter prototype on the ramp; 006 an An-72 with odd antennas, unloading.
- 007 an Osa missile boat; 032 a Tarantul corvette.
- 011 the training camp, 012 the same in the desert theaters' sand (`special_model` in
  src/world.rs). The ballistic missile launcher, 035 and 036, is ss_missile.py's.

Levels and states as sam_sites.py's; model space x east, y north, z up, built in metres. All are
drawn at this size whatever level their tile object is on (`tile_model_scale` in src/models.rs).
"""

import math
import os
import random
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import aircraft  # noqa: E402
import facilities as fac  # noqa: E402
import glbio  # noqa: E402
import mklib  # noqa: E402
import sam_sites as sam  # noqa: E402
import sites  # noqa: E402
from facilities import flat, moved, truck, windows_x, windows_y  # noqa: E402
from mklib import Geo, Ramp, block, frustum, hexa, loft, tube, v3, wheel, wing  # noqa: E402

FILE = "special_targets"
ATTR = 162  # a target with a wreck of its own (0x20)
SITE = (2048, 16384, 32769)  # buildings and ships: switch distances
SMALL = (1024, 4096, 32769)  # aircraft, boats

WHITE = Ramp(0xE0, 0xE5)
WALL = Ramp(0xE2, 0xE8)
CONCRETE = Ramp(0xE3, 0xEA)
ROOF = Ramp(0xE6, 0xEC)
DARK = Ramp(0xEB, 0xEF)
STEEL = Ramp(0xE9, 0xEE)
PIPE = Ramp(0xE1, 0xE8)
BURNT = Ramp(0xEC, 0xEF)
RED = Ramp(216, 221)
YELLOW = Ramp(201, 205)
STONE = Ramp(193, 195)
GOLD = Ramp(202, 205)
LAWN = 170  # (the desert palettes turn the grass greens to sand)
HULL = Ramp(229, 236)
DECK_RED = Ramp(219, 223)
CANVAS = Ramp(162, 167)
PAD, ASPHALT, SAND_GROUND, EARTH = 0xE6, 0xEB, 0xC2, 0xA6
GLASS = 0x9A
RED_LAMP, WHITE_LAMP, GREEN_LAMP = sam.RED_LIGHT, sam.WHITE_LIGHT, 0x93


def site(pad, intact, wreck, hull, lights, lines=None):
    return {"ground": pad, "lines": lines or Geo(), "intact": intact, "destroyed": wreck, "hull": hull, "lights": lights}


def dome(cx, cy, z, r, paint, n=16, m=5, squash=1.0):
    rings = [[(cx + r * math.cos(b) * math.cos(2 * math.pi * k / n), cy + r * math.cos(b) * math.sin(2 * math.pi * k / n),
               z + r * squash * math.sin(b)) for k in range(n)] for b in (math.pi / 2 * i / m for i in range(m))]
    g = tube(rings, paint, cap0=False, cap1=False)
    top = (cx, cy, z + r * squash)
    for a, b in zip(rings[-1], rings[-1][1:] + rings[-1][:1]):
        g.face([a, b, top], paint, (cx, cy, z))
    return g


def under(cx, cy, z, r, paint, n=16, m=5, squash=1.0):
    """The lower half of a ball: a dome upside down."""
    return fac.flipped(dome(cx, cy, 0, r, paint, n, m, squash).transformed(lambda p: v3((p.x, p.y, z - p.z))))


def drum(cx, cy, r, z0, z1, paint, n=16, caps=True):
    return frustum((cx, cy, z0), (cx, cy, z1), r, r, paint, n=n, caps=caps)


def scorched(*a):
    """Scorch marks and fires, over the yard's painted patches."""
    return moved(fac.scorched(*a), (0, 0, 0.06))


def fence(g, x0, x1, y0, y1, h=2.4, step=8.0, c=0xEB):
    """A wire fence as lines."""
    pts = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)]
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        for z in (h * 0.5, h):
            g.line((ax, ay, z), (bx, by, z), c)
        n = int(math.hypot(bx - ax, by - ay) / step)
        for k in range(n):
            x, y = ax + (bx - ax) * k / n, ay + (by - ay) * k / n
            g.line((x, y, 0), (x, y, h), c)
    return g


def lattice_tower(cx, cy, z0, z1, w0, w1, paint, bays=6, bar=0.35):
    """A square lattice tower of real struts (a derrick, a flare)."""
    g = Geo()
    def at(k, sx, sy):
        t = k / bays
        w = (w0 + (w1 - w0) * t) / 2
        return (cx + sx * w, cy + sy * w, z0 + (z1 - z0) * t)
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    for c in corners:
        g.add(sam.beam(at(0, *c), at(bays, *c), bar * 1.4, paint))
    for k in range(bays):
        for i in range(4):
            a, b = corners[i], corners[(i + 1) % 4]
            g.add(sam.beam(at(k + 1, *a), at(k + 1, *b), bar, paint, n=3))
            p, q = (a, b) if k % 2 else (b, a)
            g.add(sam.beam(at(k, *p), at(k + 1, *q), bar, paint, n=3))
    return g


def from_glb(path, name, state=None):
    """The finest level of a shipped model in metres (aircraft units), the parts its `state`
    shows, without lines and lights."""
    state = state or {}
    doc, blob = glbio.read(path)
    nodes, g = doc["nodes"], Geo()
    index = next(i for i, n in enumerate(nodes) if n["name"] == name)

    def accessor(i):
        import struct
        a = doc["accessors"][i]
        v = doc["bufferViews"][a["bufferView"]]
        off = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        kind = {5121: ("B", 1), 5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}[a["componentType"]]
        n = {"SCALAR": 1, "VEC3": 3}[a["type"]]
        stride = v.get("byteStride") or kind[1] * n
        return [struct.unpack_from("<%d%s" % (n, kind[0]), blob, off + k * stride) for k in range(a["count"])]

    def walk(i, at):
        n = nodes[i]
        if "_lod" in n["name"] and "_lod0" not in n["name"]:
            return
        if any(state.get(s, 0) != v for s, v in (n.get("extras") or {}).get("conds", [])):
            return
        t = n.get("translation", (0, 0, 0))
        at = [a + b for a, b in zip(at, t)]
        if "mesh" in n:
            for p in doc["meshes"][n["mesh"]]["primitives"]:
                if p.get("mode", 4) != 4:
                    continue
                pos = [v3(((q[0] + at[0]), -(q[2] + at[2]), (q[1] + at[1]))) / aircraft.K for q in accessor(p["attributes"]["POSITION"])]
                idx = [k[0] for k in accessor(p["indices"])] if "indices" in p else range(len(pos))
                c = int(doc["materials"][p["material"]]["name"][4:7])
                for k in range(0, len(idx), 3):
                    g.faces.append(([pos[j] for j in idx[k:k + 3]], c))
        for c in n.get("children", []):
            walk(c, at)

    walk(index, [0, 0, 0])
    return g


def star(cx, cy, z, r, c=218):
    pts = []
    for k in range(10):
        a = math.pi / 2 + math.pi * k / 5
        rr = r if k % 2 == 0 else r * 0.4
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a), z))
    g = Geo()
    for k in range(0, 10, 2):
        g.face([pts[k - 1], pts[k], pts[(k + 1) % 10], (cx, cy, z)], c)
    return g


def upright(g):
    """Every flat face up (the painted markings)."""
    out = Geo()
    out.faces = [(p if mklib.normal(p).z > 0 else p[::-1], c) for p, c in g.faces]
    return out


# ------------------------------------------------------------------------------- buildings


def nuclear():
    rng = random.Random(2)
    pad = flat(-95, 95, -72, 72, 0.05, PAD)
    pad.add(flat(-95, 95, -30, -22, 0.08, ASPHALT)).add(flat(48, 88, -66, -34, 0.08, 0xE8))
    g, w = Geo(), Geo()
    lights = {RED_LAMP: [], WHITE_LAMP: []}
    for k, x in enumerate((-22, 26)):
        g.add(drum(x, 34, 15, 0, 28, WHITE, 20, caps=False)).add(dome(x, 34, 28, 15, WHITE, 20, squash=0.8))
        g.add(drum(x, 34, 15.5, 26.5, 28.2, STEEL, 20))
        g.add(block(x - 17, x + 17, 8, 21, 0, 15, WALL)).add(block(x - 17.4, x + 17.4, 7.6, 21.4, 15, 15.7, ROOF))
        g.add(windows_x(x - 16, x + 16, 8, 9, 12, 8, -1))
        g.add(drum(x + 19, 26, 1.4, 0, 52, CONCRETE, 10)).add(drum(x + 19, 26, 1.5, 44, 48, RED, 10))
        lights[RED_LAMP] += [(x + 19, 26, 52.6), (x, 34, 40.6)]
        # Wrecked: the first dome holed and burning, the other shell cracked open lower.
        w.add(drum(x, 34, 15, 0, 20 - 7 * k, BURNT, 20, caps=False)).add(fac.disc(x, 34, 14.6, 5.0, fac.SCORCH, 20))
        w.add(fac.flipped(drum(x, 34, 14.4, 5, 20 - 7 * k, BURNT, 20, caps=False)))
        w.add(fac.blob(x, 34, 8, 5.2, fac.FIRE, rng)).add(fac.ruin(x - 17, x + 17, 8, 21, 15, rng))
    w.add(fac.stack(45, 26, 1.4, 30, BURNT))
    # The turbine hall across both, its gabled roof; the control building.
    g.add(block(-46, 44, -14, 7, 0, 17, CONCRETE)).add(tube([[(x, -14, 17), (x, 7, 17), (x, -3.5, 21)] for x in (-46, 44)], ROOF))
    g.add(windows_x(-44, 42, -14, 9, 14, 18, -1)).add(block(46, 62, -14, 6, 0, 12, WALL)).add(windows_y(-12, 4, 62, 7, 10, 5, 1))
    w.add(fac.ruin(-46, 44, -14, 7, 17, rng)).add(fac.ruin(46, 62, -14, 6, 12, rng))
    # The cooling tower, the switchyard.
    g.add(fac.hyperboloid(-68, -8, 21, 13, 14.5, 62, CONCRETE, 20))
    w.add(fac.hyperboloid(-68, -8, 21, 16, 15, 34, BURNT, 20))
    lights[RED_LAMP] += [(-54, -8, 62.6), (-82, -8, 62.6)]
    for x in (54, 64, 74, 84):
        g.add(block(x - 2.5, x + 2.5, -52, -46, 0, 4, fac.OLIVE)).add(block(x - 1, x + 1, -51, -47, 4, 6, STEEL))
        w.add(block(x - 2.5, x + 2.5, -52, -46, 0, 2.5, BURNT))
        for y in (-64, -36):
            g.add(block(x - 0.25, x + 0.25, y - 0.25, y + 0.25, 0, 11, STEEL))
        g.add(block(x - 0.2, x + 0.2, -64, -36, 10.6, 11, STEEL))
    g.add(block(-12, 14, -52, -40, 0, 9, WALL)).add(block(-12.3, 14.3, -52.3, -39.7, 9, 9.5, ROOF))
    g.add(windows_x(-11, 13, -52, 2, 3.8, 8, -1)).add(windows_x(-11, 13, -52, 5.5, 7.3, 8, -1))
    w.add(fac.ruin(-12, 14, -52, -40, 9, rng)).add(scorched(-60, 60, -45, 50, rng, 12, 3))
    lights[WHITE_LAMP] += [(x, -30, 7) for x in range(-80, 90, 20)]
    hull = drum(-22, 34, 15, 0, 40, WHITE).add(drum(26, 34, 15, 0, 40, WHITE)).add(block(-46, 44, -14, 7, 0, 17, WALL))
    return site(pad, g, w, hull, lights, fence(Geo(), -94, 94, -71, 71))


def storage_tank(cx, cy, r, h, band=None):
    g = drum(cx, cy, r, 0, h, WHITE, 18, caps=False).add(frustum((cx, cy, h), (cx, cy, h + r * 0.16), r, 0.4, WHITE, n=18))
    if band:
        g.add(drum(cx, cy, r + 0.06, h - 2.4, h - 0.9, band, 18, caps=False))
    # The stair up its side, in steps.
    for k in range(8):
        a, b = 0.6 + k * 0.17, 0.6 + (k + 1) * 0.17
        p = lambda t, rr, z: (cx + rr * math.cos(t), cy + rr * math.sin(t), z)  # noqa: E731
        z = h * (k + 1) / 8
        g.face2([p(a, r, z - h / 8), p(a, r + 0.9, z - h / 8), p(b, r + 0.9, z), p(b, r, z)], STEEL)
    return g


def burnt_tank(cx, cy, r, h, rng):
    g = drum(cx, cy, r, 0, h * rng.uniform(0.35, 0.55), BURNT, 18, caps=False)
    g.add(fac.flipped(drum(cx, cy, r - 0.3, 0.9, h * 0.35, BURNT, 18, caps=False)))
    return g.add(fac.disc(cx, cy, r - 0.3, 0.9, fac.SCORCH, 18)).add(fac.blob(cx, cy, r * 0.5, 1.1, fac.FIRE, rng, n=8))


def tank_farm():
    rng = random.Random(4)
    pad = flat(-40, 40, -36, 36, 0.05, 0xE7).add(flat(-40, 40, -36, -26, 0.08, ASPHALT))
    g, w = Geo(), Geo()
    for cx, cy, r, h in ((-23, 17, 11, 12), (5, 17, 11, 12), (-25, -10, 8, 9)):
        g.add(storage_tank(cx, cy, r, h, RED)).add(fac.ring_bund(cx, cy, r + 2.6, 1.4, CONCRETE))
        w.add(burnt_tank(cx, cy, r, h, rng)).add(fac.ring_bund(cx, cy, r + 2.6, 1.4, BURNT))
    # Pressure tanks lying on their saddles, the pump house, the pipes between.
    for x in (23, 28.5, 34):
        bullet = loft([(6, 3, 0.5, 0.5), (7.5, 3, 2, 2), (27, 3, 2, 2), (28.5, 3, 0.5, 0.5)], WHITE, n=10, x=x)
        for y in (11, 23):
            bullet.add(block(x - 1.6, x + 1.6, y - 0.4, y + 0.4, 0, 1.6, CONCRETE))
        g.add(bullet)
        w.add(sam.wreck_of(moved(bullet, (-x, 0, 0)), 2, 6, 0.6).transformed(lambda p, x=x: p + v3((x, 0, 0))))
    g.add(block(-8, 4, -16, -8, 0, 4.5, WALL)).add(block(-8.3, 4.3, -16.3, -7.7, 4.5, 4.9, ROOF))
    g.add(windows_x(-7, 3, -16, 2, 3.4, 4, -1))
    w.add(fac.ruin(-8, 4, -16, -8, 4.5, rng))
    for y in (1.2, 2.2):
        g.add(block(-34, 36, y - 0.25, y + 0.25, 1.6, 2.1, PIPE))
    for x in range(-32, 37, 8):
        g.add(block(x - 0.2, x + 0.2, 0.8, 2.6, 0, 1.6, STEEL))
    # The loading gantry over the road with a road tanker under it.
    g.add(block(14, 32, -34, -28, 6, 6.6, RED))
    for x in (14.5, 31.5):
        g.add(block(x - 0.3, x + 0.3, -34, -28, 0, 6, STEEL))
    tanker = sites.ural(fac.OLIVE, burnt=True).add(frustum((0, -3.6, 2.15), (0, 0.6, 2.15), 0.95, 0.95, WHITE, n=10))
    g.add(sam.turned(tanker, 90, (23, -31, 0))).add(sam.turned(tanker, 90, (-6, -31, 0)))
    w.add(sam.turned(sam.wreck_of(tanker), 80, (23, -31, 0))).add(sam.turned(sam.wreck_of(tanker), 105, (-6, -31, 0)))
    w.add(block(14, 32, -34, -28, 0, 1.2, BURNT)).add(scorched(-34, 34, -30, 30, rng, 9, 2))
    lights = {WHITE_LAMP: [(14.5, -28, 7), (31.5, -28, 7), (-2, -16.5, 5.2)], RED_LAMP: [(-23, 17, 14.4), (5, 17, 14.4)]}
    hull = drum(-23, 17, 11, 0, 13, WHITE).add(drum(5, 17, 11, 0, 13, WHITE)).add(drum(-25, -10, 8, 0, 10, WHITE))
    return site(pad, g, w, hull, lights, fence(Geo(), -39.5, 39.5, -35.5, 35.5))


def refinery():
    rng = random.Random(9)
    pad = flat(-100, 100, -75, 75, 0.05, PAD).add(flat(-100, 100, -12, -4, 0.08, ASPHALT)).add(flat(-14, -6, -75, 75, 0.08, ASPHALT))
    g, w = Geo(), Geo()
    lights = {RED_LAMP: [], WHITE_LAMP: []}
    # The columns with their platforms, in the unit east of the road.
    for x, y, r, h in ((8, 50, 3.4, 52), (22, 52, 2.4, 40), (33, 48, 2.8, 46), (45, 52, 1.8, 34), (55, 49, 2.2, 28)):
        g.add(drum(x, y, r, 0, h, PIPE, 12)).add(dome(x, y, h, r, PIPE, 12, 3))
        for z in range(9, int(h), 9):
            g.add(drum(x, y, r + 1.3, z, z + 0.4, STEEL, 10))
            lights[WHITE_LAMP].append((x + r + 1.3, y, z + 1.4))
            lights[WHITE_LAMP].append((x, y - r - 1.3, z + 1.4))
        g.add(sam.beam((x + r + 0.5, y, 0), (x + r + 0.5, y, h + 1), 0.6, STEEL))
        lights[RED_LAMP].append((x, y, h + r + 0.6))
    w.add(fac.fallen_stack(8, 48, 3.4, 44, math.radians(200))).add(drum(22, 52, 2.4, 0, 22, BURNT, 12)).add(drum(33, 48, 2.8, 0, 12, BURNT, 12))
    w.add(fac.fallen_stack(45, 48, 1.8, 30, math.radians(140))).add(drum(55, 49, 2.2, 0, 25, BURNT, 12))
    # The process structure: open decks full of vessels, the furnaces with their stacks.
    for z in (6, 12, 18):
        g.add(block(4, 60, 26, 38, z, z + 0.5, STEEL))
        for x in range(9, 58, 9):
            g.add(frustum((x, 28, z + 2.2), (x, 36, z + 2.2), 1.6, 1.6, PIPE if x % 2 else RED, n=8))
    for x in range(4, 61, 8):
        for y in (26, 38):
            g.add(block(x - 0.3, x + 0.3, y - 0.3, y + 0.3, 0, 22, STEEL))
    for x in (68, 82):
        g.add(block(x - 5, x + 5, 30, 46, 3, 14, RED)).add(hexa([(x - 5, 30, 14), (x + 5, 30, 14), (x + 5, 46, 14), (x - 5, 46, 14),
                                                                 (x - 1.5, 36, 19), (x + 1.5, 36, 19), (x + 1.5, 40, 19), (x - 1.5, 40, 19)], STEEL))
        g.add(block(x - 4.5, x + 4.5, 30.5, 45.5, 0, 3, DARK)).add(drum(x, 38, 1.6, 19, 44, CONCRETE, 10))
        lights[RED_LAMP].append((x, 38, 44.6))
        w.add(fac.ruin(x - 5, x + 5, 30, 46, 14, rng))
    w.add(fac.ruin(4, 60, 26, 38, 18, rng))
    # Pipe racks along the road and across it.
    for z in (5, 6.4):
        for y in (4, 5.4, 6.8, 8.2):
            g.add(block(-92, 92, y - 0.35, y + 0.35, z, z + 0.7, PIPE if (y + z) % 2 > 1 else STEEL))
        for x in (14, 15.4, 16.8):
            g.add(block(x - 0.3, x + 0.3, 6, 27, z + 1.5, z + 2.1, PIPE))
    for x in range(-90, 93, 12):
        g.add(block(x - 0.3, x + 0.3, 3, 3.6, 0, 7.4, STEEL)).add(block(x - 0.3, x + 0.3, 8.6, 9.2, 0, 7.4, STEEL)).add(block(x - 0.3, x + 0.3, 3, 9.2, 4.6, 5, STEEL))
        lights[WHITE_LAMP].append((x, 3, 8))
    w.add(fac.rubble(-90, 90, 2, 10, 1.6, rng, 40, BURNT))
    # Storage tanks in their bunds, gas spheres on legs.
    for cx, cy, r, h in ((-80, 54, 12, 13), (-50, 54, 12, 13), (-80, 25, 9, 11), (-54, 25, 9, 11), (-30, 28, 7, 10)):
        g.add(storage_tank(cx, cy, r, h)).add(fac.ring_bund(cx, cy, r + 2.2, 1.4, CONCRETE))
        w.add(burnt_tank(cx, cy, r, h, rng))
    for cx in (12, 32, 52):
        g.add(dome(cx, -34, 9, 7, WHITE, 14, 4)).add(under(cx, -34, 9, 7, WHITE, 14, 4))
        for k in range(8):
            a = math.pi * k / 4
            x, y = cx + 6.4 * math.cos(a), -34 + 6.4 * math.sin(a)
            g.add(sam.beam((x, y, 0), (x, y, 9), 0.5, STEEL))
        w.add(fac.rubble(cx - 7, cx + 7, -41, -27, 3, rng, 12, BURNT)).add(fac.blob(cx, -34, 6, 0.4, fac.FIRE, rng))
    # The flare, burning at its top; the control building, workshops.
    g.add(lattice_tower(84, -55, 0, 58, 7, 1.6, STEEL, 9)).add(drum(84, -55, 0.5, 0, 61, PIPE, 6))
    g.add(loft([(0, 0, 0.7, 0.7), (2.5, 0.4, 1.7, 1.5), (6, 1.4, 1.1, 1.0), (10, 2.8, 0.1, 0.1)], 0x0D, n=6).rotated_x(math.radians(60)).scaled(1, (84, -55, 61)))
    w.add(fac.fallen_stack(84, -52, 1.2, 50, math.radians(-80)))
    lights[RED_LAMP].append((84, -55, 60))
    g.add(block(-80, -40, -44, -28, 0, 9, WALL)).add(block(-80.4, -39.6, -44.4, -27.6, 9, 9.6, ROOF))
    g.add(windows_x(-79, -41, -44, 2, 3.8, 12, -1)).add(windows_x(-79, -41, -44, 5.4, 7.2, 12, -1))
    g.add(fac.sawtooth(-88, -30, -70, -54, 7, 2, 3))
    w.add(fac.ruin(-80, -40, -44, -28, 9, rng)).add(fac.ruin(-88, -30, -70, -54, 7, rng)).add(scorched(-85, 85, -65, 60, rng, 18, 4))
    for k in range(3):
        g.add(sam.turned(truck(WHITE), 90, (20 + k * 12, -8, 0)))
    hull = block(4, 60, 26, 53, 0, 30, WALL).add(drum(-80, 54, 12, 0, 13, WHITE)).add(drum(-50, 54, 12, 0, 13, WHITE))
    return site(pad, g, w, hull, lights, fence(Geo(), -99, 99, -74, 74))


def palm(x, y, h, rng):
    g = frustum((x, y, 0), (x + rng.uniform(-.8, .8), y, h), 0.35, 0.22, Ramp(205, 207), n=5)
    top = v3((x, y, h))
    a0 = rng.uniform(0, 1)
    for k in range(7):
        a = a0 + 2 * math.pi * k / 7
        d, s = v3((math.cos(a), math.sin(a), 0)), v3((-math.sin(a), math.cos(a), 0))
        mid = top + d * 1.8 + v3((0, 0, 0.6))
        tip = top + d * 3.8 - v3((0, 0, 1.0))
        g.face2([top, mid + s * 0.6, tip, mid - s * 0.6], Ramp(168, 172))
    return g


def palace():
    rng = random.Random(10)
    pad = flat(-122, 122, -122, 122, 0.05, 0xC3)
    pad.add(flat(-9, 9, -122, -20, 0.08, 0xE4)).add(flat(-70, 70, -34, -20, 0.08, 0xE4))
    for x0, x1 in ((-100, -16), (16, 100)):
        pad.add(flat(x0, x1, -105, -42, 0.08, LAWN))
    pad.add(flat(-100, 100, 62, 108, 0.08, LAWN))
    pad.add(flat(-5, 5, -98, -46, 0.12, 244))
    g, w = Geo(), Geo()
    # The wall round the grounds, its corner towers and the gatehouse to the south.
    for x0, x1, y0, y1 in ((-120, 120, 118, 120), (-120, -118, -120, 120), (118, 120, -120, 120), (-120, -14, -120, -118), (14, 120, -120, -118)):
        g.add(block(x0, x1, y0, y1, 0, 5, STONE))
        w.add(block(x0, x1, y0, y1, 0, 4, STONE))
    for x in (-119, 119):
        for y in (-119, 119):
            g.add(block(x - 4, x + 4, y - 4, y + 4, 0, 10, STONE)).add(dome(x, y, 10, 3.4, GOLD, 10, 3))
            w.add(block(x - 4, x + 4, y - 4, y + 4, 0, 6, BURNT))
    for x in (-11, 11):
        g.add(block(x - 4, x + 4, -124, -114, 0, 14, STONE)).add(dome(x, -119, 14, 3.4, GOLD, 10, 3))
    g.add(block(-7, 7, -122, -116, 9, 13, STONE))
    w.add(fac.ruin(-15, 15, -124, -114, 12, rng))
    # The main building: a columned front, two wings, the great dome on its drum.
    g.add(block(-32, 32, 0, 42, 0, 17, STONE)).add(block(-33, 33, -1, 43, 17, 18.4, WHITE))
    g.add(block(-20, 20, -11, 0, 14, 17.5, WHITE)).add(block(-21, 21, -14, 0, 0, 1.2, WHITE)).add(block(-23, 23, -17, 0, 0, 0.6, WHITE))
    for k in range(8):
        g.add(drum(-18.2 + k * 5.2, -9.5, 0.9, 1.2, 14, WHITE, 8))
    g.add(block(-3, 3, -0.4, 0, 1.2, 9, DARK))
    g.add(drum(0, 21, 14, 18.4, 25, WHITE, 20)).add(dome(0, 21, 25, 13.4, Ramp(180, 186), 20, 6, squash=1.15)).add(frustum((0, 21, 40), (0, 21, 46), 0.5, 0.05, GOLD, n=6))
    for k in range(10):
        a = 2 * math.pi * k / 10
        g.add(block(-0.9, 0.9, 14.0, 14.15, 19.8, 23.6, GLASS).rotated_z(a).scaled(1, (0, 21, 0)))
    for s in (-1, 1):
        x0, x1 = sorted((s * 32, s * 78))
        g.add(block(x0, x1, 8, 34, 0, 12, STONE)).add(block(x0 - 0.6, x1 + 0.6, 7.4, 34.6, 12, 13, WHITE))
        for z in (2.5, 7.3):
            g.add(windows_x(x0 + 1, x1 - 1, 8, z, z + 2.8, 9, -1)).add(windows_x(x0 + 1, x1 - 1, 34, z, z + 2.8, 9, 1))
        g.add(block(s * 78 - 9, s * 78 + 9, 4, 38, 0, 15, STONE)).add(drum(s * 78, 21, 7, 15, 18, WHITE, 14)).add(dome(s * 78, 21, 18, 6.6, Ramp(180, 186), 14, 4))
        g.add(windows_x(s * 78 - 8, s * 78 + 8, 4, 3, 12, 3, -1))
        w.add(fac.ruin(x0, x1, 8, 34, 12, rng)).add(block(s * 78 - 9, s * 78 + 9, 4, 38, 0, 8, BURNT))
        # The slender towers at the front's corners.
        g.add(drum(s * 40, -8, 2, 0, 34, STONE, 10)).add(drum(s * 40, -8, 3, 27, 28.5, WHITE, 10)).add(frustum((s * 40, -8, 34), (s * 40, -8, 41), 2.2, 0.05, Ramp(180, 186), n=10))
    for x0, x1 in ((-31, -21), (21, 31)):
        g.add(windows_x(x0, x1, 0, 3, 13, 3, -1))
    w.add(fac.ruin(-32, 32, 0, 42, 17, rng)).add(drum(0, 21, 14, 3, 9, BURNT, 20, caps=False)).add(fac.stack(-40, -8, 2, 17, BURNT)).add(fac.fallen_stack(40, -8, 2, 30, math.radians(200)))
    w.add(scorched(-80, 80, -30, 60, rng, 16, 4))
    trees = Geo()
    for y in range(-100, -40, 13):
        for x in (-13, 13):
            trees.add(palm(x, y, rng.uniform(7, 10), rng))
    for _ in range(26):
        x = rng.choice((-1, 1)) * rng.uniform(24, 108)
        trees.add(palm(x, rng.choice((rng.uniform(-104, -44), rng.uniform(64, 106))), rng.uniform(6, 10), rng))
    g.add(trees)
    w.add(trees)
    lights = {WHITE_LAMP: [(x, y, 4) for y in range(-104, -40, 16) for x in (-9, 9)] + [(x, -12, 14) for x in (-16, 0, 16)]
              + [(x, -1, 10) for x in (-26, 26)] + [(s * k, 7, 10) for s in (-1, 1) for k in (42, 56, 70)],
              RED_LAMP: [(0, 21, 46.4), (-40, -8, 41.4), (40, -8, 41.4)]}
    hull = block(-32, 32, 0, 42, 0, 25, STONE).add(block(-87, 87, 6, 36, 0, 13, STONE)).add(dome(0, 21, 25, 13, STONE, 10, 3))
    return site(pad, g, w, hull, lights)


def tent(cx, cy, paint, heading=0.0, length=12.0):
    """A ridge tent with walls, its door open to the front (+y)."""
    prof = [(-3.2, 0), (3.2, 0), (3.2, 1.6), (0, 3.6), (-3.2, 1.6)]
    g = tube([[(x, y, z) for x, z in prof] for y in (-length / 2, length / 2)], paint)
    g.face([(-0.9, length / 2 + 0.05, 0), (0.9, length / 2 + 0.05, 0), (0, length / 2 + 0.05, 2.7)], DARK, (0, 0, 1))
    return sam.turned(g, heading, (cx, cy, 0))


def watchtower(x, y, paint):
    g = Geo()
    for sx in (-1, 1):
        for sy in (-1, 1):
            g.add(sam.beam((x + sx * 2, y + sy * 2, 0), (x + sx * 1.4, y + sy * 1.4, 8), 0.35, STEEL))
    g.add(block(x - 2, x + 2, y - 2, y + 2, 8, 9.2, paint)).add(block(x - 2.6, x + 2.6, y - 2.6, y + 2.6, 11.2, 11.6, ROOF))
    for sx in (-1.8, 1.8):
        for sy in (-1.8, 1.8):
            g.add(block(x + sx - 0.12, x + sx + 0.12, y + sy - 0.12, y + sy + 0.12, 9.2, 11.2, STEEL))
    for a, b in (((-1, -1), (1, 1)), ((1, -1), (-1, 1))):
        g.add(sam.beam((x + a[0] * 1.95, y + a[1] * 1.95, 0.5), (x + b[0] * 1.5, y + b[1] * 1.5, 7.5), 0.18, STEEL, n=3))
    return g


def camp(p, dirt, wall, canvas):
    def make():
        rng = random.Random(11)
        pad = flat(-75, 75, -60, 60, 0.05, dirt).add(flat(-20, 24, -24, 10, 0.08, 0xE8)).add(flat(-75, 75, -46, -38, 0.08, 0xE9))
        g, w = Geo(), Geo()
        banks = Geo()
        # The earth wall round it, open at the road, watchtowers at the corners.
        for x0, x1, y0, y1 in ((-75, 75, 56, 60), (-75, 75, -60, -56), (-75, -71, -36, 60), (-75, -71, -60, -48), (71, 75, -60, 60)):
            banks.add(fac.berm(x0, x1, y0, y1, 2.4, 0.8, wall))
        for x in (-66, 66):
            for y in (-51, 51):
                g.add(watchtower(x, y, p.camo))
                w.add(fac.rubble(x - 3, x + 3, y - 3, y + 3, 1.5, rng, 5, BURNT))
        # Two rows of tents, the huts of the staff, the flag on the parade ground.
        for row, y in enumerate((42, 24)):
            for k in range(7):
                x = -56 + k * 11
                g.add(tent(x, y, canvas if (k + row) % 3 else p.camo, 180))
                w.add(moved(fac.flat(-3, 3, -6, 6, 0.12, fac.SCORCH), (x, y, 0)))
                if rng.random() < 0.6:
                    w.add(sam.turned(tent(0, 0, BURNT).scaled(1).transformed(lambda q: v3((q.x, q.y, q.z * 0.35))), 180, (x, y, 0)))
        for x0, x1, y0, y1 in ((32, 60, 34, 44), (32, 50, 18, 27)):
            g.add(block(x0, x1, y0, y1, 0, 3.4, WALL)).add(tube([[(x, y0 - 0.6, 3.4), (x, y1 + 0.6, 3.4), (x, (y0 + y1) / 2, 5.6)] for x in (x0 - 0.6, x1 + 0.6)], ROOF))
            g.add(windows_x(x0 + 1, x1 - 1, y0, 1.2, 2.5, 6, -1))
            w.add(fac.ruin(x0, x1, y0, y1, 3.4, rng))
        g.add(drum(2, -7, 0.12, 0, 11, STEEL, 6))
        flag = Geo()
        flag.face2([(2.1, -7, 8.6), (6, -6.4, 8.5), (6, -6.4, 10.6), (2.1, -7, 10.8)], RED)
        g.add(flag)
        # The obstacle course: walls, beams, a climbing frame, trenches.
        for k, h in enumerate((1.2, 2.0, 2.8)):
            g.add(block(-62 + k * 9, -56 + k * 9, 8, 8.5, 0, h, Ramp(205, 207)))
        g.add(block(-60, -44, -2, -1.6, 1.1, 1.4, Ramp(205, 207))).add(block(-60, -59.7, -2, -1.6, 0, 1.1, STEEL)).add(block(-44.3, -44, -2, -1.6, 0, 1.1, STEEL))
        g.add(lattice_tower(-34, 2, 0, 7, 5, 5, Ramp(205, 207), 2, 0.25))
        for y in (-14, -20, -26):
            pad.add(flat(-64, -36, y - 0.8, y + 0.8, 0.1, 0xEE))
        # The firing range along the east side: its butts, targets and firing line.
        banks.add(fac.berm(34, 68, 8, 13, 3.6, 1.0, wall))
        pad.add(flat(36, 66, -30, 7, 0.08, 0xC5))
        for k in range(8):
            g.add(block(37 + k * 3.8, 38.6 + k * 3.8, 5, 5.2, 0.5, 2.3, WHITE)).add(block(37.6 + k * 3.8, 38 + k * 3.8, 5, 5.1, 0, 0.5, STEEL))
        g.add(block(36, 66, -30, -29, 0, 0.9, canvas))
        # Lorries and jeeps by the road, fuel drums, crates.
        for k in range(4):
            g.add(sam.turned(sites.ural(p.camo), 90 + 4 * (k % 2), (-52 + k * 13, -51, 0)))
            w.add(sam.turned(sam.wreck_of(sites.ural(p.camo, burnt=True), sink=0.3), 90 + rng.uniform(-30, 30), (-52 + k * 13, -51, 0)))
        for k in range(3):
            jeep = block(-0.9, 0.9, -1.9, 1.9, 0.5, 1.2, p.camo).add(block(-0.85, 0.85, -1.2, 0.5, 1.2, 1.9, p.camo, taper=0.1, taper_y=0.15)).add(sam.axles((1.2, -1.2), 0.75, 0.42, 0.3))
            g.add(sam.turned(jeep, 90, (12 + k * 7, -33, 0)))
        g.add(moved(sites.crates(0, 0, 2, 4, rng), (28, -56, 0)))
        w.add(scorched(-60, 60, -45, 48, rng, 12, 3)).add(banks)
        g.add(banks)
        lights = {WHITE_LAMP: [(x, y, 12) for x in (-66, 66) for y in (-51, 51)] + [(-14, -26, 6), (20, -26, 6)] + [(46, 33.6, 3), (41, 17.6, 3)]}
        hull = block(32, 60, 18, 44, 0, 5, WALL).add(block(-60, 14, 18, 48, 0, 3.5, WALL))
        return site(pad, g, w, hull, lights)
    return make


# ---------------------------------------------------------------------------------- the rig


def sandbagged_gun():
    """Twin guns in a ring of sandbags."""
    gun = drum(0, 0, 1.9, 0, 0.9, Ramp(193, 195), 10, caps=False).add(fac.flipped(drum(0, 0, 1.6, 0, 0.9, Ramp(196, 198), 10, caps=False)))
    gun.add(block(-0.7, 0.7, -0.6, 0.6, 0, 1.3, sam.FOREST.camo))
    for x in (-0.35, 0.35):
        gun.add(sam.beam((x, 0, 1.4), (x, 2.4, 3.0), 0.16, DARK))
    return gun


def drill_site():
    """The armed oil rig where it stands on land: a drilling site in the desert."""
    rng = random.Random(14)
    g, w = Geo(), Geo()  # (on the well's own apron, the theater's)
    # The derrick on its substructure, the doghouse, the pipe ramp and racks before it.
    for x in (-5, 5):
        for y in (-5, 5):
            g.add(block(x - 0.5, x + 0.5, y - 0.5, y + 0.5, 0, 7, YELLOW))
    g.add(block(-6, 6, -6, 6, 7, 8, STEEL)).add(lattice_tower(0, 0, 8, 50, 9, 2.6, RED, 8, 0.4)).add(block(-1.8, 1.8, -1.8, 1.8, 50, 51.3, YELLOW))
    g.add(drum(0, 0, 0.3, 0, 48, STEEL, 6)).add(block(6, 10, -3, 4, 7, 10.4, WALL)).add(block(6.4, 6.9, -3, -2.5, 0, 7, STEEL)).add(block(9.5, 10, 3.5, 4, 0, 7, STEEL))
    g.add(hexa([(-1.5, -18, 0.6), (1.5, -18, 0.6), (1.5, -6, 7.4), (-1.5, -6, 7.4), (-1.5, -18, 1.0), (1.5, -18, 1.0), (1.5, -6, 7.9), (-1.5, -6, 7.9)], STEEL))
    for k in range(10):
        for x0 in (-13, 3):
            g.add(frustum((x0, -26 + k * 0.8, 1.0), (x0 + 10, -26 + k * 0.8, 1.0), 0.32, 0.32, DARK if k % 2 else STEEL, n=6))
    # Mud tanks and pumps, the fuel tanks, the crew's cabins.
    for k in range(3):
        g.add(block(12, 18, -9 + k * 7, -4 + k * 7, 0, 2.8, RED if k == 1 else PIPE))
        g.add(block(24, 36, 14 + k * 6, 17.5 + k * 6, 0.4, 3.2, WHITE)).add(windows_x(25, 35, 14 + k * 6, 1.6, 2.6, 5, -1))
        w.add(block(12, 18, -9 + k * 7, -4 + k * 7, 0, 1.6, BURNT)).add(fac.ruin(24, 36, 14 + k * 6, 17.5 + k * 6, 3.2, rng))
    for x in (-32, -26):
        g.add(storage_tank(x, -4, 2.6, 6, RED))
        w.add(burnt_tank(x, -4, 2.6, 6, rng))
    g.add(sam.turned(sites.ural(sam.DESERT.camo), 80, (-24, -28, 0))).add(sam.turned(truck(WHITE), 95, (24, -29, 0)))
    w.add(sam.turned(sam.wreck_of(sites.ural(sam.DESERT.camo, burnt=True), sink=0.3), 60, (-24, -28, 0)))
    # The enemy's radar on its mast, the guns.
    g.add(lattice_tower(30, -8, 0, 14, 3, 1.4, STEEL, 4, 0.2)).add(sam.panel(7, 2.6, 0.5, DARK, DARK).rotated_z(0.5).scaled(1, (30, -8, 15.6)))
    for x, y, head in ((-34, -29, 210), (35, -28, 140), (-12, 29, 10)):
        g.add(sam.turned(sandbagged_gun(), head, (x, y, 0)))
    w.add(lattice_tower(0, 0, 0, 40, 9, 3, BURNT, 8, 0.4).rotated_x(math.radians(-82), (0, 0, 0)).scaled(1, (0, 0, 3.5)))
    w.add(block(-6, 6, -6, 6, 0, 3, BURNT)).add(moved(fac.blob(0, 0, 4, 0, fac.FIRE, rng), (0, 0, 3.2))).add(scorched(-30, 30, -26, 26, rng, 8, 2))
    lights = {RED_LAMP: [(0, 0, 51.8), (30, -8, 17.4)], WHITE_LAMP: [(0, -4.6, z) for z in (10, 22, 34)] + [(x, -20, 5) for x in (-16, 16)] + [(24, 13.8, 3)]}
    return site(Geo(), g, w, block(-6, 6, -6, 6, 0, 30, STEEL), lights)


def rig(armed):
    def make():
        rng = random.Random(8)
        g, w = Geo(), Geo()
        legs = Geo()
        for sx in (-1, 1):
            for sy in (-1, 1):
                a, b = (sx * 27, sy * 21, -6), (sx * 23, sy * 17, 20)
                legs.add(frustum(a, b, 2.0, 1.7, YELLOW, n=10))
        for z in (3, 12):
            k = 27 - 4 * (z + 6) / 26
            m = 21 - 4 * (z + 6) / 26
            for sy in (-1, 1):
                legs.add(sam.beam((-k, sy * m, z), (k, sy * m, z), 1.0, YELLOW, 6)).add(sam.beam((-k, sy * m, z), (k * 0.96, sy * m * 0.96, z + 8), 0.8, YELLOW, 6))
            for sx in (-1, 1):
                legs.add(sam.beam((sx * k, -m, z), (sx * k, m, z), 1.0, YELLOW, 6)).add(sam.beam((sx * k, m, z), (sx * k * 0.96, -m * 0.96, z + 8), 0.8, YELLOW, 6))
        for x in (-6, -3, 0, 3, 6):
            legs.add(drum(x, 4, 0.5, -6, 20, STEEL, 6))
        # Cellar deck, main deck and what stands between them.
        g.add(block(-28, 28, -22, 22, 19.5, 21, STEEL)).add(block(-32, 32, -24, 24, 28, 29.6, RED))
        for x in range(-26, 27, 13):
            for y in (-20, 20):
                g.add(block(x - 0.5, x + 0.5, y - 0.5, y + 0.5, 21, 28, YELLOW))
        for x0, x1, y0, y1 in ((-24, -8, -16, -2), (10, 24, -14, 4), (-22, -4, 6, 17), (4, 22, 9, 18)):
            g.add(block(x0, x1, y0, y1, 21, 27, PIPE))
        for x in (-20, -14, 12, 18):
            g.add(frustum((x, -21, 23), (x, -17, 23), 1.4, 1.4, WHITE, n=8))
        # The derrick on its substructure over the wells.
        g.add(block(-7, 7, -2, 12, 29.6, 34, STEEL)).add(lattice_tower(0, 5, 34, 76, 11, 3, RED, 8, 0.45)).add(block(-2, 2, 3, 7, 76, 77.5, YELLOW))
        g.add(drum(0, 5, 0.3, 34, 74, STEEL, 6)).add(block(7, 12, -1, 8, 29.6, 33, WALL))
        # The living quarters with the helipad on top.
        g.add(block(-31, -16, -22, 10, 29.6, 41, WHITE))
        for z in (31, 34, 37.4):
            g.add(windows_x(-30, -17, -22, z, z + 1.6, 6, -1)).add(windows_y(-21, 9, -31, z, z + 1.6, 10, -1)).add(windows_x(-30, -17, 10, z, z + 1.6, 6, 1))
        pad_c = (-27, -10)
        g.add(drum(*pad_c, 11, 42, 42.8, STEEL, 8))
        for a in (0.8, 2.4, 3.9, 5.5):
            g.add(sam.beam((pad_c[0] + 5 * math.cos(a), pad_c[1] + 5 * math.sin(a), 39), (pad_c[0] + 9 * math.cos(a), pad_c[1] + 9 * math.sin(a), 42), 0.5, STEEL))
        marks = Geo()
        for x0, x1, y0, y1 in ((-29.5, -28.5, -13, -7), (-25.5, -24.5, -13, -7), (-28.5, -25.5, -10.5, -9.5)):
            marks.add(flat(x0, x1, y0, y1, 42.9, 0xE0))
        for k in range(16):
            a0, a1 = 2 * math.pi * k / 16, 2 * math.pi * (k + 1) / 16
            q = lambda a, r: (pad_c[0] + r * math.cos(a), pad_c[1] + r * math.sin(a), 42.9)  # noqa: E731
            marks.face([q(a0, 7.4), q(a0, 8.3), q(a1, 8.3), q(a1, 7.4)], 202)
        g.add(upright(marks))
        # Two pedestal cranes, mud tanks, pipe rack, and the flare boom out over the sea.
        for x, y, head, up in ((26, -18, 40, 35), (20, 20, 75, 20)):
            g.add(drum(x, y, 1.4, 29.6, 39, YELLOW, 10)).add(block(x - 2, x + 2, y - 2.6, y + 1.8, 39, 42, YELLOW))
            boom = Geo()
            for sx in (-0.7, 0.7):
                boom.add(sam.beam((sx, 0, 0), (0, 26, 0), 0.4, YELLOW)).add(sam.beam((sx, 0, 1.4), (0, 26, 0), 0.4, YELLOW))
            g.add(sam.turned(boom.rotated_x(math.radians(up)), head, (x, y, 41)))
        for k in range(9):
            g.add(frustum((12 + k * 1.1, -20, 30.3), (12 + k * 1.1, -3, 30.3), 0.45, 0.45, DARK if k % 2 else STEEL, n=6))
        for y in (0, 6):
            g.add(frustum((17, y, 32), (29, y, 32), 1.9, 1.9, WHITE, n=10))
        g.add(sam.beam((30, 10, 29), (62, 24, 44), 1.2, STEEL)).add(sam.beam((30, 14, 33), (62, 24, 44), 0.7, STEEL)).add(sam.beam((30, 6, 33), (62, 24, 44), 0.7, STEEL))
        g.add(loft([(0, 0, 0.6, 0.6), (2, 0.5, 1.5, 1.4), (5, 1.6, 1.0, 1.0), (9, 3.4, 0.1, 0.1)], 0x0D, n=6).rotated_x(math.radians(45)).scaled(1, (62, 24, 44)))
        # The rails round the main deck.
        rails = Geo()
        for z in (30.2, 30.8):
            for (ax, ay), (bx, by) in zip([(-32, -24), (32, -24), (32, 24), (-32, 24)], [(32, -24), (32, 24), (-32, 24), (-32, -24)]):
                rails.line((ax, ay, z), (bx, by, z), 0xE4)
        if armed:
            # The enemy's: a search radar, twin guns behind sandbags, whip aerials.
            g.add(drum(-20, 7, 0.4, 41, 48, STEEL, 6)).add(sam.panel(7, 2.6, 0.5, DARK, DARK).rotated_z(0.5).scaled(1, (-20, 7, 49.5)))
            for x, y, head in ((28, -21, 140), (28, 2, 80), (-6, 21, -10)):
                g.add(sam.turned(sandbagged_gun(), head, (x, y, 29.6)))
            for x in (-30, -17):
                g.add(sam.beam((x, 9, 41), (x, 9, 52), 0.15, STEEL))
        g.add(legs)
        # Wrecked: the legs with a burning, sagging deck, the derrick down across it.
        w.add(legs.recolour(BURNT))
        deck = block(-32, 32, -24, 24, 25, 27, BURNT).rotated_x(math.radians(7), (0, 0, 20))
        w.add(sam.ad.rotated_y(deck, math.radians(6))).add(block(-28, 28, -22, 22, 18.5, 20, BURNT))
        w.add(moved(fac.ruin(-30, -14, -20, 10, 9, rng), (0, 0, 24))).add(moved(fac.rubble(-20, 28, -18, 18, 4, rng, 26, BURNT), (0, 0, 24)))
        w.add(lattice_tower(0, 5, 0, 36, 11, 5, BURNT, 6, 0.45).rotated_x(math.radians(-72), (0, 5, 0)).scaled(1, (0, 0, 29)))
        for x, y in ((8, -6), (-10, 8), (18, 10)):
            w.add(moved(fac.blob(0, 0, 5, 0, fac.FIRE, rng), (x, y, 29.5)))
        lights = {RED_LAMP: [(0, 5, 78), (62, 24, 43), (26, -18, 43)],
                  WHITE_LAMP: [(x, y, 32) for x in (-12, 4, 20) for y in (-24, 24)] + [(-23.5, y, 38) for y in (-22, 10)] + [(0, 5, z) for z in (44, 56, 68)]
                  + [(x, y, 26) for x in (-26, 0, 26) for y in (-22, 22)]}
        hull = block(-28, 28, -22, 22, 0, 42, STEEL)
        return site(Geo(), g, w, hull, lights, rails)
    return make


# ------------------------------------------------------------------------------- aircraft


def gear_leg(x, y, top, r, n=2, w=0.35):
    g = sam.beam((x, y, top), (x, y, r), 0.22, STEEL)
    for k in range(n):
        g.add(wheel((x + (k - (n - 1) / 2) * w * 1.5, y, r), r, w, sam.TYRE, n=10))
    return g


def prototype():
    rng = random.Random(5)
    paint, seam = Ramp(234, 238), Ramp(237, 239)
    z = 2.1
    # A blended diamond body with a chine, engines side by side under its back.
    def ring(y, hw, up, down):
        return [(-hw, y, z), (-hw * 0.55, y, z + up * 0.8), (-hw * 0.2, y, z + up), (hw * 0.2, y, z + up), (hw * 0.55, y, z + up * 0.8),
                (hw, y, z), (hw * 0.6, y, z - down), (-hw * 0.6, y, z - down)]
    jet = tube([ring(*s) for s in ((10.2, 0.02, 0.02, 0.02), (8.4, 0.7, 0.35, 0.3), (6.0, 1.25, 0.6, 0.55), (3.0, 1.9, 0.85, 0.75), (0.0, 2.6, 1.0, 0.8),
                                   (-4.0, 2.7, 0.95, 0.75), (-7.0, 2.3, 0.65, 0.5), (-8.6, 1.9, 0.35, 0.25))], paint)
    jet.add(loft([(7.4, z + 0.42, 0.1, 0.05), (6.0, z + 0.65, 0.5, 0.55), (4.6, z + 0.85, 0.55, 0.6), (2.6, z + 0.9, 0.3, 0.2)], Ramp(202, 204), n=8))
    jet.add(wing((2.2, 2.6, z), 9.4, (7.0, -5.2, z), 2.0, paint, t=0.05))
    jet.add(wing((1.9, -6.0, z), 3.6, (4.8, -9.2, z - 0.05), 1.3, paint, t=0.05))
    jet.add(wing((1.7, -3.6, z + 0.5), 4.2, (3.3, -7.0, z + 3.2), 1.7, paint, t=0.06, vertical=True, mirror=True))
    for s in (-1, 1):
        jet.add(hexa([(s * 1.35, 3.6, z - 0.65), (s * 2.3, 2.6, z - 0.55), (s * 2.3, 2.6, z + 0.1), (s * 1.5, 3.6, z + 0.1),
                      (s * 1.35, 3.4, z - 0.65), (s * 2.3, 2.4, z - 0.55), (s * 2.3, 2.4, z + 0.1), (s * 1.5, 3.4, z + 0.1)], seam))
        jet.add(block(s * 0.95 - 0.75, s * 0.95 + 0.75, -8.9, -8.5, z - 0.2, z + 0.28, seam))
        jet.add(gear_leg(s * 1.9, -2.0, z - 0.4, 0.5, 1, 0.35))
        jet.add(star(s * 5.0, -3.2, z + 0.13, 0.95))
    jet.add(gear_leg(0, 5.4, z - 0.4, 0.36, 2, 0.2)).add(frustum((0, 10.0, z), (0, 11.6, z), 0.05, 0.02, WHITE, n=5))
    jet = sam.turned(jet, 200)
    g = Geo().add(jet)
    pad = Geo()
    # A tow tractor, a generator, the crew's steps, the guards' lorry, screens on poles round it.
    tug = block(-1.1, 1.1, -2, 2, 0.4, 1.3, YELLOW).add(block(-0.9, 0.9, -1.8, -0.3, 1.3, 2.3, YELLOW, taper=0.1)).add(sam.axles((1.2, -1.2), 0.95, 0.5, 0.35))
    g.add(sam.turned(tug, 20, (-5.2, -16.5, 0)))
    gen = block(-0.9, 0.9, -1.5, 1.5, 0.5, 1.9, YELLOW).add(sam.axles((0.9, -0.9), 0.8, 0.4, 0.25))
    g.add(sam.turned(gen, 110, (7.5, -7.5, 0)))
    g.add(sam.turned(sites.ural(sam.FOREST.camo), 160, (14.5, 4, 0)))
    for k in range(5):
        x = -9 + k * 4.5
        g.add(block(x - 0.08, x + 0.08, 14, 14.16, 0, 3.4, STEEL))
        if k < 4:
            s = Geo()
            s.face2([(x, 14.08, 0.3), (x + 4.5, 14.08, 0.3), (x + 4.5, 14.08, 3.3), (x, 14.08, 3.3)], CANVAS)
            g.add(s)
    for x, y in ((-11, -10), (10, 11)):
        g.add(sam.beam((x, y, 0), (x, y, 7), 0.2, STEEL)).add(block(x - 0.9, x + 0.9, y - 0.2, y + 0.2, 7, 7.7, WHITE))
    w = sam.wreck_of(jet, 0, 7, 1.0).add(sam.turned(sam.wreck_of(sites.ural(sam.FOREST.camo, burnt=True), sink=0.3), 160, (14.5, 4, 0))).add(sam.scorch(9, rng))
    w.add(sam.turned(sam.wreck_of(tug), 40, (-5.2, -16.5, 0)))
    return site(pad, g, w, jet, {WHITE_LAMP: [(-11, -10, 7.8), (10, 11, 7.8)]})


def transport():
    rng = random.Random(6)
    lift = 2.75
    jet = moved(aircraft_geo(aircraft.an72()), (0, 0, lift))
    for s in (-1, 1):
        for y in (0.6, -1.9):
            jet.add(gear_leg(s * 1.7, y, lift - 0.9, 0.55, 1, 0.4))
        # Pods on the wing tips, a red star on each wing.
        jet.add(loft([(3.0, lift + 1.2, 0.05, 0.05), (2.2, lift + 1.2, 0.35, 0.35), (-2.2, lift + 1.2, 0.35, 0.35), (-3.0, lift + 1.2, 0.05, 0.05)], WHITE, n=8, x=s * 15.6))
        jet.add(star(s * 11, 0.2, lift + 1.75, 1.0))
    jet.add(gear_leg(0, 10, lift - 1.2, 0.45, 2, 0.28))
    # What the analysts wonder about: a rotodome over the tail, a canoe under the nose, blades
    # along the back and a wire from the fin.
    jet.add(frustum((0, -12.4, lift + 8.0), (0, -12.4, lift + 9.0), 0.5, 0.4, STEEL, n=8))
    jet.add(frustum((0, -12.4, lift + 9.0), (0, -12.4, lift + 9.5), 2.6, 3.6, DARK, n=16)).add(frustum((0, -12.4, lift + 9.5), (0, -12.4, lift + 10.1), 3.6, 2.4, WHITE, n=16))
    jet.add(loft([(8.6, lift - 1.5, 0.05, 0.05), (7.6, lift - 1.7, 0.7, 0.5), (3.6, lift - 1.7, 0.7, 0.5), (2.6, lift - 1.5, 0.05, 0.05)], WHITE, n=8))
    for y in (9, 7, 5, -4, -5.6):
        jet.add(wing((0, y, lift + 1.6), 0.7, (0, y - 0.5, lift + 2.7), 0.35, DARK, t=0.1, vertical=True, mirror=False))
    jet = sam.turned(jet, 0)
    g = Geo().add(jet)
    # Its cargo on the ramp behind it: long crates on pallets, a forklift, two lorries.
    crate = lambda l, h, c: block(-1.3, 1.3, -l / 2, l / 2, 0.25, 0.25 + h, c).add(block(-1.4, 1.4, -l / 2 - 0.1, l / 2 + 0.1, 0, 0.25, DARK))  # noqa: E731
    cargo = [(-3.4, -21, 6.5, 1.8, Ramp(205, 207), 8), (0.4, -21.5, 6.5, 1.8, Ramp(205, 207), -4), (4.2, -20.5, 4.0, 2.2, sam.FOREST.camo, 3),
             (0.0, -29, 8.5, 1.6, sam.FOREST.camo, 90), (9.5, -22, 3.0, 2.2, Ramp(205, 207), 20)]
    wreck = sam.wreck_of(jet, 0, 6, 1.9)
    for x, y, l, h, c, a in cargo:
        g.add(sam.turned(crate(l, h, c), a, (x, y, 0)))
        wreck.add(sam.turned(crate(l, h * 0.4, BURNT), a + rng.uniform(-30, 30), (x, y, 0)))
    fork = block(-0.7, 0.7, -1.4, 1.0, 0.35, 1.3, YELLOW).add(block(-0.6, 0.6, -1.0, 0.4, 2.2, 2.35, DARK)).add(sam.axles((0.7, -0.9), 0.6, 0.38, 0.3))
    for sx in (-0.4, 0.4):
        fork.add(block(sx - 0.08, sx + 0.08, 1.0, 1.15, 0.1, 2.6, STEEL)).add(block(sx - 0.07, sx + 0.07, 1.1, 2.4, 0.1, 0.18, STEEL)).add(block(sx - 0.05, sx + 0.05, -1.0, -0.9, 1.3, 2.2, STEEL))
    g.add(sam.turned(fork, 60, (-8, -25, 0)))
    for x, y, a in ((9.5, -30, -70), (-11, -17, 25)):
        g.add(sam.turned(sites.ural(sam.FOREST.camo), a, (x, y, 0)))
        wreck.add(sam.turned(sam.wreck_of(sites.ural(sam.FOREST.camo, burnt=True), sink=0.3), a, (x, y, 0)))
    wreck.add(sam.scorch(11, rng)).add(moved(sam.scorch(7, rng), (0, -24, 0.02)))
    lights = {WHITE_LAMP: [(-15.6, 3, lift + 1.2), (15.6, 3, lift + 1.2)], RED_LAMP: [(0, -12.4, lift + 10.3)]}
    return site(Geo(), g, wreck, jet, lights)


def aircraft_geo(craft):
    """The airframe of an aircraft.py `Craft`."""
    return next(v for v in vars(craft).values() if isinstance(v, Geo))


# ---------------------------------------------------------------------------------- ships


def hull_loft(sections, paint, deck):
    """A ship's hull from (y, half breadth at the deck, at the waterline, deck height, stem or
    transom offset at the waterline) stations, bow first, and its deck."""
    rings = []
    for y, bd, bw, h, dy in sections:
        rings.append([(-bd, y, h), (-bw, y + dy, 0), (-bw * 0.7, y + dy, -1.5), (bw * 0.7, y + dy, -1.5), (bw, y + dy, 0), (bd, y, h)])
    g = Geo()
    for a, b in zip(rings, rings[1:]):
        mid = (0, (a[0][1] + b[0][1]) / 2, 0.5)
        for k in range(5):
            g.face([a[k], a[k + 1], b[k + 1], b[k]], paint, mid)
        g.face([a[0], a[5], b[5], b[0]], deck, (0, mid[1], -5))
    g.face(rings[-1], paint, (0, rings[0][0][1], 0))
    return g


def lattice_mast(x, y, z0, z1, w, paint):
    return lattice_tower(x, y, z0, z1, w, w * 0.4, paint, 4, 0.12)


def twin_gun(paint, r=0.9, barrel=2.0):
    g = dome(0, 0, 0.3, r, paint, 10, 3).add(drum(0, 0, r, 0, 0.3, paint, 10))
    for x in (-0.2, 0.2):
        g.add(sam.beam((x, r * 0.6, 0.6), (x, r * 0.6 + barrel, 0.95), 0.12, DARK))
    return g


def osa():
    rng = random.Random(7)
    paint = Ramp(228, 235)
    boat = hull_loft([(19.3, 0.05, 0.02, 3.6, -1.6), (15.5, 2.0, 0.9, 3.3, -0.6), (10, 3.4, 2.4, 3.0, 0), (0, 3.8, 3.3, 2.6, 0), (-19.3, 3.6, 3.3, 2.4, 0)], paint, Ramp(234, 237))
    boat.add(block(-2.0, 2.0, -9, 9.5, 2.6, 4.9, paint, taper=0.3, taper_y=0.4)).add(block(-1.6, 1.6, 2.5, 7.5, 4.9, 6.7, paint, taper=0.15, taper_y=0.35))
    boat.add(windows_x(-1.3, 1.3, 7.42, 5.5, 6.2, 4, 1))
    for s in (-1, 1):
        # The P-15 hangars, raised a little forwards, the after pair over the fore pair's tails.
        for y, z in ((2.5, 3.2), (-9.5, 3.6)):
            box = loft([(3.4, 0, 0.95, 0.95), (-3.2, 0, 0.95, 0.95)], Ramp(226, 233), n=8, power=3).add(loft([(3.55, 0, 0.98, 0.98), (3.3, 0, 0.98, 0.98)], DARK, n=8, power=3))
            boat.add(moved(box.rotated_x(math.radians(13)), (s * 2.75, y, z + 1.0))).add(block(s * 2.75 - 0.5, s * 2.75 + 0.5, y - 2, y + 2, 2.4, z + 0.6, STEEL))
    boat.add(moved(twin_gun(paint), (0, 12.5, 3.1))).add(moved(twin_gun(paint).rotated_z(math.pi), (0, -13.5, 2.5)))
    boat.add(lattice_mast(0, 1.2, 6.5, 12.5, 1.5, STEEL)).add(moved(sam.panel(2.6, 0.9, 0.3, DARK, DARK), (0, 1.2, 12.9)))
    boat.add(drum(0, -5.5, 0.7, 4.9, 6.4, STEEL, 8)).add(dome(0, -5.5, 6.4, 0.9, WHITE, 10, 3)).add(sam.beam((0, -19, 2.4), (0, -19.4, 5), 0.08, STEEL))
    flag = Geo()
    flag.face2([(0, -19.2, 3.9), (0, -20.7, 3.8), (0, -20.7, 4.8), (0, -19.3, 4.9)], RED)
    w = sam.wreck_of(boat, -5, 12, 0.7).add(moved(fac.blob(0, 0, 3, 0, fac.FIRE, rng), (0, 2, 5.4)))
    lights = {RED_LAMP: [(-1.7, 5, 6.4), (0, 1.2, 13.6)], GREEN_LAMP: [(1.7, 5, 6.4)], WHITE_LAMP: [(0, 1.2, 11), (0, -19, 3.2)]}
    # Along x, as the classic boat lay.
    turn = lambda k: k.rotated_z(-math.pi / 2)  # noqa: E731
    lights = {c: [sam.turned_point(p, 90) for p in v] for c, v in lights.items()}
    return site(Geo(), turn(Geo().add(boat).add(flag)), turn(w), turn(boat), lights)


def tarantul():
    rng = random.Random(32)
    paint = Ramp(227, 234)
    ship = hull_loft([(28, 0.05, 0.02, 5.4, -3.2), (22, 2.6, 1.0, 5.0, -1.2), (13, 4.6, 2.9, 4.4, 0), (0, 5.2, 4.3, 3.8, 0), (-28, 4.7, 4.4, 3.4, 0)], paint, Ramp(218, 222))
    ship.add(block(-3.2, 3.2, -14, 11, 3.6, 7.2, paint, taper=0.35, taper_y=0.5)).add(block(-2.9, 2.9, 2.5, 9.8, 7.2, 10, paint, taper=0.3, taper_y=0.6))
    ship.add(windows_x(-2.4, 2.4, 9.5, 8.3, 9.2, 6, 1)).add(windows_y(4, 8.6, 2.7, 8.3, 9.2, 4, 1)).add(windows_y(4, 8.6, -2.7, 8.3, 9.2, 4, -1))
    ship.add(drum(0, 5.6, 1.1, 10, 11, STEEL, 10)).add(dome(0, 5.6, 11.4, 2.0, WHITE, 14, 4)).add(under(0, 5.6, 11.4, 2.0, WHITE, 14, 3, 0.4))
    # The Moskit launchers: two tubes over each side.
    for s in (-1, 1):
        for z in (5.4, 7.2):
            t = frustum((0, -4.6, 0), (0, 4.6, 0), 0.82, 0.82, Ramp(226, 232), n=10).add(frustum((0, 4.6, 0), (0, 4.9, 0), 0.9, 0.9, DARK, n=10))
            for y in (-3, 0, 3):
                t.add(frustum((0, y - 0.15, 0), (0, y + 0.15, 0), 0.95, 0.95, STEEL, n=10))
            ship.add(sam.turned(t.rotated_x(math.radians(9)), s * 5, (s * 4.3, -1.5, z)))
        ship.add(block(s * 4.3 - 0.6, s * 4.3 + 0.6, -4, 1, 3.6, 5.2, STEEL))
        ship.add(moved(twin_gun(paint, 0.8, 1.4).rotated_z(math.radians(180 - s * 30)), (s * 2.6, -16.5, 5.0))).add(block(s * 2.6 - 0.9, s * 2.6 + 0.9, -17.4, -15.6, 3.4, 5.0, paint))
    # The 76 mm gun, the masts with their radars, the exhausts at the stern.
    ship.add(drum(0, 17.5, 1.7, 4.6, 5.0, paint, 12)).add(dome(0, 17.5, 5.0, 1.6, paint, 12, 4)).add(sam.beam((0, 18.8, 5.9), (0, 22.8, 6.7), 0.2, DARK))
    ship.add(lattice_mast(0, -1.5, 7.2, 18, 2.4, STEEL)).add(moved(sam.panel(3.6, 1.3, 0.4, DARK, DARK), (0, -1.5, 18.6))).add(sam.beam((-2.4, -1.5, 14.5), (2.4, -1.5, 14.5), 0.18, STEEL))
    ship.add(lattice_mast(0, -11, 7.2, 13, 1.6, STEEL)).add(block(-1.8, 1.8, -28.1, -27.9, 1.0, 2.6, DARK))
    for y in range(-26, -18, 2):
        ship.add(block(-3.6, 3.6, y - 0.05, y + 0.05, 3.46, 3.5, 0xE4))
    flag = Geo()
    flag.face2([(0, -28, 6), (0, -30.4, 5.8), (0, -30.4, 7.3), (0, -28, 7.4)], RED)
    flag.add(sam.beam((0, -28, 3.4), (0, -28, 7.6), 0.1, STEEL))
    w = sam.wreck_of(ship, -4, 10, 1.2).add(moved(fac.blob(0, 0, 4, 0, fac.FIRE, rng), (0, 0, 8.2))).add(moved(fac.blob(0, 0, 3, 0, fac.FIRE, rng), (0, -20, 3.6)))
    lights = {RED_LAMP: [(-2.9, 6, 9.6), (0, -1.5, 19.6)], GREEN_LAMP: [(2.9, 6, 9.6)], WHITE_LAMP: [(0, -1.5, 16), (0, -28, 5), (0, 9.9, 7.8)]}
    return site(Geo(), Geo().add(ship).add(flag), w, ship, lights)


def kuznetsov():
    rng = random.Random(3)
    side = 256.0 / 304.0 * 4.0 / sam.K  # the game's carriers: metres to these metres, across
    deck_m, deck_z = 16.0, 68.0 / sam.K
    paint = Ramp(228, 234)
    flight = 236
    g, marks = Geo(), Geo()
    # The deck's outline, port to starboard at each station from the stern, then the ski-jump.
    outline = [(-150, -16, 16), (-142, -27, 19), (-100, -33, 31), (-40, -36, 35), (20, -36, 35), (60, -31, 34), (90, -17, 28), (110, -14, 21), (152, -9.5, 9.5)]

    def rise(y):
        return 0.0 if y < 104 else 12.0 * ((y - 104) / 48.0) ** 1.6

    # The jump's curve in steps.
    fine = []
    for (y0, a0, b0), (y1, a1, b1) in zip(outline, outline[1:]):
        n = 6 if y0 >= 90 else 1
        fine += [(y0 + (y1 - y0) * k / n, a0 + (a1 - a0) * k / n, b0 + (b1 - b0) * k / n) for k in range(n)]
    fine.append(outline[-1])
    for (y0, a0, b0), (y1, a1, b1) in zip(fine, fine[1:]):
        z0, z1 = deck_m + rise(y0), deck_m + rise(y1)
        g.face([(a0, y0, z0), (b0, y0, z0), (b1, y1, z1), (a1, y1, z1)], flight, (0, y0, -99))
        for xa, xb in ((a0, a1), (b0, b1)):
            g.face([(xa, y0, z0), (xb, y1, z1), (xb, y1, z1 - 2.4), (xa, y0, z0 - 2.4)], paint, (0, (y0 + y1) / 2, z0))
        g.face([(a0, y0, z0 - 2.4), (b0, y0, z0 - 2.4), (b1, y1, z1 - 2.4), (a1, y1, z1 - 2.4)], Ramp(234, 238), (0, y0, 99))
    for y, a, b, z in ((-150, -16, 16, deck_m), (152, -9.5, 9.5, deck_m + 12)):
        g.face([(a, y, z), (b, y, z), (b, y, z - 2.4), (a, y, z - 2.4)], paint, (0, 0, z))
    # The hull under it: a flared bow, the sponsons' sides sloping in to the waterline.
    stations = [(148, 7.5, 0.6, 24, -12), (120, 14, 6, 16, -2), (80, 17, 14, 13.7, 0), (20, 19, 17, 13.7, 0), (-90, 19, 17, 13.7, 0), (-140, 17, 14, 13.7, 0), (-149, 15, 12, 13.7, 3)]
    g.add(hull_loft(stations, paint, Ramp(234, 238)))
    for s, (a, b) in ((-1, (-104, 66)), (1, (-100, 74))):
        x = 34 if s > 0 else 35
        g.add(hexa([(s * 17, a, 6), (s * 17, b, 6), (s * 18, b, 13.7), (s * 18, a, 13.7), (s * 17.1, a + 6, 6.2), (s * 17.1, b - 6, 6.2), (s * (x - 2), b - 8, 13.7), (s * (x - 2), a + 8, 13.7)], paint))
    # Boat bays and a row of ports along the sides, the lifts let into the starboard edge.
    for y in range(-84, 60, 24):
        for s in (-1, 1):
            f = Geo()
            f.face([(s * 19.15, y - 6, 8.2), (s * 19.15, y + 6, 8.2), (s * 19.4, y + 6, 11.4), (s * 19.4, y - 6, 11.4)], DARK, (0, y, 9))
            g.add(f)
    top = deck_m + 0.12

    def strip(a, b, w, c, z=top):
        a, b = v3((*a, z)), v3((*b, z))
        d = (b - a).normalized()
        n = v3((-d.y, d.x, 0)) * (w / 2)
        marks.face([a - n, a + n, b + n, b - n], c)

    # The angled landing deck (the simulation's `LANDING_LINE`), its edges, the wires; the two
    # take-off runs to the jump, the lifts and the helicopter spots.
    a, b = v3((4.5, -148, 0)), v3((-27, 55, 0))
    d = (b - a).normalized()
    n = v3((-d.y, d.x, 0))
    for off, c, w in ((0, 202, 0.9), (-12.5, 0xE0, 0.9), (12.5, 0xE0, 0.9)):
        strip(tuple(a + n * off + d * 4)[:2], tuple(b + n * off - d * (12 if off > 0 else 0))[:2], w, c)
    for k in range(4):
        p = a + d * (48 + 12 * k)
        strip(tuple(p - n * 12)[:2], tuple(p + n * 12)[:2], 0.35, 0xE2)
    for x0 in (13, -9):
        strip((x0, -8 if x0 > 0 else -40), (x0 * 0.35, 103), 0.8, 0xE0)
    for y in (-66, 42):
        for p, q in (((20, y - 8), (34, y - 8)), ((20, y + 8), (34, y + 8)), ((20, y - 8), (20, y + 8))):
            strip(p, q, 0.5, 202)
    for y in (-120, -92):
        for k in range(12):
            t0, t1 = 2 * math.pi * k / 12, 2 * math.pi * (k + 1) / 12
            strip((14 + 6 * math.cos(t0), y + 6 * math.sin(t0)), (14 + 6 * math.cos(t1), y + 6 * math.sin(t1)), 0.5, 0xE0, top + 0.02)
    g.add(upright(marks))
    # The island: stepped blocks, the phased arrays, the round beacon tower, funnel and masts.
    z = deck_m
    g.add(block(21, 33.5, -28, 32, z, z + 9, paint)).add(block(22, 32.5, -22, 30, z + 9, z + 15, paint, taper=0.4, taper_y=0.5)).add(block(22.5, 32, 4, 28, z + 15, z + 21, paint, taper=0.8, taper_y=0.8))
    g.add(windows_x(23, 31.5, 29.75, z + 11.5, z + 13, 7, 1)).add(windows_x(23.6, 31, 27.5, z + 17.6, z + 19.2, 6, 1)).add(windows_y(-20, 28, 21.98, z + 11.5, z + 13, 18, -1)).add(windows_y(6, 26, 22.7, z + 17.6, z + 19.2, 8, -1))
    for y in (8, 20):
        f = Geo()
        f.face([(22.35, y - 3, z + 15.3), (22.35, y + 3, z + 15.3), (22.9, y + 3, z + 20.6), (22.9, y - 3, z + 20.6)], DARK, (27, y, z + 17))
        g.add(f)
    g.add(block(23, 32, -19, -5, z + 15, z + 23, paint, taper=0.8, taper_y=1.0)).add(block(24, 31, -17.5, -6.5, z + 23, z + 24, DARK))
    g.add(drum(27.3, 10, 3.6, z + 21, z + 24, paint, 14)).add(drum(27.3, 10, 4.6, z + 24, z + 30, WHITE, 16)).add(drum(27.3, 10, 3.2, z + 30, z + 32, paint, 14)).add(lattice_tower(27.3, 10, z + 32, z + 42, 2.2, 0.8, STEEL, 4, 0.25))
    g.add(lattice_tower(27.3, 22, z + 21, z + 31, 2.4, 1.2, STEEL, 4, 0.25)).add(moved(sam.panel(8, 3, 0.6, DARK, DARK), (27.3, 22, z + 32.5)))
    for x, y in ((24, -25), (31, -25), (24, 31), (31, 31)):
        g.add(moved(dome(0, 0, 0, 1.4, WHITE, 10, 3), (x, y, z + 9)))
    # Its close-in guns on the sponsons.
    for x, y in ((-33, 62), (33, 72), (-29, -112), (28, -108)):
        g.add(block(x - 2.4, x + 2.4, y - 4, y + 4, 11, 14.4, paint))
        g.add(sam.turned(twin_gun(WHITE, 1.3, 2.4), 90 if x > 0 else -90, (x, y, 14.4)))
    # Flankers parked along the starboard edge aft of the island and by the bow.
    jet = from_glb(os.path.join(ROOT, "assets", "models", "aircraft_red.glb"), "aircraft_022", {5: 1, 6: 2})
    jet = moved(jet, (0, 0, -jet.bounds()[0].z)).scaled(1 / side)  # real size on the drawn-up deck
    decked = [(24, 60, -120), (24, 80, -125), (27, -112, -50), (16, 96, -160)]
    for x, y, head in decked:
        g.add(sam.turned(jet, head, (x, y, deck_m + 0.1)))

    def fit(p):
        # Up to the flight deck the sides are stretched to the simulation's deck height.
        h = p.z * deck_z / deck_m if p.z <= deck_m else deck_z + (p.z - deck_m) * side
        return v3((p.x * side, p.y * side, h))

    ship = g.transformed(fit).rotated_z(math.pi)  # the bow south
    hull = g.transformed(fit).rotated_z(math.pi)
    hull.faces = [f for f in hull.faces if max(p.z for p in f[0]) <= deck_z + 0.01]
    w = ship.recolour(BURNT)
    w = sam.ad.rotated_y(w, math.radians(5)).transformed(lambda p: p - v3((0, 0, 3)))
    for y, r in ((-90, 12), (10, 16), (110, 14)):
        w.add(moved(fac.blob(0, 0, r, 0, fac.FIRE, rng), (0, y, deck_z - 1.5)))
    at = lambda x, y, h: tuple(sam.turned_point(fit(v3((x, y, h))), 180))  # noqa: E731
    lights = {RED_LAMP: [at(27.3, 10, z + 42.5), at(-36, 0, deck_m + 0.6)], GREEN_LAMP: [at(35, 0, deck_m + 0.6)],
              WHITE_LAMP: [at(*tuple(a + d * s + n * o)[:2], deck_m + 0.4) for s in range(10, 200, 21) for o in (-12.5, 12.5)] + [at(24, 29.9, z + 14)]}
    lines = Geo()
    for s in (-1, 1):
        lines.line((s * 15 * side, 150 * side, 0.1), (s * 34 * side, 262 * side, 0.1), 0x39)
        lines.line((s * 8 * side, 150 * side, 0.1), (s * 14 * side, 240 * side, 0.1), 0x39)
    return site(Geo(), ship, w, hull, lights, lines)


MODELS = {
    2: (nuclear, SITE), 3: (kuznetsov, SITE), 4: (tank_farm, SITE), 5: (prototype, SMALL), 6: (transport, SMALL),
    7: (osa, SMALL), 8: (rig(True), SITE), 9: (refinery, SITE), 10: (palace, SITE),
    11: (camp(sam.FOREST, EARTH, fac.EARTH, CANVAS), SITE), 12: (camp(sam.DESERT, SAND_GROUND, Ramp(0xC1, 0xC5), WHITE), SITE),
    13: (rig(False), SITE), 14: (drill_site, SITE), 32: (tarantul, SMALL),
}


def main():
    only = [int(a) for a in sys.argv[sys.argv.index("--") + 1:]] if "--" in sys.argv else list(MODELS)
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_central_europe.ron"))
    bpy.ops.wm.open_mainfile(filepath=os.path.join(ROOT, "assets-src", "blend", f"{FILE}.blend"))
    for k in only:
        make, dists = MODELS[k]
        name = f"{FILE}_{k:03d}"
        bpy.data.objects[name]["attr"] = ATTR
        sam.build(name, make(), dists, sam.SAMS_DOT)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_mainfile()


if __name__ == "__main__":
    main()
