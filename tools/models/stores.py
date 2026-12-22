"""The external stores hung on the flyable jets' pylons and rails, and their racks (built into
aircraft.blend by aircraft.py, model indices in `WEAPON_MODELS` and `RACKS`).

Every store is drawn at its real size from its three-view (nose along +y, z up), its origin at
its suspension lugs: the top of the body over its centre of gravity, where it touches the rack or
the pylon. Missiles carry their motor flame (`flame`, the `_s14v1` group); bombs, pods and tanks
none. A rack's `mounts` are where its rounds' lugs sit (x, y, z below its own top at the
pylon, m) and their roll (degrees, + turning the round's top to the right), in firing order
backwards (the last round listed leaves first).

Dimensions (m: length, body diameter, span):
    AIM-9M 2.87 x 0.127, canards 0.64, fins 0.63     AIM-120A 3.65 x 0.178, wings 0.53, fins 0.45
    AGM-88A 4.17 x 0.254, wings 1.13, fins 0.64      Penguin Mk 3 3.18 x 0.28, wings 1.0 (folded)
    AGM-84A 3.84 x 0.343, wings and fins 0.91        AGM-65 2.49 x 0.305, wings 0.72
    GBU-12 3.27 x 0.273 (Mk 82), folded wings 0.49   Mk 20 Rockeye 2.34 x 0.335, folded fins 0.44
    Durandal 2.70 x 0.223, fins 0.43                 Mk 82 LDGP 2.21 x 0.273, conical fin 0.38
    Mk 82 Snakeye 2.48 x 0.273, folded Mk 15 0.51    Mk 122 Fireye (Mk 77 class) 3.0 x 0.48
    CBU-72, Mk 35, ISCB-1 (SUU-30 / SUU-49 class) 2.35 x 0.40, fins 0.60
    AGM-114 Hellfire 1.63 x 0.178, wings 0.33
    CBU-105 (SUU-66/B with the WCMD tail kit) 2.34 x 0.40, folded fins 0.62
    AGM-84H SLAM-ER 4.37 x 0.343, wings 2.2 (folded under the body on the pylon), fins 0.91
    AGM-154C JSOW 4.06 x 0.33 (square body), wings 2.69 (folded flat on top on the pylon)
    ADM-160B MALD 2.84 x 0.30, wings 1.71 (folded under the body on the pylon)
    AN/ALQ-99 jammer pod 4.75 x 0.68, its ram-air turbine's propeller 0.75 across
    JP233 dispenser 6.55 x 0.56 x 0.52 (rounded box section), hung well forward of its middle
    recon pod 4.0 x 0.40, 300 US gal tank 4.6 x 0.66, MXU-648 cargo pod 3.4 x 0.48
    Mk 83 LDGP 3.00 x 0.357, conical fin 0.48        Mk 84 LDGP 3.84 x 0.458, conical fin 0.64
    AGM-45 Shrike 3.05 x 0.203, wings 0.914          LAU-10/A (four 5 in Zunis) 2.36 x 0.36
    BGM-109 Tomahawk 5.56 x 0.52, wings 2.67 (6.25 with its booster)
    RIM-174 SM-6 6.55 x 0.34 with its 0.53 m Mk 72 booster; AIM-174B (and the SM-2MR) without it

The Tomahawk and the SM-6 / AIM-174B are contributed models (assets-src/blend/tomahawk.blend,
sm6.blend, by JustMob), drawn in their own scale with the nose towards -y: `contributed_missile`
turns them round and scales them to their real length.
"""

import math
import os
import re

from mathutils import Matrix, Vector

import mklib
from mklib import Geo, Ramp, block, frustum, hexa, loft, wing

WHITE = Ramp(224, 229)
MISSILE = Ramp(224, 231)
GREY = Ramp(227, 233)
NAVY = Ramp(228, 235)
DARK = Ramp(235, 239)
OLIVE = Ramp(165, 173)
ALUMINIUM = Ramp(224, 228)
JET_GREY = Ramp(231, 237)
YELLOW = Ramp(197, 201)
BROWN = Ramp(204, 207)
RED = Ramp(214, 219)
GLASS = Ramp(152, 156)
BLACK = 239
FLAME = 13


class Store:
    def __init__(self, body, flame=None, groups=()):
        # `groups`: (slot, value, geo) parts drawn while the model's state slot has that value
        # (the SLAM-ER's wings folded on the pylon, open in flight).
        self.body, self.flame, self.groups = body, flame, list(groups)


def body(stations, paint, n=10, bands=()):
    """A body of revolution about the y axis from (y, radius) stations, nose first; `bands` are
    (y0, y1, paint) rings painted over it."""
    g = Geo()
    for (ya, ra), (yb, rb) in zip(stations, stations[1:]):
        if abs(ya - yb) < 1e-6:
            if abs(ra - rb) > 1e-6:
                g.add(ring_face(ya, ra, rb, paint, n))
            continue
        p = paint
        for y0, y1, c in bands:
            if min(y0, y1) <= (ya + yb) / 2 <= max(y0, y1):
                p = c
        g.add(frustum((0, ya, 0), (0, yb, 0), max(ra, 0.004), max(rb, 0.004), p, n, caps=False))
    # The tail's end closed.
    y, r = stations[-1]
    if r > 0.004:
        g.add(frustum((0, y + 0.001, 0), (0, y, 0), r, r, paint, n, caps=True))
    return g


def ring_face(y, r0, r1, paint, n):
    """A flat ring at station y between radii r0 and r1 (a step in a body)."""
    g = Geo()
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        pts = [(r0 * math.cos(a0), y, r0 * math.sin(a0)), (r1 * math.cos(a0), y, r1 * math.sin(a0)),
               (r1 * math.cos(a1), y, r1 * math.sin(a1)), (r0 * math.cos(a1), y, r0 * math.sin(a1))]
        g.face2(pts, paint)
    return g


def fins(g, y0, y1, r, height, paint, n=4, rot=45.0, tip=None, thick=0.012):
    """`n` thin fins round a body of radius `r`: root chord from y0 back to y1, `height` out
    from the body; the tip chord (`tip`: (y0, y1)) defaults to a clipped delta's."""
    t0, t1 = tip if tip else (y1 + (y0 - y1) * 0.25, y1)
    for k in range(n):
        a = math.radians(rot + k * 360.0 / n)
        d = Vector((math.cos(a), 0.0, math.sin(a)))
        side = Vector((-math.sin(a), 0.0, math.cos(a))) * (thick / 2)
        root0, root1 = Vector((0, y0, 0)) + d * r, Vector((0, y1, 0)) + d * r
        tip0 = Vector((0, t0, 0)) + d * (r + height)
        tip1 = Vector((0, t1, 0)) + d * (r + height)
        g.add(hexa([root0 - side, root1 - side, tip1 - side, tip0 - side,
                    root0 + side, root1 + side, tip1 + side, tip0 + side], paint))


def hang(g, lug_y, r):
    """The store moved so its lugs (on top of the body at lug_y) are its origin."""
    return g.transformed(lambda p: Vector((p.x, p.y - lug_y, p.z - r)))


def lugs(g, lug_y, r, spacing=0.356, paint=DARK):
    """The two suspension lugs on top of the body (14 in apart)."""
    for y in (lug_y + spacing / 2, lug_y - spacing / 2):
        g.add(block(-0.012, 0.012, y - 0.02, y + 0.02, r - 0.01, r + 0.004, paint))


def motor_flame(y, r, length):
    return frustum((0, y, 0), (0, y - length, 0), r * 0.75, r * 0.15, FLAME, 6)


# ---------------------------------------------------------------------------------------------
# Missiles


def aim9():
    """AIM-9M: the seeker dome, the double-delta canards, the long motor with the yellow (live
    warhead) and brown (live motor) bands, the clipped tail fins with their rollerons."""
    L, r = 2.87, 0.0635
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.04, 0.035), (n - 0.10, 0.055), (n - 0.16, r), (t, r)], MISSILE,
             bands=[(n - 0.62, n - 0.70, YELLOW), (n - 1.10, n - 1.18, BROWN)])
    g.add(body([(n + 0.005, 0.0), (n - 0.05, 0.04)], GLASS, n=8))
    fins(g, n - 0.30, n - 0.58, r, 0.256, MISSILE, tip=(n - 0.50, n - 0.58))
    fins(g, t + 0.38, t + 0.02, r, 0.25, MISSILE, tip=(t + 0.16, t + 0.02))
    lugs(g, 0.0, r, spacing=0.9)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 1.1), 0.0, r))


def aim120():
    """AIM-120A: the ogive radome, the small mid-body wings and the tail control fins."""
    L, r = 3.65, 0.089
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.10, 0.045), (n - 0.30, 0.078), (n - 0.50, r), (t, r)], WHITE,
             bands=[(n - 0.95, n - 1.02, YELLOW), (n - 1.75, n - 1.82, BROWN)])
    fins(g, n - 1.50, n - 1.95, r, 0.176, WHITE, tip=(n - 1.85, n - 1.95))
    fins(g, t + 0.32, t + 0.02, r, 0.135, WHITE, tip=(t + 0.14, t + 0.02))
    lugs(g, 0.0, r, spacing=1.0)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 1.3), 0.0, r))


def harm():
    """AGM-88A HARM: the long radome, the big double-delta wings mid-body, the tail fins."""
    L, r = 4.17, 0.127
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.15, 0.05), (n - 0.45, 0.10), (n - 0.75, r), (t, r)], MISSILE,
             bands=[(n - 1.15, n - 1.25, YELLOW), (n - 2.55, n - 2.65, BROWN)])
    fins(g, n - 1.20, n - 2.25, r, 0.44, MISSILE, tip=(n - 1.95, n - 2.25))
    fins(g, t + 0.36, t + 0.02, r, 0.19, MISSILE, tip=(t + 0.14, t + 0.02))
    lugs(g, 0.0, r, spacing=1.2)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 1.3), 0.0, r))


