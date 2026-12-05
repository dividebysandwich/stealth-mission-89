# The analog instruments' shared description: read by tools/models/instrument_faces.py (the dial
# faces, drum strips and flags painted into assets/textures/instruments.png, with PIL) and by
# tools/models/build_instruments.py (the 3D instruments in assets-src/blend/instruments.blend,
# Blender). Plain Python: no bpy, no PIL.
#
# Face coordinates are in units of the dial's radius Ro (the bezel opening's), x right and y up
# from the dial's centre; angles are degrees clockwise from 12 o'clock. The texture's face slot
# spans the square [-Ro, Ro]^2.
#
# Each instrument (MODELS) is one library model, its id the root object's name; the game places
# it by reference (src/cockpit3d/instruments.rs `model_for`) and turns its needles and drums.

import math

# Texture atlas: ATLAS texels wide, ATLAS_H high; SLOT texels a round face (rows 0-5); the
# rectangular instruments' faces in row 6, the tape drums' strips and patches in row 7; the
# two-axis attitude balls' maps and their mask in row 8; the F-15E's instruments in row 9 (and
# the last slot of row 8).
ATLAS = 2048
ATLAS_H = 5120
SLOT = 512

# Colours (sRGB 0..255): the dial's matte black, the ink, the red and the flag grey.
FACE = (24, 24, 26)
INK = (232, 232, 226)
RED = (196, 36, 32)
GREEN = (40, 168, 72)
AMBER = (226, 160, 24)
FLAG_GREY = (206, 206, 200)
HUB = (36, 37, 40)
MASK = (58, 60, 64)

# Depths (metres, at the model's own size): the face out of the panel, the needles over the
# face, the hub cap's top, the glass and the bezel's front.
FACE_Y = 0.0015
NEEDLE_Y = 0.0040
NEEDLE_T = 0.0004
HUB_Y = 0.0058
MASK_Y = 0.0066
GLASS_Y = 0.0092
CASE_Y = 0.0095
BEZEL_Y = 0.0108

# The altimeters' counter drums: (role, x centre, width, window bottom, window top, drum
# radius, strip); in Ro. The strip names a column of ten digit cells (STRIPS).
ALT_DRUMS = [
    ("alt_10k", -0.605, 0.17, -0.11, 0.11, 0.30, "hatch"),
    ("alt_1k", -0.425, 0.17, -0.11, 0.11, 0.30, "white"),
    ("alt_100", -0.235, 0.14, -0.22, 0.22, 0.30, "black"),
]
# The altimeter's counter frame (printed round the 10k and 1k drums) and the labels under them.
ALT_FRAME = (-0.705, -0.325, -0.125, 0.125)
# The altimeter's figures: their angles (degrees; those beside the counter's windows moved a
# little away from level, clear of its frame), their edges this far out (Ro, in from the ticks).
ALT_FIGURE_ANGLES = [0, 36, 68, 114, 144, 180, 216, 245, 292, 324]
ALT_FIGURE_EDGE = 0.72
# The barometric setting's four small drums (x centres), their window, radius and strip.
BARO_X = [0.175, 0.270, 0.365, 0.460]
BARO_W = 0.088
BARO_WINDOW = (-0.38, -0.27)
BARO_R = 0.18
# STBY flag window (x0, x1, y0, y1) and how far the flag slides out of it (Ro, down; up for
# the STBY flag, the counter's windows are under it).
STBY_WINDOW = (-0.53, -0.21, 0.29, 0.40)
STBY_SLIDE = -0.14
OFF_SLIDE = 0.14

# The radar altimeter's scale: (feet, degrees) at the labelled marks, the needle's angle
# between them linear (the needle's `scale` extra).
RADALT_SCALE = [
    (0, 0.0), (100, 44.0), (200, 86.0), (300, 126.0), (400, 157.0), (600, 188.0),
    (800, 212.0), (1000, 231.0), (2000, 255.0), (3000, 278.0), (4000, 300.0), (5000, 322.0),
]
# Where the needle parks behind the mask (no track, above 5000 ft, unpowered).
RADALT_PARK = 344.0
RADALT_MASK = (333.0, 354.0, 0.30, 1.0)
RADALT_OFF_WINDOW = (-0.22, 0.22, -0.52, -0.40)
# The low altitude index (feet).
RADALT_INDEX = 200

# Strips: the drums' digit cells and the flags, (x, y, w, h) texels in the atlas, all in the
# last face slot's square (bottom right).
_S = ATLAS - SLOT
CELL = (40, 48)
STRIPS = {
    "hatch": (_S + 8, _S + 8, CELL[0], 10 * CELL[1]),
    "white": (_S + 56, _S + 8, CELL[0], 10 * CELL[1]),
    "black": (_S + 104, _S + 8, CELL[0], 10 * CELL[1]),
    "baro": (_S + 152, _S + 8, CELL[0], 10 * CELL[1]),
    "flag_stby": (_S + 200, _S + 8, 160, 52),
    "flag_off": (_S + 200, _S + 72, 160, 52),
    # Solid patches (needles, hubs, masks).
    "ink": (_S + 200, _S + 136, 24, 24),
    "hub": (_S + 232, _S + 136, 24, 24),
    "mask": (_S + 264, _S + 136, 24, 24),
    "red": (_S + 296, _S + 136, 24, 24),
}

