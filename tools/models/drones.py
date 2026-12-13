"""Builds the remake's own aircraft models (Geran-2 / Geran-3 attack drones, the Mi-24 Hind
from mi24.py, the Mi-8MT Hip from mi8.py, the drone command center's FP-2 attack drone, Stork-100 surveillance drone, quadrotor
interceptor and X-12 jet interceptor) in Blender:

    blender -b --factory-startup --python-exit-code 1 --python tools/models/drones.py -- assets/models/drones.glb

Nodes follow aircraft.glb's conventions: a root `drones_NNN` with `attr`, a `_lod0` mesh and
spinning `_part1`.. (state slot 17; axis 2 = fore-aft, the Geran-2's pusher propeller, the
interceptor's four). Model
space: x right, y forward, z up, aircraft model units (WU / 8 m).
"""

import math
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import mi8  # noqa: E402
import mi24  # noqa: E402
import mklib  # noqa: E402
from mklib import Geo, Ramp, frustum, loft  # noqa: E402

# Model numbers (kept clear of aircraft.glb's 0..44).
GERAN2 = 100
GERAN3 = 101
# The Mi-24 Hind (tools/models/mi24.py).
HIND = 102
# The drone command center's FP-2 and Stork-100 (crates/stealth-sim/src/uav.rs).
FP2 = 103
STORK = 104
INTERCEPTOR = 105
X12 = 106
# The Mi-8MT Hip (tools/models/mi8.py).
HIP = 107

# Model units per metre (a unit is WU / 8).
K = 8.0 * 1_048_576 / 512_000

# Dark grey/black paint of the recent Gerans, a lighter grey belly.
BODY = Ramp(0xE9, 0xEF)
WING = Ramp(0xE8, 0xEE)
BELLY = Ramp(0xE4, 0xEA)
PROP = 0xEF
NOZZLE = Ramp(0xEB, 0xEF)
# Nav-light colours used by aircraft (red / green / white).
RED, GREEN, WHITE = 147, 149, 151


def empty(name, parent=None, loc=(0, 0, 0)):
    ob = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(ob)
    ob.parent = parent
    ob.location = loc
    return ob


def mesh_obj(name, g, parent, loc=(0, 0, 0)):
    ob = bpy.data.objects.new(name, mklib.faces_mesh(name, g))
    bpy.context.scene.collection.objects.link(ob)
    ob.parent = parent
    ob.location = loc
    return ob


def delta_wing(span, root_le, root_chord, tip_le_y, tip_chord, z, t):
    """Mirrored cropped-delta wing: root leading edge at (0, root_le), tip at +-span/2."""
    return mklib.wing((0, root_le, z), root_chord, (span / 2, tip_le_y, z), tip_chord, WING, t=t, t_tip=0.05, peak=0.4)


def tip_fins(span, y, chord, up, down, z):
    """Fins at the wing tips, reaching above and below the wing."""
    g = Geo()
    for sx in (-1, 1):
        x = sx * span / 2
        g.face2([(x, y - chord * 0.1, z), (x, y - chord, z), (x, y - chord, z + up), (x, y - chord * 0.45, z + up)], WING)
        g.face2([(x, y - chord * 0.3, z), (x, y - chord, z), (x, y - chord, z - down), (x, y - chord * 0.6, z - down)], WING)
    return g


# Proportions from photos of the Shahed-136 (3.5 m long, 2.5 m span, about 0.45 m across the
# nose): a round nose ahead of the wing apex, then a blended wing-body as thick as the wing root.
LENGTH_NOSE, TAIL = 36, -30
SPAN = 48
APEX = 19
TIP_LE, TIP_CHORD = -19, 10


def airframe(nose=LENGTH_NOSE):
    g = Geo()
    # Nose: a tube of constant diameter with a rounded tip, running straight into the hull;
    # behind the wing apex it flattens into the low spine (as thick as the wing root).
    r = 4.2
    cap = [(nose - r * (1 - math.cos(a)), 0, max(r * math.sin(a), 0.5), max(r * math.sin(a), 0.5)) for a in (0.0, 0.5, 0.95, 1.3, math.pi / 2)]
    g.add(loft(cap + [(APEX - 2, 0, r, r), (APEX - 12, 0, 3.6, 2.9), (-12, 0, 2.8, 2.5), (TAIL + 2, 0, 2.2, 2.0), (TAIL, 0, 1.6, 1.4)], BODY, n=10))
    g.add(delta_wing(SPAN, APEX, APEX - TAIL, TIP_LE, TIP_CHORD, 0, t=0.1))
    g.add(tip_fins(SPAN, TIP_LE, TIP_CHORD, 8, 4.5, 0))
    g.line((-SPAN / 2, TIP_LE - TIP_CHORD, 0), (-SPAN / 2, TIP_LE, 0), RED)
    g.line((SPAN / 2, TIP_LE - TIP_CHORD, 0), (SPAN / 2, TIP_LE, 0), GREEN)
    return g


