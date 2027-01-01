"""Draws the HMMWV M1151's dashboard faces (the gauges' dials, the placards, the switch
plates, the fronts of the radio, the intercom, the GPS receiver, the Blue Force Tracker's
keyboard and the driver's vision enhancer's controls) for its driver's seat model:

    python tools/models/humvee_dash_faces.py assets-src/textures/humvee

then tools/models/build_cockpit_humvee.py, which maps them on the dashboard. After the M1151's
operator's manual (TM 9-2320-387-10, 2-2: the driver's compartment) and photographs of the
instrument panel: the 0-60 mph speedometer with its km/h scale and its cross country and
overspeed bands, the fuel, coolant temperature, oil pressure and battery gauges round it, the
ENG STOP / RUN / START rotary switch's plate, the red warning placards.

Each dial is drawn with its scale as the game turns its needle (src/cockpit3d/vehicle.rs): the
speedometer's 0..60 mph over 240 degrees, the small gauges' over 90, the middle of each scale
straight up.
"""

import math
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = os.path.join(HERE, "..", "..", "assets-src", "fonts", "barlow")
BOLD = os.path.join(FONTS, "BarlowSemiCondensed-SemiBold.ttf")
MEDIUM = os.path.join(FONTS, "BarlowSemiCondensed-Medium.ttf")

WHITE = (236, 236, 228)
BLACK = (14, 14, 14)
RED = (190, 30, 26)
YELLOW = (226, 186, 32)
GREEN = (52, 150, 70)
AMBER = (232, 150, 30)

# The speedometer's and the small gauges' sweeps (degrees, the middle up).
SPEED_SWEEP = 240.0
SMALL_SWEEP = 90.0


def font(size, bold=True):
    return ImageFont.truetype(BOLD if bold else MEDIUM, size)


def text(d, xy, s, size, fill=WHITE, bold=True, anchor="mm"):
    d.text(xy, s, font=font(size, bold), fill=fill, anchor=anchor)


def polar(c, r, deg):
    """A point `r` from `c` at `deg` clockwise from up."""
    a = math.radians(deg)
    return (c[0] + r * math.sin(a), c[1] - r * math.cos(a))


def tick(d, c, r0, r1, deg, width, fill=WHITE):
    d.line([polar(c, r0, deg), polar(c, r1, deg)], fill=fill, width=width)


def band(d, c, r0, r1, deg0, deg1, fill):
    """A coloured band of the scale from `deg0` to `deg1` (clockwise from up)."""
    n = max(int(abs(deg1 - deg0) / 2) + 1, 2)
    arc = [deg0 + (deg1 - deg0) * k / (n - 1) for k in range(n)]
    d.polygon([polar(c, r1, a) for a in arc] + [polar(c, r0, a) for a in reversed(arc)], fill=fill)


def dial(size=512):
    im = Image.new("RGB", (size, size), (30, 30, 28))
    d = ImageDraw.Draw(im)
    c = (size / 2, size / 2)
    r = size / 2 - 4
    d.ellipse([c[0] - r, c[1] - r, c[0] + r, c[1] + r], fill=BLACK)
    return im, d, c, r


def speedometer(path):
    im, d, c, r = dial()
    deg = lambda mph: (mph / 60.0 - 0.5) * SPEED_SWEEP  # noqa: E731
    # The cross country band (yellow, up to 40 mph off the road with a trailer) and the
    # overspeed one (red, past 55).
    band(d, c, r * 0.74, r * 0.84, deg(25), deg(40), YELLOW)
    band(d, c, r * 0.74, r * 0.84, deg(55), deg(60), RED)
    for mph in range(0, 61):
        if mph % 10 == 0:
            tick(d, c, r * 0.80, r * 0.97, deg(mph), 9)
            text(d, polar(c, r * 0.62, deg(mph)), str(mph), 54)
        elif mph % 5 == 0:
            tick(d, c, r * 0.84, r * 0.97, deg(mph), 6)
        else:
            tick(d, c, r * 0.90, r * 0.97, deg(mph), 3)
    # The km/h scale inside, in red, every 20 km/h.
    for kmh in range(0, 97, 10):
        a = deg(kmh / 1.609)
        tick(d, c, r * 0.40, r * 0.47, a, 3, RED)
        if kmh % 20 == 0:
            text(d, polar(c, r * 0.32, a), str(kmh), 24, RED)
    text(d, (c[0], c[1] + r * 0.44), "MPH", 40)
    text(d, (c[0], c[1] - r * 0.17), "km/h", 22, RED)
    # The odometer's window.
    w, h = r * 0.52, r * 0.13
    y = c[1] + r * 0.66
    d.rectangle([c[0] - w / 2, y - h / 2, c[0] + w / 2, y + h / 2], fill=(4, 4, 4), outline=(90, 90, 90), width=2)
    text(d, (c[0], y), "0 1 6 9 6", 30)
    im.save(path)


