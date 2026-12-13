# Paints the analog instruments' faces, counter drum strips and flags into
# assets/textures/instruments.png (RGBA: the colour, and in alpha the share of it that glows when
# the instrument lighting is on at night), from tools/models/instrument_spec.py:
#   python3 tools/models/instrument_faces.py
# Lettering is Barlow Semi Condensed (assets-src/fonts/barlow, SIL OFL), a DIN 1451 style face
# like the real instruments'. Everything is drawn SS times larger and scaled down (antialiased).
import math
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import instrument_spec as S  # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
FONTS = os.path.join(ROOT, "assets-src", "fonts", "barlow")
BOLD = os.path.join(FONTS, "BarlowSemiCondensed-SemiBold.ttf")
MEDIUM = os.path.join(FONTS, "BarlowSemiCondensed-Medium.ttf")
OUT = os.path.join(ROOT, "assets", "textures", "instruments.png")
SS = 4

_fonts = {}


def font(path, cap_px):
    """The font at the size whose capitals (and figures) are cap_px high."""
    key = (path, 1000)
    if key not in _fonts:
        f = ImageFont.truetype(path, 1000)
        box = f.getbbox("H", anchor="ls")
        _fonts[key] = -box[1] / 1000.0
    return ImageFont.truetype(path, max(1, round(cap_px / _fonts[key])))


