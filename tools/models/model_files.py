"""Which model file holds each aircraft-family model (`aircraft_NNN`).

The aircraft family's models were all in assets-src/blend/aircraft.blend (assets/models/aircraft.glb)
until its hundred numbers (0-99) ran out. They are split by faction now, their numbers and node
names unchanged:
- `aircraft_blue`: the western aircraft,
- `aircraft_red`: the Soviet and Russian aircraft,
- `aircraft`: everything else: the stores the jets hang and their racks, the missiles in flight,
  the supply drop, the wreck.

New aircraft-family models are numbered from 200 (`NEW_MODELS`); 100-109 are the drones'
(drones.glb), 110-199 the air defences' (aaa.glb). src/model_files.rs mirrors these lists, and
its test checks them against the shipped files.
"""

BLUE = {
    3,  # F/A-18D
    5,  # F-14
    8,  # F-4E
    19,  # Mirage F1
    20,  # F-5
    21,  # F-15C
    23,  # F-16
    24,  # F-117A
    25,  # UH-60
    26,  # F/A-18C
    27,  # A-6
    29,  # F-111
    30,  # C-5
    32,  # A-10
    34,  # F-15E
    37,  # F-35C
    43,  # AH-1Z
    45,  # Tornado
    46,  # RAH-66
    47,  # AV-8B
    48,  # OH-58D
    49,  # CH-47
    75,  # F-22A
    76,  # C-130 / AC-130
    77,  # AH-64
    78,  # MH-60R
    79,  # F/A-18E
    81,  # EA-18G
    200,  # Rafale
    205,  # Typhoon
    211,  # A-4E
}
RED = {
    0,  # MiG-25
    2,  # MiG-19
    4,  # Il-28
    6,  # An-72
    7,  # MiG-23
    9,  # A-50
    13,  # Yak-38
    14,  # Tu-95
    16,  # MiG-29
    17,  # Su-22
    18,  # MiG-17
    22,  # Su-27
    28,  # MiG-21
    31,  # Su-24
    33,  # Su-25
    38,  # Su-35
    39,  # Su-33
    40,  # Su-30SM
}
# The aircraft family's numbers: the first hundred, and the new ones.
NEW_MODELS = range(200, 300)


def family(index):
    """True for a number of the aircraft family."""
    return 0 <= index < 100 or index in NEW_MODELS


def file_of(index):
    """The file stem (blend and glb) holding aircraft-family model `index`."""
    if index in BLUE:
        return "aircraft_blue"
    if index in RED:
        return "aircraft_red"
    return "aircraft"


def file_of_name(name):
    """The file stem holding an `aircraft_NNN` model (or a node of it, `aircraft_NNN_...`)."""
    return file_of(int(name.split("_")[1][:3]))


STEMS = ("aircraft", "aircraft_blue", "aircraft_red")


def blend_stem(path):
    """The file stem of one of the split blends (its models are those `file_of` puts there)."""
    import os

    stem = os.path.splitext(os.path.basename(path))[0]
    if stem not in STEMS:
        raise SystemExit(f"{path}: not one of the aircraft blends {STEMS}")
    return stem


def here(index, path):
    """True if aircraft-family model `index` belongs in the blend at `path`."""
    return file_of(index) == blend_stem(path)


def append_others(path):
    """Appends (for this session, not saved) the models of the other split blends to the open
    blend at `path`: for the tools that need the jets and their stores together."""
    import os

    import bpy

    for stem in STEMS:
        if stem == blend_stem(path):
            continue
        other = os.path.join(os.path.dirname(os.path.abspath(path)), f"{stem}.blend")
        with bpy.data.libraries.load(other) as (src, dst):
            dst.objects = [n for n in src.objects if n.startswith("aircraft_")]
        for ob in dst.objects:
            if ob is not None:
                bpy.context.scene.collection.objects.link(ob)