def aim54():
    """AIM-54C Phoenix: the big white body, its ogive radome, the four long low wings along the
    rear half and the control fins at its tail."""
    L, r = 3.96, 0.19
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.12, 0.08), (n - 0.40, 0.155), (n - 0.75, r), (t + 0.10, r), (t, 0.17)], WHITE,
             bands=[(n - 1.10, n - 1.18, YELLOW), (n - 2.20, n - 2.28, BROWN)])
    fins(g, n - 1.55, t + 0.55, r, 0.17, WHITE, tip=(t + 0.75, t + 0.55))
    fins(g, t + 0.42, t + 0.03, r, 0.24, WHITE, tip=(t + 0.18, t + 0.03))
    lugs(g, 0.0, r, spacing=1.0)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, 0.15, 1.6), 0.0, r))


def aim7():
    """AIM-7M Sparrow: the white body with its ogive radome, the big delta wings at mid-body that
    steer it, the fixed tail fins."""
    L, r = 3.66, 0.1015
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.10, 0.045), (n - 0.32, 0.085), (n - 0.55, r), (t, r)], WHITE,
             bands=[(n - 0.85, n - 0.93, YELLOW), (n - 2.05, n - 2.13, BROWN)])
    fins(g, n - 1.05, n - 1.65, r, 0.40, WHITE, tip=(n - 1.52, n - 1.65))
    fins(g, t + 0.38, t + 0.02, r, 0.30, WHITE, tip=(t + 0.14, t + 0.02))
    lugs(g, 0.0, r, spacing=0.9)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 1.2), 0.0, r))


def shrike():
    """AGM-45 Shrike: a Sparrow-sized white body, the grey ogive radome of its seeker, the four
    big cropped delta wings at mid-body that steer it, the small fixed tail fins."""
    L, r = 3.05, 0.1015
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.12, 0.045), (n - 0.35, 0.085), (n - 0.55, r), (t, r)], WHITE,
             bands=[(n - 0.80, n - 0.88, YELLOW), (n - 2.05, n - 2.13, BROWN)])
    g.add(body([(n + 0.004, 0.0), (n - 0.12, 0.049), (n - 0.33, 0.087)], GREY, n=10))
    fins(g, n - 1.15, n - 1.85, r, 0.355, WHITE, tip=(n - 1.62, n - 1.85))
    fins(g, t + 0.30, t + 0.02, r, 0.13, WHITE, tip=(t + 0.12, t + 0.02))
    lugs(g, 0.0, r, spacing=0.9)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 1.1), 0.0, r))


def penguin():
    """Penguin Mk 3: the pointed IR seeker, the small canards, the four wings folded to fit
    under the wing, the rear body tapering to the motor."""
    L, r = 3.18, 0.14
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.10, 0.06), (n - 0.40, 0.12), (n - 0.60, r), (t + 0.25, r), (t, 0.10)], NAVY,
             bands=[(n - 0.95, n - 1.05, YELLOW)])
    g.add(body([(n + 0.004, 0.0), (n - 0.08, 0.05)], GLASS, n=8))
    fins(g, n - 0.55, n - 0.75, r, 0.10, NAVY, tip=(n - 0.70, n - 0.75))
    fins(g, t + 1.10, t + 0.30, r, 0.24, NAVY, tip=(t + 0.55, t + 0.30))
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, 0.10, 1.2), 0.0, r))


def harpoon():
    """AGM-84A Harpoon: the radome, the body with the cruise wings aft and the tail fins
    behind them, the turbojet's flush intake under the body."""
    L, r = 3.84, 0.1715
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.15, 0.08), (n - 0.40, 0.15), (n - 0.60, r), (t + 0.10, r), (t, 0.12)], GREY,
             bands=[(n - 0.70, n - 0.78, YELLOW)])
    g.add(body([(n + 0.003, 0.0), (n - 0.12, 0.07)], DARK, n=8))
    fins(g, -0.20, -0.75, r, 0.29, GREY, tip=(-0.55, -0.75))
    fins(g, t + 0.40, t + 0.08, r, 0.29, GREY, tip=(t + 0.25, t + 0.08))
    # The intake's scoop under the middle.
    g.add(block(-0.10, 0.10, -0.55, -1.15, -r - 0.07, -r + 0.02, DARK, taper_y=0.0))
    lugs(g, 0.0, r, spacing=0.76)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, 0.12, 1.1), 0.0, r))


# The SLAM-ER's wing state slot (`src/stores.rs` WINGS_SLOT): 0 folded, 1 open.
WINGS_SLOT = 15


# The SLAM-ER's nose: from the full body this far (m) to the prow's tip.
SLAM_NOSE = 0.40


def slam_nose(n, r, segments=32):
    """The SLAM-ER's nose (the user's reference views): seen from above it tapers to the prow,
    where the two flat dark seeker windows meet; seen from the side the prow leans back from
    its top at the tip, so the windows look forward and down; seen from ahead they are wide
    at the top and narrower at their flat bottom, with a divider down the prow. Above them
    the top rounds back into the body, below them the chin."""
    g = Geo()
    y0 = n - SLAM_NOSE
    # The prow's top (the tip) and foot on the centreline, the windows' top corners outboard
    # and back, their bottom corners on the windows' planes.
    T = Vector((0.0, n, 0.49 * r))
    P = Vector((0.0, n - 0.10, -0.78 * r))
    windows = []
    for s in (1, -1):
        C = Vector((s * 0.65 * r, n - 0.07, 0.45 * r))
        nrm = (C - T).cross(P - T)
        D = Vector((s * 0.36 * r, 0.0, -0.78 * r))
        D.y = T.y - (nrm.x * (D.x - T.x) + nrm.z * (D.z - T.z)) / nrm.y
        windows.append((C, D))
    (CR, DR), (CL, DL) = windows
    # The windows' outline seen from ahead (x, z), round the axis.
    outline = [T, CR, DR, P, DL, CL]

    def on_outline(a):
        """Where a ray from the axis at angle `a` (from +x, z up) meets the outline."""
        d = (math.cos(a), math.sin(a))
        for p, q in zip(outline, outline[1:] + outline[:1]):
            ex, ez = q.x - p.x, q.z - p.z
            det = d[0] * (-ez) - d[1] * (-ex)
            if abs(det) < 1e-12:
                continue
            u = (p.x * (-ez) - p.z * (-ex)) / det
            v = (d[0] * p.z - d[1] * p.x) / det
            if u > 0 and -1e-9 <= v <= 1 + 1e-9:
                return p + (q - p) * v
        raise ValueError(a)

    rings = []
    for k in range(segments):
        a = 2 * math.pi * k / segments
        o = on_outline(a)
        ring = Vector((r * math.cos(a), y0, r * math.sin(a)))
        ro = math.hypot(o.x, o.z)
        mids = []
        for f, w in ((0.30, 0.80), (0.65, 0.96)):
            rad = ro + (r - ro) * w
            mids.append(Vector((rad * math.cos(a), o.y + (y0 - o.y) * f, rad * math.sin(a))))
        rings.append([o] + mids + [ring])
    for k in range(segments):
        a, b = rings[k], rings[(k + 1) % segments]
        for i in range(len(a) - 1):
            g.face2([a[i], a[i + 1], b[i + 1], b[i]], WHITE)
    for C, D in windows:
        g.face2([T, C, D, P], DARK)
    side = Vector((0.006, 0.0, 0.0))
    fwd = Vector((0.0, 0.004, 0.0))
    g.add(hexa([P - side, P + side, T + side, T - side,
                P - side + fwd, P + side + fwd, T + side + fwd, T - side + fwd], GREY))
    return g


def slamer():
    """AGM-84H SLAM-ER (the user's reference views: side 225 px/m, plan 209 px/m): the nose with
    its two flat seeker windows (`slam_nose`), the yellow band ahead of the wing and the dark
    red one by the tail, the raised strip along the top, the wing glove under the middle that
    the swept wings open from in flight (folded back flat under the body on the pylon), the X
    tail fins and the black exhaust in the tapered tail."""
    L, r = 4.37, 0.1715
    n, t = L / 2, -L / 2

    def back(m):
        """A station `m` metres behind the nose's tip."""
        return n - m

    y0 = n - SLAM_NOSE
    g = body([(y0, r), (back(4.20), r), (t + 0.06, 0.15), (t, 0.13)], WHITE,
             bands=[(back(1.40), back(1.45), YELLOW), (back(3.98), back(4.03), Ramp(212, 215))])
    g.add(slam_nose(n, r))
    # The exhaust.
    g.add(frustum((0, t + 0.001, 0), (0, t - 0.02, 0), 0.10, 0.09, BLACK, 10))
    # The raised strip along the top behind the lugs.
    g.add(block(-0.05, 0.05, back(2.90), back(2.10), r - 0.01, r + 0.003, WHITE))
    fins(g, back(4.02), back(4.35), r, 0.29, GREY, tip=(back(4.22), back(4.35)))
    # The wing glove under the middle: a shallow fairing, its front tapered.
    g.add(hexa([(-0.15, back(1.72), -r + 0.06), (0.15, back(1.72), -r + 0.06),
                (0.17, back(2.40), -r + 0.06), (-0.17, back(2.40), -r + 0.06),
                (-0.10, back(1.80), -r - 0.06), (0.10, back(1.80), -r - 0.06),
                (0.15, back(2.38), -r - 0.07), (-0.15, back(2.38), -r - 0.07)], WHITE))
    lugs(g, 0.0, r, spacing=0.762)
    # The wings: open, swept back from the glove (root chord 1.82..2.35 m, the tips 1.10 m
    # out at 2.73..2.92 m); folded, two flat blades from the glove back under the body.
    open_ = Geo()
    open_.add(wing((0.14, back(1.82), -r - 0.03), 0.53, (1.10, back(2.73), -r - 0.01), 0.19,
                   GREY, t=0.05))
    folded = Geo()
    for s in (-1, 1):
        z0, z1 = -r - 0.075, -r - 0.055
        folded.add(hexa([(s * 0.02, back(2.38), z0), (s * 0.14, back(2.38), z0),
                         (s * 0.10, back(3.05), z0), (s * 0.02, back(3.05), z0),
                         (s * 0.02, back(2.38), z1), (s * 0.14, back(2.38), z1),
                         (s * 0.10, back(3.05), z1), (s * 0.02, back(3.05), z1)], GREY))
    return Store(hang(g, 0.0, r), groups=[(WINGS_SLOT, 0, hang(folded, 0.0, r)),
                                          (WINGS_SLOT, 1, hang(open_, 0.0, r))])


