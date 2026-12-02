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

# Texture atlas: square, SLOT texels a face.
ATLAS = 2048
SLOT = 512

# Colours (sRGB 0..255): the dial's matte black, the ink, the red and the flag grey.
FACE = (24, 24, 26)
INK = (232, 232, 226)
RED = (196, 36, 32)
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
BARO_WINDOW = (-0.385, -0.265)
BARO_R = 0.18
# STBY flag window (x0, x1, y0, y1) and how far the flag slides out of it (Ro, down; up for
# the STBY flag, the counter's windows are under it).
STBY_WINDOW = (-0.53, -0.21, 0.29, 0.40)
STBY_SLIDE = -0.14
OFF_SLIDE = 0.14

# The radar altimeter's scale: (feet, degrees) at the labelled marks, the needle's angle
# between them linear (src/cockpit3d/instruments.rs `RADALT_SCALE` has the same).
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
# over the dial's diameter), and its kind.
MODELS = {
    # AAU-34/A counter-drum-pointer altimeter, inches of mercury (A-10, F-16, F-4E, F-14, ...).
    "alt_aau34": {"d": 0.070, "slot": (0, 0), "case": "square", "side": 1.13, "kind": "alt", "baro": "2992", "unit": "IN HG"},
    # The same mechanism set in millibars (the Tornado).
    "alt_mb": {"d": 0.070, "slot": (1, 0), "case": "square", "side": 1.13, "kind": "alt", "baro": "1013", "unit": "MB"},
    # AN/APN-194 radar altimeter indicator, 0-5000 ft (A-6E, F-14, F-4E, A-10).
    "radalt_apn194": {"d": 0.064, "slot": (2, 0), "case": "octagon", "side": 1.20, "kind": "radalt"},
}


def slot_rect(model):
    """A model's face square in the atlas (x, y, w, h texels, y down)."""
    c, r = MODELS[model]["slot"]
    return (c * SLOT, r * SLOT, SLOT, SLOT)


def radalt_angle(feet):
    """The radar altimeter needle's angle (degrees) at a height."""
    v = max(0.0, min(5000.0, feet))
    for (f0, a0), (f1, a1) in zip(RADALT_SCALE, RADALT_SCALE[1:]):
        if v <= f1:
            return a0 + (a1 - a0) * (v - f0) / (f1 - f0)
    return RADALT_SCALE[-1][1]
