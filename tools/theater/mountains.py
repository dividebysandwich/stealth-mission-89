"""Mountain range meshes for the theater builder (models.py; plain Python, so they can be
previewed outside Blender).

A range is a height field over a ragged outline inside its ellipse (`length` x `width`, the
long axis along y), shaped by the range's style. It is triangulated over points that crowd
where the field bends (crests, crater rims, cliff edges and feet), and its faces are painted
by height, steepness and style.

Styles, the optional seventh field of a region's MOUNTAINS entry:

- alpine: a serrated crest of many peaks over steep flanks cut by spurs and gullies
- ridge: a long crest of a few summits on concave flanks (the default)
- massif: a group of rounded summits between winding valleys
- plateau: a table with a gently rolling top and steep, gullied edges
- escarpment:<deg>: a cuesta, its cliff facing compass bearing <deg> and its back a long slope
- volcano: a cone with a summit crater, radial gullies and parasitic cones
- folded: parallel whaleback ridges of a fold belt, en echelon, their flanks striped by strata
- karst: steep-sided limestone towers (mogotes) over a low base
- cones: a volcanic field, cinder cones on a lava plateau
"""

import math
import random

STYLES = ("alpine", "ridge", "massif", "plateau", "escarpment", "volcano", "folded", "karst", "cones")
HEIGHT_SCALE = 1.6  # the game's mountains stand out of the squeezed theater

# Point spacing (metres) of the mesh: the range's area over this many points, within limits.
POINTS = 320
SPACING = (550.0, 1200.0)
# Spacing factor by style: the towers and cones are small features.
FINE = {"karst": 0.7, "cones": 0.8, "volcano": 0.85}
# The steepest slope between two mesh points (rise over run): cliffs and walls stay climbable
# for the AI's low flyers, which judge the ground by its highest point every 2 km.
MAX_SLOPE = 1.3
# No higher than this times the distance (metres) to the outline, unless the range is too
# narrow to reach its height so: it rises from the plain about as steeply as the old
# dome-shaped ones did, and low flyers climb over it in time.
FOOT_SLOPE = 0.5
# Tables, escarpments and towers stand on walls: their foot may be twice as steep.
WALLED = ("plateau", "escarpment", "karst")
# How far the outline may draw in from the ellipse (fraction of its radius), by style.
RAGGED = {"alpine": 0.12, "ridge": 0.12, "massif": 0.22, "plateau": 0.18, "escarpment": 0.12,
          "volcano": 0.07, "folded": 0.1, "karst": 0.25, "cones": 0.25}


def smoothstep(e0, e1, x):
    t = min(max((x - e0) / (e1 - e0), 0.0), 1.0)
    return t * t * (3.0 - 2.0 * t)


def snow_from(lat):
    """The height (metres) from which a range at latitude `lat` carries snow on its summits."""
    lat = abs(lat)
    for edge, h in ((66, 700), (55, 1200), (40, 1800), (33, 2400), (25, 3300)):
        if lat >= edge:
            return h
    return 1e9


class Noise:
    """Value noise over the plane, -1..1."""

    def __init__(self, rng):
        self.seed = rng.getrandbits(31)

    def _h(self, i, j):
        n = (i * 374761393 + j * 668265263 + self.seed * 1442695041) & 0xFFFFFFFF
        n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
        n ^= n >> 16
        return n / 2147483647.5 - 1.0

    def value(self, x, y):
        i, j = math.floor(x), math.floor(y)
        fx, fy = x - i, y - j
        sx, sy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        a, b = self._h(i, j), self._h(i + 1, j)
        c, d = self._h(i, j + 1), self._h(i + 1, j + 1)
        return a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy

    def fbm(self, x, y, octaves=4):
        s, amp, total = 0.0, 1.0, 0.0
        for o in range(octaves):
            f = 2.0 ** o
            s += amp * self.value(x * f + 17.3 * o, y * f - 9.1 * o)
            total += amp
            amp *= 0.5
        return s / total

    def ridged(self, x, y, octaves=3):
        """0..1, sharp crests at 1."""
        s, amp, total = 0.0, 1.0, 0.0
        for o in range(octaves):
            f = 2.0 ** o
            s += amp * (1.0 - abs(self.value(x * f + 5.7 * o, y * f + 3.1 * o)))
            total += amp
            amp *= 0.5
        return s / total