def geran2():
    """Shahed-136 / Geran-2: piston engine in the tail with a pusher propeller."""
    g = airframe()
    g.add(frustum((0, TAIL + 1, 0), (0, TAIL - 3, 0), 2.2, 1.6, BELLY, n=8))
    prop = Geo()
    # Two-bladed pusher propeller around its hub (the part origin), about 0.8 m across.
    for a in (0, math.pi):
        c, s = math.cos(a), math.sin(a)
        prop.face2([(c * 1.0, 0, s * 1.0), (c * 7, 0.4, s * 7 + 1.4 * c), (c * 7, -0.4, s * 7 - 1.4 * c), (c * 1.0, 0.3, -s * 1.0)], PROP)
    return g, prop, (0, TAIL - 4, 0)


def geran3():
    """Shahed-238 / Geran-3: the same airframe with a small turbojet on the back of the tail."""
    g = airframe(LENGTH_NOSE + 2)
    g.add(loft([(-8, 2.2, 0.4, 0.4), (-10, 2.2, 1.9, 1.9), (-26, 2.2, 2.1, 2.1), (TAIL - 3, 2.2, 1.6, 1.6)], NOZZLE, n=8))
    return g, None, None


# ------------------------------------------------------------------------------------------ FP-2

FP2_GREY = Ramp(0xE7, 0xED)
CARBON = Ramp(0xEC, 0xEF)
WOOD = Ramp(0xC2, 0xC6)


def fp2():
    """FP-2: a 4.2 m straight high wing on a boxy pod with a rounded nose, the two-stroke
    engine and its exhaust pipes on top of the pod's tail, a pusher propeller, and two carbon
    booms to the tailplane (metres; scaled to model units)."""
    g = Geo()
    pod = [(1.05, 0.0, 0.04, 0.04), (1.0, 0.0, 0.14, 0.12), (0.9, 0.0, 0.2, 0.18), (0.6, 0.0, 0.21, 0.2),
           (-0.4, 0.0, 0.21, 0.2), (-0.65, 0.03, 0.17, 0.16), (-0.8, 0.05, 0.1, 0.1)]
    g.add(loft(pod, FP2_GREY, n=12, power=3.0))
    # The hatch hump on the pod ahead of the wing.
    g.add(loft([(0.75, 0.17, 0.02, 0.01), (0.65, 0.19, 0.12, 0.05), (0.3, 0.2, 0.14, 0.06), (0.15, 0.18, 0.1, 0.02)], FP2_GREY, n=8, power=3.0))
    g.add(mklib.wing((0, 0.25, 0.21), 0.46, (2.1, 0.23, 0.22), 0.42, FP2_GREY, t=0.12, t_tip=0.1, peak=0.3))
    # The engine behind the wing, the two exhaust pipes along its top.
    g.add(mklib.block(-0.12, 0.12, -0.62, -0.32, 0.12, 0.32, CARBON))
    for x in (-0.07, 0.07):
        g.add(frustum((x, 0.05, 0.3), (x, -0.75, 0.3), 0.035, 0.035, Ramp(0xE4, 0xEA), n=6))
    g.add(frustum((0, -0.62, 0.2), (0, -0.82, 0.2), 0.08, 0.04, CARBON, n=8))
    # The booms from the wing to the tailplane, its small fins under the boom ends.
    for x in (-0.55, 0.55):
        g.add(frustum((x, 0.15, 0.17), (x, -2.0, 0.17), 0.025, 0.025, CARBON, n=6))
    g.add(mklib.wing((0, -1.7, 0.17), 0.3, (0.66, -1.7, 0.17), 0.3, FP2_GREY, t=0.08, peak=0.3))
    for x in (-0.55, 0.55):
        g.face2([(x, -1.72, 0.15), (x, -2.0, 0.15), (x, -2.0, -0.05), (x, -1.85, -0.05)], FP2_GREY)
    g.line((-2.1, 0.21, 0.22), (-2.1, -0.19, 0.22), RED)
    g.line((2.1, 0.21, 0.22), (2.1, -0.19, 0.22), GREEN)
    prop = Geo()
    # A wooden two-bladed pusher propeller, about 0.8 m across.
    for a in (0, math.pi):
        c, s = math.cos(a), math.sin(a)
        prop.face2([(c * 0.04, 0, s * 0.04), (c * 0.4, 0.02, s * 0.4 + 0.05 * c), (c * 0.4, -0.02, s * 0.4 - 0.05 * c), (c * 0.04, 0.02, -s * 0.04)], WOOD)
    return g.scaled(K), prop.scaled(K), (0, -0.84 * K, 0.2 * K)


