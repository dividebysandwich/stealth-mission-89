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


def arc(p, a0, a1, r0, r1, colour, glow=150, n=24):
    pts = []
    for i in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * i / n)
        pts.append((math.sin(a) * r1, math.cos(a) * r1))
    for i in range(n + 1):
        a = math.radians(a1 - (a1 - a0) * i / n)
        pts.append((math.sin(a) * r0, math.cos(a) * r0))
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


def main():
    atlas = Image.new("RGBA", (S.ATLAS, S.ATLAS), S.FACE + (0,))
    for model, spec in S.MODELS.items():
        x, y, _, _ = S.slot_rect(model)
        face = {"alt": altimeter, "radalt": lambda m: radalt(), "dial": scale_dial}[spec["kind"]](model)
        atlas.paste(face, (x, y))
    x, y, _, _ = S.slot_rect("mach_card")
    atlas.paste(mach_card(), (x, y))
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
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    atlas.save(OUT, optimize=True)
    print(OUT)


if __name__ == "__main__":
    main()
