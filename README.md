# Stealth Mission 89

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/W7J0271P9Q)

<img width="1200" height="766" alt="Stealth Mission 89 screenshots" src="frontpage.gif" />

A Rust/Bevy 0.19 remake of DOS-era 3D flight simulations with VR support

> **📖 [User Manual](docs/manual.md)**

<p align="center">
  <a href="https://stealth-mission.com">
    <img alt="Play Online" src="https://img.shields.io/badge/Play-Online-brightgreen?style=for-the-badge" />
  </a>
  <a href="https://github.com/dividebysandwich/stealth-mission-89/releases">
    <img alt="Play on your PC" src="https://img.shields.io/badge/Play-on%20your%20PC-orange?style=for-the-badge" />
  </a>
  <br /><br />

  <a href="https://www.youtube.com/@Dividebysandwich">
    <img alt="Subscribe on YouTube" src="https://img.shields.io/badge/YouTube-FF0000?style=for-the-badge&logo=youtube&logoColor=white" />
  </a>

  <a href="https://www.reddit.com/r/StealthMission89/">
    <img alt="Discuss on Reddit" src="https://img.shields.io/badge/Reddit-FF4500?style=for-the-badge&logo=reddit&logoColor=white" />
  </a>

  <a href="https://discord.gg/pzhVUNaxh4">
    <img alt="Join us on Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" />
  </a>
  <br />
  <sub>Fly together, report bugs, share missions and follow development on the <a href="https://discord.gg/pzhVUNaxh4">Stealth Mission 89 Discord</a>.</sub>
</p>