# ------------------------------------------------------------------------------------- Stork-100

STORK_GREY = Ramp(0xE1, 0xE7)


def stork():
    """Stork-100: a 2 m span, 1.3 m long pale grey airframe, the camera ball under the nose, a
    high wing with rounded tips, a conventional tail and a pusher propeller."""
    g = Geo()
    body = [(0.58, 0.0, 0.015, 0.015), (0.54, 0.0, 0.05, 0.05), (0.45, 0.0, 0.07, 0.075), (0.1, 0.01, 0.075, 0.08),
            (-0.2, 0.02, 0.06, 0.06), (-0.55, 0.035, 0.025, 0.03), (-0.62, 0.04, 0.015, 0.015)]
    g.add(loft(body, STORK_GREY, n=10))
    g.add(frustum((0, 0.4, -0.06), (0, 0.4, -0.1), 0.035, 0.04, Ramp(0xEB, 0xEF), n=8))
    g.add(mklib.wing((0, 0.14, 0.07), 0.24, (0.85, 0.12, 0.075), 0.2, STORK_GREY, t=0.12, peak=0.3))
    # The rounded tips.
    g.add(mklib.wing((0.85, 0.12, 0.075), 0.2, (1.0, 0.07, 0.075), 0.1, STORK_GREY, t=0.1, peak=0.3))
    g.add(mklib.wing((0, -0.5, 0.04), 0.13, (0.26, -0.53, 0.04), 0.09, STORK_GREY, t=0.08, peak=0.3))
    g.face2([(0, -0.47, 0.05), (0, -0.63, 0.05), (0, -0.66, 0.2), (0, -0.58, 0.2)], STORK_GREY)
    g.line((-1.0, 0.07, 0.075), (-1.0, -0.03, 0.075), RED)
    g.line((1.0, 0.07, 0.075), (1.0, -0.03, 0.075), GREEN)
    prop = Geo()
    for a in (0, math.pi):
        c, s = math.cos(a), math.sin(a)
        prop.face2([(c * 0.02, 0, s * 0.02), (c * 0.16, 0.01, s * 0.16 + 0.02 * c), (c * 0.16, -0.01, s * 0.16 - 0.02 * c), (c * 0.02, 0.01, -s * 0.02)], PROP)
    return g.scaled(K), prop.scaled(K), (0, -0.66 * K, 0.04 * K)


# ----------------------------------------------------------------------------------- Interceptor

INT_GREY = Ramp(0xE1, 0xE7)
MOTOR = Ramp(0xEC, 0xEF)
# The turquoise propellers.
INT_PROP = 11


def about_y(geo, a, paint):
    """`geo` rolled by `a` about the fore-aft axis (x towards z), shaded again with `paint`."""
    c, s = math.cos(a), math.sin(a)
    return geo.transformed(lambda p: mklib.Vector((p.x * c - p.z * s, p.y, p.x * s + p.z * c))).recolour(paint)