def jsow():
    """AGM-154C JSOW: the long square-sectioned glide body with rounded edges, the faceted nose
    with the dark IIR seeker window, the six small tail fins, the yellow band (live warhead);
    the wing pair lies folded flat along the top on the pylon and swings out across it in
    flight (span 2.69 m)."""
    L, r = 4.06, 0.165
    n, t = L / 2, -L / 2
    g = loft([(n, -0.03, 0.035, 0.03), (n - 0.30, -0.01, 0.12, 0.12), (n - 0.70, 0.0, r, r),
              (t + 0.25, 0.0, r, r), (t, 0.0, 0.12, 0.12)], GREY, n=16, power=6.0)
    g.add(frustum((0, t + 0.001, 0), (0, t, 0), 0.12, 0.12, GREY, 16))
    g.add(block(-0.025, 0.025, n - 0.012, n + 0.004, -0.055, -0.005, DARK))
    g.add(block(-r - 0.002, r + 0.002, n - 1.00, n - 1.08, -r - 0.002, r - 0.02, YELLOW))
    fins(g, t + 0.40, t + 0.04, 0.13, 0.12, GREY, n=6, rot=30.0, tip=(t + 0.14, t + 0.04))
    # The lugs stand on the folded wing pack (its top is the store's top at the pylon).
    top = r + 0.025
    lugs(g, 0.0, top - 0.004, spacing=0.762)
    # The wing's pivot fairing on top, ahead of the lugs.
    g.add(block(-0.06, 0.06, 0.45, 0.70, r - 0.01, top, GREY))
    folded = Geo()
    for sx in (-1, 1):
        folded.add(block(sx * 0.03, sx * 0.13, -1.55, 0.62, r + 0.002, r + 0.022, GREY))
    open_ = Geo()
    open_.add(wing((0.06, 0.64, r + 0.015), 0.40, (1.345, 0.40, r + 0.015), 0.26, GREY, t=0.05))
    return Store(hang(g, 0.0, top), groups=[(WINGS_SLOT, 0, hang(folded, 0.0, top)),
                                            (WINGS_SLOT, 1, hang(open_, 0.0, top))])


def mald():
    """ADM-160B MALD: the slim decoy body with its rounded nose, the turbojet's flush inlet
    under the tail, the twin tail fins canted out on top and the small fin below; the wings
    lie folded under the body on the pylon and open swept back in flight (span 1.71 m)."""
    L, r = 2.84, 0.15
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.05, 0.07), (n - 0.20, 0.12), (n - 0.40, r), (t + 0.30, r),
              (t, 0.08)], WHITE, bands=[(n - 0.62, n - 0.68, YELLOW)])
    # The engine's inlet under the rear body, and its exhaust.
    g.add(hexa([(-0.07, t + 0.95, -r + 0.02), (0.07, t + 0.95, -r + 0.02),
                (0.07, t + 0.35, -r + 0.02), (-0.07, t + 0.35, -r + 0.02),
                (-0.06, t + 0.90, -r - 0.06), (0.06, t + 0.90, -r - 0.06),
                (0.07, t + 0.35, -r - 0.07), (-0.07, t + 0.35, -r - 0.07)], WHITE))
    g.add(block(-0.055, 0.055, t + 0.90, t + 0.91, -r - 0.055, -r + 0.01, BLACK))
    g.add(frustum((0, t + 0.001, 0), (0, t - 0.015, 0), 0.06, 0.05, BLACK, 10))
    fins(g, t + 0.42, t + 0.05, 0.10, 0.24, GREY, n=2, rot=50.0, tip=(t + 0.18, t + 0.05))
    fins(g, t + 0.38, t + 0.08, 0.10, 0.12, GREY, n=1, rot=270.0, tip=(t + 0.16, t + 0.08))
    lugs(g, 0.0, r)
    open_ = Geo()
    open_.add(wing((0.12, 0.30, -r + 0.03), 0.32, (0.855, -0.15, -r + 0.03), 0.16, GREY, t=0.05))
    folded = Geo()
    for sx in (-1, 1):
        z0, z1 = -r - 0.035, -r - 0.015
        folded.add(hexa([(sx * 0.02, 0.30, z0), (sx * 0.12, 0.30, z0),
                         (sx * 0.09, -0.55, z0), (sx * 0.02, -0.55, z0),
                         (sx * 0.02, 0.30, z1), (sx * 0.12, 0.30, z1),
                         (sx * 0.09, -0.55, z1), (sx * 0.02, -0.55, z1)], GREY))
    return Store(hang(g, 0.0, r), groups=[(WINGS_SLOT, 0, hang(folded, 0.0, r)),
                                          (WINGS_SLOT, 1, hang(open_, 0.0, r))])


def alq99():
    """AN/ALQ-99 tactical jamming pod: the fat round pod, the ram-air turbine's hub and its
    two-bladed propeller at the nose, the antenna radomes under it fore and aft, the cooling
    scoops along its sides."""
    L, r = 4.75, 0.34
    n, t = L / 2, -L / 2
    g = body([(n, 0.12), (n - 0.25, 0.28), (n - 0.55, r), (t + 0.40, r), (t, 0.20)], WHITE,
             bands=[(n - 0.60, n - 0.66, GREY)])
    g.add(frustum((0, n + 0.12, 0), (0, n - 0.02, 0), 0.04, 0.12, DARK, n=8))
    for a in (0.0, math.pi):
        ca, sa = math.cos(a), math.sin(a)
        g.add(hexa([(ca * 0.04 - sa * 0.03, n + 0.06, sa * 0.04 + ca * 0.03),
                    (ca * 0.37 - sa * 0.05, n + 0.06, sa * 0.37 + ca * 0.05),
                    (ca * 0.37 + sa * 0.05, n + 0.06, sa * 0.37 - ca * 0.05),
                    (ca * 0.04 + sa * 0.03, n + 0.06, sa * 0.04 - ca * 0.03),
                    (ca * 0.04 - sa * 0.03, n + 0.09, sa * 0.04 + ca * 0.03),
                    (ca * 0.37 - sa * 0.05, n + 0.09, sa * 0.37 + ca * 0.05),
                    (ca * 0.37 + sa * 0.05, n + 0.09, sa * 0.37 - ca * 0.05),
                    (ca * 0.04 + sa * 0.03, n + 0.09, sa * 0.04 - ca * 0.03)], DARK))
    for y0, y1 in ((n - 1.2, n - 0.7), (t + 0.6, t + 1.2)):
        g.add(block(-0.16, 0.16, y0, y1, -r - 0.10, -r + 0.05, GREY, taper=0.05))
    for sx in (-1, 1):
        g.add(block(sx * r - 0.03, sx * r + 0.03, -0.6, 0.4, -0.08, 0.08, GREY))
    lugs(g, 0.0, r, spacing=0.762)
    return Store(hang(g, 0.0, r))


def jp233():
    """JP233 airfield attack dispenser: the long box-sectioned container with rounded edges,
    its blunt faired nose and short tail cone; the forward section with the HB-876 mines'
    many small ejection ports underneath, the aft one with the SG-357 bomblets' two rows of
    larger tubes, the joint between them and the yellow live bands. Hung from its lugs well
    forward of its middle: on the Tornado's forward shoulder pylon it reaches back over the aft
    one."""
    hw, hh = 0.28, 0.26
    n, t = 1.40, -5.15
    g = loft([(n, 0.0, 0.10, 0.09), (n - 0.15, 0.0, 0.20, 0.19), (n - 0.45, 0.0, hw, hh),
              (t + 0.35, 0.0, hw, hh), (t + 0.05, 0.0, 0.22, 0.20), (t, 0.0, 0.18, 0.16)],
             OLIVE, n=16, power=5.0)
    g.add(frustum((0, n + 0.001, 0), (0, n, 0), 0.10, 0.10, OLIVE, 16, r0b=0.09, r1b=0.09))
    g.add(frustum((0, t + 0.001, 0), (0, t, 0), 0.18, 0.18, DARK, 16, r0b=0.16, r1b=0.16))
    # The joint of the mine and the bomblet sections, the yellow bands fore and aft of it.
    joint = -1.55
    for y0, y1, c in ((joint + 0.02, joint - 0.02, DARK), (n - 0.55, n - 0.65, YELLOW),
                      (joint - 0.20, joint - 0.30, YELLOW)):
        g.add(block(-hw - 0.003, hw + 0.003, y1, y0, -hh - 0.003, hh + 0.003, c))
    # The mines' ports: four rows of small ones under the forward section.
    for row in range(4):
        x = -0.18 + row * 0.12
        y = n - 0.80
        while y > joint + 0.15:
            g.add(block(x - 0.035, x + 0.035, y - 0.07, y, -hh - 0.006, -hh + 0.01, BLACK))
            y -= 0.12
    # The bomblets' tubes: two rows of larger round ports under the aft section.
    for x in (-0.12, 0.12):
        y = joint - 0.45
        while y > t + 0.45:
            g.add(block(x - 0.07, x + 0.07, y - 0.14, y, -hh - 0.006, -hh + 0.01, BLACK))
            y -= 0.22
    # The strongback along the top the lugs sit in.
    g.add(block(-0.08, 0.08, -0.60, 0.60, hh - 0.01, hh + 0.03, OLIVE))
    lugs(g, 0.0, hh + 0.03, spacing=0.762)
    return Store(hang(g, 0.0, hh + 0.03))