## Features
* **Play in the browser** right on [stealth-mission.com](https://stealth-mission.com) or **locally** [on your PC](https://github.com/dividebysandwich/stealth-mission-89/releases)
* **Dynamic realtime campaign:** a living war with materiel and dynamic missions, strikes, CSAR, CAP, escort, resupply etc.
* **Career mode:** pilot records, tours of duty, ranks and medals
* **Multiplayer:** coop campaigns for up to 64 players with push-to-talk radio, hosted in-game or on a **dedicated server**
* **Live map** of every public server's campaign on the [server list](https://sm-master.playspoon.com)
* **VR:** great on Steam Frame (streaming and standalone), fully clickable cockpit, virtual joysticks,
  working eject handle and kneeboard
* **HOTAS** support - but also supports keyboard-only flight
* **Head and Eye tracking** via FreeTrack
* **Voice Chat** built in
* **Air traffic control:** takeoff clearances, overhead recoveries and GCA talkdowns in bad weather, spoken over the radio with downloadable voices
* **Voice orders:** say your radio calls to your wingman, the AWACS, the tower and your crew, and your cockpit commands, by push-to-talk or hands-free, recognized on your own computer
* **Weather:** layered volumetric clouds and thunderstorms that block seekers and visual ID
* **Volumetric explosions:** fireballs that billow, roll over and cool into smoke, spray on the water, and secondary explosions at factories, depots and oil rigs; or, as an option, flat polygonal ones in the style of early 3D simulators
* **Theaters** including Ukraine 2026, the Gulf of Finland and the Suwałki Gap 2027, with drone defense missions against Geran attack drones
* **Recordings** of every flight, to watch again in the game or in **Tacview** (ACMI), plus real-time telemetry
* **19 flyable aircraft and helicopters**, many supporting a second seat for another player: see [Flyable aircraft](#flyable-aircraft)
* **Anti-Submarine Warfare** with sonar buoys, torpedos, etc. in the spirit of Dangerous Waters
* **Reference** of every unit of both sides with 3D models to turn and zoom
* **Controllable Air Defenses:** Gepard (manual and radar-guided), Patriot (radar)
* **Ukraine theater** with drone defense missions and famous landmarks like the Zaporizhzhia NPP
* **Six-degree-of-freedom flight model:** a Rust port of [JSBSim](https://github.com/JSBSim-Team/jsbsim) with fly-by-wire or direct controls as each aircraft has them, real landing gear, and helicopters that fly on their rotors
* **Classic modes:** DOS era flight model, cockpit, HUD and rendering, switchable on their own

See the [User Manual](docs/manual.md) for details.

## Flyable aircraft

> [!NOTE]  
> Many aircraft and cockpit meshes are programmer art or work-in-progress. Any help with these, as well as any other model, is very welcome. Blender files are in ```assets-src/```

| Aircraft | Special functions | Multi-crew | The other crewman |
|---|---|---|---|
| **F-117A Nighthawk** | Stealth, internal weapon bays, reconnaissance camera | No | |
| **F-22A Raptor** | Stealth, supercruise, internal weapon bays | No | |
| **F-35C Lightning II** | Stealth, internal weapon bays, carrier operations, the panoramic touchscreen display with its portals (also on an MFD5 monitor), helmet-only HUD | No | |
| **Rafale C** | Canard delta, MICA IR/EM and AASM Hammer, terrain following, touchscreen lateral displays and touch menu, head-level situation display, working side stick and throttle | No | |
| **Eurofighter Typhoon** | Canard delta, Meteor and ASRAAM, supercruise, dot-matrix keys carrying the MHDDs' legends, working centre stick and throttle | No | |
| **F-16C Fighting Falcon** | Multirole, helmet sight (HMCS), HARM for SEAD, JSOW and MALD | No | |
| **F/A-18E Super Hornet** | Carrier operations (catapult and arrested landing), SLAM-ER and JSOW stand-off weapons | No | |
| **EA-18G Growler** | Electronic warfare: ALQ-99 jamming pods, HARM and MALD; carrier operations | Yes | Electronic warfare officer: works the jammers from the back seat |
| **F-14B Tomcat** | Swing wings, AWG-9 radar with six Phoenixes at six targets, LANTIRN pod; carrier operations | Yes | RIO: works the radar, the Phoenixes and the LANTIRN pod |
| **A-6C Intruder** | All-weather attack without MFDs: search radar, attack computer, TRIM sensor turret; carrier operations | Yes | Bombardier/navigator: finds and designates the target, the pilot (or the AI) flies the bomb run |
| **F-111F Aardvark** | Swing wings, terrain following radar, Pave Tack pod, attack radar with SAR on the large display | Yes | Weapon systems officer (right seat): pod, ground radar, targeting and weapons |
| **F-4E Phantom II** | Vietnam-era fighter-bomber: M61 cannon, Sparrows in belly wells, LCOSS gunsight and radar scopes instead of HUD and MFDs | Yes | Weapon systems officer (back seat): radar, Pave Spike pod, targeting and weapons |
| **F-15E Strike Eagle** | Dual-role strike fighter: conformal tanks with rows of bombs, LANTIRN pods, terrain following radar, green MPDs and colour MPCDs, the UFC | Yes | Weapon systems officer (back seat): four displays, targeting pod, radars and weapons |
| **Tornado IDS** | Terrain following radar, swing wings, JP233 runway denial dispenser, JSOW | Yes | Weapon systems officer: ground radar, targeting and weapons from the back seat |
| **A-10C Thunderbolt II** | Close air support: 30 mm tank-killing cannon, eleven stations, sensor fuzed weapons | No | |
| **AV-8B Harrier II** | V/STOL: vectored thrust, hovers, lands anywhere and on the carriers | No | |
| **AC-130 Spectre** | Gunship: side-firing 40 mm and 105 mm guns laid with the targeting pod from an orbit | Yes | Gunner: aims and fires the guns at the console while the pilot holds the orbit |
| **C-5 Galaxy** | Strategic airlift: pallet airdrops, paratroopers, munitions flights between airbases | No | |
| **AH-64D Apache** | Attack helicopter: 30 mm chin gun, Hellfires, TADS sight, helmet display | Yes | Gunner (front seat): lays the chin gun and the Hellfires with the TADS |
| **AH-1Z Viper** | Attack helicopter: turret gun and Hellfires that follow the helmet display | No | |
| **RAH-66 Comanche** | Stealth, internal weapon bays, turret gun, helmet display | Yes | Gunner (rear seat): targeting pod, gun and missiles |
| **OH-58D Kiowa Warrior** | Armed scout: mast-mounted sight, helmet display, Hellfires, Stingers or gun pods | Yes | Gunner (left seat): mast-mounted sight and missiles |
| **MH-60R Seahawk** | Anti-submarine warfare from the carriers: sonobuoys, dipping sonar, MAD and torpedoes | Yes | Sensor operator: sonar console, sonobuoys and torpedoes |
| **UH-60A Black Hawk** | Transport: troop insertions, CSAR pick-ups, sling loads | No | |
| **CH-47F Chinook** | Tandem-rotor heavy lift: sling-load logistics, paratroopers | No | |

In a multi-crew aircraft a second player joins from the campaign screen's FLIGHTS tab. Flying
alone, you can change seats in flight and the AI takes the seat you left.

## Dynamic campaign

The war runs in real time, whether you fly or not. Pick sorties from the Ops screen's mission
board, alone or with up to 64 players in coop.
- **Goal:** the war is won when the enemy holds no airfield, and lost when the friendly side
  holds neither an airfield nor a carrier.
- **Resources:** each side's AI repairs, flies sorties and buys aircraft with the materiel its
  places and cities bring in every hour. Interdiction strikes on enemy cities cut income.
- **Enemy attacks:** helicopter attacks on weak spots along the front, escorted raids on
  airfields, AWACS patrols and, in Ukraine, the Gulf of Finland and the Suwałki Gap, Geran drone
  waves. The board posts intercept and
  defend missions for them. A bombed airfield launches no AI aircraft until it is repaired.
- **Frags:** frag your own missions from the Ops screen's MISSIONS pane: SEAD on the SAM sites you
  select, strikes, interdiction, CAS, recon, anti-ship and CAP. They go on the board beside its
  offers, and the AI flies them when no player does.
- **CSAR:** eject over enemy territory and the board posts a rescue mission.
  Hold the air near the pilot for 2 minutes to get them out, or they may be captured. In the
  UH-60, land within 200 m of the pilot, wait for them to board and land them at a friendly base.
- **Insertions:** order one for the AI helicopter crews, or lead it yourself in the UH-60 Black
  Hawk with AI wingmen: land within 1.5 km of the target and stay down while the troops get out.
- **Points and ranks:** objectives, kills and bringing the aircraft home earn points, ranks and
  medals. Packages (two kinds of objective at one place within 15 minutes) earn a bonus.
- **Weather** changes once or twice a day, from fair skies to thunderstorms.
- **Rules:** configurable by the host, including enemy strength, weather and realism.

## Ukraine theater

Eastern Ukraine, Crimea and southern Russia (about 31-42.6 E, 44-52 N), with the front line of 2026
from the Sumy and Kharkiv border areas through Kupiansk, Lyman, Kostiantynivka, Pokrovsk and
Huliaipole to the Dnipro and down the river to Kherson. You fly from Ukrainian bases (Myrhorod,
Poltava, Dnipro, ...) against the occupied areas, Crimea and various Russian bases; the
missions follow Central Europe's rules (`--theater ukraine`).

## Baltic theaters

**Gulf of Finland** (about 22-34.3 E, 56.6-62.8 N, `--theater gulf_of_finland`): southern Finland,
Estonia and the north of Latvia against St Petersburg, Novgorod and Pskov, a war just breaking out on
the Finnish and Estonian borders. **Suwałki Gap** (about 19.2-27.8 E, 51.9-56.9 N, `--theater suwalki`):
Kaliningrad, north-east Poland, Lithuania and western Belarus, with Russian pincers from Kaliningrad and
Belarus closing on the corridor round Suwałki.

## Running
```sh
cargo run --release
```
Pick a theater, situation, mission type, weather, opponents and aircraft in the menu. The briefing
shows the generated mission.

In the browser (WebGPU; coop joins public servers through the master server): `trunk serve --release`, see [docs/web.md](docs/web.md).

### Android
Phones and tablets (arm64, Android 9 or later, Vulkan), flown with on-screen touch controls
(`src/touch.rs`, see the manual's *Controls*; `--touch` shows them on the desktop, the left mouse
button as a finger). The arm64 APK is built by the **Build** workflow with the other targets: the
`stealth-mission-89-*-android` artifact, and an asset of each release. Install the artifact's APK with `adb install -r stealth-mission-89-*-android.apk`;
it is signed with the debug key in `packaging/android`, so each build installs over the last and keeps
the saves. Logs: `adb logcat -s RustStdoutStderr:*`. The coop radio's microphone needs
`adb shell pm grant io.github.dividebysandwich.stealthmission89 android.permission.RECORD_AUDIO`.
Gamepads work through a patched winit (`vendor/winit`, its `platform::android::gamepad`, read by
`src/android_gamepad.rs`): winit 0.30 drops their axes on Android, and gilrs has no Android backend.
The same patch shows the soft keyboard for egui's text fields through InputMethodManager
(`src/android_keyboard.rs`), since the NDK's `ANativeActivity_showSoftInput` does nothing on recent
Android. Its keys arrive as key events, so characters that are not on the key map (accented letters
committed by the keyboard as text) are not typed.

Locally, with the Android SDK (build-tools, a platform) and an NDK:
```sh
export ANDROID_HOME=~/Android/Sdk ANDROID_NDK_HOME=~/Android/Sdk/ndk/<version>
cargo ndk -t arm64-v8a -P 28 build --release -p stealth-android
tools/android-apk.sh sm89.apk arm64-v8a=target/aarch64-linux-android/release/libstealth_mission_89.so
```
(`-t x86_64` and `x86_64=target/x86_64-linux-android/...` for the emulator; strip the library with the
NDK's `llvm-strip` first for a smaller APK.)

### Command-line options:

| Option | Effect |
|---|---|
| `--mission <seed> [--theater-index N]` | fly a generated mission directly |
| `--theater central_europe` / `--fly` | fly from the menu's defaults, skipping it |
| `--load <save>` | fly on a single mission saved in flight (Esc, SAVE MISSION); the save's file name without `.json`, in the `saves` folder of the player's files ([docs/files.md](docs/files.md)) |
| `--weather random\|clear\|scattered\|broken\|overcast\|storm` | the mission's weather (default: rolled from the seed, odds by theater), or one kind of sky whatever the place and time, e.g. `mackerel`, `waves` or `squall-line` (`--help` lists them) |
| `--cloud-cover <percent>` | coverage of the weather's main cloud layer (default: rolled) |
| `--modern` | modern rendering touches (smooth gradients and haze, subtle shading, MSAA) |
| `--aircraft f117\|f117retro\|f16\|uh60\|ah1z\|rah66` | the aircraft to fly: the F-117A (default; the real aircraft's 2 bays, no air-to-air missiles, no carrier operations, its small radar return), the Retro F-117 (the classic game's F-117A: the DOS era panel arrangement with 77x60 displays, 4 bays, a cannon and air-to-air missiles, a larger radar return), the F-16C, which has its own cockpit (with an RWR scope instead of the radar bar graph) and flight model, the UH-60A Black Hawk helicopter (cyclic and collective; the throttle controls move the collective; its missions are insertions: land near the targets), the AH-1Z Viper attack helicopter (a turret gun and Hellfires that follow the targeting pod, AIM-9s; it flies the normal missions), or the RAH-66 Comanche stealth helicopter (Hellfires or Stingers in bays whose doors open as it fires, retractable wheels, nearly invisible to radar when slow or hovering) |
| `--classic-avionics` | DOS era MFD pages instead of the F-16 style formats (HSD, HARM, targeting pod, map, stores on either MFD, with a slewable cursor) |
| `--classic-hud` | DOS era low-resolution HUD instead of the green F-16 style one |
| `--shadows` / `--local-lights` | sun shadows; local lights (cockpit lamps, explosions, flares, missile motors, runway lights) |
| `--classic-flight` | DOS era flight model instead of the modern one (six degrees of freedom, a port of JSBSim; fly-by-wire types: the stick commands pitch and roll rate, released the nose stays where it was left and the settled flight path is held; older types: the stick moves the surfaces, with dampers; helicopters, the AV-8B, the C-5M and the AC-130 always fly the modern one); `--script` runs default to it, `--modern-flight` overrides |
| `--classic-guidance` | DOS era missile guidance instead of the default realistic guidance (proportional navigation, motors that burn out: the missiles glide on, smoke only while burning; lofted SAM and AIM-120 shots, a Hellfire flying straight for 1 s so it can be lobbed) |
| `--classic-terrain` | The classic flat ground of the original game instead of the default rolling hills and highlands (also the Terrain switch under Realism) |
| `--realistic-damage` | realistic weapon damage: missile hits can destroy the aircraft, start fires that burn out or blow it up, and bend control surfaces (out of trim, oscillating) |
| `--no-crashes` | crash protection: automatic pull-up near the ground with the gear up, ground contact and collisions are not fatal |
| `--keep-time-accel` | the time acceleration is no longer cut by a detection, a weapon release or being shot down: only the TIME button and Shift-Z / Shift-X change it; also the *Keep time acceleration* option |
| `--no-update-check` | the main menu does not ask stealth-mission.com whether there is a newer version (also the *Check for new versions* option, on by default) |
| `--no-recording` | do not record the flights (also the *Record every flight* option, on by default) |
| `--tacview-real-time [--tacview-address <ip[:port]>] [--tacview-password <text>]` | Tacview real-time telemetry: the flight is shown in Tacview (*Record > Real-Time Telemetry*) while it is flown; hosted on 127.0.0.1:42674 by default, `0.0.0.0` lets another computer join |
| `--export-tacview-terrain <folder>` | write the theaters' terrain for Tacview and exit; copy it into `%APPDATA%\Tacview` (on Windows with Tacview installed the game does this by itself, a theater at a time) |
| `--head-tracking` | head/eye tracking: infrared, eye, webcam or phone trackers move the cockpit view through a tracking program such as OpenTrack (FreeTrack output on Windows, or UDP to 127.0.0.1 port 4242); Home recentres |
| `--tracking-tilt` | keep the 2D forward cockpit view tilted down to the panel while a head tracker sends (by default it looks level with the horizon, the option "Level view while tracking") |
| `--vr` | OpenXR headset (without a runtime it runs on the desktop); the menu and the debrief are a panel in the headset, operated with a controller |
| `--gl-vr` | VR drawn by the game's own OpenGL renderer (Linux builds), with eye-tracked foveated rendering on the Steam Frame |
| `--desktop` | On the Steam Frame, the AppImage starts in VR (`--gl-vr`) unless this or `--vr` is given |
| `--viewer [--file aircraft --model 24]` | browse the 3D models |
| `--freecam [--at Gutersloh\|primary] [--pos x,z]` | free debug camera |

## Controls (classic keyboard layout)

| Action | Key |
|---|---|
| Stick | Arrows / keypad (tap twice for full deflection, Ins: sensitivity) |
| Throttle up / down | `=` / `-` |
| Full / idle throttle | Shift `=` / Shift `-` |
| Select weapon / fire / cannon | Space / Enter / Backspace |
| Flare / chaff / IR jammer / ECM / decoy | 1 / 2 / 3 / 4 / 5 |
| Gear / autopilot / bay doors / flaps / brakes | 6 / 7 / 8 / 9 / 0 |
| Eject | Shift F10 |
| Cockpit / look ahead, rear, left, right | F1 / Shift `/` `.` `,` M |
| External views | Shift F1 .. Shift F6 |
| HUD mode / declutter | F2 / V |
| Night vision goggles | F4 |
| Maps / ordnance / FLIR (tracking camera in black and white thermal: aircraft, vehicles and buildings bright) | F3 / F5 / F6 |
| Waypoints | F7 / F8 / PgUp / PgDn |
| Mission orders | F10 |
| Tracking camera ahead, rear, right, left | `/` / `.` / `,` / M |
| Designate / next target | N / B |
| Nearest enemy target ahead (AIR or GND mode by the selected weapon) | T |
| Clear target (no automatic acquisition until the next target or camera key) | Shift B |
| Zoom / unzoom / wide angle | Z / X / C |
| Map zoom in / out, north up / heading up (modern panel) | Alt Z / Alt X / Alt F3 |
| Time acceleration / normal | Shift Z / Shift X |
| Pause / detail / sound level | Alt P / Alt D / Alt V |
| Training / resupply / quit | Alt T / Alt R / Alt Q |

The full key list is in [docs/keys.md](docs/keys.md). A gamepad works as stick and throttle as
well (right stick: rudder). The menu's Classic / Modern switches (shaders, shadows, lighting, flight model) and
its Aircraft options match the options above. Shaders, shadows, lighting and HUD can
also be switched in flight (Esc).

### Editing the cockpits
The cockpits are Blender models: `assets-src/blend/cockpit_modern.blend` (built by
`tools/models/build_cockpit_f117.py` from a contributed model) and
`cockpit_classic.blend` are the sources, `tools/models/export.sh cockpit_modern cockpit_classic`
writes `assets/models/cockpit_*.glb`, which the game loads. The game finds its parts by
material name (live displays, HUD glass, instrument atlas faces, palette-coloured solids) and by
object custom properties (buttons, levers, lamps); the conventions are listed in
`src/cockpit3d/model.rs`. A new cockpit starts as a copy of one of the files.

## Server list
Coop servers report to a master server (`crates/stealth-master`, at sm-master.playspoon.com),
which lists running games both on the webpage and in-game. See 
[README](crates/stealth-master/README.md) for the API and deployment.

## Testing
```sh
cargo test --workspace
cargo run -q -- --mission 1234 --script "0:ThrottleMax,7:pitch=0.35,13:pitch=0,14:Gear" \
    --log-flight --shot-frames 600 --screenshot screenshots/test.png
```
`--window-hidden` runs the game without showing a window or making a sound, so tests (an LLM's,
say) can run in the background while you work: nothing covers the desktop or takes the keyboard,
and your clicks don't end up in the test. It draws at 1920x1080 unless `--window-size` is given,
never in fullscreen. The mouse and the keyboard don't reach it and a capture of the screen doesn't
show it: such a test uses `--script` (or messages posted to the window) and `--screenshot`, which
saves the MFD panels' screens too (`test_mfd1.png`). Wayland can't hide a window: there test runs
can use a private headless compositor (such as sway). Joysticks and gamepads still reach
a hidden game: leave them alone, or unplug them, while a test flies.

`--script` replays timed actions, `--log-flight` / `--log-sim`
print the state, `--time-scale` speeds runs up, and `--diag --novsync` shows the frame rate.
Script steps `yaw=`, `throttle=` and `press=Gear` drive the rudder, an absolute throttle and the
3D cockpit's controls; `--head-look yaw,pitch` turns the 3D cockpit view (degrees). The step
`SaveMission` saves the flight (its name is logged), which `--load` flies on; `LoadMission`
opens the list of saves over the in-flight menu (`Menu` first opens it).

### Testing on Steam Frame
`tools/frame.sh` cross-compiles the aarch64 build on an x86-64 Linux PC, copies it to the Frame
over ssh (host `frame` in `~/.ssh/config`) and starts a VR flight there; Ctrl-C stops it and
copies the log back. See the script for its options and setup. Environment variables for
measuring: `SM89_PROFILE=1` logs frame, GPU pass and per-system CPU times every 10 seconds,
`SM89_MSAA=off|2|4|8` overrides anti-aliasing, `SM89_XR_PIPELINED=0` turns off pipelined
rendering in VR, `SM89_NO_INDIRECT=0|1` overrides direct draws (on in VR) and `SM89_FLAT_SHADER=<bits>`
flattens parts of the palette shader (1 all, 2 background, 4 objects, 8 clouds and smoke).
On the Frame, SteamVR's per-app GPU time (printed at the end of each run) is the reliable GPU
measurement.


## Licence

The code is licensed under the [GNU GPL v3](LICENSE) (GPL-3.0-only). The assets (models,
sounds, music, theaters, missions and other game data in `assets/` and `assets-src/`) are
licensed under [CC BY-NC-SA 4.0](assets/LICENSE-CC-BY-NC-SA-4.0.txt). The shaders count as code,
and a few third-party files keep their own licences. [assets/LICENSE.md](assets/LICENSE.md) has
the details.

Contributions are accepted under the same licences: code under GPL-3.0-only, assets under
CC BY-NC-SA 4.0.


## Acknowledgements

Several of the game's models are based on the work of other artists:

* The aircraft carrier: ["USS Nimitz class aircraft carrier"](https://skfb.ly/pvWrZ) by
  Larcenie Grant, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
* The Mi-8 helicopter: ["Mi-8MTV (USSR)"](https://skfb.ly/pLV7A) by 42manako, licensed under
  [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/).
* The F-35C: ["F-35 Lightning II"](https://sketchfab.com/3d-models/f-35-lightning-ii-a0186eeabcbf4a06ba05b68f665287ba) by
  CloudHubOmniTeam, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
* The Rafale's airframe, canopy and landing gear: ["Low poly Dassault Rafale"](https://sketchfab.com/3d-models/low-poly-dassault-rafale-1a4be5c0ebaa4e99b1ba2d7ea213818b) by SIpriv, licensed under
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
* The Rafale's cockpit and stores (MICA, AASM Hammer, tanks):
  ["Rafale Fighter Jet"](https://sketchfab.com/3d-models/rafale-fighter-jet-f012d19259b44bca82dda214aee7a53f) by ALI1388, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
* The ambient birds: "Bird flying animation" by [megam969](https://sketchfab.com/megam969), licensed under
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

All six were recoloured to the game's palette and adapted to its models. The fonts, the
pronouncing dictionary and the star catalogue the game uses are listed in
[assets/LICENSE.md](assets/LICENSE.md).

The modern flight model (`crates/stealth-fdm`) is a Rust port of parts of
[JSBSim](https://github.com/JSBSim-Team/jsbsim) by Jon S. Berndt and the JSBSim team (GNU LGPL 2.1 or
later). The F-16's, F-22's and AH-1Z's flight model files are based on JSBSim's by Erik Hofman, Brian
Mills and Thomas Kreitler; the F-15E's, F-4E's and AC-130's, based on its F-15, F-4N and C-130 by Erik
Hofman, David Culp and an unknown author, are **not to be sold** (`assets/fdm-nc`): whoever sells the
game has to leave them out.


## Contributing, LLM Usage

Both local and hosted LLMs (usually advertised as "Generative AI") were used in 
the development of this software. Contributions written using LLMs are ok 
provided the following rules are observed:

* **Read and review** generated code. You should be able to answer questions 
about your contribution.
* **Document and comment** non-trivial parts of the code.
* **Test** your contribution 
* Don't use LLMs for trivial things like changing a constant. This is slow, 
  wasteful and runs the risk of unnecessary modifications elsewhere.
* Use modern, sufficiently sized models with sufficient context size. Running 
  small or outdated models or limiting them to small contexts results in low 
  quality code and damage to existing functionality.
* Usage of locally-hosted LLMs is encouraged, but not required.
* Please keep commits as vendor-neutral as possible, i.e. put skills into the 
  ``docs`` directory and reference them.