def smax(values, k=4.0):
    """A smooth maximum of non-negative values (a p-norm)."""
    return sum(max(v, 0.0) ** k for v in values) ** (1.0 / k)


class Range:
    """One range, in metres: x across (bearing + 90), y along, z up. `mesh` builds it and
    `paint` names the ground of its faces."""

    def __init__(self, seed, length, width, height, style="ridge", lat=45.0):
        self.rng = rng = random.Random(seed)
        self.noise = [Noise(rng) for _ in range(4)]
        self.style, _, face = style.partition(":")
        assert self.style in STYLES, style
        self.face = float(face) if face else None
        self.a, self.b = width / 2.0, length / 2.0
        self.height = height
        self.top = height * HEIGHT_SCALE
        self.snow = snow_from(lat)
        area = math.pi * self.a * self.b
        self.spacing = min(max(math.sqrt(area / POINTS), SPACING[0]), SPACING[1]) * FINE.get(self.style, 1.0)
        # The outline: its radius (fraction of the ellipse's) by angle, from a few harmonics.
        harm = [(k, rng.uniform(0, math.tau), 1.0 / k) for k in range(2, 9)]
        norm = sum(w for _, _, w in harm)
        self.harm = [(k, p, w / norm) for k, p, w in harm]
        self.ragged = RAGGED[self.style]
        self.field = getattr(self, "_" + self.style)()

    # -- outline ------------------------------------------------------------------------------

    def outline_r(self, t):
        """The outline's radius at angle `t` (0 across, pi/2 along), as a fraction of the
        ellipse's: at most 1.02 (the builder keeps sites out of the ellipse x 1.04)."""
        n = sum(w * math.cos(k * t + p) for k, p, w in self.harm)
        return 1.02 - self.ragged * (0.5 + 0.5 * n)

    def q(self, x, y):
        """Normalised radius: 0 at the centre, 1 on the outline."""
        u, v = x / self.a, y / self.b
        return math.hypot(u, v) / self.outline_r(math.atan2(v, u))

    def outline(self):
        """Outline points, `spacing` apart, counter-clockwise."""
        fine = []
        for k in range(1440):
            t = k * math.tau / 1440
            r = self.outline_r(t)
            fine.append((r * math.cos(t) * self.a, r * math.sin(t) * self.b))
        out, run = [fine[0]], 0.0
        step = self.spacing * 0.9
        for p, q in zip(fine, fine[1:]):
            run += math.dist(p, q)
            if run >= step:
                out.append(q)
                run = 0.0
        if math.dist(out[-1], out[0]) < step * 0.5:
            out.pop()
        return out

    # -- shared pieces ------------------------------------------------------------------------

    def ends(self, y, power=2.2):
        """Along the long axis: 1 in the middle, 0 at the ends."""
        return max(1.0 - abs(y / self.b) ** power, 0.0) ** 0.5

    def valleys(self, x, y, depth, size):
        """A factor that cuts winding valleys `size` metres across the range."""
        n = self.noise[3].fbm(x / size + 3.7, y / size - 1.3, 3)
        return 1.0 - depth * (1.0 - smoothstep(0.0, 0.22, abs(n)))

    def crest(self, peaks, wiggle, serrate):
        """A crest along the long axis: its position across and its height (0..1) at `y`."""
        rng, n = self.rng, self.noise
        tops = [(rng.uniform(-0.8, 0.8) * self.b, rng.uniform(0.6, 1.0), rng.uniform(0.05, 0.12) * self.b * 2)
                for _ in range(peaks)]
        tops.append((rng.uniform(-0.25, 0.25) * self.b, 1.0, 0.1 * self.b * 2))

        def at(y):
            x = wiggle * self.a * n[0].fbm(y / self.b * 1.3, 2.7, 3)
            h = 0.5 + 0.5 * max(f * math.exp(-((y - c) / w) ** 2) for c, f, w in tops)
            h += serrate * (n[1].ridged(y / 1800.0, 0.5, 3) - 0.5)
            return x, h * self.ends(y)
        return at

    def flank(self, x, y, xc):
        """0 at the crest line `xc`, 1 at the outline across, on that side."""
        span = self.a * self.outline_r(0.0 if x > xc else math.pi) * math.sqrt(max(1.0 - (y / self.b) ** 2, 0.0))
        span = span - xc if x > xc else span + xc
        return min(abs(x - xc) / max(span, 1.0), 1.0)

    def spurs(self, x, y, d, depth, wavelength):
        """Spurs and gullies running down from a crest: stripes across the range, wavering,
        strongest midway down the flank (`d` 0 at the crest, 1 at the foot)."""
        n = self.noise[2]
        phase = math.tau * y / wavelength + 2.2 * n.fbm(x / wavelength, y / wavelength, 3)
        gully = (0.5 - 0.5 * math.cos(phase)) ** 1.5
        return 1.0 - depth * gully * math.sin(math.pi * min(d, 1.0)) ** 0.8

    # -- styles: each returns the field h(x, y), 0..about 1 -----------------------------------

    def _alpine(self):
        crest = self.crest(self.rng.randint(5, 8), 0.18, 0.22)
        n = self.noise[1]
        lam = self.rng.uniform(2600.0, 3600.0)

        def h(x, y):
            xc, c = crest(y)
            d = self.flank(x, y, xc)
            v = c * (1.0 - d) ** 1.25 * self.spurs(x, y, d, 0.5, lam)
            return v * (0.88 + 0.12 * n.ridged(x / 1300.0, y / 1300.0))
        return h

    def _ridge(self):
        crest = self.crest(self.rng.randint(2, 4), 0.12, 0.08)
        lam = self.rng.uniform(3500.0, 5000.0)

        def h(x, y):
            xc, c = crest(y)
            d = self.flank(x, y, xc)
            v = c * (1.0 - d ** 1.4) ** 1.8 * self.spurs(x, y, d, 0.3, lam)
            return v * self.valleys(x, y, 0.15, 6000.0)
        return h

    def _massif(self):
        rng = self.rng
        domes = []
        for k in range(rng.randint(5, 8)):
            # Inside the outline, lower further out: no summit drops straight to the plain.
            t, r = rng.uniform(0, math.tau), math.sqrt(rng.uniform(0, 1)) * 0.55
            radius = rng.uniform(0.28, 0.45) * min(self.a * 2.0, self.b * 1.2)
            domes.append((r * math.cos(t) * self.a, r * math.sin(t) * self.b, radius,
                          (1.0 if k == 0 else rng.uniform(0.5, 0.95)) * (1.0 - 0.6 * r)))
        n = self.noise

        def h(x, y):
            bumps = [f * max(1.0 - ((x - cx) ** 2 + (y - cy) ** 2) / (rr * rr), 0.0) ** 2 for cx, cy, rr, f in domes]
            base = 0.25 * max(1.0 - self.q(x, y) ** 2, 0.0) ** 1.5
            v = smax(bumps + [base], 3.0) * self.valleys(x, y, 0.35, 4500.0)
            return v * (1.0 + 0.06 * n[1].fbm(x / 2000.0, y / 2000.0))
        return h

    def _plateau(self):
        rng = self.rng
        edge = rng.uniform(0.3, 0.4)
        domes = [(rng.uniform(-0.4, 0.4) * self.a, rng.uniform(-0.5, 0.5) * self.b, rng.uniform(0.15, 0.3) * self.b)
                 for _ in range(rng.randint(1, 3))]
        # The cliffs, the top 55 % of the height, no steeper than about 55 degrees: f falls by
        # about 2 across the half width, so the band is wider for a tall, narrow table.
        cliff = min(max(0.8 * self.top / self.a, 0.1), 0.35)
        n = self.noise

        def h(x, y):
            q = self.q(x, y)
            f = (1.0 - q ** 2.5) + 0.35 * n[0].fbm(x / (self.a * 0.9), y / (self.a * 0.9), 4)
            canyon = abs(n[1].fbm(x / 7000.0, y / 7000.0, 3))
            f -= 0.4 * (1.0 - smoothstep(0.0, 0.1, canyon))
            table = 0.86 + 0.08 * n[2].fbm(x / 3000.0, y / 3000.0)
            table += 0.14 * max(max(1.0 - ((x - cx) ** 2 + (y - cy) ** 2) / (r * r), 0.0) for cx, cy, r in domes)
            return 0.45 * smoothstep(-0.15, edge, f) ** 1.5 + (table - 0.45) * smoothstep(edge, edge + cliff, f)
        return h

    def _escarpment(self):
        # The cliff faces +x when the facing bearing lies on that side (x is bearing + 90).
        crest = self.crest(self.rng.randint(2, 4), 0.0, 0.05)
        n = self.noise
        self.side = 1.0  # build() turns it to the facing bearing

        def h(x, y):
            s = x * self.side
            _, c = crest(y)
            reach = self.a * math.sqrt(max(1.0 - (y / self.b) ** 2, 0.0))
            notch = 0.3 * reach * max(n[1].ridged(y / 2500.0, 0.3, 2) - 0.55, 0.0) / 0.45
            edge = reach * (0.35 + 0.15 * n[0].fbm(y / 6000.0, 1.7, 3)) - notch
            if s <= edge:
                t = min(max((s + reach) / max(edge + reach, 1.0), 0.0), 1.0)
                v = c * (0.15 + 0.85 * t ** 1.4) * self.spurs(x, y, 1.0 - t, 0.25, 4000.0)
            else:
                t = min((s - edge) / max(reach - edge, 1.0), 1.0)
                v = c * (0.72 * (1.0 - smoothstep(0.0, 0.3, t)) + 0.28 * (1.0 - t) ** 2)
            return v
        return h

    def _volcano(self):
        rng = self.rng
        cx, cy = rng.uniform(-0.1, 0.1) * self.a, rng.uniform(-0.1, 0.1) * self.b
        crater = rng.uniform(0.09, 0.15)
        depth = rng.uniform(0.12, 0.2)
        cones = []
        for _ in range(rng.randint(3, 6)):
            t, r = rng.uniform(0, math.tau), rng.uniform(0.35, 0.7)
            cones.append((cx + r * math.cos(t) * self.a, cy + r * math.sin(t) * self.b,
                          rng.uniform(0.05, 0.1) * self.b, rng.uniform(0.08, 0.16)))
        n = self.noise
        rays = rng.randint(9, 15)

        def h(x, y):
            r = math.hypot((x - cx) / self.a, (y - cy) / self.b)
            cone = max(1.0 - r, 0.0) ** 1.6
            if r < crater:
                rim = (1.0 - crater) ** 1.6
                cone = rim - depth * (1.0 - (r / crater) ** 2)
            ang = math.atan2(y - cy, x - cx)
            gully = 0.5 - 0.5 * math.cos(ang * rays + 3.0 * n[0].fbm(r * 3.0, ang, 2))
            cone *= 1.0 - 0.18 * gully ** 2 * smoothstep(0.15, 0.4, r) * (1.0 - smoothstep(0.7, 0.95, r))
            for px, py, pr, ph in cones:
                d = math.hypot(x - px, y - py) / pr
                if d < 1.0:
                    cone = max(cone, cone * 0.7 + ph * (1.0 - max(d, 0.2)) ** 1.2)
            return cone * (1.0 + 0.05 * n[1].fbm(x / 1500.0, y / 1500.0))
        return h

    def _folded(self):
        rng = self.rng
        # Each fold at least about twice as wide as it is high.
        count = max(1, min(4, round(self.a * 2.0 / max(4000.0, self.top * 2.2))))
        folds = []
        for k in range(count):
            x0 = ((k + 0.5) / count * 2.0 - 1.0) * self.a * 0.8 + rng.uniform(-0.06, 0.06) * self.a
            reach = math.sqrt(max(1.0 - (x0 / self.a) ** 2, 0.0)) * self.b
            y0, y1 = -reach * rng.uniform(0.7, 1.0), reach * rng.uniform(0.7, 1.0)
            shift = rng.uniform(-0.15, 0.15) * reach
            middle = 1.0 - abs(x0) / self.a
            folds.append((x0, y0 + shift, y1 + shift, self.a / count * rng.uniform(0.9, 1.1),
                          rng.uniform(0.55, 0.75) + 0.35 * middle, rng.uniform(-0.06, 0.06)))
        n = self.noise

        def h(x, y):
            hs = []
            for x0, y0, y1, hw, f, skew in folds:
                along = (y - (y0 + y1) / 2) / ((y1 - y0) / 2)
                if abs(along) >= 1.0:
                    continue
                env = (1.0 - along ** 4) ** 0.8
                axis = x0 + skew * y + 0.05 * self.a * n[0].fbm(y / 9000.0, x0 / 3000.0, 2)
                d = abs(x - axis) / (hw * (0.5 + 0.5 * env))
                if d < 1.0:
                    # A whaleback: a rounded crest, its flanks steepening down to the valley.
                    hs.append(f * env * (1.0 - d ** 1.6) ** 1.5 * (1.0 - 0.1 * n[2].fbm(x / 1500.0, y / 3000.0)))
            base = 0.18 * max(1.0 - self.q(x, y) ** 2, 0.0)
            v = smax(hs + [base], 6.0)
            # Gullies cut across the flanks.
            return v * (1.0 - 0.1 * (1.0 - n[1].ridged(x / 700.0, y / 2200.0, 2)))
        return h

    def _features(self, count, radius, heights):
        """`count` round features inside the outline, in clusters: (x, y, radius, height)."""
        rng = self.rng
        out = []
        tries = 0
        while len(out) < count and tries < count * 40:
            tries += 1
            if out and rng.random() < 0.6:
                px, py, *_ = rng.choice(out)
                x, y = px + rng.gauss(0, radius[1] * 1.6), py + rng.gauss(0, radius[1] * 1.6)
            else:
                t, r = rng.uniform(0, math.tau), math.sqrt(rng.uniform(0, 1)) * 0.8
                x, y = r * math.cos(t) * self.a, r * math.sin(t) * self.b
            rr = rng.uniform(*radius)
            if self.q(x, y) > 0.85 - rr / self.a * 0.5:
                continue
            if any(math.hypot(x - ox, y - oy) < (rr + orr) * 0.7 for ox, oy, orr, _ in out):
                continue
            # Taller in the middle of the range.
            out.append((x, y, rr, rng.uniform(*heights) * (1.0 - 0.4 * self.q(x, y))))
        return out

    def _karst(self):
        s = self.spacing
        area = math.pi * self.a * self.b
        towers = self._features(max(8, min(40, int(area / 7e6))), (1.0 * s, 1.9 * s), (0.45, 1.0))
        n = self.noise

        def h(x, y):
            base = 0.1 * max(1.0 - self.q(x, y) ** 2, 0.0) * (1.0 + 0.5 * n[0].fbm(x / 3000.0, y / 3000.0))
            hs = [base]
            for cx, cy, r, f in towers:
                d = math.hypot(x - cx, y - cy) / r
                if d < 1.0:
                    hs.append(f * (1.0 - 0.3 * d * d) * smoothstep(1.0, 0.4, d))
            return max(hs) * (1.0 + 0.06 * n[1].fbm(x / 700.0, y / 700.0))
        return h

    def _cones(self):
        s = self.spacing
        area = math.pi * self.a * self.b
        cones = self._features(max(5, min(14, int(area / 4e7))), (1.4 * s, 3.2 * s), (0.45, 1.0))
        n = self.noise

        def h(x, y):
            q = self.q(x, y)
            base = 0.22 * smoothstep(1.0, 0.6, q) * (1.0 + 0.3 * n[0].fbm(x / 6000.0, y / 6000.0))
            hs = [base]
            for cx, cy, r, f in cones:
                d = math.hypot(x - cx, y - cy) / r
                if d < 1.0:
                    v = f * (1.0 - d) ** 1.3
                    if d < 0.22:
                        v = f * (0.78 ** 1.3) - f * 0.18 * (1.0 - (d / 0.22) ** 2)
                    hs.append(base + v)
            return max(hs)
        return h

    # -- mesh ---------------------------------------------------------------------------------

    def heights(self):
        """The style's field over the range, tapered to 0 on the outline (0..about 1)."""
        taper = lambda q: smoothstep(1.0, 0.8, q)
        return lambda x, y: self.field(x, y) * taper(self.q(x, y))

    def points(self):
        """Mesh points: the outline, then the points where the field bends most, then a
        jittered grid over the rest. Returns (outline, inner) lists of (x, y)."""
        rng, s = self.rng, self.spacing
        f = self.heights()
        outline = self.outline()
        c = s / 2.5
        nx, ny = int(self.a * 1.05 / c) + 1, int(self.b * 1.05 / c) + 1
        grid = {}
        for i in range(-nx, nx + 1):
            for j in range(-ny, ny + 1):
                x, y = i * c, j * c
                if self.q(x, y) < 0.97:
                    grid[i, j] = f(x, y)
        cand = []
        for (i, j), v in grid.items():
            near = [grid.get(k) for k in ((i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1))]
            if None in near:
                continue
            bend = abs(v - sum(near) / 4.0)
            if bend > 0.004:
                cand.append((bend, i * c, j * c))
        cand.sort(reverse=True)
        peak = max(grid.items(), key=lambda kv: kv[1])[0]
        cell = s * 0.5
        buckets = {}
        taken = []

        def free(x, y, r):
            bx, by = int(math.floor(x / cell)), int(math.floor(y / cell))
            span = int(math.ceil(r / cell))
            for di in range(-span, span + 1):
                for dj in range(-span, span + 1):
                    for px, py in buckets.get((bx + di, by + dj), ()):
                        if (px - x) ** 2 + (py - y) ** 2 < r * r:
                            return False
            return True

        def take(x, y):
            buckets.setdefault((int(math.floor(x / cell)), int(math.floor(y / cell))), []).append((x, y))
            taken.append((x, y))

        for x, y in outline:
            take(x, y)
        inner_start = len(taken)
        take(peak[0] * c, peak[1] * c)
        budget = int(POINTS * 0.6 * (math.pi * self.a * self.b) / (POINTS * s * s) + 20)
        for _, x, y in cand[:budget * 4]:
            if len(taken) - inner_start >= budget:
                break
            if self.q(x, y) < 0.94 and free(x, y, s * 0.42):
                take(x, y)
        # Hexagonal fill.
        row = 0
        y = -self.b
        while y <= self.b:
            x = -self.a + (s * 0.5 if row % 2 else 0.0)
            while x <= self.a:
                px, py = x + rng.uniform(-0.2, 0.2) * s, y + rng.uniform(-0.2, 0.2) * s
                if self.q(px, py) < 0.93 and free(px, py, s * 0.7):
                    take(px, py)
                x += s
            y += s * 0.866
            row += 1
        return outline, taken[inner_start:]

    def mesh(self, triangulate, floor=0.0):
        """Vertices (x, y, z metres) and counter-clockwise triangles (i, j, k).
        `triangulate(points, outline_count)` triangulates the points inside the closed
        polygon of the first `outline_count` of them. Every point inside stands at least
        `floor` high, and every triangle has one inside: none lies flat on the ground (the
        game would take it for a ground overlay)."""
        outline, inner = self.points()
        n = len(outline)
        for _ in range(8):
            tris = triangulate(outline + inner, n)
            flat = [t for t in tris if max(t) < n]
            if not flat:
                break
            for t in flat:
                pts = [outline[i] for i in t]
                inner.append((sum(p[0] for p in pts) / 3.0, sum(p[1] for p in pts) / 3.0))
        assert not flat, "a mountain triangle on the ground"
        pts = outline + inner
        f = self.heights()
        raw = [max(f(x, y), 0.0) for x, y in inner]
        scale = self.top * self.rng.uniform(0.95, 1.05) / (max(raw) or 1.0)
        def edge_m(p):
            best = float("inf")
            for (ax, ay), (bx, by) in zip(outline, outline[1:] + outline[:1]):
                dx, dy = bx - ax, by - ay
                t = min(max(((p[0] - ax) * dx + (p[1] - ay) * dy) / (dx * dx + dy * dy or 1.0), 0.0), 1.0)
                best = min(best, math.hypot(p[0] - ax - t * dx, p[1] - ay - t * dy))
            return best

        # The foot is steeper where a narrow range needs it to reach its height at all.
        reach = [edge_m(p) for p in inner]
        foot = max(FOOT_SLOPE * (2.0 if self.style in WALLED else 1.0), 1.25 * self.top / max(reach))
        z = [0.0] * n + [max(min(v * scale, foot * d), floor) for d, v in zip(reach, raw)]
        # No edge steeper than MAX_SLOPE: lower the high end until none is (the outline stays).
        edges = {(min(a, b), max(a, b)) for t in tris for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0]))}
        edges = [(a, b, MAX_SLOPE * math.dist(pts[a], pts[b])) for a, b in edges]
        for _ in range(200):
            moved = False
            for a, b, rise in edges:
                if z[a] > z[b] + rise + 1e-6 and a >= n:
                    z[a], moved = max(z[b] + rise, floor), True
                elif z[b] > z[a] + rise + 1e-6 and b >= n:
                    z[b], moved = max(z[a] + rise, floor), True
            if not moved:
                break
        verts = [(x, y, h) for (x, y), h in zip(pts, z)]
        out = []
        for i, j, k in tris:
            (ax, ay, _), (bx, by, _), (cx, cy, _) = verts[i], verts[j], verts[k]
            if (bx - ax) * (cy - ay) - (by - ay) * (cx - ax) < 0:
                j, k = k, j
            out.append((i, j, k))
        return verts, out

    # -- paint --------------------------------------------------------------------------------

    def paint(self, tri):
        """The ground of a face: snow, rock (pale limestone, dark basalt), or by height the
        low (forest, darker), slope and high (meadow, lighter) ground."""
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = tri
        ux, uy, uz = bx - ax, by - ay, bz - az
        vx, vy, vz = cx - ax, cy - ay, cz - az
        nx, ny, nz = uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx
        steep = 1.0 - abs(nz) / max(math.sqrt(nx * nx + ny * ny + nz * nz), 1e-9)
        z = (az + bz + cz) / 3.0
        m = z / self.top + self.rng.uniform(-0.04, 0.04)
        style = self.style
        # Snow on the summits above the latitude's snow line, not on the cliffs.
        snowline = max(0.5, min(self.snow / self.height, 0.85)) if self.height > self.snow else 2.0
        if style == "plateau":
            snowline = min(snowline, 0.7) if self.height > self.snow * 0.9 else 2.0
        if m > snowline and steep < (0.75 if style == "alpine" else 0.6):
            return "snow"
        if style == "alpine":
            if m > 0.55 or (m > 0.3 and steep > 0.55):
                return "rock"
            return "high" if m > 0.3 else "slope" if m > 0.15 else "low"
        if style == "ridge":
            if m > 0.62 or (m > 0.42 and steep > 0.6):
                return "rock"
            return "slope" if m > 0.2 else "low"
        if style == "massif":
            if steep > 0.62 and m > 0.3:
                return "rock"
            return "high" if m > 0.75 else "slope" if m > 0.3 else "low"
        if style in ("plateau", "escarpment"):
            if steep > 0.38:
                return "rock" if m > 0.25 else "slope"
            return "high" if m > 0.55 else "slope" if m > 0.2 else "low"
        if style == "volcano":
            if m > 0.5 or steep > 0.65:
                return "dark"
            return "slope" if m > 0.2 else "low"
        if style == "folded":
            # Strata: steep flanks striped light and dark by height.
            if steep > 0.22 and m > 0.12:
                return "pale" if int(z / (self.top * 0.08)) % 2 else "rock"
            return "slope" if m > 0.25 else "low"
        if style == "karst":
            if steep > 0.5:
                return "pale"
            return "low" if m > 0.25 else "slope"
        if style == "cones":
            if m > 0.3 or steep > 0.5:
                return "dark"
            return "rock" if m > 0.2 else "low"
        return "slope"


def facing_side(bearing, facing):
    """+1 when compass `facing` lies on the range's +x side (bearing + 90), else -1."""
    d = math.radians(facing - (bearing + 90.0))
    return 1.0 if math.cos(d) >= 0.0 else -1.0


def build(seed, length, width, height, bearing, style="ridge", lat=45.0):
    """A range, oriented: the escarpment's cliff side follows its facing bearing."""
    r = Range(seed, length, width, height, style, lat)
    if r.style == "escarpment":
        r.side = facing_side(bearing, r.face if r.face is not None else bearing + 90.0)
    return r
