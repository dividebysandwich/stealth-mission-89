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
        face = altimeter(model) if spec["kind"] == "alt" else radalt()
        atlas.paste(face, (x, y))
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
