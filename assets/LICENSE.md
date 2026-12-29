# Licences

Stealth Mission 89, Copyright (C) dividebysandwich and contributors.

## Code: GNU GPL v3

The program's source code is licensed under the GNU General Public License, version 3 only
(GPL-3.0-only). Its text is in `LICENSE` at the top of the source tree and beside the
executable in the release packages. This covers the shaders in `assets/shaders/`; they are code.

## Assets: CC BY-NC-SA 4.0

Everything else in `assets/` and `assets-src/` (models, Blender files, cockpits, textures,
sounds, music, theaters, missions, simulation data, palettes and translations) is licensed under
the Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International License
(CC BY-NC-SA 4.0). Its text is in `LICENSE-CC-BY-NC-SA-4.0.txt` in this folder, and it is also at
<https://creativecommons.org/licenses/by-nc-sa/4.0/>.

Credit: "Stealth Mission 89 by dividebysandwich and contributors,
https://github.com/dividebysandwich/stealth-mission-89".

## Third-party files under their own licences

These are not covered by either licence above:

| Files | Origin | Licence |
| --- | --- | --- |
| `assets/fonts/lucide.ttf`, `assets-src/fonts/lucide-backup.ttf` | Lucide icons | ISC and MIT, see `assets/fonts/LICENSE-lucide.txt` |
| `assets/fonts/NotoSans*-Subset.otf` | Noto Sans CJK, Adobe | SIL Open Font License 1.1, see `assets/fonts/README.md` |
| `assets/liveries/fonts/*.ttf` (also compiled into the program) | Parts of Saira Stencil One, Oswald, Russo One, Alfa Slab One, Lobster, UnifrakturCook and Permanent Marker | SIL Open Font License 1.1, Permanent Marker Apache License 2.0, see `assets/liveries/fonts/README.md` |
| `assets-src/cmudict/cmudict.dict` (compiled into the program) | CMU Pronouncing Dictionary | BSD-2-Clause, see `assets/LICENSE-cmudict.txt` |
| `assets/sky/stars.bin` | Yale Bright Star Catalogue | Public scientific data |
| The aircraft carrier: `assets-src/blend/nimitz.blend` and `assets/models/carrier.glb` (which every theater's carriers refer to) | ["USS Nimitz class aircraft carrier"](https://skfb.ly/pvWrZ) by Larcenie Grant; cut at the waterline, recoloured to the game's palette and rescaled (`tools/models/nimitz.py`, `tools/models/carrier.py`) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The Mi-8 helicopter: `assets-src/blend/mi8.blend` and the `drones_107` model in `assets/models/drones.glb` | ["Mi-8MTV (USSR)"](https://skfb.ly/pLV7A) by 42manako; recoloured to the game's palette from its texture, rotors separated, reduced for the far detail levels (`tools/models/mi8_source.py`, `tools/models/mi8.py`) | [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/) |
| The F-35C: `assets-src/blend/f35.blend` and the `aircraft_037` model in `assets/models/aircraft_blue.glb` | ["F-35 Lightning II"](https://sketchfab.com/3d-models/f-35-lightning-ii-a0186eeabcbf4a06ba05b68f665287ba) by CloudHubOmniTeam; recoloured to the game's palette from its texture, its landing gear simplified, the cockpit interior and pylons left out (`tools/models/f35_source.py`, `tools/models/aircraft.py`) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The Rafale's airframe, canopy and landing gear: in `assets-src/blend/rafale.blend` and the `aircraft_200` model in `assets/models/aircraft_blue.glb` | ["Low poly Dassault Rafale"](https://sketchfab.com/3d-models/low-poly-dassault-rafale-1a4be5c0ebaa4e99b1ba2d7ea213818b) by SIpriv; its stores left out, its span drawn in to the real one, recoloured to the game's palette from its texture (`tools/models/rafale_source.py`, `tools/models/aircraft.py`) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The Rafale's cockpit and stores: in `assets-src/blend/rafale.blend` (and the cockpit's), the `aircraft_201` to `aircraft_204` stores (MICA IR, MICA EM, AASM Hammer, tank) in `assets/models/aircraft.glb` and `assets/models/cockpit_rafale.glb` | ["Rafale Fighter Jet"](https://sketchfab.com/3d-models/rafale-fighter-jet-f012d19259b44bca82dda214aee7a53f) by ALI1388; decimated, recoloured to the game's palette (`tools/models/rafale_source.py`, `tools/models/stores.py`) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The ambient birds: `assets/models/birds.glb` | "Bird flying animation" by [megam969](https://sketchfab.com/megam969); its flapping and gliding poses baked into separate models, recoloured to the game's palette from its texture (`tools/models/birds.py`) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The F-15E's, F-4E's and AC-130's flight models: `assets/fdm-nc/` | [JSBSim](https://github.com/JSBSim-Team/jsbsim)'s F-15 by Erik Hofman, F-4N by David Culp and C-130 (author unknown); changed by `tools/flight/adapt_jsbsim.py`, what is changed is noted in each file | "Not to be sold", for educational and entertainment purposes, see their headers: kept as files of their own, not compiled into any version of the program. Whoever sells the game has to leave them out |
| The F-4E's engine: `assets/fdm/J79-GE-17A.xml` (also compiled into the browser and Android versions) | JSBSim's J79-GE-11A, stronger | As JSBSim, GNU LGPL 2.1 or later |
| The F-22's flight model: `assets/fdm/f22.xml` and `assets/fdm/F119-PW-1.xml` (also compiled into the browser and Android versions) | JSBSim's F-22 by Brian Mills and its F119 engine; what is changed is noted in the file | The aircraft GNU GPL, see its header; the engine as JSBSim, GNU LGPL 2.1 or later |
| The F-16's flight model: `assets/fdm/f16.xml` and `assets/fdm/F100-PW-229.xml` (also compiled into the browser and Android versions) | [JSBSim](https://github.com/JSBSim-Team/jsbsim)'s F-16 by Erik Hofman and its F100-PW-229 engine; what is changed is noted in the file | The aircraft GNU GPL, see its header; the engine as JSBSim, GNU LGPL 2.1 or later |
| The AH-1Z's flight model: `assets/fdm/ah1z.xml` and `assets/fdm/ah1z_rotor.xml` (also compiled into the browser and Android versions) | JSBSim's AH-1S by Thomas Kreitler, made an AH-1Z by `tools/flight/make_helicopters.py`; what is changed is noted in the files | GNU GPL, see its header (or CC BY-NC-SA, as it says there) |

The WinWing ViperAce ICP's display protocol in `src/viper/ded_device.rs` follows the
[DedSharp](https://github.com/broosa/DedSharp) project by Byron Roosa (MIT licence); the
game's code is its own.

The Piper voices offered by the spoken air traffic control are not part of the game. They are
downloaded on request, and the voice dialog shows each voice's licence and credit.