def lau131():
    """LAU-131/A: the 7-tube launcher of 70 mm rockets: a short olive cylinder, its front and
    back faces showing the seven tube mouths (one in the middle, six round it), the strongback
    with its lugs on top; the same pod for the Hydra 70 and the APKWS."""
    r, n, t = 0.13, 0.78, -0.86
    g = body([(n, r - 0.01), (n - 0.02, r), (t + 0.02, r), (t, r - 0.01)], OLIVE, n=16,
             bands=[(n - 0.10, n - 0.16, DARK), (t + 0.16, t + 0.10, DARK)])
    g.add(frustum((0, n + 0.001, 0), (0, n, 0), r - 0.01, r - 0.01, DARK, 16))
    g.add(frustum((0, t, 0), (0, t - 0.001, 0), r - 0.01, r - 0.01, DARK, 16))
    tubes = [(0.0, 0.0)] + [(0.078 * math.cos(math.radians(a)), 0.078 * math.sin(math.radians(a)))
                            for a in range(0, 360, 60)]
    for x, z in tubes:
        for y in (n + 0.002, t - 0.003):
            g.add(frustum((x, y + 0.001, z), (x, y, z), 0.033, 0.033, BLACK, 8))
    # The strongback the lugs sit in.
    g.add(block(-0.05, 0.05, -0.30, 0.30, r - 0.02, r + 0.025, OLIVE))
    lugs(g, 0.0, r + 0.025)
    return Store(hang(g, 0.0, r + 0.025))


def lau10():
    """LAU-10/A: the four-tube launcher of 5 in Zuni rockets: a long white cylinder, its front
    and back faces showing the four tube mouths, the strongback with its lugs on top."""
    r, n, t = 0.18, 1.18, -1.18
    g = body([(n, r - 0.012), (n - 0.03, r), (t + 0.03, r), (t, r - 0.012)], WHITE, n=16,
             bands=[(n - 0.14, n - 0.22, DARK), (t + 0.22, t + 0.14, DARK)])
    g.add(frustum((0, n + 0.001, 0), (0, n, 0), r - 0.012, r - 0.012, DARK, 16))
    g.add(frustum((0, t, 0), (0, t - 0.001, 0), r - 0.012, r - 0.012, DARK, 16))
    for x in (-0.07, 0.07):
        for z in (-0.07, 0.07):
            for y in (n + 0.002, t - 0.003):
                g.add(frustum((x, y + 0.001, z), (x, y, z), 0.06, 0.06, BLACK, 10))
    # The strongback the lugs sit in.
    g.add(block(-0.06, 0.06, -0.40, 0.40, r - 0.02, r + 0.03, WHITE))
    lugs(g, 0.0, r + 0.03)
    return Store(hang(g, 0.0, r + 0.03))


# ---------------------------------------------------------------------------------------------
# Strike missiles flown as aircraft (crates/stealth-sim/src/strike_missiles.rs): centred on
# their middle, nose +y.


def ballistic(L, r, paint, nose_frac, band=None, fin_h=0.3):
    """A ballistic missile: the cylinder, the ogive nose, four small tail fins, its motor flame."""
    n, t = L / 2, -L / 2
    nose = L * nose_frac
    stations = [(n, 0.0), (n - nose * 0.25, r * 0.45), (n - nose * 0.6, r * 0.85), (n - nose, r), (t, r)]
    g = body(stations, paint, n=12, bands=[band] if band else ())
    fins(g, t + L * 0.14, t + 0.05, r, fin_h, DARK, tip=(t + L * 0.07, t + 0.05))
    return Store(g, motor_flame(t, r, 3.0))


def iskander_9m723():
    """9M723 (Iskander-M): 7.3 m, 0.92 m across, a long slender nose, olive with a dark band."""
    return ballistic(7.3, 0.46, OLIVE, 0.38, band=(-1.0, -1.2, DARK), fin_h=0.28)


def fp7_missile():
    """FP-7: a slimmer, longer ballistic missile in light grey, its fins larger."""
    return ballistic(8.6, 0.44, JET_GREY, 0.3, band=(1.6, 1.4, DARK), fin_h=0.38)


def kh101():
    """Kh-101: 7.45 m, the faceted stealthy body, the wings out, the engine under the tail."""
    L, hw, hh = 7.45, 0.36, 0.34
    n, t = L / 2, -L / 2
    g = loft([(n, 0.0, 0.05, 0.04), (n - 0.6, 0.0, hw * 0.8, hh * 0.7), (n - 1.4, 0.0, hw, hh),
              (t + 0.4, 0.0, hw, hh), (t, 0.0, hw * 0.7, hh * 0.6)], DARK, n=8, power=2.0)
    g.add(wing((0, 0.6, 0.0), 0.75, (1.6, 0.35, 0.0), 0.45, DARK, t=0.05))
    # The turbofan dropped out under the tail, the tail fins.
    g.add(frustum((0, t + 1.6, -hh - 0.12), (0, t + 0.2, -hh - 0.12), 0.18, 0.2, BLACK, 10))
    fins(g, t + 0.7, t + 0.05, hw * 0.8, 0.4, DARK, n=3, rot=90.0)
    return Store(g)


def flamingo_nacelle(y0, y1, r, z, paint):
    """The Flamingo's turbofan nacelle along y from its intake (`y1`, front) back to its nozzle
    (`y0`): rounded and tapered in at the intake, full over its middle, narrowing aft to a short
    bare metal nozzle; its centre `z` up."""
    L = y1 - y0
    g = body([(y1, r * 0.55), (y1 - L * 0.04, r * 0.85), (y1 - L * 0.12, r), (y0 + L * 0.22, r),
              (y0 + L * 0.08, r * 0.82), (y0 + L * 0.06, r * 0.72)], paint, n=14)
    g.add(body([(y0 + L * 0.06, r * 0.66), (y0, r * 0.6)], ALUMINIUM, n=14))
    # The dark intake face and exhaust.
    g.add(frustum((0, y1 + 0.001, 0), (0, y1, 0), r * 0.45, r * 0.45, BLACK, 14))
    g.add(frustum((0, y0, 0), (0, y0 - 0.001, 0), r * 0.5, r * 0.5, BLACK, 14))
    return g.transformed(lambda p: Vector((p.x, p.y, p.z + z)))


def flamingo_fp5():
    """Flamingo (FP-5): 12.5 m of round fuselage with a long tapered nose and a rounded tail cone,
    straight wings a little ahead of its middle, the turbofan in a nacelle sitting on top of the
    rear fuselage (on a fairing), two fins angled down under the tail; dark grey."""
    L, r = 12.5, 0.6
    n, t = L / 2, -L / 2
    paint = DARK
    g = body([(n, 0.0), (n - 0.35, 0.22), (n - 1.0, 0.45), (n - 1.9, r), (t + 1.4, r),
              (t + 0.7, r * 0.82), (t + 0.25, r * 0.5), (t, 0.12)], paint, n=14)
    g.add(wing((0, 1.2, 0.0), 1.1, (3.0, 0.95, 0.0), 0.8, paint, t=0.08))
    # The nacelle over the rear third, its nozzle short of the tail cone, and its fairing.
    ny0, ny1, nr = t + 0.6, t + 5.4, 0.5
    g.add(flamingo_nacelle(ny0, ny1, nr, r + nr - 0.12, paint))
    g.add(block(-0.32, 0.32, ny0 + 0.9, ny1 - 0.6, r * 0.6, r + 0.25, paint, taper=0.1))
    # Two fins angled 45 degrees down either side under the tail.
    # An X tail on the fuselage: two fins angled 45 degrees down and two mirroring them up and
    # out (clear of the nacelle above).
    for rot in (45.0, 135.0, 225.0, 315.0):
        fins(g, t + 1.5, t + 0.35, r * 0.75, 0.75, paint, n=1, rot=rot, tip=(t + 0.9, t + 0.4), thick=0.05)
    # The solid rocket booster slung under the rear fuselage for the launch (state slot 15 = 0;
    # dropped after its burn), its nozzle tilted down so it pushes through the centre of mass,
    # and its flame (slot 14).
    br, bz, b0, b1 = 0.3, -(r + 0.34), t + 0.5, t + 3.9
    booster = body([(b1, 0.05), (b1 - 0.4, br * 0.8), (b1 - 0.7, br), (b0 + 0.3, br), (b0, br * 0.8)], GREY, n=12)
    booster.add(frustum((0, b0, 0), (0, b0 - 0.35, -0.08), br * 0.6, br * 0.75, DARK, 10))
    booster = booster.transformed(lambda p: Vector((p.x, p.y, p.z + bz)))
    for y in (b0 + 0.8, b1 - 1.0):
        booster.add(block(-0.06, 0.06, y - 0.15, y + 0.15, bz + br - 0.05, -r * 0.8, DARK))
    flame = frustum((0, b0 - 0.35, bz - 0.08), (0, b0 - 3.5, bz - 0.9), br * 0.6, br * 0.15, FLAME, 8)
    return Store(g, flame, groups=[(15, 0, booster)])


BLEND = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets-src", "blend")


def contributed_missile(blend, names, length, y0, y1, axis_z, paints):
    """The objects `names` of a contributed missile file as Geos in metres, nose +y, about the
    middle of its body's axis: the file has the nose at `y0` and the tail at `y1` (its own
    units, `length` m apart) and the body's axis at height `axis_z`."""
    faces = mklib.contributed(os.path.join(BLEND, blend), names)
    k, mid = length / (y1 - y0), (y0 + y1) / 2

    def metres(p):
        return Vector((-p.x * k, -(p.y - mid) * k, (p.z - axis_z) * k))

    return [mklib.painted(faces[n], paints, metres) for n in names]


# The Rafale's stores (contributed: ALI1388's high-poly Rafale, tools/models/rafale_source.py puts
# them in assets-src/blend/rafale.blend in metres, nose +y, their lugs (the body's top halfway
# along) at the origin): paints of its roles.
RAFALE_STORE_PAINTS = {232: GREY, 226: WHITE, 235: DARK, 239: DARK}
MICA_RADIUS, HAMMER_RADIUS, RAFALE_TANK_RADIUS = 0.08, 0.1365, 0.29


def rafale_store(name):
    faces = mklib.contributed(os.path.join(BLEND, "rafale.blend"), [name])[name]
    return mklib.painted(faces, RAFALE_STORE_PAINTS)