# The library: each model's dial diameter (metres: the bezel opening; the game scales the model
# so this matches the layout's face), its face slot (column, row), case shape and size (side
# over the dial's diameter), and its kind ("alt", "radalt", or "dial": a scale dial, DIALS).
MODELS = {
    # AAU-34/A counter-drum-pointer altimeter, inches of mercury (A-10, F-16, F-4E, F-14, ...).
    "alt_aau34": {"d": 0.070, "slot": (0, 0), "case": "square", "side": 1.13, "kind": "alt", "baro": "2992", "unit": "IN HG"},
    # The same mechanism set in millibars (the Tornado).
    "alt_mb": {"d": 0.070, "slot": (1, 0), "case": "square", "side": 1.13, "kind": "alt", "baro": "1013", "unit": "MB"},
    # AN/APN-194 radar altimeter indicator, 0-5000 ft (A-6E, F-14, F-4E, A-10).
    "radalt_apn194": {"d": 0.064, "slot": (2, 0), "case": "octagon", "side": 1.20, "kind": "radalt"},
    # AVU-8/A style airspeed / Mach indicator: a logarithmic knots scale and a Mach card turned
    # by the static pressure (the fighters).
    "asi_mach": {"d": 0.070, "slot": (3, 0), "case": "square", "side": 1.13, "kind": "dial"},
    # A plain airspeed indicator, 50-550 knots (the A-10, the C-5, the C-130).
    "asi_kts": {"d": 0.070, "slot": (1, 1), "case": "square", "side": 1.13, "kind": "dial"},
    # A helicopter's airspeed indicator, 0-200 knots.
    "asi_heli": {"d": 0.070, "slot": (2, 1), "case": "square", "side": 1.13, "kind": "dial"},
    # Vertical velocity indicator, 6000 ft/min up and down from level at 9 o'clock.
    "vvi": {"d": 0.070, "slot": (3, 1), "case": "square", "side": 1.13, "kind": "dial"},
    # Angle of attack indicator, 0-30 units.
    "aoa_units": {"d": 0.064, "slot": (0, 2), "case": "square", "side": 1.13, "kind": "dial"},
    # Accelerometer: the G now and the most and least since it was set.
    "g_meter": {"d": 0.064, "slot": (1, 2), "case": "square", "side": 1.13, "kind": "dial"},
    # The 8-day clock with its sweep second hand.
    "clock": {"d": 0.056, "slot": (2, 2), "case": "round", "side": 1.10, "kind": "dial"},
    # Turn and slip indicator: the turn needle and the inclinometer's ball.
    "turn_slip": {"d": 0.064, "slot": (3, 2), "case": "square", "side": 1.13, "kind": "dial"},
    # Fuel quantity indicator: left and right tanks' pointers, the total on counter drums.
    "fuel_qty": {"d": 0.064, "slot": (0, 3), "case": "square", "side": 1.13, "kind": "dial"},
    # The 2 inch engine instruments (as the A-10's): their faces a quarter slot each.
    "eng_rpm": {"d": 0.046, "slot": (1, 3, 0), "case": "square", "side": 1.10, "kind": "dial"},
    "eng_temp": {"d": 0.046, "slot": (1, 3, 1), "case": "square", "side": 1.10, "kind": "dial"},
    "oil_press": {"d": 0.046, "slot": (1, 3, 2), "case": "square", "side": 1.10, "kind": "dial"},
    "nozzle": {"d": 0.046, "slot": (1, 3, 3), "case": "square", "side": 1.10, "kind": "dial"},
    "fuel_flow": {"d": 0.046, "slot": (2, 3, 0), "case": "square", "side": 1.10, "kind": "dial"},
    # The AV-8B's nozzle angle indicator.
    "nozzle_angle": {"d": 0.046, "slot": (2, 3, 1), "case": "square", "side": 1.10, "kind": "dial"},
    # The F-15E's: its small standby airspeed indicator (knots x100), its angle of attack
    # indicator (0-45 units), the cabin pressure altimeter and the hydraulic pressure
    # indicators (psi x1000, small round gauges).
    "asi_x100": {"d": 0.046, "slot": (1, 9), "case": "square", "side": 1.13, "kind": "dial"},
    "aoa_f15": {"d": 0.046, "slot": (2, 9), "case": "square", "side": 1.13, "kind": "dial"},
    "cabin_alt": {"d": 0.046, "slot": (3, 8), "case": "square", "side": 1.13, "kind": "dial"},
    "hyd_press": {"d": 0.030, "slot": (2, 3, 2), "case": "round", "side": 1.14, "kind": "dial"},
}

# The Mach card's picture's slot (the airspeed / Mach indicator's inner disc).
MACH_CARD_SLOT = (0, 1)


def interp(table, v):
    """A piecewise linear table [(value, degrees)] at v (clamped at its ends)."""
    if v <= table[0][0]:
        return table[0][1]
    for (v0, a0), (v1, a1) in zip(table, table[1:]):
        if v <= v1:
            return a0 + (a1 - a0) * (v - v0) / (v1 - v0)
    return table[-1][1]


def steps(v0, v1, step):
    n = int(round((v1 - v0) / step))
    return [v0 + i * step for i in range(n + 1)]


# The airspeed / Mach indicator's knots scale: logarithmic from 80 to 850 kt over 330 degrees
# (so a Mach card turned by the speed of sound reads true against the same needle), pegged at
# 0 below 80.
ASI_V0, ASI_V1, ASI_SWEEP = 80.0, 850.0, 330.0
ASI_K = ASI_SWEEP / math.log(ASI_V1 / ASI_V0)


def asi_log(v):
    return ASI_K * math.log(max(v, ASI_V0) / ASI_V0)


ASI_LOG = [(0.0, 0.0)] + [(v, round(asi_log(v), 3)) for v in steps(80.0, 850.0, 10.0)]
# The Mach card's marks: degrees round the card from Mach 1 (its turn is the speed of sound's
# knots on the knots scale).
MACH_MARKS = [round(0.4 + 0.05 * i, 2) for i in range(23)] + [round(1.6 + 0.1 * i, 1) for i in range(10)]
MACH_FIGURES = [0.4, 0.5, 0.6, 0.7, 0.8, 1.0, 1.2, 1.5, 2.0, 2.5]


def mach_angle(m):
    return ASI_K * math.log(m)


ASI_KTS = [(0, 0), (50, 18), (100, 62), (150, 106), (200, 148), (250, 184), (300, 214), (350, 242), (400, 267), (450, 291), (500, 314), (550, 336)]
ASI_HELI = [(0, 0), (40, 40), (60, 80), (80, 120), (100, 160), (120, 200), (140, 240), (160, 275), (180, 306), (200, 336)]
# The vertical velocity indicator: ft/min to degrees, level at 9 o'clock, climb clockwise.
_VVI = [(0, 0), (500, 28), (1000, 52), (1500, 72), (2000, 90), (3000, 118), (4000, 140), (6000, 172)]
VVI = [(-v, 270 - d) for v, d in reversed(_VVI[1:])] + [(v, 270 + d) for v, d in _VVI]
AOA = [(0, 210), (30, 510)]
G_SCALE = [(-4, 182), (10, 490)]
CLOCK_12 = [(0, 0), (12, 360)]
CLOCK_60 = [(0, 0), (60, 360)]
TURN = [(-9, -45), (9, 45)]
SLIP = [(-1, -24), (1, 24)]