def small(path, label, marks, sub=None, bands=()):
    """A small gauge: `marks` (fraction of the scale 0..1, legend or None) over 90 degrees,
    `bands` (from, to, colour) of the scale."""
    im, d, c, r = dial(256)
    deg = lambda f: (f - 0.5) * SMALL_SWEEP  # noqa: E731
    # The needle's pivot is low on the face: the scale arcs over it.
    pc = (c[0], c[1] + r * 0.40)
    rr = r * 1.15
    for f0, f1, col in bands:
        band(d, pc, rr * 0.80, rr * 0.92, deg(f0), deg(f1), col)
    for f, legend in marks:
        tick(d, pc, rr * 0.78, rr * 0.95, deg(f), 6 if legend else 3)
        if legend:
            text(d, polar(pc, rr * 0.62, deg(f)), legend, 30)
    text(d, (c[0], c[1] + r * 0.02), label, 30)
    if sub:
        text(d, (c[0], c[1] + r * 0.72), sub, 22, bold=False)
    d.ellipse([pc[0] - 14, pc[1] - 14, pc[0] + 14, pc[1] + 14], fill=(60, 60, 60))
    im.save(path)


def plate(path, size, lines, fill=BLACK, ink=WHITE, border=None):
    """A placard: `lines` of (text, size, bold), centred one under the other."""
    im = Image.new("RGB", size, fill)
    d = ImageDraw.Draw(im)
    total = sum(s for _, s, _ in lines) * 1.18
    y = (size[1] - total) / 2
    for s, px, bold in lines:
        y += px * 0.59
        text(d, (size[0] / 2, y), s, px, ink, bold)
        y += px * 0.59
    if border:
        d.rectangle([3, 3, size[0] - 4, size[1] - 4], outline=border, width=4)
    im.save(path)


def rotary(path):
    """The rotary switch's plate: ENG STOP, RUN and START round the knob."""
    im = Image.new("RGB", (320, 300), BLACK)
    d = ImageDraw.Draw(im)
    d.rectangle([4, 4, 315, 295], outline=WHITE, width=4)
    text(d, (68, 60), "ENG", 34)
    text(d, (68, 96), "STOP", 34)
    text(d, (160, 46), "RUN", 34)
    text(d, (256, 78), "START", 34)
    c = (160, 210)
    d.arc([c[0] - 110, c[1] - 110, c[0] + 110, c[1] + 110], 215, 325, fill=WHITE, width=5)
    for deg in (-55, 0, 55):
        tick(d, c, 100, 122, deg, 6)
    im.save(path)


def hvac(path):
    """The M1151's heater and air conditioner strip: AIR, TEMP and FAN with their marks."""
    im = Image.new("RGB", (160, 420), BLACK)
    d = ImageDraw.Draw(im)
    d.rectangle([3, 3, 156, 416], outline=(120, 120, 120), width=3)
    for y, label, marks in ((70, "AIR", ("RECIRC", "FRESH")), (205, "TEMP", ("COLD", "HOT")), (340, "FAN", ("OFF", "HI"))):
        text(d, (80, y - 44), label, 30)
        text(d, (40, y + 50), marks[0], 16, bold=False)
        text(d, (120, y + 50), marks[1], 16, bold=False)
        d.arc([50, y - 30, 110, y + 30], 150, 30, fill=WHITE, width=3)
    im.save(path)


def gate(path, legends, size=(120, 360)):
    """A lever's gate plate: its positions from front to back."""
    im = Image.new("RGB", size, (24, 24, 22))
    d = ImageDraw.Draw(im)
    d.rectangle([size[0] / 2 - 10, 20, size[0] / 2 + 10, size[1] - 20], fill=(6, 6, 6))
    step = (size[1] - 60) / max(len(legends) - 1, 1)
    for k, s in enumerate(legends):
        text(d, (size[0] * 0.2, 30 + k * step), s, 26)
    im.save(path)


CARC = (70, 84, 56)
LCD = (112, 128, 92)


def screws(d, w, h, inset, r):
    for x in (inset, w - inset):
        for y in (inset, h - inset):
            d.ellipse([x - r, y - r, x + r, y + r], fill=(96, 96, 90), outline=BLACK, width=2)