def tail_of(g):
    return min(p.y for pts, _ in g.faces for p in pts)


def mica(em):
    """MICA IR or MICA EM (contributed): the long strakes along the body, the tail fins in an X;
    the EM one's radome nose painted light. Its motor's flame behind the nozzle."""
    g = rafale_store("rafale_mica_em" if em else "rafale_mica_ir")
    flame = motor_flame(tail_of(g), MICA_RADIUS, 1.6).transformed(lambda p: p - Vector((0, 0, MICA_RADIUS)))
    return Store(g, flame)


def hammer():
    """AASM Hammer (contributed): a 250 kg bomb with the guidance kit's strakes on its nose and
    the range extension kit's wings and rocket motor on its tail; its motor's flame."""
    g = rafale_store("rafale_hammer")
    flame = motor_flame(tail_of(g), HAMMER_RADIUS * 0.6, 1.2).transformed(lambda p: p - Vector((0, 0, HAMMER_RADIUS)))
    return Store(g, flame)


def rafale_tank():
    """The Rafale's 2,000 l supersonic drop tank (contributed)."""
    return Store(rafale_store("rafale_tank"))


def meteor():
    """MBDA Meteor: the ogive radome, no wings along the body, the two ramjet intakes under it
    (either side of the keel) from its middle back to the tail, the four clipped tail fins in an
    X, the ramjet's dark nozzle. Its booster's flame behind it."""
    L, r = 3.67, 0.0889
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.10, 0.042), (n - 0.30, 0.076), (n - 0.52, r), (t + 0.06, r), (t, 0.072)], GREY,
             bands=[(n - 0.90, n - 0.97, YELLOW), (n - 1.40, n - 1.47, BROWN)])
    # The intakes: ducts along the lower body 40 degrees either side of the keel, their mouths
    # dark, sloping into the body at the front.
    y0, y1, w, h = n - 1.62, t + 0.42, 0.034, 0.072
    for s in (-1, 1):
        a = math.radians(-90.0 + s * 40.0)
        d = Vector((math.cos(a), 0.0, math.sin(a)))
        side = Vector((-math.sin(a), 0.0, math.cos(a))) * w
        base, top = d * (r - 0.01), d * (r + h)
        f0, f1 = Vector((0, y0, 0)), Vector((0, y0 - 0.10, 0))
        b = Vector((0, y1, 0))
        g.add(hexa([f0 + base - side, b + base - side, b + base + side, f0 + base + side,
                    f1 + top - side, b + top - side, b + top + side, f1 + top + side], GREY))
        g.face([f1 + top - side + Vector((0, 0.002, 0)), f1 + top + side + Vector((0, 0.002, 0)),
                f0 + base + d * 0.02 + side + Vector((0, 0.002, 0)), f0 + base + d * 0.02 - side + Vector((0, 0.002, 0))],
               DARK, centre=(0, y0 - 1.0, 0))
    fins(g, t + 0.36, t + 0.04, r, 0.12, GREY, tip=(t + 0.15, t + 0.04))
    g.add(body([(t + 0.001, 0.06), (t - 0.03, 0.055)], DARK, n=10))
    lugs(g, 0.0, r, spacing=1.0)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 1.3), 0.0, r))


def asraam():
    """MBDA ASRAAM (AIM-132): the imaging infrared seeker's dome on a long, plain body (no
    canards, no wings), the four small tail fins in an X."""
    L, r = 2.90, 0.083
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.035, 0.050), (n - 0.09, 0.075), (n - 0.16, r), (t, r)], GREY,
             bands=[(n - 0.55, n - 0.62, YELLOW), (n - 1.05, n - 1.12, BROWN)])
    g.add(body([(n + 0.004, 0.0), (n - 0.045, 0.052)], GLASS, n=10))
    fins(g, t + 0.30, t + 0.02, r, 0.11, GREY, tip=(t + 0.12, t + 0.02))
    lugs(g, 0.0, r, spacing=0.9)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 1.2), 0.0, r))


def tomahawk():
    """BGM-109 Tomahawk (contributed): the long body with its chin intake and cruciform tail,
    the straight wings out once its booster has dropped (state slot 15 = 1), the solid booster
    on its tail for the launch from a ship's cell (slot 15 = 0) and its flame (slot 14)."""
    paints = {227: GREY, 231: JET_GREY, 239: DARK}
    hull, left, right = contributed_missile("tomahawk.blend", ["Tomahawk", "L Fin", "R Fin"], 5.56,
                                            -2.418, 2.46, -0.073, paints)
    wings = left.add(right)
    t, r = -5.56 / 2, 0.21
    booster = body([(t + 0.05, r * 0.95), (t - 0.45, r), (t - 0.62, r * 0.8)], GREY, n=10)
    booster.add(frustum((0, t - 0.62, 0), (0, t - 0.8, 0), r * 0.5, r * 0.62, DARK, 8))
    flame = frustum((0, t - 0.8, 0), (0, t - 3.6, 0), r * 0.6, r * 0.15, FLAME, 8)
    return Store(hull, flame, groups=[(15, 0, booster), (15, 1, wings)])


# The SM-6's paints: the white body, its grey strakes and bands, the dark nose and nozzle.
SM6_PAINTS = {224: WHITE, 225: WHITE, 226: GREY, 239: DARK}
SM6_LENGTH = 6.55
# The file's nose, the body's tail, the booster's tail (its own units), and its axis' height.
SM6_NOSE, SM6_BODY_TAIL, SM6_TAIL, SM6_AXIS = -2.49, 1.310, 2.329, 0.116


def sm6_parts():
    """The contributed missile's body and booster in metres, nose +y, about the body's middle;
    the body's length, and the booster's tail."""
    k = SM6_LENGTH / (SM6_TAIL - SM6_NOSE)
    length = (SM6_BODY_TAIL - SM6_NOSE) * k
    missile, booster = contributed_missile("sm6.blend", ["SM-6/AIM-174B", "Booster Section"], length,
                                        SM6_NOSE, SM6_BODY_TAIL, SM6_AXIS, SM6_PAINTS)
    return missile, booster, length, -length / 2 - (SM6_TAIL - SM6_BODY_TAIL) * k


def aim174():
    """AIM-174B (contributed): the SM-6 without its booster, hung from an F/A-18E's pylon; the
    ships' SM-2MR in flight is drawn with it too."""
    missile, _, length, _ = sm6_parts()
    r = 0.1715
    lugs(missile, 0.0, r, spacing=0.76)
    return Store(hang(missile, 0.0, r), hang(motor_flame(-length / 2, r, 1.8), 0.0, r))


def sm6():
    """RIM-174 SM-6 (contributed) as a ship fires it: the missile on its Mk 72 booster."""
    missile, booster, _, tail = sm6_parts()
    return Store(missile.add(booster), motor_flame(tail, 0.24, 2.6))


def r77():
    """R-77 (AA-12 Adder, contributed): the enemy fighters' active radar missile in flight, its
    small wings mid-body and the lattice fins at its tail; its motor's flame (slot 14)."""
    paints = {224: WHITE, 227: GREY, 233: JET_GREY, 239: DARK}
    (missile,) = contributed_missile("r77.blend", ["Cube"], 3.6, -2.191, 2.189, -0.004, paints)
    return Store(missile, motor_flame(-1.8, 0.1, 1.6))


# The ALARM's body radius (m): the contributed file's 0.096 at its 4.30 m length.
ALARM_RADIUS = 0.111


def alarm():
    """ALARM (contributed): the Tornado's anti-radiation missile, its four canards, the long
    mid-body wings and the tail fins in an X; hung by its back from the pylon."""
    paints = {224: WHITE, 226: GREY, 233: DARK, 239: DARK}
    (missile,) = contributed_missile("alarm.blend", ["Cube"], 4.30, -1.882, 1.84, 0.002, paints)
    lugs(missile, 0.0, ALARM_RADIUS)
    return Store(hang(missile, 0.0, ALARM_RADIUS), hang(motor_flame(-2.15, ALARM_RADIUS, 1.6), 0.0, ALARM_RADIUS))


def maverick():
    """AGM-65: the glass seeker dome, the stubby body, the long-chord delta wings and the
    control fins behind them."""
    L, r = 2.49, 0.1525
    n, t = L / 2, -L / 2
    g = body([(n - 0.05, 0.10), (n - 0.12, 0.14), (n - 0.18, r), (t, r)], GREY,
             bands=[(n - 0.55, n - 0.62, YELLOW), (n - 1.40, n - 1.47, BROWN)])
    g.add(body([(n, 0.0), (n - 0.02, 0.06), (n - 0.05, 0.10)], GLASS, n=10))
    fins(g, n - 0.85, t + 0.30, r, 0.21, GREY, tip=(t + 0.50, t + 0.30))
    fins(g, t + 0.25, t + 0.02, r, 0.21, GREY, tip=(t + 0.10, t + 0.02))
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 1.0), 0.0, r))


def hellfire():
    """AGM-114 Hellfire: the faceted laser seeker's blunt nose, the small canards behind it, the
    short-chord wings aft, olive with the yellow (live warhead) and brown (live motor) bands."""
    L, r = 1.63, 0.089
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.02, 0.05), (n - 0.07, 0.075), (n - 0.13, r), (t, r)], OLIVE,
             bands=[(n - 0.30, n - 0.36, YELLOW), (n - 0.80, n - 0.86, BROWN)])
    g.add(body([(n + 0.003, 0.0), (n - 0.015, 0.045)], GLASS, n=8))
    fins(g, n - 0.20, n - 0.30, r, 0.05, OLIVE, tip=(n - 0.26, n - 0.30))
    fins(g, t + 0.30, t + 0.03, r, 0.075, OLIVE, tip=(t + 0.10, t + 0.03))
    lugs(g, 0.0, r, spacing=0.30)
    return Store(hang(g, 0.0, r), hang(motor_flame(t, r, 0.8), 0.0, r))


# ---------------------------------------------------------------------------------------------
# Bombs, dispensers, pods and tanks (no motor)


