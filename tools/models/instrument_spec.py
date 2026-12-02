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

# Texture atlas: square, SLOT texels a face.
ATLAS = 2048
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
}


def slot_rect(model):
    """A model's face square in the atlas (x, y, w, h texels, y down): a slot, or a quarter of
    one (column, row, quarter: 0 top left, 1 top right, 2 bottom left, 3 bottom right)."""
    slot = MACH_CARD_SLOT if model == "mach_card" else MODELS[model]["slot"]
    if len(slot) == 3:
        c, r, q = slot
        h = SLOT // 2
        return (c * SLOT + (q % 2) * h, r * SLOT + (q // 2) * h, h, h)
    c, r = slot
    return (c * SLOT, r * SLOT, SLOT, SLOT)


def radalt_angle(feet):
    """The radar altimeter needle's angle (degrees) at a height."""
    return interp(RADALT_SCALE, feet)
