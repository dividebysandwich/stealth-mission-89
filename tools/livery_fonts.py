"""Makes the liveries' fonts (assets/liveries/fonts) from the full ones: the letters an aircraft needs,
under names of their own (the licences reserve some of the fonts' names).

    python tools/livery_fonts.py <folder with the fonts of assets/liveries/fonts/README.md>
"""

import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

OUT = Path(__file__).resolve().parent.parent / "assets/liveries/fonts"
FONTS = {
    "stencil": "SairaStencilOne-Regular.ttf",
    "condensed": "Oswald[wght].ttf",
    "wide": "RussoOne-Regular.ttf",
    "slab": "AlfaSlabOne-Regular.ttf",
    "marker": "PermanentMarker-Regular.ttf",
    "script": "Lobster-Regular.ttf",
    "blackletter": "UnifrakturCook-Bold.ttf",
}
# Latin with the accents of the game's languages, Cyrillic, some punctuation.
LETTERS = [*range(0x20, 0x7F), *range(0xA1, 0x180), 0x218, 0x219, 0x21A, 0x21B, *range(0x400, 0x460)]
LETTERS += [0x490, 0x491, 0x1E9E, 0x2013, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x201E, 0x2022]
LETTERS += [0x2116]

for name, file in FONTS.items():
    font = TTFont(Path(sys.argv[1]) / file)
    if "fvar" in font:
        font = instancer.instantiateVariableFont(font, {"wght": 700})
    options = subset.Options(layout_features=[], hinting=False, name_IDs=[0, 13, 14], notdef_outline=False)
    options.drop_tables += ["GSUB", "GPOS", "GDEF", "DSIG", "STAT", "meta"]
    s = subset.Subsetter(options)
    s.populate(unicodes=LETTERS)
    s.subset(font)
    for i, text in ((1, f"SM89 {name}"), (2, "Regular"), (4, f"SM89 {name}"), (6, f"SM89-{name}")):
        font["name"].setName(text, i, 3, 1, 0x409)
    font.save(OUT / f"{name}.ttf")
    print(name, (OUT / f"{name}.ttf").stat().st_size, len(font.getBestCmap()))