# The engine instruments' scales: 300 degrees from 7 o'clock.
def sweep300(v0, v1):
    return [(v0, 210.0), (v1, 510.0)]


RPM = sweep300(0, 110)
TEMP = sweep300(200, 1200)
OIL = sweep300(0, 100)
NOZ = sweep300(0, 100)
FLOW = sweep300(0, 12000)
# The nozzles: aft (0) at 9 o'clock, round over the top to the braking stop (120) at 3.
NOZ_ANGLE = [(0, 270), (120, 450)]
# A vernier's sub-dial needle: a turn every 10 of what it counts.
VERNIER = [(0, 0), (10, 360)]
# The fuel quantity's pointers: thousands of pounds a side, up the left side (L) and the right
# (R) from 0 at the bottom.
FUEL_L = [(0, 195), (8, 340)]
FUEL_R = [(0, 165), (8, 20)]

# The F-15E's: the standby airspeed indicator's knots (a turn's worth from 60 kt at 12
# o'clock, spread out low down), the angle of attack indicator's units (0 at 9 o'clock round
# anticlockwise), the cabin pressure altimeter's thousands of feet (0 at 6 o'clock) and the
# hydraulic pressure indicators' psi (0 at 4 o'clock round clockwise to 4000 at 2).
ASI_X100 = [(0, -12), (60, 0), (100, 80), (150, 140), (200, 190), (300, 240), (400, 268), (500, 288), (600, 304), (700, 318), (800, 330), (850, 335)]
AOA_F15 = [(0, 270), (45, -72)]
CABIN = [(0, 180), (50, 450)]
HYD = [(0, 100), (4000, 430)]
# The F-15E's FUEL QTY's internal fuel pointer (thousands of pounds) and where it stops: the
# internal tanks full (the conformal and external tanks' fuel is used first).
FUEL_INTL = [(0, 228), (14, 460)]
FUEL_INTL_FULL = 13.1

# Needle shapes: their right halves [(along, across)] in Ro, tip last.
NEEDLES = {
    "sword": [(-0.13, 0.0), (-0.13, 0.016), (0.40, 0.0115), (0.47, 0.03), (0.70, 0.026), (0.86, 0.0)],
    "bar": [(-0.10, 0.0), (-0.10, 0.024), (0.86, 0.017), (0.905, 0.0)],
    "long": [(-0.16, 0.0), (-0.16, 0.022), (0.80, 0.016), (0.90, 0.0)],
    "hour": [(-0.12, 0.0), (-0.12, 0.03), (0.36, 0.045), (0.50, 0.0)],
    "minute": [(-0.14, 0.0), (-0.14, 0.025), (0.68, 0.022), (0.80, 0.0)],
    "second": [(-0.22, 0.0), (-0.22, 0.012), (0.84, 0.007), (0.88, 0.0)],
    "memory": [(0.30, 0.0), (0.30, 0.009), (0.68, 0.009), (0.70, 0.032), (0.82, 0.0)],
    "turn": [(-0.12, 0.0), (-0.12, 0.03), (0.50, 0.026), (0.76, 0.0)],
    "gauge": [(-0.14, 0.0), (-0.14, 0.03), (0.72, 0.022), (0.84, 0.0)],
    "sub": [(-0.04, 0.0), (-0.04, 0.018), (0.15, 0.012), (0.19, 0.0)],
    "fuel": [(-0.10, 0.0), (-0.10, 0.026), (0.62, 0.02), (0.78, 0.0)],
    "bug": [(0.99, 0.0), (0.99, 0.075), (0.86, 0.0)],
}


def ticks(table, spec):
    """[(degrees, kind)] for [(v0, v1, step, kind)] runs of marks (later runs win)."""
    marks = {}
    for v0, v1, step, kind in spec:
        for v in steps(v0, v1, step):
            marks[round(v, 4)] = kind
    return [(interp(table, v), k) for v, k in sorted(marks.items())]