def interceptor():
    """A 3D-printed quadrotor interceptor, about 0.62 m long: a bullet nose on a round body
    tapering to the tail (the antenna lead out of it), four cropped delta wings in an X on its
    rear half, a nacelle at each tip with a cone ahead and the motor behind, turning a
    three-bladed pusher propeller (metres; scaled to model units)."""
    g = Geo()
    body = [(0.34, 0.0, 0.004, 0.004), (0.33, 0.0, 0.024, 0.024), (0.31, 0.0, 0.038, 0.038), (0.27, 0.0, 0.05, 0.05),
            (0.21, 0.0, 0.056, 0.056), (0.14, 0.0, 0.057, 0.057), (0.0, 0.0, 0.055, 0.055), (-0.12, 0.0, 0.045, 0.045),
            (-0.22, 0.0, 0.028, 0.028), (-0.28, 0.0, 0.012, 0.012)]
    g.add(loft(body, INT_GREY, n=12))
    # The seam between the nose cone and the body.
    for k in range(12):
        a0, a1 = 2 * math.pi * k / 12, 2 * math.pi * (k + 1) / 12
        r = 0.0575
        g.line((r * math.cos(a0), 0.14, r * math.sin(a0)), (r * math.cos(a1), 0.14, r * math.sin(a1)), 0xEF)
    g.line((0, -0.28, 0), (0.0, -0.36, -0.02), 0xEF)
    tip = 0.19
    wing = mklib.wing((0, 0.02, 0), 0.24, (tip, -0.11, 0), 0.13, INT_GREY, t=0.07, mirror=False, peak=0.3)
    nacelle = Geo()
    nacelle.add(frustum((tip, -0.02, 0), (tip, -0.08, 0), 0.003, 0.021, INT_GREY, n=10))
    nacelle.add(frustum((tip, -0.08, 0), (tip, -0.2, 0), 0.021, 0.021, INT_GREY, n=10))
    motor = frustum((tip, -0.2, 0), (tip, -0.238, 0), 0.019, 0.017, MOTOR, n=10)
    props = []
    for a in (math.pi / 4, 3 * math.pi / 4, 5 * math.pi / 4, 7 * math.pi / 4):
        g.add(about_y(wing, a, INT_GREY))
        g.add(about_y(nacelle, a, INT_GREY))
        g.add(about_y(motor, a, MOTOR))
        prop = Geo()
        # Three blades about 0.13 m across round the hub (the part origin).
        for k in range(3):
            b = 2 * math.pi * k / 3 + a
            c, s = math.cos(b), math.sin(b)
            prop.face2([(c * 0.006, 0, s * 0.006), (c * 0.065 - s * 0.012, 0.004, s * 0.065 + c * 0.012),
                        (c * 0.065, -0.004, s * 0.065), (c * 0.006 - s * 0.01, 0.002, s * 0.006 + c * 0.01)], INT_PROP)
        props.append((prop.scaled(K), (tip * math.cos(a) * K, -0.245 * K, tip * math.sin(a) * K)))
    return g.scaled(K), props


# ------------------------------------------------------------------------------------------ X-12

SILVER = Ramp(0xE0, 0xE6)
X12_BLACK = Ramp(0xEC, 0xEF)
ORANGE = Ramp(0x5C, 0x5E)
COPPER = Ramp(0xCE, 0xCF)
INTAKE = 38
# The fuselage's radius.
X12_R = 0.095