def mk82_body(n, r=0.1365, paint=OLIVE, nose=YELLOW):
    """The Mk 82's ogive case from its nose fuze at y n back 1.72 m to the tail's start,
    yellow-banded (high explosive)."""
    return body([(n, 0.0), (n - 0.04, 0.03), (n - 0.25, 0.09), (n - 0.55, 0.125), (n - 0.80, r),
                 (n - 1.40, r), (n - 1.72, 0.11)], paint, bands=[(n - 0.30, n - 0.36, nose), (n - 0.42, n - 0.48, nose)])


def gbu12():
    """GBU-12 Paveway II: the laser seeker and its canards on the Mk 82, the folded wing
    group at the tail."""
    L, r = 3.27, 0.1365
    n = L / 2 - 0.10
    g = Geo()
    # The seeker's gimbal ball and ring, its body with the canards.
    g.add(body([(L / 2, 0.0), (L / 2 - 0.04, 0.06), (L / 2 - 0.10, 0.065), (L / 2 - 0.16, 0.06),
                (L / 2 - 0.50, 0.07), (L / 2 - 0.60, 0.09)], OLIVE))
    fins(g, L / 2 - 0.20, L / 2 - 0.42, 0.065, 0.12, OLIVE, tip=(L / 2 - 0.36, L / 2 - 0.42))
    g.add(mk82_body(L / 2 - 0.58))
    t = L / 2 - 0.58 - 1.72
    g.add(body([(t, 0.11), (t - 0.75, 0.10), (-L / 2, 0.08)], OLIVE))
    fins(g, t - 0.10, -L / 2 + 0.02, 0.10, 0.145, OLIVE, tip=(-L / 2 + 0.25, -L / 2 + 0.02))
    lugs(g, -0.05, r)
    return Store(hang(g, -0.05, r))


def mk82():
    """Mk 82 low drag: the ogive case and its conical fin assembly with four fins."""
    r = 0.1365
    n = 1.105
    g = mk82_body(n)
    t = n - 1.72
    g.add(body([(t, 0.11), (-1.105, 0.16)], OLIVE))
    fins(g, t - 0.05, -1.10, 0.10, 0.09, OLIVE, rot=45.0, tip=(-0.95, -1.10))
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


def ldgp(L, r, span, lug_spacing):
    """A Mk 80 series low drag bomb `L` long of radius `r`: the Mk 82's ogive case and conical
    fin assembly (`mk82`) at its size, the four fins `span` across."""
    k, s = L / 2.21, r / 0.1365
    n = L / 2
    g = body([(n, 0.0), (n - 0.04 * k, 0.03 * s), (n - 0.25 * k, 0.09 * s), (n - 0.55 * k, 0.125 * s),
              (n - 0.80 * k, r), (n - 1.40 * k, r), (n - 1.72 * k, 0.11 * s)], OLIVE, n=12,
             bands=[(n - 0.30 * k, n - 0.36 * k, YELLOW), (n - 0.42 * k, n - 0.48 * k, YELLOW)])
    t = n - 1.72 * k
    g.add(body([(t, 0.11 * s), (-n, 0.16 * s)], OLIVE, n=12))
    fins(g, t - 0.05 * k, -n + 0.005, 0.10 * s, span / 2 - 0.10 * s, OLIVE, rot=45.0,
         tip=(-n + 0.15 * k, -n + 0.005))
    lugs(g, 0.0, r, spacing=lug_spacing)
    return Store(hang(g, 0.0, r))


def mk83():
    """Mk 83 low drag: the 1,000 lb bomb, 14 in across."""
    return ldgp(3.00, 0.1785, 0.48, 0.356)


def mk84():
    """Mk 84 low drag: the 2,000 lb bomb, 18 in across, its lugs 30 in apart."""
    return ldgp(3.84, 0.229, 0.64, 0.762)


def snakeye():
    """Mk 82 Snakeye: the case with the Mk 15 retarding tail, its four blades folded into a
    box behind it."""
    r = 0.1365
    n = 1.12
    g = mk82_body(n)
    t = n - 1.72
    g.add(body([(t, 0.11), (t - 0.15, 0.10), (-1.36, 0.06)], OLIVE))
    for k in range(4):
        a = math.radians(45 + 90 * k)
        d, s = Vector((math.cos(a), 0, math.sin(a))), Vector((-math.sin(a), 0, math.cos(a)))
        root0, root1 = Vector((0, t - 0.05, 0)) + d * 0.11, Vector((0, -1.36, 0)) + d * 0.06
        g.face2([root0, root1, root1 + d * 0.19 + s * 0.12, root0 + d * 0.14 + s * 0.12], OLIVE)
        g.face2([root0, root1, root1 + d * 0.19 - s * 0.12, root0 + d * 0.14 - s * 0.12], OLIVE)
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


def rockeye(band=YELLOW):
    """Mk 20 Rockeye (and the Rockeye II, its band green... here brown): the dispenser's fuzed
    nose, the cylindrical case, the four tail fins folded for carriage (0.44 across; 0.88 open
    after release)."""
    L, r = 2.34, 0.1675
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.06, 0.03), (n - 0.30, 0.12), (n - 0.55, r), (t + 0.45, r), (t + 0.05, 0.10),
              (t, 0.07)], OLIVE, bands=[(n - 0.62, n - 0.70, band)])
    fins(g, t + 0.50, t + 0.02, 0.12, 0.10, OLIVE, rot=45.0, tip=(t + 0.30, t + 0.02))
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


def durandal():
    """Durandal: the slim case, its booster aft, the cruciform tail fins round the parachute
    pack."""
    L, r = 2.70, 0.1115
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.10, 0.05), (n - 0.40, 0.10), (n - 0.55, r), (t, r)], Ramp(162, 168),
             bands=[(n - 0.70, n - 0.78, YELLOW)])
    fins(g, t + 0.32, t + 0.02, r, 0.105, Ramp(162, 168), rot=0.0, tip=(t + 0.12, t + 0.02))
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


def fireye():
    """Mk 122 Fireye: an unpainted fire bomb canister, rounded both ends, finless."""
    L, r = 3.0, 0.24
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.08, 0.10), (n - 0.30, 0.20), (n - 0.60, r), (t + 0.80, r), (t + 0.25, 0.17),
              (t, 0.05)], ALUMINIUM, bands=[(n - 0.65, n - 0.72, RED)])
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


def dispenser(band, band2=None, paint=OLIVE):
    """A SUU-30 class cluster dispenser (CBU-72, Mk 35, ISCB-1): the ogive nose, the case, the
    tail cone and its fins."""
    L, r = 2.35, 0.20
    n, t = L / 2, -L / 2
    bands = [(n - 0.45, n - 0.53, band)]
    if band2 is not None:
        bands.append((n - 0.60, n - 0.68, band2))
    g = body([(n, 0.0), (n - 0.05, 0.04), (n - 0.30, 0.15), (n - 0.50, r), (t + 0.55, r), (t + 0.05, 0.11),
              (t, 0.08)], paint, bands=bands)
    fins(g, t + 0.55, t + 0.02, 0.15, 0.15, paint, rot=45.0, tip=(t + 0.20, t + 0.02))
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


def cbu105():
    """CBU-105 sensor fuzed weapon: the SUU-66/B dispenser's blunt ogive nose, its case with the
    three seams the cutting charge severs into panels, the Wind Corrected Munitions Dispenser
    tail kit's cone and its four fins folded for carriage."""
    L, r = 2.34, 0.20
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.04, 0.07), (n - 0.20, 0.16), (n - 0.40, r), (t + 0.62, r), (t + 0.42, 0.17),
              (t + 0.06, 0.12), (t, 0.10)], OLIVE, n=12,
             bands=[(n - 0.46, n - 0.52, YELLOW), (t + 0.62, t + 0.42, DARK)])
    # The skin's seams, the forward and aft bays' join round the case.
    for a in (90.0, 210.0, 330.0):
        ang = math.radians(a)
        d = Vector((math.cos(ang), 0, math.sin(ang)))
        s = Vector((-math.sin(ang), 0, math.cos(ang)))
        c0, c1 = Vector((0, n - 0.42, 0)) + d * (r + 0.002), Vector((0, t + 0.64, 0)) + d * (r + 0.002)
        g.face2([c0 - s * 0.006, c0 + s * 0.006, c1 + s * 0.006, c1 - s * 0.006], DARK)
    g.add(body([(-0.10, r + 0.002), (-0.10, r + 0.002), (-0.13, r + 0.002)], DARK, n=12))
    fins(g, t + 0.40, t + 0.04, 0.13, 0.18, OLIVE, rot=45.0, tip=(t + 0.20, t + 0.04))
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


def camera_pod():
    """A reconnaissance pod: its long body with the camera windows forward and under it."""
    L, r = 4.0, 0.20
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.10, 0.08), (n - 0.45, 0.18), (n - 0.70, r), (t + 0.60, r), (t + 0.10, 0.10),
              (t, 0.04)], JET_GREY)
    for y in (n - 0.95, n - 1.55):
        for a in (-50.0, 0.0, 50.0):
            ang = math.radians(a - 90.0)
            d = Vector((math.cos(ang), 0, math.sin(ang)))
            s = Vector((-math.sin(ang), 0, math.cos(ang)))
            c = Vector((0, y, 0)) + d * (r + 0.003)
            g.face2([c - s * 0.06 + Vector((0, 0.12, 0)), c + s * 0.06 + Vector((0, 0.12, 0)),
                     c + s * 0.06 - Vector((0, 0.12, 0)), c - s * 0.06 - Vector((0, 0.12, 0))], BLACK)
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


def fuel_tank():
    """A 300 US gallon tank (1,900 lb of fuel): the long pointed nose, the cylinder, the
    tail cone and its two small fins."""
    L, r = 4.6, 0.33
    n, t = L / 2 - 0.2, -L / 2 - 0.2
    g = body([(n, 0.0), (n - 0.30, 0.13), (n - 0.80, 0.26), (n - 1.40, r), (t + 1.10, r), (t + 0.45, 0.20),
              (t, 0.03)], JET_GREY, n=12)
    fins(g, t + 0.75, t + 0.15, 0.22, 0.20, JET_GREY, n=2, rot=-60.0, tip=(t + 0.35, t + 0.15))
    lugs(g, 0.0, r, spacing=0.76)
    return Store(hang(g, 0.0, r))