def socket(d, c, r, pins=5, fill=(70, 120, 170)):
    """A round connector: its collar, its insert and its pins."""
    x, y = c
    d.ellipse([x - r, y - r, x + r, y + r], fill=(120, 118, 108), outline=BLACK, width=3)
    d.ellipse([x - r * 0.72, y - r * 0.72, x + r * 0.72, y + r * 0.72], fill=fill, outline=BLACK, width=2)
    for k in range(pins):
        px, py = polar(c, r * 0.42, 360 * k / pins)
        d.ellipse([px - 4, py - 4, px + 4, py + 4], fill=(216, 196, 120))


def knob(d, c, r, deg, legends=(), size=18):
    """A bar knob pointing at `deg`, its legends (degrees, text) round it."""
    d.ellipse([c[0] - r, c[1] - r, c[0] + r, c[1] + r], fill=(48, 58, 42), outline=BLACK, width=3)
    d.line([polar(c, r * 0.8, deg + 180), polar(c, r * 0.95, deg)], fill=(120, 134, 104), width=int(r * 0.5))
    for a, s in legends:
        text(d, polar(c, r * 1.55, a), s, size)


def sincgars(path):
    """The RT-1523F's front (SINCGARS): the antenna's connector and the function switch, the
    display over the keypad, the audio connectors."""
    w, h = 720, 460
    im = Image.new("RGB", (w, h), CARC)
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, w - 1, h - 1], outline=(40, 48, 34), width=8)
    # The antenna's connector, the function switch.
    socket(d, (90, 105), 52, 1, (225, 222, 210))
    knob(d, (108, 325), 46, 40, [(-100, "ON"), (-60, "SQ"), (-15, "OFF"), (40, "REM"), (150, "STBY"), (205, "LD")], 20)
    text(d, (60, 200), "RXMT", 20)
    # The display and the keypad.
    d.rounded_rectangle([180, 24, 536, 432], 14, fill=(58, 70, 46), outline=(34, 40, 30), width=4)
    for x, s in ((230, "PWR"), (310, "MODE"), (396, "CHAN"), (480, "CMSC")):
        text(d, (x, 48), s, 20)
    d.rectangle([206, 66, 510, 142], fill=LCD, outline=BLACK, width=5)
    text(d, (340, 104), "FH  1  CT", 44, (22, 28, 16))
    keys = (("CMSC", "1"), ("RCU", "2"), ("SYNC", "3"), ("FREQ", ""), ("DATA", "4"), ("GPS", "5"), ("SA", "6"), ("ERF", "OFST"),
            ("CHG", "7"), ("CID", "8"), ("LOUT", "9"), ("TIME", ""), ("MENU", "CLR"), ("LOAD", "0"), ("STO", ""), ("BATT", "CALL"))
    for k, (a, b) in enumerate(keys):
        x, y = 206 + (k % 4) * 78, 160 + (k // 4) * 66
        d.rounded_rectangle([x, y, x + 70, y + 56], 8, fill=(18, 20, 18), outline=(96, 110, 80), width=2)
        text(d, (x + 35, y + (18 if b else 28)), a, 19, YELLOW)
        if b:
            text(d, (x + 35, y + 40), b, 19)
    # The audio connectors.
    text(d, (628, 28), "AUD/FILL", 20)
    socket(d, (628, 110), 60)
    text(d, (628, 222), "AUD/DATA", 20)
    socket(d, (628, 310), 60)
    text(d, (628, 410), "RXMT", 20)
    im.save(path)


def master_station(path):
    """The AN/VIC-3's master control station's panel (CD-82/VRC)."""
    w, h = 640, 340
    im = Image.new("RGB", (w, h), (20, 21, 20))
    d = ImageDraw.Draw(im)
    text(d, (130, 24), "LOUDSPEAKER", 20)
    knob(d, (130, 92), 30, 0, [(-80, "RADIO"), (0, ""), (120, "OFF")], 18)
    text(d, (130, 312), "SYSTEM", 20)
    knob(d, (130, 230), 34, -40, [(-90, "PROG"), (0, "LS"), (150, "OFF")], 18)
    for x, s in ((270, "LINES"), (356, "ACCENT")):
        d.ellipse([x - 18, 62, x + 18, 98], fill=(130, 130, 122), outline=BLACK, width=2)
        d.line([(x, 80), (x + 4, 52)], fill=(200, 200, 190), width=9)
        text(d, (x, 122), s, 18)
    text(d, (490, 20), "POWER FAULT", 18)
    d.rectangle([436, 34, 544, 90], fill=(8, 10, 8), outline=(90, 90, 86), width=3)
    text(d, (490, 62), "C  1", 38, (90, 220, 90))
    d.ellipse([582, 60, 614, 92], fill=(120, 120, 112), outline=BLACK, width=2)
    text(d, (598, 112), "CHANGE", 16)
    knob(d, (490, 224), 36, 0, [(-90, "VIEW"), (-46, "STATION"), (46, "FUNCTION"), (90, "STORE")], 17)
    text(d, (490, 312), "PROGRAM", 20)
    im.save(path)


def crew_station(path):
    """The AN/VIC-3's full function crew station's panel (C-12357/VRC): its four knobs."""
    w = 400
    im = Image.new("RGB", (w, w), (20, 21, 20))
    d = ImageDraw.Draw(im)
    letters = [(-90 + 30 * k, s) for k, s in enumerate(("INT", "A", "B", "C", "D", "E", "F"))]
    knob(d, (104, 104), 32, -60, letters, 16)
    text(d, (104, 170), "WORK", 20)
    knob(d, (296, 104), 32, 0, letters, 16)
    text(d, (296, 170), "MONITOR", 20)
    band(d, (104, 290), 42, 54, -130, 70, GREEN)
    band(d, (104, 290), 42, 54, 70, 130, RED)
    knob(d, (104, 290), 34, 20)
    text(d, (104, 366), "VOLUME", 20)
    knob(d, (296, 290), 32, 0, [(-60, "PTT"), (0, "LIVE"), (60, "VOX"), (120, "O/R")], 16)
    text(d, (296, 366), "INTERCOM", 20)
    im.save(path)


def dagr(path):
    """The GPS receiver's front (AN/PSN-13 DAGR) round its screen: the keys."""
    w, h = 440, 800
    im = Image.new("RGB", (w, h), (56, 66, 48))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([44, 92, w - 44, 362], 24, fill=(20, 22, 19))
    text(d, (w / 2, 60), "GPS", 30, (150, 160, 134))
    d.rounded_rectangle([54, 400, w - 54, 740], 34, fill=(22, 24, 21), outline=(90, 102, 78), width=4)

    def button(x, y, bw, bh, *lines):
        d.rounded_rectangle([x - bw / 2, y - bh / 2, x + bw / 2, y + bh / 2], 12, fill=(48, 56, 42), outline=(104, 118, 90), width=2)
        for k, s in enumerate(lines):
            text(d, (x, y + (k - (len(lines) - 1) / 2) * 24), s, 22)

    for x, a, b in ((118, "F1", "MARK"), (220, "F2", "MAIN"), (322, "F3", "NEXT")):
        button(x, 446, 88, 56, a, b)
    text(d, (220, 494), "ZEROIZE", 20)
    button(108, 530, 76, 56, "PWR", "QUIT")
    button(332, 530, 76, 56, "PREV", "PAGE")
    button(178, 618, 72, 56, "BRT", "MENU")
    button(262, 618, 72, 56, "HELP", "SEL")
    for pts in ([(220, 520), (196, 556), (244, 556)], [(220, 712), (196, 676), (244, 676)],
                [(82, 618), (118, 594), (118, 642)], [(358, 618), (322, 594), (322, 642)]):
        d.polygon(pts, fill=(200, 204, 190))
    im.save(path)


def keyboard(path):
    """The Blue Force Tracker's keyboard (of the AN/UYK-128's)."""
    w, h = 960, 560
    im = Image.new("RGB", (w, h), (26, 27, 25))
    d = ImageDraw.Draw(im)
    rows = (("ESC", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "PRT", "DEL"),
            tuple("`1234567890-=") + ("BKSP",), ("TAB",) + tuple("QWERTYUIOP[]") + ("\\",),
            ("CAPS",) + tuple("ASDFGHJKL;'") + ("ENTER",), ("SHIFT",) + tuple("ZXCVBNM,./") + ("SHIFT",),
            ("CTRL", "FN", "ALT", " ", "ALT", "CTRL"))
    wide = {"BKSP": 1.9, "TAB": 1.4, "\\": 1.5, "CAPS": 1.7, "ENTER": 2.1, "SHIFT": 2.2, " ": 6.0, "CTRL": 1.4, "ALT": 1.3}
    top, step = 26, (h - 52) / 6
    for i, row in enumerate(rows):
        unit = (w - 200) / sum(wide.get(k, 1.0) for k in row)
        x = 26.0
        for k in row:
            kw = unit * wide.get(k, 1.0)
            y = top + i * step
            d.rounded_rectangle([x + 3, y + 3, x + kw - 3, y + step - 5], 8, fill=(52, 54, 50), outline=(12, 12, 12), width=2)
            text(d, (x + kw / 2, y + step / 2), k, 26 if len(k) == 1 else 17)
            x += kw
    # The number pad's column and the pointer's button.
    for i in range(4):
        for j in range(2):
            x, y = w - 160 + j * 68, top + i * step
            d.rounded_rectangle([x, y + 3, x + 62, y + step - 5], 8, fill=(52, 54, 50), outline=(12, 12, 12), width=2)
            text(d, (x + 31, y + step / 2), ("7", "9", "4", "6", "1", "3", "0", ".")[i * 2 + j], 26)
    d.ellipse([w - 146, h - 170, w - 46, h - 70], fill=(40, 42, 39), outline=(110, 110, 102), width=4)
    im.save(path)


def dve_strip(path):
    """The driver's vision enhancer's controls under its screen (AN/VAS-5)."""
    w, h = 960, 150
    im = Image.new("RGB", (w, h), (18, 18, 18))
    d = ImageDraw.Draw(im)
    for x, a, b in ((90, "POWER", "ON"), (250, "VIDEO", "SENSOR"), (400, "POL", "WHT HOT"), (560, "DISPLAY", "BRIGHTNESS"), (720, "SENSOR", "LEVEL"), (870, "SENSOR", "GAIN")):
        text(d, (x, 26), a, 28)
        text(d, (x, 56), b, 19, bold=False)
    im.save(path)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    p = lambda name: os.path.join(out, name)  # noqa: E731
    speedometer(p("speed.png"))
    small(p("fuel.png"), "FUEL", [(0.0, "E"), (0.25, None), (0.5, "1/2"), (0.75, None), (1.0, "F")], "LEVEL", [(0.0, 0.12, RED)])
    small(p("temp.png"), "TEMP", [(0.0, "100"), (0.33, None), (0.6, "200"), (1.0, "250")], "°F", [(0.85, 1.0, RED)])
    small(p("oil.png"), "OIL", [(0.0, "0"), (0.25, None), (0.5, "40"), (0.75, None), (1.0, "80")], "PSI", [(0.0, 0.08, RED)])
    small(p("volt.png"), "VOLTS", [(0.0, "18"), (0.43, "24"), (0.71, "28"), (1.0, "32")], None, [(0.0, 0.25, RED), (0.57, 0.86, GREEN)])
    rotary(p("rotary.png"))
    hvac(p("hvac.png"))
    plate(p("warn_throttle.png"), (420, 150), [("WARNING", 34, True), ("DO NOT USE HAND THROTTLE AS AN", 17, False), ("AUTOMATIC SPEED OR CRUISE CONTROL.", 17, False), ("THROTTLE WILL NOT DISENGAGE", 17, False), ("WHEN BRAKE IS APPLIED", 17, False)], RED, WHITE)
    plate(p("warn_park.png"), (360, 140), [("WARNING", 32, True), ("PLACE TRANSMISSION IN PARK", 17, False), ("AND SET PARKING BRAKE BEFORE", 17, False), ("LEAVING VEHICLE", 17, False)], RED, WHITE)
    plate(p("steering_lock.png"), (300, 90), [("STEERING WHEEL LOCKING", 20, True), ("DEVICE LOCATED UNDER", 20, True), ("INSTRUMENT PANEL", 20, True)], BLACK, WHITE, WHITE)
    plate(p("data_plate.png"), (300, 180), [("TRUCK, UTILITY", 22, True), ("ARMAMENT CARRIER, ARMORED", 18, False), ("M1151A1  4X4", 26, True), ("AM GENERAL", 18, False), ("GVW 12,100 LB", 18, False)], (170, 170, 160), BLACK, BLACK)
    plate(p("lamp_wait.png"), (96, 96), [("WAIT", 30, True)], AMBER, BLACK)
    plate(p("lamp_brake.png"), (96, 96), [("BRAKE", 26, True)], RED, WHITE)
    gate(p("shift_gate.png"), ["P", "R", "N", "D", "2", "1"])
    gate(p("transfer_gate.png"), ["H/L", "H", "N", "L"], (140, 300))
    sincgars(p("sincgars.png"))
    master_station(p("vic3_mcs.png"))
    crew_station(p("vic3_ffcs.png"))
    dagr(p("dagr.png"))
    keyboard(p("bft_keyboard.png"))
    dve_strip(p("dve_strip.png"))


if __name__ == "__main__":
    main()