def x12():
    """X-12 jet interceptor, about 2.4 m long and 1.4 m across: a slim bare-aluminium tube with
    black carbon panels along its top and bottom, an orange nose cone with a black tip and a
    black band behind it, a carbon cropped-delta wing low on the body with a strake running
    forward, a tall swept fin, the turbojet's intake scoop on the back ahead of it, a ventral
    fin and the copper nozzle at the tail (metres; scaled to model units)."""
    g = Geo()
    r = X12_R
    # The nose cone (black tip, orange, a black band), the body, the tail tapering to the nozzle.
    tip = [(1.2, 0.0, 0.004, 0.004), (1.18, 0.0, 0.03, 0.03), (1.15, 0.0, 0.048, 0.048)]
    cone = [(1.15, 0.0, 0.048, 0.048), (1.1, 0.0, 0.066, 0.066), (1.03, 0.0, 0.08, 0.08), (0.96, 0.0, 0.09, 0.09)]
    band = [(0.96, 0.0, 0.09, 0.09), (0.9, 0.0, r, r)]
    # The carbon panels: three along the top and three along the bottom, with gaps (stations
    # at their ends).
    panels = [(0.82, 0.5), (0.42, 0.08), (0.0, -0.3)]
    ends = [y for p in panels for y in p]
    body = [(0.9, 0.0, r, r)] + [(y, 0.0, r, r) for y in ends] + [(-0.9, 0.0, r, r), (-1.08, 0.0, 0.085, 0.085), (-1.14, 0.0, 0.07, 0.07)]
    g.add(loft(tip, X12_BLACK, n=12, power=2.0))
    g.add(loft(cone, ORANGE, n=12, power=2.0))
    g.add(loft(band, X12_BLACK, n=12, power=2.0))
    hull = loft(body, SILVER, n=12, power=2.0)
    faces = []
    for pts, c in hull.faces:
        m = sum(pts, mklib.Vector()) / len(pts)
        n = mklib.normal(pts)
        flat = abs(n.z) > 0.8
        if flat and any(lo > m.y > hi for lo, hi in panels):
            c = mklib.colour(X12_BLACK, n)
        faces.append((pts, c))
    hull.faces = faces
    g.add(hull)
    g.add(frustum((0, -1.14, 0), (0, -1.22, 0), 0.07, 0.058, COPPER, n=12))
    g.face(mklib.ring((0, -1.222, 0), 0.042, 0.042, 12), INTAKE, centre=(0, -1.1, 0))
    # The strake and the cropped-delta wing, a little under the body's middle.
    z = -0.02
    g.add(mklib.wing((0, 0.8, z), 1.8, (0.17, 0.32, z), 1.32, X12_BLACK, t=0.03, peak=0.4))
    g.add(mklib.wing((0.17, 0.32, z), 1.32, (0.7, -0.72, z), 0.26, X12_BLACK, t=0.035, t_tip=0.04, peak=0.4))
    # The turbojet's intake scoop on the back, its mouth dark.
    g.add(loft([(-0.3, 0.1, 0.055, 0.045), (-0.36, 0.105, 0.062, 0.052), (-0.62, 0.1, 0.065, 0.055), (-0.74, 0.08, 0.05, 0.03)],
               X12_BLACK, n=10, power=3.0))
    g.face(mklib.ring((0, -0.298, 0.1), 0.045, 0.036, 10, power=3.0), INTAKE, centre=(0, -0.4, 0.1))
    # The tall swept fin and the ventral fin.
    g.add(mklib.wing((0, -0.62, r - 0.01), 0.52, (0, -0.98, 0.58), 0.22, X12_BLACK, t=0.04, vertical=True, mirror=False, peak=0.4))
    g.add(mklib.wing((0, -0.82, -r + 0.01), 0.3, (0, -1.0, -0.2), 0.14, X12_BLACK, t=0.05, vertical=True, mirror=False, peak=0.4))
    g.line((-0.7, -0.72, z), (-0.7, -0.98, z), RED)
    g.line((0.7, -0.72, z), (0.7, -0.98, z), GREEN)
    return g.scaled(K)


def model(index, geo, prop=None, prop_at=None):
    name = "drones_%03d" % index
    root = empty(name)
    root["attr"] = 0x81
    root["lod_dists"] = [32769]
    lod = mesh_obj(name + "_lod0", geo, root)
    pts = [p for f, _ in geo.faces for p in f]
    lod["max_dist"] = 32769
    lod["radius"] = int(math.ceil(max(p.length for p in pts)))
    for c, segs in sorted(geo.lines.items()):
        ln = "%s_lod0_lines_pal_%03d" % (name, c)
        lo = bpy.data.objects.new(ln, mklib.lines_mesh(ln, segs, c))
        bpy.context.scene.collection.objects.link(lo)
        lo.parent = lod
    # One propeller, or a list of (propeller, hub).
    props = prop if isinstance(prop, list) else [] if prop is None else [(prop, prop_at)]
    for k, (p, at) in enumerate(props, 1):
        part = mesh_obj("%s_lod0_part%d" % (name, k), p, lod, at)
        part["state_slot"] = 17
        part["axis"] = 2


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    mklib.load_palette(os.path.join(ROOT, "assets", "palettes", "tod_central_europe.ron"))
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    model(GERAN2, *geran2())
    g3, _, _ = geran3()
    model(GERAN3, g3)
    mi24.build("drones_%03d" % HIND)
    model(FP2, *fp2())
    model(STORK, *stork())
    model(INTERCEPTOR, *interceptor())
    model(X12, x12())
    mi8.build("drones_%03d" % HIP)
    bpy.ops.export_scene.gltf(
        filepath=out, export_format="GLB", export_extras=True, export_yup=True, export_texcoords=False,
        export_normals=False, export_materials="EXPORT", use_visible=False, export_animations=False,
        use_mesh_edges=True, use_mesh_vertices=True,
    )


main()