class Painter:
    """A w x h texel picture drawn SS times larger: colour and glow (L)."""

    def __init__(self, w, h, background, glow=0):
        self.w, self.h = w, h
        self.colour = Image.new("RGB", (w * SS, h * SS), background)
        self.glow = Image.new("L", (w * SS, h * SS), glow)
        self.dc = ImageDraw.Draw(self.colour)
        self.dg = ImageDraw.Draw(self.glow)

    # Ro units (a face: the square [-1, 1]^2, y up) to supersampled pixels.
    def px(self, x, y):
        r = self.w * SS / 2.0
        return (r + x * r, self.h * SS / 2.0 - y * r)

    def scale(self, v):
        return v * self.w * SS / 2.0

    def poly(self, pts, fill, glow):
        p = [self.px(x, y) for x, y in pts]
        self.dc.polygon(p, fill=fill)
        self.dg.polygon(p, fill=glow)

    def rect(self, x0, x1, y0, y1, fill, glow):
        self.poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], fill, glow)

    def frame(self, x0, x1, y0, y1, width, fill, glow):
        w = width / 2
        self.rect(x0 - w, x1 + w, y0 - w, y0 + w, fill, glow)
        self.rect(x0 - w, x1 + w, y1 - w, y1 + w, fill, glow)
        self.rect(x0 - w, x0 + w, y0, y1, fill, glow)
        self.rect(x1 - w, x1 + w, y0, y1, fill, glow)

    def tick(self, deg, r0, r1, width, fill=S.INK, glow=255):
        a = math.radians(deg)
        d = (math.sin(a), math.cos(a))
        n = (d[1], -d[0])
        w = width / 2
        self.poly(
            [
                (d[0] * r0 + n[0] * w, d[1] * r0 + n[1] * w),
                (d[0] * r1 + n[0] * w, d[1] * r1 + n[1] * w),
                (d[0] * r1 - n[0] * w, d[1] * r1 - n[1] * w),
                (d[0] * r0 - n[0] * w, d[1] * r0 - n[1] * w),
            ],
            fill,
            glow,
        )

    def text(self, x, y, s, cap, path=BOLD, fill=S.INK, glow=255, track=0.0):
        """Text centred on (x, y) (its capitals' middle), cap high (Ro units)."""
        f = font(path, self.scale(cap))
        cx, cy = self.px(x, y)
        base = cy + self.scale(cap) / 2.0
        if track == 0.0:
            self.dc.text((cx, base), s, font=f, fill=fill, anchor="ms")
            self.dg.text((cx, base), s, font=f, fill=glow, anchor="ms")
            return
        # Letter spaced: each glyph placed by its advance plus the tracking.
        widths = [f.getlength(ch) for ch in s]
        gap = self.scale(track)
        total = sum(widths) + gap * (len(s) - 1)
        x0 = cx - total / 2.0
        for ch, w in zip(s, widths):
            self.dc.text((x0, base), ch, font=f, fill=fill, anchor="ls")
            self.dg.text((x0, base), ch, font=f, fill=glow, anchor="ls")
            x0 += w + gap

    def text_rot(self, x, y, s, cap, deg, path=BOLD, fill=S.INK, glow=255, xstretch=1.0):
        """Text centred on (x, y), cap high, turned `deg` clockwise (its top towards the
        direction `deg` from 12 o'clock), stretched across by `xstretch`."""
        f = font(path, self.scale(cap))
        w = f.getlength(s)
        size = int(max(w * xstretch, self.scale(cap)) * 1.8) + 8
        m = Image.new("L", (size, size), 0)
        ImageDraw.Draw(m).text((size / 2, size / 2 + self.scale(cap) / 2), s, font=f, fill=255, anchor="ms")
        if xstretch != 1.0:
            m = m.resize((max(1, int(size * xstretch)), size), Image.LANCZOS)
            pad = Image.new("L", (max(m.size[0], size), size), 0)
            pad.paste(m, ((pad.size[0] - m.size[0]) // 2, 0))
            m = pad
        if deg:
            m = m.rotate(-deg, resample=Image.BICUBIC, expand=True)
        cx, cy = self.px(x, y)
        x0, y0 = int(round(cx - m.size[0] / 2)), int(round(cy - m.size[1] / 2))
        box = (x0, y0, x0 + m.size[0], y0 + m.size[1])
        self.colour.paste(fill, box, m)
        self.glow.paste(glow, box, m)

    def width(self, s, cap, path=BOLD):
        """A text's width (Ro units)."""
        f = font(path, self.scale(cap))
        return f.getlength(s) / self.scale(1.0)

    def disc(self, x, y, r, fill, glow):
        cx, cy = self.px(x, y)
        rr = self.scale(r)
        self.dc.ellipse((cx - rr, cy - rr, cx + rr, cy + rr), fill=fill)
        self.dg.ellipse((cx - rr, cy - rr, cx + rr, cy + rr), fill=glow)

    def image(self):
        c = self.colour.resize((self.w, self.h), Image.LANCZOS)
        g = self.glow.resize((self.w, self.h), Image.LANCZOS)
        c.putalpha(g)
        return c


def altimeter(model):
    """The AAU-34/A's face: 0-9 hundreds round the dial, 50 ft marks, the counter's windows'
    frame and labels, ALT, the barometric window's unit."""
    spec = S.MODELS[model]
    p = Painter(S.SLOT, S.SLOT, S.FACE)
    for i in range(20):
        if i % 2 == 0:
            p.tick(i * 18.0, 0.76, 0.90, 0.036)
        else:
            p.tick(i * 18.0, 0.82, 0.90, 0.022)
    cap = 0.185
    for i, deg in enumerate(S.ALT_FIGURE_ANGLES):
        a = math.radians(deg)
        half_w = p.width(str(i), cap) / 2
        r = S.ALT_FIGURE_EDGE - (half_w * abs(math.sin(a)) + cap / 2 * abs(math.cos(a)))
        p.text(math.sin(a) * r, math.cos(a) * r, str(i), cap)
    p.text(0.21, 0.27, "ALT", 0.15)
    x0, x1, y0, y1 = S.ALT_FRAME
    p.frame(x0, x1, y0, y1, 0.014, S.INK, 255)
    p.text(x1 - 0.12, y0 - 0.058, "1000 FT", 0.04, MEDIUM, track=0.004)
    role, x, w, lo, hi, r, strip = S.ALT_DRUMS[2]
    p.text(x + 0.03, lo - 0.055, "100 FT", 0.04, MEDIUM, track=0.004)
    bx = (S.BARO_X[0] + S.BARO_X[-1]) / 2
    p.text(bx, S.BARO_WINDOW[1] + 0.05, spec["unit"], 0.042, MEDIUM, track=0.006)
    return p.image()


def radalt():
    """The APN-194's face: 0-5000 ft, spread out low down, RDR ALT."""
    p = Painter(S.SLOT, S.SLOT, S.FACE)
    ticks = []
    for ft in range(0, 200, 10):
        ticks.append((ft, "major" if ft % 100 == 0 else ("medium" if ft % 50 == 0 else "minor")))
    for ft in range(200, 400, 50):
        ticks.append((ft, "major" if ft % 100 == 0 else "minor"))
    for ft in range(400, 1000, 100):
        ticks.append((ft, "major" if ft % 200 == 0 else "minor"))
    for ft in range(1000, 5001, 500):
        ticks.append((ft, "major" if ft % 1000 == 0 else "minor"))
    for ft, kind in ticks:
        a = S.radalt_angle(ft)
        if kind == "major":
            p.tick(a, 0.80, 0.93, 0.032)
        elif kind == "medium":
            p.tick(a, 0.84, 0.93, 0.024)
        else:
            p.tick(a, 0.87, 0.93, 0.018)
    for ft, _ in S.RADALT_SCALE:
        a = math.radians(S.radalt_angle(ft))
        cap = 0.09 if ft == 5000 else (0.10 if ft >= 1000 else 0.12)
        # Each label's edge nearest the rim the same way in from the ticks.
        half_w = p.width(str(ft), cap) / 2
        r = 0.775 - (half_w * abs(math.sin(a)) + cap / 2 * abs(math.cos(a)))
        p.text(math.sin(a) * r, math.cos(a) * r, str(ft), cap)
    p.text(0.0, 0.32, "RDR ALT", 0.12)
    return p.image()


def figure_at(p, deg, text, cap, edge):
    """A figure centred so its edge nearest the rim is `edge` out along `deg`."""
    a = math.radians(deg)
    half_w = p.width(text, cap) / 2
    r = edge - (half_w * abs(math.sin(a)) + cap / 2 * abs(math.cos(a)))
    p.text(math.sin(a) * r, math.cos(a) * r, text, cap)


def tick_marks(p, marks, outer=0.93):
    for deg, kind in marks:
        if kind == "major":
            p.tick(deg, outer - 0.13, outer, 0.032)
        elif kind == "medium":
            p.tick(deg, outer - 0.09, outer, 0.024)
        else:
            p.tick(deg, outer - 0.06, outer, 0.018)


def arc(p, a0, a1, r0, r1, colour, glow=150, n=24, centre=(0.0, 0.0)):
    cx, cy = centre
    pts = []
    for i in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * i / n)
        pts.append((cx + math.sin(a) * r1, cy + math.cos(a) * r1))
    for i in range(n + 1):
        a = math.radians(a1 - (a1 - a0) * i / n)
        pts.append((cx + math.sin(a) * r0, cy + math.cos(a) * r0))
    p.poly(pts, colour, glow)


def scale_dial(model):
    """A scale dial's face (instrument_spec.py DIALS): its colour arcs, ticks, figures and
    names; the turn and slip indicator's doghouses and inclinometer tube."""
    d = S.DIALS[model]
    size = S.slot_rect(model)[2]
    p = Painter(size, size, S.FACE)
    table = d["table"]
    for v0, v1, colour in d.get("arcs", []):
        arc(p, S.interp(table, v0), S.interp(table, v1), 0.935, 0.985, colour)
    tick_marks(p, S.ticks(table, d["ticks"]))
    for v, text in d["figures"]:
        figure_at(p, S.interp(table, v), text, d["cap"], d["edge"])
    for text, x, y, cap in d["names"]:
        p.text(x, y, text, cap, BOLD if cap >= 0.08 else MEDIUM, track=0.004)
    for deg, kind in d.get("marks", []):
        if kind == "index":
            p.tick(deg, 0.80, 0.93, 0.035)
        else:
            # A doghouse: a square with a pointed roof, white, the needle's width inside.
            a = math.radians(deg)
            u, n = (math.sin(a), math.cos(a)), (math.cos(a), -math.sin(a))
            def pt(r, w):
                return (u[0] * r + n[0] * w, u[1] * r + n[1] * w)
            outline = [pt(0.80, -0.06), pt(0.80, 0.06), pt(0.88, 0.06), pt(0.94, 0.0), pt(0.88, -0.06)]
            inner = [pt(0.82, -0.035), pt(0.82, 0.035), pt(0.875, 0.035), pt(0.91, 0.0), pt(0.875, -0.035)]
            p.poly(outline, S.INK, 255)
            p.poly(inner, S.FACE, 0)
    for table, side in d.get("sides", []):
        tick_marks(p, S.ticks(table, [(0, 8, 0.5, "minor"), (0, 8, 1, "major")]))
        for v in range(0, 9, 2):
            figure_at(p, S.interp(table, v), str(v), d["cap"], d["edge"])
    v = d.get("vernier")
    if v:
        # The sub-dial: its ring, ten marks and figures round its own centre.
        (cx, cy), r = v["at"], v["r"]
        ring = [(cx + math.sin(2 * math.pi * k / 48) * r, cy + math.cos(2 * math.pi * k / 48) * r) for k in range(49)]
        ring += [(cx + math.sin(2 * math.pi * k / 48) * (r - 0.012), cy + math.cos(2 * math.pi * k / 48) * (r - 0.012)) for k in range(48, -1, -1)]
        p.poly(ring, S.INK, 255)
        for k in range(10):
            a = math.radians(36.0 * k)
            d0, d1 = r * (0.62 if k % 2 == 0 else 0.75), r * 0.97
            p.poly(
                [
                    (cx + math.sin(a) * d0 - math.cos(a) * 0.008, cy + math.cos(a) * d0 + math.sin(a) * 0.008),
                    (cx + math.sin(a) * d1 - math.cos(a) * 0.008, cy + math.cos(a) * d1 + math.sin(a) * 0.008),
                    (cx + math.sin(a) * d1 + math.cos(a) * 0.008, cy + math.cos(a) * d1 - math.sin(a) * 0.008),
                    (cx + math.sin(a) * d0 + math.cos(a) * 0.008, cy + math.cos(a) * d0 - math.sin(a) * 0.008),
                ],
                S.INK,
                255,
            )
    t = d.get("total")
    if t:
        # The counter's frame round its drums and printed zeros, the zeros' cells.
        lo, hi = t["window"]
        x0, x1 = t["x"][0] - t["w"] / 2 - 0.015, t["zeros"][-1] + t["w"] / 2 + 0.015
        p.frame(x0, x1, lo - 0.015, hi + 0.015, 0.012, S.INK, 255)
        for zx in t["zeros"]:
            p.rect(zx - t["w"] / 2 + 0.005, zx + t["w"] / 2 - 0.005, lo, hi, (12, 12, 12), 0)
            p.text(zx, (lo + hi) / 2, "0", (hi - lo) * 0.55)
    ball = d.get("ball")
    if ball:
        # The tube: a light band round the bottom, with the two wires the ball sits between.
        t, r = ball["tube"], ball["r"]
        arc(p, 180.0 - t, 180.0 + t, r - ball["size"] * 1.25, r + ball["size"] * 1.25, S.FLAG_GREY, 60)
        for side in (-1, 1):
            p.tick(180.0 + side * ball["size"] * 1.15 / r * 180.0 / math.pi, r - ball["size"] * 1.25, r + ball["size"] * 1.25, 0.012, (20, 20, 20), 0)
    return p.image()


def mach_card():
    """The airspeed / Mach indicator's Mach card (its radius the slot's): Mach marks round its
    rim at their angles from Mach 1 (instrument_spec.py `mach_angle`)."""
    p = Painter(S.SLOT, S.SLOT, S.HUB)
    for i, m in enumerate(S.MACH_MARKS):
        major = abs(m * 10 - round(m * 10)) < 1e-6
        deg = S.mach_angle(m)
        if major:
            p.tick(deg, 0.80, 0.98, 0.05)
        else:
            p.tick(deg, 0.88, 0.98, 0.03)
    for m in S.MACH_FIGURES:
        text = ("%.1f" % m).lstrip("0") if m < 1.0 else "%.1f" % m
        figure_at(p, S.mach_angle(m), text, 0.13, 0.76)
    return p.image()


def digits(kind):
    """A drum's strip: ten cells, digit d in cell d (top down); the 10,000 ft drum's 0 is the
    striped warning flag."""
    w, h = S.CELL
    out = Image.new("RGBA", (w, 10 * h))
    for d in range(10):
        if kind == "black":
            p = Painter(w, h, S.INK, 70)
            fill, glow = (16, 16, 16), 0
        else:
            p = Painter(w, h, S.FACE, 0)
            fill, glow = S.INK, 255
        # Ro units here: the cell's width is 2.
        hh = h / w
        if kind == "hatch" and d == 0:
            # Diagonal white bars on black.
            for k in range(-4, 5):
                x = k * 0.55
                p.poly([(x - 0.17, -hh - 0.2), (x + 0.17, -hh - 0.2), (x + 0.17 + 1.3, hh + 0.2), (x - 0.17 + 1.3, hh + 0.2)], S.INK, 255)
        else:
            cap = (1.05 if kind == "baro" else 1.0) * hh
            p.text(0.0, 0.0, str(d), cap, BOLD, fill, glow)
        out.paste(p.image(), (0, d * h))
    return out


def flag(text, background, ink, glow_bg, glow_ink):
    w, h = S.STRIPS["flag_" + text.lower()][2:]
    p = Painter(w, h, background, glow_bg)
    p.text(0.0, 0.0, text, 1.1 * h / w, BOLD, ink, glow_ink, track=0.03)
    return p.image()


# --- The attitude and heading instruments, the tapes, the pointer scales, the slip tube and the
# fuel quantity panels.

SKY = (178, 180, 180)
GROUND = (22, 22, 24)


def ball():
    """The attitude balls' map (instrument_spec.py BALL): heading 0..360 across, pitch 90 (top)
    to -90 down; the sky grey with black marks over the black ground with white ones, the
    horizon white, the pitch marks every 5 degrees at LADDER_HEADINGS (labelled every 10), the
    headings under the horizon. Marks keep their size round the ball (stretched across by
    1/cos(pitch))."""
    _, _, w, h = S.BALL
    p = Painter(w, h, GROUND)
    # Here Ro units are degrees / 180: x = heading / 180 - 1, y = pitch / 180 (the map is
    # 2:1, so x spans [-1, 1] and y [-0.5, 0.5]).
    def at(hd, pt):
        return hd / 180.0 - 1.0, pt / 180.0
    def rect(h0, h1, p0, p1, fill, glow):
        (x0, y0), (x1, y1) = at(h0, p0), at(h1, p1)
        p.rect(x0, x1, y0, y1, fill, glow)
    rect(0.0, 360.0, 0.0, 90.0, SKY, 24)
    rect(0.0, 360.0, -0.45, 0.45, S.INK, 255)
    for pitch in range(5, 85, 5):
        for sign in (1, -1):
            pt = pitch * sign
            ink, glow = ((16, 16, 16), 0) if sign > 0 else (S.INK, 255)
            stretch = min(1.5, 1.0 / math.cos(math.radians(pitch)))
            long = pitch % 10 == 0
            half = (7.0 if long else 3.5) * stretch
            # (Fewer up high, where the ball's way round is shorter.)
            sets = S.LADDER_HEADINGS if pitch < 50 else S.LADDER_HEADINGS[::2]
            for hc in sets:
                rect(hc - half, hc + half, pt - 0.32, pt + 0.32, ink, glow)
                if long:
                    for side in (-1, 1):
                        x, y = at(hc + side * (half + 4.6 * stretch), pt)
                        p.text_rot(x, y, str(pitch), 3.8 / 180.0, 0.0, BOLD, ink, glow, xstretch=stretch)
    # The heading: a tick every 10 degrees across the horizon, the figures under it.
    for hd in range(0, 360, 10):
        rect(hd - 0.35, hd + 0.35, -2.0, 0.0, S.INK, 255)
    names = {0: "N", 90: "E", 180: "S", 270: "W"}
    for hd in range(0, 360, 30):
        for xh in (hd, hd + 360) if hd == 0 else (hd,):
            x, y = at(xh, -4.6)
            p.text_rot(x, y, names.get(hd, str(hd // 10)), 3.4 / 180.0, 0.0, BOLD, S.INK, 255)
    # The poles: a ring round each.
    for sign in (1, -1):
        ink, glow = ((16, 16, 16), 0) if sign > 0 else (S.INK, 255)
        rect(0.0, 360.0, sign * 84.6, sign * 85.2, ink, glow)
    return p.image()


def ball2(model):
    """A two-axis attitude ball's map (instrument_spec.py BALL2, `ball2_u` across, pitch 90 at
    the top to -90): the sky over the ground in the model's colours, the horizon white; on the
    front the pitch ladder (a short line every 5 degrees, a long one every 10 with its figures
    at both ends; black on the sky, white on the ground) to 80 degrees, CLIMB over the horizon
    and DIVE under it; on the back the long lines alone. Marks keep their size round the ball
    (stretched across by 1/cos(pitch), and by the front's squeeze)."""
    a = S.ADI[model]
    _, _, w, h = S.BALL2[model]
    p = Painter(w, h, a["ground"])
    squeeze = S.BALL2_FRONT

    def x_of(d):
        return 2.0 * S.ball2_u(d) - 1.0

    def band(d0, d1, p0, p1, fill, glow):
        # (Split at the front's edges, where the map's squeeze changes.)
        cuts = [d0] + [c for c in (-90.0, 90.0) if d0 < c < d1] + [d1]
        for a0, a1 in zip(cuts, cuts[1:]):
            p.rect(x_of(a0), x_of(a1), p0 / 90.0, p1 / 90.0, fill, glow)

    band(-180.0, 180.0, 0.0, 90.0, a["sky"], 24)
    band(-180.0, 180.0, -0.5, 0.5, S.INK, 255)
    dark = ((16, 16, 16), 0)
    for pitch in range(5, 85, 5):
        for sign in (1, -1):
            pt = pitch * sign
            ink, glow = dark if sign > 0 else (S.INK, 255)
            stretch = min(2.0, 1.0 / math.cos(math.radians(pitch)))
            long = pitch % 10 == 0
            half = (11.0 if long else 4.0) * stretch
            band(-half, half, pt - 0.35, pt + 0.35, ink, glow)
            if long:
                for side in (-1, 1):
                    x = x_of(side * (half + 4.2 * stretch))
                    p.text_rot(x, pt / 90.0, str(pitch), 3.6 / 90.0, 0.0, BOLD, ink, glow, xstretch=squeeze * stretch)
                # The back: the long line across the meridian behind.
                band(180.0 - half, 180.0, pt - 0.35, pt + 0.35, ink, glow)
                band(-180.0, -180.0 + half, pt - 0.35, pt + 0.35, ink, glow)
    for word, pt, (ink, glow) in (("CLIMB", 7.5, dark), ("DIVE", -7.5, (S.INK, 255))):
        p.text_rot(0.0, pt / 90.0, word, 2.6 / 90.0, 0.0, BOLD, ink, glow, xstretch=squeeze * 1.05)
    # The poles: a ring round each.
    for sign in (1, -1):
        ink, glow = dark if sign > 0 else (S.INK, 255)
        band(-180.0, 180.0, sign * 84.6, sign * 85.2, ink, glow)
    return p.image()


def adi_face(model):
    """An attitude indicator's mask round the ball: the bank scale (10, 20, 30 and 60 degrees
    either side, 90 long, a triangle at 0 and 45; a two-axis one's at the bottom, a small index
    at the top), the OFF flag's window frame."""
    a = S.ADI[model]
    p = Painter(S.SLOT, S.SLOT, S.FACE)
    r0, r1 = a["bank"]
    at = 180.0 if a.get("two_axis") else 0.0
    for deg in (10, 20, 30, 60, 90):
        for sign in (1, -1):
            long = deg in (30, 60, 90)
            p.tick(at + sign * deg, r0 if long else r0 + (r1 - r0) * 0.45, r1, 0.03 if long else 0.022)
    marks = [at + d for d in (-45, 0, 45)] + ([0.0] if a.get("two_axis") else [])
    for deg in marks:
        rad = math.radians(deg)
        u, n = (math.sin(rad), math.cos(rad)), (math.cos(rad), -math.sin(rad))
        size = 0.055 if deg == at else 0.04
        tip = r0 + 0.005
        base = tip + size * 1.6
        p.poly([(u[0] * tip, u[1] * tip), (u[0] * base + n[0] * size, u[1] * base + n[1] * size), (u[0] * base - n[0] * size, u[1] * base - n[1] * size)], S.INK, 255)
    if a["flag"]:
        x0, x1, y0, y1 = a["flag"]
        p.frame(x0, x1, y0, y1, 0.012, (60, 60, 60), 0)
    return p.image()


def hsi_face():
    """The HSI's square face round its card (the slot is the face: [-HSI_FACE, HSI_FACE] Ro
    across): the lubber line, index marks every 45 degrees, the range and course counters'
    frames and names in the upper corners."""
    p = Painter(S.SLOT, S.SLOT, S.FACE)
    q = 1.0 / S.HSI_FACE
    c = S.HSI_CARD
    for deg in range(45, 360, 45):
        rad = math.radians(deg)
        u, n = (math.sin(rad), math.cos(rad)), (math.cos(rad), -math.sin(rad))
        tip, base, size = c + 0.01, c + 0.075, 0.03
        p.poly([(q * (u[0] * tip), q * (u[1] * tip)), (q * (u[0] * base + n[0] * size), q * (u[1] * base + n[1] * size)),
                (q * (u[0] * base - n[0] * size), q * (u[1] * base - n[1] * size))], S.INK, 255)
    # The lubber line.
    p.rect(-0.014 * q, 0.014 * q, (c + 0.005) * q, (c + 0.10) * q, S.INK, 255)
    k = S.HSI_COUNTER
    lo, hi = k["window"]
    for name, spec in S.HSI_COUNTERS.items():
        x0, x1 = spec["x"][0] - k["w"] / 2 - 0.012, spec["x"][-1] + k["w"] / 2 + 0.012
        p.frame(x0 * q, x1 * q, (lo - 0.012) * q, (hi + 0.012) * q, 0.012 * q, S.INK, 255)
        p.text((x0 + x1) / 2 * q, (lo - 0.065) * q, "KM" if name == "range" else "COURSE", 0.045 * q, MEDIUM, track=0.004)
    return p.image()


def hsi_card():
    """The HSI's compass card (its radius the slot's): ticks every 5 degrees, figures every 30
    (N, 3, 6, E, ...) standing out from the centre."""
    p = Painter(S.SLOT, S.SLOT, (12, 12, 13))
    for deg in range(0, 360, 5):
        if deg % 10:
            p.tick(deg, 0.90, 0.985, 0.020)
        else:
            p.tick(deg, 0.83, 0.985, 0.028)
    names = {0: "N", 90: "E", 180: "S", 270: "W"}
    for deg in range(0, 360, 30):
        a = math.radians(deg)
        r = 0.66
        p.text_rot(math.sin(a) * r, math.cos(a) * r, names.get(deg, str(deg // 10)), 0.17, deg)
    return p.image()


def tape_strip(name):
    """A tape drum's strip (instrument_spec.py TAPES): its marks along the drum (higher values
    above), labels upright on it, the coloured bands down its right, hatching past the scale.
    Painted upright (64 texels across) and turned to lie along the atlas row."""
    t = S.TAPES[name]
    sx, sy, length, across = S.STRIPS[name]
    a0, a1 = t["span"]
    arc = t["r"] * math.radians(a1 - a0)
    tall = max(64, int(round(across * arc / t["w"])))
    p = Painter(across, tall, S.FACE)
    Y = tall / across
    k = 2.0 / t["w"]

    def y_of(v):
        a = S.interp(t["scale"], v) if t.get("modulo") is None else -360.0 * v / t["modulo"]
        return Y * (1.0 - 2.0 * (a - a0) / (a1 - a0))

    def band(v0, v1, x0, x1, colour, glow):
        ya, yb = y_of(v0), y_of(v1)
        p.rect(x0, x1, min(ya, yb), max(ya, yb), colour, glow)

    rng = t["range"]
    if rng:
        # Past the ends: diagonal hatching.
        lo, hi = rng
        for top, (ya, yb) in ((True, (y_of(hi), Y)), (False, (-Y, y_of(lo)))):
            if yb <= ya:
                continue
            p.rect(-1.0, 1.0, ya, yb, (52, 52, 54), 0)
            yy = ya - 2.0
            while yy < yb + 2.0:
                p.poly([(-1.0, yy), (-1.0, yy + 0.25), (1.0, yy + 0.75), (1.0, yy + 0.5)], (110, 110, 110), 40)
                yy += 0.7
    for v0, v1, colour in t.get("bands", []):
        band(v0, v1, 0.40, 1.0, colour, 150)
    pen = 0.085
    for v0, v1, step, kind in t["ticks"]:
        for v in S.steps(v0, v1, step):
            y = y_of(v)
            long = kind == "major"
            p.rect(-1.0, -1.0 + (0.62 if long else 0.36), y - pen / 2, y + pen / 2, S.INK, 255)
    lx = 0.10 if name in ("aoa_tape", "vvi_tape") else 0.28
    for v, text in t["labels"]:
        p.text(lx, y_of(v), text, t["cap"] * k, BOLD)
    img = p.image().resize((across, length), Image.LANCZOS)
    return img.rotate(90, expand=True)


def flat_strip(name):
    """A flat tape's strip (instrument_spec.py FLAT_TAPES): its marks down the tape (higher
    values above), labels upright on it, coloured bands down its right, hatching past the scale.
    Painted upright (64 texels across) at its true length and turned to lie along the atlas row."""
    t = S.FLAT_TAPES[name]
    sx, sy, length, across = S.STRIPS[name]
    lo, hi = t["paint"]
    tall = max(64, int(round(across * (hi - lo) * t["per"] / t["w"])))
    p = Painter(across, tall, S.FACE)
    Y = tall / across
    k = 2.0 / t["w"]

    def y_of(v):
        return Y * (1.0 - 2.0 * (hi - v) / (hi - lo))

    rng = t["range"]
    if rng:
        # Past the ends: diagonal hatching.
        a, b = rng
        for ya, yb in ((y_of(b), Y), (-Y, y_of(a))):
            if yb <= ya:
                continue
            p.rect(-1.0, 1.0, ya, yb, (52, 52, 54), 0)
            yy = ya - 2.0
            while yy < yb + 2.0:
                p.poly([(-1.0, yy), (-1.0, yy + 0.25), (1.0, yy + 0.75), (1.0, yy + 0.5)], (110, 110, 110), 40)
                yy += 0.7
    for v0, v1, colour in t.get("bands", []):
        ya, yb = y_of(v0), y_of(v1)
        p.rect(0.40, 1.0, min(ya, yb), max(ya, yb), colour, 150)
    pen = 0.085
    for v0, v1, step, kind in t["ticks"]:
        for v in S.steps(v0, v1, step):
            y = y_of(v)
            long = kind == "major"
            p.rect(-1.0, -1.0 + (0.62 if long else 0.36), y - pen / 2, y + pen / 2, S.INK, 255)
    for v, text in t["labels"]:
        p.text(0.28, y_of(v), text, t["cap"] * k, BOLD)
    img = p.image().resize((across, length), Image.LANCZOS)
    return img.rotate(90, expand=True)


def drum_tape_face(model):
    """The F-16-style tape instrument's face: black round a tall window, its name (AOA) or UP
    and DN over and under it."""
    x, y, w, h = S.slot_rect(model)
    p = Painter(w, h, S.FACE)
    H = h / w
    if model == "tape_aoa":
        p.text(0.0, H - 0.30, "AOA", 0.24, BOLD, track=0.02)
    else:
        p.text(0.0, H - 0.30, "UP", 0.24, BOLD, track=0.02)
        p.text(0.0, -H + 0.30, "DN", 0.24, BOLD, track=0.02)
    return p.image()


def bar_tape_face(model):
    """An engine tape instrument's face (instrument_spec.py ENGINE_TAPES): the name, the scale
    down the middle between the two bars' windows, L and R under them, the red lines."""
    name, full, step, div, limit = S.ENGINE_TAPES[model]
    x, y, w, h = S.slot_rect(model)
    p = Painter(w, h, S.FACE)
    H = h / w
    top, bottom = S.ENGINE_SCALE
    p.text(0.0, H - 0.36, name, 0.30, BOLD, fill=S.FLAG_GREY, glow=160, track=0.02)
    for i, side in enumerate(("L", "R")):
        x0, x1 = S.ENGINE_BARS[i]
        p.text((x0 + x1) / 2, -H + 0.28, side, 0.26, BOLD, fill=S.FLAG_GREY, glow=160)
        p.frame(x0, x1, bottom, top, 0.03, (70, 70, 72), 0)

    def y_of(v):
        return bottom + (top - bottom) * min(max(v / full, 0.0), 1.0)

    n = int(round(full / step * 2))
    for i in range(n + 1):
        v = i * step / 2
        yy = y_of(v)
        half = 0.12 if i % 2 == 0 else 0.06
        for cx in S.ENGINE_TICKS_X:
            p.rect(cx - half, cx + half, yy - 0.018, yy + 0.018, S.INK, 255)
        if i % 2 == 0:
            p.text(0.0, yy, str(int(round(v / div))), 0.22, BOLD)
    for x0, x1 in S.ENGINE_BARS:
        yy = y_of(limit)
        p.rect(x0 - 0.06, x0 - 0.01, yy - 0.03, yy + 0.03, S.RED, 150)
        p.rect(x1 + 0.01, x1 + 0.06, yy - 0.03, yy + 0.03, S.RED, 150)
    return p.image()


def f111_face(model):
    """The F-111's tape instrument's face: the columns' names over the tapes' window, the
    counters' names and frames under it, a counter's printed zeros and decimal point."""
    f = S.F111[model]
    x, y, w, h = S.slot_rect(model)
    p = Painter(w, h, S.FACE)
    H = h / w
    top, bottom = S.F111_WINDOW
    for name, x0, x1, _, _ in f["columns"]:
        p.text((x0 + x1) / 2, (top + H) / 2, name, 0.19, BOLD, fill=S.FLAG_GREY, glow=160)
        p.frame(x0, x1, bottom, top, 0.02, (110, 110, 110), 60)
    chi, clo = S.F111_COUNTER
    for name, x0, x1, places, zeros, _, point in f["counters"]:
        p.text((x0 + x1) / 2, chi + 0.17, name, 0.13, MEDIUM, fill=S.FLAG_GREY, glow=160, track=0.01)
        p.frame(x0, x1, clo, chi, 0.02, (110, 110, 110), 60)
        cells = len(places) + zeros
        cw = (x1 - x0) / cells
        for z in range(zeros):
            cx = x0 + cw * (len(places) + z + 0.5)
            p.text(cx, (clo + chi) / 2, "0", (chi - clo) * 0.6)
        if point:
            p.disc(x0 + cw, clo + 0.07, 0.035, S.INK, 255)
    return p.image()


def pointer_scale_face(model):
    """A pointer scale's face (instrument_spec.py POINTER_SCALES): its name over a vertical
    scale labelled down its left."""
    name, top, bottom, step, tick, _ = S.POINTER_SCALES[model]
    x, y, w, h = S.slot_rect(model)
    p = Painter(w, h, S.FACE)
    H = h / w
    p.text(0.0, H - 0.20, name, 0.26, BOLD, fill=S.FLAG_GREY, glow=160, track=0.01)
    t0, t1 = S.POINTER_SPAN

    def y_of(v):
        f = t0 + (t1 - t0) * (v - top) / (bottom - top)
        return H - 2 * H * f

    p.rect(S.POINTER_LINE - 0.025, S.POINTER_LINE + 0.025, y_of(bottom), y_of(top), S.INK, 255)
    n = int(round(abs(bottom - top) / tick))
    for i in range(n + 1):
        v = top + (bottom - top) * i / n
        yy = y_of(v)
        major = abs(v / step - round(v / step)) < 1e-3
        ln = 0.32 if major else 0.16
        p.rect(S.POINTER_LINE - ln, S.POINTER_LINE, yy - 0.02, yy + 0.02, S.INK, 255)
        if major:
            p.text(S.POINTER_LABELS, yy, str(int(round(abs(v)))), 0.30, BOLD)
    return p.image()


def slip_face():
    """The slip tube's face: black, the tube's pale band along its arc, the two wires."""
    x, y, w, h = S.SLIP_FACE
    p = Painter(w, h, S.FACE)
    t = S.SLIP_TUBE
    cy = t["y"] + t["r"]
    arc(p, 180.0 - t["half"], 180.0 + t["half"], t["r"] - t["tube"], t["r"] + t["tube"], S.FLAG_GREY, 50, n=48, centre=(0.0, cy))
    for side in (-1, 1):
        x0 = side * t["ball"] * 1.25
        p.rect(x0 - 0.012, x0 + 0.012, t["y"] - t["tube"], t["y"] + t["tube"], (20, 20, 20), 0)
    return p.image()


def fuel_panel_face(model):
    """A fuel quantity panel's face: FUEL QUANTITY over the total's dial (thousands of pounds),
    TOTAL LBS over its counter, BINGO beside the bingo counter; the counters' last two cells
    printed 0."""
    x, y, w, h = S.slot_rect(model)
    p = Painter(w, h, (40, 41, 44))
    H = h / w
    L = S.FUEL_PANEL_LAYOUT
    u = 2 * H / 30

    def yy(units):
        return H - units * u

    def xx(share):
        return -1.0 + 2.0 * share

    p.text(0.0, yy(L["title"]), "FUEL QUANTITY", 1.1 * u, BOLD, fill=S.FLAG_GREY, glow=160, track=0.01)
    cy, R = yy(L["dial"]), L["radius"] * u
    p.disc(0.0, cy, R, S.FACE, 0)
    for v in range(0, 10001, 500):
        a = math.radians(S.interp(S.FUEL_PANEL, v))
        major = v % 1000 == 0
        d0, d1 = R * (0.76 if major else 0.84), R * 0.93
        wd = (0.03 if major else 0.02) * R
        s, c = math.sin(a), math.cos(a)
        p.poly([(s * d0 - c * wd, cy + c * d0 + s * wd), (s * d1 - c * wd, cy + c * d1 + s * wd), (s * d1 + c * wd, cy + c * d1 - s * wd), (s * d0 + c * wd, cy + c * d0 - s * wd)], S.INK, 255)
    for v in range(0, 10001, 2000):
        a = math.radians(S.interp(S.FUEL_PANEL, v))
        p.text(math.sin(a) * R * 0.56, cy + math.cos(a) * R * 0.56, str(v // 1000), R * 0.17)
    p.text(0.0, cy - R * 0.32, "X1000", R * 0.09, MEDIUM, fill=S.FLAG_GREY, glow=160)
    p.text(0.0, yy(L["total_label"]), "TOTAL LBS", 0.85 * u, MEDIUM, fill=S.FLAG_GREY, glow=160, track=0.01)
    p.text(xx(L["bingo_label"][0]), yy(L["bingo_label"][1]), "BINGO", 0.85 * u, MEDIUM, fill=S.FLAG_GREY, glow=160, track=0.01)
    for share, units, cw, ch in (L["total"], L["bingo"]):
        cx, cyc, wd, ht = xx(share), yy(units), cw * u, ch * u
        p.rect(cx - wd / 2, cx + wd / 2, cyc - ht / 2, cyc + ht / 2, S.FACE, 0)
        p.frame(cx - wd / 2, cx + wd / 2, cyc - ht / 2, cyc + ht / 2, 0.012, (110, 110, 110), 60)
        cell = wd / 5
        for k in (3, 4):
            p.text(cx - wd / 2 + cell * (k + 0.5), cyc, "0", ht * 0.55)
    return p.image()


def fuel_f15e_face(model):
    """The F-15E's FUEL QTY: the title, the internal fuel's dial (0-14 thousand pounds, INTL
    LBS/1000), TOTAL LBS under the total's counter, the LEFT and RIGHT counters, the selector's
    legends round its knob, BINGO by its knob (instrument_spec.py FUEL_F15E)."""
    x, y, w, h = S.slot_rect(model)
    p = Painter(w, h, (46, 47, 50))
    L = S.FUEL_F15E
    grey = (214, 214, 206)
    p.text(0.0, L["title"], "FUEL QTY", 0.11, MEDIUM, fill=grey, glow=160, track=0.02)
    (cx, cy), R = L["dial"], L["radius"]
    # The dial: a black disc cut off flat over the total's counter.
    pts = []
    for i in range(49):
        a = 2 * math.pi * i / 48
        pts.append((cx + math.sin(a) * R, max(cy + math.cos(a) * R, L["total"][2] + 0.03)))
    p.poly(pts, S.FACE, 0)
    table = S.FUEL_INTL
    for v in range(0, 29):
        a = math.radians(S.interp(table, v / 2.0))
        major = v % 4 == 0
        d0, d1 = R * (0.74 if major else 0.84), R * 0.95
        wd = (0.035 if major else 0.022) * R
        s_, c_ = math.sin(a), math.cos(a)
        p.poly([(cx + s_ * d0 - c_ * wd, cy + c_ * d0 + s_ * wd), (cx + s_ * d1 - c_ * wd, cy + c_ * d1 + s_ * wd),
                (cx + s_ * d1 + c_ * wd, cy + c_ * d1 - s_ * wd), (cx + s_ * d0 + c_ * wd, cy + c_ * d0 - s_ * wd)], S.INK, 255)
    for v in range(0, 15, 2):
        a = math.radians(S.interp(table, v))
        p.text(cx + math.sin(a) * R * 0.56, cy + math.cos(a) * R * 0.56, str(v), R * 0.17)
    p.text(cx, cy + R * 0.20, "INTL", R * 0.15)
    p.text(cx, cy + R * 0.02, "LBS/1000", R * 0.08, MEDIUM)
    # The total's counter: a window of five cells, the last two printed 0.
    tx, lo, hi, cell = L["total"]
    x0 = tx - 2.5 * cell
    p.rect(x0, x0 + 5 * cell, lo, hi, (12, 12, 12), 0)
    for k in (3, 4):
        p.text(x0 + cell * (k + 0.5), (lo + hi) / 2, "0", (hi - lo) * 0.62)
    p.text(tx, L["total_label"], "TOTAL LBS", 0.075, BOLD, fill=grey, glow=160, track=0.01)
    lo, hi, cell = L["side_window"]
    for sx, name in L["sides"]:
        x0 = sx - 2.0 * cell
        p.rect(x0, x0 + 4 * cell, lo, hi, (12, 12, 12), 0)
        for k in (2, 3):
            p.text(x0 + cell * (k + 0.5), (lo + hi) / 2, "0", (hi - lo) * 0.62)
        p.text(sx, L["side_label"], name, 0.065, BOLD, fill=grey, glow=160)
    kx, ky, kr = L["knob"]
    for text, deg in L["legends"]:
        a = math.radians(deg)
        r = kr + 0.16 + 0.04 * len(text) / 4
        p.text(kx + math.sin(a) * r, ky + math.cos(a) * r * 0.6, text, 0.05, MEDIUM, fill=grey, glow=120)
    bx, by, br = L["bingo"]
    p.text(bx - 0.05, by + br + 0.10, "BINGO", 0.06, MEDIUM, fill=grey, glow=120)
    return p.image()


def main():
    atlas = Image.new("RGBA", (S.ATLAS, S.ATLAS_H), S.FACE + (0,))
    painters = {
        "alt": altimeter,
        "radalt": lambda m: radalt(),
        "dial": scale_dial,
        "adi": adi_face,
        "hsi": lambda m: hsi_face(),
        "drum_tape": drum_tape_face,
        "bar_tape": bar_tape_face,
        "f111": f111_face,
        "pointer_scale": pointer_scale_face,
        "slip": lambda m: slip_face(),
        "fuel_panel": fuel_panel_face,
        "fuel_f15e": fuel_f15e_face,
    }
    for model, spec in S.MODELS.items():
        x, y, _, _ = S.slot_rect(model)
        atlas.paste(painters[spec["kind"]](model), (x, y))
    x, y, _, _ = S.slot_rect("mach_card")
    atlas.paste(mach_card(), (x, y))
    x, y, _, _ = S.slot_rect("hsi_card")
    atlas.paste(hsi_card(), (x, y))
    atlas.paste(ball(), S.BALL[:2])
    for model, rect in S.BALL2.items():
        atlas.paste(ball2(model), rect[:2])
    for name in S.TAPES:
        atlas.paste(tape_strip(name), S.STRIPS[name][:2])
    for name in S.FLAT_TAPES:
        atlas.paste(flat_strip(name), S.STRIPS[name][:2])
    for kind in ("hatch", "white", "black", "baro"):
        x, y, _, _ = S.STRIPS[kind]
        atlas.paste(digits(kind), (x, y))
    x, y, _, _ = S.STRIPS["flag_stby"]
    atlas.paste(flag("STBY", S.RED, S.INK, 60, 200), (x, y))
    x, y, _, _ = S.STRIPS["flag_off"]
    atlas.paste(flag("OFF", S.FLAG_GREY, (20, 20, 20), 40, 0), (x, y))
    for name, colour, glow in (("ink", S.INK, 255), ("hub", S.HUB, 0), ("mask", S.MASK, 0), ("red", S.RED, 120)):
        x, y, w, h = S.STRIPS[name]
        atlas.paste(Image.new("RGBA", (w, h), colour + (glow,)), (x, y))
    for name, (colour, glow) in S.PATCHES.items():
        x, y, w, h = S.STRIPS[name + "_patch"]
        atlas.paste(Image.new("RGBA", (w, h), colour + (glow,)), (x, y))
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    atlas.save(OUT, optimize=True)
    print(OUT)


if __name__ == "__main__":
    main()