def cargo_pod():
    """An MXU-648 cargo pod (a BLU-1 case): rounded nose, the access door's seam, the finned
    tail cone."""
    L, r = 3.4, 0.24
    n, t = L / 2, -L / 2
    g = body([(n, 0.0), (n - 0.08, 0.12), (n - 0.30, 0.21), (n - 0.55, r), (t + 0.75, r), (t + 0.15, 0.12),
              (t, 0.06)], JET_GREY, n=10, bands=[(n - 0.60, n - 0.64, DARK), (t + 0.80, t + 0.84, DARK)])
    fins(g, t + 0.65, t + 0.02, 0.13, 0.13, JET_GREY, rot=45.0, tip=(t + 0.25, t + 0.02))
    lugs(g, 0.0, r)
    return Store(hang(g, 0.0, r))


# Weapon type (src/loadout.rs `WEAPONS`) -> (model index, builder): the stores the jets hang.
# The Stinger and the gun pod hang on the helicopters only (their own models), the Hellfire on
# the jets too.
WEAPON_MODELS = {
    0: (50, aim9), 1: (51, aim120), 2: (52, harm), 3: (53, penguin), 4: (54, harpoon), 5: (55, maverick),
    6: (56, gbu12), 7: (57, rockeye), 8: (58, durandal), 9: (59, mk82), 10: (60, snakeye),
    11: (61, lambda: rockeye(BROWN)), 12: (62, fireye), 13: (63, lambda: dispenser(YELLOW, BROWN)),
    14: (64, lambda: dispenser(RED)), 15: (65, lambda: dispenser(YELLOW, Ramp(176, 180))),
    16: (66, camera_pod), 17: (67, fuel_tank), 18: (68, cargo_pod), 20: (69, hellfire), 23: (74, cbu105),
    25: (80, slamer), 26: (82, jsow), 27: (83, mald), 29: (84, alq99), 30: (85, jp233),
    31: (86, lau131), 32: (86, lau131), 33: (91, mk83), 34: (92, mk84), 35: (93, shrike), 36: (94, lau10),
    # The AGM-122 Sidearm: a Sidewinder with a radar seeker, drawn as the AIM-9.
    37: (50, aim9),
    # The F-14's AIM-54C Phoenix and AIM-7M Sparrow.
    38: (95, aim54), 39: (96, aim7),
    # The F/A-18E's AIM-174B.
    40: (98, aim174),
    # The Tornado's ALARM (the old unused 42).
    41: (42, alarm),
    # The Rafale's MICA IR, MICA EM and AASM Hammer (the first stores numbered after the hundred,
    # in aircraft.blend: tools/models/model_files.py).
    42: (201, lambda: mica(em=False)), 43: (202, lambda: mica(em=True)), 44: (203, hammer),
    # The Typhoon's Meteor and ASRAAM.
    45: (206, meteor), 46: (207, asraam),
}
# Stores a jet hangs in a model of its own (jet model -> weapon type -> (model index, builder)):
# the Rafale's tanks.
JET_STORE_MODELS = {200: {17: (204, lambda: rafale_tank())}}
# The rocket pods: hung as one pod whatever their rounds (the rockets inside it).
ROCKET_PODS = (31, 32, 36)
# Body radius (m) of each store, and its length: for the racks' spacing and the checks.
RADIUS = {0: 0.0635, 1: 0.089, 2: 0.127, 3: 0.14, 4: 0.1715, 5: 0.1525, 6: 0.1365, 7: 0.1675, 8: 0.1115, 9: 0.1365,
          10: 0.1365, 11: 0.1675, 12: 0.24, 13: 0.20, 14: 0.20, 15: 0.20, 16: 0.20, 17: 0.33, 18: 0.24,
          20: 0.089, 23: 0.20, 25: 0.1715, 26: 0.19, 27: 0.15, 29: 0.34, 30: 0.28, 31: 0.13, 32: 0.13,
          33: 0.1785, 34: 0.229, 35: 0.1015, 36: 0.18, 37: 0.0635, 38: 0.19, 39: 0.1015, 40: 0.1715, 41: ALARM_RADIUS,
          42: 0.08, 43: 0.08, 44: 0.1365, 45: 0.0889, 46: 0.083}


# ---------------------------------------------------------------------------------------------
# Racks and launchers: built about their top at the pylon (origin), hanging below it.


class Rack:
    def __init__(self, body, mounts):
        self.body, self.mounts = body, mounts


def rail_launcher():
    """LAU-7 / LAU-129 class: the missile launcher rail's slim housing, its rail underneath."""
    g = Geo()
    g.add(hexa([(-0.05, 1.25, 0.0), (0.05, 1.25, 0.0), (0.05, -1.30, 0.0), (-0.05, -1.30, 0.0),
                (-0.045, 1.05, -0.10), (0.045, 1.05, -0.10), (0.045, -1.30, -0.10), (-0.045, -1.30, -0.10)], GREY))
    g.add(block(-0.022, 0.022, 0.95, -1.30, -0.12, -0.10, DARK))
    return Rack(g, [((0.0, 0.0, -0.12), 0.0)])


def lau117():
    """LAU-117: the Maverick's launcher, deeper than a Sidewinder rail."""
    g = Geo()
    g.add(hexa([(-0.07, 1.00, 0.0), (0.07, 1.00, 0.0), (0.07, -1.05, 0.0), (-0.07, -1.05, 0.0),
                (-0.065, 0.80, -0.17), (0.065, 0.80, -0.17), (0.065, -1.05, -0.17), (-0.065, -1.05, -0.17)], GREY))
    g.add(block(-0.03, 0.03, 0.75, -1.05, -0.19, -0.17, DARK))
    return Rack(g, [((0.0, 0.0, -0.19), 0.0)])


def lau118():
    """LAU-118: the HARM's long launcher."""
    g = Geo()
    g.add(hexa([(-0.07, 1.40, 0.0), (0.07, 1.40, 0.0), (0.07, -1.55, 0.0), (-0.07, -1.55, 0.0),
                (-0.065, 1.15, -0.16), (0.065, 1.15, -0.16), (0.065, -1.55, -0.16), (-0.065, -1.55, -0.16)], GREY))
    g.add(block(-0.03, 0.03, 1.10, -1.55, -0.18, -0.16, DARK))
    return Rack(g, [((0.0, 0.0, -0.18), 0.0)])


# The triple ejector rack: its beam, the two shoulder stations on its canted faces (45 degrees
# out, each round's top turned in to its face) and the bottom one, staggered aft so the
# rounds' tails clear each other. Spaced for the Snakeye's folded retarder (the widest tail
# carried three to a rack).
TER_DEPTH = 0.42
TER_SHOULDER = (0.16, -0.13)
TER_STAGGER = 0.0


def ter():
    """BRU-42 (TER-9/A class) triple ejector rack: the beam under the pylon, the shoulder
    ejectors canted out on its sides with their sway braces, the bottom ejector."""
    g = Geo()
    w, d = 0.08, TER_DEPTH
    sx, sz = TER_SHOULDER
    g.add(hexa([(-w, 1.15, 0.0), (w, 1.15, 0.0), (w, -1.15, 0.0), (-w, -1.15, 0.0),
                (-0.05, 1.05, -d), (0.05, 1.05, -d), (0.05, -1.05, -d), (-0.05, -1.05, -d)], GREY))
    for s in (-1, 1):
        # The ejector's face through the lugs, facing down and out; its housing back into the beam.
        c = Vector((s * sx, 0.0, sz))
        n = Vector((s * 0.7071, 0.0, -0.7071))
        t = Vector((0.7071, 0.0, s * 0.7071))
        back = c - n * 0.14
        pts = []
        for depth in (c, back):
            for y, side in ((0.95, -1), (0.95, 1), (-0.95, 1), (-0.95, -1)):
                p = depth + t * (side * 0.05)
                pts.append((p.x, y, p.z))
        g.add(hexa(pts, GREY))
        for y in (0.30, -0.30):
            for side in (-1, 1):
                p = c + t * (side * 0.09) - n * 0.01
                g.add(block(p.x - 0.02, p.x + 0.02, y - 0.03, y + 0.03, p.z - 0.03, p.z + 0.03, DARK))
    return Rack(g, [((-sx, 0.0, sz), 45.0), ((sx, 0.0, sz), -45.0), ((0.0, TER_STAGGER, -d), 0.0)])


def canted_rack(length, sx, sz, d, face, extra=()):
    """A rack's beam under the pylon (`length` m long, `d` deep) with an ejector or rail face on
    each canted side at (sx, sz), facing 45 degrees down and out, `face` m long; `extra` more
    (y, depth) faces under the beam. Its mounts: the left side's, the right side's, then
    `extra`'s."""
    g = Geo()
    w = 0.08
    h = length / 2
    g.add(hexa([(-w, h, 0.0), (w, h, 0.0), (w, -h, 0.0), (-w, -h, 0.0),
                (-0.05, h - 0.1, -d), (0.05, h - 0.1, -d), (0.05, -h + 0.1, -d), (-0.05, -h + 0.1, -d)], GREY))
    for s in (-1, 1):
        c = Vector((s * sx, 0.0, sz))
        n = Vector((s * 0.7071, 0.0, -0.7071))
        t = Vector((0.7071, 0.0, s * 0.7071))
        back = c - n * (math.hypot(sx, sz) * 0.8)
        pts = []
        for depth in (c, back):
            for y, side in ((face / 2, -1), (face / 2, 1), (-face / 2, 1), (-face / 2, -1)):
                p = depth + t * (side * 0.05)
                pts.append((p.x, y, p.z))
        g.add(hexa(pts, GREY))
    mounts = [((-sx, 0.0, sz), 45.0), ((sx, 0.0, sz), -45.0)]
    for y, depth in extra:
        g.add(block(-0.03, 0.03, y - face / 2, y + face / 2, -depth, -d, DARK))
        mounts.append(((0.0, y, -depth), 0.0))
    return g, mounts


