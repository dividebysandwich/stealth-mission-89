# The liveries' fonts

The letters of the liveries' texts besides the game's own block letters
(`crates/stealth-livery/src/font.rs`): parts of these fonts from
[Google Fonts](https://github.com/google/fonts), under names of their own.

| File | From | Copyright |
|---|---|---|
| `stencil.ttf` | Saira Stencil One, `ofl/sairastencilone/SairaStencilOne-Regular.ttf` | Copyright 2019 The Saira Stencil Project Authors (https://github.com/Omnibus-Type/Saira/SairaStencil) |
| `condensed.ttf` | Oswald (Bold), `ofl/oswald/Oswald[wght].ttf` | Copyright 2016 The Oswald Project Authors (https://github.com/googlefonts/OswaldFont) |
| `wide.ttf` | Russo One, `ofl/russoone/RussoOne-Regular.ttf` | Copyright (c) 2011-2012, Jovanny Lemonad (jovanny.ru), with Reserved Font Name "Russo" |
| `slab.ttf` | Alfa Slab One, `ofl/alfaslabone/AlfaSlabOne-Regular.ttf` | Copyright 2016 The Alfa Slab One Project Authors (http://www.jmsole.cl | info@jmsole.cl), with Reserved Font Name "Alfa Slab". |
| `script.ttf` | Lobster, `ofl/lobster/Lobster-Regular.ttf` | Copyright 2010 The Lobster Project Authors (https://github.com/impallari/The-Lobster-Font), with Reserved Font Name "Lobster". |
| `blackletter.ttf` | UnifrakturCook, `ofl/unifrakturcook/UnifrakturCook-Bold.ttf` | Copyright (c) 2010, j. 'mach' wust, with Reserved Font Name UnifrakturCook. Copyright (c) 2009, Peter Wiegel. |
| `marker.ttf` | Permanent Marker, `apache/permanentmarker/PermanentMarker-Regular.ttf` | Copyright (c) 2010 by Font Diner, Inc. All rights reserved. |

All but `marker.ttf` are licensed under the SIL Open Font License, Version 1.1 (`LICENSE-OFL.txt`);
`marker.ttf` under the Apache License, Version 2.0 (`LICENSE-marker.txt`). Changed from the
originals: only the letters listed in `tools/livery_fonts.py` are kept, without hints, kerning and
ligatures, and Oswald at its bold weight only.

## Making them again

Download the fonts named above into one folder, `pip install fonttools`, then
`python tools/livery_fonts.py <folder>`.