# The scale dials: their face (tick runs, figures (value, text), figure height, names
# (text, x, y, height), colour arcs (v0, v1, colour)) and their needles (role, shape, scale).
# A needle's role is what it shows (src/cockpit3d/instruments.rs `Role`): "value" / "aux" the
# dial's (`dial_value`, `dial_aux`), "max" / "min" the most and least it has shown, "hours" /
# "minutes" / "seconds" the clock's, "sound" (the Mach card) the speed of sound in knots.
DIALS = {
    "asi_mach": {
        "table": ASI_LOG,
        "ticks": [(80, 300, 10, "minor"), (100, 300, 50, "major"), (300, 850, 50, "minor"), (300, 800, 100, "major")],
        "figures": [(v, str(v)) for v in (100, 150, 200, 250, 300, 400, 500, 600, 700, 800)],
        "cap": 0.095,
        "edge": 0.76,
        "names": [("KNOTS", 0.0, 0.60, 0.05)],
        "needles": [("value", "long", ASI_LOG)],
        "hub": 0.07,
    },
    "asi_kts": {
        "table": ASI_KTS,
        "ticks": [(0, 300, 10, "minor"), (0, 550, 50, "major"), (300, 550, 25, "minor")],
        "figures": [(v, str(v)) for v in range(50, 551, 50)],
        "cap": 0.10,
        "edge": 0.76,
        "names": [("KNOTS", 0.0, 0.30, 0.09)],
        "needles": [("value", "long", ASI_KTS)],
        "hub": 0.07,
    },
    "asi_heli": {
        "table": ASI_HELI,
        "ticks": [(0, 40, 10, "minor"), (40, 200, 5, "minor"), (40, 200, 10, "medium"), (40, 200, 20, "major")],
        "figures": [(v, str(v)) for v in range(40, 201, 20)],
        "cap": 0.12,
        "edge": 0.76,
        "names": [("KNOTS", 0.0, 0.30, 0.09)],
        "needles": [("value", "long", ASI_HELI)],
        "hub": 0.07,
    },
    "vvi": {
        "table": VVI,
        "ticks": [(-1000, 1000, 100, "minor"), (-2000, 2000, 250, "minor"), (-6000, 6000, 500, "minor"), (-6000, 6000, 1000, "major"), (-1000, 1000, 500, "major")],
        "figures": [(v * s, t) for s in (1, -1) for v, t in ((500, ".5"), (1000, "1"), (1500, "1.5"), (2000, "2"), (3000, "3"), (4000, "4"), (6000, "6"))] + [(0, "0")],
        "cap": 0.12,
        "edge": 0.76,
        "names": [("UP", -0.28, 0.24, 0.08), ("DOWN", -0.28, -0.24, 0.08), ("VERTICAL", 0.16, 0.40, 0.045), ("VELOCITY", 0.16, 0.33, 0.045), ("1000 FT", 0.16, -0.33, 0.045), ("PER MIN", 0.16, -0.40, 0.045)],
        "needles": [("value", "long", VVI)],
        "hub": 0.07,
    },
    "aoa_units": {
        "table": AOA,
        "ticks": [(0, 30, 1, "minor"), (0, 30, 5, "major")],
        "figures": [(v, str(v)) for v in range(0, 31, 5)],
        "cap": 0.13,
        "edge": 0.76,
        "names": [("ANGLE OF", 0.0, 0.33, 0.06), ("ATTACK", 0.0, 0.23, 0.06), ("UNITS", 0.0, -0.30, 0.06)],
        "arcs": [(19.0, 21.0, GREEN)],
        "needles": [("value", "long", AOA)],
        "hub": 0.07,
    },
    "g_meter": {
        "table": G_SCALE,
        "ticks": [(-4, 10, 0.5, "minor"), (-4, 10, 1, "major")],
        "figures": [(v, str(v)) for v in range(-4, 11, 2)],
        "cap": 0.13,
        "edge": 0.76,
        "names": [("G", 0.0, 0.32, 0.12), ("ACCEL", 0.0, -0.32, 0.06)],
        "needles": [("min", "memory", G_SCALE), ("max", "memory", G_SCALE), ("value", "long", G_SCALE)],
        "hub": 0.08,
        "knob": True,
    },
    "clock": {
        "table": CLOCK_60,
        "ticks": [(0, 59, 1, "minor"), (0, 55, 5, "major")],
        "figures": [(v * 5, str(v if v else 12)) for v in range(12)],
        "cap": 0.15,
        "edge": 0.77,
        "names": [],
        "needles": [("hours", "hour", CLOCK_12), ("minutes", "minute", CLOCK_60), ("seconds", "second", CLOCK_60)],
        "hub": 0.06,
        "knob": True,
    },
    "turn_slip": {
        "table": TURN,
        "ticks": [],
        "figures": [],
        "cap": 0.12,
        "edge": 0.76,
        "names": [("L", -0.50, 0.40, 0.14), ("R", 0.50, 0.40, 0.14), ("2 MIN", 0.0, -0.18, 0.06), ("TURN", 0.0, -0.27, 0.06)],
        "needles": [("value", "turn", TURN)],
        "hub": 0.08,
        # The inclinometer: its tube round the dial's bottom (degrees either side of 6 o'clock,
        # radius in Ro), the ball turning about the centre with the slip.
        "ball": {"role": "aux", "table": SLIP, "r": 0.62, "size": 0.075, "tube": 30.0},
        # The doghouses: the 2 minute (standard rate) turn's marks.
        "marks": [(-20.0, "dog"), (20.0, "dog"), (0.0, "index")],
    },
    # The engine instruments: needles' extras `divide` / `modulo` read value / divide (mod
    # modulo); a vernier sub-dial (centre, radius in Ro) counts what the main scale shows
    # coarsely.
    "eng_rpm": {
        "table": RPM,
        "ticks": [(0, 110, 2, "minor"), (0, 110, 10, "major")],
        "figures": [(v, str(v)) for v in range(0, 101, 20)],
        "cap": 0.15,
        "edge": 0.76,
        "names": [("PERCENT", 0.0, 0.36, 0.065), ("RPM", 0.0, 0.26, 0.065)],
        "arcs": [(60, 100, GREEN), (102, 104, RED)],
        "needles": [("value", "gauge", RPM)],
        "vernier": {"at": (0.0, -0.46), "r": 0.20, "modulo": 10.0, "divide": 1.0},
        "hub": 0.08,
    },
    "eng_temp": {
        "table": TEMP,
        "ticks": [(200, 1200, 50, "minor"), (200, 1200, 100, "major")],
        "figures": [(v, str(v // 100)) for v in range(200, 1201, 200)],
        "cap": 0.15,
        "edge": 0.76,
        "names": [("TEMP", 0.0, 0.36, 0.065), ("°C X100", 0.0, 0.26, 0.055)],
        "arcs": [(400, 950, GREEN), (950, 1030, AMBER), (1030, 1060, RED)],
        "needles": [("value", "gauge", TEMP)],
        "vernier": {"at": (0.0, -0.46), "r": 0.20, "modulo": 10.0, "divide": 10.0},
        "hub": 0.08,
    },
    "oil_press": {
        "table": OIL,
        "ticks": [(0, 100, 5, "minor"), (0, 100, 10, "major")],
        "figures": [(v, str(v)) for v in range(0, 101, 20)],
        "cap": 0.15,
        "edge": 0.76,
        "names": [("OIL PRESS", 0.0, -0.30, 0.07), ("P.S.I.", 0.0, 0.28, 0.07)],
        "arcs": [(0, 15, RED), (15, 25, AMBER), (25, 80, GREEN), (95, 100, RED)],
        "needles": [("value", "gauge", OIL)],
        "hub": 0.08,
    },
    "nozzle": {
        "table": NOZ,
        "ticks": [(0, 100, 5, "minor"), (0, 100, 10, "major")],
        "figures": [(v, str(v // 10)) for v in range(0, 101, 20)],
        "cap": 0.15,
        "edge": 0.76,
        "names": [("NOZ POS", 0.0, 0.30, 0.07), ("% X10", 0.0, -0.30, 0.06)],
        "needles": [("value", "gauge", NOZ)],
        "hub": 0.08,
    },
    "fuel_flow": {
        "table": FLOW,
        "ticks": [(0, 12000, 500, "minor"), (0, 12000, 1000, "major")],
        "figures": [(v, str(v // 1000)) for v in range(0, 12001, 2000)],
        "cap": 0.15,
        "edge": 0.76,
        "names": [("FUEL FLOW", 0.0, 0.30, 0.07), ("PPH X1000", 0.0, -0.30, 0.06)],
        "needles": [("value", "gauge", FLOW)],
        "hub": 0.08,
    },
    "nozzle_angle": {
        "table": NOZ_ANGLE,
        "ticks": [(0, 120, 5, "minor"), (0, 120, 10, "medium"), (0, 120, 30, "major")],
        "figures": [(v, str(v)) for v in range(0, 121, 30)],
        "cap": 0.14,
        "edge": 0.76,
        "names": [("NOZZLE", 0.0, -0.28, 0.07), ("DEG", 0.0, -0.39, 0.06)],
        "needles": [("value", "gauge", NOZ_ANGLE)],
        "hub": 0.08,
    },
    # The fuel quantity indicator (as the A-10's): L and R pointers, thousands of pounds a side
    # (the fuel shared evenly), the total in pounds on drums under TOTAL LBS (its tens and units
    # printed 0).
    "fuel_qty": {
        "table": FUEL_L,
        "ticks": [],
        "figures": [],
        "cap": 0.11,
        "edge": 0.76,
        "names": [("FUEL", 0.0, -0.20, 0.10), ("LBS X1000", 0.0, -0.32, 0.06), ("L", -0.30, -0.05, 0.08), ("R", 0.30, -0.05, 0.08), ("TOTAL LBS", 0.0, 0.48, 0.05)],
        "sides": [(FUEL_L, "L"), (FUEL_R, "R")],
        "needles": [("value", "fuel", FUEL_L, {"divide": 2000.0}), ("value", "fuel", FUEL_R, {"divide": 2000.0})],
        "hub": 0.08,
        # The total's drums (place values) in their window (x centres, width, bottom, top,
        # radius, in Ro), the printed zeros after them.
        "total": {"places": [10000, 1000, 100], "x": [-0.15, -0.05, 0.05], "w": 0.095, "window": (0.24, 0.38), "r": 0.20, "zeros": [0.15, 0.25]},
    },
    "asi_x100": {
        "table": ASI_X100,
        "ticks": [(60, 200, 10, "minor"), (100, 200, 50, "major"), (200, 300, 20, "minor"), (300, 850, 50, "minor"), (300, 800, 100, "major")],
        "figures": [(60, ".6"), (100, "1"), (150, "1.5"), (200, "2"), (300, "3"), (400, "4"), (500, "5"), (600, "6"), (700, "7"), (800, "8")],
        "cap": 0.13,
        "edge": 0.76,
        "names": [("KNOTS", 0.16, -0.12, 0.09), ("X100", 0.16, -0.26, 0.08)],
        "needles": [("value", "long", ASI_X100)],
        "hub": 0.07,
    },
    "aoa_f15": {
        "table": AOA_F15,
        "ticks": [(0, 45, 1, "minor"), (0, 45, 5, "medium"), (0, 40, 10, "major")],
        "figures": [(v, str(v)) for v in range(0, 41, 10)],
        "cap": 0.13,
        "edge": 0.76,
        "names": [("ANGLE OF", 0.0, 0.33, 0.085), ("ATTACK", 0.0, 0.19, 0.085)],
        "needles": [("value", "long", AOA_F15)],
        "hub": 0.08,
    },
    "cabin_alt": {
        "table": CABIN,
        "ticks": [(0, 50, 1, "minor"), (0, 50, 5, "medium"), (0, 50, 10, "major")],
        "figures": [(v, str(v)) for v in range(0, 51, 10)],
        "cap": 0.13,
        "edge": 0.76,
        "names": [("PRESS ALT", 0.0, -0.24, 0.075), ("X1000", 0.0, -0.37, 0.07)],
        "needles": [("value", "long", CABIN, {"divide": 1000.0})],
        "hub": 0.08,
    },
    "hyd_press": {
        "table": HYD,
        "ticks": [(0, 4000, 500, "minor"), (0, 4000, 1000, "major")],
        "figures": [(0, "0"), (2000, "2"), (4000, "4")],
        "cap": 0.20,
        "edge": 0.74,
        "names": [("HYD", 0.0, 0.24, 0.15), ("X1000", 0.0, -0.30, 0.12)],
        "arcs": [(2500, 2850, AMBER), (2850, 3250, GREEN), (3250, 3600, RED)],
        "needles": [("value", "gauge", HYD)],
        "hub": 0.10,
    },
}

# The F-15E's FUEL QTY (a rectangular instrument, Ro its half width, y up to H = h / w): the
# title, the internal fuel's dial (centre, radius) with the bingo index round its rim, the
# total's counter (three drums and two printed zeros: x of its middle, window bottom and top,
# a cell's width) under TOTAL LBS, the LEFT and RIGHT feed tanks' counters (two drums and two
# zeros each: the total halved, up to the feed tanks' 6400 lbs), the tank selector knob's
# legends round it at the bottom and the BINGO knob at the top right.
FUEL_F15E = {
    "title": 1.17,
    "dial": (-0.10, 0.36),
    "radius": 0.66,
    "total": (0.0, -0.33, -0.15, 0.16),
    "total_label": -0.42,
    "sides": [(-0.56, "LEFT"), (0.56, "RIGHT")],
    "side_window": (-0.72, -0.56, 0.15),
    "side_label": -0.49,
    "feed": 6400.0,
    "knob": (0.0, -1.08, 0.13),
    "bingo": (0.80, 0.86, 0.10),
    "legends": [("BIT", 238.0), ("FEED", 262.0), ("INTL WNG", 292.0), ("TANK 1", 330.0), ("EXT WNG", 30.0), ("EXT CTR", 70.0), ("CONF TANK", 105.0)],
}


# --- The attitude and heading instruments, the tapes, the pointer scales, the slip tube and the
# fuel quantity panels (row 4 on).

# The attitude balls' picture: one equirectangular map (heading 0..360 across, pitch 90..-90
# down), the sky grey over the black ground; and the row-7 strip patches (solid colours).
BALL = (0, 4 * SLOT, 2 * SLOT, SLOT)
_R7 = 7 * SLOT
PATCHES = {
    "yellow": ((236, 200, 40), 255),
    "orange": ((236, 120, 24), 220),
    "white": ((236, 236, 230), 255),
    "black": ((14, 14, 14), 0),
    "green": (GREEN, 160),
    "amber": (AMBER, 200),
}
for _i, _name in enumerate(PATCHES):
    STRIPS[_name + "_patch"] = (256 + 8 + _i * 32, _R7 + 7 * 64 + 8, 24, 24)
# The tape drums' strips (x, y, w, h): laid along x (the drum's way round, down its face), 64
# texels across.
for _i, _name in enumerate(("f111_aoa", "f111_mach", "f111_kts", "f111_vv", "f111_alt", "f111_k")):
    STRIPS[_name] = (0, _R7 + _i * 64, ATLAS, 64)
STRIPS["aoa_tape"] = (0, _R7 + 6 * 64, ATLAS // 2, 64)
STRIPS["vvi_tape"] = (ATLAS // 2, _R7 + 6 * 64, ATLAS // 2, 64)
# The slip tube's face.
SLIP_FACE = (0, _R7 + 7 * 64, 256, 64)

# The attitude indicators (ADI: the main one, standby: the small one): the ball's radius and
# the mask's hole (Ro), how far the ball is squashed towards the panel (so the case need not be
# as deep as the ball), its front's height off the panel, the glass's and the case's (metres at
# the model's size), the bank scale's ticks (inner, outer radius).
ADI = {
    "adi": {"ball": 0.84, "hole": 0.80, "squash": 0.35, "front": 0.0135, "glass": 0.0152, "case": 0.0160, "bank": (0.83, 0.96), "flag": (-0.62, -0.46, -0.66, -0.56)},
    "adi_stby": {"ball": 0.88, "hole": 0.84, "squash": 0.50, "front": 0.0120, "glass": 0.0132, "case": 0.0140, "bank": (0.86, 0.97), "flag": None},
}
# The two-axis attitude indicators (the F-16's, the A-10's: the ball turns in pitch and roll
# only, no heading on it, the bank scale at the bottom, a white W for the aircraft): as the
# main ADI, in their own colours (sky, ground). Their balls' maps are a SLOT square each
# (BALL2): the front, BALL2_FRONT of the width, holds the half of the ball within 90 degrees of
# the nose; the back is squeezed round the edges (it shows only past the vertical).
# (The OFF flag top left, clear of the bank scale.)
ADI["adi_f16"] = dict(ADI["adi"], two_axis=True, sky=(150, 166, 182), ground=(86, 54, 40), flag=(-0.62, -0.46, 0.56, 0.66))
ADI["adi_a10"] = dict(ADI["adi"], two_axis=True, sky=(208, 212, 212), ground=(30, 30, 32), flag=(-0.62, -0.46, 0.56, 0.66))
BALL2 = {"adi_f16": (0, 8 * SLOT, SLOT, SLOT), "adi_a10": (SLOT, 8 * SLOT, SLOT, SLOT)}
BALL2_FRONT = 0.78


def ball2_u(d):
    """A two-axis ball's map across (0..1) at `d` degrees round from the nose (-180..180)."""
    a = min(abs(d), 180.0)
    if a <= 90.0:
        u = a / 90.0 * BALL2_FRONT / 2
    else:
        u = BALL2_FRONT / 2 + (a - 90.0) / 90.0 * (1.0 - BALL2_FRONT) / 2
    return 0.5 + (u if d >= 0 else -u)


# The bank pointer's scale: the roll (degrees, right positive) to its angle (clockwise: it
# turns with the ball, against the bank).
BANK = [(-180.0, 180.0), (180.0, -180.0)]
# The ball's pitch marks: every 5 degrees (10 labelled) to 80, at these headings.
LADDER_HEADINGS = [22.5 + 45 * k for k in range(8)]

# The horizontal situation indicator: a square face behind a square glass (its half side,
# Ro: the case's opening), the compass card's radius (Ro: as large as a round instrument's
# dial leaves for the index marks round it), the counters in the face's upper corners (range
# left, course right: three drums each, x centres, width, window bottom and top, drum radius),
# the card's turn (its heading's: the card turns against it), the pointers' (bearing to the
# waypoint, against the nose). The pointers were drawn for a card of HSI_CARD_DRAWN.
HSI_FACE = 1.04
HSI_CARD = 0.90
HSI_CARD_DRAWN = 0.66
HSI_COUNTERS = {
    "range": {"x": [-0.89, -0.78, -0.67], "places": [100, 10, 1]},
    "course": {"x": [0.67, 0.78, 0.89], "places": [100, 10, 1]},
}
HSI_COUNTER = {"w": 0.10, "window": (0.86, 0.98), "r": 0.20}
HEADING = [(0.0, 0.0), (360.0, -360.0)]
RELATIVE = [(-360.0, -360.0), (360.0, 360.0)]
# Where the bearing pointer parks without a waypoint (degrees, 3 o'clock).
BEARING_PARK = 90.0


def _tape(lo, hi, per, ref, extra=0.0):
    """A tape drum's scale: its marks' angles (degrees down from the front: higher values above
    it) at `per` degrees a unit about `ref`, held `extra` past the ends."""
    return [(lo - extra, -per * (lo - extra - ref)), (hi + extra, -per * (hi + extra - ref))]


# The tape drums (F-16-style AOA and VVI, the F-111's): radius (Ro), its squash, the drum's
# width (Ro), the scale (value, angle) and the strip's span of angles (degrees down from the
# front, the rest of the drum black), ticks [(v0, v1, step, kind)], labels [(value, text)],
# coloured bands [(v0, v1, colour)] on the right of the tape, hatching past the scale's ends.
TAPES = {
    "aoa_tape": {"r": 2.667, "squash": 0.5, "w": 1.30, "scale": _tape(-5, 35, 7.0, 15), "span": (-160.0, 160.0), "range": (-5, 35),
                 "ticks": [(-5, 35, 1, "minor"), (-5, 35, 5, "major")], "labels": [(v, str(v)) for v in range(-5, 36, 5)], "cap": 0.36,
                 "bands": [(8, 12, GREEN), (25, 35, RED)]},
    "vvi_tape": {"r": 2.667, "squash": 0.5, "w": 1.30, "scale": _tape(-6000, 6000, 0.0275, 0), "span": (-170.0, 170.0), "range": (-6000, 6000),
                 "ticks": [(-6000, 6000, 500, "minor"), (-6000, 6000, 1000, "major")], "labels": [(v, str(abs(v) // 1000)) for v in range(-6000, 6001, 1000)], "cap": 0.36},
}

# The F-111's flat tapes: a tape on rollers behind each window, only its flat run between them
# showing, moving under the fixed index (the game slides its picture: part "belt"). `per`: Ro
# of tape a unit (the window, F111_WINDOW, shows its height / per units), `ref` the value at the
# index with the picture at rest, `paint` the values the strip shows (top, bottom ends: the
# scale's `range` and hatching past it); a fine tape repeating every `modulo` (the altitude's
# hundreds) shows a period and a window's worth either side.
F111_WINDOW_H = 1.985 - (-1.435)
FLAT_TAPES = {
    "f111_aoa": {"w": 0.46, "per": F111_WINDOW_H / 24.0, "ref": 15.0, "paint": (-17.0, 47.0), "range": (-5, 35),
                 "ticks": [(-5, 35, 1, "minor"), (-5, 35, 5, "major")], "labels": [(v, str(v)) for v in range(-5, 36, 5)], "cap": 0.10,
                 "bands": [(8, 12, GREEN)]},
    "f111_mach": {"w": 0.60, "per": F111_WINDOW_H / 0.7, "ref": 1.5, "paint": (-0.35, 3.35), "range": (0.0, 3.0),
                  "ticks": [(0.0, 3.0, 0.05, "minor"), (0.0, 3.0, 0.1, "major")], "labels": [(v / 10, ("%.1f" % (v / 10)).lstrip("0") if v < 10 else "%.1f" % (v / 10)) for v in range(0, 31)], "cap": 0.10},
    "f111_kts": {"w": 0.64, "per": F111_WINDOW_H / 240.0, "ref": 500.0, "paint": (-120.0, 1120.0), "range": (0, 1000),
                 "ticks": [(0, 1000, 10, "minor"), (0, 1000, 50, "major")], "labels": [(v, str(v)) for v in range(0, 1001, 50)], "cap": 0.095},
    "f111_vv": {"w": 0.46, "per": F111_WINDOW_H / 6000.0, "ref": 0.0, "paint": (-9000.0, 9000.0), "range": (-6000, 6000),
                "ticks": [(-6000, 6000, 500, "minor"), (-6000, 6000, 1000, "major")], "labels": [(v, str(abs(v) // 1000)) for v in range(-6000, 6001, 1000)], "cap": 0.10},
    "f111_alt": {"w": 0.68, "per": F111_WINDOW_H / 1200.0, "ref": 500.0, "paint": (-1000.0, 2000.0), "range": None, "modulo": 1000.0,
                 "ticks": [(-1000, 2000, 50, "minor"), (-1000, 2000, 100, "major")], "labels": [(v, str((v // 100) % 10)) for v in range(-1000, 2001, 100)], "cap": 0.10},
    "f111_k": {"w": 0.56, "per": F111_WINDOW_H / 12000.0, "ref": 35000.0, "paint": (-6000.0, 76000.0), "range": (0, 70000),
               "ticks": [(0, 70000, 500, "minor"), (0, 70000, 1000, "major")], "labels": [(v, str(v // 1000)) for v in range(0, 70001, 1000)], "cap": 0.10},
}


def flat_u(name, v):
    """Where value v is along a flat tape's strip (atlas texels from its top end)."""
    t = FLAT_TAPES[name]
    hi, lo = t["paint"][1], t["paint"][0]
    return STRIPS[name][2] * (hi - v) / (hi - lo)


def flat_scale(name):
    """A flat tape's picture's slide (UV, across the atlas) to show value v at the index, from
    its rest (its `ref` there): [(value, du)] at its scale's ends (or a period's)."""
    t = FLAT_TAPES[name]
    ends = (0.0, t["modulo"]) if t.get("modulo") else t["range"]
    return [(float(v), (flat_u(name, v) - flat_u(name, t["ref"])) / ATLAS) for v in ends]


# The engines' vertical tape instruments (the A-6's, the F-14's): the name, the full scale, the
# labelled step and its divisor, the red line.
ENGINE_TAPES = {
    "tape_rpm": ("RPM", 110.0, 20.0, 10.0, 102.0),
    "tape_egt": ("EGT", 1000.0, 200.0, 100.0, 900.0),
    "tape_flow": ("FF", 12000.0, 2000.0, 1000.0, 12000.0),
    "tape_oil": ("OIL", 100.0, 20.0, 10.0, 90.0),
}
# Their windows (x0, x1 in Ro; the bars rise from y0 to y1) and the scale's ticks' x centres.
ENGINE_BARS = [(-0.84, -0.48), (0.48, 0.84)]
ENGINE_SCALE = (2.181, -2.417)
ENGINE_TICKS_X = (-0.30, 0.30)

# The pointer scales (the F-14's wing sweep, angle of attack and antenna elevation): the name,
# the value at the top and at the bottom, the labelled step, the tick step, a second (hollow)
# pointer.
POINTER_SCALES = {
    "scale_sweep": ("SWEEP", 20.0, 68.0, 10.0, 5.0, True),
    "scale_aoa": ("AOA", 30.0, 0.0, 10.0, 5.0, False),
    "scale_antenna": ("EL", 60.0, -60.0, 20.0, 10.0, True),
}
# The scale's top and bottom as shares of the height down from the top, the line's x (Ro), the
# labels' x, the pointers' tip x and back x (Ro) and half height (Ro).
POINTER_SPAN = (0.12, 0.96)
POINTER_LINE = 0.0
POINTER_LABELS = -0.60
POINTER_SHAPE = (0.06, 0.84, 0.24)

# The F-111's tape instruments: the columns (name, x0, x1 in Ro, strip), the window (top,
# bottom in Ro), the counters (name, x0, x1, drum places, the lowest's, printed zeros, a
# decimal point after the first drum).
F111 = {
    "f111_speed": {
        "columns": [("AOA", -0.92, -0.46, "f111_aoa", "aoa"), ("M", -0.38, 0.22, "f111_mach", "aux"), ("KT", 0.30, 0.94, "f111_kts", "value")],
        "counters": [("MACH", -0.88, -0.04, [1.0, 0.1, 0.01], 0, "aux", True), ("KNOTS", 0.08, 0.92, [100.0, 10.0, 1.0], 0, "value", False)],
    },
    "f111_alt": {
        "columns": [("VV", -0.92, -0.46, "f111_vv", "aux"), ("ALT", -0.38, 0.30, "f111_alt", "value"), ("K", 0.38, 0.94, "f111_k", "value")],
        "counters": [("ALTITUDE", -0.60, 0.60, [10000.0, 1000.0, 100.0], 2, "value", False)],
    },
}
F111_WINDOW = (1.985, -1.435)
# The counters' windows (top, bottom in Ro).
F111_COUNTER = (-1.70, -2.00)

# The slip tube (the A-6's): its arc's radius (Ro) round a centre above, the ball's place at
# the middle (y, Ro), its size, the tube's half thickness and how far the ball rolls each way
# (degrees round the centre).
SLIP_TUBE = {"r": 3.58, "y": -0.06, "ball": 0.13, "tube": 0.15, "half": 14.0, "roll": 10.7}
SLIP_ROLL = [(-1.0, SLIP_TUBE["roll"]), (1.0, -SLIP_TUBE["roll"])]

# The fuel quantity panels (the F-14's, the F-4E's, the F-117A's): a dial of the total (pounds,
# 0..10,000 over 300 degrees) over the total's and the bingo fuel's counters; all in units of
# the height's thirtieth from the top (as the old flat panel's), x in shares of the width.
FUEL_PANEL = [(0.0, -150.0), (10000.0, 150.0)]
FUEL_PANEL_LAYOUT = {
    "title": 2.0, "dial": 12.0, "radius": 8.2, "total_label": 21.6, "total": (0.5, 24.2, 9.5, 2.8),
    "bingo_label": (0.24, 28.0), "bingo": (0.62, 28.0, 7.5, 2.0),
}

# The new models: round ones as before; rectangular ones by their case's size (w, h metres)
# and face rectangle in the atlas ("rect").
_R6 = 6 * SLOT


def _row6():
    out, x = {}, 0
    for name, w, h in (("tape_aoa", 18, 52), ("tape_vvi", 18, 52), ("tape_rpm", 38, 112), ("tape_egt", 38, 112), ("tape_flow", 38, 112), ("tape_oil", 38, 112),
                       ("f111_speed", 46, 110), ("f111_alt", 46, 110), ("scale_sweep", 32, 86), ("scale_aoa", 30, 86), ("scale_antenna", 30, 130)):
        pw = int(round(SLOT * w / h / 2.0)) * 2
        out[name] = (w / 1000.0, h / 1000.0, (x, _R6, pw, SLOT))
        x += pw + 4
    assert x <= ATLAS, x
    return out


for _name, (_w, _h, _rect) in _row6().items():
    _kind = "drum_tape" if _name in ("tape_aoa", "tape_vvi") else ("bar_tape" if _name in ENGINE_TAPES else ("f111" if _name in F111 else "pointer_scale"))
    MODELS[_name] = {"w": _w, "h": _h, "rect": _rect, "kind": _kind}
MODELS["adi"] = {"d": 0.100, "slot": (0, 5), "case": "square", "side": 1.10, "kind": "adi"}
MODELS["adi_stby"] = {"d": 0.064, "slot": (1, 5), "case": "square", "side": 1.13, "kind": "adi"}
# (The two-axis ADIs share their mask.)
MODELS["adi_f16"] = {"d": 0.100, "slot": (2, 8), "case": "square", "side": 1.10, "kind": "adi"}
MODELS["adi_a10"] = {"d": 0.100, "slot": (2, 8), "case": "square", "side": 1.10, "kind": "adi"}
MODELS["hsi"] = {"d": 0.100, "slot": (3, 4), "case": "square", "side": 1.10, "kind": "hsi"}
MODELS["slip_tube"] = {"w": 0.072, "h": 0.018, "rect": SLIP_FACE, "kind": "slip"}
MODELS["fuel_panel"] = {"w": 0.080, "h": 0.080, "rect": (2 * SLOT, 5 * SLOT, SLOT, SLOT), "kind": "fuel_panel"}
MODELS["fuel_panel_tall"] = {"w": 0.088, "h": 0.105, "rect": (3 * SLOT, 5 * SLOT, 430, SLOT), "kind": "fuel_panel"}
MODELS["fuel_f15e"] = {"w": 0.064, "h": 0.0819, "rect": (0, 9 * SLOT, 400, SLOT), "kind": "fuel_f15e"}
# The compass card's picture.
HSI_CARD_SLOT = (2, 4)
# The tapes' drum strips by model and column.
DRUM_TAPE = {"tape_aoa": "aoa_tape", "tape_vvi": "vvi_tape"}


def is_rect(model):
    return "rect" in MODELS[model]


def slot_rect(model):
    """A model's face square in the atlas (x, y, w, h texels, y down): a slot, or a quarter of
    one (column, row, quarter: 0 top left, 1 top right, 2 bottom left, 3 bottom right); a
    rectangular model's face rectangle."""
    if model == "mach_card":
        slot = MACH_CARD_SLOT
    elif model == "hsi_card":
        slot = HSI_CARD_SLOT
    elif is_rect(model):
        return MODELS[model]["rect"]
    else:
        slot = MODELS[model]["slot"]
    if len(slot) == 3:
        c, r, q = slot
        h = SLOT // 2
        return (c * SLOT + (q % 2) * h, r * SLOT + (q // 2) * h, h, h)
    c, r = slot
    return (c * SLOT, r * SLOT, SLOT, SLOT)


def radalt_angle(feet):
    """The radar altimeter needle's angle (degrees) at a height."""
    return interp(RADALT_SCALE, feet)


def counter_cells(spec):
    """An F-111 counter's (F111 "counters") drum cells: (x centre, width) each."""
    name, x0, x1, places, zeros, _, _ = spec
    cw = (x1 - x0) / (len(places) + zeros)
    return [(x0 + cw * (i + 0.5), cw) for i in range(len(places))]


def fuel_counters(model):
    """A fuel quantity panel's counters: (role, x centre, y centre, cell width, height), Ro;
    their first three cells drums, the last two printed 0."""
    H = MODELS[model]["h"] / MODELS[model]["w"]
    L = FUEL_PANEL_LAYOUT
    u = 2 * H / 30
    out = []
    for role, (share, units, cw, ch) in (("value", L["total"]), ("aux", L["bingo"])):
        out.append((role, -1.0 + 2.0 * share, H - units * u, cw * u / 5, ch * u))
    return out