# The LAU-88: three Mavericks, one on a rail on each canted side and one underneath, spaced for
# their wings.
LAU88_SHOULDER = (0.30, -0.20)
LAU88_DEPTH = 0.62


def lau88():
    """LAU-88 triple Maverick launcher: a deep beam, a LAU-117 class rail on each canted side
    and one under the beam."""
    sx, sz = LAU88_SHOULDER
    g, mounts = canted_rack(2.1, sx, sz, 0.42, 1.8, [(0.0, LAU88_DEPTH)])
    return Rack(g, mounts)


# A dual missile launcher (the A-10's LAU-105, the twin AMRAAM adapters): a rail on each canted
# side, far enough apart for the fins.
DUAL_SHOULDER = (0.34, -0.20)


def dual_rail():
    """Two LAU-7 / LAU-127 class rails on an adapter's canted sides."""
    sx, sz = DUAL_SHOULDER
    g, mounts = canted_rack(2.5, sx, sz, 0.16, 2.3, [])
    return Rack(g, mounts)


# The multiple ejector rack (BRU-41, MER-10N): two TER clusters in tandem, far enough apart
# for a bomb's tail to clear the next one's nose (the Snakeye's folded retarder the longest).
MER_SPACING = 2.6


def mer():
    """MER: a long beam with a triple ejector cluster fore and aft (shoulders and bottom)."""
    sx, sz = TER_SHOULDER
    g = Geo()
    h = MER_SPACING / 2
    mounts = []
    for y in (h, -h):
        t = ter()
        g.add(t.body.transformed(lambda p, y=y: p + Vector((0.0, y, 0.0))))
        mounts += [((mx, my + y, mz), r) for (mx, my, mz), r in t.mounts]
    g.add(hexa([(-0.07, h + 1.1, 0.0), (0.07, h + 1.1, 0.0), (0.07, -h - 1.1, 0.0), (-0.07, -h - 1.1, 0.0),
                (-0.05, h + 1.0, -0.12), (0.05, h + 1.0, -0.12), (0.05, -h - 1.0, -0.12), (-0.05, -h - 1.0, -0.12)],
               GREY))
    return Rack(g, mounts)


def cft_row(n, spacing):
    """A row of `n` tangential stations along an F-15E conformal tank, `spacing` m apart: the
    ejector stubs under the tank, the stores in a line, the front one first."""
    g = Geo()
    mounts = []
    for k in range(n):
        y = ((n - 1) / 2 - k) * spacing
        g.add(block(-0.05, 0.05, y - 0.30, y + 0.30, -0.07, 0.0, GREY))
        mounts.append(((0.0, y, -0.07), 0.0))
    return Rack(g, mounts)


# The conformal tanks' rows: three 500 lb bombs or cluster bombs, two GBU-12s or Mk 83s.
CFT_SPACING = {3: 2.55, 2: 3.50}
RACKS = {"rail": (70, rail_launcher), "lau117": (71, lau117), "lau118": (72, lau118), "ter": (73, ter),
         "cft3": (35, lambda: cft_row(3, CFT_SPACING[3])), "cft2": (36, lambda: cft_row(2, CFT_SPACING[2])),
         "lau88": (208, lau88), "dual": (209, dual_rail), "mer": (210, mer)}


# Weapons two to a TER on its inboard shoulder and its bottom (not on both shoulders, where
# their folded fins meet, nor leaning out to the next pylon's stores): the CBU-105.
TWO_INBOARD = (23,)


def two_mounts(rack, weapon, left):
    """The mounts of `rack` two rounds of `weapon` take: both shoulders, or (`TWO_INBOARD`)
    the inboard one (the right one for a station `left` of the centreline) and the bottom one."""
    m = rack.mounts
    if weapon in TWO_INBOARD and len(m) >= 3:
        return [m[1] if left else m[0], m[2]]
    return m[:2]


def rack_for(kind, weapon, rounds):
    """The rack a station of `kind` ("rail": a missile rail of its own, "pylon", "side": a rail
    on a pylon's side, "bay": an ejector in a weapon bay) hangs weapon `weapon` on, `rounds` of
    it; None: straight on the pylon."""
    if kind == "cft":
        return {3: "cft3", 2: "cft2"}.get(rounds)
    if kind in ("rail", "side", "bay") or weapon in ROCKET_PODS:
        return None
    if weapon in (0, 1, 37, 42, 43, 45, 46):
        return "dual" if rounds >= 2 else "rail"
    if weapon == 5:
        return "lau88" if rounds >= 2 else "lau117"
    # The Shrike on the HARM's launcher.
    if weapon in (2, 35):
        return "lau118"
    # The Rafale's Hammers on their rack, however many (their wings stand above their lugs).
    if weapon == 44:
        return "ter"
    if rounds >= 4:
        return "mer"
    if rounds >= 2:
        return "ter"
    return None


def posed(geo, at, roll):
    """`geo` rolled `roll` degrees about its lugs (its top to the right for +) and moved to `at`."""
    m = Matrix.Rotation(math.radians(roll), 4, "Y")
    at = Vector(at)
    return geo.transformed(lambda p: m @ p + at)


# ---------------------------------------------------------------------------------------------
# The stations, from src/loadout.rs: positions (m right of the centreline, aft of the nose),
# allowed loads, rounds per pylon.

LOADOUT_RS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "src", "loadout.rs")


# The weapon type constants of src/loadout.rs.
NAMED = {"HELLFIRE": 20, "STINGER": 21, "GUN_POD": 22, "CBU105": 23, "MK54": 24, "SLAMER": 25, "JSOW": 26,
         "MALD": 27, "PARA": 28, "ALQ99": 29, "JP233": 30, "HYDRA": 31, "APKWS": 32,
         "MK83": 33, "MK84": 34, "SHRIKE": 35, "ZUNI": 36, "SIDEARM": 37, "PHOENIX": 38, "SPARROW": 39, "AIM174": 40,
         "ALARM": 41, "MICA_IR": 42, "MICA_EM": 43, "HAMMER": 44, "METEOR": 45, "ASRAAM": 46}


def _loadout_text():
    return open(LOADOUT_RS).read()


def _u8_lists(text):
    out = {}
    for name, body in re.findall(r"^const ([A-Z0-9_]+): \[u8; \d+\] =\s*\[([^\]]*)\];", text, re.M):
        out[name] = [NAMED[v] if v in NAMED else int(v) for v in (x.strip() for x in body.split(",")) if v]
    return out


def pylon_rounds():
    """Rounds of each weapon type on a pylon (`PYLON_QTY`)."""
    return _u8_lists(_loadout_text())["PYLON_QTY"]


def loadout_stations(table):
    """The hardpoints of `table` (e.g. "F16_STATIONS"): [(x, aft, loads)] in station order."""
    return [(x, aft, loads) for x, aft, loads, *_ in _hardpoints(table)]


def station_rounds(table):
    """Rounds of each weapon type on each hardpoint of `table`: `PYLON_QTY` but where the
    station carries another number (`Hardpoint::carrying`)."""
    qty = pylon_rounds()
    return [{w: own.get(w, qty[w]) for w in loads} for _, _, loads, _, own, _ in _hardpoints(table)]


def exclusive_stations(table):
    """Pairs of stations of `table` that are never loaded together (`Hardpoint::excludes`)."""
    return {(min(i, j), max(i, j)) for i, (*_, ex, _, _) in enumerate(_hardpoints(table)) for j in ex}


def taken_stations(table):
    """The stations each load of `table` takes besides its own (`Hardpoint::taking`): per
    station, weapon type -> stations."""
    return [takes for *_, takes in _hardpoints(table)]


def _qty_lists(text):
    """The `[(u8, u8); n]` constants: weapon type -> rounds."""
    out = {}
    for name, body in re.findall(r"^const ([A-Z0-9_]+): \[\(u8, u8\); \d+\] =\s*\[([^\]]*)\];", text, re.M):
        pairs = re.findall(r"\(\s*([A-Z0-9_]+)\s*,\s*(\d+)\s*\)", body)
        out[name] = {NAMED[w] if w in NAMED else int(w): int(n) for w, n in pairs}
    return out


def _hardpoints(table):
    text = _loadout_text()
    lists = _u8_lists(text)
    qtys = _qty_lists(text)
    start = text.index(f"static {table}:")
    body = text[start:text.index("];", start)]
    out = []
    # Pylons, and bays (the F-35C's mixes them: its bay stations hang nothing, aircraft.py).
    for px, paft, ploads, bx, baft, bloads, tail in re.findall(
            r"(?:pylon\(\s*\"[^\"]*\",\s*\"[^\"]*\",\s*(-?[\d.]+),\s*(-?[\d.]+),\s*(?:Some\(\d+\)|None),\s*&([A-Z0-9_]+),?\s*\)"
            r"|bay\(\s*\"[^\"]*\",\s*\"[^\"]*\",\s*(-?[\d.]+),\s*(-?[\d.]+),\s*(?:true|false),\s*\d+,\s*&([A-Z0-9_]+),?\s*\))"
            r"((?:\s*\.(?:excluding\(&\[[\d, ]*\]\)|carrying\(&[A-Z0-9_]+\)|taking\(&\[[^\]]*\]\)))*)",
            body):
        x, aft, loads = (px, paft, ploads) if ploads else (bx, baft, bloads)
        ex = re.search(r"excluding\(&\[([\d, ]*)\]\)", tail)
        own = re.search(r"carrying\(&([A-Z0-9_]+)\)", tail)
        took = re.search(r"taking\(&\[([^\]]*)\]\)", tail)
        takes = {}
        for w, j in re.findall(r"\(\s*([A-Z0-9_]+)\s*,\s*(\d+)\s*\)", took.group(1) if took else ""):
            takes.setdefault(NAMED[w] if w in NAMED else int(w), []).append(int(j))
        out.append((float(x), float(aft), lists[loads],
                    [int(v) for v in ex.group(1).split(",") if v.strip()] if ex else [],
                    qtys[own.group(1)] if own else {}, takes))
    return out
