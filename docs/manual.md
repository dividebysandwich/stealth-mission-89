<div align="center">

# STEALTH MISSION 89

### FLIGHT MANUAL

*Many aircraft. Twelve theaters. One war that never stops.*

<img src="images/units/fly_f117.png" width="480" alt="F-117A Nighthawk">

</div>

---

## Fly your way

If you flew a certain stealth fighters simulator at night on a 386 DOS PC in the early nineties, you'll feel 
right at home: the Nighthawk has not changed, the radar bar graph, the theaters from Libya to Korea, the 
satisfaction of a bomb through a hangar roof and nobody ever knowing you were there. Every *Classic* switch in 
the options brings back the DOS era version of individual game aspects: the cockpit, the HUD, the avionics, the 
flight model, the missiles, even the VGA palette, scanlines and pixelize effects.

But while you can visit the past in SM89, you are not stuck there. The *Modern* options give you F-16 style 
avionics with a targeting pod, a flight model with six degrees of freedom, missiles that use proportial navigation, a sky 
with the accurate stars and moon of the mission's date. Many more aircraft stand beside the F-117A, a modern 
war in Ukraine joins the old theaters, and the dynamic campaign turns the missions into a war that runs on in 
real time, with armour, helicopters, drones and multiplayer up to 64 players. On top of it all, you can fly 
on your Linux, Mac or Windows machine, on an Android phone or tablet, or in a browser, or in VR - both with your PC and also directly on 
your Steam Frame in standalone mode.

But unlike the old DOS games, you are not constrained to single missions and a randomized career mode. Stealth 
Mission 89 features a realtime campaign that you can play together with friends and strangers. Fly a variety of 
aircraft including helicopters, not just the F-117. Construct your own air defense sites, build drone command 
centers and remotely pilot recon, attack and interceptor drones, quadrotors and jets.

## CONTENTS

| | |
|---|---|
| [Introduction: The Night Belongs to Us](#introduction-the-night-belongs-to-us) | Radar wars, stealth, and the modern sky |
| [1. Getting Started](#1-getting-started) | The menu, the mission screen, options, controls |
| [2. Tutorial](#2-tutorial) | Your first and second missions |
| [3. The Flight Line](#3-the-flight-line) | The aircraft: their history, and what they do in the game |
| [4. In the Cockpit](#4-in-the-cockpit) | HUD, panels, warning lights, MFD pages, the in-flight menu, the kneeboard |
| [5. Sensors and Targeting](#5-sensors-and-targeting) | Locking targets, the targeting pod, the helmet sights, the radar |
| [6. Arms and Equipment](#6-arms-and-equipment) | Every weapon, its range and how to deliver it |
| [7. Techniques and Tactics](#7-techniques-and-tactics) | Radar and stealth, defeating missiles, flying low, landing, ejecting |
| [8. Single Missions and the Career](#8-single-missions-and-the-career) | Mission kinds, the planner, the debrief, the career, custom missions and the mission editor |
| [9. The Dynamic Campaign](#9-the-dynamic-campaign) | The front, the mission board, the ground war, the enemy's moves, air defence, logistics and the strategic facilities |
| [10. Drone Warfare](#10-drone-warfare) | Geran waves, drone defense, the drone command center and its drones |
| [11. Multiplayer](#11-multiplayer) | Joining, hosting, dedicated servers |
| [12. Areas of Conflict](#12-areas-of-conflict) | The twelve theaters |
| [13. Know Your Enemy](#13-know-your-enemy) | Aircraft, air defences, ships and armour |
| [14. Anti-Submarine Warfare](#14-anti-submarine-warfare) | The MH-60R's hunt: MAD, sonobuoys, the dipping sonar, the operator's console, torpedoes |
| [15. Electronic War, Stand-off Weapons and the Fleet](#15-electronic-war-stand-off-weapons-and-the-fleet) | JSOW, MALD, the EA-18G Growler, enemy jammers, the fleet's defence, paratroopers |
| [16. Aircraft Operations](#16-aircraft-operations) | Aircraft with their own ways of working: the A-6C Intruder, the F-14B Tomcat, the F-35C's panoramic display and portals, the Rafale's touchscreens and head-level display, the Typhoon's dot-matrix keys, the F-16C's cold start |
| [Appendices](#appendices) | Keys, your files, glossary |


---

# INTRODUCTION: THE NIGHT BELONGS TO US

> **RIO HATO, PANAMA. 20 December 1989, shortly before 1am in the morning.**
> Two black aircraft cross the Pacific coast of Panama in the dark. Nobody on the ground hears
> them coming. Their bomb bays swing open for a few seconds, two 2,000 lb bombs fall into the open
> ground beside the barracks of the Panamanian Defence Force, and the bays close again. Minutes
> later, the 75th Ranger Regiment's paratroopers are dropping onto the airfield. The two aircraft
> are already on their way home to Nevada, a round trip of some eighteen hours with tankers along
> the route.
>
> A year before, the Pentagon had released one grainy photograph of the machine that rumour had
> called the "F-19". Now the **Lockheed F-117A Nighthawk** had flown its first combat mission. The
> goal was not to destroy the enemy compound but to create a shock-and-awe effect, which the F-117
> achieved. Thirteen months later, over Baghdad, the time for warning shots was over.

**STEALTH MISSION 89** puts you in the cockpit of the aircraft that changed air warfare that night,
and of seven others that each answered the same question in their own way: *how do you go where
the enemy's radars and missiles are waiting for you, do your job, and come home?*

## Radar wars

For as long as there have been aircraft, there have been people trying to shoot them down, and for
most of that time the hard part was finding them. In 1935 a team under Robert Watson-Watt showed
the British Air Ministry that a radio beam bounced back from a bomber flying through it. Five
years later a chain of radar stations along the English coast let a few RAF squadrons meet the
Luftwaffe's raids where they came in instead of patrolling blindly, and the bomber had lost its
greatest advantage for good.

Radar improved faster than anyone could hide from it. Pulse radars measured the range to a target
by timing the echo; Doppler radars learned to separate a moving aircraft from the hills behind it
by the shift in the echo's frequency, the same effect that makes a passing train's whistle drop in
pitch. Radars small enough to fit in a fighter's nose let night fighters shoot down bombers their
pilots never saw. And after the war, radar learned to steer missiles. The surface-to-air missile
(SAM) announced itself on 1 May 1960, when an SA-2 brought down Francis Gary Powers' U-2 at
70,000 ft over Sverdlovsk. Over North Vietnam, a few years later, the SAM and the radar-directed
gun made every strike a battle.

The answers came in three kinds:

- **Fly where the radar can't see.** A radar beam travels in straight lines; the earth curves and
  hills block it. The F-111, the Tornado and every low-level strike aircraft since were built to
  fly at a few hundred feet, in the radar shadow of the terrain. Airborne radars that look down
  from above (AWACS) took much of that shadow away.
- **Blind it.** Jammers drown the radar's echo in noise, chaff fills the sky with false echoes,
  flares lure heat-seekers away, and anti-radiation missiles such as the HARM ride the radar's
  own beam back to it. Every measure brought a counter-measure, and the electronic war became as
  important as the bombs.
- **Don't reflect.** How far away a radar sees an aircraft depends on its *radar cross section*
  (RCS), how much of the radar's energy it sends back. Flat panels angled away from the
  transmitter, edges aligned into a few directions, radar-absorbent material on the skin, engine
  inlets screened and the weapons carried inside: the result is an aircraft that a radar sees at a
  fraction of the range it sees a conventional jet.

The third answer is what experts named "low observability", while the world came to know it as **stealth**.
In 1975 a Lockheed engineer, Denys Overholser, came across a paper by the Soviet physicist Pyotr 
Ufimtsev on how electromagnetic waves scatter from edges. With it, and with the computers of the 
day, Lockheed's Skunk Works could for the first time *calculate* the radar cross section of a 
shape made of flat facets. The shape they calculated looked like nothing that should fly. 
Nicknamed the "Hopeless Diamond", it flew as the Have Blue demonstrator in December 1977, and 
four years later as the F-117A.

## The modern sky

Stealth didn't end the contest; it moved it. The SA-3 battery that brought down an F-117A over
Serbia in March 1999 did it with an old radar, patience and good intelligence on the stealth
fighters' routes. Today's long-range SAM systems such as the S-400 (SA-21) link dozens of radars
across hundreds of kilometres, and low-frequency search radars see stealthy shapes from further
away than the fire-control radars they cue.

And since 2022 the war in Ukraine has added something the planners of 1989 hadn't foreseen: 
thousands of cheap drones. Slow, propeller-driven one-way attack drones fly hundreds of
kilometres to their targets; small reconnaissance drones spot artillery and armour for the guns;
first-person-view drones hunt single tanks; and fast interceptor drones are launched to meet the
attack drones in the air. An air force no longer fights only other aircraft and SAMs, but swarms
of machines that cost less than one of its missiles.

Stealth Mission lets you play both Cold War theaters where the F-117A's stealth is the
whole story, as well as in a 2026 Ukraine where you fly a fighter against drone waves one night 
and command your own drones from a bunker the next. The dynamic campaign joins them into a war 
that runs on in real time, with armour columns grinding towards each other on the ground, 
helicopters carrying troops to take places, and the enemy answering every move you make.


---

# 1. GETTING STARTED

## 1.1 The main menu

The main menu chooses what to play. Each choice opens its own screen; **BACK** (or Esc) returns.

The menus also work without a mouse. The arrow keys (or a gamepad's d-pad) light up the first
button and then go from one control to the next (Tab and Shift Tab too); Enter or Space (the
gamepad's A) presses the lit one, and Esc (B) goes back. Left and right move a lit slider or list.
On the debrief, Enter or A continues when no button is lit.

| Button | What it is |
|---|---|
| **SINGLE MISSION** | One generated mission in the theater, situation and aircraft you choose (chapter 8). The quickest way into the air. |
| **CUSTOM MISSION** | Missions you build yourself in the mission editor: the theater, date and time, which side holds each airfield, the units of both sides and their routes, your aircraft and the targets (chapter 8.5). |
| **CAREER** | A pilot's record over tours of duty of twelve sorties, with promotions, medals and a pilot who can be killed or captured (chapter 8.4). |
| **DYNAMIC CAMPAIGN** | A whole theater at war, running on in real time: missions from a board, armour columns and helicopter insertions taking ground, an enemy that strikes back (chapter 9). |
| **MULTIPLAYER** | The dynamic campaign together with up to 64 pilots: join a server or host one (chapter 11). |
| **TOOLS** | **LIVERY EDITOR**: paint your own aircraft with camouflage, numbers and insignia (chapter 1.2a). **RECORDINGS**: watch your flights again (chapter 8.3; not in the browser version). **REFERENCE**: every unit of both sides in a list, with buttons to show only one type (aircraft, helicopters, ground vehicles, air defense, drones, missiles, ships) or one side, and the chosen unit's 3D model: drag it with the mouse to turn it, scroll to zoom (in VR the controller's trigger and thumbstick). |
| **OPTIONS** | Your own settings for every game: game, graphics, sound, controls (1.3). |
| **QUIT** | Back to the desktop, after asking. (In the browser version: DOWNLOAD and DISCORD instead.) |

The game also runs in a **VR headset** through any OpenXR runtime: *FLY IN VR* on the mission screen, *IN
VR* on a saved campaign, or start the game with `--vr` to have the menus in VR headsets too. The menus
then float on a panel in front of you: point a controller at it, pull the trigger to click, push the
thumbstick to scroll; the left menu button brings the panel back in front of you.

On the desktop the scene behind the menu is the apron at night, seen as a pilot on foot would see it:
hold the right mouse button on the scene and move the mouse to look around, walk with **WASD** (**ZQSD**
on an AZERTY keyboard), hold **Shift** to run, and press **Space** to jump as a man of 1.80 m does.
The view starts at eye height, standing on the apron. The main menu steps aside while you walk and comes
back half a second after you stop. A gamepad or a joystick (the flight mapping's axes and buttons, also
in a headset) does the same: the stick (the gamepad's left one) walks, the rudder or the slew's X (the
gamepad's right stick) turns, the slew's Y looks up and down, the fire button (the gamepad's A) jumps,
and the gun trigger (the gamepad's shoulder triggers) runs. In a headset you walk the way your head faces
and the rudder turns you smoothly round it.

## 1.2 The single mission screen

![Single mission](images/menu.png)

Each change on this screen generates a new mission, and the summary on the right describes it. Rest the
mouse on an option for a short description.

| Group | Options |
|---|---|
| **Mission** | *Era*: the theater's own, or the **Vietnam era** (1960-1975), the **Cold War** (1976-1999) or **today** (2000-2030): only the theaters fought in that era are listed, the enemy flies and fields that era's aircraft and air defences, and you choose from the aircraft and stores of the time unless you tick *Any aircraft* (chapter 12.13). *Theater*: the twelve areas of conflict (chapter 12). *Situation*: Cold War (covert operation, few enemy aircraft), Limited War (air defences on alert) or Conventional War (all enemy forces active); the briefing states the rules of engagement. Below Conventional War civilian traffic drives on the roads and in the towns, fewer cars in a Limited War, at night with their lights on. *Opponents*: Green, Regular, Veteran or Elite crews; higher levels bring more ships and patrols and more sensitive radars. *Mission*: Strike, Air to air, Combat air patrol, Intercept, Close air support, Strike training, Air training, Drone defense (Ukraine, Gulf of Finland and Suwałki Gap only, chapter 10.2), or Free flight (no enemy forces, only friendly aircraft: a route over a few places to fly as you like; *Opponents* does not apply). *Mission length*: Short, Medium or Long: how far the targets are from your bases and from each other, and so how long the route's legs and the whole flight are (about half, the usual, or one and a half times the usual distance; a free flight's legs are half or twice as long). A helicopter's targets move nearer or farther the same way, as far as the theater's front allows. |
| **Conditions** | *Weather*: Random (from the theater's climate), Clear, Scattered, Broken, Overcast or Storm; with *Random cover* off a slider sets the main cloud layer's cover. Each is one of several kinds of sky that fit the theater, the month, the hour and the wind (chapter 12.14). Clouds block optical seekers and eyes on both sides; radar sees through them. The thin ice clouds high up block neither. *Start time*: night is 18:00-06:00; *Random* rolls a morning or evening take-off. *Moon*: the real moon of the mission's date, or a fixed phase from new (enemy pilots see you at 2 km) to full (4 km). |
| **Vehicle** | The aircraft of chapter 3. The **F-117A** flies as the real aircraft (two bays, no gun, no AIM-9 or AIM-120, no carrier operations); the **Retro F-117** is the classic game's, in the classic cockpit with four bays, the gun and air-to-air missiles. |
| **Simulation** | *Damage*: *Game* hits damage systems but never bring you down; *Real* hits can destroy the aircraft, start fires and damage the flight controls. *Guidance*: *Classic* DOS era missiles, or *Real* missiles that fly proportional navigation, glide after burn-out and loft against distant targets. *Air defence*: *Real* adds anti-aircraft guns and MANPADS teams (chapter 13.3). *Crash protection*: an automatic pull-up near the ground; collisions are not fatal. These switches belong to each game, not to OPTIONS. |

| Button | Function |
|---|---|
| NEW MISSION | New objectives with the same options. |
| LOAD | Missions saved in flight (*Save mission* in the in-flight menu), newest first; LOAD flies one on, paused. The pencil left of LOAD renames a save (an empty name gives back the mission's title). DELETE removes one save and DELETE ALL every save, each after a confirmation. |
| PLAN ROUTE | The mission planner (chapter 8.2). |
| LOADOUT | The stores on each station or bay, seen from above: click one and pick its load (*Same on both sides* mirrors it). Greyed out weapons are out of stock. BRIEFED restores the briefed stores (where your aircraft cannot carry a briefed weapon, the nearest it can for the same target, guided ones first), CLEAR empties everything. Stores of your own that you fly come again on your next missions of the same kind with the same aircraft, as long as every one still fits and is in stock (not on a photo or special equipment mission, which keeps its briefed stores); flying the briefed stores forgets them. |
| LIVERY | The aircraft's paint, with EDIT for the livery editor (chapter 1.2a). |
| START LINED UP | At an airfield: on, you start on the runway; off, on the apron, and taxi out. |
| COLD START | With START LINED UP off, in the F-16C, the A-10C, the AV-8B, the F/A-18E, the EA-18G, the F-15E, the F-4E, the F-14B or the AH-64D: everything is off and you start the engines and the avionics yourself (chapters 16.6 to 16.13). |
| FLY IN VR | Use a connected OpenXR VR headset with this mission. |
| FLY | Take off. |

Helicopter missions are short ones near a friendly base; in the UH-60 and the CH-47, the targets become insertions. In Ukraine, a 1024 km theater at true scale, the helicopters fly from forward arming and refuelling points (FARPs) some 20 km behind the front: three pads, fuel bladders and tents, no runway. Only helicopters use them, in single missions and in the campaign (where a FARP is yours while the nearest friendly place holds). The C-5 takes off from a land base and flies an airlift: an airdrop, then a landing with the cargo (chapter 3.12). The AC-130 takes off from a land base against an enemy column (chapter 3.13).

## 1.2a Liveries

Aircraft wear camouflage, national markings and numbers. *LIVERY*, under the choice of the aircraft before
every flight (single missions, custom missions, the career, the campaign and coop), lists what the
selected aircraft can wear:

- **Automatic** (the default): the paint that fits the theater, the era and your side, like the AI's
  aircraft: sand and brown in the deserts, greens and greys in Europe, tan and two greens in Vietnam.
- **Unpainted**: the plain model.
- The game's liveries for this aircraft, and your own.

The choice is kept for each aircraft. The enemy's aircraft wear the paint and markings of the theater's
nation, and the ground units of both sides a camouflage that fits the theater and era.

**EDIT** opens the **livery editor** with a copy of the livery you wear; the game's own are never changed.
*LIVERY EDITOR* under TOOLS in the main menu opens it, too. The list at the top changes to another aircraft, *START
FROM* begins again from another livery. The left mouse button paints straight on the aircraft, the
right button turns it, the wheel zooms and the middle button moves it; *Left*, *Right*, *Top*,
*Underside*, *Front* and *Back* look at it from that side.

| Tool | What it does |
|---|---|
| Turn | The left button turns the aircraft, too. |
| Brush / Eraser | Paints, or takes strokes, stripes, panels, texts and insignia off again, in the chosen *Size* (keys `[` and `]`). The eraser leaves what covers the whole aircraft or a side of it: what *Camouflage* and *Fill all* painted. The brush stays on the surface you paint: a wing's top does not colour its underside. *Smoothing* evens out your strokes: at 0 % they are just as you draw them, the higher it is the smoother they get, and at 100 % each is a straight line from where you press to where you let go. |
| Stripe | A straight stripe in the picture as you see it, with its *Thickness* and *Angle* (0 is level, more turns it to the right). Click for one right across the aircraft, or drag for one from there to there; its outline shows first. **Projected from the view** paints it on everything you see from there, so it stays straight in the picture and stretches on surfaces seen at a slant. **Follows the hull** keeps it as thick everywhere on the surface; one right across the aircraft then goes all the way round it. |
| Fill panel / Fill all | One part of the aircraft in the colour, or all of it, or all that faces one way (the underside, say). |
| Camouflage | Blotches, splinter, digital, stripes or bands in up to six colours, with their size and the share they cover. *ANOTHER PATTERN* rolls new shapes. |
| Text / Insignia | Click where the number, name, roundel or flag goes; set its size and turn it. Texts come in eight fonts, from block and stencil letters to script and blackletter; the block letters are capitals only. **IMPORT IMAGE** adds an insignia of your own (below). |
| Pick colour | Takes the colour under the pointer. |

**MIRROR** (key M, on at first) paints everything you do on one side on the other side, too; texts and
insignia stay readable there. Switch it off to paint one side alone. The paints are those of real
military aircraft, with their Federal Standard numbers, and you can mix any other colour. *UNDO* and
*REDO* are Ctrl Z and Ctrl Y.

**Your own insignia**: with *Insignia*, **IMPORT IMAGE** takes a PNG or JPEG file from the `exports/insignia`
folder in the game's folder (the first click makes it and shows where it is), or from a file dialog in
the browser; on the desktop you can also drop the file on the window. A PNG's transparent parts stay
transparent and its empty border is cut off; large images are made smaller (256 pixels at most). It then
stands under *YOURS* with the insignia of all your liveries. A livery holds up to eight and keeps them in
its file, so they go with it when you export it, and other players see them in multiplayer. On Android
there is no image import, but liveries with such insignia work there, too.

**SAVE** keeps the livery with your own and puts it on the aircraft. **EXPORT** writes it to a small
JSON file to share (`exports/liveries` in the game's folder, a download in the browser, the clipboard on
Android) and **IMPORT** reads one; on the desktop you can also drop the file on the window. A livery
belongs to the aircraft it was made for and goes there, whichever is selected.

In multiplayer the others see your livery, your own ones too. If you'd rather not see what other players
paint, switch *Other players' own liveries* off (OPTIONS > GAME): their aircraft then wear the theater's.

## 1.3 Options

OPTIONS holds your own settings, saved for every later game. The in-flight menu (Esc) has the same
pages for what can change in flight. *RESET TAB* (beside BACK) puts the settings of the tab shown
back to a new player's, after asking; the language, the voices, the microphone and the key bindings
stay as they are.

| Tab | Settings |
|---|---|
| **Game** | *HUD*, *Avionics*, *Flight model*: Classic (DOS era) or Modern (the classic cockpit is the Retro F-117's). This manual describes the modern ones; the modern flight model has six degrees of freedom (chapter 3 tells how each kind of aircraft handles), and the helicopters, the AV-8B, the C-5M and the AC-130 always fly it. *Auto trim*. *Keep time acceleration* (the acceleration is no longer cut by a detection, a weapon release or being shot down). *Cockpit tooltips*. *Kill camera* (off by default): for three seconds after your weapon destroys an aircraft, vehicle or site, the observer camera shows it, then your view comes back; not from the weapon, free, observer or fly-by views, not below 150 m, not while a missile is in the air at you, nor in VR. *Player labels* (multiplayer) and *Unit icons* with their size: the icons mark the aircraft, vehicles, air defences and ships in sight in the 3D world, blue for friends and red for enemies, with their type and distance (km), so they are easier to spot at low resolutions; nothing behind a hill or in a cloud is marked. The flight menu switches them too. *Other players' own liveries* (multiplayer, chapter 1.2a). *VR cockpit size*. *Record every flight* (on by default) and *Tacview* real-time telemetry (chapter 8.3). *GIF recording*: size and frame rate; **F12** starts and stops a recording, saved in your Pictures folder. *Check for new versions* (on by default; not in the browser): when the game starts, it asks stealth-mission.com which version is the latest, and the main menu shows a newer one under the game's own version. A click on the notice opens the download page. Nothing is downloaded by itself. |
| **Graphics** | **Display** (on the desktop): *Fullscreen* (also Alt Enter or F11), *Window size* (out of fullscreen: from 1024 x 768 to 2560 x 1440 pixels, the sizes that fit the screen, or *Maximum*, the whole desktop without covering the taskbar, the dock or the panels; remembered), *Vertical sync*, *Frame rate limit* (off, 30 to 144 frames a second; not in VR, where the headset sets the pace) and *Menu size* (75–200 %: larger menus and windows where the screen has room for them, e.g. on a 4K screen). **Rendering**: *Preset* LOW, MEDIUM, HIGH (a new player's) or ULTRA sets the costly settings below at once (shown as *your own* once you change one); *DETECT* (desktop) measures the frame rate behind the menu from HIGH and steps down to MEDIUM or LOW while it is under 40 frames a second (a new player's first start does this by itself); *Shaders*, *Shadows*, *Point lights* (cockpit lamps, flares, explosions and runway lights light the scene), *Time of day* (the sun, moon and the real stars of the mission's date and place move with the clock), *Clouds* (volumetric from *Low* to *Ultra*; *Billboard*: flat puffs; *Polygon*: flat shaded polygons, the overcast too, without the high cirrus, as in the old DOS flight simulators), *Anti-aliasing*, *Automatic scenery detail* in VR. **Effects**: camera shake, combat flashes, night barrage, cockpit night lighting, night vision goggles, snow, ground mist, cloud shadows, sunbeams, vapour and downwash, polygonal explosions (off at first: the big explosions as flat yellow, red and grey polygons, as in the first 3D flight simulators, whatever the cloud quality), night sky. **Retro**: *VGA colours* (the 3D view in 256 colours at a time, as on a VGA card: flat steps instead of soft gradients, in the palette of the theater and the hour; the HUD, the unit icons and the player labels keep their own so that they stay readable, as do the menus and tooltips, except in VR, where these are panels in the view), scanlines and *Pixelize* (the whole 3D view in big square pixels like an MS-DOS game; the clouds get hard edges and a few flat shades, so that the blocks show in them too; the menus, the tooltips, the unit icons and the player labels stay sharp, the anti-aliasing is off while it is on; a slider sets the size of the blocks, 2 to 5 screen pixels; the switches *Exclude HUD*, *Exclude cockpit* and *Exclude MFDs, gauges, kneeboard* leave those parts of the cockpit view sharp, so the thin HUD symbols, the displays and the kneeboard stay readable; *Exclude clouds and sky* leaves the clouds and the sky smooth), for the full 1991 look. |
| **Sound** | *Master*, *Engine*, *Effects*, *Warnings* and *RWR* volumes; *Radio ducking* (50 % by default): how far the engine and the effects go down while a voice is on the radio (the spoken ATC, your wingman, other players), quickly when it starts and back up gently after; *Radar warning tones*: all, detections only, launches only, or off. *Engine low-pass* muffles the engines inside the cockpit. The spoken ATC's voices, the coop radio's microphone and the *Voice orders* (4.7b). |
| **Controls** | *Keys and joystick* (1.4). *Head/Eye tracking*. |

The towns and the country look like their theater: steeples in Europe, onion domes in Ukraine, mosques
in the deserts, pagodas in Vietnam and Korea; car parks, filling stations, supermarkets and sports
grounds in and round the towns, grain elevators, greenhouses, haystacks and oil wells outside. The
buildings among them are solid.

*Scenery distance* sets distant towns from 7 to 30 km and farmland from 24 to 30 km.
*City-light distance* independently sets street lamps, windows and building beacons from 7 to
30 km. Both default to 7 km and change in 1 km steps. Detailed buildings and tree distances
stay unchanged. Higher distances load more scenery; automatic VR detail can shorten town,
farmland and city-light ranges. Weather still limits how
far lights can be seen. Changes apply during the flight and are saved for the next run.

## 1.4 Controls

![Input mapping](images/controls.png)

OPTIONS > CONTROLS > *Keys and joystick* maps your joysticks, throttles, pedals and gamepads. Every
change is saved at once.

- **Search** (under the title) keeps only the actions whose name holds what you type. It also
  narrows the VR controller lists below to the actions it matches (see *VR controllers*).
- **Axes**: roll, pitch, rudder, the left and right toe brakes, throttle (a lever's or a sprung stick's), the sensor/cursor slew pair, the Harrier's nozzles and the
  TGP zoom (a slider or rotary: each zoom step from 1X to 20X, also at a console's camera), the
  look pair and the view zoom (a hat, mini-stick or sprung rocker: how far it is pushed is how
  fast the view turns or zooms, as the view pan and view zoom keys). Click
  **BIND** and move the axis; *Invert* reverses it, *dead zone* sets the neutral range. *Curve*
  beside it (the stick, rudder, slew and look axes) sets the *Response curve* (0 % straight; more
  gives finer control about the centre and the same full deflection at the ends) and the
  *Saturation* (the travel that gives full deflection), drawn with the axis's place on the curve;
  *STRAIGHT* puts both back. A shaped axis shows *Curve \**. The F-117
  outline in the corner moves with the mapped axes: if it goes the wrong way, invert.
- **Throttle on a gamepad**: *Throttle (relative)* is for a stick that springs back to its centre, such as a
  gamepad's right stick up and down. Push it forward to open the throttle and pull it back to close it, the
  further the faster; let it go and the throttle stays where it is. Held forward at full dry thrust it goes on into
  the afterburner after a moment. A trigger bound to it only opens the throttle (with *Invert*, only closes it). *Throttle* is for a real
  lever, whose place sets the throttle.
- **Toe brakes**: *Left toe brake* and *Right toe brake* each brake the wheels on their side, as hard
  as the pedal is pressed. One alone also turns the aircraft to that side as it rolls, both stop it
  straight ahead. *Brakes* (**0**) still switches both sides on and off, and is the speed brake in the
  air. If the brakes hold while your feet are off the pedals, tick *Invert*.
- **Buttons**: every action in the game, with its key. Click **BIND** and press a button; a hat or an
  axis pushed past halfway works too.
- **DX shift** gives every button of a joystick or gamepad a second function. Bind *DX shift (hold)*
  (under *Game*) to a button you can hold, such as a stick's pinky switch or a gamepad's shoulder
  button; a key or a mouse button works too, but not a VR controller's. Then click **BIND** on another
  action, hold the DX shift and press the button: it shows as *DX+Button 3*, and what the button does
  without the shift stays as it was. A button with no second function does its usual one with the
  shift held as well, so the trigger still fires. This works for hats and over the gamepad's and the
  known joysticks' built-in layouts too. A button goes on with the function it was pressed with until
  you let it go. To give the DX shift's own button another action, clear the DX shift first.
- **Mouse buttons** sit in the keyboard column. Click **+** and press the mouse button on the
  *WAITING* button that appears (any key binds as well). The right button's look-around and the
  left button's cockpit clicks are actions too, *Mouse look* and *Click cockpit control*, so you can
  move them to other buttons, keys or joystick buttons and give the mouse buttons other actions.
  *DEFAULT KEYS* restores the mouse buttons as well.
- A standard **gamepad** (Xbox, PlayStation, Switch Pro, 8BitDo and the others SDL knows) works
  without mapping: left stick to fly, right stick for the rudder, triggers for the throttle (right opens, left closes, the
  further pulled the faster; the shoulder buttons step it), face
  buttons for fire, gun, weapon select and bay doors, Back / Select for the gear, the stick clicks
  for flare (left) and chaff (right), the D-pad for targets (up: nearest, down: drop the locks,
  right: next, left: designate), Start for the menu. Binding one of these buttons to an action takes it over (some joysticks report a button,
  often button 9, as the gamepad's Start: bind it to free it from the menu).
- **Known joysticks** work without mapping too (*Built-in layouts for known joysticks*, on by
  default; Linux and Windows): the Thrustmaster T.16000M, TWCS, T.Flight HOTAS X / 4, T.Flight
  Stick X, HOTAS Warthog stick and throttle, Viper TQS and T-Rudder; the Honeycomb Bravo throttle
  quadrant (lever 1 the throttle, lever 2 the Harrier's nozzles; either move of the gear lever
  toggles the gear); the MOZA AB6 base (the stick only); the VKB T-Rudder; the Logitech Extreme 3D Pro; the Saitek /
  Logitech X52, X52 Pro, X-55 and X56 sticks and throttles and Pro Flight rudder pedals; the VKB
  Gladiator NXT EVO and Gunfighter SCG / MCG; the Virpil Constellation Alpha (Prime) right grips on
  the MongoosT-50CM3 and WarBRD-D bases, the AeroMax-R, the MongoosT-50CM3 throttle and the
  MongoosT-50CM3 base with another grip (the stick only), all in their factory configuration; the CH Fighterstick,
  Combatstick, Pro Throttle and Pro Pedals. Their axes fly, steer and throttle; the trigger fires
  (the gun, with a weapon release button for the selected weapon), the point-of-view hat looks
  around (on the Warthog it trims), a targeting hat locks (up: nearest target, right: next target,
  down: drop the locks, left: designate), a countermeasures hat dispenses (up: flare, down: chaff,
  right: decoy, left: ECM) and a throttle's slew stick moves the sensor cursor. Built-in bindings
  show green in the list. Anything you bind or clear yourself overrides them; *CLEAR ALL* turns the
  built-in layouts off, *DEFAULT JOYSTICK* drops your own joystick bindings and turns the built-in
  layouts (and the gamepad layout) back on. Only the first of two identical devices gets the layout.
- **WinWing ViperAce ICP** (Linux and Windows). Its display works with every aircraft: the F-16C's
  DED, the F-15E's up-front control, and in the others the steerpoint, target, clock, bearing,
  distance and ETA, and time on target or fuel. Between a campaign's sorties it shows the war: the
  day and time, your materiel (*MAT*) and the enemy's (*RED*), the missions on the board (*MSN*),
  your fighters (*FTR*) and helicopters (*HEL*), and the latest event. Switch it off under
  OPTIONS > CONTROLS > MFD PANELS.
- **Taken inputs.** A key, mouse button, joystick button or axis can only do one thing (a joystick
  button one more with the DX shift): binding it
  takes it away from whatever had it, and the line under the joysticks says so, e.g.
  `BRAKES -> ArrowLeft (was: ROLL LEFT)`. **UNDO** beside it puts the bindings back as they were
  before the last binding, *DEFAULT KEYS*, *DEFAULT JOYSTICK* or *CLEAR ALL*.

**Control profiles.** *PROFILE* at the top of the window keeps several complete mappings, say a full
HOTAS at the desk and a small joystick on the sofa. Pick one in the list to switch to it at once, also
from the in-flight menu. **NEW** starts a profile as a copy of the one in use, the pencil renames it,
**DELETE** removes it (after a second click). Whatever you bind is saved in the profile in use. A profile
holds the axes with their curves, the buttons, the keys and mouse buttons and the VR controller mapping;
the pages of the MFD panels are kept apart from it.

**EXPORT** writes the profile to a file (`exports/controls` in the game's folder, a download in the
browser, the clipboard on Android) and **IMPORT** takes one in as a new profile; on the desktop you can
also drop the file on the window. Joysticks are told apart by the codes the operating system gives their
buttons and axes, so a profile made on Linux may need rebinding on Windows and the other way round.

![VR controller mapping](images/controls_vr.png)

**VR controllers.** The last section assigns an action to each controller input. The defaults work like
a HOTAS: grab the stick with the right hand and the throttle with the left (in the C-5, the yoke
with the left hand and the throttles with the right, chapter 3.12). To find an action in
the lists, type its name in the search field: every input stays, and their lists hold only the
matching actions.

| | Right controller (stick) | Left controller (throttle) |
|---|---|---|
| Trigger | Fire weapon | Wheel brakes (held) |
| A / X | Gun (held) | Flare |
| B / Y | Select weapon | Chaff |
| Thumbstick | Up nearest target ahead, down clear target, right next target, left designate | Slews the displays' cursor |
| Stick click | Push-to-talk (PTT, held) | Lock cursor target |

**Mouse flight.** On the desktop **Alt M** (*Fly with the mouse on / off*, which you can also bind to a
button) lets the mouse fly the aircraft. Pull the mouse towards you to raise the nose, push it to lower it. OPTIONS >
CONTROLS and the in-flight menu choose how:

- *Relative*: the mouse moves an orange steering point on the screen, which is where the stick stands. In
  the middle, marked by a small dot, you fly straight; the further out, the faster you roll or pitch, also
  with the mouse still. Switching on the autopilot puts it back in the middle.
- *Absolute*: the aircraft rolls and pitches while the mouse moves and stops when it stops. There is no
  steering point.

Hold the right mouse button to look around meanwhile. The cursor is hidden, so to click in the cockpit
switch mouse flight off first; the menus and consoles get the mouse back by themselves. To fire with the
left button, bind it to the gun or *Fire weapon* in place of the cockpit click. **Ins** (stick sensitivity) also sets
how fast the mouse steers. The keys and a joystick still work along with it.

**Head and eye tracking.** With *Head/Eye tracking* on, the cockpit view follows your head, picked up by an
infrared tracker, an eye tracker, a webcam or a phone, through OpenTrack (FreeTrack output, or UDP on port 4242). **Home** recentres the view. With *Mouse look while tracking*
off (in-flight menu: *Tracker mouse look*), the right mouse button no longer turns or zooms the cockpit view while the tracker sends.

Due to restrictions in the TrackIR EULA that are incompatible with open-source projects, we can't use their SDK to support TrackIR devices directly.
As a workaround, you can use [FreePIE](https://andersmalmgren.github.io/FreePIE/) with the script below.
FreePIE runs alongside the TrackIR software and acts as a bridge between it and the game. The script captures TrackIR input data and converts it into FreeTrack-compatible output.

```
def update():
    freeTrack.yaw = -(trackIR.yaw/90)
    freeTrack.pitch = -(trackIR.pitch/45)
    freeTrack.roll = -(trackIR.roll/90)
    freeTrack.x = -trackIR.x
    freeTrack.y = trackIR.y
    freeTrack.z = trackIR.z

if starting:
    trackIR.update += update

diagnostics.watch(freeTrack.yaw)
diagnostics.watch(freeTrack.pitch)
diagnostics.watch(freeTrack.roll)
diagnostics.watch(freeTrack.x)
diagnostics.watch(freeTrack.y)
diagnostics.watch(freeTrack.z)
```

Thank you fritzjoel for this tip!

**Touch (Android).** On a phone or tablet the flight is flown with on-screen controls:

| Control | Where | Does |
|---|---|---|
| **THR** | Slot along the left edge | Throttle (a helicopter's collective): idle at the bottom, full at the top |
| Stick | Lower right: put the thumb down anywhere there | Drag right to roll right, down to pull; the further, the harder |
| **FIRE** / **GUN** | Left, beside the throttle | Fire the selected weapon / the gun, while held |
| **TGT** / **WPN** | Left | Nearest target ahead / select weapon |
| **FLR** / **CHF** | Left | Flare / chaff |
| **MENU**, **VIEW**, **MAP**, **GEAR**, **BRK** | Top right | In-flight menu, cockpit or chase view, maps, gear, wheel brakes |

A finger keeps the control it came down on until it lifts, so you can steer, throttle and fire at
once. A touch anywhere else works as the mouse: it presses the cockpit's switches and the MFD
buttons, turns the kneeboard's pages and chooses in the in-flight menu, which hides the touch
controls while it is open. The back gesture opens and closes the in-flight menu. Tapping a text field (your
pilot name, a server address, the Ops chat) brings up the phone's keyboard; it goes away when you tap
elsewhere or press Enter, and tapping the field again brings it back. A keyboard or mouse
connected to the phone works as on a computer. A gamepad (Bluetooth or USB) flies with its
standard layout as on a computer and chooses in the menus; the touch controls hide while it is used
and come back at the next touch. The joystick mapping (OPTIONS > CONTROLS > *Keys and joystick*)
does not see devices on Android.

The complete list of keys is in Appendix A and in [keys.md](keys.md).


---

# 2. TUTORIAL

## 2.1 Your first mission

The best way to learn the Nighthawk is to fly it where nobody can hurt you. In a **training** mission the
enemy shoots at you, but hits do you no harm, and **Alt R** reloads your weapons whenever you want.

**In the menu.** Choose SINGLE MISSION, then:

- *Theater*: **Central Europe**. *Situation*: **Cold War**. *Opponents*: **Green**.
- *Mission*: **Strike training**.
- *Weather*: **Clear**. *Start time*: **22:00**: the F-117A is a creature of the night.
- *Vehicle*: **F-117A**.

Read the briefing under the mission summary: the primary target, the secondary, and the base you land at.
Press **PLAN ROUTE** to see the route over the map with the radars' reach in orange (chapter 8.2), then
**FLY**.

**Take-off.** You are lined up on the runway. Check that the gear lights show three green lamps and the
bay doors are shut.

1. Full throttle: **Shift =**. The engines spool up and you roll.
2. At about 160 kt ease the stick back (**Down arrow**, or pull your joystick). The nose comes up and
   you fly.
3. **Gear up** (6) as soon as you are climbing. Leave the throttle at full until you are clear of the
   ground, then come back to about 80 % (**-**).

**From a carrier.** A carrier mission starts you on one of the ship's four catapults: two on the bow,
two in the waist along the angled deck. Every jet takes one; the Harrier and the helicopters take off
as they would anywhere. The catapult holds you with the flaps down while the shooter, the yellow shirt
beside your nose, circles two fingers over his head: more power. Bring the throttle to full (**Shift =**;
the afterburner counts too). At 100 % he drops into a lunge and points down the deck at the bow, and a
second later the catapult throws you down the track to just past your stall speed. Ease the stick back
as it lets go. Throttle back before the shot and he goes back to circling. When all four catapults are
busy you wait behind one (WAITING FOR CATAPULT) and are taxied up once it is free. AI aircraft and the
other pilots take the same catapults.

**Finding the way.** The HUD's heading tape shows a caret over the heading to the current steerpoint, and
a diamond sits on the steerpoint itself. The bottom right of the HUD shows its number, distance and
time to go. The easy way: press **7** for the **autopilot**, which flies the route for you. Use the
time it gives you to look around the cockpit: hold the right mouse button and move the mouse. Rest the
mouse on any button or light and its tooltip tells you what it is.

**Staying unseen.** Look at the **radar bar graph** under the right MFD. As you approach the enemy, yellow
bars grow from the left: the radars' sweeps. Green bars from the right are your own visibility. If they
meet in red, you've been seen. Fly lower (300-500 ft is fine over flat country), don't bank steeply,
keep the doors shut and stay below 500 kt, and the bars stay apart. If a radar does see you, you'll hear
the warning tone and the TRACK lamp may light: turn away, descend, and the site loses you again.
Shift Z speeds up time on the long legs; it drops back to normal the moment anything happens.

**The attack.** Ten or fifteen kilometres from the target:

1. Press **Space** until the HUD shows the bomb you were given (bottom left). A GBU-12 Paveway is the
   simplest.
2. Press **T** to lock the nearest target ahead. The targeting pod's picture on the MFD shows it, its
   name and its range; the HUD boxes it. If it isn't the primary target, press **B** for the next one.
3. For a Paveway, climb: it is released from 15,000 ft and up, out of reach of the guns. Fly the flight
   path marker onto the steering line.
4. When the **LOCK** lamp lights steadily and the HUD says **IN RNG**, open the bay: **8**.
5. **Enter** releases the bomb. Close the bay at once (**8**).
6. Keep the target locked and in sight until the bomb hits: Shift F4 follows it down, if you like.

The HUD reports the result, and the objective on the ORD page and the kneeboard is ticked. Do the same on
the secondary target.

**Going home.** Press **PgDn** until the steerpoint is your landing base, and **7** if the autopilot is off.
Approaching the base, take the autopilot out (**7**) and land (chapter 7.9): **F9** for the ILS steering
bars, gear (**6**) and flaps (**9**) down, the flight path marker on the runway threshold, throttle back
over the threshold, brakes (**0**) once you are down. **Esc** and *End mission* takes you to the debrief.

## 2.2 Your second mission

Now do it for real. Change *Mission* to **Strike** and *Opponents* to **Regular**, and fly again. This
time hits hurt, and a detected aircraft is a hunted one. A few things to try:

- **Plan the route** around the orange areas in the planner: click a leg to add a point, drag it out of
  the radar's reach.
- **Use the terrain.** Fly the valleys; radars can't see you over mountains.
- **Fight back with countermeasures.** If a missile is fired at you (the LAUNCH or IR lamp, a
  warning tone), turn hard, release **chaff** (2) against radar missiles or **flares** (1) against
  infrared ones (chapter 7.6).
- **Look at the flight map** after the debrief: it shows where the radars came closest to seeing you.

When you've brought a few F-117As home, try the others. The **F-16C** with HARMs against the SAM sites
(chapter 6.4), the **AH-1Z** in a short helicopter mission, the **AV-8B** off the ground vertically
(chapter 3.5). Then start a **career** (chapter 8.4), or go straight to the **dynamic campaign**
(chapter 9), where all of them fight one war together.


---

# 3. THE FLIGHT LINE

Many types of aircraft stand ready on the flight line. Choose yours in the single mission screen's *Vehicle*
section, in the career's options, or on a campaign briefing's LOADOUT page. Each has its own
cockpit, its own flight model and its own place in the war. This chapter tells where each one came
from, and what it does in the game.

How they handle, in the modern flight model:

- **Fly-by-wire** (F-117A, F-16C, F-22A, F-35C, F/A-18E, Rafale, Typhoon, Tornado): the stick asks for
  a turn rate and the computer moves the surfaces. Let go and the nose stays where it is. The computer
  keeps you from stalling and from pulling too many g.
- **Direct controls** (F-4E, F-14B, F-15E, F-111F, A-6C, A-10C, AV-8B, C-5M, AC-130): the stick moves the
  surfaces, with dampers against the wobble. The nose follows the speed and the power, so trim, or
  leave *Auto trim* on. Nothing stops you from pulling into a stall: ease the stick forward to get out of it.
- **Helicopters** fly on their rotors. Close to the ground the air carries them, above some 20 kt they need
  less power, and in a steep turn or a sharp pull the rotor lifts harder for a moment. Pulling the
  collective past the torque limit slows the rotor. Too fast, the blade going back stalls, the nose
  rises and the helicopter sinks. Without fuel, lower the collective at once: the air keeps the rotor
  turning on the way down, and raising it just above the ground cushions the landing.

| | Aircraft | In one line |
|---|---|---|
| <img src="images/units/fly_f117.png" width="160"> | [**F-117A NIGHTHAWK**](#31-f-117a-nighthawk) | Stealth attack aircraft: unseen at night, deep in enemy country. |
| <img src="images/units/fly_f16.png" width="160"> | [**F-16C FIGHTING FALCON**](#32-f-16c-fighting-falcon) | Multirole fighter: fast, agile, HARMs and air-to-air missiles; no stealth at all. |
| <img src="images/units/fly_a10.png" width="160"> | [**A-10C THUNDERBOLT II**](#33-a-10c-thunderbolt-ii) | Close air support: slow, rugged, eleven stations, loiters over the battlefield. |
| <img src="images/units/fly_tornado.png" width="160"> | [**TORNADO IDS**](#34-tornado-ids) | Low-level strike: swing wings and a terrain following radar that flies it at 65 ft. |
| <img src="images/units/fly_av8b.png" width="160"> | [**AV-8B HARRIER II**](#35-av-8b-harrier-ii) | V/STOL attack jet: vectored thrust, hovers and lands anywhere. |
| <img src="images/units/fly_uh60.png" width="160"> | [**UH-60 BLACK HAWK**](#36-uh-60-black-hawk) | Unarmed transport helicopter: insertions, rescues, sling loads. The only way to take a place by air. |
| <img src="images/units/fly_ah1z.png" width="160"> | [**AH-1Z VIPER**](#37-ah-1z-viper) | Attack helicopter: turret gun and Hellfires that follow the pilot's eyes. |
| <img src="images/units/fly_rah66.png" width="160"> | [**RAH-66 COMANCHE**](#38-rah-66-comanche) | Stealth scout helicopter: barely seen while slow, weapons inside its bay doors; a second player can sit in its rear seat as gunner. |
| <img src="images/units/fly_oh58.png" width="160"> | [**OH-58D KIOWA WARRIOR**](#39-oh-58d-kiowa-warrior) | Armed scout helicopter: small and nimble, a sight above its rotor, Hellfires, Stingers or .50 cal pods; a second player can sit in its left seat as gunner. |
| <img src="images/units/fly_ch47.png" width="160"> | [**CH-47F CHINOOK**](#310-ch-47f-chinook) | Unarmed tandem-rotor cargo helicopter: sling loads for logistics and resupply. |
| <img src="images/units/fly_f22.png" width="160"> | [**F-22A RAPTOR**](#311-f-22a-raptor) | Stealth fighter: supercruise, weapons in its bays, the radars barely see it. |
| <img src="images/units/fly_c5.png" width="160"> | [**C-5M GALAXY**](#312-c-5m-galaxy) | Four-engined strategic airlifter: airdrops pallets from its ramp, flies munitions between the airbases. |
| <img src="images/units/fly_ac130.png" width="160"> | [**AC-130 SPECTRE**](#313-ac-130-spectre) | Side-firing gunship: 40 mm and 105 mm guns aimed with the pod from a left-hand orbit. |
| | [**AH-64D APACHE**](#314-ah-64d-apache) | Two-seat attack helicopter: a second player can fly as its gunner, laying the chin gun and Hellfires with the TADS. |
| | [**MH-60R SEAHAWK**](#315-mh-60r-seahawk) | Anti-submarine helicopter from the carriers: sonobuoys, a dipping sonar, MAD and torpedoes; a second player can sit at its sensor operator's console. |
| <img src="images/units/fly_f111.png" width="160"> | [**F-111F AARDVARK**](#316-f-111f-aardvark) | Long-range swing-wing strike aircraft: two seats side by side, terrain following radar, the Pave Tack pod; a second player can fly as its weapon systems officer. |
| <img src="images/units/fly_f4e.png" width="160"> | [**F-4E PHANTOM II**](#317-f-4e-phantom-ii) | The fighter-bomber of the Vietnam era: a cannon under the nose, Sparrows under the belly, a gunsight and radar scopes instead of a HUD and MFDs; a second player can fly as its weapon systems officer. |

## 3.1 F-117A NIGHTHAWK

<img src="images/units/fly_f117.png" width="480" alt="F-117A NIGHTHAWK">

In 1974 the Defense Advanced Research Projects Agency asked the American aircraft industry a simple
question: how small could an aircraft's radar signature be made? Lockheed wasn't invited, having
built no fighters for a decade, but talked its way in. Its Skunk Works, the secret design shop
that had built the U-2 and the SR-71, had the program it needed: ECHO, written by Denys Overholser
from the equations of a Soviet physicist, which worked out the radar return of a shape built from
flat triangles. The computers of the day could only handle flat facets, so the aircraft would have
to be made of them.

The faceted "Hopeless Diamond" beat Northrop's design in the radar test range, and two small
demonstrators were built as **Have Blue**. The first flew on 1 December 1977. Both were lost in
accidents, but not before they had proved the idea: in the tests, radars could barely find them.
In November 1978 the Air Force ordered a full-sized operational aircraft under the code name
**Senior Trend**.

The F-117A first flew on 18 June 1981 at Groom Lake, and the first unit was operational in October
1983, at Tonopah Test Range in Nevada, so secret that its pilots flew only at night and lived a
double life with an A-7 squadron as cover. The aircraft couldn't fly fast or turn hard. Its two
General Electric F404 engines, the F/A-18's without afterburners, breathed through gridded inlets
and exhausted through long flat slots that cooled and hid the hot gas. Its flight control
computers held an aerodynamically unstable shape in the air. It carried two bombs inside, and it
had no radar of its own: it found its targets with infrared sensors and a laser, and it found its
way with an inertial navigation system.

The "F-19" of the rumours was officially admitted to exist in November 1988, flew its first combat
mission over Panama in December 1989, and became famous in January 1991. On the first night of
Desert Storm the F-117As hit Baghdad, the most heavily defended city outside the Soviet Union, and
came back without a scratch. Over the war they flew about 1,300 sorties and dropped some 2,000 tons
of laser-guided bombs. One F-117A was shot down, over Serbia in March 1999 (its pilot was rescued);
the type was retired in 2008, though a few still fly as training adversaries. 59 production
aircraft were built.

Real F-117A missions had pilots fly the aircraft to a designated waypoint, at which point the
FLIR system would automatically point at the predetermined target location. The pilot then had to 
perform minor corrections and drop their bombs. The trips to and from the target were long and 
required in-air refueling - often multiple times. All available information points to the F-117
never having any sort of RWR, nor did it possess countermeasures or the maneuverability to even hope
to bleed off an incoming missile's energy.

| **F-117A NIGHTHAWK** | |
|---|---|
| *Role* | Stealth attack aircraft, one pilot |
| *Manufacturer* | Lockheed (Skunk Works), USA |
| *First flight* | 18 June 1981 |
| *Wingspan / length / height* | 13.20 m / 20.09 m / 3.78 m |
| *Engines* | 2 × General Electric F404-F1D2, 48 kN (10,600 lbf) each, no afterburner |
| *Maximum take-off weight* | 23,800 kg (52,500 lb) |
| *Maximum speed* | Mach 0.92 |
| *Armament* | Two internal bays, one 2,000 lb class weapon each |

**IN THE GAME.** The F-117A is the aircraft this game and it's inspiration DOS games were built 
around: an attack aircraft radars only see at short range, provided its bay doors stay shut.
It is subsonic (about 560 kt at sea level, drag rising steeply above Mach 0.85), has no afterburner, 
pulls 7 g and stalls at about 120 kt clean. It has no radar warning scope; instead the fictional EGR/EAR 
**radar bar graph** shows how close each radar sweep came to finding you (chapter 7.2). Its faceted
shape returns only half the usual signal to every radar, ground and airborne, so it can slip deep into
enemy country with its bays shut. Open the bays and it shows up again.

**Weapons.** Two internal bays, as on the real aircraft. Each bay takes one kind of store, several of
the smaller ones: two Mavericks, two Paveways, three Mk 82s, one HARM or Harpoon and so on (the
LOADOUT page shows the count). The bays open with **BAY** (8); nothing leaves a closed bay, and an open
one adds 24 to your EMV. Like the real F-117A it has no gun and no AIM-9 or AIM-120, and it flies no
carrier operations.

**Cockpit.** A modern panel laid out roughly like the real aircraft's, with three MFDs. With
modern avionics, the centre display is reserved for FLIR/DLIR; the side displays start on HSD
and SMS (chapter 4.10).

**Retro F-117.** The F-117A as the classic game had it, a separate aircraft in the list: the DOS era
classic panel (chapter 4), four bays (the two wing bays are marked *Not on the real aircraft*) that also
take up to four Sidewinders or three AMRAAMs, the 20 mm gun (510 rounds), and carrier operations. It
pays for them with a larger radar return: the classic one in single missions, and in the campaign
about five eighths of it, which climbing or the pulse and Doppler radars' best aspects bring back
(chapter 7.4).

**Best for.** Reconnaissance, strike, interdiction, anti-ship and SEAD deep in enemy country; CAS if
nothing better is free. Fly it low, slow and at night, and the enemy will rarely know you were there.

## 3.2 F-16C FIGHTING FALCON

<img src="images/units/fly_f16.png" width="480" alt="F-16C FIGHTING FALCON">

The F-16 was born from an argument. In the late 1960s a small group of officers and analysts in the
Pentagon, led by the fighter pilot John Boyd and nicknamed the "Fighter Mafia", argued that the US
Air Force's fighters had become too big, too heavy and too expensive, and that what won air
combat was a small aircraft that could turn, climb and accelerate better than its enemy. Their
Lightweight Fighter program of 1972 asked for exactly that. General Dynamics' YF-16 flew in January
1974 (its first "flight" was an unplanned hop on a taxi test) and beat Northrop's YF-17 in a
fly-off; the YF-17 went on to become the Navy's F/A-18.

The F-16 was the first production fighter to fly entirely by wire, its computers keeping a
deliberately unstable airframe pointed where the pilot wanted. Its pilot sat high under a bubble
canopy, reclined 30° to bear the g, with the stick on the right console. It could pull 9 g and keep
it up, more than its pilots could. Four European NATO members chose it as the "deal of the
century" in 1975, the first aircraft reached a squadron in 1979, and from 1984 the F-16C brought a radar
with medium-range missiles, better cockpit displays and the ability to carry nearly everything in
the inventory.

The F-16C Block 50 of 1991 and its Block 52 sister took over the "Wild Weasel" role, hunting enemy
SAM sites with HARM anti-radiation missiles, and gained the Joint Helmet-Mounted Cueing System that
lets its pilot aim missiles by looking at the target. More than 4,600 F-16s have been built, and
the type has been in production for almost half a century.

| **F-16C FIGHTING FALCON (Block 50)** | |
|---|---|
| *Role* | Multirole fighter, one pilot |
| *Manufacturer* | General Dynamics, later Lockheed Martin, USA |
| *First flight* | 2 February 1974 (YF-16, officially) |
| *Wingspan / length / height* | 9.96 m / 15.06 m / 4.88 m |
| *Engine* | 1 × General Electric F110-GE-129, 129 kN (29,000 lbf) with afterburner |
| *Maximum take-off weight* | 19,200 kg (42,300 lb) |
| *Maximum speed* | Mach 2.0 |
| *Armament* | 20 mm M61 cannon, 9 stations for missiles, bombs, pods and tanks |

**IN THE GAME.** The F-16C is the no-nonsense fighter of the game: Mach 1.2 on the deck and about Mach 1.9 high in
afterburner, 9 g, and it rolls at 240° a second, more than twice the F-117A's rate. All its stores
hang outside, so it is easy to spot by enemy radar (+24 EMV). Its **RWR scope** shows every radar 
painting you (see *Cockpit* below). The pilot wears the **HMCS** (Helmet Mounted Cue System) 
(chapter 5.3) which enhances situational awareness and allows the pilot to lock their Sidewinders
onto enemies simply by looking towards them.

**Weapons.** Nine stations: Sidewinders or AMRAAMs on the wingtips and outer pylons (1-3, 7-9);
Harpoon, Penguin and anything else air-to-ground on 3 and 7; HARMs, Mavericks and bombs on 4 and 6;
the camera, a fuel tank or cargo on the centreline (5). Stores are loaded in mirrored pairs. The 20 mm
gun carries 510 rounds.

**Cockpit.** The F-16C has its own cockpit, laid out roughly like the real Block 50's:

* **Up-front controls** under the HUD: **COM1** (volume), **MENU**, and the master modes **A-A**
  (again: NAV) and **A-G** (again: CCIP / CCRP). On the keypad **1 T-ILS** (ILS), **4 STPT**
  (WAY page), **6 TIME** (time acceleration), **7 MARK** (designate), **DCLT** and **NVG** work.
* **DED** (amber, right of them): radio channels, steerpoint and target, clock, bearing,
  distance and ETA to the steerpoint, time on target or fuel.
* **Flight instruments** in the middle: the attitude indicator with airspeed and altimeter, the
  AOA and vertical velocity tapes, the **HSI** below. An **MFD** on each side (the top and bottom
  button rows work).
* **Top left**: master caution, STALL, TRACK and IR lights, the **LAUNCH** light and the
  **RWR** scope. **Top right**: ENG FIRE, ENGINE and FLCS, with the engine instruments and fuel
  down the right edge. The other warning lights are on the right console.
* **Left slope**: gear handle and lights, **FLAPS**, **BRAKE**, **AUTO** (autopilot) and the
  target buttons (NEAR, NEXT, NONE, WPN, DTL). **Right slope**: clock and countermeasures (chaff,
  flare, decoy, ECM, IRJ). Side stick on the right console, throttle on the left.

The **AOA indexer** left of the HUD: red top chevron slow, green circle on speed, amber bottom
chevron fast.

![The F-16C's cockpit](images/cockpit_f16.png)

**Cold start.** With *COLD START* (chapter 1.2) the F-16 stands on the apron with the engine stopped and
everything switched off. You start the engine, power up the avionics, align the INS and set up the
HUD and the helmet yourself: chapter 16.6 takes you through it.

The F-16 has no radar bar graph. The **RWR** shows every radar that sees the aircraft at its bearing
(up = ahead). It shows no range: the nearer the centre, the more dangerous (launching or tracking
SAMs innermost). Symbols: the SAM type (`2` SA-2, `10` SA-10, `N6` SA-N-6, `HK` Hawk, `RA`
Rapier, ...), aircraft radars with a hat (`29` MiG-29, `AW` AWACS). Dim = searching, bright =
tracking, a diamond = the most dangerous, a flashing circle = a missile in the air. The A-10C has
the same RWR scope beside its attitude indicator; the other aircraft show the same picture on the
HARM format (chapter 4.10), and the RAH-66 on its threat scope (chapter 3.8).

Two keys by the scope (in the F-16's threat warning column, with the A-10C's threat lights over
its scope, left of the CH-47F's) tidy a busy display. **MODE** (Alt W) switches the priority mode: its status
reads PRI and only the five most dangerous radars show; OPEN shows them all. **T** (Alt E),
target separate, moves symbols that overlap apart so each can be read (SEP lit while on). Both
start off each flight.

**Best for.** SEAD with HARMs, combat air patrol, defending against raids and drone waves, intercepting
helicopters, and hunting the enemy's AWACS; anything else at a much higher radar signature. In a
campaign it and the F-22A (chapter 3.11) are the only aircraft offered for CAP, DEFEND and AWACS
missions.

## 3.3 A-10C THUNDERBOLT II

<img src="images/units/fly_a10.png" width="480" alt="A-10C THUNDERBOLT II">

Over Vietnam, the US Air Force had learned the hard way that fast jets were poor at supporting
troops on the ground: they flew too fast to find small targets and were too fragile to linger
over AAA. Its close air support was flown by A-1 Skyraiders, piston-engined aircraft from
the 1940s. The A-X program of 1966 asked for a modern replacement that could fly low and slow, carry
a heavy load, survive hits and stay over the battlefield for hours, and the Cold War soon gave it
a target: the thousands of Warsaw Pact tanks that would pour into West Germany in a war.

Fairchild Republic's YA-10 beat Northrop's YA-9 in 1973. The design was built around its gun, the
General Electric GAU-8/A Avenger, a seven-barrel 30 mm cannon nearly as long as a car that fires
depleted-uranium armour-piercing rounds at 3,900 rounds a minute. The pilot sits in a titanium
"bathtub"; the flight controls are doubled and run as cables if the hydraulics are shot away; the
engines hang high on the rear fuselage, screened from below by the wings and tail. The aircraft was
designed to come home on one engine, half a tail and one elevator, and indeed several have.

The A-10 entered service in 1977. It was never loved by the fast-jet community, which nicknamed
it the "Warthog". It is said that lift is provided not by the wings, but by the repellant force 
force of the ground due to the aircraft's uglyness. Its retirement has been announced many times, 
but each time a war proved its value: in Desert Storm A-10s destroyed hundreds of Iraqi tanks 
and artillery pieces. The A-10C upgrade of the 2000s gave it a glass cockpit, a targeting pod 
and precision-guided weapons.

| **A-10C THUNDERBOLT II** | |
|---|---|
| *Role* | Close air support, one pilot |
| *Manufacturer* | Fairchild Republic, USA |
| *First flight* | 10 May 1972 (YA-10) |
| *Wingspan / length / height* | 17.53 m / 16.26 m / 4.47 m |
| *Engines* | 2 × General Electric TF34-GE-100A turbofans, 40 kN (9,065 lbf) each |
| *Maximum take-off weight* | 21,000 kg (46,000 lb) |
| *Maximum speed* | about 380 kt (700 km/h) |
| *Armament* | 30 mm GAU-8/A cannon (1,174 rounds), 11 stations |

**IN THE GAME.** Slow (about 380 kt low), with no afterburner, 7.3 g, but tough and economical with its
fuel: the A-10C loiters over the battlefield where the jets have to come and go. Its decelerons double
as the speed brake. Like the F-16C, it carries everything outside (+24 EMV), and it has an **RWR
scope** on its panel (chapter 3.2). Its cannon rounds kick up heavy strikes on the ground.

**Weapons.** Eleven stations. Sidewinders on the outer stations (1, 11), Mavericks and bombs on the
wing pylons (2-3, 9-10), bombs or fuel tanks on 4 and 8, bombs under the fuselage (5, 7), and the
camera, a tank or cargo on the centreline (6). It carries no AMRAAM, HARM, Penguin or Harpoon: briefed
ones are left on the ground. The gun has 510 rounds.

**Cockpit.** Two MFDs either side of a large attitude indicator with the HSI under it and the RWR scope
beside it; the countermeasures panel above, the up-front keypad (T-ILS, STPT, TIME, MARK) under the HUD,
fire handles and caution panel, and a centre stick.

![The A-10C's cockpit](images/cockpit_a10.png)

**Cold start.** With *COLD START* (chapter 1.2) the A-10C stands on the apron with its engines stopped
and everything switched off. You start the APU, then the engines on its air, power up the avionics and
align the EGI yourself: chapter 16.7 takes you through it.

**Best for.** Close air support above all: guns, MANPADS and armour columns. It is the first choice
for CAS missions, and a good escort for insertions.

## 3.4 TORNADO IDS

<img src="images/units/fly_tornado.png" width="480" alt="TORNADO IDS">

In the late 1960s Britain, West Germany, Italy and, for a time, Belgium, the Netherlands and Canada were
all looking for the same aircraft: one that could replace the Starfighters, Buccaneers and Vulcans
of the day, strike deep into Warsaw Pact territory at low level, and do it by night and in bad
weather. They pooled their efforts in a Multi-Role Combat Aircraft program and founded the Panavia
company in 1969 to build it, with the engines from a joint company of Rolls-Royce, MTU and Fiat,
Turbo-Union.

The **Tornado** first flew on 14 August 1974 at Manching in Bavaria. Its wings swept from 25° for
take-off and slow flight to 67° for a dash at over 800 kt down on the deck, and its terrain
following radar let it fly at 200 ft or less over hills, at night, hands off. A navigator in the
back seat ran the navigation and attack system, and thrust reversers let it land on a shortened,
bomb-damaged runway. It entered service in 1980 with the RAF, the Luftwaffe, the German Navy and
the Italian Air Force, and a trinational training unit at RAF Cottesmore taught crews from all
three nations together.

Its first war was the hardest test of the low-level doctrine it was built for. In January 1991
RAF Tornados attacked Iraqi airfields at low level with JP233 runway-cratering dispensers, and
lost aircraft doing it; the crews soon switched to medium altitude and laser-guided bombs. Tornados
went on to fly over Bosnia, Kosovo, Iraq, Libya and Syria. Nearly 1,000 were built; the RAF retired
its last in 2019, while the Luftwaffe flies them on into the 2020s.

| **PANAVIA TORNADO IDS** | |
|---|---|
| *Role* | Low-level strike and interdiction, two crew |
| *Manufacturer* | Panavia (BAe, MBB, Aeritalia), UK / Germany / Italy |
| *First flight* | 14 August 1974 |
| *Wingspan / length / height* | 13.91 m spread, 8.60 m swept / 16.72 m / 5.95 m |
| *Engines* | 2 × Turbo-Union RB199 Mk 103, 43.8 kN dry, 76.8 kN (17,270 lbf) with afterburner each |
| *Maximum take-off weight* | 28,000 kg (61,700 lb) |
| *Maximum speed* | Mach 2.2 at altitude, about 800 kt at low level |
| *Armament* | 2 × 27 mm Mauser BK-27 cannon, stations under the fuselage and the swivelling wing pylons |

**IN THE GAME.** The Tornado IDS is the game's low-level specialist. It reaches about Mach 1.2 low and
past Mach 1.6 high, has afterburners, pulls 7.5 g and approaches at about 130 kt with full flaps. Its
stores are external (+24 EMV): it survives by flying under the radar, not by hiding from it. Below
**150 ft** (100 ft for every other aircraft) ground radars and the Shilka's radar start losing it in the
ground clutter, and lose it more the lower it goes: hold it at 100 ft or less and most ground radars only
find it close in. Fighters and the AWACS look down on it as usual.

**Swing wings.** The wings sweep by themselves: fully forward (25°) for take-off, landing and slow
flight, back to 67° between Mach 0.6 and 0.9, taking six seconds for the full travel. Lowering the flaps
brings them fully forward.

**Terrain following radar (TFR).** Engage the autopilot (**AUTO**, key 7) and the Tornado follows the
terrain at **65 ft**, over hills, buildings, trees and power lines, while still steering to the
waypoint. The TFR looks 20 seconds ahead (at least 3 km), dives at up to 17° and climbs at up to 34°,
allowing for a 1.5 g pull-up. Moving the stick takes it back. The **E-scope** in a housing above the
left MFD shows what the radar sees 0-5 km ahead, from 15° below to 10° above the flight path: the
terrain profile and the steering template over it. Terrain above the template means a climb is
coming. The radar scans with the autopilot off too, so the E-scope warns you when you fly by hand.

**Weapons.** Eight pylons. Sidewinders or AMRAAMs on the wing rails (1, 8); HARMs, Penguins, Mavericks,
Paveways, every bomb, Durandals, fuel tanks or a Sidewinder on the swivelling wing pylons (2, 7); the
same plus the Harpoon, the camera or cargo on the forward shoulder pylons (3, 6); HARMs, Mavericks,
bombs or tanks on the aft shoulder pylons (4, 5). A pylon carries one missile or Paveway, three Mk 82s
on a triple rack, or two of most cluster bombs. 510 rounds for the gun, with heavy strikes.

**Cockpit.** Three MFDs like the F-117A's: the centre one high under the HUD, the left one and the third
(starting on the HSI) on the wings. The up-front controls are those of the F-117A (NAV, AIR, GND, LOCK,
DCLT, NVG, ILS, MENU, VOL, TIME, STPT, ORD) around the DED, with the EMV bar graph and a centre stick.

![The Tornado's cockpit, with the E-scope over the left MFD](images/cockpit_tornado.png)

**Best for.** Interdiction and SEAD (second choice after the F-117A and the F-16C), strike, anti-ship
and reconnaissance at low level.

## 3.5 AV-8B HARRIER II

<img src="images/units/fly_av8b.png" width="480" alt="AV-8B HARRIER II">

In the 1950s the French engineer Michel Wibault had the idea of an engine that could swivel its
thrust, and Bristol Aero Engines and Hawker in Britain built it: the Pegasus, a turbofan whose air
and hot gas leave through four nozzles on the sides of the fuselage that the pilot can turn from
pointing straight back to pointing down and slightly forward. On 21 October 1960 the Hawker P.1127
hovered on the end of a tether. A fighter that needed no runway could hide in a forest clearing
and fly from a car park when the enemy's first strike had cratered every airfield.

The P.1127 became the Kestrel and then the **Harrier**, the first operational vertical/short
take-off and landing (V/STOL) jet, with the RAF in 1969. The US Marine Corps, which wanted an
aircraft that could fly from small ships and roads close to its troops, bought it as the AV-8A.
McDonnell Douglas and British Aerospace then built the **Harrier II** together: a bigger, composite
wing with more fuel and more stations, raised cockpit, and lift improvement devices under the
fuselage that trap the jet's air cushion on landing. The AV-8B flew in November 1981 and joined the
Marines in 1985.

A Harrier pilot has one control no other jet has: the nozzle lever beside the throttle. Nozzles
aft, it flies like a conventional jet. Nozzles down, it hovers on the column of thrust, steered by
small reaction-control jets at the nose, tail and wingtips. In between it can take off in a few
hundred feet, land on a pad, and even turn the nozzles in forward flight to stop dead in the air
("VIFFing"). Harriers fought in the Falklands in 1982 (the Royal Navy's Sea Harriers and the RAF's
GR.3s) and AV-8Bs over Kuwait in 1991, flying from ships and forward strips close behind the front.

| **AV-8B HARRIER II** | |
|---|---|
| *Role* | V/STOL attack aircraft, one pilot |
| *Manufacturer* | McDonnell Douglas / British Aerospace, USA / UK |
| *First flight* | 5 November 1981 (full-scale development aircraft) |
| *Wingspan / length / height* | 9.25 m / 14.12 m / 3.55 m |
| *Engine* | 1 × Rolls-Royce Pegasus F402-RR-408 vectored thrust turbofan, 105 kN (23,500 lbf) |
| *Maximum take-off weight* | 14,100 kg (31,000 lb) after a short take-off run |
| *Maximum speed* | about 585 kt (1,080 km/h) at sea level |
| *Armament* | 25 mm GAU-12 cannon pod, 6 wing stations and a centreline station |

**IN THE GAME.** The AV-8B flies like a subsonic attack jet (about 570 kt low, 8 g, no afterburner)
until you turn the nozzles. It always flies the modern flight model. It takes off with 6,000 of its
7,750 lb of fuel so that it can lift off vertically, and it burns fuel fast in the hover: plan for
short sorties, or take off short with a run. Its stores are external (+24 EMV).

**The nozzles.** The nozzle lever turns the four nozzles from aft (0°) through the **hover stop**,
where the thrust points straight down at the Harrier's nose-up ground attitude, to the **braking stop**
(98.5°), pointing slightly forward.

| Key | Nozzles |
|---|---|
| F | One 10° notch down (held: keep moving, pausing at the hover stop) |
| R | One notch aft |
| Shift F | To the hover stop |
| Shift R | Fully aft |

A joystick axis can be bound to *Nozzles (Harrier)* (chapter 1.4); in VR the nozzle lever is inboard
of the throttle, with a tick every 10° and a firm one at the hover stop. The HUD shows **NOZ** and the
angle. With the nozzles down the reaction controls take over from the wings as the airspeed falls;
released, the stick holds the attitude. Below 40 kt with the nozzles past 20° the HUD switches to hover
symbology: the pitch ladder centres on the boresight and a drift vector shows where you are sliding.

**Vertical take-off.** Nozzles to the hover stop (Shift F), full power, and the Harrier lifts off at
about 90 % thrust. Climb clear of obstacles, then ease the nozzles aft notch by notch (R) as the speed
builds and the wings take over.

**Short take-off.** Nozzles aft, full power; after a short run, a few notches down rotates you into
the air with less fuel burnt than a vertical take-off. A carrier's catapults are not for it: it takes
off short from the deck.

**Vertical landing.** Slow down with the nozzles at the braking stop if you are fast, arrive over the
spot below 50 kt, nozzles at the hover stop, and settle with the throttle. Under 50 kt any flat spot
counts as a landing, like a helicopter's: a road, a field, a carrier deck (the wires are for the
other jets, not the Harrier).

**Weapons.** Nine stations: Sidewinders or AGM-122 Sidearms on the rails (1, 9); Sidewinders,
Sidearms, Mavericks, Paveways and bombs (no Durandal) outboard (2, 8); Mavericks, every bomb and fuel tanks on the intermediate pylons
(3, 7); the same plus the Harpoon inboard (4, 6); the camera, a tank or cargo on the centreline (5).
No AMRAAM, HARM or Penguin. The gun pod in the game has 510 rounds.

**Cockpit.** The AV-8B Night Attack's: two MFDs either side of the up-front controller (scratchpad,
COMM windows and the option display: DCLT, NVG, MENU, VOL), MASTER CAUTION and MASTER WARNING lights,
the engine panel with the **nozzle angle needle**, the flap switch (CRUISE / AUTO / **STOL**, the flaps
key) and a fuel panel with BINGO.

![The AV-8B's cockpit](images/cockpit_av8b.png)

**Cold start.** With *COLD START* (chapter 1.2) the Harrier stands on the apron with its engine
stopped and everything off. You start the Pegasus on the gas turbine starter and align the INS
yourself: chapter 16.8 takes you through it.

**Best for.** Close air support (second choice after the A-10C) and escort, from bases close to the
front, or from a carrier.

## 3.6 UH-60 BLACK HAWK

<img src="images/units/fly_uh60.png" width="480" alt="UH-60 BLACK HAWK">

Vietnam was the helicopter's war. The Bell UH-1 "Huey" carried the US Army's troops into battle and
out of it, carried the wounded to hospitals within the hour, and was shot down in its thousands.
The Army learned what it wanted next: a helicopter that carried a full infantry squad, could fly
on one engine, take hits from small arms and crash survivably, and fit into a C-130 transport.

The Utility Tactical Transport Aircraft System (UTTAS) competition was won by Sikorsky's YUH-60A
over Boeing Vertol's YUH-61A in December 1976. The **Black Hawk** has two General Electric T700
turboshafts, a four-bladed main rotor with titanium spars, a tail rotor canted 20° to add lift, and
armoured, crashworthy seats and fuel tanks. It entered service in 1979 and first went to war in
Grenada in 1983. Over Mogadishu in 1993, two Black Hawks downed by rocket-propelled grenades became
the subject of a book and a film.

More than 5,000 have been built in dozens of versions: troop transport, medical evacuation, combat
search and rescue (CSAR) that goes deep into enemy territory for downed aircrews, special
operations, and the US Navy's Seahawk. A Black Hawk can carry eleven fully equipped soldiers, or a
howitzer or a vehicle on its cargo hook.

| **UH-60 BLACK HAWK** | |
|---|---|
| *Role* | Utility and assault helicopter, two pilots and crew chiefs |
| *Manufacturer* | Sikorsky, USA |
| *First flight* | 17 October 1974 (YUH-60A) |
| *Rotor diameter / length / height* | 16.36 m / 19.76 m (rotors turning) / 5.13 m |
| *Engines* | 2 × General Electric T700-GE-701C, 1,410 kW (1,890 shp) each |
| *Maximum take-off weight* | 10,000 kg (22,000 lb) |
| *Maximum speed* | about 160 kt (295 km/h) |
| *Payload* | 11 troops, or 4,000 kg (9,000 lb) on the cargo hook |

**IN THE GAME.** The Black Hawk is unarmed: no stores, no gun. What it has is the job nobody else can
do. Flown with the helicopter flight model (the throttle keys move the collective), it reaches about
140-190 kt in level flight depending on its weight and the air, has fixed wheels (the gear key does
nothing) and no ejection seat.

- **Insertion.** Land within 1.5 km of a place's airfield (or its city) and stay on the ground for 15
  seconds: the troops are out, and the place is yours (chapter 9.6). In a single mission the UH-60's
  targets become insertions.
- **CSAR.** Land beside a downed pilot, wait 30 seconds for the pilot to board, and bring them home
  to a friendly base (chapter 9.9).
- **Sling loads.** Hover over a cargo crate (below 50 ft, slower than 15 kt, within 8 m) to hook it,
  fly it to a new air defence site and set it down by its helipad (chapter 9.14). Hover over an air
  defence unit to resupply it.

**AUTO** in a helicopter holds altitude and speed (at least 80 kt) and steers to the waypoint; moving the
cyclic or the collective disengages it.

**On the keyboard** a helicopter flies the simple way, so taps never add up. The arrow keys tilt it while
they are held (left and right bank it, up and down pitch it to speed up or slow down). Let go and it rolls
level, holds the speed it has, and below a few knots stops and hovers on the spot. **Q** / **E** turn the nose
and stop it when released; nobody has to hold pedal against the torque. The throttle keys (`=` / `-`) climb
and descend, slowing the descent near the ground for a soft touchdown. Let go and it holds the altitude; on
the ground the collective goes down. Moving a joystick, gamepad stick or VR stick hands the helicopter back
to the full flight model (the next arrow key press brings the keyboard flying back), and a throttle lever
always sets the collective itself.

**Cockpit.** The MH-60R's glass cockpit: four large MFDs (a pair in front of each seat), the up-front caps and the
countermeasures and cautions on the centre console. No HUD: the helmet display shows speed, altitude and the
sight (the **HMD** cap under the MFDs steps it through on, auto and off).

![The UH-60's cockpit](images/cockpit_uh60.png)

**Best for.** In a campaign it is the only aircraft for INSERTION, flies LOGISTICS and RESUPPLY
(as does the CH-47), is the first choice for CSAR, and flies nothing else.

## 3.7 AH-1Z VIPER

<img src="images/units/fly_ah1z.png" width="480" alt="AH-1Z VIPER">

The first attack helicopter was improvised. In 1965 Bell took the engine, transmission and rotor of
its UH-1 Huey, put a slim fuselage under them with a gunner in front and the pilot above and
behind, and added a chin turret and stub wings for rockets. The **AH-1 Cobra** flew that September
and was in action over Vietnam two years later. It was half the width of a Huey, much faster, and
much harder to hit.

The US Army replaced its Cobras with the AH-64 Apache. The Marine Corps, which flies its helicopters
from ships, kept the narrow Cobra, gave it two engines (the AH-1J SeaCobra and AH-1W SuperCobra) and
in 1996 began the H-1 upgrade program, which rebuilt it almost from the ground up. The **AH-1Z Viper**
first flew on 7 December 2000 and entered service in 2011. It has a four-bladed, bearingless
composite rotor, new engines, a glass cockpit shared with the UH-1Y utility helicopter, and a
Target Sight System that finds and lasers targets from far beyond the range of the guns below.

The Viper's crew wears helmet-mounted displays that put the flight and targeting symbols on the visor
wherever they look; its three-barrel 20 mm turret gun follows the gunner's eyes. It carries up to 16
Hellfire missiles and, on its wingtips, a pair of Sidewinders for self-defence against helicopters
and slow aircraft.

| **AH-1Z VIPER** | |
|---|---|
| *Role* | Attack helicopter, two crew |
| *Manufacturer* | Bell, USA |
| *First flight* | 7 December 2000 |
| *Rotor diameter / length / height* | 14.6 m / 17.8 m / 4.4 m |
| *Engines* | 2 × General Electric T700-GE-401C, 1,340 kW (1,800 shp) each |
| *Maximum take-off weight* | 8,400 kg (18,500 lb) |
| *Maximum speed* | about 220 kt (410 km/h) in a dive, 160 kt cruise |
| *Armament* | 20 mm M197 turret gun, 16 Hellfire, 2 AIM-9 Sidewinder, rockets |

**IN THE GAME.** The Viper tops out near 180 kt in level flight, sits on skids and is armed for the
job: a **turret gun** (510 rounds), **16 Hellfires** on the stub wings (four on each of the inner
stations) and a **Sidewinder** on each wingtip, a full load every time. Its stores are external.
On the LOADOUT page the wingtips can take an **AGM-122 Sidearm** instead, a Sidewinder that homes
on radars (6.4).

Its **helmet-mounted display** (chapter 5.4) puts the symbology wherever you look, and the targeting pod
and turret follow your eyes: fire a Hellfire without a lock and it goes where you are looking. The
turret is two entries in the weapon cycle: **GUN HMS** (the turret follows the helmet) and **GUN TGP**
(it follows the pod).

**Cockpit.** The UH-60's panel, narrowed: two MFDs, the up-front caps, no gear lights.

![The AH-1Z's cockpit](images/cockpit_ah1z.png)

**Best for.** Escorting insertions (first choice), close air support against guns, MANPADS and armour,
and intercepting enemy helicopters.

## 3.8 RAH-66 COMANCHE

<img src="images/units/fly_rah66.png" width="480" alt="RAH-66 COMANCHE">

In the early 1980s the US Army began its Light Helicopter Experimental (LHX) program to replace its
thousands of Vietnam-era scout and light attack helicopters with one advanced design. The program
shrank as the Cold War ended, until it was a single aircraft: an armed reconnaissance helicopter
that would scout ahead of the Apaches and find the enemy before the enemy found it.

The Boeing-Sikorsky team won in 1991 with what became the **RAH-66 Comanche**, the first helicopter
designed for stealth. Its fuselage was made of faceted composite panels; its five-bladed main rotor
had a bearingless hub hidden under a fairing; its tail rotor was buried in a shrouded fan; its
gun swung back into a fairing when not in use; and its missiles rode inside, on bay doors that
opened only to fire. The engines' exhaust was mixed with cool air and spread along the tail boom
to cut the infrared signature. Its radar cross section was said to be several hundred times smaller than
the Apache's.

The first Comanche flew on 4 January 1996. Two prototypes were built and flew for eight years of
tests. But the program was expensive, the Army's priorities had moved to the wars in Afghanistan
and Iraq and to drones, and in February 2004 it was cancelled after nearly $7 billion had been
spent. One of the prototypes is on display at the US Army Aviation Museum in Alabama.

| **RAH-66 COMANCHE** | |
|---|---|
| *Role* | Stealth armed reconnaissance helicopter, two crew |
| *Manufacturer* | Boeing / Sikorsky, USA |
| *First flight* | 4 January 1996 |
| *Rotor diameter / length / height* | 11.90 m / 14.28 m / 3.39 m |
| *Engines* | 2 × LHTEC T800-LHT-801, 1,165 kW (1,563 shp) each |
| *Maximum take-off weight* | 7,900 kg (17,400 lb) |
| *Maximum speed* | about 175 kt (324 km/h) |
| *Armament* | 20 mm XM301 turret gun; on each internal bay door 3 Hellfire or 6 Stinger |

**IN THE GAME.** The Comanche is the stealthy helicopter. Its signature depends on its speed: radars
barely see it hovering or creeping along (a thirty-second of the F-117A's detection score), and it
grows steadily until at 180 kt and above it is as visible as an F-117A. Its EMV from height, speed and
bank is about a third of the normal value in the hover. Open bay doors, the gear and the ECM jammer
count in full. Slow down near the radars.

**The bays.** Its weapons ride inside, on the two bay doors: **three Hellfires, six Stingers or an
AGM-122 Sidearm per door** (the default is Hellfires in both; the Sidearm, 6.4, is longer than the
door and shows past both its ends when it opens). Press fire and the doors open, the weapon leaves as soon as
they are open, and they close by themselves four seconds after the last shot. BAY (8) works by hand
too. The **FIM-92 Stinger** is a very short range infrared missile (1-6 km, farther head-on), aimed like
the Sidewinder, by helmet or HUD.

**Flight.** Retractable gear (the gear key works), level speed up to about 195 kt, slower in roll and
pitch than the AH-1Z but just as quick on the pedals.

**Sights.** The AH-1Z's: the full helmet display, the pod and the turret gun (510 rounds, heavy strikes)
following your eyes, GUN HMS and GUN TGP.

**Cockpit.** Two large MFDs side by side and two portrait **MPDs**. The left MPD is a threat scope: the
radars around you at their range and bearing, their missile envelopes, your own radar return as a
bloom with a dashed ring where they can't see you, a 30-second strip chart, and a warning, caution and
advisory list that flashes until you press master caution. The right MPD is the engine page. Keys: LDG
GEAR, PARK BRAKE, NAV / A-A / A-G, ECM, IRJ, **LASE** (designate); on the pedestal the standby attitude
screen, CHAFF, FLARE, DECOY, DCLT, NVG, MENU, VOL, TIME and AUTO.

![The RAH-66's cockpit](images/cockpit_rah66.png)

**Two seats.** The pilot sits in front; the rear cockpit is the **copilot/gunner's**, its panel on the
back of the pilot's seat. There is no TEDAC: the gunner has two enlarged MFDs side by side (with the
two MPDs outboard of them and the pilot's keys and pedestal), and no HUD, only his helmet display.

- **Changing seats.** In flight, the in-flight menu's **GUNNER'S SEAT** entry moves you to the rear
  seat (`--seat gunner[@seconds]` from the command line), the AI flying as in the AH-64 (chapter
  3.14): it keeps the auto-hover or the autopilot, else hovers below 30 kt or takes up the autopilot.
  The **PILOT'S SEAT** entry takes you back.
- **In the gunner's seat** the stick slews the targeting pod (as do the slew keys); its picture is on
  your right MFD, the sensor of interest. The turret gun follows the pod, not your eyes.

**A second player as gunner.** In a campaign another player can crew your Comanche from the
**FLIGHTS** tab (*JOIN AS GUNNER*), as in the AH-64. His pod replaces yours, so your Hellfires go to his
laser spot. His trigger fires the turret gun along his pod, his weapon key steps through the gun and
the kinds of missiles left, and his release opens the bay doors and fires the missile he selected;
your own trigger and release still work too. If you leave the aircraft or lose your connection, it
goes on with him in the rear seat and the AI flying. The sortie's kills count for the crew.

**Best for.** Escort (second choice), CAS and intercepting helicopters, and anything that means
sneaking up on an air defence site at walking pace.

## 3.9 OH-58D KIOWA WARRIOR

<img src="images/units/fly_oh58.png" width="480" alt="OH-58D KIOWA WARRIOR">

The Bell OH-58 Kiowa began as the military version of the Bell 206 JetRanger, the US Army's light
observation helicopter from 1969: a scout that flew ahead of the gunships in Vietnam, found the
enemy and called in the fire. By the end of the 1970s the Army wanted a scout that could see by
night and in bad weather, and stay hidden while it looked.

Bell won the Army Helicopter Improvement Program (AHIP) in 1981 with the **OH-58D**: a more
powerful engine, a four-bladed rotor and, on top of the mast, a ball the size of a beach ball. The
**mast-mounted sight** holds a television camera, a thermal imager and a laser designator above the
rotor, so the helicopter can hover behind a ridge or a tree line with only the ball showing and
find targets for others. The first one flew on 6 October 1983. Armed OH-58Ds escorted tankers
in the Persian Gulf in 1987-88, and the **Kiowa Warrior**, with weapons pylons on both sides, became
the standard version. It flew in the Gulf War, the Balkans, Afghanistan and Iraq, and was retired
in 2017.

| **OH-58D KIOWA WARRIOR** | |
|---|---|
| *Role* | Armed reconnaissance helicopter, two pilots |
| *Manufacturer* | Bell Helicopter, USA |
| *First flight* | 6 October 1983 |
| *Rotor diameter / length / height* | 10.67 m / 12.85 m (rotors turning) / 3.93 m (top of the sight) |
| *Engine* | 1 × Rolls-Royce (Allison) T703-AD-700, 485 kW (650 shp) |
| *Maximum take-off weight* | 2,495 kg (5,500 lb) |
| *Maximum speed* | about 125 kt (232 km/h) |
| *Armament* | Two universal weapons pylons: 2 Hellfire, 2 Stinger, rockets or a .50 cal machine gun pod each |

**IN THE GAME.** The Kiowa Warrior is the small, quick helicopter: quicker than the AH-1Z on the
cyclic and the pedals and answering the collective sooner, but draggier with its sight and pylons,
so the level speed tops out near 130 kt. It carries 750 lb of fuel and has skids, so the gear key
does nothing.

**The pylons.** One on each side, each with **two Hellfires**, **two Stingers** or an **M3P .50 cal
machine gun pod** (500 rounds), or nothing (the default is Hellfires on the left and a gun pod on
the right; change them on the LOADOUT page). The pods are its gun: they fire along the nose, so aim
with the helicopter; with the gun selected the helmet display shows the pipper. The outer missile
goes first, and the model shows what is left.

**Sights.** The targeting pod is the **mast-mounted sight**: always working, looking from above the
rotor, slaved to the lock or to your eyes like an attack helicopter's (chapter 5.2). Hide low behind
a hill with only the sight above it, lock, and fire Hellfires over the crest. The full helmet display
(chapter 5.4) shows where the sight is looking.

**Cockpit.** One wide panel across both seats (the pilot in the right one) under a low glareshield,
with no HUD (the helmet display shows the symbology): a pair of MFDs in front of each seat either
side of the centre column with the standby instruments, the engine gauges and the fuel readouts,
the CDU and the caution and countermeasure panels on the console between the seats. All four MFDs
work; your own pair are your left and right MFDs, the other seat's pair your third and fourth.

![The OH-58D's cockpit](images/cockpit_oh58.png)

**Two seats.** The left seat is the **copilot/gunner's**, with its own pair of MFDs.

- **Changing seats.** In flight, the in-flight menu's **GUNNER'S SEAT** entry moves you to the left
  seat (`--seat gunner[@seconds]` from the command line), the AI flying as in the AH-64 (chapter
  3.14): it keeps the auto-hover or the autopilot, else hovers below 30 kt or takes up the autopilot.
  The **PILOT'S SEAT** entry takes you back.
- **In the gunner's seat** the stick slews the mast-mounted sight (as do the slew keys); its picture
  is on your right MFD, the sensor of interest.

**A second player as gunner.** In a campaign another player can crew your Kiowa Warrior from the
**FLIGHTS** tab (*JOIN AS GUNNER*), as in the AH-64. His mast sight replaces yours, so your Hellfires
go to his laser spot. His weapon key steps through the kinds of missiles left and his release fires
the one he selected. The gun pods stay yours: they fire along the nose, so his trigger does not fire
them. If you leave the aircraft or lose your connection, it goes on with him in the left seat and
the AI flying. The sortie's kills count for the crew.

**Best for.** CAS, ESCORT and INTERCEPT against helicopters close to the front, and finding targets
from behind cover.

## 3.10 CH-47F CHINOOK

<img src="images/units/fly_ch47.png" width="480" alt="CH-47F CHINOOK">

In 1956 the US Army asked for a turbine-powered helicopter that could lift a howitzer, a truck or
a platoon. Frank Piasecki's company, by then Vertol and later part of Boeing, had built tandem-rotor
helicopters since the 1940s: two rotors, one at each end of a long fuselage and turning opposite
ways, so neither needs a tail rotor to hold its torque and all the engine power goes into lift. The
YCH-47A first flew on 21 September 1961, and the **Chinook** entered service the next year.

In Vietnam Chinooks carried artillery to mountaintop fire bases, moved whole battalions and
recovered more than 11,000 downed aircraft on their cargo hooks. In the Falklands in 1982 a single
RAF Chinook, "Bravo November", the only one left after the *Atlantic Conveyor* was sunk, carried
troops, guns and casualties for weeks, once with 81 soldiers aboard. Rebuilt again and again, the
Chinook is still in front-line service more than sixty years after its first flight; the
**CH-47F**, from 2007, has a glass cockpit with digital displays and a digital flight control
system that holds the hover by itself.

| **CH-47F CHINOOK** | |
|---|---|
| *Role* | Heavy-lift cargo helicopter, two pilots and a flight engineer |
| *Manufacturer* | Boeing (Vertol), USA |
| *First flight* | 21 September 1961 (YCH-47A) |
| *Rotor diameter / length / height* | 18.29 m (each) / 30.14 m (rotors turning) / 5.68 m |
| *Engines* | 2 × Honeywell T55-GA-714A, 3,529 kW (4,733 shp) each |
| *Maximum take-off weight* | 22,680 kg (50,000 lb) |
| *Maximum speed* | about 170 kt (315 km/h) |
| *Payload* | 33-55 troops, or up to about 12,000 kg (26,000 lb) on the cargo hooks |

**IN THE GAME.** The Chinook is the cargo helicopter: unarmed, no stores, no gun. Flown with the
helicopter flight model, it feels different from every other helicopter in the game:

- **No torque.** Its two three-bladed rotors turn opposite ways and cancel each other's torque:
  raising or lowering the collective does not swing the nose, so the pedals stay where they are.
  The pedals yaw it by tilting the rotors apart, the cyclic pitches it by moving lift from one rotor
  to the other.
- **Heavy.** Slower in roll and yaw than the UH-60, slow to change its rotor speed, and with ground
  effect reaching higher under its wide rotors (about 60 ft). Plan a hover early.
- **Fast.** The level speed tops out near 165 kt. It carries 6,800 lb of fuel, and its two big
  turbines burn a lot of it.
- Fixed wheels (the gear key does nothing) and no ejection seat.

**Sling loads.** In a campaign the Chinook flies **LOGISTICS** and **RESUPPLY**, the same way as
the UH-60: hover over a crate to hook it and set it down by a new site's helipad, or hover at an air
defence unit to resupply it (chapter 9.14). It flies no insertions, no rescues and no combat
missions. In a single mission it flies the UH-60's insertions.

**Cockpit.** Two seats, the pilot in the right one. In front of the pilot two MFDs; in the middle
of the panel a larger display with the **engine page** (the RAH-66's: rotor speed, both engines'
torque, temperatures, oil, fuel and fuel flow, chapter 3.8); the copilot's two MFDs stay dark.
Left of the left MFD, over the engine gauges, the F-16's round RWR scope (chapter 3.2) shows the
radars painting you; fixed wheels and no weapons mean no gear lights, gear handle, FLAPS or BAY,
and there is no EMV bar graph. The
panel is low and cut away under the MFDs: below it, on both sides of the pedals, the big chin
windows look down at the ground, the best view of a hook load in the game. Eyebrow windows above
the windshield show the sky in a turn.

![The CH-47's cockpit](images/cockpit_ch47.png)

**Best for.** LOGISTICS and RESUPPLY, and nothing else.

## 3.11 F-22A RAPTOR

<img src="images/units/fly_f22.png" width="480" alt="F-22A RAPTOR">

In 1981, with the Soviet Union fielding the MiG-29 and the Su-27 and the F-117A still a secret,
the US Air Force began looking for the fighter that would replace the F-15: the Advanced Tactical
Fighter. It was to combine what had always been traded off against each other: stealth, speed
without the afterburner ("supercruise"), the agility of a dogfighter and an avionics suite that
fused everything its sensors saw into one picture. Two teams each built two prototypes: Lockheed,
Boeing and General Dynamics the YF-22, Northrop and McDonnell Douglas the YF-23. The YF-22 first
flew on 29 September 1990; in April 1991 it won the fly-off, helped by thrust-vectoring nozzles
that let it point its nose at a speed where others would stall.

The production **F-22A Raptor** first flew on 7 September 1997 and entered service in December
2005. Its weapons ride inside: AMRAAMs and bombs in the main bay under the fuselage, a Sidewinder
in each side bay on the intakes' flanks, the doors snapping open only for the moment of the
launch. The end of the Cold War and its cost cut the order from 750 to 187; the last one was
delivered in 2012, and Congress never allowed it to be exported. Its first combat came in
September 2014, dropping bombs in Syria; in February 2023 an F-22 shot down a Chinese balloon off
South Carolina with a Sidewinder from 58,000 ft.

| **F-22A RAPTOR** | |
|---|---|
| *Role* | Air superiority fighter with a strike role, one pilot |
| *Manufacturer* | Lockheed Martin and Boeing, USA |
| *First flight* | 29 September 1990 (YF-22); 7 September 1997 (F-22A) |
| *Wingspan / length / height* | 13.56 m / 18.92 m / 5.08 m |
| *Engines* | 2 × Pratt & Whitney F119-PW-100, about 156 kN (35,000 lbf) each with afterburner |
| *Maximum take-off weight* | 38,000 kg (83,500 lb) |
| *Maximum speed* | Mach 2.25; supercruise above Mach 1.5 |
| *Armament* | 20 mm M61A2 cannon, 6 AIM-120 and 2 AIM-9 inside, or 2 GBU-32 and 2 AIM-120 |

**IN THE GAME.** The F-22A is the stealth fighter: the F-16C's agility (9 g, the same roll rate)
with an airframe the radars barely see.

- **Supercruise.** About Mach 1.55 at 36,000 ft without the afterburner, Mach 1.95 with it; on
  the deck about 700 kt dry, over 860 kt in afterburner. It carries 18,000 lb of fuel (bingo
  3,000), and the afterburner drinks it fast.
- **Stealth.** In a campaign its radar return is less than 40% of a usual fighter's, smaller even
  than the F-117A's; in single missions about 60%. Like the F-117A and the RAH-66 it has a
  faceted airframe whose return depends on the angle a radar sees it from: it spikes with the bay
  doors open, the gear down or the belly turned towards a radar (chapter 7.4). Its **RCS** MFD
  page shows the shape the radars see.
- **Radar.** It has the A-A radar (**FCR**) and the ground map (**GM**) on the left MFD's bottom
  row (chapter 5.5). With the radar in standby the F-22A emits nothing and sees only what the
  datalink tells it.
- **No helmet sight** and no RWR scope: the HARM format shows the radars painting you.
- It flies with either flight model.

**Weapons.** Four bays. A Sidewinder in each side bay (LS, RS), and one store in each half of the
main bay (L, R), which may be any air-to-air or air-to-ground store, Hellfires and the CBU-105
included: two
AMRAAMs for a fighter sweep, two GBU-12s or two Mavericks for a strike. Open the bay doors (key 8)
only for the launch: with them open, its return is no longer small. The M61 cannon sits above the
right intake.

**Cockpit.** The F-22A has its own cockpit, after the real one: a side stick on the right console,
the throttles on the left, and four displays.

* **Up-front controller** under the HUD: the scratchpad (the DED's data) over three rows of keys
  (the HUD modes, LOCK, DCLT, NVG; ILS, MENU, VOL, TIME, STPT, ORD; COM1, COM2, IFF, LIST, the
  autopilot, ENTR). Left of it the small up-front display with the warnings, right of it the
  square standby attitude display.
* **The MFDs.** The large primary MFD in the middle (the right MFD), the left MFD and the third one
  (the HSI to start with) either side of it, and the fourth display between the knees (the
  engine page to start with). Pressing a display's lit bottom button opens the format menu: any
  format on any display.
* **Over the left MFD** the master caution, STALL and threat lights, the master arm and the bay
  doors; **over the right one** the fire, engine, flight control and caution lights.
* **Under the left MFD** the gear lights and handle, FLAPS and BRAKE, the standby airspeed
  indicator and altimeter between the AOA and vertical velocity tapes; **under the right one**
  the fuel and thrust readouts, the EMV gauge, the countermeasures and the jammers.

![The F-22A's cockpit](images/cockpit_f22.png)

**Best for.** Everything a fighter does, unseen: CAP, DEFEND, AWACS hunts and intercepts, fighter
sweeps ahead of a strike, and SEAD or strikes with two stores in the main bay. In a campaign it
flies RECON, STRIKE, ANTI-SHIP, INTERDICT, SEAD, CAP, DEFEND, AWACS, INTERCEPT and ESCORT.

## 3.12 C-5M GALAXY

<img src="images/units/fly_c5.png" width="480" alt="C-5M GALAXY">

In 1964 the US Air Force asked for a transport that could carry anything the Army owned, tanks
included, across an ocean in one hop. Boeing, Douglas and Lockheed competed for the CX-HLS
("Cargo Experimental - Heavy Logistics System"). Lockheed won the airframe, General Electric the
engines; Boeing's losing design went on to become the 747. The **C-5A Galaxy** first flew on
30 June 1968, and for years it was the largest aircraft in the world. Its whole nose swings up
and its tail opens on a ramp, so vehicles drive straight through the hold; its landing gear
"kneels" to bring the floor down to the height of a truck bed.

In October 1973, during Operation Nickel Grass, C-5s flew tanks, howitzers and helicopters to
Israel when the Yom Kippur war had all but emptied its arsenal. A year later a C-5A dropped a
Minuteman ICBM from its open ramp over the Pacific and the missile lit its motor under its
parachutes, to show that one could be launched from the air. C-5s carried much of the build-up
for Desert Shield and have flown in every American war and relief operation since. The
**C-5M Super Galaxy**, rebuilt from 2009, has new General Electric engines, a glass cockpit and
much better climb on a hot day.

| **C-5M SUPER GALAXY** | |
|---|---|
| *Role* | Strategic airlifter, crew of seven |
| *Manufacturer* | Lockheed, USA |
| *First flight* | 30 June 1968 (C-5A); 19 June 2006 (C-5M) |
| *Wingspan / length / height* | 67.89 m / 75.31 m / 19.84 m |
| *Engines* | 4 × General Electric F138-GE-100 (CF6-80C2), 228 kN (51,250 lbf) each |
| *Maximum take-off weight* | 381,000 kg (840,000 lb) |
| *Maximum speed* | about Mach 0.79 |
| *Payload* | about 127,000 kg (281,000 lb): two M1 tanks, or six helicopters |

**IN THE GAME.** The C-5 is the cargo jet: unarmed, no gun, no stores, only its hold. It flies
only with the modern flight model.

- **Heavy.** 150,000 lb of fuel (bingo 25,000), slow to roll and slow to rotate. Plan turns
  and the flare early; the controls answer late and keep going once they do.
- **Long take-off.** Full throttle and flaps down (key 9): it lifts off at 115 to 130 kt after
  2,500 to 3,000 ft of runway. Let it run off the end and you are on the grass.
- **Seen from far away.** Its radar return is two and a half times a fighter's: the long-range
  SAMs can fire at it from well over 100 km. Stay away from the SAM sites and low over hostile
  ground (chapter 7.8).
- Mach 0.79 (about 470 kt) at 30,000 ft. It stalls at about 165 kt clean, 115 kt with the flaps:
  keep them down for the approach and the drop.

**Cockpit.** The pilot sits in the left seat with the **yoke** in front of the knees, a control
column from the floor with a wheel on top, and the four **throttles** on the pedestal to the right.
Ahead of the pilot two MFDs (the HSD and the HSI to start with); between the seats two more (the
**cargo page** and the 4-engine **ENG page**). Left of the centre MFDs, the small warnings display,
with the **RAMP** and **DROP** buttons above it; right of them the standby instruments and the
gear lights, FLAPS and BRAKE. The autopilot and HUD mode keys sit on the glare shield, the CDU
and the countermeasures on the pedestal behind the throttles. The copilot's displays stay dark.

![The C-5's cockpit](images/cockpit_c5.png)

**The yoke in VR.** The yoke works like the real one, not like a stick. The *left* hand flies it
and the *right* hand takes the throttles (the reverse of every other aircraft in the game, because
the throttles are on your right):

- **Take the wheel** by squeezing the grip anywhere near it: its horns stand out on either side.
- **Pull or push the hand** to swing the column aft and forward: back is nose up. It moves with
  your hand, about 12 cm either way to full deflection.
- **Turn the wheel** to bank: twist the controller as if you were turning a steering wheel, or move
  the hand sideways. Both add up.
- **Both hands.** Reach the right hand to the wheel's right horn instead of the throttles (it
  takes whichever is nearer) and fly with both hands: the yoke follows their average, the way you
  would hold a real one. Let go with either hand and the other one carries on from where the two
  had it, without a jump.
- The yoke has **no rudder**: twisting it turns the wheel. Use the rudder pedals, the gamepad's
  right stick or the keys if you need the rudder.
- The **stall buffet** shakes whichever hand is on the wheel.

The controllers' buttons keep their usual mapping (chapter 1.4). The right trigger fires (in the
C-5: drops a pallet) while the right hand holds the throttles or the right horn, and the left
trigger holds the wheel brakes. The RAMP and DROP buttons, like every other button in the cockpit,
can also be pressed with a fingertip.

**Cargo drop operations.** In single missions and the career the C-5 flies an **airlift** (chapter
8.1): it takes off from a land base with four supply pallets in the hold, drops them to friendly
troops at the drop zone and lands at the friendly airfield nearest them, which ends the mission.
About two in three airlifts go to troops well behind the lines, on a route away from the enemy's
SAMs and airfields, and are left alone. The others go to troops near the front, with two fighters
as escort that stay 2 km off your wing and engage enemy aircraft within 25 km of the drop zone.

The **CGO** (cargo) page shows the hold from the left side, the pallets on its floor and the aft
ramp at its angle:

![The cargo page: ramp up, green light, ramp lowering, red light; below, a pallet sliding out over the ramp and falling under its chute](images/mfd_cgo.png)

| Shown | Meaning |
|---|---|
| **RAMP UP** (green) | The ramp is shut. |
| **RAMP LOWERING** / **RAMP RAISING** (amber) | The ramp is moving, with how far it has gone. It takes 8 seconds. |
| **RAMP DOWN** (cyan) | Open for the drop. Pallets only leave with the ramp down. |
| **PLT 4/4** | Pallets left in the hold, of four. An empty place is dotted. |
| **DZ 4.0 KM** | Ground range to the drop zone. *NO DROP ZONE* when there is none left to drop to. |
| **REL 0:30** | Time to the release point: when a pallet released then lands on the zone. *REL PAST* once you are beyond it. |
| **DFT 80R** | Drift: how far (m) right or left of the zone a pallet released now would land. |
| **GREEN LIGHT** | The jump light: the ramp is down, and a pallet released now lands in the zone. It blinks. |
| **RED LIGHT** | Not yet (or no longer): the pallets would land outside the zone. |
| **TOF** | A pallet's time of fall (s) from your height. |

On a campaign cargo run the page shows where the cargo goes (*FOR* the base) and the load,
instead of the drop zone.

The **HUD** shows the drop in every mode (its mode reads *DROP*): the drop zone's diamond with
its range, the steering line through it, the release cue sliding down the line towards the flight
path marker, and a ring with a cross where a pallet released now would land. Above the marker, the
jump light: *RAMP UP* blinking from 30 seconds before the release point while the ramp is still
up, *RAMP MOVING*, then *GREEN LIGHT*, and *DROP* flashing at the release point itself. Lower
right are the pallets left, the zone's range, the time to release and the time of fall.

![A C-5 over the fields on its way to the drop zone](images/c5_airdrop.png)

To make a drop:

1. Fly towards the drop zone (the first steerpoint after take-off). Bring a cargo page up on one
   of the MFDs; it starts on the right centre one.
2. Slow down to a comfortable speed and hold your height steady: about 1,000 to 1,500 ft above the
   ground and 200 to 250 kt. The lower and slower, the shorter the fall and the less the pallets
   drift.
3. A minute or so out, lower the ramp: **RAMP** on the cargo page (its top left button) or on the
   panel, or the **bay doors** key (**8**, gamepad West). The HUD warns *RAMP UP* if you leave it late.
4. Steer to put the steering line through the flight path marker. Keep the impact ring moving up
   the line onto the diamond, and fly the release cue down to the marker.
5. On **GREEN LIGHT** (or when *DROP* flashes), release: **DROP**, the **fire** key (**Enter**) or
   the right VR trigger. Each press sends one pallet aft along the floor and out over the ramp's
   end; its chute opens behind you. *Equipment Delivered* means it landed within 4 km of the drop
   zone's beacon and the primary objective is done; *Bad Drop* means it missed.
6. Raise the ramp and fly on to the airfield to land. Stop on its runway to deliver the rest of
   the cargo (the secondary objective). There is no time limit.

With four pallets you have three more tries after a bad drop. A pallet dropped with the ramp up
does not leave: *Ramp closed*.

**In a campaign** the C-5 flies **AIRLIFT** missions (chapter 9.4): a cargo flight waiting at
your production base for an airbase out of munitions (chapter 9.14). Take off with the load, fly
it to the base and stop on its runway to unload. The enemy hunts you as it would hunt the AI's
cargo flight, and a base near the front sends its two escort fighters along with you. If you
abort the sortie, the run goes back to an AI C-5; if you are shot down, the load is lost.
The C-5 flies nothing else in a campaign, and no other aircraft flies an airlift.

**Best for.** AIRLIFT. Nothing else.

## 3.13 AC-130 SPECTRE

<img src="images/units/fly_ac130.png" width="480" alt="AC-130 SPECTRE">

In Vietnam the US Air Force wanted aircraft that could find and destroy the trucks moving down the
Ho Chi Minh Trail at night. The answer was an old idea: guns that fire sideways out of a transport
while it circles the target, the pilot aiming by banking the aircraft. After the AC-47 "Spooky"
proved it, a C-130A was fitted in 1967 with four 7.62 mm miniguns, four 20 mm cannon, a night
sight and a searchlight. The **AC-130 Spectre** went to war that autumn and destroyed more trucks
on the trail than any other aircraft. Later versions swapped the small guns for a **40 mm Bofors**
and, from 1972, a **105 mm howitzer** firing out of the left side behind the wing.

The AC-130H flew in Grenada, Panama, the Gulf War and the Balkans; the AC-130U "Spooky II" of
1995 added a 25 mm Gatling gun, a pressurised cabin and better sensors. Gunships fly at night, in
a slow left-hand orbit high over the target (the "pylon turn"): the pilot keeps the target in a
sight on the left window while the sensor operators and the fire control lay the guns on what the
sensor turrets look at. They are slow and big, and keep away from the SAMs.

| **AC-130H SPECTRE** | |
|---|---|
| *Role* | Ground attack gunship, crew of 14 |
| *Manufacturer* | Lockheed, USA (conversions of C-130 Hercules) |
| *First flight* | 23 August 1954 (YC-130); AC-130 in combat from 1967 |
| *Wingspan / length / height* | 40.41 m / 29.79 m / 11.66 m |
| *Engines* | 4 × Allison T56-A-15 turboprops, 3,661 kW (4,910 shp) each |
| *Maximum take-off weight* | 70,300 kg (155,000 lb) |
| *Maximum speed* | about 300 kt |
| *Armament* | 40 mm L/60 Bofors, 105 mm M102 howitzer |

**IN THE GAME.** The AC-130 is the gunship: no stores, no cannon in the nose, only its two side
guns. It flies only with the modern flight model, and only you fly it: the AI never does.

- **Two guns.** The **40 mm** fires a round every half second (256 rounds), the **105 mm** one
  every four seconds (100 rounds). **Weapon select** (**Space**, or the **40MM** and **105MM**
  buttons on the glare shield) changes between them; the **fire** key or button fires the selected
  gun as long as you hold it.
- **They fire where the targeting pod looks.** The fire control lays the gun on the pod's point
  on the ground, the shell's drop and the aircraft's own speed allowed for; with the pod on a
  vehicle (or near one) it leads the vehicle as it drives. The shells are not guided: from 3 or 4 km
  each round lands a few metres from the aim point, so a vehicle takes a few rounds to hit.
- **Only off the left wing.** The guns point out of the left side and turn only 20 degrees either
  way of the wing's line, depressing 5 to 55 degrees below the wings. To bring them to bear, fly a
  **left-hand orbit** round the target: bank left, about 30 degrees, at 6,000 to 10,000 ft and 2
  to 4 km from it. The guns do not fire while the target is outside that box (*Guns cannot bear*).
- **What it takes.** The 40 mm destroys an infantry fighting vehicle, a gun or anything softer
  in two or three hits, but does nothing to a tank. The 105 mm destroys anything but a tank with one
  hit (its blast reaches 10 m), a tank with two or three direct hits.
- **Countermeasures.** 250 flares and 250 chaff: it is a big, slow aircraft, and the ZSU-23s
  that drive with the enemy's columns shoot back if you come down low.
- **Seen from far away.** Its radar return is large: keep away from the SAM sites.
- About 300 kt flat out; it stalls at about 120 kt clean, 92 kt with the flaps (key 9). Full
  throttle and flaps: it lifts off after 2,500 to 2,800 ft of runway.

**Cockpit.** The flight deck of a C-130J: the pilot in the left seat behind the **yoke** (flown as
the C-5's, chapter 3.12), the four throttles on the pedestal between the seats with the CDU. Before
the pilot the attitude display and the standby instruments; between the seats the two centre MFDs:
the **TGP** on the right one, the SOI from the start, and the HSD on the left one. The **40MM** and
**105MM** buttons sit on the glare shield over them. The windows by your left shoulder look down
on the target in the orbit.

![The AC-130's cockpit](images/cockpit_ac130.png)

**The TGP page.** Slew the pod onto the target and press **Lock cursor target** (it snaps onto a
vehicle near the point) or press **CZ** to cue it to the steerpoint. The **gimbal scope** in its lower right shows where the
guns can reach: the small box is the guns' reach off the left wing (forward to the left, as out of
your window), the larger frame round it 35 degrees either way and 70 degrees down. The cross is
where the pod looks; it turns green, and so does the box, when the guns bear. Under the scope are
the selected gun and its rounds, then **TOF** and the shell's time of flight in seconds when the
guns bear, or a blinking amber **GIMBAL** when they do not.

![The TGP page: the pod on a town, the gimbal scope at its lower right with the line of sight inside the guns' reach, 249 rounds of 40 mm left, 5.7 s time of flight](images/mfd_tgp_ac130.png)

The **HUD** shows the same low on its left: the gun and its rounds, then *IN RNG* and the slant
range (nm) when the guns bear, *GIMBAL* when they do not, *NO TGP* without the pod on the ground.

Firing, the guns flash and puff grey smoke from their ports; with **local lights** on (chapter
1.3) the flash lights up the fuselage round them. Each shell's tracer glows all the way down, and
where it lands the 40 mm bursts in a sharp flash and a spray of dirt, the 105 mm in a big blast
and a column of smoke. The bursts are heard when their sound gets to you, seconds later.

![A 105 mm round leaving the gun at night, its flash lighting the fuselage](images/ac130_firing.png)

**Gunship missions.** In single missions and the career the AC-130 flies against an **enemy
column**: five or six armoured vehicles (T-90s, BMP-2s and a ZSU-23-4) moving up from an enemy
place toward the front. The column is the primary target (destroy three quarters of it), the place
it set off from the secondary. It sets off when you come within 35 km, at a walking pace across
country, so the steerpoint shows where it starts and the pod finds it on its way. The column is
always out of the immediate reach of the enemy's SAM sites. About half the missions are **quiet**,
far from every SAM site with the enemy's fighters on the ground; the others are nearer the front,
SAM sites some way off and enemy fighters up, and two friendly fighters escort you (they stay off
your wing and engage enemy aircraft within 25 km of the target).

To attack the column:

1. Fly to the column's steerpoint at 6,000 to 10,000 ft, the TGP up.
2. A few kilometres out, cue the pod (**CZ**) and slew it onto the vehicles; let it snap onto one.
3. Pass the column on your left and roll into a left turn round it, 2 to 4 km out, about 30
   degrees of bank. Watch the gimbal scope's cross come into the box.
4. When it turns green, fire: the 40 mm in bursts on the BMP-2s and the ZSU, the 105 mm on the
   tanks. Keep the bank steady; widen the circle if the cross drifts below the box, tighten it if
   it drifts above.
5. Move the pod to the next vehicle and carry on. When most of the column is burning the primary
   objective is done; the place it came from is the secondary. Then fly home.

**In a campaign** the AC-130 flies **CAS** missions (chapter 9.4) and nothing else, and only those
whose target is at least 25 km from every live enemy SAM site (*Enemy SAM sites are too close to
the target for the AC-130*). It is never preselected: pick it in the briefing.

**Best for.** Columns and garrisons away from the SAMs: gunship missions, CAS.

## 3.14 AH-64D APACHE

The US Army's Advanced Attack Helicopter competition of the early 1970s asked for a helicopter that
could fight Soviet armour at night and in bad weather, take hits from 23 mm guns and keep flying.
Hughes won it with the YAH-64, first flown on 30 September 1975. The **AH-64A Apache** entered
service in 1986 with a 30 mm chain gun under the nose, sixteen Hellfire missiles and the TADS/PNVS
in its nose: the Target Acquisition and Designation Sight, a turret of day and night sensors and a
laser for the gunner, and the Pilot Night Vision Sensor above it, slaved to the pilot's helmet.

The crew sit in tandem: the copilot-gunner (CPG) low in front, the pilot behind and above him.
Each can fly the helicopter and fire its weapons. Apaches opened the air war over Iraq in January
1991, destroying two early warning radars with Hellfires minutes before the first bombs fell. The
**AH-64D**, built from 1997, has a glass cockpit with MFDs in both seats, more power and, on the
Longbow version, a millimetre-wave radar above the rotor. The game's AH-64D has no mast radar.

**Cold start.** With *COLD START* (chapter 1.2) the Apache stands with its engines stopped and its
rotor braked: the APU, the engines and the rotor are yours to start, chapter 16.13.

| **AH-64D APACHE** | |
|---|---|
| *Role* | Attack helicopter, two crew |
| *Manufacturer* | Hughes, then McDonnell Douglas and Boeing, USA |
| *First flight* | 30 September 1975 (YAH-64) |
| *Rotor diameter / length / height* | 14.63 m / 17.73 m / 3.87 m |
| *Engines* | 2 × General Electric T700-GE-701C, 1,410 kW (1,890 shp) each |
| *Maximum take-off weight* | 10,430 kg (23,000 lb) |
| *Maximum speed* | about 160 kt level, 197 kt never-exceed |
| *Armament* | 30 mm M230 chain gun, 16 Hellfire, Stingers on the wingtips, rockets |

**IN THE GAME.** Heavier and draggier than the Viper, the Apache tops out near 160 kt in level flight.
It sits on wheels, the nose a little up. It carries the **chin gun** (510 rounds) and four M299
launchers with **16 Hellfires** on its stub wings, plus two **Stingers** on each wingtip (or, on the
LOADOUT page, a rail with an **AGM-122 Sidearm**, 6.4). The pilot's
**helmet-mounted display** (chapter 5.4) works as in the AH-1Z: the chin gun follows his eyes (**GUN
HMS**) or the pod (**GUN TGP**), and the Hellfires go where the pod looks.

**Two seats.** The pilot's cockpit is the rear one: two MFDs and the up-front display, the gunner's
helmet and canopy before and below you. The front cockpit is the **gunner's**: three displays, the
centre one the **TEDAC** with the TADS (the targeting pod) on it, and its two hand grips below.

- **Changing seats.** In flight, the in-flight menu's **GUNNER'S SEAT** entry takes you forward
  (`--seat gunner[@seconds]` from the command line). The empty pilot's seat is flown by the AI:
  if you left the **auto-hover** engaged it keeps hovering over the spot, if you left the
  **autopilot** engaged it flies on to the waypoint; with neither engaged it hovers if you were
  slower than 30 kt and otherwise takes up the autopilot at your speed (at least 80 kt) and
  altitude. The **PILOT'S SEAT** entry takes you back, the autopilot still engaged: move the
  cyclic to take over.
- **In the gunner's seat** the stick slews the TADS (as do the slew keys); its picture is on the
  TEDAC, the sensor of interest. The chin gun follows the TADS, not your eyes. The weapon keys and
  the fire buttons work as in the pilot's seat, whatever master mode the pilot left.

**A second player as gunner.** In a campaign another player can crew your Apache: on the campaign
screen's **FLIGHTS** tab, *JOIN AS GUNNER* on your flight puts him in the front seat while you fly. His
TADS replaces yours: your Hellfires go to his laser spot, and his designations are your aircraft's.
Both of you fire: his trigger fires the chin gun along his TADS, his weapon key steps through the
gun and the kinds of missiles left, and his release fires the missile he selected; your own trigger
still fires the chin gun along your helmet and your release your own selection. If you leave the
aircraft or lose your connection, it goes on with him in the front seat and the AI flying. A player
can also take the gunner's seat of an AI flown Apache from the FLIGHTS tab; the AI then flies it for
him. The sortie's kills count for the crew.

**Best for.** Close air support against armour, guns and MANPADS (it is the AI's first choice for
CAS near the front), escorting insertions, and flying with a friend.

## 3.15 MH-60R SEAHAWK

The US Navy wanted a helicopter for its frigates and destroyers that could carry a submarine
hunt far beyond a ship's own sonar, and took the Army's Black Hawk as its base. The **SH-60B
Seahawk** of 1984 added a search radar, a launcher for sonobuoys in the cabin's side, a MAD towed
body on a pylon and torpedoes, all tied by datalink to its ship; the **SH-60F** that followed
flew from the carriers with a dipping sonar lowered from the hover. The **MH-60R**, in service
from 2006, brought both together: the dipping sonar, the sonobuoys, a new radar and a glass
cockpit, with a sensor operator in the cabin behind the pilots working the sonar at his console.

| **MH-60R SEAHAWK** | |
|---|---|
| *Role* | Anti-submarine and anti-surface helicopter, three crew |
| *Manufacturer* | Sikorsky, USA |
| *First flight* | 22 July 2001 (MH-60R) |
| *Rotor diameter / length / height* | 16.36 m / 19.76 m / 5.10 m |
| *Engines* | 2 × General Electric T700-GE-401C, 1,410 kW (1,890 shp) each |
| *Maximum take-off weight* | 10,433 kg (23,000 lb) |
| *Maximum speed* | about 145 kt level |
| *Armament* | Mk 54 torpedoes, Hellfire missiles, sonobuoys |

**IN THE GAME.** The Black Hawk's airframe in navy grey, heavier with its sensors: it tops out near
145 kt and carries 4,000 lb of fuel. It flies from the carriers. On its pylons it carries a four-rail
Hellfire launcher (left outer station) and two **Mk 54 torpedoes** (inner stations); the right outer
pylon holds the **MAD**'s towed body. In the cabin are **8 sonobuoys** (4 DIFAR, 2 DICASS, 2 BT)
and the **dipping sonar**. The pilot's cockpit has four MFDs; its **MAD** page is the pilot's own
sensor. The sonar work is done at the **sensor operator's console** in the cabin: by you (the AI
then flies) or by a second player. Chapter 14 tells all of it.

![The MH-60R's cockpit: the HSD and the MAD page on the pilot's MFDs](images/cockpit_mh60r.png)

**Best for.** Hunting submarines from the carrier group (single missions in the theaters with a
carrier, the campaign's ASW offers), and flying with a friend at the console.


## 3.16 F-111F AARDVARK

<img src="images/units/fly_f111.png" width="480" alt="F-111F AARDVARK">

The **General Dynamics F-111** came out of the TFX program of the early 1960s, which was to give the
US Air Force and the Navy one aircraft for two very different jobs. The Navy's version was cancelled,
but the Air Force got the first production aircraft with variable-sweep wings, afterburning
turbofans and a terrain following radar that could fly it hands off at low level, by night and in
any weather. It first flew on 21 December 1964. Its crew of two sat side by side in a module that
was itself the escape system: the whole cockpit was rocketed clear of the aircraft and came down
under one parachute.

After a troubled start over Vietnam in 1968 the F-111 came back in 1972 and flew thousands of night
sorties, alone and at low level, with very few losses. The **F-111F**, with the most powerful
engines and the **Pave Tack** pod in its weapons bay, flew the long raid on Libya from England in
April 1986 and destroyed more than a thousand armoured vehicles with laser-guided bombs in the Gulf
War of 1991. It never had an official name while it served: "Aardvark" was the crews' own, for its
long nose, and was made official on the day the Air Force retired it in 1996. Australia flew its
F-111Cs until 2010.

| **GENERAL DYNAMICS F-111F** | |
|---|---|
| *Role* | Long-range low-level strike and interdiction, two crew side by side |
| *Manufacturer* | General Dynamics, USA |
| *First flight* | 21 December 1964 |
| *Wingspan / length / height* | 19.20 m spread, 9.74 m swept / 22.40 m / 5.22 m |
| *Engines* | 2 × Pratt & Whitney TF30-P-100, 112 kN (25,100 lbf) with afterburner each |
| *Maximum take-off weight* | 45,400 kg (100,000 lb) |
| *Maximum speed* | Mach 2.5 at altitude, Mach 1.2 at low level |
| *Armament* | Four pivoting wing pylons, Sidewinder rails; the Pave Tack pod in the weapons bay |

**IN THE GAME.** The F-111F is the heavy low-level striker: about Mach 1.2 on the deck and Mach 2
high up with the afterburners, 32,000 lb of fuel, but only about 6 g and a wide turn. Like the
Tornado it lives under the radar: below **150 ft** ground radars start losing it in the clutter. It
has no gun (the Pave Tack pod's cradle fills the bay).

**Swing wings.** The wings sweep by themselves from 16° to 72.5° between Mach 0.55 and 0.92, taking
eight seconds for the full travel; the flaps bring them fully forward. The wing sweep keys (Alt+G,
Alt+F, Alt+H for automatic) hold them further back by hand. The pylons pivot to stay lined up with
the airflow.

**Terrain following radar.** As the Tornado's: **AUTO** (key 7) flies it over the terrain at 65 ft
while steering to the waypoint, and moving the stick takes it back. The large round **E-scope** at
the top of the centre panel shows the terrain ahead and the steering template; the **TF** page on
the MFDs shows the route's profile.

**Weapons.** Four pivoting pylons (stations 3 to 6) for Paveways, Mk 82s on triple racks, Mk 83s,
Mk 84s, cluster bombs, Durandals, CBU-105s and fuel tanks; a Sidewinder on a rail on each outer
pylon (3A, 6A). Swept back the pylons stand close together, so the fat stores go one to a pylon.

**Cockpit.** One wide panel across both seats, the upgraded one with two F-16 MFDs. In front of the
pilot: the attitude ball with the HSI under it, the vertical tape instruments either side of it
(angle of attack, Mach and airspeed on the left; vertical velocity and altitude on the right), and
a round dial per engine for RPM, turbine temperature and nozzle in two columns. In the middle: the
terrain following radar's scope and the round radar warning scope at the top, one MFD under them,
the up-front keys and the countermeasures. In front of the weapon systems officer: the large
display, which starts on the Pave Tack pod's picture and also shows the attack radar's ground map
and its detailed SAR patch (**GM**, then **SAR**), and the second MFD under it.

![The F-111F's panel from the pilot's seat](images/cockpit_f111.png)

**The second seat.** Press the seat switch in the flight menu to move to the right seat: an AI pilot
flies on (with the terrain following autopilot), the stick slews your sensor, and **WPN SEL**,
**REL**, **LOCK**, **UNLK** and **NEAR** on your side of the panel work the weapons. Lock a point
with the pod or the radar and the AI pilot flies the bomb run. In multiplayer another player can
take the seat from the FLIGHTS tab, as in the Tornado.

**Best for.** Interdiction and strikes deep behind the front, at night and in bad weather, with a
friend in the right seat.


## 3.17 F-4E PHANTOM II

<img src="images/units/fly_f4e.png" width="480" alt="F-4E PHANTOM II">

The **McDonnell F4H Phantom II** was designed for the US Navy as a fleet defence interceptor: two
crew, two J79 turbojets, a big radar and no gun at all, its only weapons the Sparrow and Sidewinder
missiles. It first flew on 27 May 1958 and broke one speed and altitude record after another. The
Navy's fighter was so good that the US Air Force, against all tradition, bought it too, and by the
height of the Vietnam War the Phantom was the main fighter and fighter-bomber of both services and
the Marines, flying MiG combat over North Vietnam and bombing missions from Thailand and the
carriers alike.

The air war over Vietnam showed that missiles alone were not enough in a close fight with MiG-17s
and MiG-21s. The **F-4E**, first flown in 1967, put an M61 Vulcan cannon under a longer nose,
had more powerful engines and, from 1972, leading-edge slats for a tighter turn. It became the most
numerous version: some 1,400 were built, flown by the US Air Force until 1991 in Desert Storm and
by more than a dozen air forces after it. Iran's F-4Es fought through the eight years of the
Iran-Iraq War; Greek, Turkish and South Korean ones served well into the 2020s.

| **McDONNELL DOUGLAS F-4E PHANTOM II** | |
|---|---|
| *Role* | Fighter-bomber, two crew in tandem |
| *Manufacturer* | McDonnell Douglas, USA |
| *First flight* | 27 May 1958 (F4H-1); 30 June 1967 (F-4E) |
| *Wingspan / length / height* | 11.71 m / 19.20 m / 5.02 m |
| *Engines* | 2 × General Electric J79-GE-17, 79.4 kN (17,845 lbf) with afterburner each |
| *Maximum take-off weight* | 28,030 kg (61,795 lb) |
| *Maximum speed* | Mach 2.23 at altitude, Mach 1.2 at low level |
| *Armament* | M61A1 20 mm cannon; four Sparrows in fuselage wells; nine stations with Sidewinder rails on the inboard pylons |

**IN THE GAME.** The F-4E is the strong, fast and thirsty jet of the Vietnam era: about Mach 1.2 on
the deck and past Mach 2 high up with the afterburners, but its two J79s burn its 12,900 lb of
fuel quickly. It pulls about 6.5 g and bleeds speed in a hard turn, and it lands fast: fly the
approach at about 150 kt. It is the first jet to pick for the **Vietnam era** (chapter 12.13), where
it flies against MiG-17s, MiG-21s and the SA-2.

**Weapons.** The M61 cannon fires from the chin. Four **Sparrows** sit half sunk in the wells under
the belly (stations 3, 4, 6 and 7): they home on the reflection of your radar, so keep the target
locked until they hit. **Sidewinders** go on the rails either side of the inboard pylons (2A, 2B,
8B, 8A). The inboard and outboard pylons (2, 8 and 1, 9) and the centreline (5) carry bombs, Mk 20
Rockeyes, Paveways, Mavericks, Shrikes and the 370 and 600 gallon tanks. The laser-guided bombs are
guided by the **Pave Spike** pod in the left forward Sparrow well, which the weapon systems officer
works.

**The gunsight.** The F-4E has no head-up display. On the glare shield, seen through the oval front
pane of the windscreen, is the **lead computing optical sight**: a 50-mil ring with a pipper in its
centre, and nothing else. With the gun selected the pipper shows where to aim for the shells to
meet the target, and once the radar has locked a range arc unwinds inside the ring (a full turn is
2,000 m); the ring grows heavier when the target is in range. With missiles the ring stays put and a
small circle marks the locked target. With bombs the pipper drops to where they would hit: it can
only go so far down, so dive until the pipper comes up to the target and release. A small letter
under the ring shows the mode: **G**un, **M**issile, **B**omb, **R**ocket or **S**hrike. Speed,
height and attitude are on the round dials below.

**Firing the Shrike.** Select it in A/G. Its seeker listens for radars that are transmitting within
45 degrees of the nose and takes the nearest by itself; the one it has is boxed on the **RWR**. To
choose another, press **B**: each press steps to the next radar farther out, then round to the
nearest again. **T** goes straight back to the nearest. In the gunsight a small circle shows where
the radar is: on the rim of the ring, turn or dive that way; inside the ring, you are pointing at
it. No circle means the seeker hears no radar ahead. Fire when the ring grows heavier; the **IN
RANGE** light by the scope tells you the distance is right. Fired with no radar, the Shrike homes
on one that comes on the air ahead of it (chapter 6.4, *Firing blind*).

**Cockpit.** Analog, without MFDs. In front of the pilot, under the sight: the **radar scope**
with its keys **A/A** (the air-to-air radar), **MAP** (the ground map) and **TV** (the Pave Spike's
picture) on its left, and **RNG +**, **RNG −** and **STBY** on its right. The air-to-air and air-to-
ground mode buttons switch the scope too. Around it: the angle of attack, airspeed and Mach on the
left, the altimeter and the climb indicator on the right, the attitude ball and the HSI under the
scope; the engine stack (two of each: RPM, turbine temperature, fuel flow, nozzle) and the fuel
quantity on the right, the armament panel with the station lights and the master arm on the lower
left.

![The F-4E's panel from the pilot's seat](images/cockpit_f4e.png)

**Cold start.** With *COLD START* (chapter 1.2) the Phantom has no starter of its own: you call the
ground crew for power and air on the radio and start the engines on them, chapter 16.11.

**The second seat.** Press the seat switch in the flight menu to move to the back seat: an AI pilot
flies on, the stick slews your sensor, and your larger scope shows the radar or the Pave Spike's
black-and-white picture (**A/A**, **MAP**, **TV**). **NEAR**, **LOCK**, **UNLK**, **WPN SEL** and
the red **REL** under it work the weapons. Lock a point with the pod or the radar and the AI pilot
flies the bomb run, as in the Tornado and the F-111. In multiplayer another player can take the
seat from the FLIGHTS tab.

**Best for.** The Vietnam-era war, air to air and air to ground, alone or with a friend in the back
seat.

## 3.18 F-15E STRIKE EAGLE

<img src="images/units/fly_f15e.png" width="480" alt="F-15E STRIKE EAGLE">

The **McDonnell Douglas F-15 Eagle** was built to win air superiority and nothing else: "not a
pound for air to ground" was the motto of its makers. In the early 1980s McDonnell Douglas showed
the Air Force that the Eagle's big wing and two engines could do much more. A two-seat F-15B with
conformal fuel tanks and a weapon systems officer's cockpit full of displays won the competition
for a new long-range, all-weather strike aircraft against the F-16XL, and the **F-15E Strike Eagle**
first flew on 11 December 1986. Its APG-70 radar maps the ground in high resolution, and its LANTIRN
pods let it fly low at night behind a terrain following radar and drop laser-guided bombs on what
its targeting pod sees.

The Strike Eagle went to war in Desert Storm, hunting Scud launchers at night over western Iraq,
and has since flown over Bosnia, Kosovo, Afghanistan, Iraq, Libya and Syria. More than 400 have
been built, including the F-15I of Israel, the F-15K of South Korea and the F-15SG of Singapore.

| **McDONNELL DOUGLAS F-15E STRIKE EAGLE** | |
|---|---|
| *Role* | Dual-role strike fighter, two crew in tandem |
| *Manufacturer* | McDonnell Douglas (Boeing), USA |
| *First flight* | 11 December 1986 |
| *Wingspan / length / height* | 13.05 m / 19.43 m / 5.63 m |
| *Engines* | 2 × Pratt & Whitney F100-PW-229, 129 kN (29,000 lbf) with afterburner each |
| *Maximum take-off weight* | 36,700 kg (81,000 lb) |
| *Maximum speed* | Mach 2.5 at altitude (clean); about Mach 1.2 at low level |
| *Armament* | M61A1 20 mm cannon; two wing pylons with missile rails, the centreline, twelve tangential stations and four missile stations on the conformal fuel tanks |

**IN THE GAME.** The F-15E carries a lot a long way: 22,900 lb of fuel in its internal and
conformal tanks, about Mach 1.2 on the deck and past Mach 2 high up with the afterburners, 9 g
(it bleeds speed when heavy). Like the Tornado and the F-111 it can fly low behind its **terrain
following radar** (the autopilot follows the terrain; the TF page shows it), and the ground radars
lose it low down as they lose the Tornado. Fly the approach at about 150 kt.

**Weapons.** The M61 fires from the right wing root. The **wing pylons** (stations 2 and 8) carry
the 610 gallon tanks, one bomb each (Mk 82, Mk 83, Mk 84, CBU, GBU-12), the Mavericks or a JSOW;
a **missile rail** either side of each (2A, 2B, 8B, 8A) takes a Sidewinder or an AMRAAM. Each
**conformal tank** has two rows of tangential stations, each row loaded as one: three 500 lb bombs
or cluster bombs, two GBU-12s or Mk 83s, or one Mk 84 (no Snakeyes on the inner rows), and two
**AMRAAM stations** (3C, 4C; 6C, 7C) under its inner side, which take the inner row's place. The
**centreline** (5) takes a tank or one bomb. The targeting pod under the left intake guides the
laser-guided bombs; the navigation pod under the right one carries the terrain following radar.

**Displays.** Three in the pilot's cockpit, four in the back: the **MPDs** are green monochrome,
the **MPCDs** (the pilot's under the up-front control, the WSO's two outboard ones) show the same
pages in colour. Each display's **M** button (bottom right) brings up **MENU 1**, the pages along
its edges: **ADI** (the attitude), **HSI** (the compass rose, the steerpoint, the course), **TSD**
(the tactical situation display: the moving map with the route, the threats and the cursor), **ENG**
(the engines and the cruise data), **A/A RDR** (the air-to-air radar's B-scope), **A/G RDR** (the
real beam map, **RBM**, and the high resolution map, **HRM**: the SAR patch), **TEWS** (the threats
on the radar warning receiver, the chaff and flares left), **TF** (the terrain following radar),
**TPOD** (the targeting pod), **ARMT** (the stores) and **HUD** (the HUD's repeater). With **PROG**
on, the next three pages picked become the display's sequence, which **F3** (the castle switch)
steps through on the left display. **DCL** declutters the TSD, the A/G radar and TEWS.

**The up-front control (UFC).** Six lines of red and white text under the HUD (in the back seat low
on the right), five buttons either side of the upper five and a keypad under them. **MENU 1** shows
the low altitude warning (**LAW**: type the height on the keypad, then press the button beside it),
the steerpoint (**STR**: the next one), the autopilot (**A/P**) and the terrain following (**TF**),
the radios. **MENU** turns to MENU 2 (the ILS), **DATA** to the steerpoint's bearing, range and
times, the speeds and the fuel, **A/P** to the autopilot's modes, **CLR** clears the scratchpad (and
then goes back to MENU 1). **EMIS LMT** puts the radar to standby.

**Cockpit.** In the pilot's: the UFC under the HUD between the two MPDs, the MPCD under it, the
standby instruments low on the left, the **engine monitor display** (both engines' speed,
temperature, fuel flow, nozzles and oil pressure) and the fuel quantity low on the right; the
heavy windscreen bow with its mirrors and the standby compass in front. In the back: the four
displays in a row under the glare shield, the standby instruments under them, the UFC low on the
right.

![The F-15E's panel from the pilot's seat](images/cockpit_f15e.png)

**Cold start.** With *COLD START* (chapter 1.2) the Strike Eagle stands on the apron with its
engines stopped. You start them on the jet fuel starter and align the INS yourself, or from the back
seat the pilot does: chapter 16.10.

**The second seat.** Press the seat switch in the flight menu to move to the back seat: the AI
pilot flies on, and the stick and throttles in front of you move as it flies. Your hand controller
slews the sensor of interest (the targeting pod, the radar's cursor, the TSD's); lock a point and
the AI pilot flies the bomb run, as in the Tornado, the F-111 and the F-4E. In multiplayer another
player can take the seat from the FLIGHTS tab.

**Best for.** Long-range strikes by day or night, low down behind the terrain following radar,
with a friend (or the AI) in the other seat; it can still fight its way home.

## 3.19 F-35C LIGHTNING II

The **Lockheed Martin F-35 Lightning II** came out of the Joint Strike Fighter programme of the
1990s: one stealthy, single-engined design in three versions, the F-35A for the air forces, the
short take-off and vertical landing F-35B for the Marines and the F-35C for the Navy's carriers.
The **F-35C** has a larger, folding wing, larger tail surfaces, a stronger landing gear with a
twin-wheel nose leg for the catapult and an arresting hook. It first flew on 6 June 2010 and
reached the fleet in 2019. Its cockpit has no head-up display: the pilot's helmet shows the flight
symbols wherever he looks, and one touchscreen fills the whole instrument panel.

| **LOCKHEED MARTIN F-35C LIGHTNING II** | |
|---|---|
| *Role* | Carrier-based stealth multirole fighter, one crew |
| *Manufacturer* | Lockheed Martin, USA |
| *First flight* | 6 June 2010 |
| *Wingspan / length / height* | 13.1 m / 15.7 m / 4.48 m |
| *Engine* | 1 × Pratt & Whitney F135-PW-100, 191 kN (43,000 lbf) with afterburner |
| *Maximum take-off weight* | 31,800 kg (70,000 lb) |
| *Maximum speed* | Mach 1.6 at altitude |
| *Armament* | Four stations in two internal weapon bays, six wing pylons; a 25 mm gun pod on the centreline |

**IN THE GAME.** The F-35C carries 19,750 lb of fuel inside, flies at about Mach 1.6 high up with
the afterburner and pulls 7.5 g. It launches from the carrier's catapults and traps on its deck like
the Navy's other jets; fly the approach at about 140 kt. With its stores in the bays its radar return
is a little more than the F-22A's; the **wing pylons** carry more, but anything on them gives that
up (the bays then count as open to the enemy's radars).

**Weapons.** Each **bay** has two stations: the outboard one (4, 8) takes a 2,000 lb Mk 84 (as the
GBU-31), a Mk 83, a Mk 82, a GBU-12, a JSOW, a CBU-105 or an AMRAAM; the inboard one (5, 7, on the
bay door) an AMRAAM. The **wing pylons** take tanks, bombs, Mavericks and JSOWs (3, 9) and the
air-to-air missiles (2, 10). Open the bays (the bay doors button) before you fire from them. The
cannon is the centreline gun pod's.

**The panoramic display.** One touchscreen across the panel: a **top bar** over two halves, each
one **large portal** or split into two **medium portals**. Each portal shows a format: **TSD** (the
tactical situation display), **FCR** (the air-to-air radar), **SAR** (the ground map), **TFLIR** (the
targeting system's picture), **SMS** (the stores), **ENG** (the engine), **FUEL**, **EFI** (the flight
instruments), **TWD** (the threat warning), **ICAWS** (the cautions and warnings), **FCS** (the flight
controls), **CNI** (the radios and navigation aids) and **RCS** (your radar return). Click (or touch,
or in VR tap) the screen:
- the labels along a portal's edges are its buttons: its formats along the bottom, the format's
  own controls round the sides and the top;
- the **triangle** in a portal's bottom corner joins it with its neighbour into one large portal,
  or splits a large portal again;
- the small **window icon** in a medium portal's top left corner opens two small windows under its
  page (the flight instruments, the engine, the fuel, the cautions...); tap a window to put its
  format up in the portal;
- **MENU** on the top bar lists every format: tap one, then the portal to put it in;
- **SWAP** swaps the two halves, **AP** engages the autopilot, **ICAWS** shows the cautions list.
The top bar also shows the fuel, the weapons left, the gear and bay doors, the radios, the
recorder's clock, the heading and speed, the time and the wind. Chapter 16.3 explains the portals
step by step.

**The helmet.** The F-35C has no HUD: its helmet shows the HUD's symbols where the nose points (a
virtual HUD), and wherever you look the helmet's own: the line of sight reticle, the horizon, the
steerpoints, the lock, the targeting pod's point and the speed and altitude boxes.

**Cockpit.** The panoramic display under the glare shield; under it in the centre column the
brightness panel, MASTER ARM and the square **standby flight display** (attitude, speed and altitude
tapes, heading, Mach and g), the keypad with its MENU key below; the landing gear panel on the left,
the red AUTO RECOVERY handle and MASTER CAUTION on the right, the side stick on the right console.

**MFD5.** If you have a monitor for it, give it to **MFD5** (OPTIONS > CONTROLS > MFD PANELS): it
shows the whole panoramic display, and the mouse or a touchscreen on it presses its controls as in
the cockpit.

**Best for.** Stealthy strikes and air defence from the carrier, deep into defended airspace with
the weapons in the bays.

## 3.20 RAFALE

The **Dassault Rafale** is France's omnirole fighter: a close-coupled canard delta with two Snecma
M88 engines, designed in the 1980s to replace seven types in the French Air Force and Navy. The
demonstrator Rafale A flew in 1986, the production aircraft entered service from 2001 (the Navy's
Rafale M) and 2006 (the Air Force's single-seat Rafale C and two-seat Rafale B). Its SPECTRA
self-protection suite, RBE2 radar and front sector optronics are built into the airframe; the
pilot works its systems through the head-level display under the HUD, two touchscreen lateral
displays and the touch panel on the left.

| **DASSAULT RAFALE C** | |
|---|---|
| *Role* | Omnirole fighter, one crew |
| *Manufacturer* | Dassault Aviation, France |
| *First flight* | 4 July 1986 (Rafale A) |
| *Wingspan / length / height* | 10.9 m / 15.3 m / 5.3 m |
| *Engines* | 2 × Snecma M88-2, 75 kN (16,900 lbf) each with afterburner |
| *Maximum take-off weight* | 24,500 kg (54,000 lb) |
| *Maximum speed* | Mach 1.8 at altitude; Mach 1.1 at low level |
| *Armament* | 30 mm GIAT 30M791 cannon; 14 hardpoints (11 in the game) |

**IN THE GAME.** The Rafale carries 10,360 lb of fuel inside, flies at Mach 1.1 low down and Mach 1.8
high up with the afterburners, and supercruises past Mach 1.2 high up without them; it pulls 9 g and
approaches at about 130 kt. Like the Tornado it follows the terrain (the TF page and low-level
routes in the planner) and the enemy's ground radars lose it in the clutter low down.

**Weapons.** The **wingtips** (1, 11) take MICAs; the **outer wing** pylons (2, 10) the air-to-air
missiles; the **middle wing** pylons (3, 9) MICAs, one Hammer, GBU-12, Mk 82 or a tank; the **inner
wing** pylons (4, 8) three Hammers on their rack, a GBU-12, Mk 82s, a Mk 83 or the 2,000 l tank; the
**fuselage** stations under the engines (5, 7) MICAs; the **centreline** (6) a tank, a Hammer, a
GBU-12, Mk 82s or the reconnaissance pod.

**The lateral displays.** The two screens either side of the head-level display are touchscreens:
click (or touch, or in VR tap) a tab along the bottom (**NAV**, **TF**, **ENG**, **FUEL**, **WPNS**) or
the top (**TGP**, **GM**, **FCR**, **EW**) to bring its page up. On the **WPNS** page touch a store to
select its station's weapon (the HUD goes to its mode: the page shows the stores where they hang
on the aircraft), or the gun's box right of the nose for the cannon. The **EW** page is SPECTRA's:
the jammers, the radars heard round the aircraft and the chaff, decoys and flares left.

**The head-level display.** Under the HUD, in its hood: the tactical situation, a compass rose round
the aircraft over the moving map with the route, the air tracks and the enemy's threat rings, the
steering to the waypoint, the safety height and the speed in its corners. A lateral display's
**HLD** tab (top right) sends that display's page up there instead. Its picture is collimated
like the HUD's: it hangs at infinity behind the lens, so in VR it keeps its size as you move your
head; lean back and the hood cuts off more of its edges, lean in and you see all of it.

**The small screens.** Left of the left display the **touch menu**: **UPD** (on to the next
steerpoint), **COM** (the radio menu), **IFF**, **A/A** and **A/S** (the HUD's modes), **EMC**
(emission control: the radar to standby), **APP** (the ILS), **FPL** (the navigation page on the left
display) and **>2** for its second page (**NAV**, **A/P**, **NVG**, **JAM**, **DCY**, **MAP**,
**CAUT**, **TGT**) and **>3** for its third (**SOI**, **FLIR** and the target keys); the mission's
clock under the keys. Under it the **autopilot** display: its **A/P**,
**ALT SEL** (**TF** while it follows the terrain) and **NAV** keys engage and leave the autopilot,
under them the height it holds, the speed, the waypoint's bearing and number. Right of the right
display the **standby** attitude display and under it the **fuel** display: the feeder tanks, the
total (kg), the fuel flow (t/h) and the engines' N2.

**MFD panels.** Given to an MFD panel's monitor, a lateral display is a touchscreen there too: the
mouse or a touch on it works its tabs. Chapter 16.4 explains the displays in full.

**Best for.** Everything: air superiority with MICAs, strikes with Hammers from far out, low-level
penetration behind its terrain following.

## 3.21 HMMWV M1151

The first vehicle you drive: an up-armoured Humvee, its .50 M2 machine gun in the turret on the roof.
The stick pushed forward is the accelerator, pulled back the brake (held back once stopped: reverse),
left and right the steering wheel; **0** is the parking brake. With rudder pedals, either toe brake is the
brake pedal.

**The driver's display** in the middle of the cab shows one page at a time. The buttons along its top
and bottom choose it, with the classic and the modern avionics alike:

| Button | Key | Page |
|---|---|---|
| **MAP** | **F3** | The map with your route |
| **TAC** | **F3** again | The tactical display round you |
| **WAY** | **F7** | The waypoints: distance, time, fuel |
| **ORD** | **F10** | The mission orders, the objectives achieved ticked |
| **CAM** | **F6** (FLIR) | The camera on the roof, or the locked target |
| **NAV** | | Heading, bearing and distance to the waypoint |
| **WPN** | **F5** | The turret's M2 and its rounds |
| **ENG** | | Speed, fuel, coolant temperature, oil pressure, battery |

The buttons down its sides belong to the page: **ZM+** and **ZM-** (the zoom keys too), **NUP** / **HUP**
(north or heading up), **WP+** and **WP-** (the next and the last waypoint), the camera's direction
(**AHD**, **RGT**, **REAR**, **LFT**), its zoom and **FLIR**. **MOV** on the WAY page moves the selected
waypoint, over the map.

**The switch box** on top of the dashboard:

- **AUTO** (or the autopilot key, **7**) lets the vehicle drive itself along the waypoints; it lets
  the parking brake off. Take the wheel or the pedals and you drive again.
- **GUNNER** takes you up to the turret: the driver goes on along the route, and **0** has them stop
  or go on. The red lever marked **DRIVER**, right of the gun, takes you back down. (The in-flight
  menu's seat entry does the same.)
- **DVE** lets the driver's vision enhancer down from the roof before you, or folds it up: the road
  ahead as a black-and-white thermal picture, by night or in fog. It shares the vehicle's one camera:
  while it is down, the CAM page shows the same picture.

**The cab's equipment.** The driver's display is the Blue Force Tracker's (AN/UYK-128), its keyboard
between the seats. The GPS receiver (DAGR) on the left of the dashboard always shows your position, heading
and speed and the time. The SINCGARS radios on their rack between the seats and the intercom's boxes
(AN/VIC-3) under the roof are there for the look of the cab.

**Its missions** are short drives from a friendly airfield and back to it, in every theater:

- **Supply run**: take supplies to an outpost, then pick up a squad. An enemy patrol crosses the road.
- **Pickup under fire**: get to a squad pinned down near the enemy before the patrol closing in on it
  does, then drop ammunition at an outpost.
- **Raiders**: stop an enemy raiding party driving at the base with the M2, then pick up the team that
  spotted it.

To deliver or pick up, stop within 500 m of the place for 10 seconds. An outpost is a camp of tents behind an
earth wall. The last waypoint is the base: stop there to end the mission.


---

# 4. IN THE COCKPIT

Every aircraft in the game has its own cockpit, but they share one language: the same HUD, the same
multi-function display formats, the same keys. This chapter describes it on the F-117A and the F-16C;
chapter 3 tells what each of the others adds.

![Modern cockpit](images/cockpit.png)

The view shows the head-up display (HUD) at the top and the instrument panel below it. Hold the
**right mouse button** to look around; turn the **mouse wheel** while holding it (or hold Numpad `*` / `/`) to zoom in. **Click** a button on the panel to press it. Every button
has a keyboard equivalent (Appendix A). Rest the mouse on a button, display, instrument or warning
light and a **tooltip** names it, says what it does and shows its keys; parts hidden behind the
stick, the throttle or the glare shield can't be pointed at.

If the **stick** (or yoke) or the **throttle** is in your way, **right click** it: it disappears, and you
fly on as before. A right click where it stood brings it back. **Alt K** (*Hide / show the stick and
throttle*, which you can also bind to a button) hides both, or shows again what is hidden. Holding
the right button down still looks around.

**Right Ctrl Enter** (*Show / hide the controls indicator*) puts a small panel in the lower left corner
of the screen, in the headset left of the HUD: the red diamond is where the stick stands (up is pushed forward) and
the white cross what it is trimmed to, so the diamond rests on the cross with the stick released. The bar at the left is
the throttle, with a mark where the afterburner starts, the bar at the bottom the rudder, and the white
bars at its ends rise as the left and right wheel brakes are pressed.

With head or eye tracking (chapter 1.4) the view follows your head; **Home** recentres it. In VR
you simply look around, and press the cockpit's buttons with a fingertip. The right controller's
menu button opens the in-flight menu (and backs out of it like Esc); the left one recentres the
view.

For comparison, the **classic cockpit** of the Retro F-117 uses a DOS era panel with
the 77×60-pixel displays and lit lamps instead of labelled bezel buttons:

![Classic cockpit](images/cockpit_classic.png)

The rest of this manual describes the modern cockpit.

## 4.1 The HUD

The modern HUD is drawn in green in the style of the F-16's (in VR the F-117A's symbology is
drawn at half the size, about the F-16C's, so it stays in the middle of the large combiner):

![Modern HUD](images/hud_modern.png)

* **Top:** heading tape (tens of degrees) with the caret of the current steerpoint.
* **Top left:** g load, Mach number and the highest g of the flight.
* **Left / right:** airspeed scale (knots) and altitude scale ("1,5" = 1,500 ft) with the boxed
  readouts; climb rate in feet per minute above the altitude box, radar altitude ("R") below it
  under 5,000 ft.
* **Centre:** gun cross at the boresight and the flight path marker (the circle with wings: where
  the aircraft is going). The pitch ladder is centred on the flight path marker: a rung every
  5°, solid above the horizon, dashed and bent below it. With the gear down, the bracket left of
  the marker shows the approach angle of attack: marker in the middle of the bracket = on speed,
  high = fast, low = slow.
* **Bottom:** bank angle scale; mode, selected weapon and gun rounds (left); steerpoint number,
  distance and time to go (right). Messages such as "*Dessau detected*" appear at the top.

The modes add their own symbols:

* **NAV:** a diamond on the steerpoint on the ground; when the steerpoint is outside the HUD it
  waits at the HUD's edge in its direction, crossed out.

In every mode a small circle with a dot marks where the targeting pod looks while the TGP page is
up on an MFD, on the AH-1Z always (the classic HUD shows it and the steerpoint diamond too;
chapter 5).
* **AA:** the target designator box with the missile diamond once locked, the range below it;
  with an air-to-air missile selected the steering circle and dot, *SHOOT* in range, and the
  launch zone scale (maximum and minimum range, target range caret).
* **AG:** the target designator box (*IN RNG* in range); for guided bombs the azimuth steering
  line with the release cue that slides down to the flight path marker. With a free-fall or
  retarded bomb the bombsight replaces *AG* at the bottom left with its mode, **CCIP** or
  **CCRP** (chapter 5.1, *Bombing*), and the bottom right shows the slant range in nautical miles
  (*F004.2*) to the impact point (CCIP) or the target (CCRP), the time to release (CCRP,
  *REL 0:12*) and the bomb's time of fall (*TOF*):
  * **CCIP:** the bomb fall line runs down from the flight path marker to the pipper, a small
    circle with a dot where a bomb released now would land. While that point is below the HUD
    the pipper stays at the HUD's edge and the time delay cue crosses the line: dive steeper or
    wait.
  * **CCRP:** the azimuth steering line runs through the target designator box; the solution
    cue (a short bar on the line) slides down towards the flight path marker as the release
    point comes up and reaches it at release.
* **Gun** selected (in every mode): the gun pipper, where the target has to be for the rounds to
  hit (allowing for their flight time, the target's motion and drop). Without a lock it shows
  where the rounds hit the ground within 4 km; with a lock an arc around it unwinds with the
  range and *SHOOT* flashes within 2 km.

The **classic HUD** (menu: *HUD: Classic*) is a DOS era low-resolution HUD, as in the
classic cockpit picture above.

The HUD mode caps are the first four of the up-front display's top row (chapter 4.2):

| Button | Function |
|---|---|
| NAV | Navigation mode: steering to the current waypoint. |
| AIR | Air-to-air mode: aircraft targets. |
| GND | Air-to-ground mode: ground targets. |
| LOCK | Lamp: blinks while a target is designated, steady when the target is within weapon range. Pressing it designates a target (as N). |

F2 cycles through the modes; V declutters the HUD.

## 4.2 The F-117A's panel

The panel is laid out like the real F-117A's:

* **Up-front display** under the HUD: the **DED** (radio channels, steerpoint and target, clock,
  bearing, distance and ETA to the steerpoint, fuel) between two rows of caps (tables below).
* **Displays**: the large **centre display** (the right MFD's pages, chapter 4.9) between the
  **left MFD** and the **third MFD**, which starts on the **HSI** page (chapter 4.11). The warning
  lights sit over the side MFDs' inner corners.
* **Instruments**: airspeed, altimeter, AOA and vertical velocity tapes and the clock down the
  left edge; RPM, FTIT, oil pressure and nozzle position down the right. Under the left MFD the
  **attitude indicator** and the **BAY** cap; under the right MFD fuel, thrust and the radar bar
  graph.
* **Slopes and consoles**: the gear handle and aircraft systems on the left slope, the
  countermeasures on the right. Side stick on the right console, throttle on the left.

| Up-front display, top row | Key | Function |
|---|---|---|
| NAV, AIR, GND, LOCK | F2, N | HUD modes and designation (chapter 4.1). |
| DCLT | V | HUD declutter. |
| NVG | F4 | Night vision goggles. |
| ILS | F9 | Instrument landing system: the landing guidance on the centre display and, approaching a runway, the F-16-style ILS steering bars on the HUD (*ILS* at the bottom left): the localizer bar (upright) and glideslope bar (level) are referenced to the flight path marker; fly the marker to where they cross to be on the centreline and the 3° glide path. Each bar stops at full scale (2.5° off the centreline, 0.7° off the glide path). |

| Up-front display, bottom row | Key | Function |
|---|---|---|
| MENU | Esc | Open or close the in-flight menu (chapter 4.7). |
| VOL | Alt V | Sound level. |
| TIME | Shift Z / Shift X | Time acceleration on/off. Each press of Shift Z, like each click on the cockpit TIME button, goes faster (ACCEL, ACCEL x2, ACCEL x3, up to three times the plain acceleration), then back to normal time; Shift X returns to normal time at once. Acceleration ends automatically when a radar detects the aircraft or a weapon is released, unless *Keep time acceleration* is checked in the options. |
| STPT | F7 | Waypoints. |
| ORD | F10 | Mission orders. |
| COM, IFF | - | Not used. |

## 4.3 Warning lights

The lights are dark when inactive. Left: **MASTER CAUTION** (missile warning), **STALL**
(airspeed below stall speed, blinks), **TRACK** (an enemy radar tracks the aircraft), **IR**
(an infrared missile is in flight) and **LAUNCH** (a radar-guided missile is in flight).
Right: **ENG FIRE** (fire on board), **ENGINE** (engine damage), **FLCS** (fire control
damage), **JAM** (jammer damage: ECM and IRJ fail) and **AV** (avionics damage). The caution
lights at the top of the right slope: **FUEL** (fuel system damage), **BD** (bay door damage:
the doors stay open); the others are not used.

A fire on board also sounds the fire warning siren until the fire is out (with realistic damage
a fire burns out or blows the aircraft up; with game damage it burns on, leaking fuel). A damaged aircraft
trails smoke (grey, black when badly hit), and flames while it burns.

## 4.4 Gear, aircraft systems and targeting (left slope)

The gear handle (its arm shows the gear position: down = gear down) with the gear lights left
of it (an aircraft outline with a green lamp at each wheel while the gear is down), the caps
under them, and below them ahead of the throttle the target buttons. The **BAY** cap is under
the left MFD.

| Button | Key | Function |
|---|---|---|
| Gear handle | 6 | Landing gear. |
| FLAPS | 9 | Flaps: extend over about 3 s; more lift and a higher angle of attack limit, about 20 % lower stall speed. |
| BRAKE | 0 | Wheel brakes on the ground (both sides; pedals can brake each side by itself, chapter 1.4), speed brake in the air. |
| AUTO | 7 | Autopilot: flies to the current waypoint. |
| BAY | 8 | Weapon bay doors open/close. Weapons can only be released with open bays. |
| NEAR | T | Lock the nearest target ahead. With the classic avionics it looks in the HUD mode as it is, and leaves it: AIR picks aircraft, GND ground and sea targets, NAV either (a mission objective first, then the nearer). With the modern avionics AIR or GND mode depends on the selected weapon. |
| NEXT | B | Select the next target. With the classic avionics: aircraft in AIR, ground and sea targets in GND, either in NAV. |
| NONE | Shift B | Clear the target. No automatic acquisition until the next target or camera key; the targeting pod looks at the current steerpoint. |
| WPN | Space | Select the next weapon, after the last one the gun. |
| DTL | Alt D | Detail level. |

The selected weapon is released with Enter, the gamepad's A button or the right VR trigger while
the hand holds the stick.

## 4.5 Countermeasures (right slope)

| Control | Key | Function |
|---|---|---|
| CHAFF | 2 | Release chaff. The counter shows the remaining stock; the lamp on the right lights on release. |
| FLARE | 1 | Release a flare. |
| DECOY | 5 | Release a decoy. |
| ECM | 4 | Radar jammer on/off (lit when on). |
| IRJ | 3 | IR jammer on/off (lit when on). Switches itself off after 20 s of continuous use and must cool down. |

## 4.6 Fuel, thrust and the radar bar graph

![Bottom strip](images/panel_bottom.png)

Under the right MFD, right of the fuel quantity: **FUEL** (fuel in lbs divided by 10) with the
**LOW FUEL** lamp (blinks below bingo fuel) and **THRUST** (in percent); under them the
**EGR/EAR radar bar graph** (described in chapter 7.2) with the **EMV** warning lamp (lit for
2 s after each detection).

Bingo fuel, below which every aircraft's low-fuel light (BINGO, LOW FUEL) blinks and the
helicopters' displays list LOW FUEL, is about what gets that aircraft home with a reserve:

| Aircraft | Fuel (lbs) | Bingo (lbs) |
|---|---|---|
| F-117A, F-16C | 10,000 | 2,000 |
| Tornado IDS | 11,000 | 2,500 |
| A-10C | 10,700 | 1,800 |
| AV-8B | 6,000 | 1,500 |
| UH-60A, AH-1Z, RAH-66 | 2,400-2,600 | 400 |
| OH-58D | 750 | 150 |
| CH-47F | 6,800 | 1,200 |

## 4.7 The in-flight menu

**Esc** (also Pause, Alt P, the gamepad's Start button, the **MENU** cap of the F-117A's up-front
display or the F-16C's **MENU** key) opens the menu and pauses the flight: in VR a screen in front of the pilot, on
the desktop over the middle of the window. In VR, touch an
entry with a fingertip and pull the trigger, or use a thumbstick and A / X. On the desktop, click
an entry or use the arrow keys and Enter (gamepad: d-pad and A). Esc, BACK or the gamepad's B go
back a page; on the first page they close the menu.

| Entry | Function |
|---|---|
| Resume | Closes the menu (as does Esc again). |
| Save mission | Single missions only, while still in the aircraft: saves the flight as it is (the world, your aircraft, route, stores and the flight's record); LOAD in the single mission screen flies it on (chapter 1.2). Views, MFD pages and the kneeboard start afresh. |
| Load mission | Single missions only: the list of saves over the menu (LOAD, the pencil to rename, DELETE); the one loaded replaces the flight under way, paused. |
| Restart mission | Single missions only (not career sorties): asks first, then flies the mission again from its start with the same route, stores, aircraft and realism switches. |
| Options | The pages of the main menu's OPTIONS (chapter 1.3) that apply in flight, below. |
| Key guide | The keys as bound, the mouse or the VR controllers. Type to keep only the keys whose description holds the text (any case); Backspace deletes, the field's X or Esc clears it. In VR, a fingertip on the field and the trigger open a keyboard on the screen: touch a key and pull the trigger to type, DONE closes it. |
| End mission | Ends the flight and goes to the debrief. |

| Page | Entries |
|---|---|
| Game | *HUD*, *Avionics*, *Auto trim*, *Keep time acceleration*, *Tooltips*, *Cockpit size* (VR only, 70-150 %: the size of the cockpit and the world in the VR headset). The flight model, the recordings and Tacview are set in the main menu. |
| Graphics | *Shaders*, *Shadows*, *Point lights*, *Time of day*, *Anti-aliasing*, *Sun and moon* (with the classic time of day), *Auto scenery detail* (in VR), *Scenery distance* and *City-light distance* (7–30 km, left / right or the < > arrows). |
| Effects | The effect switches of OPTIONS > GRAPHICS: shake, flashes, barrage, night lighting, NVG, snow, mist, cloud shadows, sunbeams, vapour, polygonal explosions, night sky; VGA colours, scanlines and pixelize. |
| Display | *Fullscreen*, *Vertical sync* and *Frame rate limit* (desktop, not in VR). |
| Sound | The *Master*, *Engine*, *Effects*, *Warnings*, *RWR*, *Radio* and *ATC voice* volumes and *Radio ducking* in steps of 10 % (left / right or the < > halves), *Engine low-pass*. |
| Controls | *Mouse flight* (desktop): relative or absolute (chapter 1.4), *Head tracking* (desktop) and *Tracker mouse look*, *Keys and joystick*: the input mapping (chapter 1.4) over the view, in VR on a panel in front of you (point a controller, the trigger clicks); DONE returns to the menu. The key guide. |

Changes apply at once and are saved as the defaults for the next flight.

## 4.7a Your wingman, the AWACS and the radio menu

Switch **WINGMAN** on (the loadout window's footer for single missions and the career, the
LOADOUT step of a campaign briefing) and an AI wingman flies the mission with you: the same
aircraft with the same stores. In a campaign its stores come out of your base's stock as yours
do, and with the *Airframe losses* rule its loss costs the friendly side an aircraft.

It joins you from behind once you are a few hundred feet up and flies **spread** (abeam on your
right, a little back) or **in trail** (behind you); a helicopter's wingman keeps closer. In
formation it fights off enemy aircraft that come near you. If it carries anti-radiation missiles
(HARMs, Shrikes or Sidearms) it fires one at a SAM site that launches at you, then rejoins.

A helicopter's wingman lifts off beside you and keeps about 120 m off your right side (300 m in
trail). It flies as high over the ground as you do, never lower than about 20 m, and stays with you
in a hover. It catches up even when you fly faster than the AI's helicopters usually go. It takes
on enemy aircraft only with Stingers, and only those that come within about 4 km. *Engage my
target* sends it after the vehicle or point your targeting pod marks.

Press **\\** for the radio menu (beside the HUD, in the headset too), then the station to call:
**1** your wingmen (while one flies with you or is on his way), **2** the AWACS, **3** the
controllers (ATC, while their radio is on), **5** the ground crew (in an aircraft that starts on
their carts, the F-4E and the F-14B, standing still on the ground: chapters 16.11 and 16.12). Then a number makes the call.
**\\** again closes the menu. The calls can also be said (4.7b).

The panel beside the HUD writes what is said on the radio and the intercom (yours, the
wingmen's, the AWACS's, the controllers', Paddles's and your crew's) in the game's language. The
voices say the same calls in English, whatever that language. *Radio messages in English* (OPTIONS
> SOUND, under *Spoken ATC*) writes the menu and the calls in English too.

The wingmen's calls:

| Key | Call | What it does |
|---|---|---|
| 1 | Engage my target | Your air lock; else your ground lock or the targeting pod's point |
| 2 | Engage SAMs | An anti-radiation missile at the SAM site firing at you, else at the SAM radar ahead most worth it (the farthest-seeing for how far off it is). Only offered while it carries anti-radiation missiles |
| 3 | Cover me | Hunts enemy aircraft farther round you |
| 4 | Rejoin | Back on your wing |
| 5 | Return to base | Goes home and lands |
| 6 / 7 | Go trail / Go spread | Changes its station |
| 8 | Engage ground | Goes for the enemy's ground targets within about 20 km of you (vehicles, guns, SAM sites, ships, your mission's targets), one after the other, the nearest first |
| 9 | Engage air | Goes for the enemy's aircraft within about 36 km of you until there are none left |
| 0 | Engage target type | More of what you have targeted. With a tank under your targeting pod it attacks the armour within about 10 km of it, with a SAM site locked the SAMs and guns there; the same for trucks, ships and buildings. With an aircraft locked it takes that kind of aircraft (aeroplanes, helicopters or drones) |

Calls 8, 9 and 0 are standing orders: it keeps attacking until nothing is left in reach or it has
nothing left to attack with, then rejoins by itself. *Rejoin* calls it off earlier. Several wingmen
pick different targets. It fires anti-radiation missiles at radars while it carries any, its other
stores at the rest.

It answers over the radio: *Copy*, *Engaging*, or why it can't (no target, no HARM, Winchester).
If you land or eject it goes home.

The AWACS (*Magic*; *Disco*, the EC-121, in an era before the AWACS) sees every enemy aircraft
in the air within 150 miles of you:

| Key | Call | What it answers |
|---|---|---|
| 1 | Request picture | How many groups of enemy aircraft there are (aircraft within 5 miles of each other are one group) and the nearest three: bearing and range from you, altitude (*angels* in thousands of feet, *low* under 1000 ft), and aspect (*hot*: coming at you, *flank*, *beam*, *cold*: going away) |
| 2 | Bogey dope | The same for the nearest group |
| 3 | Request reinforcements | Turns up to two friendly fighters already in the air within about 100 miles toward you. In a single mission without any, a pair takes off from the friendly field nearest you (twice a mission). They stay with you and fight the enemy aircraft that come near you. *Help is already on the way* while some are |
| 4 | Nearest friendly base | The nearest friendly field or carrier still open: its bearing and range |

The controllers:

| Key | Call | What it answers |
|---|---|---|
| 1 | Request approach | Within about 30 miles of the nearest field the recovery (chapter 7.9) starts at once; farther out approach gives you a heading and the range, and takes you on when you get there |
| 2 | Request weather | The tower's wind, visibility, ceiling and whether the field is VFR or IFR |

## 4.7b Voice orders

Every call of the radio menu can be said instead of picked: the wingmen's, the AWACS's, the
controllers', the ground crew's and the orders to the AI in your aircraft's other seat. Most of
the cockpit's keys can be said too (*Cockpit commands* below). It works on
the desktop and on Android, not in the browser. The speech is recognized on your computer by
OpenAI's Whisper (tiny, multilingual): nothing you say is sent anywhere.

**Setting up.** In OPTIONS > SOUND, under *Voice orders*, download the speech model (65 MB, once;
kept in the `speech` folder of your files, appendix B, *DELETE* removes it). The microphone and its
gain are the radio's, on the same tab. Then choose when the game listens:

* **Push-to-talk** (the default): hold the voice order key, **U**, say the call and let go. A
  joystick or VR controller button can be mapped to *Voice order* in the CONTROLS dialog (none is
  by default).
* **Automatic**: say the call at any time, it is taken when you pause. The game does not listen
  while the radio talks, nor while you talk to the other players (CapsLock). Wear a headset,
  or the game's sounds and the people in the room get into the microphone.
* **Off**.

On a touch screen there is no voice order button: use *Automatic* (or map a gamepad button). On
Android, allow the game the microphone in the system's app settings first.

The radio menu does not have to be open. Say the line as the menu shows it in your language,
without what is in brackets, alone or after whom you call (*LIST OF COMMANDS*, under *Voice orders*,
shows every line, in the language listened for).

| Station | Say, for example | You may start with |
|---|---|---|
| Wingmen | "Cover me", "Engage ground" | "Two", "Wingman" |
| AWACS | "Request picture", "Bogey dope" | "AWACS" |
| Controllers | "Request weather" | "ATC", "Tower" |
| Ground crew | "Connect ground power" | "Ground crew" |
| Other seat | "Next waypoint", "Hold fire" | "Crew", or their station: "Pilot", "RIO", "WSO", "Gunner"... |

*Voice orders in English* has you say the English lines whatever the game's language (Irish
players always do: Whisper does not know Irish).

The panel beside the HUD shows *LISTENING* while the key is held. A call understood is made as if
picked on the menu: you hear it on the radio and get the answer. Otherwise the panel says why: what
was heard is not a call, nothing was heard, or the call can't be made now (no wingman, no
anti-radiation missile for *Engage SAMs*, no ground crew in flight...). In automatic mode what is
not a call is ignored without a word.

**Cockpit commands.** The gear, the flaps, the weapons and countermeasures, the targets, the
waypoints, the HUD, map and MFD pages, the cameras, the time acceleration... Say the command alone:
"Gear", "Flaps", "Fire weapon", "Tactical view". Some have two ways to be said ("Landing gear").
It does what its key does: a switch flips, a throttle step steps once, and nothing happens where
the aircraft has no use for it (in a helicopter the collective is held, so *Throttle up* and
*Throttle down* do nothing). The panel shows *Voice: Gear* once done. *LIST OF COMMANDS* shows all
97, by group, in the language listened for.

* A phrase that is also a radio call is the call when somebody there can take it: "Next waypoint"
  asks the other seat of a two-seater, and presses the key in a single-seater.
* *Fire weapon* and *Menu* are only taken under the voice order key, so that nothing overheard
  launches a weapon or pauses the flight. *Fire weapon* must also be heard clearly.
* Left to the keys: what is held (stick, rudder, trim, cursor, view pan), ejection, emergency
  jettison, the engine cut-offs and quitting.

## 4.8 The kneeboard

A kneeboard lies on your left thigh: look down to read it. Its tabs: **BRIEF** (orders,
objectives, weather, armament, rules of engagement), **ROUTE** (each leg's bearing, distance and
time), **MAP** (the route and the SAM ranges) and **TARGET** (recon photos of the primary and the
secondary target with the grid coordinates of the ground targets, the A-6's keyboard takes
them, a close-up of the primary target and the intelligence summary). Achieved objectives are ticked.

* Desktop: click a tab; **K** shows the board large over the view and turns its pages; **Esc** puts it away (a second Esc opens the menu).
* VR: touch a tab with a fingertip; **K** or the *Kneeboard* action hides or shows it. Squeeze
  the grip with a hand on the board to pick it up and leave it floating in the cockpit.

## 4.9 The MFD pages (classic avionics)

Most panels have two multi-function displays (MFDs); the F-117A and the Tornado have three. The
F-117A's right MFD is the large centre display, the Tornado's sits high under the HUD, and the third
MFD of both starts on the HSI (4.11; with the modern avionics it shows any format). With the **classic avionics** (menu: Classic /
Modern, Avionics) they show the low resolution pages described here; the **modern avionics** are in
chapter 4.10. The labelled buttons above and below each screen select the pages and their
functions. The button of the active page is lit.

| Left MFD buttons | Function |
|---|---|
| MAP / TAC | Select the page (key F3 toggles). |
| NUP / HUP | Map orientation: north up or heading up (Alt F3). |
| ZM- / ZM+ | Zoom out / in (Alt X / Alt Z). |

| Right MFD buttons | Function |
|---|---|
| TC | Tracking camera. |
| WAY | Waypoints (F7). |
| WPN | Weapons (F5). |
| ORD | Mission orders (F10). |
| FLIR | Thermal camera on/off (F6). |
| Lower row | Page functions, see below. |

<table>
<tr>
<td width="50%"><img src="images/mfd_map.png" alt="MAP"><br>
<b>MAP</b> - Top-down map of the theater with the own aircraft (triangle), the route and
waypoints, airbases and ground objects. A scale bar is shown at the bottom left. During a radar
sweep, the map shows the radar's coverage (chapter 7.3).</td>
<td width="50%"><img src="images/mfd_tac.png" alt="TAC"><br>
<b>TAC</b> - Heading-up tactical display with a grid (spacing shown at the bottom). Own aircraft
in blue. Other aircraft are shown as triangles pointing in their direction of flight: red at
the same altitude (±1000 ft), dark red below, yellow above. Missiles are shown as short lines;
radar sites, airbases and targets as icons.</td>
</tr>
<tr>
<td><img src="images/mfd_tc.png" alt="TC"><br>
<b>TC</b> - Tracking camera. Shows the current target with its name, range, bearing and
zoom factor. AHD / RGT / REAR / LFT (keys / , . M) point the camera ahead, right, rear or left;
each press also picks the nearest object in that direction. The last bottom button sets the zoom
(AUTO by range, then 1X..6X; also `[` / `]`).</td>
<td><img src="images/mfd_way.png" alt="WAY"><br>
<b>WAY</b> - Mission time and waypoint table: distance, flight time and ETA for each waypoint,
and a fuel bar (reserve green, needed white and blue, used black). WP- / WP+ (PgUp / PgDn)
select a waypoint. F8 edits it (red): keypad 8 / 2 / 4 / 6 move it over the MAP, 9 / 3 select
the last / next one; F7 leaves. RST (Shift F8) restores the original route. In the cockpit the bezel buttons of the MFD's side edges do the same: down the left edge UP, DN, LFT, RGT move the selected waypoint and RST resets the route; on the right edge WP+ / WP- (top) select the waypoint and MOV (bottom) is F8, lit while the page is in edit mode. The slew and RST buttons work in edit mode only (they are blank before). The classic cockpit has them too, as arrows (up, down, left, right, reset) down the left edge of the right MFD and MOV at the bottom of its right edge.</td>
</tr>
<tr>
<td><img src="images/mfd_wpn.png" alt="WPN"><br>
<b>WPN</b> - The weapons carried and how many are left; the selected one is highlighted.
SEL (Space) selects the next weapon, after the last one the gun; the button next to it shows
the bombsight mode, CCIP or CCRP, and switches it (Alt F2).</td>
<td><img src="images/mfd_ord.png" alt="ORD"><br>
<b>ORD</b> - Mission orders: primary objective (yellow), secondary objective (red), landing
base (green).</td>
</tr>
<tr>
<td><img src="images/mfd_flir.png" alt="FLIR"><br>
<b>FLIR</b> - The tracking camera as a black-and-white thermal picture: aircraft, vehicles and
buildings appear bright.</td>
<td></td>
</tr>
</table>

## 4.10 Modern avionics

With the modern avionics the general-purpose MFDs can show five F-16 style formats, chosen with the
bottom row of bezel buttons: **HSD**, **HARM**, **TGP**, **MAP** and **SMS**; the third MFD
(Tornado) offers **HSI** in place of TGP. The F-117A has the dedicated sensor display described
below. On the aircraft with a radar the left MFD's row
is **HSD**, **FCR**, **GM**, **TGP** and **MAP** (chapter 5.5). The buttons' functions are written on the display next
to them (lit = selected); the bezel caps are blank. Choosing a format another MFD shows swaps
the two. F3 cycles the left MFD through HSD, MAP
and HARM; F5 / F10 bring up SMS, the camera keys the TGP (F6 too, switching its FLIR on or
off with each press), F7 the waypoint table.

**F-117A infrared sensors (realistic variant).** With modern avionics the middle MFD is reserved for **FLIR**
(below the windshield) and **DLIR** (the underside sensor). Both always show infrared.
The side displays start on HSD and SMS; their bottom buttons offer HSD, HSI, MAP, SMS and WPN,
with the other formats, including RCS and ORD, available through their format menus. **SMS**
(F5) keeps store selection and the existing release settings; its **WPN** button opens the
selected weapon's page. **WPN** shows the SIGINT receiver when the pod is selected in GND mode,
or the existing HARM emitter display and controls when HARM is selected. Other stores have no
WPN functions yet. **ORD** (F10) is a separate mission-orders page. Stores, orders and waypoint
shortcuts use a side display. The sensor page cannot be swapped out or moved to a side MFD.

The green-tinted centre screen's top buttons are **FLIR**, **DLIR**, zoom, **AREA / SRCH** and **SOI**;
the bottom buttons are **SLV**, **CZ**, **ZM-**, **ZM+** and **LOCK**. **AREA** stabilization
is selected by default. F6 switches between FLIR and DLIR. Switching sensors during a track
keeps the same world aim point and zoom, so acquire ahead with FLIR and hand over to DLIR as
the target moves underneath. **CZ** cues the steerpoint in AREA; **SLV** reacquires the
selected target.

**HRZ** is on OSB 20, the uppermost button on the left edge, and **SP** on OSB 19 just below
it, numbering clockwise from the top-left button. **SP** clears the target lock and
looks along the selected sensor's fixed direction (forward/down for FLIR, steeply down for
DLIR). **HRZ** is available only in FLIR and points straight along the aircraft's nose,
following pitch. Switching from HRZ to DLIR selects DLIR's SP direction. The status line
shows SP or HRZ while that preset is active, and the corresponding button is highlighted.

Presets preserve the **AREA / SRCH** selection. Slewing leaves the preset and uses that mode:
**AREA** holds the ground location as the aircraft moves; **SRCH** holds camera angles
relative to the aircraft. Neither automatically acquires an object. While freely slewing or
holding an area, changing AREA / SRCH changes stabilization without jumping the sight line.
While a preset or target track is active, it selects the mode to use after leaving it.
If AREA has no ground intersection, the camera holds its angles until ground comes into view.

Slew directions follow the picture: right aims toward its right edge, up toward its top,
including in DLIR through an overflight or while banked. The crosshair stays centred as the
scene moves past it. **LOCK** makes the sensor the SOI and attempts to acquire a visible
target near the crosshair (**SLV** for a site, **PNT** for a vehicle). If none is present, the
current mode is retained. Repeated LOCK presses keep an established track. **Drop target**
(Shift+B by default) releases it and returns to the selected AREA / SRCH mode at the current
aim; slewing off a tracked target also returns to that mode. A masked sight line or a view of
the sky cannot acquire a target.

The nose and window edges can cover part of the picture. **MASKED** means the aircraft blocks
the sight line; **GIMBAL LIMIT** means the desired point is beyond the sensor's mechanical
reach. Pitch and bank affect both. A blocked moving track becomes **MEM**, a fixed last-seen
point: it stops receiving optical position updates and cannot make a new sensor designation
through the obstruction. Restore coverage, switch sensors, then use SLV to reacquire the
designated target, or LOCK to acquire a visible target near the remembered point.
An existing simulation target/weapon cue is retained, but laser-guided bombs steer only while
**DLIR** actively tracks that designated target (**SLV** or a vehicle **PNT**) with an unmasked,
in-limit sight line and clear weather visibility. A blinking **L** at the upper right of the
DLIR picture indicates automatic lasing while one of your laser-guided bombs is in flight;
a lock alone does not blink the L. It stops after the last bomb hits or expires.
FLIR, AREA, SRCH, SP, HRZ and MEM do not illuminate.
Slewing off, switching to FLIR, masking or losing the track interrupts guidance; restoring an
active DLIR track resumes it. Dropping the lock stops guidance, and changing it requires DLIR
to cover the new target. F9 still enables ILS instruments and brings up the HSI alongside the
sensor, without replacing its picture with an unrestricted runway view. The Retro F-117 retains
its original tracking-camera/TGP pages and implicit laser guidance. Classic avionics also retain
their original tracking-camera pages.

The optical centres and viewing envelopes are approximations, not verified historical IRADS
specifications. The picture uses a geometric aperture mask rather than the exterior model's
opaque decorative sensor windows; the parameters live in `src/f117/aperture.rs`.

**Weapons by master mode.** With the modern avionics each weapon belongs to a HUD mode, as in
the F-16: the air-to-air missiles (AIM-9, AIM-120, Stinger) to **AA**, the bombs, Mavericks,
HARMs, rockets and the other air-to-ground stores to **AG**, the gun to either. Space steps only
through the weapons of the mode you are in, and changing the mode (F2, the AA and AG buttons,
nearest target) selects one of the new mode's weapons. In **NAV** nothing fires, the gun
included; the trigger then tells you which mode to select. The camera and the fuel tanks work in
every mode. With the classic avionics every weapon can be selected and fired in any mode.

| Format | Top row buttons | Shows |
|---|---|---|
| HSD | DEP / CEN, RNG-, range, RNG+, SOI | Horizontal situation display, heading up: range rings (the range in km is the outer ring), the route with the current steerpoint ringed, SAM sites with their missile's reach as red threat rings, hostile (red) and friendly (green) aircraft, ships (hull symbols, red or green; armed ones with their threat ring), missiles, the mission targets (cyan diamonds); the locked target is boxed. |
| HARM | ALL / SAM / AIR, SOI | The radars painting the aircraft, like the RWR: at their bearing, the most dangerous nearest the centre (chapter 3.2). |
| TGP | FLIR, zoom, SP, CZ, SOI | The targeting pod (tracking camera), see below. The pod's mode (SLV / AREA / PNT / SP) is shown bottom left, the zoom bottom right (AUTO: by range). |
| MAP | NUP / HUP, ZM-, ZM+, WAY | The moving map in muted colours; WAY switches to the waypoint table (SOI; the side edges have UP, DN, LFT, RGT, RST, WP+, WP- and MOV): while it is the SOI, the keypad moves the waypoint being edited (F8). |
| SMS | WPN, ORD, SEL, CCIP / CCRP | Stores (WPN): the inventory by station, mirrored pairs on one row, the selected store highlighted, the bombsight mode and the **release program** down the sides: RP+ / RP- set how many bombs one release drops (1-4, a *ripple*), SPC+ / SPC- the spacing between their impacts (25-500 ft, 100 by default). ORD: the mission orders. |
| HSI | WP-, WP+ | Horizontal situation indicator (chapter 4.11). |
| FCR | CRM / STBY, RWS, SOI; range, scan width, bars down the left, elevation down the right | The A-A radar's B-scope (chapter 5.5). |
| GM | GM / STBY, RNG-, range, RNG+, SOI; SAR and GMT down the left | The ground map radar (chapter 5.5). |

**Sensor of interest (SOI).** The HSD, HARM display or TGP with the white frame is the SOI (its
SOI button, or Alt S to move it). Its cursor moves with the **sensor/cursor slew** controls:
keypad 8 / 2 / 4 / 6, the left VR thumbstick or two bound joystick axes. **Lock cursor target**
(keypad Enter, left thumbstick click or a bound button) locks what is under the cursor: an
aircraft, a ground object, a ship or a radar. Held on the HSD or HARM display it opens a 4×
magnified window; letting go locks. The zoom keys zoom the SOI: Z / X, `]` / `[` and Alt Z /
Alt X all change the HSD range or the TGP's zoom, whichever is the SOI. Slewing the HSD's, the
ground map's or the A-A radar's cursor past the top edge steps the range out, past the bottom edge
steps it in, one step each push. On the A-A radar's scope, past the left edge narrows the scan a
step and past the right edge widens it. The cursor stays on its target as you turn.

**Targeting pod.** The TGP format and how to work the pod (SLV, AREA, PNT, SP, CZ, zoom and
locking with it) are in chapter 5.2. The HSD shows where the pod looks: a green diamond on its
ground point with a dashed line from the aircraft.

## 4.11 The HSI page (third MFD)

A heading-up compass rose with the heading boxed above it. WP- / WP+ select the previous / next
steerpoint.

* Green **course arrow**: the leg to the current steerpoint. Its middle part, the **deviation
  bar**, shows how far you are off the course (one dot 2.5 km, two dots 5 km).
* Small green triangle: TO (along the arrow) or FROM (once the steerpoint is passed).
* Cyan **bearing pointer**: points at the steerpoint.
* Left: steerpoint number, distance (km), ETA. Right: bearing, course, ground speed (kt).


---

# 5. SENSORS AND TARGETING

A weapon is only as good as the lock you give it. This chapter covers finding and locking targets:
the basic procedure, the targeting pod, and the helmet sights.

## 5.1 Finding and hitting a target

![Ground target locked](images/targeting.png)

The picture shows a ground target locked in GND mode: the HUD box marks the target, the TC page
shows the target (here *Gutersloh Airbase*, 0.9 km), and the GND lamp is lit.

**Procedure**

1. Select the weapon with **WPN** (Space). The HUD shows it at the bottom left.
2. Lock a target: **NEAR** (T) for the nearest target ahead, **DESG** (N) to designate,
   **NEXT** (B) to step through targets. The camera keys (/ . , M) also select targets in
   their direction.
3. F-117A: open the bay doors (**BAY**, 8). The other aircraft carry their stores outside (the
   RAH-66 opens its doors itself).
4. Release with Enter (gamepad A, VR: right trigger) when **LOCK** is steady. In the F-117A and the
   RAH-66 releases fail with *Bay closed* (the Comanche opens its doors by itself);
   with a bank angle above about 67°, or on the ground (*Insufficient Altitude*).
5. Close the bay doors. Open doors increase the radar signature (chapter 7.1).

**Bombing:** free-fall and retarded bombs have two release modes; CCIP is the default. Switch
with Alt F2, the F-16's **A-G** button pressed again in AG mode, or the CCIP / CCRP button on the
weapons page. The HUD shows the mode at the bottom left (in AG mode).

* **CCIP** (continuously computed impact point): put the pipper at the end of the bomb fall line
  on the target and release with Enter. Free-fall bombs need a dive or some height to bring the
  pipper into the HUD; low and level, retarded bombs do.
* **CCRP** (continuously computed release point): lock the target (NEAR, DESG, NEXT or a display
  lock), steer the flight path marker onto the azimuth steering line and hold Enter (or the
  trigger): the bomb is released by itself when the solution cue reaches the flight path marker,
  i.e. when the target passes the release point. Pressing Enter does not release the bomb in
  CCRP; without a target the HUD says *No target designated*. Let go of the button to hold
  the release. With the targeting pod slewed off the lock, CCRP aims at the pod's point.
* **Ripple**: the SMS page's release program (chapter 4.10) drops up to four bombs per release,
  spaced along your track; in CCRP the stick is centred on the target.

**Gun:** select it with **WPN** (Space) after the last weapon, or fire it with Backspace
whatever is selected. Hold the trigger (Enter, gamepad A, VR: right trigger) with the target in
the gun pipper (chapter 6.3). The real F-117A has no gun: only the Retro F-117 has one.

**Weapon view:** Shift F4 follows your newest missile or bomb in flight from behind (above a
falling bomb); pressed again it switches to your next weapon in flight. After the impact the camera
stays on the explosion and slowly pulls back for 10 seconds, then returns to the view you came
from. The right mouse button orbits around the weapon and the mouse wheel zooms.

Ground targets under cloud cannot be designated (*Target obscured*). IR and optical seekers
(AIM-9, Maverick, laser-guided bombs) need a clear line of sight.

With Sidewinders selected in the air-to-air HUD mode you hear the seeker: a low growl while it
searches, a higher growl once the locked target is in its view (the LOCK oval), and a
steady high tone when the target is in range: fire.

**Weapons**: the stores, their ranges and how to deliver each one are in chapter 6; locking
with the targeting pod and the helmet sights in chapter 5.

## 5.2 The targeting pod

The F-16C and the F-117A carry a targeting pod (TGP) with the modern avionics; its picture is the
**TGP** format on an MFD (chapter 4.10). With the classic avionics the TC page shows the same
camera, pointed only by the camera keys. On the AH-1Z, the RAH-66 and the OH-58D (its mast-mounted sight) the pod is always working, with or without
its format on a display. The pod's picture shows in the forward cockpit view, not while you look
left, right or back.

**Bringing it up.** The TGP button under an MFD, or a camera key: `/` `.` `,` `M` point it
ahead, rear, right or left and pick the nearest object that way; T (nearest target) does the
same ahead. F6 brings up the TGP and switches its thermal picture (FLIR) on or off with each
press. B (next target) moves the pod onto the next target without bringing up the page; N
(designate) leaves it where it looks, Shift B (clear) points it at the current steerpoint (as CZ,
without locking what is there).

The format's top row: **FLIR** (black-and-white thermal picture), the **zoom** (AUTO or 1X..6X),
**SP** (snowplow), **CZ** (cursor zero, blank in A-A) and **SOI**. Bottom left the pod's mode,
bottom right the zoom; the cross in the middle is where the pod looks.

| Mode | The pod... | How you get there |
|---|---|---|
| **SLV** (slaved) | looks at the locked target. Without a lock it looks where the camera keys turned it, about 10° below the horizon (the AH-1Z's and RAH-66's look where you look, chapter 5.4). | Every target key (T, B, the camera keys), every lock on a display. |
| **AREA** | turns with the slew controls, steadied against the aircraft's motion. | Slew with the pod the SOI. |
| **PNT** (point) | holds the ground point it looks at, wherever the aircraft flies. | A moment (0.15 s) after the slew stops, on a ground point within 40 km. Above the horizon or farther, it stays in AREA. |
| **SP** (snowplow) | looks straight ahead and about 9° down, turning with the aircraft, holding nothing; the locks are dropped. | SP with the pod the SOI. Slew from there, or press a target key. |

**Finding and locking a target with the pod:**

1. Make the TGP the **SOI** (its SOI button, or Alt S until the white frame is on it). The pod
   only slews while its format is up and it is the SOI.
2. Point it near the target: **CZ** turns it to the current steerpoint (on a strike that is the
   target) and holds it there; a camera key turns it to a quarter; SP puts it ahead of the nose.
3. **Slew** onto the target: keypad 8 / 2 / 4 / 6 (and the diagonals 7 / 9 / 1 / 3), the left VR
   thumbstick, or the two joystick axes bound as *Sensor/cursor slew X/Y* (chapter 1.4). Full
   deflection turns the pod about 28° a second at 1X, half that at each zoom step (under 1° a
   second at 6X), so zoom in for the last bit. Beyond 3 km the response is finer around the
   centre and a held slew starts slowly, building up to full rate within a second: tap it for
   small corrections.
4. **Zoom**: the zoom button steps AUTO, 1X .. 6X; `[` / `]` zoom out and in, and so do Z / X
   while the pod is the SOI. 1X shows about 17°, each step half of that; AUTO zooms in one step
   each time the range doubles from 500 m.
5. **Let go.** The pod holds the point on the ground (PNT) and locks nothing by itself: a
   Hellfire fired now goes for that point.
6. Press **Lock cursor target** (keypad Enter, the left thumbstick click in VR, or a bound
   button). Within 30 m of a vehicle, building or site the pod snaps onto it and locks it: the
   HUD goes to GND and the pod to SLV, following the lock. An anti-aircraft gun can't be locked;
   the pod just holds on it. On a **moving tank or IFV** the pod point-tracks the vehicle as it
   drives, and the lock follows it until it is destroyed. With nothing that near it locks the
   object nearest the pod's point within about 125 m, else the ground point itself
   (*GROUND POINT*), and the pod follows the lock (SLV). In SP it locks the
   ground ahead of the snowplow line; in SLV the button does nothing. Under a cloud the HUD says
   *Target obscured* and nothing is locked.

The pod turns about 170° either side of the nose, 100° down and 29° up from the airframe. Where
it looks shows on the HUD and the helmet visor (a small circle with a dot) and on the HSD (a green
diamond with a dashed line from the aircraft).

**Which weapons use the pod.** The **Hellfire** flies to wherever the pod looks, lock or no lock
(chapter 6.5). The **Maverick**'s and the Hellfire's launch zones are measured to the pod's
point when you have slewed it off the lock. The laser-guided **GBU-12** does not need the pod: it
guides on the locked target however it was locked, as long as you can see it (chapter 6.6). Every
other weapon uses the lock, which the pod is one way to make.

## 5.3 The F-16C's helmet (HMCS)

The F-16C's pilot wears a helmet-mounted cueing system (HMCS), the AH-1Z's, RAH-66's and OH-58D's crews a full
helmet-mounted display (5.4). The other aircraft have neither. The symbology is drawn on the visor,
40° wide and 30° high, wherever you look in the cockpit (also in the look left, right and rear
views), and lies on the world like the HUD's. After a cold start the HMCS has to be switched on and
aligned first (chapter 16.6.5).

**Where you look** is the helmet sight:

- **Desktop:** hold the right mouse button and move the mouse (up to about 150° either side);
  the wheel zooms meanwhile.
- **Head or eye tracking** (chapter 1.4): the tracker turns the view and the sight with it; Home
  recentres.
- **VR:** Your VR headset orientation.

**The HMCS shows** the horizon, the boxed airspeed (left) and altitude (right), the route's
waypoints (the current steerpoint larger, with its number), the locked target (a box on a ground
target, a diamond on an aircraft; off the visor an arrow points towards it), where the targeting
pod looks, and with Sidewinders selected the seeker's circle. It has no aiming cross.

**Locking an aircraft by looking at it (Sidewinder):**

1. Select the **AIM-9** (Space) and the **AIR** mode (F2, or the F-16C's A-A button).
2. Look at the aircraft. The seeker's 6° circle follows your eyes up to 40° off the nose.
3. The seeker locks the aircraft nearest the middle of the circle by itself (no button): a
   diamond on it, and the growl rises. It must be in sight, not behind a cloud.
4. Keep looking at it. The steady high tone says it is in range: fire (Enter). Look away and the
   seeker loses it as it leaves the circle.

The seeker does not tell friend from foe: in multiplayer it locks other players as readily. A
lock you made yourself (T, B, the HSD cursor) is kept: the circle then sits on that target
instead of following your eyes, and the lock is not dropped when you look away.

The helmet only aims the Sidewinder. The AIM-120 locks with the HUD keys and the HSD, ground
targets with the target keys, the displays and the pod (5.2); the F-16C's pod does not follow the
helmet.

## 5.4 The AH-1Z's and RAH-66's helmet (HMD)

The AH-1Z's, the RAH-66's and the OH-58D's visor shows everything the HMCS does except the waypoints, and:

- a **cross** where you look: the line of sight that a helmet-slaved gun follows;
- the turret gun's **pipper** while the gun is slaved to the helmet, where its rounds go; at the
  visor's edge it blinks, crossed out, when the target is beyond the turret's reach;
- the gun line under the cross while the gun is selected (`GUN 510 HMS` / `GUN 510 TGP`).

**The pod follows your eyes.** Without a lock their pod (SLV) looks wherever you look;
with one it looks at the lock. So:

- **A Hellfire fired without a lock goes where you are looking** (and keeps following the pod,
  so keep looking at the target until it hits).
- **To lock a ground target by looking at it:** look at it, nudge the slew with the TGP the SOI
  (the pod goes to AREA from your line of sight), let go and press **Lock cursor target**: it
  locks what is there (5.2, step 6). T and B also pick targets in the
  pod's direction.
- **Aircraft** lock as on the F-16C: the Sidewinder's seeker follows your eyes (5.3).

**The turret gun** is two entries in the weapon cycle (Space): **GUN HMS**, the turret pointing
wherever you look, then **GUN TGP**, the turret following the pod; the next press goes on to the
missiles. The turret turns 110° either side, 50° down and 20° up.


## 5.5 The radar (FCR and GM)

The F-16C, the F-22A, the Tornado, the AV-8B and the RAH-66 carry a radar, worked from the MFDs with
the modern avionics. On these aircraft the left MFD's bottom row is **HSD, FCR, GM, TGP, MAP**:
**FCR** is the air-to-air radar, **GM** the air-to-ground ground map. The master mode brings the
right one up by itself: the first time you select **A-A** the left MFD shows the FCR, and with
**A-G** the GM, as its sensor of interest (SOI). Each master mode remembers how you set up its
displays after that.

**The radar gives you away.** While it is not in standby the radar transmits, whether its page is
up or not, and every radar warning receiver around hears it: it adds 28 to your EMV. The top left
button of either page (**CRM** on the FCR, **GM** on the ground map) switches it to **STBY**, and
press it again to switch it back on. In standby the radar is silent and the GM picture stops updating.
Enemy aircraft then show on the HSD, the MAP and the war map only where a friendly radar, a
friendly site or a friendly aircraft sees them (the datalink). Aircraft without a radar, such as
the F-117A, always have the full picture.

The radar's cursor works like the HSD's (chapter 4.10): slew it with keypad 8 / 2 / 4 / 6, the
left VR thumbstick or the slew axes, and push it past the top or bottom edge to step the range out
or in. **Lock cursor target** (keypad Enter) locks what is under the cursor when you let go of it.
Hold it to see a 4× magnified window first. A press while something is locked drops the lock.

### The A-A radar (FCR)

![The FCR in search (40 nm, A6, 4 bars): a contact's brick ahead, the cursor with the altitudes the scan covers at its range](images/mfd_fcr.png)

The FCR is drawn as a **B-scope**: azimuth across (60° either side of the nose), range up from the
bottom. The beam sweeps left and right across the scan width, one row (bar) higher or lower each
way. Every aircraft it sees leaves a **brick** where it was, kept for two sweeps and dimmer the
second; friendly aircraft are green. The scan is stabilised: its width is measured from your
heading, its elevation from the horizon, whatever the aircraft does.

| Button | Does |
|---|---|
| **CRM** / **STBY** (top left) | Radar on (combined radar mode, range while search **RWS**) or standby. |
| **RNG+** / range / **RNG-** (left) | The scope's range: 10, 20, 40, 80 or 160 nm. |
| **A6** / **A3** / **A1** (left) | The scan's width: 60°, 30° or 10° either side of the nose. |
| **4B** / **2B** / **1B** (left) | Bars: rows in the scan, 2.2° apart. A 4-bar scan across A6 takes about 7 s. |
| **EL+** / elevation / **EL-** (right) | The antenna's elevation, -20° to +20° in steps of 2°. |
| **SOI** (top right) | Makes it the sensor of interest. |

Across the scope the **artificial horizon** banks with the aircraft. Carets under and left of the
scope show where the antenna points. Next to the cursor, the two numbers are the highest and lowest
altitudes (thousands of feet) that the scan covers at the cursor's range. Raise or lower the
antenna until the target's altitude is between them.

**What it sees.** A fighter is detected out to about 40 nm (74 km), and a drone only within
about 10 nm. The edge of detection varies from sweep to sweep. Hills and mountains between you
and the target hide it. Looking down at a target flying across the beam (little speed towards or
away from you) loses it in the ground clutter, the **notch**: an enemy that turns to put you on
its wing can vanish from the scope.

**The lock.** Locked, the radar stops scanning and follows the target alone (single target
track). The target becomes a filled square with its heading line and its altitude, and across the
top of the scope you read its aspect, heading, closure and ground speed. Locking an aircraft puts
the HUD in A-A mode.

### The ground map (GM)

![The ground map at 40 km: hills bright where they face the radar, a locked ground target boxed, the cursor below](images/mfd_gm.png)

The ground map is a wedge with your aircraft at its apex (the cyan triangle). The beam sweeps
60° either side of the nose, left, right and left again, and a caret over the outer arc shows where
it is. Each pass paints the ground into the picture, which stays fixed to the ground until the beam
passes over that spot again. The dashed arcs are range marks. The range is 5, 10, 20, 40 or 80 km
(**RNG-** / **RNG+** on the top row).

Reading the picture:

- **Slopes facing you** return brightly; those facing away are dim. Ground hidden behind nearer
  hills lies in the **radar shadow** and stays black.
- **Water** reflects the beam away and is black, so coastlines, rivers and lakes stand out.
  **Concrete** (runways) is dark. Woods are brighter than fields, and **buildings** are brightest
  of all: towns show as bright clusters.
- **Targets** (sites, vehicles, ships, buildings) show as bright returns. A moving vehicle's return
  jumps from one pass to the next.
- The picture has **speckle** and grows blurrier with range, as the beam widens.
- Steerpoints show on the map (the current one ringed), a diamond marks where the targeting pod
  looks, and the locked target is boxed.

Lock a return with the cursor to make it your target: the pod (TGP) looks at it, and your weapons
use it as they would any other lock. The GM is the way to find targets at night, in
cloud or beyond the pod's reach. Map the area from a distance, lock what you find, then put the
radar in standby for the run-in.

### Moving targets (GMT)

**GMT** (left side of the GM page, along the bottom on the F-15E) switches the ground map to **ground
moving target** mode, and back again. The radar then drops everything that stands still, the ground
included: the scope is black but for a green mark on each vehicle under way and each ship under way.
A column that halts disappears after a few seconds. The marks are locked like any other return. Hills
still hide what is behind them. GMT and SAR exclude each other: switching one on ends the other.

---

# 6. ARMS AND EQUIPMENT

## 6.1 Rules for every weapon

- **HUD mode:** air-to-air weapons in AIR, all others in GND. T (nearest target) switches to
  the selected weapon's mode by itself with the modern avionics; with the classic ones it looks
  for its target in the mode as it is (aircraft in AIR, ground and sea in GND, either in NAV)
  and leaves it unchanged.
- **Release:** the F-117A's bay doors open (*Bay closed*, except the fuel tank; the RAH-66 opens
  its own; every other aircraft carries its stores outside), bank under 67°, and in the air (*Insufficient Altitude* on
  the ground or the deck). At most four of your weapons fly at a time: a fifth press uses up a
  round without firing it. Each shot comes off the bay or station with the most rounds left.
- **Lock:** a guided air-to-ground missile is given its target at launch only while the LOCK
  lamp is on (the target in front of you and within its range); fired without, it flies on
  blind. The HARM only takes a radar, the Penguin and the Harpoon only a ship.
- **Clear sky:** the Sidewinder, the Maverick, the Hellfire and the laser-guided bombs need to
  see their target: none of them can be aimed at a target under a cloud. Radar weapons see
  through clouds.
- **Effect:** each weapon works better against some targets than others: a hit with too light
  a weapon may leave the target standing (*Ineffective*). The HARM only kills radars, the
  Durandal and the mines runways; the Maverick and the Hellfire are best against armour,
  launchers and radars; the GBU-12 and the CBU-72 do well against nearly everything.
- **Secondary explosions:** factories, power plants, headquarters, depots, refineries, oil rigs and
  ships go on blowing up for some ten seconds after the hit: smaller blasts here and there in the
  wreck. They do no further damage, but tell you from afar that the target is gone.
- **Guns on the ground:** gun rounds never bring down a building, a runway, a bridge or a
  shelter. Against vehicles, launchers, radars, parked aircraft and boats each round that strikes
  wears the target down: a truck takes about three 20 mm hits, an infantry fighting vehicle about
  eight; heavier rounds (the Tornado's 27 mm, the AV-8B's 25 mm, the A-10's and the AH-64's 30 mm)
  take fewer, the OH-58D's .50 cal twice as many. Only the A-10's and the AH-64's guns destroy
  tanks.
- **Aiming the gun:** with realistic damage a round hits only what its path passes through: an
  aircraft's own outline (span, length and height, turned as it flies), a vehicle's hull along
  its heading, a parked aircraft, launcher, radar or boat where it stands. Every round that
  strikes counts. With classic damage a round brings down an aircraft it passes within 60 to
  150 m of (by the opponents' skill) and strikes now and then what it lands near.

**The launch zone.** With a missile selected and a target locked, the HUD's scale shows the
range at which it can reach the target: a line from the shortest to the longest range with a
caret at the target's range, and for air-to-air missiles a box for the no-escape range (the
target can't outrun the missile even if it turns away at launch). The zone is worked out by
flying the real missile from your present speed, altitude and pitch, so climbing, diving and
speeding up move it. **SHOOT** blinks while the caret is in the zone, **TOO CLOSE** inside the
shortest range. The guided bombs have no zone: their cue is *IN RNG*.

**Realistic and classic guidance** (the *Guidance* switch, chapter 1.2). Classic missiles turn in
fixed steps and fly until their fuel time runs out. Realistic missiles fly proportional
navigation to the collision point, burn their motor for the real one's burn time (the smoke trail
ends with it) and then glide, slowing with every turn; they must see the target within 30° of
their nose to lock on. In a campaign or a coop game the server's setting applies.

## 6.2 Ranges and who carries what

The ranges are those the LOADOUT page gives for each store (in level flight at 450 kt, ballistic
bombs at 500 kt); a missile reaches farther from higher and faster, and an air-to-air missile
farther head-on.

| Weapon | Against | Range | Launch / release height | Carried by |
|---|---|---|---|---|
| AIM-9M Sidewinder | Aircraft (IR) | 1-12 km | Any | F-117A*, F-16C, Tornado, A-10C, AV-8B, AH-1Z (wingtips) |
| AIM-120A AMRAAM | Aircraft (radar) | 1-38 km | Any | F-117A*, F-16C, Tornado (wing rails) |
| AIM-174B (from 2024) | Aircraft (radar, fire and forget) | 3-112 km | Any; it lofts against a distant target | F/A-18E (wing pylons 3, 4, 8, 9, one each) |
| MICA IR (from 2001) | Aircraft (IR) | 1-22 km | Any | Rafale (wingtips, wing and fuselage stations) |
| MICA EM (from 2001) | Aircraft (radar, fire and forget) | 1-36 km | Any | Rafale (wingtips, wing and fuselage stations) |
| FIM-92 Stinger | Aircraft (IR) | 1-6 km | Any | RAH-66 (6 per bay door), OH-58D (2 per pylon) |
| AGM-88A HARM | Radars | 9-50 km | 5,000-20,000 ft | F-117A, F-16C, Tornado |
| AGM-122 Sidearm | Radars | 1-10 km | Any; pops up below 1,000 ft | AH-1Z, AH-64D (wingtips), RAH-66 (1 per bay door), AV-8B (rails, outer pylons) |
| ALARM (from 1990) | Radars | 9-32 km at a locked radar; loiters over any other point | Any | Tornado (wing pylons, forward shoulder pylons) |
| AASM Hammer (from 2008) | Ground (GPS/INS, rocket boosted) | 2.5-14 km from low level, up to 55 km from high up | Any | Rafale (three on each inner wing pylon, one on the middle wing pylons and the centreline) |
| Penguin 3 | Ships | 6-14 km (classic guidance 13-14) | 100-500 ft | F-117A, F-16C, Tornado |
| AGM-84A Harpoon | Ships | 6-41 km | 2,000-5,000 ft | F-117A, F-16C, Tornado, AV-8B (inboard) |
| AGM-65 Maverick | Ground (TV) | 5-10 km | 2,000-5,000 ft | F-117A, F-16C, Tornado, A-10C, AV-8B |
| AGM-114 Hellfire | Ground (laser, the pod's spot) | 4-8 km | 2,000-3,000 ft | AH-1Z (16), RAH-66 (3 per bay door), OH-58D (2 per pylon) |
| GBU-12 Paveway | Ground (laser) | 1.5 km to 2.5 × height (14 km from 15,000 ft) | 15,000-25,000 ft | F-117A, F-16C, Tornado, A-10C, AV-8B |
| Mk 20 Rockeye II, CBU-72 FAE | Ground (laser) | 1.5 km to 2.5 × height (3.7 km from 3,000 ft) | 3,000-5,000 ft | F-117A, F-16C, Tornado, A-10C, AV-8B |
| Mk 82 LDGP | Ground | 5-11 km short of the target | 3,000-20,000 ft | F-117A, F-16C, Tornado, A-10C, AV-8B |
| Mk 122 Fireye | Ground | 0.9-2.2 km short | 100-500 ft | F-117A, F-16C, Tornado, A-10C, AV-8B |
| Mk 20 Rockeye, Mk 35 | Ground | 1.1-1.6 km short | 300-1,000 ft | F-117A, F-16C, Tornado, A-10C, AV-8B |
| Mk 82 Snakeye, ISCB-1 mines | Ground | 0.9-1.3 km short | 200-500 ft | F-117A, F-16C, Tornado, A-10C, AV-8B |
| BLU-107 Durandal | Runways | 0.9-1.3 km short of the runway | 200-500 ft | F-117A, F-16C, Tornado, A-10C, AV-8B |
| JP233 | Runways, vehicles, parked aircraft | A 500 m strip behind you, from overhead | 1,000 ft or lower | Tornado (forward shoulder pylons) |
| Hydra 70 rockets | Vehicles, troops, soft targets | 1-5 km, by the rocket reticle | Hover to a shallow dive | AH-64D, AH-1Z (19-tube pods on the wing pylons), OH-58D, A-10C, AV-8B (7-tube pods) |
| APKWS rockets | Vehicles (laser) | Up to 6 km with the pod on the target | Hover to a shallow dive | As the Hydra 70 |
| SIGINT POD | Recon target | DLIR collection: 8–15 km, 20–60 seconds | Any | F-117A |
| IR/optical camera | Recon target | Photos from 2-8 km | Any | Retro F-117, F-16C, Tornado, A-10C, AV-8B (centreline) |
| 20 mm gun | Air and ground | Up to 2 km (ground: 4 km) | Any | All but the F-117A (the Retro F-117 has it) and the UH-60, OH-58D and CH-47 (510 rounds) |
| M3P .50 cal pod | Air and ground | Up to 2 km (ground: 4 km) | Any | OH-58D (500 rounds per pod, along the nose) |

\* Not on the F-117A (the Retro F-117 carries them). Which station of each aircraft takes which store is in chapter 3; the
LOADOUT page greys out what a station can't carry.

## 6.3 Air-to-air: Sidewinder, AMRAAM, Stinger and the gun

**AIM-9M Sidewinder.** Infrared: it needs to see the target (no cloud between) and locks without
radar. Select it in AIR mode; the HUD locks the nearest aircraft within 4 km ahead by itself, T
locks the nearest one ahead, B steps outwards. With the F-16C's or the AH-1Z's helmet, look at
the target instead (chapter 5.3). Listen to the seeker: a low growl while it searches, a higher
growl once it sees the locked target, a steady high tone in range. Its motor burns 5 s; fire it
inside the launch zone.

**AIM-120A AMRAAM.** Radar guided: lock with T, B, NEXT or the HSD cursor (no line of sight
needed, clouds don't matter). It is the long-range weapon: fire from the launch zone's longest
range inwards, the no-escape box for a sure kill against a manoeuvring target.

With realistic guidance it **lofts** against targets beyond about 6 km: it climbs (14° to 34°,
steeper for farther targets), flies high where it loses little speed and dives on the target.
**Pull up 10-20° before a long-range shot**: the missile has less climbing to do and the zone on
the HUD grows. Its motor burns 8 s, then it glides.

**FIM-92 Stinger** (RAH-66, OH-58D). A very short range infrared missile from the Comanche's bay doors or the Kiowa Warrior's pylons: 1-6 km,
farther head-on. It locks and is aimed like the Sidewinder, by the helmet or the HUD keys, and its seeker
growls the same way. The doors open when you fire and close again four seconds after the last shot.

**Gun.** Select it after the last weapon (Space) or fire it with Backspace whatever is selected,
and hold the trigger. 510 rounds. The rounds leave at 1050 m/s plus your airspeed and drop; with
an aircraft locked put it in the gun pipper (SHOOT flashes within 2 km, the arc around the pipper
unwinds with range, chapter 4.1). Against the ground the pipper shows where the rounds hit within
4 km. A round counts as a hit within 150 m of its target against green opponents, 60 m against
elite ones.

## 6.4 HARM and the anti-ship missiles

**AGM-88A HARM.** Kills only radars: SAM sites and the radar of a ZSU-23-4 Shilka.
Lock a radar on the **HARM** display (modern avionics): it shows the radars that are painting you,
the most dangerous nearest the centre; ALL / SAM / AIR filters them. Put the cursor on one and
press Lock cursor target: the HUD goes to GND with the site locked. T and B also lock radar sites.
Fire from 9-50 km, from 5,000 to 20,000 ft; a high, fast launch reaches farthest. A radar must be
on the air to show on the HARM display, so the HARM is fired at sites that are looking for you:
fire before they see you, from beyond their missile range (chapter 13.2).

**Firing blind.** A HARM, Shrike or Sidearm fired with no radar locked (or at one that has gone
silent) is not wasted: its seeker goes on listening as it flies, and homes on the first radar that
transmits within about 20 degrees of its nose (*HARM homing on …*). Fire it toward a site you expect
to switch on; if none does, it flies on until it falls. This needs realistic missile guidance (the
default); with classic guidance an unlocked missile flies straight on.

**In the A-6C**, which has no HARM display, the HARM's seeker works like the Shrike's (chapter
16.1): it takes the nearest transmitting radar ahead by itself, **B** steps to the next one, **T**
goes back to the nearest, and the radar it has is boxed on the RWR.

**MICA** (Rafale). The Rafale's air-to-air missile in two versions with one airframe: the **MICA
IR** with an imaging infrared seeker (it growls and follows the target like a Sidewinder; flares draw
it off) and the **MICA EM** with an active radar seeker (fire and forget, like the AMRAAM, a little
shorter reaching). Both pull harder than either thanks to their thrust vectoring.

**AASM Hammer** (Rafale). A 250 kg bomb with a guidance kit on its nose and a rocket motor in its
tail kit. Released, its motor burns for four seconds and then it glides like the JSOW to the point
it was aimed at (the targeting pod's ground point or the ground lock, else the mission's primary
target) and dives onto it. From low down its motor takes it some 14 km, from high and fast some 55
km; too far or too close (2.5 km) it stays on its pylon (*AASM: target out of range*).

**ALARM** (Tornado). The RAF's Air Launched Anti-Radiation Missile, with two ways of attacking.
With a radar locked that it can reach (on the HARM display, or in GND mode with T or B) it flies
straight at it like the HARM (**direct mode**). Fired at anything else, the targeting pod's ground
point, an object, a radar out of its reach or one that is silent, or with nothing locked at all, it
goes into its **loiter mode** over that point (with nothing locked, a point some 15 km straight
ahead): it climbs on its motor until it is 30,000 ft above the point, opens a parachute there and
hangs under it, nose down, for about 30 seconds while its seeker listens below. When an enemy radar
comes on the air underneath it, close enough to reach in a free fall steered by its fins (out to
the side no farther than about 0.6 times its height above the radar), it cuts the parachute away
and falls onto that radar. If no radar comes on before the half minute is over, it destroys itself
in the air. Fire it into an area the enemy defends, then let them switch on: the loiter shot
punishes a radar that waits until you are close. The weapon view (Shift F4) watches it from the side
while it hangs under its chute.

**AGM-122 Sidearm** (AH-1Z, AH-64D, RAH-66, AV-8B). A Sidewinder with a radar seeker in place of its
infrared one: the attack helicopters' and the Harrier's own anti-radiation missile. Like the HARM it
homes only on a radar that is transmitting, but it reaches only some 10 km and its warhead is small.
With a Sidearm aboard the **HARM** display is offered too (modern avionics): lock a radar on it as
for the HARM, or in GND mode with T or B, and fire inside the zone.

**Visual mode.** Selected in GND, the Sidearm's seeker works like the Sidewinder's: its circle
shows on the HUD along the boresight, or, with a helmet-mounted display (AH-1Z, AH-64D, RAH-66),
it follows your eyes as far as the seeker head turns (40 degrees off the nose). Put the circle on
a radar that is transmitting and the seeker locks it by itself: you hear it growl, a higher
growl with a radar in the circle, and the steady tone once it is within reach (the LOCK lamp
steady). It holds the radar while it stays in the circle, even through a moment's silence, and
loses it when it leaves; a radar behind a hill it cannot hear. A lock made on the HARM display
it looks at instead, wherever your eyes are.

Fired **below 1,000 ft** above the ground, as from a helicopter hiding behind the trees, it runs its
**pop-up** program: it climbs away from the ground toward the radar, pushes over and dives onto it
from above. The farther the radar, the higher it climbs and the steeper it comes down: some 30
degrees from 5 km, 45 from 9 km. Close in it has no room to climb far and comes in
flatter. Fired from higher up it flies straight at the radar like the HARM.

**Penguin 3** and **AGM-84A Harpoon.** Ships only: lock the ship (T, B or the HSD cursor; ships
show from far out on the HSD) and fire inside the zone. The Penguin is a short-range weapon for a
low run, 6-14 km from 100-500 ft, its motor burning all the way. The Harpoon flies 6-41 km on its
turbojet, from 2,000-5,000 ft. Fire from outside the ship's SAM range where you can (chapter
10.4).

## 6.5 Maverick and Hellfire

**AGM-65 Maverick.** A TV guided missile against anything on the ground, best against armour,
launchers and radars. It needs a clear view of the target. Lock it in GND mode (T, B, the HSD
or the pod), and fire with the LOCK lamp on and the caret in the zone: 5-10 km, from 2,000-5,000
ft. With the pod slewed off the lock the zone is measured to the pod's point, but the missile
flies at the lock.

**AGM-114 Hellfire** (AH-1Z, RAH-66, OH-58D). Laser guided: it flies to wherever the targeting pod
looks and follows the pod as it moves, so **keep the pod on the target until it hits**. It needs a
line of sight to the spot. SHOOT shows when the spot is in the zone, with or without a lock. In
the AH-1Z the pod follows your eyes without a lock (chapter 5.4), so you can fire just by
looking at the target. Range 4-8 km, from 2,000-3,000 ft.

**Lobbing a Hellfire.** With realistic guidance it flies straight along your nose for up to 1 s
before turning to the spot, and its motor burns only 2.5 s. Against a distant target, raise the
nose until the caret is in the zone and SHOOT shows: the missile climbs, coasts farther and comes
down from above. A level shot from a low hover runs out of speed about 7 km out.

## 6.6 Laser-guided bombs: GBU-12, Rockeye II, CBU-72

The GBU-12 Paveway, the Mk 20 Rockeye II and the CBU-72 fuel-air bomb glide down to the
**locked ground target**, steering all the way. The laser is assumed to be yours: the bomb guides
as long as you can see the target, whichever way you locked it (T, B, N, the HSD or the pod; the
pod's picture is not needed), and a cloud between you and the target leaves it falling blind.
Changing the lock in flight sends the bomb to the new target. With the modern **F-117A IRADS**,
illumination additionally requires an active, unmasked **DLIR** track of that same designated
target (chapter 4.10); its blinking **L** confirms illumination. AREA and MEM do not lase.

1. Lock the target in GND mode. The HUD shows the azimuth steering line and the release cue.
2. Fly the flight path marker onto the steering line and bring the target into range: the LOCK
   lamp lights within 5 times your height, **IN RNG** shows within 2.5 times the height (at
   least 1.5 km).
3. Release with the LOCK lamp steady, and keep the lock (and the target clear of clouds) until
   the bomb hits. In the modern F-117A, keep DLIR tracking with its **L** blinking as well.

The GBU-12 is dropped from high up (15,000-25,000 ft: 14 km from 15,000 ft, 18 km from 25,000 ft),
out of reach of the guns and MANPADS; the cluster bombs from 3,000-5,000 ft.

## 6.7 Unguided bombs

Free-fall bombs (Mk 82 LDGP, Mk 122 Fireye) and retarded and cluster bombs (Mk 82 Snakeye, Mk 20
Rockeye, Mk 35, ISCB-1 mines, Durandal) are aimed with the bombsight, CCIP or CCRP (chapter 5.1).
Free-fall bombs keep their speed and land far ahead (about 4,000 ft from 500 ft at 450 kt).
Retarded bombs slow down within seconds and fall steeply, landing behind you, so they can be
dropped low: 200-1,000 ft, about 1 km short (table in 7.2). Lofting a bomb throws it farther; the
CCIP pipper always shows where it would land.

**Durandal** and the **ISCB-1** mines are for runways: release on the runway's line, 0.9-1.3 km
short, from 200-500 ft. A bomb that goes off close under you damages your own aircraft: don't
release free-fall bombs low and slow.

**JP233.** The Tornado's airfield attack dispenser, a 6.5 m container on a forward shoulder
pylon (it covers the aft one on its side too: loading one empties the other). It is not
dropped: press fire over the target and for two seconds it throws its load down out of its
tubes as you fly on; the empty container stays on its pylon. Each press starts one dispenser,
so a second press at once lays both together. Its 30 SG-357 cratering bomblets and 215 HB-876
mines come down on small chutes, scattered over a strip some 500 m long behind you, the bomblets
along the middle and the mines spread wider. Fly straight and level, low, along the runway or over the
column: it refuses above 1,000 ft over the ground.

- **Runways**: three cratering bomblets on a runway put it out of action. Run along the runway's
  line, not across it, and start the dispenser just short of the threshold or the point you want.
  In a campaign every crater more, and every mine on the runway, makes the repair longer (9.8).
- **Vehicles and parked aircraft**: a bomblet landing by a vehicle (18 m) or a parked aircraft,
  launcher or radar is likely to destroy it.
- **Mines**: those that come down by a vehicle fire at once; the rest lie for a minute or two and
  fire at the first enemy vehicle that drives up, then blow themselves up. Columns caught on the
  move drive into them.

Low and level over an airfield is where its guns are: an attack with the JP233 is an attack
the defences have to be down for, or that comes in under them fast.

## 6.7a 70 mm rockets: Hydra 70 and APKWS

**Hydra 70.** Unguided 70 mm rockets in pods: nineteen to a pod on the attack helicopters' wing
pylons, seven on the OH-58D's pylons and the jets' wing stations. A press of the trigger fires a
pair, one from each side; keep it held and they ripple, a pair every quarter second. They leave
along the nose, burn for a second and then fall, so aim with the **rocket reticle**: the ring with
four ticks on the HUD (AG mode) and on the helicopters' helmet display shows where a rocket fired
now comes down, the slant range under it and the time of flight over it; IN RNG blinks inside
5 km. Each rocket scatters a little, so they are for an area: vehicles, troops, launchers and
radars in the open. From a hover the reticle sits low and far; a shallow dive brings it up to
the target and keeps the scatter short.

**APKWS.** The same rocket with a laser seeker. Put the targeting pod on the target and fire along
the nose: after a moment each rocket turns onto the pod's laser spot, and it keeps steering as
long as the pod stays on it. Cheap enough to fire one pair per vehicle.

## 6.8 Camera, fuel tank and cargo

**SIGINT POD (F-117A).** A fictional bay-mounted intelligence collection package, using
DLIR to identify and track the recon target. In GND mode, select the pod and open **WPN** on a
side MFD. Press **Enter** or the page's **PWR** button to toggle it on or off, then open the bay
and lock the assigned target in DLIR. WPN shows collection progress and why collection is
paused; the center MFD keeps the sensor picture. A running signal trace grows with received
strength: peaks cross the dashed **THR** line when in collection range. Blocked tracking shows
only low noise; the pod off shows a flat line. SIGINT symbology appears only in GND mode with
the pod selected. Changing pages or selecting another store does not turn off collection.
The pod needs an unmasked target track;
AREA, SRCH, MEM and FLIR do not collect. Clouds/weather, loss of track, closed bay doors and
exceeding the slant-range limit pause collection. Progress is kept separately for each
objective, including when switching targets or turning the pod off. Once switched on, it
continues working if another store is selected. Collection does not require the laser or a
bomb in flight. Open doors increase your radar visibility throughout the pass.

| Opponents | Maximum slant range | Valid collection time |
|---|---|---|
| Green | 15 km | 20 seconds |
| Regular | 12.5 km | 30 seconds |
| Veteran | 10 km | 40 seconds |
| Elite | 8 km | 60 seconds |

Completion satisfies the recon objective and grants the usual campaign intelligence. A new
sortie starts with the pod off and no collected progress. The Retro F-117 and classic avionics
retain the legacy camera procedure below.

**IR/optical camera.** For reconnaissance objectives: open the bay, bring up the camera page (TC
or TGP), lock the recon target and put the nose on it (the camera looks about 10° down). The HUD's cue walks you through it
(*SELECT CAMERA*, *OPEN BAY*, ...) and says *TARGET IN VIEW - SHOOT* when a photo counts: within
8 km against green opponents, down to 2 km against elite ones. Each press of Enter takes a frame.

**Fuel tank.** Releasing it transfers its 1,900 lb into the aircraft's tanks (no bay doors
needed).

**Special cargo.** Release on *Drop supplies now*, within 4 km of the drop zone. The C-5's supply
pallets go out over its cargo ramp, with the ramp down (chapter 3.12).


---

# 7. TECHNIQUES AND TACTICS

The aircraft and the weapons are only half of the story. The other half is the enemy's sensors:
its radars, its fighters' radars and the eyes of its gunners. This chapter explains how they find
you and what you can do about it.

## 7.1 How a radar finds you

**SIGNAL AND EMV.** Each sweep of an enemy radar produces a *signal* against your aircraft. Your
aircraft has its own *electromagnetic visibility*, the **EMV**. You are detected when
**signal + EMV is more than 100**.

Your **EMV** grows with:

- **Altitude**: the higher you fly, the larger it is.
- **Speed**: 500 kt adds about 13.
- **Bank angle**: a 90° bank adds 32, as the radar sees the whole underside.
- **Open bay doors**: +24. An aircraft carrying its stores outside (the F-16C, the A-10C, the
  Tornado, the AV-8B) counts as an F-117A with its bays always open.
- **Your own ECM jammer**: +16. A jammer is a radio transmitter, and it can be heard.

The radar's **signal** depends on:

- **Distance**: it falls off steadily with range and reaches zero at the radar's maximum range.
- **The ground under you**: open sea gives the strongest echo, normal land less, hills half of
  that. Over **mountains** no radar can pick you out of the clutter.
- **Height above the radar**: an aircraft high above a nearby radar is in the blind cone over it.
  At 10,000 ft above a site, a radar closer than about 10 km can't see you.
- **Height above the ground**: below 100 ft (150 ft in the Tornado) a ground radar starts losing you in
  the ground clutter, and the lower you go the less it sees. Airborne radars look down unhindered.
- **Your aircraft's shape**: in the campaign the F-117A returns about five eighths of the usual signal.
- **Aspect and radar type** (7.4).
- **The enemy's skill**: Veteran and Elite crews get more out of their radars.

**WHAT DETECTION MEANS.** A detection raises the site's alert level, sounds the radar warning,
lights the EMV lamp and stops time acceleration. A site that stays alerted raises a theater-wide
alarm, starts tracking you (the **TRACK** lamp) and fires when you are within its missile's lock
range. After repeated detections the HUD reports *Radar ID*: they know who you are. A signal
below the threshold only produces a short tone, and each sweep that misses you lowers the
site's alert level again.

Enemy fighters that have found you on radar still have to see you to identify you: about 8 km by
day and 4 km at night, never through cloud.

## 7.2 The radar bar graph (F-117A)

![Radar bar graph](images/panel_bottom.png)

The F-117A shows the contest between radar and stealth on two strips of LED segments under its
right MFD:

- **EGR** (upper strip): the signal of the last **ground** radar sweep.
- **EAR** (lower strip): the signal of the last **airborne** radar sweep.

The radar's signal lights segments from the **left, in yellow**. Your own EMV lights segments from
the **right, in green**. Segments lit by both turn **red**: the two add up to more than 100 and
**you have been detected**. The gap between yellow and green is your margin. In the picture an
airborne radar (lower strip) is sweeping the aircraft; the bars don't meet, and it doesn't see
it.

The classic cockpit shows the same values in one gauge: the EMV as a red bar from the right (the
blue remainder is the margin), the EGR and EAR signals growing from the left over it. The other
aircraft have no bar graph: they rely on their radar warning receivers (chapter 3.2).

## 7.3 Radar coverage on the map

![Radar coverage on the MAP page](images/radar_map.png)

During each sweep the MAP page draws the radar's coverage as a circle around it. The radius is the
distance at which that radar would detect you **with your current EMV**: if your aircraft symbol is
inside the circle, you are detected. A searching radar draws a full circle; an alerted ground site
a 90° sector pointing at you. Ground radars are dark red (weak), red (strong) or yellow (detected),
airborne radars cyan (not detected) or white (detected). In the picture you are outside an
airborne radar's cyan circle and unseen.

## 7.4 Pulse and Doppler

| Type | Used by | Sees best | Sees worst |
|---|---|---|---|
| **Pulse radar** | SA-2, SA-5, SA-8B, SA-11, SA-13, SA-N-5, SA-N-7, Rapier, Tiger, Seacat; MiG-17, MiG-21, MiG-23, MiG-25, F-4E, F-5, Yak-38 | An aircraft seen from the side (beam aspect) | An aircraft flying straight towards or away from it |
| **Doppler radar** | SA-10, SA-12, SA-15, SA-17, SA-21, SA-22, SA-N-4, SA-N-6, Hawk, OTH radar; MiG-29, MiG-31, Su-27, Su-34, Su-35, F-14, Mirage F-1, IL-76 | An aircraft flying fast, straight towards or away from it | An aircraft flying slowly at right angles to it |

Ground radars sweep all around. Fighter radars only see about 67° either side of the fighter's nose;
the IL-76's airborne radar sees all around.

**Stealth aspect.** The F-22A and the RAH-66, and the F-117A in a campaign, have faceted airframes whose
return depends on where a radar sees them from: small spikes where their edges line up with it, more with
the gear down or the bay doors open, and much more where a bank shows their belly or top to a radar beside
them, or a climb or dive shows it to one ahead or behind. Turn away from a radar rather than banking
towards it. Their **RCS** MFD page shows the shape the radars see.

## 7.5 Staying unseen

- **Keep your EMV low.** Fly low, at moderate speed, with small bank angles. Open the bay doors
  only for the release. Switch the ECM on only against a missile in flight.
- **Use the terrain.** Fly over mountains and hills, through the valleys. Avoid open water near
  radars.
- **Mind the obstacles down low.** Buildings, trees, pylons and power lines are solid. Flying into
  one ends the flight as surely as a mountain (with *Crash protection* it throws you back up).
- **Fly the right aspect.** Nose towards or away from **pulse** radars; at right angles to
  **Doppler** radars, and slow down.
- **Watch the bar graph.** When the yellow and green bars close in on each other, turn, descend or
  slow down.
- **Watch the map.** Keep your symbol outside the coverage circles, and stay out of the forward
  sector of enemy fighters.
- **Keep your distance.** A site beyond its missile's lock range can see you but not engage.
- **Plan the route.** The mission planner (chapter 8.2) shows where each radar would see you at the
  height you plan to fly. Ten minutes there save a lot of chaff later.

## 7.6 Defeating missiles

The **LAUNCH** and **IR** lamps tell you what kind of missile is in the air; the **MASTER CAUTION**
light warns of any missile.

| Guidance | Examples | Countermeasures |
|---|---|---|
| Radar command | SA-2, SA-5, Tiger, Seacat | Chaff; ECM (always works). |
| Semi-active radar | SA-8B, SA-11, SA-15, SA-17, SA-22, SA-N-4, SA-N-7, Hawk, Rapier, AA-6, AA-7, AA-9, AIM-7 | Chaff; ECM beyond a minimum distance. |
| Active radar | SA-10, SA-12, SA-21, SA-N-6, AA-10, AA-12 | ECM beyond a minimum distance; chaff only while flying at right angles to the missile. |
| Infrared, older seeker | SA-7, SA-N-5, AA-2, AA-6 (IR), AA-7 (IR) | Flares; IR jammer (always works). |
| Infrared, newer seeker | SA-9, SA-13, SA-14, AA-8, AA-10 (IR), AA-11, AIM-9 | Flares; IR jammer beyond a minimum distance. With realistic guidance (the default) they lock on from any side and are fired at where you will be; with classic guidance only from behind you. |

The minimum distance for the ECM and IR jammers is about 6 km against Green opponents, 10 km
Regular, 14 km Veteran and 18 km Elite. A **decoy** draws missiles, and the alarm position, away from
you while it is active. A radar-guided missile more than about 8 km from you loses guidance when its
launcher stops tracking you, so breaking the lock (bringing signal + EMV under 100) also defeats
missiles at long range.

With *Real* guidance, energy is the other way out. When a missile's smoke trail ends, its motor has
burnt out: a hard turn away, or a dive into thicker air while it is high, makes it bleed speed until
it can no longer follow.

## 7.7 The guns and the shoulder-launched missiles

With *Air defence: Real* (the default), guns and MANPADS teams defend the enemy's airfields, targets
and towns (chapter 13.3). Except for the Shilka they have no radar: they see you by eye, about
8 km by day, 4 km under a full moon and 2 km on a moonless night, never through cloud. A MANPADS
launch gives no radar warning at all: the first you'll know of it is the IR lamp. At night, the
dark is the F-117A's best armour; by day, stay above 4,500 m or below the horizon of the guns.

## 7.8 Flying low

Low level is where the strike aircraft live, and where most of them die. A few rules:

- **Trim and let go.** With the modern flight model a fly-by-wire aircraft holds the attitude when you
  release the stick; in the others *Auto trim* holds it for you.
- **Watch the radar altitude**, the "R" below the HUD's altitude box under 5,000 ft. The barometric
  altitude doesn't know about the hill in front of you.
- **Let the autopilot fly the route.** Key 7 follows the waypoints; in the Tornado it also follows
  the terrain at 65 ft (chapter 3.4).
- **Turn with the terrain, not across it.** A valley hides you from every radar that isn't in it.

## 7.9 Landing

1. Bring up the **ILS** (F9; the A-6's LAND, the F-14's LDG): the landing guidance on the centre
   display and, approaching the runway, the steering bars on the HUD. Fly the flight path marker
   to where the bars cross to be on the centreline and the 3° glide path. You don't need to
   target the field: the ILS picks up any friendly runway you fly towards from 20 nmi out and
   within 35° of its centreline (an enemy field's runway never guides you).
2. **Gear down** (6), **flaps** (9). Check the gear lights: a green lamp at each wheel.
3. Fly the approach on speed: in the F-16C the AOA indexer left of the HUD shows a green circle; in
   the F-117A the bracket left of the flight path marker should centre on it.
4. Throttle back over the threshold, flare gently, and hold the **brakes** (0) once you are down.
5. In a dynamic campaign, stop on the runway and the ground crew comes out (chapter 9.5).

Helicopters and the Harrier land anywhere flat and friendly: arrive slow, settle onto the ground,
and you're down.

**On a carrier.** The jets land on the angled deck, which points about 9° left of the ship's bow:
line up with its centre line, not with the ship. The glide slope is 3.5°, steeper than a runway's.
On the left edge of the deck, beside the wires, stands the landing lens, the **meatball**: a row of
green lights each side and an amber ball between them. Ball level with the green lights: on the
glide slope. Ball above them: high. Below them: low, and a red ball is dangerously low. Fly the ball
to the touchdown, gear and flaps down, on speed. You don't need to flare or throttle back: whatever
the throttle, the wire catches you as soon as the wheels touch the deck and stops you well before
its end.

The landing signal officer, **Paddles**, talks you down on the radio. Three quarters of a mile out
with the gear down he tells you to call the ball, and you report it with your fuel. Then he calls
what you need: "power" or "you're low", "you're high", "right for lineup" or "come left", "you're
fast" or "you're slow". He stays quiet while you are on the glide slope and centre line. **"Wave
off, wave off"**, with the red lights flashing on the lens, means go around: full power and climb
away. He waves you off with the gear up, with a jet on a waist catapult in the landing area ("foul
deck"), too low close in, or too far off the centre line. Come round for another pass and he calls
the ball again. Paddles is part of *Air traffic control* and speaks with the controllers' voice.

**Air traffic control.** The friendly airfields talk to you on the radio, on the panel next to the
HUD with a click of the squelch. You don't key anything: your own calls go out by themselves
when you get there, in green under your callsign (Nighthawk 1-1, Viper 1-1, Hawk 1-1 and so on;
in coop the last number is yours).

- **Departure.** On the runway you report ready and the tower clears you for takeoff, or lines you
  up to wait while traffic is on final. Through 2,000 ft or 5 km out, departure control lets you
  go on your way.
- **Recovery in good weather.** Heading home within about 20 miles of the field, you call inbound
  and approach sends you to the **initial**, 3 miles out on the runway's centreline at
  1,000-2,000 ft. Report initial, fly over the runway and **break** into the circuit, and turn
  base with the gear down: the tower clears you to land, or tells you to continue while the
  runway is busy. Coming straight in on final with the gear down works too. With the gear up
  inside 2 miles the tower calls "check gear", then sends you around.
- **Recovery in low cloud or poor visibility** (cloud base under 3,000 ft or under 5 km
  visibility). Approach gives you headings and an altitude to an 8-mile final, then the **GCA**
  controller talks you down every few seconds: left or right of course with a heading to fly,
  above or below the glidepath, the miles to touchdown, the landing clearance at 4 miles and
  "runway in sight?" at decision height. "Too low, climb immediately" means exactly that.
- **Helicopters** report ready from the pad and come straight in to the helipad.
- **Diversions.** If your field has been bombed shut or lost, approach sends you to the nearest
  open one, with a heading and the distance, and moves your landing waypoint there.

You can also call the controllers yourself from the radio menu (chapter 4.7a): *Request approach*
and *Request weather*.

The AI aircraft don't listen to the tower; it only works you around them. Air traffic control can
be switched off under *Air traffic control* in the options and the in-flight menu's GAME page.

**Spoken ATC.** The calls can also be heard, through the radio's loudspeaker. No voice comes
with the game: open *Options > Sound > Voices* and download one (60-80 MB each, freely
licensed Piper voices; the dialog shows each one's licence and credit). Choose one for the
controllers and one for yourself, and press *Preview* to hear them. The voices are English and
say the calls in English; the panel writes them in the game's language. VCTK (British) and
LibriTTS-R (American) hold many speakers in one download: pick a different speaker for yourself,
and with *A different controller at each station* the tower, approach and GCA each talk with
their own. Piper voices (`.onnx` with its `.onnx.json`) put into the voices folder by hand are
found too. Their volume is the *ATC voice* slider, under the *Radio* one. Not in the browser version, where the calls stay
text.

## 7.10 When it goes wrong: ejection and rescue

If you crash, the view goes outside at once and shows the aircraft burning for a few seconds before
the MISSION OVER page comes up. **OBSERVE** there watches the world go on from outside the wreck.

The jets have ejection seats; the helicopters don't, so their crews ride it down.

![Waiting for the rescue](images/csar.png)

After a good ejection over enemy territory (Shift-F10, or the ejection handle) the mission goes
on from the ground. The view follows the pilot down and on the ground, and a panel shows the
rescue's progress, with buttons for the signal flare and time acceleration (click them; in VR,
point and pull the trigger).

- A **UH-60** comes from the nearest friendly airfield's alert area. Close in it cannot find you
  without a **signal flare** (the flare key, 1): fire one when it is near (you have three).
- **Mi-24 Hinds** from the nearest enemy airfield search the area. A flare also shows them where you
  are, and a Hind passing close may spot you. If one gets to you first you are captured.
- Wait too long (15 minutes against green opponents, 9 against elite ones) and you are captured.
- Time acceleration (Shift-Z) runs four times faster while you wait. A dynamic campaign runs in
  real time: there the panel has **SKIP EXTRACTION** (Alt-Q) instead, which ends the sortie and
  leaves the rescue to the mission board (chapter 9.9).

Picked up: the mission ends like a parachute landing. Over friendly territory or the sea the
mission ends when the parachute lands.


---

# 8. SINGLE MISSIONS AND THE CAREER

## 8.1 Single missions

A single mission is generated from the options of the single mission screen (chapter 1.2): a theater,
a situation, an opponent, a mission kind and an aircraft. The mission is a fresh one each time:
targets, routes, enemy patrols and weather are rolled anew with NEW MISSION.

| Mission | The job |
|---|---|
| **Strike** | A ground target to destroy, photograph or reach, with a primary and a secondary objective, and a base to land at. |
| **Air to air** | Intercept an enemy aircraft: a transport, a bomber or a fighter patrol. |
| **Strike training** / **Air training** | The same missions as practice: hits do you no harm, **Alt R** reloads your stores, and the points count half. |
| **Combat air patrol** | Defend a friendly airfield or town for the minutes the briefing names against two or three raids of strike aircraft, one after the other; at higher *Opponents* they are larger and fighters come along (none with *Enemy aircraft* off). One bomber that gets through can destroy the place, and the mission fails. It is done when the time is up, or early once every raid is shot down. No ground target. |
| **Intercept** | A package of two to four strike aircraft is on its way to a friendly airfield or town. Primary: shoot them all down (one that gets home has got away). Secondary: the place survives. No ground target. |
| **Close air support** | Enemy tanks and fighting vehicles to destroy, all of them: gathered in groups round a town at the front, or a column driving up and down a road near it. Guns and shoulder-fired missiles go with them, more at higher *Opponents* and *Air defences*. For the A-10, the helicopters (the vehicles are nearer then) and any strike jet. No secondary target. |
| **Drone defense** | Ukraine, Gulf of Finland and Suwałki Gap only: stop a wave of Geran attack drones before they reach a city or a nuclear power plant, then bomb their launch site (chapter 10.2). |

The mission summary and briefing list the objectives, the bases, the weather, the armament and the
intelligence. Read them, plan the route, check the loadout, and fly. *Save mission* in the in-flight menu
keeps a flight to continue later from LOAD.

In the **C-5** the mission becomes an **airlift**: drop supplies to friendly troops, then land the
cargo at the airfield nearest them (chapter 3.12).

In the **AC-130** the mission becomes a **gunship mission**: destroy an enemy column with the side
guns, then the place it came from (chapter 3.13).

## 8.2 The mission planner

![Mission planner](images/planner.png)

*Plan route* in the menu opens the theater map with the mission's route. The targets and the
landing base stay where they are; between them you add, move and remove navigation points:

| Action | |
|---|---|
| Click a leg | Add a point there (up to 16 points). |
| Drag a point | Move it. |
| Right click a point | Remove it. |
| Drag the map, mouse wheel | Pan, zoom. |
| Point at a symbol | Its tooltip: what and where it is. |
| RESET | Back to the briefed route. |

Each SAM site shows its missile range as a dotted red circle and, filled in orange, where its radar would
detect you, flown at the selected profile (*Low* 500 ft, *Medium* 5000 ft or *High* 20,000 ft, at
480 kt with the bay doors shut and wings level; banking, opening the doors, the ECM jammer and
speed make the circles larger). Sites that are off the air are drawn faint. The panel lists the
legs with distance and time and how many km of the route a radar would see. In drone defense
missions the drones' starting points are marked.

Every zoomable map (the planner's, the debrief's flight map, the campaign's war map and AIR
DEFENSE map) shows a **tooltip** for what is under the mouse pointer: what it is (airfield, city,
SAM site, radar, ship, tank, aircraft...), its name, its side and what the mission knows about it
(a site's radar and ranges, a route point's distance and time from the previous one, a target's
type), beside its symbol enlarged (classic or APP-6, as the map draws it). Cities, towns and depots
have one too where the map picture shows them; overlapping symbols are listed together, one under
the other.

In flight the INS and the autopilot follow the planned route. When a target is done, the next
waypoint is the point after it, so the planned way home is flown as well. The planned route also
goes along with *Fly in VR*.

## 8.3 The debrief

![Debrief](images/debrief.png)

After every flight the **debrief** shows the result, the statistics, the points and a rating, and
a timeline of the mission (kills, radar and visual identifications, objectives). Points: primary
objective 100, secondary 50, each aircraft or ground target 10 (+5 for an aircraft shot down
before it saw you), each drone 15; −5 for each identification, −10 for each missile hit; landing
+25, crash −50, captured −100. The sum is multiplied by the difficulty (opponents and situation;
training missions count half).

**Flight map.** *FLIGHT MAP* shows your track on the theater map, coloured by how close the
radars came to detecting you (green out of reach, amber close, red detectable), with the radars
that tracked you and markers where they did, where missiles were fired, where you were hit and
where you scored. Drag the slider or press *PLAY* to replay the flight. *Radar exposure* sums it
up. Drag to pan, wheel to zoom; *RESULTS* goes back.

**Fly again.** After a single mission (not a career sortie), *FLY AGAIN* (or **R**) flies the same
mission again from its start, with the same route, stores and aircraft.

**Recordings.** Every flight is recorded while you fly it, in single missions, careers, campaigns and
online, unless you uncheck *Record every flight* in OPTIONS > GAME. The files are in the `tacview` folder
with your files (on Windows `Documents\My Games\Stealth Mission 89\tacview`, on Linux
`~/.local/share/stealth-mission-89/tacview`; Appendix B), named after the theater, the kind of game and
when the flight began, such as `central-europe_campaign_2026-12-28_14-57-03.acmi`. They are never
deleted by themselves: TOOLS > RECORDINGS shows how much room they take.

**Watching them.** TOOLS > RECORDINGS in the main menu lists them, the newest first. *PLAY* shows the flight
again in the game's world, on the monitor only, not in VR. The bar at the bottom of the screen has:

| Control | What it does | Key |
|---|---|---|
| Time bar | Click or drag to go to any time. The marks are losses: blue for friends, amber for enemies. | Left / Right: 10 seconds, Home / End |
| Play / pause | | Space |
| Speed | From a quarter of real time to 16 times | Up / Down |
| Arrows | The previous or next aircraft for the camera to go with; drag with the mouse to look around it, scroll to zoom | Page Up / Page Down |
| *Free camera* | Fly the camera yourself with W A S D, Q and E | C |
| *HIDE* | Takes the bar away for a clear picture | Esc brings it back |

With the bar shown, **Esc** opens the menu, with the options and *BACK TO RECORDINGS*.

**Tacview.** The recordings are Tacview files (`.acmi`): Tacview opens them too, with your aircraft, the
others in the air, the missiles, the radar sites and airfields. The theater is laid on the globe around
one of its real airbases at the game's scale, so the rest of it lies only roughly where the real places
are. Recordings saved by earlier versions of the game play as well, with fewer details.

**The terrain in Tacview.** By itself Tacview shows the real world's mountains, which are not the
game's: aircraft and vehicles would be inside them. So the game gives Tacview its own terrain:

- On Windows with Tacview installed, the first recorded flight in a theater writes that theater's
  elevation map (32 MB) and a small Tacview add-on to `%APPDATA%\Tacview`. Restart Tacview after it.
- For a Tacview on another computer, or run with Wine, start the game with
  `--export-tacview-terrain <folder>`: it writes all the theaters (400 MB) and the add-on there. Copy
  what is in the folder into `%APPDATA%\Tacview`.

In Tacview, switch **Stealth Mission 89** on in the *Add-ons* menu: it shows the terrain of the
recording's theater, and hides the game's terrain from recordings of other games. Without the add-on the
maps are always there, also under other games' flights over the same countries. The terrain must be set to
the real world's in *Options > Terrain*. The ground keeps the pictures of the real places, only its
heights are the game's. Recordings made before version 0.31 do not name their theater and have their
ground units a little too high. To be rid of the terrain, delete the `StealthMission89` folders in
`Data\Terrain\Custom` and `AddOns`.

**Tacview real-time telemetry.** With it checked, the game hosts a Tacview session while you
fly: in Tacview choose *Record > Real-Time Telemetry*, address `127.0.0.1`, port `42674`, no
password. Tacview can join before or during the flight; the session lasts one flight (one sortie
in a campaign). For another computer, start the game with `--tacview-address 0.0.0.0` (or
`<ip>:<port>`, optionally `--tacview-password <text>`) and open the firewall.

## 8.4 The career

*Career* in the main menu keeps pilot records: enlist a pilot by name (the pencil beside a name
renames the pilot, the trash can deletes the pilot and their record after a confirmation), then start a
**tour of duty**, 12 sorties in the theater, situation and opponents chosen beside the records
(fixed while the selected pilot is on a tour). The aircraft, realism and weather
options there apply to every sortie. *Start tour* or *Fly next sortie* shows the sortie's briefing
with PLAN ROUTE, LOADOUT and FLY; NEW SORTIE picks another one, BACK returns to the records. A
sortie starts at its rolled time. In a tour:

- What you destroy stays destroyed for the rest of the tour, and new targets are never ones you
  already hit.
- Points add up to promotions: First Lieutenant 300, Captain 800, Major 1800, Lieutenant Colonel
  3500, Colonel 6000. A finished tour earns 200 extra points.
- A mission can earn the Air Medal (150 points), Distinguished Flying Cross (300), Silver Star
  (500), Air Force Cross (800) or Medal of Honor (1200); hits taken earn the Purple Heart.
- A crash or failed ejection ends the career (killed in action); so does being captured after an
  ejection (prisoner of war).

![Pilot records](images/career.png)

Single missions from the menu do not count for any pilot.


---

## 8.5 Custom missions

**CUSTOM MISSION** on the main menu lists the missions you have built, newest first. Each row
names the theater, date, time and number of units, and says when something still has to be fixed
before the mission can be flown.

| Button | Function |
|---|---|
| NEW | A new mission in the editor (Central Europe; change the theater on its MISSION page). |
| FLY | Fly the mission (greyed while the editor lists something to fix). |
| EDIT | Open the mission in the editor. |
| COPY | Save a copy under a new name ("Name (2)"). |
| EXPORT | Write the mission as a JSON file to share. On the desktop it goes to the `exports` folder in your files (Appendix: your files); in the browser it is downloaded; on Android it is copied to the clipboard. |
| DELETE | Delete the mission, after asking. |
| IMPORT | Read a mission from a JSON file. On the desktop: pick a file in the `exports` folder, or drop a `.json` file on the game's window; in the browser: choose a file; on Android: paste the JSON. A name already taken gets a number. |

### The mission editor

The editor has the mission's name with **SAVE**, **EXPORT** and **FLY** at the top, a column at the
left with two pages, the map in the middle and the card of what is selected at the right. The line
under the map says what still keeps the mission from being flown: your aircraft must be placed,
there must be a primary target, and every aircraft that starts at a base must start at one of its
own side.

**MISSION** page: the theater and era (another theater or era clears the units, sides and
targets, after asking), the date (it sets the moon and the stars), the start time, the weather,
**THEATER DEFENCES** and the briefing text. Without theater defences the theater is a clean slate:
its airfields, towns and terrain, but no SAM sites, no guns and no fighters on alert. With them,
the theater's own SAM sites stand (each on the side of the airfield nearest it) and, with the
*Real* air defence (chapter 1.2), the enemy's places have their guns.

**UNITS** page: choose BLUE or RED, a kind (your aircraft, aircraft, helicopters, air defence,
armour, ships, buildings), then a type, and click on the map to place it. The other side's aircraft types
are listed too, under their own side's. The blue air defence is the missile batteries (Patriot,
NASAMS, I-Hawk: a radar with three launchers), the Gepard, M163, Chaparral and Stinger teams;
the red one the mobile SAMs (SA-8, SA-9, SA-13 and SA-15, each a vehicle that drives a route like
a tank and fires on its own), the guns (ZSU-23-4, ZSU-57-2, S-60, KS-19 with its Fire Can radar)
and SA-14 teams.
The ships are an Arleigh Burke for blue, a destroyer (SA-N-7), a Krivak frigate (SA-N-4) and a
missile boat (SA-N-5) for red, and a cargo ship and a tanker for both. They sail their route one at
a time, at 14 to 25 knots, and need water under them all the way (the card says so when they are on
land). The blue ones are there to protect: they do not shoot. Bombs, anti-ship missiles and, against
the missile boat, gun rounds sink a ship as they do the theater's own.
**FARP**, the first of the buildings, is a forward arming and refuelling point for the helicopters of
its side: three pads 94 m apart, fuel, tents and trucks on cleared, level ground. A helicopter whose
start is **AIRFIELD** starts on it when it is the nearest base (yours on the middle pad, the AI's one
after the other from the outer two), a *Land* waypoint can choose it, and you land there to refuel,
rearm or end the mission as at an airfield. The FARPs are named Alpha, Bravo and so on; move one and
what starts and lands there goes along. Bombs destroy it like any building.
The red air defence also has whole SAM batteries (SA-2, SA-3, SA-5, SA-6, SA-10, SA-11, SA-12, SA-17,
SA-21, SA-22 and Hawk) that stand wherever you place them: the radar where you click, two to six
launchers in a ring 125 m round it, the trees there cleared. The battery's missiles leave its
launchers; without its radar it is done for, without its launchers it only looks. The theater's own
SAM sites can be switched on too: click one on the map and choose its system on its card.

**On the map**: click selects a unit, an airfield, a SAM site or a place; drag a unit or a
waypoint to move it, drag elsewhere to pan, and the wheel or the + and - buttons zoom. An airfield's
card sets its side (blue, red, neutral): a friendly or neutral airfield is where a mission can end
with a landing. Every unit, airfield, SAM site or place can be made the **primary** or the
**secondary target** on its card: the target is done when everything of it is destroyed (all the
aircraft of a flight, all the vehicles of a column). The secondary target is optional: without one
the INS leads home once the primary is done.

**DEFEND**, under the target switches of what is on your side (or neutral), turns the target round:
it is to survive instead of being destroyed. It is on at once when you make a friendly airfield,
missile battery, ship, column or aircraft a target; the number beside it is how many minutes it must
last (10 to begin with), counted from when it appears. The objective is done after those minutes, or
as soon as everything that came for it has been gone for half a minute: aircraft with an attack on
it (or an armed recon, SEAD or CAP area that covers it) shot down or on their way home, armour
whose route leads within 8 km of it destroyed. A defended aircraft is also safe once it has landed.
The objective fails when everything of the target is destroyed (a missile battery: its radar), or
when enemy armour stands alone within 1 km of a defended place for half a minute. A target aircraft
you were to shoot down that lands safely fails its objective too. Messages tell the time to go.

**A unit's card**:

- *Side*, and the *number* of aircraft (1 to 4) or vehicles (1 to 8, driving in column).
- *Type*: another aircraft or vehicle in the unit's place; it keeps its route, start and targets
  as far as the new type can use them.
- *Your aircraft*: any aircraft of chapter 3, and up to three AI wingmen.
- *Heading*: the compass shows which way the unit faces, in degrees; drag its needle, or the
  handle on the compass round the unit on the map, or type the number. Every unit on the map
  points the way it faces, and a compass rose stands in the map's corner. An aircraft that starts
  on a runway or a deck faces the way that does.
- *Start* (aircraft): **IN THE AIR** where it is placed, at the altitude, speed and heading set on
  the card; **AIRFIELD** on the runway of the nearest airfield of its side (a helicopter also on a
  FARP); **CARRIER** on the nearest carrier's deck, jets on a catapult. A unit dragged elsewhere
  takes the base nearest where it is dropped.
- *Starts after*: minutes after the mission's start that it takes off or sets off. Aircraft of a
  flight starting at a base take off 25 s apart.
- *Route*: **ADD WAYPOINTS**, then click on the map (Esc ends); the x on a waypoint's row, or a
  right click on it, takes it away. **LOOP** flies (drives) the route again and again, the last
  waypoint back to the first.

**Before you fly**: FLY, in the list or in the editor, first asks for your loadout and, when you
start at an airfield, how: lined up on the runway, parked on the apron, or cold and dark (the
aircraft that have a cold start, chapter 3).

**Waypoint actions**, each with an optional altitude for aircraft:

| Action | What the aircraft does there |
|---|---|
| Continue | Flies on to the next waypoint. |
| Attack | Attacks the target picked with PICK (click it on the map): bombs or a missile at a building or an airfield, rockets in passes at vehicles, the missiles and the gun at a flight of aircraft; then flies on. |
| CAP | A combat air patrol round the waypoint for the minutes set: it engages the other side's aircraft within the radius set (and goes for you), then flies on. |
| Armed recon | Circles the waypoint for the minutes set and attacks the other side's vehicles and ships it finds within the radius, pass after pass, then flies on. |
| SEAD | Suppresses the air defences round the waypoint for the minutes set: fires anti-radiation missiles at the other side's radars within the radius, one after another (SAM sites and missile batteries first, then the guns' radars), then flies on. |
| Hold | Orbits the waypoint for the minutes set (a column halts there). |
| Land | Flies to the airfield nearest the waypoint (a helicopter's may be a FARP) and lands. |

An aircraft without a route orbits where it is placed. At the end of a route that does not loop it
flies home and lands. On their routes the aircraft do not run out of fuel. Ground units drive their
route along the ground (not the roads), halt to fight what they see, and stand at the end.

The side of a unit decides whom it fights: the blue batteries and guns shoot at red aircraft, red
guns and SAM sites at blue aircraft and at you. You end a custom mission as any other, landing at a
friendly or neutral airfield; the debrief scores the targets as a single mission's.

Custom missions are single player. They are saved in the `missions` folder of your files.

# 9. THE DYNAMIC CAMPAIGN

> *"No plan survives first contact with the enemy."* So, roughly, wrote the Prussian field marshal
> Helmuth von Moltke in 1871. In the dynamic campaign, plans and decisions are yours to make.
> It's you, your resources, aircraft, helicopters and armour against the enemy force.

In a single mission the world waits for you and you can press ESC to pause the game at any time. 
In the dynamic campaign there is no pause function. A whole theater is at war, and the war runs 
on in real time while you fly, while you plan, while you sit at the mission board
deciding what to do next. Enemy armour columns roll towards your towns. Helicopters lift off to seize
airfields. Raids come in against your bases, patrols go up, an AWACS starts its orbit behind the front.
In Ukraine, drone waves cross the border at night. Your side fights the same war: it sends its own
columns and insertions, repairs what was destroyed, and puts fighters up when raiders come close.

You are one pilot in it, or one of up to 64 in a multiplayer campaign (chapter 11). You take your
missions from a board that follows the situation, fly them in any of the aircraft, and come back
to the board. You can't be killed or lost for good: after every sortie you are back on the Ops screen.
But the places your side holds, the materiel it has, the air defences it builds: all of that is won or
lost one sortie at a time.

```mermaid
flowchart LR
    R[RECON<br>find the defences] --> S[SEAD and CAS<br>kill SAMs, guns, armour]
    S --> I[INSERTION<br>helicopters land]
    S --> A[ARMOUR COLUMN<br>drives in]
    I --> C((Place<br>captured))
    A --> C
    C --> F[The front<br>moves on]
    F --> R
```

## 9.1 Starting a campaign

DYNAMIC CAMPAIGN in the main menu lists your saved campaigns (theater and hours played) with CONTINUE,
IN VR and DELETE, and the options for a new one:

| Group | Options |
|---|---|
| **Campaign** | *Era* and *Any aircraft* as for a single mission (chapter 12.13). *Theater*. *Situation*: Cold War, Limited War or Conventional War, how many enemy aircraft fly. *Opponents*: Green to Elite, the enemy's skill and how often it attacks. |
| **Conditions** | *Weather*: *Dynamic* or *Clear sky*. *Start time* (default 08:00). *Day and night*: a day lasts 24 h (real time), 2 h, 1 h (the default) or 30 min. |
| **Simulation** | *Damage*, *Guidance*, *Air defence* and *Crash protection* (chapter 1.2). *Losses cost resources*: every aircraft you lose is one fighter or helicopter fewer for your side's AI (off by default). *Friendly AI missions*: your side's AI flies the board's missions no player takes (on by default). |

START begins the campaign and saves it at once. A campaign keeps the rules it was started with,
whoever continues or serves it later. With dynamic weather the sky changes once or twice a campaign day:
mostly fair, sometimes overcast, now and then thunderstorms, always with clouds that belong to the place
and the hour (chapter 12.14); each change builds up or thins out over 4 to 8 minutes, and fair weather
cumulus shrink away in the evening. The Ukraine and Central Europe theaters, with their land fronts, see the most armour;
island and sea theaters (Cuba, the Persian Gulf) see none, and Libya's places lie too far apart for it.

## 9.2 The Ops screen

![The Ops screen's mission board](images/ops_board.png)

The campaign opens on the **Ops screen**. Its header shows the score (*BLUE n RED n*: the places each side
holds), the campaign's day and time, the weather now and the next change, **SAVE & EXIT** and
**OPTIONS**. The footer shows both sides' materiel and income, which way the front is moving
(*BLUE GAINING*, *RED GAINING* or *HOLDING*, from the places taken and sites destroyed in the last two
hours) and, in multiplayer, the enemy's tempo (11.5).

| Tab | Shows |
|---|---|
| **MISSIONS** | The mission board (9.4), the selected mission's details, and below the board the insertions and raids under way with their countdowns, the enemy AWACS's time left and the pilots down. |
| **WAR MAP** | The theater (below). |
| **AIR DEFENSE** | Your side's Gepard, NASAMS, Patriot and drone sites, who mans them, and the buttons to designate new ones (9.13). |
| **LOGISTICS** | Your airbases, the production base first, with what each is out of or low on and the cargo flight coming; the selected base's munitions one by one (the production base's output per hour and the next one's progress); the cargo flights under way (9.14). **Forces and materiel** shows both sides side by side: places held, materiel and income per hour and where it comes from, fighters and helicopters on the ground and in the air, where the materiel went, and the prices (9.10). |
| **PLAYERS** | The pilots in the campaign, what they do, their sorties, points and rank; the leaderboard of everyone who has flown in it; the campaign's rules. |
| **DEBRIEF** | The last sortie's result, kills, points, medal and rank, its effect on the war (9.8), and what happened meanwhile. |
| **LOG** | The war's events, newest first: for example *Armour column leaves Kostiantynivka to take Bakhmut* |
| **CHAT** | Multiplayer only. |

The clock doesn't stop for the in-flight menu. **SAVE & EXIT** saves and leaves: the war stops until you
continue it; aircraft in the air are lost and insertions under way start again from their base, while
armour columns stay where they were and drive on. The campaign is also saved every minute.

![The war map, with armour columns on their way](images/war_map_armour.png)

**The war map** shows the theater: airfields (squares) and cities (circles) in their side's colour, a
white ring where you have fresh reconnaissance, your production base (an amber factory beside its
airfield), the insertion routes, friendly aircraft and
helicopters, the enemy fighters on radar, the known SAM sites, guns and MANPADS, the **armour**, and
you. A tank is a filled box, an infantry fighting vehicle (IFV) a crossed box, with a tick showing its
heading while it drives. Your own columns' remaining route is a faint dashed line with an arrowhead. Your
own armour always shows; enemy armour only while one of your ground units or drones has it in sight. The
checkboxes in the legend beside the map switch each kind of symbol on and off (clouds, snow and storm
cells, SAM and engagement ranges among them), and the *Symbols* switch chooses between the game's
classic symbols and NATO's **APP-6** military map symbols. Pointing at a symbol shows its tooltip
(chapter 8.2). Click a unit to watch it live; the wheel zooms, dragging pans. In the live window, the **IR** button in the title bar switches the picture to infrared (thermal), to see the unit on a night too dark to make it out. The selected mission's target is circled.

## 9.3 Places and the front

The theater is made of **places**: cities and airfields, an airfield and the city beside it counting as
one. Each belongs to the friendly side (blue), the enemy (red) or neither (neutral places never change
hands). Every SAM site and radar belongs to the nearest place of its side.

**What defends a place.** An enemy place has its SAM sites and radars, anti-aircraft guns and MANPADS
teams (chapter 13.3), and a **garrison** of armour: two tanks and an IFV, three tanks and an IFV at an
airfield, standing between 400 m and 1.25 km from it. Your own places have a garrison too, and their own
point defence: two Gepards and two Stinger teams at each airfield (and an M48 Chaparral in the
years it served, 1969 to 1998: the Vietnam era and the Cold War theaters), a Stinger team in each city.

The **front** is the up to three enemy places nearest your own, within 150 km (else the nearest one).
The board offers the front places' missions, each with its **threat**: three for each live SAM site,
one for each gun, MANPADS team and armoured vehicle within 6 km.

**Taking a place.** A place changes hands in one of two ways:

- **By air**: one helicopter of an insertion lands within 1.5 km of the place's airfield (else its city)
  and stays down (9.6).
- **By land**: an armour column fights its way to the place, and the garrison is gone (9.7).

A captured place has its cities and airfield repaired and loses its old SAM sites for good. The new
owner's guns and garrison move in, and an airfield taken brings its captor two fighters and two
helicopters. The front and the board change at once.

So the war goes: find out what defends a front place (RECON); take down its SAM sites (SEAD), its guns
and its armour (CAS); then send the helicopters in (INSERTION, ESCORT) or clear the way for your armour
(CAS - support armour). Command orders a free insertion against a front place by itself once nothing
defends it any more: no SAM sites, no guns, no armour (at most every 20 minutes).

**Operations.** Each front place is an operation with up to three steps, in this order: its SAM sites
down (SEAD), fresh RECON and its airfield destroyed (STRIKE). The board shows how far along it is under each of its
missions (*Operation Tabor: 2/3 prepared*, green when ready). Once every step is done and its threat
is two or less, the helicopters go in at once, without waiting for the 20 minutes.

## 9.4 The mission board

The board lists up to twelve missions (two more for each further player in multiplayer), the urgent
ones first (interceptions, enemy armour, defence, rescue, the AWACS), each with its kind, target,
distance from the selected base and threat. Urgent missions count down: *T-4 min* until the raid or the
helicopters lift off (or the AWACS goes home, the downed pilot is captured), *NOW* once they are on
their way. It is rebuilt
every minute, after every capture and as soon as a target is destroyed. A mission stays on the board as
long as its situation lasts.

| Kind | Points | Offered | Achieved when |
|---|---|---|---|
| **RECON** | 100 | Each front place without fresh intelligence. | You photograph its main object. For an hour its defences see you at 0.7 times their range, you see them at twice yours, and the target keys pick its objects from twice as far. |
| **SEAD** | 150 | Front places with SAM sites or radars. | At least half of the listed sites are destroyed, by anyone (AI SEAD too). |
| **CAS** | 120 | Front places with guns, MANPADS or armour. | You destroy at least half of the listed units. The AC-130 only where no live enemy SAM site is within 25 km (3.13). |
| **CAS - battery** | 120 | An enemy gun battery pushed forward near your bases (9.8). | You destroy at least half of its guns. |
| **CAS - armour column** | 120 | Each enemy armour column on the move. Its threat is the number of air defence guns left in it. | At least half of its vehicles are destroyed. |
| **CAS - support armour** | 120 | Each friendly column on the move whose target still has enemy units within 6 km. | At least half of them are destroyed, or you were there when the place fell to the column. |
| **STRIKE** | 150 | Front places with an intact airfield. | The airfield is destroyed. It launches no aircraft until repaired. |
| **INSERTION** | 150 | Front places within 300 km of a friendly base. | The insertion takes the place. UH-60 only (9.6). |
| **ESCORT** | 120 | Each friendly insertion. | You were there and the place is taken. |
| **INTERCEPT** | 150 | Each enemy insertion. | You were there and it failed. You meet it halfway along its route. |
| **DEFEND** | 150 | Each enemy raid on an airfield, and each drone wave (DRONE DEFENSE). | You were there and every attacker was shot down (or it gave up after an hour). |
| **INTERDICT** | 200 | Up to two enemy places behind the front, within 350 km. | The city is destroyed (*Deep strike*: the airfield, where there is no city). |
| **ANTI-SHIP** | 150 | Up to two enemy ships near friendly places. | The ship is sunk. |
| **CAP** | 100 | Where enemy aircraft are near a friendly place or an insertion's target; else over the friendly place nearest the front. | 10 minutes airborne within 20 km of the point; each kill there counts 5 minutes. A friendly aircraft lost there sets the clock back. |
| **CSAR** | 150 | Each pilot down and waiting (9.9). | 2 minutes airborne within 5 km of the pilot, or there when they are rescued; in the UH-60, land beside them, wait 30 s for them to board, and land at a friendly base. |
| **AWACS** | 250 | While the enemy AWACS is up. | It is shot down, by anyone. |
| **LOGISTICS** | 100 | Each cargo load for a new air defence site. | You set its crate down by the site's helipad. UH-60 or CH-47 (9.14). |
| **RESUPPLY** | 100 | Each air defence site that ran out or asked for a resupply. | You hover at the unit for 10 s. UH-60 or CH-47 (9.14). |
| **AIRLIFT** | 100 | Each cargo flight waiting at the production base (9.14). | You stop on the receiving base's runway with the load. C-5 only (3.12). |

The game counts a player as involved in activity if they were at least 2 minutes in the air within 20 km
of the helicopters, attackers or column, their target or the meeting point while it is going on, 
or an air kill there. A sortie that ends while its insertion, raid or rescue is still going on, with you
there, is settled later, and the points are added at the mission conclusion.

The mission's details show its description, the defences (SAM sites, threat, whether your intelligence is
fresh), the other missions it makes a package with (9.11), the base to take off from (any friendly
airfield or carrier, bombed or not) with its distance, and the aircraft and stores. **REQUEST AI SEAD**
sends two friendly strike aircraft against one of the place's SAM sites a minute later (15 materiel and
two fighters; one request per place at a time); their kills count for your SEAD. **ACCEPT MISSION** opens
the briefing.

### Fragging your own missions

The board posts SEAD only for the three front places, and it drops SEAD first when it is full. To get a
mission that the board does not give, frag it yourself, as with "add package" in the classic campaign
planners.

1. Open **MISSIONS** and click **FRAG MISSION**.
2. Select the kind of mission: SEAD, STRIKE, INTERDICT, CAS, RECON, ANTI-SHIP or CAP.
3. Click the target on the map. The map rings the targets that you can select. Each kind of mission
   can go for the same types of target as the board's offers of that kind.
4. Click **FRAG** in the action bar.

| Kind | Target |
|---|---|
| **SEAD** | 1 to 4 enemy SAM sites or radars, all within 30 km of the first. You can only select a site that a friendly aircraft detected, a site at a place with fresh recon, or a site that a SEAD offer on the board names. Deep sites and sites without a place are permitted. |
| **STRIKE** | An enemy airfield. |
| **INTERDICT** | An enemy city, an enemy airfield (a *Deep strike*), or an enemy strategic facility: drone factory, tank factory, headquarters, ammo storage, power plant or fuel depot. A facility that was just rebuilt is not available for 30 minutes, as on the board. |
| **CAS** | An enemy place with guns, a forward battery, an Iskander TEL on its way to fire, an Iskander launch site, or an armour column. On an enemy column, you stop the column. On a friendly column, you destroy the enemy guns at its objective. |
| **RECON** | An enemy place. |
| **ANTI-SHIP** | An enemy ship. |
| **CAP** | Any point. |

The target must be within 350 km of a friendly base. Each player can have 2 open frags. The frag goes on
the board with the tag *Fragged by* and your name. The **FRAGS** filter shows only the frags. A frag is
not one of the twelve offers, and the board never removes it to make room. When the board has an offer
for the same target, the frag replaces it.

A frag is flown like any other offer, by you, by other players or by the AI. When nobody takes it, the AI
flies it once, before the board's own offers. Points and packages are the same as for board offers. The
frag closes when its target is destroyed or captured, when an armour column stops or a TEL has fired, or
for RECON, when new photos come in. When nobody flies or briefs a frag for 30 minutes, it expires.
**CANCEL FRAG** removes a frag of yours that nobody flies.

## 9.5 Flying a sortie

The **briefing** has two pages. ROUTE & THREATS plans the route as the mission planner does (chapter 8.2),
showing only the radars your side has found. LOADOUT lists every aircraft allowed on the mission and
chooses its stores (BRIEFED restores the mission's). Each mission starts with
the aircraft that fits it best, by its kind, the air defences at the target and the era, whatever you flew
last; you can change it. TAKE OFF puts you on the chosen base's runway or deck.

| Mission | Suited aircraft, best first |
|---|---|
| RECON, STRIKE | F-117A, F-16C, Tornado, A-10C, AV-8B |
| ANTI-SHIP | F-117A, F-16C, Tornado |
| INTERDICT | F-117A, Tornado, F-16C, A-10C |
| SEAD | F-16C, Tornado, F-117A |
| CAP, DEFEND, AWACS | F-16C |
| INTERCEPT | F-16C, AH-1Z, RAH-66, OH-58D |
| CAS (all kinds) | A-10C, AV-8B, AH-1Z, RAH-66, OH-58D, F-16C, Tornado, F-117A |
| ESCORT | AH-1Z, RAH-66, OH-58D, AV-8B, F-16C, A-10C |
| INSERTION | UH-60 only |
| LOGISTICS, RESUPPLY | UH-60, CH-47 only |
| CSAR | UH-60 best; any aircraft can hold the air over a downed pilot |

Every aircraft but the UH-60 and the CH-47 may fly any mission except INSERTION, LOGISTICS and
RESUPPLY; the UH-60 flies only those and CSAR, the CH-47 only LOGISTICS and RESUPPLY. You may achieve more than the mission you accepted: every kill counts, and objectives at the same
place make a package.

**Diverts.** While you fly a mission and haven't achieved it yet, the AWACS (*Magic*) may call a divert
when an enemy raid, an enemy insertion or a pilot down comes up within 120 km of you. The radio call and
a HUD line name it; press **Alt A** to take it. The new mission replaces yours (orders, route and
kneeboard, the next waypoint its target), and your kills so far stay yours.

**Coming home.** Stop on a friendly runway (or, in a helicopter or the Harrier, set down at a friendly base)
and the ground crew comes out: **REARM & REFUEL** fills you up for another mission in the same sortie,
**END SORTIE** ends it as landed (+25 points). END SORTIE in the in-flight menu ends it where you are, as
aborted (no landing points). A crash ends the sortie a few seconds later. Either way the debrief follows and
you are back at the board.

## 9.6 Insertions

**ORDER INSERTION** on an INSERTION mission sends four helicopters from the friendly base nearest the place
(within 300 km); they lift off three minutes later. Your orders cost nothing, and you always have
helicopters for them. One insertion per place at a time, only against front places. The board then offers
its ESCORT: fly cover for them, or lead them yourself (**FLY THE UH-60**, which joins the insertion under
way or starts one at once with your wingmen).

The insertion fails when all its helicopters are shot down, or when they are still in the air after 90
minutes. When they come within 80 km of an enemy airfield the enemy sends a fighter after them. Flying the
UH-60 yourself, land within 1.5 km of the place and stay on the ground for 15 seconds; ending your sortie
leaves the others flying on.

**The garrison first.** Troops landing (or jumping) among the place's guns, MANPADS teams and armour take
nothing: the insertion fails ("its garrison still held it"). Destroy everything of the defender's within
some 6 km of the place first (the CAS and armour missions there), then send the troops in. The AI's own
insertions, yours and the enemy's, go only where the garrison is already gone.

## 9.7 The ground war

<table>
<tr>
<td width="50%"><img src="images/convoy_column.png" alt="An armour column on the march"><br>
An armour column on the march, raising dust.</td>
<td width="50%"><img src="images/convoy_battle.png" alt="Armour under fire"><br>
Under fire: smoke, tracers and a hit.</td>
</tr>
</table>

While you fight in the air, the armies fight on the ground. Each side sends **armour columns** to take
the enemy's places by land, and each place is defended by a garrison of its own.

**THE VEHICLES.**

| | Vehicle | Side | Armament in the game |
|---|---|---|---|
| <img src="images/units/gnd_leopard2.png" width="200"> | **Leopard 2** main battle tank | Friendly | 120 mm gun, out to 3 km, a round every 6 s |
| <img src="images/units/gnd_bradley.png" width="200"> | **M2 Bradley** infantry fighting vehicle | Friendly | 25 mm autocannon, out to 2 km, bursts of 3-5 rounds; carries the infantry |
| <img src="images/units/gnd_gepard.png" width="200"> | **Gepard** anti-aircraft tank | Friendly | Twin 35 mm guns against aircraft, and against vehicles out to 1.5 km |
| | **M48 Chaparral** missile carrier (1969-1998) | Friendly | Four MIM-72 infrared missiles on a launch station that turns and elevates onto the target before it fires, out to 6 km and 3,000 m up; every other friendly column has one in place of its gun |
| <img src="images/units/gnd_t90.png" width="200"> | **T-90** main battle tank | Enemy | 125 mm gun, out to 3 km, a round every 7.5 s |
| <img src="images/units/gnd_bmp2.png" width="200"> | **BMP-2** infantry fighting vehicle | Enemy | 30 mm autocannon, out to 2 km, bursts of 3-5 rounds; carries the infantry |
| <img src="images/units/gnd_shilka.png" width="200"> | **ZSU-23-4 Shilka** anti-aircraft tank | Enemy | Quad 23 mm guns against aircraft, and against vehicles out to 1.5 km |

The Leopard 2 was West Germany's answer to the Soviet tank armies, in service since 1979 and today the most
widespread Western tank in Europe; Ukraine has fought with it since 2023. The T-90 is Russia's development
of the T-72, in service since 1992. The Bradley (1981) and the BMP-2 (1980) each carry a squad of
infantry behind their armour and an autocannon in their turret. Both kinds have been in action against
each other in Ukraine.

**A COLUMN** is seven vehicles, head first: two tanks, an IFV, an anti-aircraft tank (a Gepard on your side;
on the enemy's a Shilka, a ZSU-57-2 or an SA-9 or SA-13, column by column), two more IFVs and a tank.
Each side has at most one column on the move at a time.
Your side sends one 25 minutes after its last one ended; the enemy every 45, 35, 25 or 20 minutes from Green
to Elite. A column costs its side 15 materiel. The log announces it: *Intelligence: enemy armour column
leaves Bakhmut for Kostiantynivka*.

**WHERE IT GOES.** To the nearest enemy place it can drive to, no more than 120 km by road. Columns can't
cross mountains (ground more than 100 m above its surroundings) or open water; rivers up to about 500 m wide
they ford or bridge. They march at 72 km/h in line, 60 m apart, raising dust. A column still on the road
after four hours is called off.

**HOW IT FIGHTS.** Each vehicle sees about 4 km where the terrain allows, and a side also sees whatever its
drones see (chapter 10.4). When any vehicle of a column has an enemy in sight within its gun's reach (at most
1.5 km), the column halts and fights; until then the tanks fire on the move, at half their usual accuracy.

- **Tanks** fire one round at a time, preferring enemy tanks. A tank round kills an IFV outright and a tank
  in one or two hits.
- **IFVs** fire bursts from their autocannon: about a dozen hits destroy an IFV, twenty to thirty a tank.
- The **anti-aircraft tanks** shoot at aircraft first. When the sky is clear they turn their guns on enemy
  IFVs and other light vehicles, never on tanks.

You'll see the muzzle flashes and tracers, hear the reports from where each round was fired, and see the
rounds strike.

**TAKING THE PLACE.** Two kilometres short of its goal the column leaves the road and attacks in line
abreast, 90 m apart, at a walking 22 km/h, stopping 400 m from the place. When its head is within 2.5 km and
no enemy vehicle remains within 6 km (guns and MANPADS don't count), the place falls, **as long as at least
one IFV survives** to put infantry on the ground. If the column got there with only tanks, the log reports
*Armour cleared Bakhmut without infantry: helicopters to take it*, and its side orders a helicopter
insertion to finish the job, for up to 30 minutes. The column that took the place hands it over to the new
garrison and leaves the field.

A column whose vehicles are all destroyed has failed. Columns that are over stop where they are. Destroyed
garrison vehicles are replaced one at a time, every 30 minutes, for 4 materiel each; a column's losses are
never replaced.

**WHAT YOU CAN DO.**

- **Stop the enemy's columns.** *CAS - armour column* puts you over a column on the move. Take out its
  Shilka first if you are low, then the IFVs: a column without IFVs can't take a place by itself. Mavericks,
  Hellfires, Paveways and the gun all work; the targeting pod tracks a moving vehicle (chapter 5.2).
- **Clear the way for yours.** *CAS - support armour* sends you against the guns, MANPADS and tanks around
  the place your column is heading for. Every one you kill is one fewer for your tanks to fight.
- **Watch from above.** A Stork drone over the road shows the enemy's column to your guns, your FP-2s and
  the war map (chapter 10).
- **Strike the garrisons** before an insertion. With armour standing within 6 km, a place still counts as
  defended, and Command won't send its free insertion.

Each vehicle destroyed counts as a ground kill (20 points).

## 9.8 The enemy fights back

| Action | How often (Green .. Elite) | What happens |
|---|---|---|
| **Armour column** | 45 / 35 / 25 / 20 min after the last one ended | Seven vehicles against the nearest friendly place within 120 km of road (9.7). *CAS - armour column*. |
| **Insertion** | Every 75 / 50 / 35 / 25 min, warned 5 min ahead | Four helicopters against one of the two friendly places near the front that are weakest for what they are worth: an intact airfield and cities draw it, SAM sites, guns and armour put it off. A place where its insertions failed in the last two hours counts as stronger. INTERCEPT it. |
| **Raid** | Every 60 / 40 / 28 / 18 min, warned 2 min ahead | Two strike aircraft, escorted by two fighters that take off 90 s earlier, against one of the two friendly airfields nearest it. A hit destroys the airfield: it launches no AI aircraft until repaired, though you can still take off from it. About one raid in three goes for a Gepard, Patriot or drone site your side built instead, if one is in its reach. About one in four comes with a **feint** at another airfield that turns back a few minutes after take-off; you can't tell which is which. DEFEND it. |
| **SEAD** | When your Patriots or Gepards shoot down its aircraft, at most every 30 / 20 / 15 / 10 min | Two aircraft with anti-radiation missiles, escorted, against that battery. DEFEND it. |
| **Patrols** | Every 6 min (3 with the AWACS up) | Fighters from the airfields near the front, at most 2 to 4 in the air by the situation, sent at the insertions and raids, else over its own place you struck last (for 30 minutes), else at the friendly place nearest the front. |
| **AWACS** | Every 90 min, for an hour | Orbits behind the front; its patrols go up twice as often and are sent straight at you. Shoot it down (AWACS). |
| **Forward batteries** | Checked every 10 min, when nothing is on the board near your bases | Two Shilkas, two or three S-60 guns (or ZSU-57-2s), a MANPADS team and an SA-9 or SA-13 15-35 km from a friendly base near the front, at most two batteries: *CAS - battery*. |
| **Drone waves** (Ukraine) | Every 80 / 55 / 40 / 30 min, warned 3 min ahead | Six Geran-2s at a friendly city (else an airfield) within 300 km of an enemy base; the first one through destroys it. DEFEND (DRONE DEFENSE) it (chapter 10.3). |

Your own side defends too: an airfield scrambles one or two fighters when enemy aircraft come within 40 km.
When enemy jets are on their way to one of your places (one within 30 km of it, several within 80 km), the
airfields within 120 km send up as many fighters as come, up to four, before the first bomb falls. They
keep a few back for your side's missions.
Its Gepards and Stinger teams engage what comes closer, and Patriot batteries stand at airfields well behind
the front.

Everything destroyed is repaired by its owner, as long as it has the materiel, but each side has only a
few **repair crews**: one, plus one for every eight intact cities, four at most. They work on the
destroyed sites nearest the front first: a SAM site, city or ship takes 45 minutes, an airfield an hour.
An enemy runway takes longer the worse you bomb it, and hits on one that is closed already count:

| On the runway | Out of action for |
|---|---|
| One Paveway, Mk 82 or other bomb | 60 min |
| Each more of them | 10 min more |
| A Durandal that closes it | 75 min |
| Each more Durandal | 25 min more |
| One JP233 laid along it | About 100 min, and 15 min to clear its mines |
| Both JP233s laid along it | About 145 min, and 30 min to clear their mines |
| At most | 180 min |

A JP233 counts by the craters and mines that land on the runway: a pass across it is worth little.
The worse the damage, the more materiel the repair costs (up to three times), and the longer the
enemy's next raid is held back. Your own airfields always take the hour.

A site destroyed again within four hours of its repair takes 1.5 times longer each time (three times at
most), so hitting the same target again and again keeps it down. Guns and MANPADS teams are replaced one
per place every 20 minutes, garrison armour one vehicle every 30.

**What your sorties change.** Besides what you destroy, some missions hold the enemy back:

| You | The enemy |
|---|---|
| Destroy one of its airfields | Its next raid comes 15 minutes later at the earliest, up to 45 with a badly damaged runway. |
| Destroy one of its cities | Its next armour column and insertion come 10 minutes later at the earliest, and it loses materiel and income (9.10). |
| Fly CAP over your point | It sends no new raid or insertion against your places within 30 km while you are there. |
| Escort an insertion | Its airfields scramble no fighters at the helicopters while you are with them. |

The debrief lists what your sortie did under *Your effect on the war*: for example *SAM site at Tabor
down: 45 min or more to repair*.


## 9.9 Pilots down (CSAR)

Ejecting over enemy country costs the friendly side 30 materiel and a fighter until you are out
(never your own next sortie). Once the parachute is down a UH-60 comes for you as in a single
mission (chapter 7.10), in real time: picked up, the materiel and the fighter come back; captured,
they stay lost.

**SKIP EXTRACTION** (or END SORTIE) does not wait for it: the sortie ends and the board posts a
CSAR mission instead. Any player who holds the air within 5 km of the pilot for 2 minutes, or
brings them home in the UH-60, gets them out. Otherwise, after 20 minutes, a rescue helicopter may
still get through (four times in ten); if it doesn't, the pilot is captured. Either rescue gives
back what the pilot cost.

## 9.10 Materiel and aircraft

Each side's AI fights with the materiel its places bring in and with the aircraft it has left.
Each side starts with 150 materiel and holds at most 400. The income per hour is 20, plus 1 per
place, plus 5 per intact city.

| Costs | Materiel |
|---|---|
| Insertion (AI) | 20 |
| Armour column | 15 |
| Raid | 15 |
| Drone wave (enemy) | 12 |
| Forward battery (enemy) | 6 |
| AI SEAD (yours) | 15 |
| AWACS sortie | 20 |
| Patrol or scramble, per fighter | 2 |
| Repair: airfield / ship / SAM site / city / gun | 25 / 20 / 15 / 10 / 2 |
| Replacement garrison vehicle | 4 |
| New fighter / helicopter | 15 / 4 |

Aircraft shot down are gone; every hour each side buys new ones while its materiel lasts
(helicopters first). An enemy that runs out can't repair, attack or replace its losses.
INTERDICT missions strike its income: a city destroyed costs it 30 materiel at once and its 5 an
hour until rebuilt. An AWACS shot down costs it 60. Your own side's AI pays from its materiel too
(its armour columns, repairs, scrambles and replacements), but your own sorties, aircraft and insertion
orders cost nothing. With *Losses cost resources* on, every aircraft a player loses (crashed, or lost
with an ejection) takes one fighter or helicopter from your side's AI; you still always have an
aircraft to fly.

## 9.11 Points, ranks and packages

Every sortie earns points: the objective's (100 to 250 by kind, once it is settled), 50 per
aircraft and 20 per ground kill (SAM sites, guns, MANPADS, tanks and IFVs), and 25 for landing at a friendly base
and ending the sortie there. They earn the career's ranks over the campaign, and its medals for
one sortie's points (chapter 8.3); the debrief shows them.

Kills from the consoles count as well: what you shoot down with a Patriot, a NASAMS or a Gepard,
and what your drones destroy or bring down while you sit at their command center, earn the same
points per kill and go on the leaderboard with your sorties.

**The pilot roster.** Points outlast the campaign. The game keeps every pilot's record over all
the campaigns it has run, alone or as a host, in a file of its own (`pilots.roster.json` next to
the campaigns, Appendix B): a campaign won, lost, deleted or started afresh takes nobody's points
away, and a campaign continued from its save goes on adding to its own share without counting
anything twice. The leaderboard on the PLAYERS pane switches between **THIS CAMPAIGN** and
**ALL TIME**: every pilot's points, rank, campaigns, sorties, objectives and kills
over all of them. On a server the roster is the server's own; the server list's page shows each
server's ten best pilots.

**Packages**: objectives of two different kinds achieved at one place within 15 minutes (SEAD and
STRIKE, say, or CAS and the ESCORT of an insertion) earn every sortie of the package 100 more
points. The mission's details name the other missions at the place. CAP, ANTI-SHIP, AWACS, CSAR,
battery CAS and the CAS against an armour column have no place and make no packages; *CAS - support
armour* does.

## 9.12 Winning and losing

The war is won when the enemy holds no airfield, and lost when the friendly side holds neither an
airfield nor a carrier afloat. The end screen shows the result and every pilot's record; sorties in the
air may still finish. Then start a new campaign from the menu (a dedicated server starts the next
one by itself, chapter 11).

A campaign continued from its save goes on where it was, except that aircraft in the air are
back on the ground, insertions and raids under way wait to start again, and the AWACS is down. Armour
columns drive on from where they were.

## 9.13 Air defence operations

Your side can build its own air defence: **Gepard** anti-aircraft guns, **NASAMS** and
**Patriot** batteries and **drone command centers** (10.4). A player designates the spot, UH-60 pilots fly in the
cargo (9.14), and anyone can man the finished site.

The **Flakpanzer Gepard** was built in West Germany in the 1970s on the Leopard 1 tank's hull: two 35 mm
Oerlikon cannon, a search radar on the turret's back and a tracking radar on its front. Retired by the
Bundeswehr in 2010, it was sent to Ukraine from 2022, and became famous there as one of the most effective
weapons against Shahed drones: cheap rounds against cheap drones. The **MIM-104 Patriot** has defended
American and allied airspace since the 1980s; its phased-array radar tracks dozens of targets and guides
missiles that reach out to beyond 100 km. In May 2023 a Ukrainian Patriot battery shot down a Kinzhal
air-launched ballistic missile over Kyiv, the first known interception of the type. **NASAMS**
(National Advanced Surface-to-Air Missile System), built by Kongsberg and Raytheon, fires the
fighters' AIM-120 AMRAAM from ground launchers of six canisters, cued by the AN/MPQ-64 Sentinel
radar. It has guarded Washington, D.C. since 2005 and has defended Ukraine since 2022.

| Site | Cargo loads | Armament |
|---|---|---|
| **Gepard** | 1 | Twin 35 mm guns firing airburst rounds, out to 8 km. 640 rounds ready, 640 in stock. |
| **Chaparral** (1969-1998 only) | 1 | An M730 carrier with four MIM-72 infrared missiles on its rails, out to 6 km. 8 missiles in stock. It fights by itself (no console): its launch station turns and elevates onto the target, the seeker locks, and the missiles leave one by one, six seconds apart; empty, its crew reloads it in four minutes. |
| **NASAMS** | 2 | A Sentinel radar with three launchers of six AIM-120s each, out to 40 km. 12 missiles in stock. |
| **Patriot** | 3 | A radar with launchers of four missiles each, out to 120 km. 8 missiles in stock. |
| **Drones** | 1 | 4 Stork, 8 FP-2, 6 interceptor and 4 X-12 drones (10.4). |

**Designating a site**

1. On the Ops screen's WAR MAP or AIR DEFENSE tab, press **GEPARD**, **NASAMS**, **PATRIOT** or **DRONES**
   under *New site*.
2. Move the pointer over the map. A green circle shows where the site may go; a red one names
   the reason it can't (not friendly territory, water, too close to a town, airfield, site or
   other units, no open ground, no friendly airfield to fly the cargo from).
3. Click to designate it. Right click or Esc cancels.

A helipad appears with the loads delivered and the time left (`PATRIOT 1/3 23:41`). All loads
must arrive within 24 hours, or the helipad is gone. At most three sites can wait for cargo at
once. Once the last load is in, the unit stands beside the pad.

**Manning a site**

The AIR DEFENSE tab lists your side's sites: who mans each one (*auto* when nobody does), the
aircraft on its radar, what is ready and its stock. **ENTER** takes you to its console,
**LEAVE** back to the Ops screen. Unmanned NASAMS, Patriots and Gepards fight on their own (a
NASAMS out to 30 km, a Patriot out to 35 km: further out is left to you and the fighters). The Gepard of
your own armour column is listed too and can be manned on the move; while you man a Gepard it fires only
where you aim it.

![The Patriot console](images/patriot_console.png)

The Patriot, NASAMS and Gepard consoles share one layout:

* **Camera** (top): the tracking camera on the radar's or the Gepard's mast, following the
  lock. **FLIR** switches colour / thermal, **ZOOM+** / **ZOOM-** zoom.
* **Air picture** (bottom left): the tracks around the site, north up, friendly and hostile
  symbols with their type and a heading line. **RNG+** / **RNG-** set its range.
* **Board** (bottom right): **TRACKS** lists the radar's tracks (click one to select it);
  **SITE** shows the launchers, missiles ready, the stock, reloads and **REQUEST RESUPPLY**.
* **Engaging**: select a track, **LOCK** it (**DROP** lets go), then **FIRE**.
* **Signal monitor / target data** (top right): see below.

**Patriot.** Missiles go out to 120 km. **GUIDED** missiles are steered by the radar (hard to
decoy, one target at a time); **SEMI** missiles home on the radar's illumination (several targets
at once, easier to decoy). **L1**-**L3** pick the launcher to fire from; **RLD1**-**RLD3**
reload an empty one from the stock (4 minutes).

**NASAMS.** The same console as the Patriot's, with AIM-120s that go out to 40 km against a
target coming in (less against one that holds off or turns); each launcher holds six.

<table>
<tr>
<td width="50%"><img src="images/patriot_radar_signal.png" alt="Patriot radar signal monitor"></td>
<td>The Patriot's <b>radar signal monitor</b> shows what the radar receives:
<ul>
<li>Top: the echo strength against range, with the lock's echo standing out of the noise.</li>
<li>Bottom left: the locked target's Doppler spectrum: its speed line, engine or rotor
modulation beside it.</li>
<li>Bottom middle: the lock's angle error in the beam (it wanders more on a weak echo).</li>
<li>Right: signal to noise, range, closing (CLOS) or opening (OPEN) speed, Doppler shift,
guidance mode and the battery's missiles in the air.</li>
</ul></td>
</tr>
</table>

![The Gepard console](images/gepard_console.png)

**Gepard.** It fires bursts of airburst rounds out to 8 km. Without a lock the stick slews the
turret by hand and the camera looks along the guns, marking each aircraft in reach with its
lead. **RLD1** refills the guns from the stock.

<table>
<tr>
<td width="50%"><img src="images/gepard_target_data.png" alt="Gepard target data display"></td>
<td>The Gepard's <b>target data display</b> shows the locked track:
<ul>
<li>Top: the type, friend or foe, the bearing and the shells' time of flight.</li>
<li>Middle: the track number, range, altitude and speed.</li>
<li>Left: the state lamps: tracking (TRK), slewed by hand (MAN), firing, rounds ready (RDY),
refilling (RLD).</li>
<li>Bottom: whether the target is in reach (2,000 m).</li>
</ul></td>
</tr>
</table>

## 9.14 Logistics

**Munitions**

Every airbase keeps a stock of munitions. AIM-9 Sidewinders (the enemy's AA-8s), unguided bombs,
guns, flares and fuel never run out; everything else does: AIM-120, AIM-7, HARM, Maverick, GBU-12,
Rockeye II, CBU-72, CBU-105, Hellfire, Stinger, Sidearm, ALARM, MICA IR, MICA EM, AASM Hammer, Penguin, Harpoon, JSOW, MALD, SLAM-ER, JP233, the
Patriots' PAC-3s, the Gepards' 35 mm rounds and the drone command centers' drones (the NASAMS batteries fire AIM-120s from the same stock as the fighters). The war starts with every airbase fully stocked. Your loadout comes out of
the stock of the base you take off from: the briefing's loadout shows how many each base has
left (*(12 at base)*) and greys out what it can't supply. What you bring back unfired goes into the
stock of the base you land at, and rearming there takes from it. The AI's aircraft draw from it
too, each the weapon for its job: HARMs at radars, Hellfires from the helicopters, Harpoons at
ships, CBU-105s for the A-10's close support, Mavericks for the others', GBU-12s at everything
else. When a base is out, they take the next best (AIM-7s for AIM-120s, Mavericks for HARMs,
Penguins for Harpoons) and in the end Sidewinders, and strike aircraft drop iron bombs, which
means flying right over the target.
The enemy plays by the same rules. Its SAM sites and guns fire from magazines, refilled from the
airbases within about 150 km that have missiles or rounds left, nearest first; each airbase keeps
two reloads for the sites it is nearest to, and its production base makes as many as the
theater's sites need. Its long range SAM sites (SA-2, SA-5, SA-10, SA-12, SA-21) fire one missile
at a time at an aircraft: no second site launches while another's missile is on its way. Destroy
its cargo flights and the airbases near a SAM belt, and those sites go quiet.

Your **production base** (an amber factory on the maps) is the airfield in the rear whose cargo
flights to your other airfields stay clear of enemy territory. It makes every
munition, the complex ones slowly (a few Harpoons or CBU-105s an hour, a dozen GBU-12s, 3000 rounds
of 35 mm), up to three full stocks. When it is captured, the next airfield in the rear takes over;
while it is bombed, it makes nothing. Left with only carriers, which never run out, the enemy
airfield nearest them is marked as your next production base (a faint factory): capture it and it
becomes one, with a full stock.

**Cargo flights**

When an airbase runs out of a munition, a **cargo flight** is scheduled: 10 minutes later a C-5
(the enemy flies An-72s) takes off from the production base with up to half a full stock of each
munition the base lacks, whatever the production base has made, and lands there, flying its approach low. A cargo flight to an airbase near the front gets an
escort of two fighters from that base, which meet it and fly with it until it lands. The news and
the LOGISTICS tab show it coming. If it is shot down, its load is lost and the base waits for the next
one. The enemy's cargo flights appear on your board as **INTERCEPT** missions (`Intercept cargo flight
- <base>`, 150 points): shoot the An-72 down before it lands. Its route runs from the enemy's rear
to its base, so the AI's interceptors wait three quarters of the way along it; under heavy air defences
(SAM sites, Patriot batteries) the AI leaves it to the players. If one is shot down, the next
cargo flight to that base waits half an hour. The enemy hunts your
C-5s the same way: its interceptors take off 2 minutes after your cargo flight is scheduled.
A cargo flight in the air when you save takes off again shortly after you continue, with its load.
While a cargo flight waits to take off, it is on your board as an **AIRLIFT** mission: fly it
yourself in the C-5 (chapter 3.12).

UH-60 and CH-47 pilots keep the air defence going: they fly the cargo for new sites and the
resupplies for existing ones. Both are missions on the board (UH-60 or CH-47, 100 points). If no player takes one,
an AI helicopter flies it.

**Cargo for a new site (LOGISTICS, sling load)**

Each load of a designated site (9.13) is a **LOGISTICS** mission (`PATRIOT 2/3 - <site>`). Its
crate waits beside the runway of the nearest friendly airfield; after 30 minutes without a
player, an AI UH-60 brings it.

1. Take the mission and take off in the UH-60 or the CH-47 from the crate's airfield.
2. Hover low over the crate: below 50 ft, slower than 15 kt, within 8 m of it. *Cargo hooked*:
   the winch lifts it on its rope under the helicopter.
3. Fly to the helipad. The crate swings on the rope: accelerate and turn gently, slow down
   early, and let the swing settle before you set it down.
4. Lower the crate onto the ground within 90 m of the helipad. *Cargo set down*: the load is
   delivered.

Any UH-60 or CH-47 can hook any waiting crate, and other players see it hanging under your helicopter.

**Resupply (RESUPPLY)**

A site that runs out of stock orders a resupply by itself; at a Patriot or Gepard console you
can also press **REQUEST RESUPPLY** on the SITE page. It becomes a **RESUPPLY** mission:

1. Take the mission and fly the UH-60 or the CH-47 to the unit.
2. Hover within 50 m of it, under 100 ft and slower than 15 kt, for 10 seconds.
3. The load goes down and the site's stock is filled from the airfield's munitions (PAC-3s, 35 mm
   rounds). A site whose airfield has none left waits for the airfield's cargo flight.

After 5 minutes without a player, an AI helicopter flies it from the nearest airfield.

## 9.15 Strategic facilities

Behind the front each side keeps the buildings its war runs on. They are on the war map's
**Strategic facilities** layer as installation symbols (blue: yours, red: the enemy's; crossed
out while destroyed, with the minutes until they are rebuilt):

| | Facility | Where | What its destruction does |
|---|---|---|---|
| <img src="images/units/fac_drone_factory.png" width="240" alt="Drone factory"> | **Drone factory**<br>A saw-tooth roofed assembly hall and a vaulted hangar, with a launch rail for test flights. One a side. | In the rear | **Out for 3 days. No new drones.** The Geran waves stop once the enemy's bases have used up what they hold. Lose yours, and the Storks, FP-2s, interceptors and X-12s of your drone command centers are not replaced, nor shipped to the airbases. |
| <img src="images/units/fac_tank_factory.png" width="240" alt="Tank factory"> | **Tank factory**<br>A long saw-tooth roofed hall with an oval test track, and rows of new tanks beside it. One a side. | In the rear | **Out for 3 days. No new armour.** No tanks or infantry fighting vehicles join the side's reserve: convoys wait until they have their six vehicles, garrisons for their losses to be replaced. |
| <img src="images/units/fac_headquarters.png" width="240" alt="Headquarters"> | **Headquarters**<br>A four-storey office block with an antenna mast, a bunker and a vehicle park. One a side. | Far from the front | **Out for 2 days. The whole war effort slows down.** The side's operations come half as often, its fighters scramble 2 minutes late and its materiel comes in at half the rate. |
| <img src="images/units/fac_ammo_storage.png" width="240" alt="Ammo storage"> | **Ammo storage**<br>Three earth-covered bunkers with steel doors. One at each airfield. | Beside the runway | **Out for 1 day. The airfield has no munitions.** All it held are gone at once; it keeps none and gets no cargo until the storage is rebuilt, and aircraft rearming there get only what never runs out. |
| <img src="images/units/fac_power_plant.png" width="240" alt="Power plant"> | **Power plant**<br>A cooling tower, two tall chimneys and a switchyard: the easiest to see from afar. Two or three a side. | Outside a town | **Out for 2 days. Its region is dark.** The lights of its towns go out; repairs, launches and munitions production there take half as long again, and fighters scramble a minute late. Half of what it takes to switch off the air defences (below). |
| <img src="images/units/fac_fuel_depot.png" width="240" alt="Fuel depot"> | **Fuel depot**<br>Four storage tanks, each inside a ring of earth, with a pump house and a loading gantry. Up to six a side. | Outside a city | **Out for 1 day. Vehicles stand still.** The side's tanks and trucks within 16 km don't move, and no convoy sets off from there. The other half of what it takes to switch off the air defences. |

The days are the sky's: at the usual sky clock (a day an hour) the factories are out for 3 hours.
Every air defence site (not the drone command centers) runs on its side's nearest power plant and
fuel depot: with one of them destroyed it carries on (without power it reloads slowly), with
both destroyed it is **offline**. An offline SAM site neither tracks nor fires, and an offline
Patriot, NASAMS or Gepard cannot be manned (the AIR DEFENSE tab shows *OFFLINE*).

The facilities are buildings: bombs and missiles bring them down, gun rounds and rockets do
nothing to them. They show hot on the FLIR, and the targeting pod locks them like a vehicle.
The board offers strikes on the enemy's most valuable facilities within reach (**INTERDICTION**,
`Strike - <facility> near <place>`), and the AI flies them too; the enemy strikes yours from its
own board and with its missiles. One just rebuilt is left alone for half an hour. The enemy's
strike aircraft go for one of yours only every hour and a half or so (sooner on harder skills
and with a large crew, later while you are outnumbered or losing ground), and for the one they
have left alone longest, so the headquarters is not knocked out again the moment it is back.

When the front passes a facility it changes sides with the ground it stands on: take the town
by the enemy's tank factory and the factory is yours, and the enemy makes no more armour. A
headquarters never changes hands: when the front comes within 40 km it moves back to the rear,
and one overrun is built again there. A friendly side that starts with no airfield of its own,
or outnumbered three times over, has no headquarters to lose.

## 9.16 Tips

- Clear a front place's SAM sites and guns and Command sends the helicopters in for free; or
  order the insertion yourself and fly its escort.
- STRIKE the enemy's airfields near the front: for an hour or more they send no patrols, and its next
  raid is held back. Durandals or a JP233 down the runway keep them shut two or three times as long.
  Strike them again soon after their repair and they stay down longer.
- Work through an operation: SEAD, RECON and STRIKE on one front place send the helicopters in at once.
- Fly CAP over the airfield the enemy keeps raiding: while you hold it, its raids go elsewhere.
- Take the AWACS's diverts (Alt A) on your way to a target: a raid caught on its way in saves an
  airfield, and the target will still be there.
- The enemy goes for your weakest places. Keep the guns and SAM sites there standing, and
  intercept its insertions: a failed one keeps it away from that place for two hours.
- Fly RECON before the STRIKE on a well defended place: with fresh intelligence its defences see
  you later and you see them sooner.
- INTERDICT when the enemy's materiel runs high: without it, it can't repair or attack.
- Land and REARM & REFUEL rather than ending the sortie in the air: you keep the landing points
  and can fly the next mission at once.


---

# 10. DRONE WARFARE

> **KYIV. 17 October 2022, early morning.** Commuters on their way to work hear a sound like a moped
> overhead, then explosions. Small delta-winged aircraft, painted white, are diving into the city centre.
> Soldiers and policemen fire at them with rifles from the streets. One of the drones hits a residential
> building, killing people inside. The drones are Iranian-designed **Shahed-136**s, called **Geran-2** in
> Russian service, and over the following years they will come in their thousands.

## 10.1 The cheap weapon

Unmanned aircraft are nearly as old as manned ones. Radio-controlled target drones trained gunners in
the 1930s; reconnaissance drones photographed North Vietnam in the 1960s; Israel's small Scout and
Mastiff drones found Syrian SAM sites in the Bekaa Valley in 1982. From 2001 on, the American Predator and
Reaper, armed with Hellfires, hunted single vehicles across half the world. In 2020 the Turkish Bayraktar
TB2 destroyed Armenian air defences and armour over Nagorno-Karabakh, and in the first weeks of the
Russian invasion of Ukraine in 2022 it became a symbol of the resistance.

But the real revolution was cheap. In Ukraine, both sides learned to fight with drones that cost less than
a car, or less than a phone:

- **One-way attack drones** such as the Shahed-136 / Geran-2: a delta wing with a piston engine and a
  pusher propeller, a warhead of some 50 kg, and a range of well over 1,000 km. They fly slowly and low,
  in waves, to hit power stations, cities and airfields. Every one shot down by a missile costs the
  defender far more than it cost the attacker. The jet-powered Geran-3 (Shahed-238) followed from late
  2024, several times as fast.
- **Reconnaissance drones** watch the front day and night and direct the artillery onto what they find.
  The Ukrainian **Leleka-100** ("leleka" is Ukrainian for stork) is one: a small fixed-wing drone launched
  by hand or catapult, flying for hours with a gimballed camera.
- **Strike drones**, from first-person-view quadcopters carrying an anti-tank grenade to fixed-wing drones
  that dive into a target tens of kilometres away, have made every vehicle near the front a target.
- **Interceptor drones**, fast, bullet-shaped quadcopters launched against the Shaheds, appeared in 2025:
  a drone that costs a few thousand dollars to stop one that costs tens of thousands.

The game puts you on both ends of that war: in the cockpit of a fighter or a Gepard against the Geran
waves, and at the console of a drone command center that sends its own Storks, strike drones,
quadrotor interceptors and X-12 jet interceptors out over the front.

## 10.2 Drone defense: the single mission

![Closing in on a Geran-3](images/geran_chase.png)

*Mission: Drone defense* in the single mission screen (Ukraine, Gulf of Finland and Suwałki Gap only).
Russian Geran drones are on their way to a friendly city, or one time in four to a nuclear power plant
(South Ukraine, Loviisa or Ignalina). They start already in
the air from the two nearest launch sites; the first arrives 9-12 minutes after you start, the others 30-75
seconds apart. You take off from the nearest airfield with air-to-air missiles, the gun and two Paveways
(the F-117A: the Paveways and extra fuel; the Retro F-117 carries the missiles).

| | Drone | In the game |
|---|---|---|
| <img src="images/units/ac_geran2.png" width="200"> | **Geran-2** (Shahed-136) | Piston engine and pusher propeller, about 185 km/h, low (600-1,500 ft). No radar, unarmed: it flies straight at its target and dives into it. |
| <img src="images/units/ac_geran3.png" width="200"> | **Geran-3** (Shahed-238) | The jet version: about 600 km/h, flying higher (2,500-5,000 ft). Otherwise like the Geran-2. |

- The **primary objective** is met when every drone is down or through and no more than the briefed number
  got through. A drone that hits the nuclear power plant fails the mission.
- The **secondary objective** is the launch site the drones came from: Paveways.
- The wave is 4 to 12 drones; higher opponents and harsher situations send more, a bigger share of them
  Geran-3s, and let fewer through.
- The early warning network shows every drone on the TAC display (open deltas) and on the map. They have no
  radar and don't fight back, but the Geran-2 is small, slow and low: **slow down behind it** and use the
  gun or a Sidewinder. Flying past one at 500 kt gives you a second to shoot.
- Each drone shot down counts 15 points.

<table>
<tr>
<td width="40%"><img src="images/mfd_map_drones.png" alt="Drones on the MAP page"><br>
The drones (crosses) on the MAP page, on their way to Poltava.</td>
<td><img src="images/geran_missile.png" alt="A Sidewinder on its way to a Geran"><br>
A Sidewinder on its way.</td>
</tr>
</table>

In Ukraine strike missions a few drones may also cross the theater; shooting them down earns points too.

## 10.3 Drone waves in the campaign

In a Ukraine campaign the enemy sends a wave of **six Geran-2s** every 80, 55, 40 or 30 minutes (Green to
Elite), warned 3 minutes ahead, at a friendly city, or an airfield when no city is in reach. They cruise
at about 150 m. **The first drone through destroys its target.** The board posts a DEFEND (DRONE DEFENSE)
mission: you were there and every drone was shot down. A wave costs the enemy 12 materiel.

Your airfields' Gepards and Stinger teams engage the drones that come within their reach, and a manned
Gepard (chapter 9.13) is a fine way to spend a wave: its airburst rounds were made for this. A drone
command center's interceptors and X-12s (10.4) can meet them on the way.

## 10.3a The missile war

The drone theaters' campaigns have missile strikes too, both ways.

**Iskander.** The enemy's TELs work under the same logistics rules as your launch sites. First it
builds an **Iskander launch site** behind its front: intelligence reports it in the log, and its
helipad shows on the map in red. Three loads of equipment come in one by one by Mi-24 from the
nearest enemy airfield; a helicopter shot down on the way means that load must be flown again, and
a site not finished within a day is abandoned. Once built, a TEL parked at the site goes on the
board as **DESTROY THE ISKANDER LAUNCH SITE**; destroy it and the enemy must build a new site
before it can fire again. Every few hours (5 to 2.5, Green to Elite) a TEL leaves the site with two
missiles from the stock of the site's supply base (the enemy's An-72s restock it like any other
munition, so intercepting them counts too). It drives about 8 km towards the front, sets up for
12 minutes and fires at a friendly airfield or city up to 450 km away. While it drives and sets up, the board
carries a **DESTROY THE ISKANDER TEL** mission at its firing point (a CAS mission the AI flies too) and
the log says when it can fire. The launch is announced with the time to impact (well under a
minute at short range). Only a **Patriot** can intercept the missiles: they come down too high and
fast for NASAMS, the guns and the fighters. Each one that gets through destroys what it hits.

**Kh-101.** Every few hours a Tu-95 flies a quarter of the way from its base towards its target and
lets six Kh-101 cruise missiles go; the launch is announced. They fly low (60 m), around a dogleg,
at some 800 km/h, and radars see them only within about 25 km. Patriots, NASAMS, the guns, your
fighters (and you: lock one up) can all shoot them down. Getting to the bomber first stops the
raid.

**FP-7 and Flamingo.** Command orders the friendly side's own launch sites at spots it picks,
behind the front and well clear of the airfields (at least 15 km). Each is a LOGISTICS mission (two
cargo loads, as an air defence site; the AI's helicopters fly them if no player does). Built, a
site sets up for 15 minutes and fires at the nearest enemy SAM site in reach (an airfield when there
is none): two FP-7 ballistic missiles (200 km) or one Flamingo cruise missile, which leaves its ramp
on a rocket booster in a column of smoke, drops it after ten seconds and cruises on its turbofan.
The enemy's SAMs made for such targets can shoot them down: the S-300 family (SA-10, SA-12, SA-21),
the Buk (SA-11, SA-17) and the point defences (SA-15, SA-22); the older systems (SA-2, SA-3, SA-5,
SA-6, SA-8, SA-13) cannot engage a cruise missile low over the ground, and leave it to the guns,
the MANPADS teams and the fighters. A site rests 40 minutes between salvos and draws
its missiles from its supply base's stock (LOGISTICS tab).

## 10.3b Tomahawk strikes

Where a carrier group sails with you (every theater with a friendly carrier, from 1983 on: not in
the Vietnam era), its escorts carry **BGM-109 Tomahawk** cruise missiles, and any player can order
them at a target of his choice, for materiel.

On the **MISSIONS** pane press **TOMAHAWK STRIKE**. The map rings what the missiles may be aimed
at: the enemy SAM sites you know of, his airfields, ships, strategic facilities, forward batteries
and launch sites, anywhere in the theater. Click one, set the number of missiles (1 to 4, 10
materiel each) and press **ORDER**. The ships take five minutes to programme the missiles; then
they rise one by one from the destroyers' launch cells on their boosters, tip over, drop the
booster, spread their wings and fly to the target low over the ground at some 880 km/h (around a
dogleg on a long flight). On the Ops screen of the player who ordered them the unit view opens at the
launch: the destroyer, the first missile leaving it, then the missile all the way to its target
(close the window any time). The log gives the launch with the time to impact, and the result: how
many hit and how many were shot down. An order whose target is destroyed before the launch is
called off and its materiel returned. The ships take the next order 20 minutes after the last.

The first missile is aimed at the target itself and destroys it; the others come down round it,
on what stands there (the guns of a battery, a site's launchers). What can stop them is what
stops the Flamingo (10.3a): the enemy's modern SAMs (SA-10, SA-11, SA-12, SA-15, SA-17, SA-21,
SA-22) within about 8 km of the missile's path, his guns and MANPADS teams, and his fighters. In
the Cold War theaters few sites have such systems; against a target ringed by SA-15s or S-300s
send more than one, or send the SEAD first.

## 10.4 The drone command center

Your side can build drone command centers, much as it builds Gepard and Patriot sites, and anyone can
fly drones from their consoles. A center launches four types of drones, up to five in the air at once.

**Building and manning a center.** Designate a DRONES site (chapter 9.13) and fly in its one load
(chapter 9.14). It starts with 4 Storks, 8 FP-2s, 6 interceptors and 4 X-12s, and orders a resupply as soon as one
type runs out. On the AIR DEFENSE tab, **ENTER** takes you to its console, **LEAVE** back to the Ops screen.

![The drone command center's console](images/drone_console.png)

The desk screen is the ground control station: the drone list on the left, the map with the drones, their
routes, the terrain's height in shades and contour lines, friendly units and the enemy units your drones
have found. The large screen shows the selected drone's camera, with a flight path marker in the forward
view. The screen at the top right shows each drone's battery (an X-12's fuel).

**Launching a drone.**

1. Press **NEW DRONE** and pick the type: **STK**, **FP2**, **INT** or **X-12**.
2. Click the map to add waypoints (up to 12). Clicking a contact ends the route on it.
3. Select a waypoint to change it: **TYPE** changes its type, **ALT+** / **ALT-** its height, **DEL**
   deletes it. Drag it to move it. The map's arrows pan, **C** centres, **+** and **-** zoom.
4. Press **LAUNCH** (**CANCEL** drops the plan). The drone leaves the rail and flies its route; the rail
   is ready for the next one 15 seconds later (*RAIL READY*).

| Waypoint | Drones | What it does |
|---|---|---|
| **NAV** | All | Fly over it, on to the next. |
| **LOITER** | All | Circle it until told otherwise (Stork 900 m, FP-2 600 m, interceptor 400 m, X-12 1,500 m radius). Must be the last point. |
| **TERMINATE** | FP-2 | Dive into the ground point. Must be the last point. |

A route that ends without either circles its last point. Waypoints can be changed while the drone flies.

**Flying it.** Click a drone or its row to select it. **NEXT** makes the selected waypoint the next one,
**FWD** switches between the gimballed camera and the forward flight camera. **MANUAL** (or **MAN** on the
panel) flies it with the stick, rudder and throttle (the stick holds the attitude when released); **AUTO**
sends it back on its route. Flown by hand, the winged drones (Stork, FP-2, X-12) have no pitch or bank
limits: hold the stick back and they loop, hold it over and they roll all the way round. The panel's **FLIR**, **ZOOM**, **TRACK** (hold the camera on the point under
its crosshair) and **SLAVE** (back to the next waypoint) work the camera like a targeting pod. The list
shows each drone's state: AUTO, LOITER, ATTACK, MANUAL, DIVE, LOCK. A drone with an empty battery (or an
X-12 with an empty tank) goes down and is lost.

## 10.5 The drones

<table>
<tr>
<td width="25%"><img src="images/units/ac_stork.png" alt="Stork-100"><br><b>Stork-100</b> surveillance drone</td>
<td width="25%"><img src="images/units/ac_fp2.png" alt="FP-2"><br><b>FP-2</b> attack drone</td>
<td width="25%"><img src="images/units/ac_interceptor.png" alt="Interceptor"><br><b>Interceptor</b> quadrotor</td>
<td width="25%"><img src="images/units/ac_x12.png" alt="X-12"><br><b>X-12</b> jet interceptor</td>
</tr>
</table>

| | Stork-100 | FP-2 | Interceptor | X-12 |
|---|---|---|---|---|
| Role | Surveillance | One-way attack | Air-to-air, one-way | Air-to-air, one-way |
| Cruise / top speed | 90 / 120 km/h | 180 / 215 km/h, 300 km/h in the dive | about 200 km/h at hover throttle / 600 km/h | 500 / 700 km/h |
| Endurance | 2.5 h | 1.2 h | about 8 min, less at high throttle | 15 min (126 km) at cruise, about 7 min flat out |
| Sensor | Finds air defences and ground units within 6 km | 2 km | None | None |
| Cameras | Forward and gimballed zoom | Forward and gimballed | Forward only | Forward only |
| Lock-on | - | - | 500 m | 3 km |
| Warhead | None | Destroys everything within about 60 m | Detonates within 6 m of its target | Detonates within 10 m of its target |
| Planned height | 800 m | 300 m | 500 m | 1,000 m |

**STORK-100.** Slow, quiet and patient. It finds enemy SAM sites, guns, MANPADS teams and armour within 6 km
and marks them on the map, for every console and every player: the FP-2s can strike them, the war map shows
them, and your ground units' guns can fire at what it sees. A LOITER point over a road or a front place
keeps it watching. Moving enemy armour is only known while a drone or a friendly unit has it in sight.

**FP-2.** A simple fixed-wing one-way attack drone with a heavy warhead: it destroys every ground unit within
about 60 m, of either side, so mind your own. End its route with **TERMINATE** on a contact the Stork found,
and it dives into it. If controlled manually, simply put the camera's crosshair on the target and fly it in.

**INTERCEPTOR.** A rocket-shaped quadrotor, up to 600 km/h, with only about eight minutes of battery, less at
full throttle. Fast enough to catch a Geran-2 easily; the jet Geran-3 *can* be caught, but it is very
difficult. Plan a **LOITER** point in the target's path at its height: the map shows aircraft and drones in
the air with their heights.

**X-12.** A jet-powered winged interceptor built to hunt the jet Geran-3: a slim aluminium body with an
orange nose, a carbon delta wing and a small turbojet, launched off the rail like the others. At 700 km/h
it is faster than any Geran, and with a quarter of an hour of fuel it reaches 126 km out at cruise. It
cannot hover or turn on the spot like the quadrotor: it flies wide circles (1,500 m) round its loiter point
and turns like an aircraft. Its seeker locks on the same way as the interceptor's (below), but from as far
as **3 km**, and keeps the lock out to 8 km. Locked on, it steers itself after its target at up to 15 g,
at full throttle on AUTO (flown by hand, at your throttle). Its warhead is as heavy as the FP-2's: flown
by hand into a SAM site, a radar or a gun, it destroys it and every ground unit within about 60 m.

**Lock-on.** Press fire (the fire key, the stick's trigger, a gamepad's fire button) and the interceptor
locks on to the aircraft or drone nearest its flight path marker, within 500 m and inside the circle drawn
round the marker (about 20°); yellow brackets mark what it would lock on to. The camera boxes the target, the list says LOCK, and from then on it steers
itself: open the throttle and let it close in. Press fire again to let go. It loses the lock beyond 1.5 km. It can't tell friend from foe, so keep it away
from friendly aircraft; a crash into the ground sets off its warhead too, friendly units nearby included.

**Against air defences.** The enemy's radars and gunners find a drone only within 2 km, and their shells and
missiles have a much smaller chance of killing something so small. A drone is not invisible, but it gets
closer than any aircraft.

## 10.6 Drone tactics

- **Stork first.** An FP-2 without a target is a wasted FP-2. Send a Stork to loiter over the front place or
  the road, and wait for its contacts.
- **Strike columns on the move.** An enemy armour column on the road is a line of contacts: one FP-2 per
  vehicle, the Shilka and the IFVs first.
- **Interceptors don't chase.** At hover throttle a Geran-2 drifts away from an interceptor following it. Put
  the interceptor in the drones' path, loitering at their height, and let the lock-on do the rest; or fly it
  by hand at full throttle for the last mile.
- **Watch the batteries.** The interceptor's flight time of eight minutes is short; launch it when the wave 
  is close, not when it is announced, and remember that full throttle eats the battery even more quickly.
- **X-12s for the jets and the far ones.** Save the X-12s for Geran-3s and for waves still far from the
  center: loiter one in their path at their height and its 3 km lock does the rest. Against slow Geran-2s
  close to home the cheaper quadrotor interceptor does the job just as well.
- **Share the picture.** In multiplayer, what one center's Stork finds, every drone center's FP-2s can strike.


---

# 11. MULTIPLAYER

The dynamic campaign is best fought together: up to 64 pilots and drone operators on one side, one
flying SEAD while another leads the helicopters in, a third mans the Gepard at the airfield the raid is
heading for. There are many roles for players to fill, not everyone has to be a hotshot in a fighter jet.

## 11.1 Your name

The MULTIPLAYER screen asks for your name first; the other players know you by it, and the
campaign keeps your sorties under it: join again under the same name and they are yours again. In
a VR headset, click a text field with the laser pointer and a keyboard opens under it; press its
keys with the trigger and DONE when finished. Keys type at the blinking cursor: click in the text
to place it, or move it with ← and →. The career's pilot name uses the same field.

## 11.2 Joining

JOIN A GAME lists the **public servers** at the top: each one's name, the pilots in it out of
how many it takes, the theater, the situation and the campaign's clock. JOIN on a row connects
to it (REFRESH fetches the list again; a server of another game version is greyed out). The
same list is on the web at https://sm-master.playspoon.com, where a server opens up for its
settings, the places each side holds and who flies what.

Or type the server's IP address or host name, with the port after a colon if it is not the
default 28989 (`192.168.1.20`, `sm89.example.org:29000`, `[2001:db8::1]:28989`), and CONNECT.
Either way you come to the campaign's Ops screen; your aircraft waits at a friendly base.

## 11.3 Hosting

HOST A GAME serves a new campaign (theater, opponents, situation) or one of your saved ones, and
you fly in it. Give the server a name (the others see it when they join; without one it is
"<your name>'s campaign"), choose the UDP port and how many players may join, and whether the
game is on the public server list (on by default); to play over the internet,
forward that UDP port to your computer in your router. The campaign is saved on your computer as
when you play alone.

## 11.4 Who decides what

The server decides how the war is fought, for everybody: realistic damage, realistic guidance, no
crashes, time of day (moonlit nights shorten the enemy's visual range), friendly fire, whether losses cost resources, whether the friendly AI flies missions, and of course the campaign's own options. The weather is the same for
everybody: the same clouds in the same places, and the same lightning strikes. Each player keeps their own flight model, avionics, HUD, shaders, shadows and lights, and picks their aircraft for each sortie in the briefing.
The F-117A flies as the real aircraft (two bays, no gun, no AIM-9 or AIM-120); the Retro F-117 is the
same airframe from the base's F-117As, flown as the classic game's (four bays, gun, air-to-air
missiles, classic cockpit).

## 11.5 On the Ops screen

The Ops screen and the campaign itself work as when you play alone (chapter 9). In coop:

- **PLAYERS** lists everybody in the campaign: who is on the mission board, who flies what, the
  sorties flown and objectives achieved, points and rank, and each player's ping; under it the
  leaderboard keeps every pilot's record, also of those who have left (a newcomer taking a free
  slot does not take the record with it); **ALL TIME** above it shows the server's pilot roster,
  every pilot's points over all the campaigns it has run (9.11). The line at the bottom names the
  campaign's rules.
- **CHAT** has every message of the game so far (newest at the bottom, the list scrolls) and a
  field to write one: Enter or SEND sends it. In a VR headset a keyboard opens under the field.
- **SAVE & EXIT** (top right, under the clock) leaves the campaign; as the host it also ends the
  game for the others. On a server that is not yours the button reads **DISCONNECT**: the war goes
  on on the server, and nothing is saved on your computer.
- **The enemy fights harder the more of you there are.** With two players its raids, insertions,
  armour columns, SEAD, patrols and AWACS come about 1.5 times as often, with three 1.9 times, with
  four 2.3 times; more patrols fly at once, raids bring more escorts, and the enemy earns and buys
  more to pay for it. Its pilots and gunners don't get any better. The tempo follows the players
  connected, rising over a few minutes and falling more slowly, so a player dropping out for a moment
  changes little; the Ops footer shows it (*ENEMY TEMPO x1.9*). The enemy's fighters and alarms also
  deal with each of you where you were seen, so flights far apart each draw their own interceptors.
- **Each player flies their own aircraft.** Accepting a mission never puts two players in one aircraft.
  Players who accept the same mission fly it as one flight; when somebody is already on it, the mission's
  details name them and the button reads **JOIN FLIGHT**. To sit in another player's aircraft, use
  **JOIN AS GUNNER** in FLIGHTS once they fly.
- Every player takes their own missions from the board and may order insertions. Kills and
  objectives count for the player whose weapon it was. Players taking off from the same base line
  up in a staggered formation on the runway: the first in the middle, far enough down the runway
  for the others, then rows of two behind.

## 11.6 Chat and radio

Who joins and leaves, and what the players write, comes up on a panel next to the HUD's lower
right corner, with the sender's name; it grows with the messages (the last six, the newest at the
bottom) and fades out once they are a few seconds old. In flight, press **Y** to write: a field
opens under the panel, which stays up while you type, and every key types into it (none of the
other keys works meanwhile). Enter sends the message, Esc cancels it. What you send shows in the
panel too.

In the air the other players are friendly contacts on the MFD; their missiles and tracers show
like yours. Another player can be locked and shot at like an enemy: with the server's **friendly
fire** rule the hits damage them, without it missiles burst harmlessly and rounds just spark.

Your cannon hits are judged on your computer and checked by the server; missiles and bombs are
flown by the server.

**The radio.** Hold **CapsLock** to talk and every player in the game hears you, in the air,
on the Ops screen or in the menus, through a radio's loudspeaker: a narrow band, a hiss under the voice
and the squelch's click as each transmission starts and ends. Any joystick or VR controller
button can be mapped to *PTT* in the CONTROLS dialog (the right VR controller's stick click by default); it talks while held. The microphone
opens the first time you press the key. While you transmit, the panel next to the HUD reads
TRANSMITTING; while someone else does, it shows who is on the radio, and so does the PLAYERS
list, where MUTE silences a player for you. OPTIONS > SOUND has the radio's volume, the
microphone's gain and which microphone to use, and turns push-to-talk off.

If your connection drops during a sortie, your aircraft waits for you for 30 seconds: join again
under the same name and fly on. After that the sortie ends as aborted.

## 11.7 Dedicated server

The game's executable runs a server without a window with `--dedicated`:

```
stealth-mission-89 --dedicated --theater ukraine --name "Friday night ops" --port 28989 --friendly-fire
```

| Switch | |
|---|---|
| `--name <text>` | Server name, shown to the players. |
| `--port <n>` | UDP port (default 28989). |
| `--max-players <n>` | 1 to 64 (default 64). |
| `--theater <id>` | central_europe, cuba, desert_storm, gulf_of_finland, korea, libya, middle_east, north_cape, persian_gulf, suwalki, ukraine, vietnam. Default: the saved campaign's, else central_europe. |
| `--roe <0..2>`, `--opponents <0..3>`, `--seed <n>`, `--start-hour <h>` | A new campaign's options. |
| `--sky-ratio <x>` | The sky runs x times faster than real time (default 24: a day per hour). |
| `--clear-sky` | A new campaign without weather (else it changes once or twice a day). |
| `--classic-damage`, `--classic-guidance`, `--classic-time` | Classic damage, guidance and a fixed time of day instead of the default realistic damage, realistic guidance and moving sun and moon. |
| `--no-crashes`, `--friendly-fire` | The other rules. |
| `--airframe-losses` | A new campaign where a player's lost aircraft comes out of your side's AI fighters or helicopters. |
| `--no-crew-scaling` | The enemy's tempo stays the same however many players are connected (11.5). |
| `--classic-terrain` | The classic flat ground instead of the default rolling hills and highlands; the players see and fly the server's terrain. |
| `--save <file>` | The campaign file (default `campaigns/dedicated.json` in the game's folder for your files, Appendix B). |
| `--pilots <file>` | The pilot roster, every pilot's scores over all the server's campaigns (default next to the save: `dedicated.roster.json`). |
| `--send-rate <hz>` | How often the moving world goes to the players, 1 to 15 times a second (default 7.5). More is smoother; less leaves bandwidth for more players. |
| `--master <url>` | The server list to be on (default `https://sm-master.playspoon.com`; reported every 30 seconds). |
| `--no-master` | Not on the server list: players join by address. |
| `--plain` | Log lines instead of the console screen. |
| `--no-rotate` | When the campaign is won or lost, keep it instead of starting the next one. |

The server saves the campaign (which side holds which place, what is destroyed, the players'
records, its rules) every minute and when it stops, and goes on from the save when it starts
again, under the rules it was started with: the rule switches apply to a new campaign. Started
with another `--theater` than the saved campaign's, it begins a new campaign and keeps the old
save next to it (`dedicated.json.<theater>.bak.json`).

While no player is connected the war waits: the clock stops, and the enemy takes nothing while
nobody can defend it. The first player to join sets it going again. The server list shows such
a server as *waiting for players*.

When the war is won or lost, every player sees the result with each pilot's record and a
countdown. Two minutes later (at once, if nobody is connected) the server keeps the finished
campaign as `dedicated.json.<theater>.won-<time>.json` (or `lost-`) and starts a new one in the
same theater. The players are disconnected and join the new campaign again.

The pilots' points stay: the server records every campaign's scores in its pilot roster
(`--pilots`) whenever it saves, and the players see them on the leaderboard's ALL TIME page and
the server list's page as the server's top ten. A roster made for the first time takes in the
saved campaign and the finished ones kept beside it, so a server that ran before keeps its
pilots' earlier points. Delete the roster file (with the server stopped) to start the scores
afresh; a roster file the server cannot read stops it rather than be written over.

In a terminal the server shows a console screen: its uptime, the places and airfields each side
holds, the players and what they do, and the recent events with their times (UTC). **q**, Esc or
Ctrl-C stops it (it saves first). Without a terminal (a service, `--plain`) it writes the events
as log lines; SIGTERM or Ctrl-C stops it the same way.


---

# 12. AREAS OF CONFLICT

Twelve theaters, from the Cold War's hottest corners to the war in Ukraine and the Baltic. Each has its own map, weather,
bases and enemy order of battle; the enemy's aircraft and air defences are listed in chapter 13. Most are
"what if" wars: the date in each heading is the date the missions are set on, which also decides the moon
and the stars over you at night.

## 12.1 Libya - 14 April 1986

On the night of 14-15 April 1986, American F-111s from England and Navy jets from the carriers in the
Mediterranean struck Tripoli and Benghazi in Operation **El Dorado Canyon**, in reprisal for a terrorist
bombing in West Berlin. The Gulf of Sidra, which Libya claimed as its own waters, had seen American and
Libyan aircraft clash twice before. The theater covers the Libyan coast and the gulf: desert, clear skies
most days, a long sea approach. Libya flies MiG-23s, MiG-25s and MiG-29s, defends itself with SA-2 and
SA-5 batteries, and puts missile boats to sea. Friendly F/A-18s fly from the carriers.

## 12.2 Persian Gulf - 18 April 1988

The **Tanker War**: from 1984 Iran and Iraq attacked each other's oil tankers, and the US Navy escorted
Kuwaiti tankers through the Gulf under the American flag. On 18 April 1988, after an American frigate had
struck an Iranian mine, the Navy struck back in Operation **Praying Mantis**, its biggest surface battle
since the Second World War. The enemy here is Iran, flying the American-built F-4E, F-5 and F-14 it bought
before 1979, with Hawk, Rapier and Tiger missiles and missile boats with Seacats. Over water and coastal
desert, in the clearest weather of all the theaters, with nowhere to hide but low over the sea.

## 12.3 North Cape - 1 March 1985

Arctic Norway and the Kola Peninsula, home of the Soviet Northern Fleet and its ballistic missile
submarines. In a war in the 1980s, NATO's plans called for carrier strikes on Murmansk's bases, while the
Soviets would have tried to break out into the Atlantic past the North Cape. Expect frequent low overcast,
snow, and the northern lights on clear nights. The enemy flies MiG-25s and MiG-31s, MiG-29s, Su-27s,
carrier-based Yak-38s and an IL-76 radar aircraft; SA-5 and SA-10 batteries, a large phased-array radar,
Krivak frigates, cargo ships and a surfaced Typhoon guard the coast.

## 12.4 Central Europe - 8 September 1987

The war that was never fought: NATO against the Warsaw Pact over the two Germanys, the most heavily
defended airspace on earth. Here you meet the Soviet Union's best: MiG-29s and Su-27s, MiG-31s with long-range
missiles, an IL-76 AWACS, and the densest SAM belt of any theater: SA-5, SA-10, SA-11, SA-12 and SA-13, an
over-the-horizon radar, patrol boats in the Baltic. Clear skies only 15 % of the time. Its land fronts make it
a theater for armour columns in the campaign.

## 12.5 Vietnam - 2 May 1993

Hanoi and Haiphong, two decades after the American war ended, in a conflict that never happened. Jungle and
mountains, and thunderstorms in nearly a third of the missions. The enemy's MiG-23s carry AA-6 missiles, its
Yak-38s fly from the sea, and its SA-2s, the same type that fought the American air raids of 1965-72,
stand beside SA-5s.

## 12.6 Middle East - 6 October 1990

The eastern Mediterranean and the Levant, seventeen years to the day after the Yom Kippur War began. A
hypothetical war against the region's Soviet-equipped air forces, flown from friendly bases and carriers, under mostly clear
skies. MiG-23s, MiG-29s and MiG-31s, F-5s, and SA-2 and SA-5 batteries.

## 12.7 Desert Storm - 17 January 1991

The first night of the air war against Iraq, the F-117A's finest hour. Kuwait and southern Iraq, mostly
clear desert skies. Iraq flies everything from MiG-17s to MiG-29s and French Mirage F-1s with radar missiles,
behind SA-2 and SA-5 batteries and a mass of anti-aircraft guns. Friendly F-15s and A-10s share the sky
with you.

## 12.8 Cuba - 3 November 1994

A Caribbean island theater, decades after the missile crisis of 1962, with sea and land targets alike.
MiG-17s with guns only, MiG-21s, MiG-23s and MiG-29s, SA-2 and SA-5 batteries, missile boats, an
intelligence trawler and tankers. Tropical weather, with storms in about one mission in seven. With no land
front to cross, the campaign here is fought by air.

## 12.9 Korea - 25 June 1996

The peninsula north of the demilitarized zone, on the anniversary of the North's invasion of 1950.
Mountainous terrain, changeable weather: any sky is likely. North Korea has the widest mix of all: MiG-17s
to Su-27s, SA-2, SA-5, SA-8B, SA-10 and SA-12, missile boats with SA-N-6s, and armed fishing boats.

## 12.10 Ukraine - 1 October 2026

Eastern Ukraine, Crimea and southern Russia: a front line from Kharkiv to Kherson, open farmland and ruined
towns at the front. This is the modern war. The enemy flies MiG-31s, Su-34
strike fighters and Su-35s, with an IL-76 radar aircraft behind them; its air defence is a layered network
of S-400 (SA-21), Buk-M2 (SA-17), Pantsir (SA-22) and Tor-M2 (SA-15) systems under an over-the-horizon radar.
Geran drones cross the front in waves (chapter 10). In the campaign, armour columns fight their way between
the towns of the Donbas (chapter 9.7), and the drone command centers come into their own.

## 12.11 Gulf of Finland - 15 April 2027

Southern Finland, Estonia and the north of Latvia against St Petersburg, Novgorod and Pskov, in a war that
breaks out on the Finnish and Estonian borders. The front runs from Karelia down the Finnish border to the
coast at Vaalimaa, across the gulf to Narva, through Lake Peipus and along the Estonian and Latvian borders;
the fighting flares on the Karelian Isthmus, at Narva and at Pechory. Boreal forest, thousands of lakes and
a grey, often overcast sea. You fly from Finnish and Estonian bases (Helsinki, Utti, Lappeenranta, Tallinn,
Ämari, Tartu, ...); the enemy flies the same modern air force and air defences as in Ukraine, behind an
over-the-horizon radar at Lekhtusi, with the Baltic Fleet's boats off Kronstadt. Geran drones come from
launch sites round Pskov, Luga and Lodeynoye Pole, at the Finnish and Estonian cities and the Loviisa
nuclear power plant.

## 12.12 Suwałki Gap - 1 June 2027

Kaliningrad, north-east Poland, Lithuania and western Belarus, a few days into a Russian incursion from
both sides. Pincers out of Kaliningrad past Gołdap and Vištytis and out of Belarus past Druskininkai,
Lazdijai and Sejny have left a corridor of about 30 km round Suwałki and Kalvarija, the only land link
between Poland and the Baltic states; elsewhere the front still follows the borders. Lakes, forests and
farmland, close to true scale. You fly from Polish and Lithuanian bases (Białystok, Szymany, Kaunas,
Vilnius, Šiauliai, ...) against the Kaliningrad bastion (Chkalovsk, Donskoye, Chernyakhovsk, Baltiysk)
and the Belarusian bases (Lida, Grodno, Baranovichi, Machulishchy). Geran drones come from Kaliningrad and
Belarus.


---

## 12.13 Eras

Each theater is set in its own year, but most can be flown in another era too: pick the *Era* on the
single mission or campaign screen and only the theaters fought in it are listed, each with that
era's year after its name. The enemy then flies that era's aircraft, its SAM sites are that era's
(an SA-5 site of the 1990s is an SA-2 battery in the Vietnam era, an SA-21 one today), its guns and
MANPADS are the period's (the SA-7 in the Vietnam era, the SA-24 today), and the friendly side fields
the era's air defences: no Patriot, NASAMS, Gepard or Phalanx in the Vietnam era. You choose from
the aircraft and the stores in service at the time; tick *Any aircraft* to fly any of them against
the era's enemy (an F-22 over Hanoi in 1972, say).

| Theater | Vietnam era | Cold War | Today |
|---|---|---|---|
| Vietnam | 10 May 1972 (Linebacker): MiG-17s, MiG-21s, SA-2s | own (1993) | |
| Cuba | 27 October 1962 (the missile crisis) | own (1994) | |
| Korea | 23 January 1968 (the Pueblo crisis) | own (1996) | 25 June 2026: MiG-29s, S-300 class SAMs |
| Middle East | 6 October 1973 (Yom Kippur): MiG-21s, SA-2, SA-3, SA-6 | own (1990) | 14 April 2018: MiG-29s, Su-35s, Pantsirs, Buks |
| Central Europe | 21 August 1968 (the Prague Spring) | own (1987) | 8 September 2026: Su-34s, Su-35s, S-400s |
| Libya | | own (1986) | 19 March 2011 (Odyssey Dawn): MiG-23s, Mirages, SA-3s, SA-6s |
| Persian Gulf | | own (1988) | 18 April 2026: Iran's F-14s and F-4s, Tor and S-300 class SAMs |
| North Cape | | own (1985) | 1 March 2027: Su-34s, Su-35s, S-400s |
| Desert Storm | | own (1991) | 20 March 2003 (Iraqi Freedom) |
| Ukraine, Gulf of Finland, Suwałki Gap | | | own (2026-2027) |

The Vietnam era's MiG-19s and Il-28 bombers, the Su-22s, Su-24s and Su-25s and the Mi-8 transport
helicopters fly in their eras only. Some aircraft are stand-ins until the right ones are built: the
Tu-95 flies the Vietnam era's transports, and the Mi-8 the Mi-4's place over Cuba in 1962.

## 12.14 The skies

The sky is as much a part of a theater as its ground. Behind each choice of *Weather* there are several
kinds of sky, with all ten kinds of clouds between them, and each only comes where and when it does in
nature. Within a kind the shape, size, height and place of every cloud are left to chance.

| Weather | Kinds of sky | When and where |
|---|---|---|
| **Clear** | Cloudless | Anywhere, most often over the deserts |
| | **Cirrus** in streaks along the high wind | Anywhere |
| | A veil of **cirrostratus**, with a halo round the sun | Ahead of a front, mostly in the temperate and northern theaters |
| **Scattered** | Fair weather **cumulus** | Over warm land by day: few in the morning and evening, fewer over water, more over hills |
| | Cumulus in streets along the wind | With a fresh wind, by day |
| | Trade wind cumulus | Over warm seas, day and night |
| | A mackerel sky: **altocumulus** and **cirrocumulus** | Anywhere |
| | Lens-shaped clouds, alone or piled up like plates | In a strong wind, one on each crest of the waves behind mountains, the next some 10 km farther on |
| | Altocumulus with turrets | In warm air, mostly at night and in the morning: thunder to come |
| **Broken** | Towering cumulus | In warm air by day, tallest over mountains |
| | Fields or rolls of **stratocumulus** | Anywhere, rarely over deserts |
| | Banks of altocumulus | Anywhere |
| | Rings of cumulus round clear sky | In polar air over an open sea; they die out inland |
| **Overcast** | Low **stratus**, with poor visibility below it | In cool, calm air, mostly at night and in the morning; never over deserts |
| | An even deck of stratocumulus | Anywhere |
| | **Altostratus**, the sun as if behind ground glass | Ahead of rain |
| | **Nimbostratus**: hours of rain or snow, with dark shreds of cloud under it | Anywhere, rarely over deserts |
| **Storm** | Single **cumulonimbus**, some still growing, most under an anvil, with sun between them | In warm air and little wind, mostly in the afternoon |
| | A squall line: a wall of storms across the wind | In warm air and a fresh wind |
| | A supercell: one giant, turning, alone for 80 km round | In very warm air and a strong wind, on summer afternoons in the temperate theaters, in spring in the tropical ones; two to five storms in a hundred |
| | Storms hidden in a layer of rain cloud | Mostly in cold air |

The bases of heaped clouds rise with the ground under them, and are lowest over the sea and in cold air
and highest over a hot desert in the afternoon. A storm is wider than it is tall, and an old one's
anvil trails 20 to 40 km downwind of it. A cloud base is a wall between you and everything that
needs to see you: a low deck hides you from fighters above it, the streets and rings leave long clear
lanes, and in a line of storms the gaps are few.

# 13. KNOW YOUR ENEMY

These tables show the aircraft, air defences, ships and armour you may encounter.

Ranges are in km. **Radar range** is the distance at which the radar signal reaches zero. 
**lock range** is the distance within which a missile may be launched.

Theaters: LB Libya, PG Persian Gulf, NC North Cape, CE Central Europe, VN Vietnam, ME Middle
East, DS Desert Storm, CU Cuba, KO Korea, UA Ukraine, GF Gulf of Finland, SG Suwałki Gap. 

## 13.1 Aircraft

| | Aircraft | Description |
|---|---|---|
| <img src="images/units/ac_mig17.png" width="200"> | **MiG-17 Fresco** | Older fighter. Pulse radar, 50 km. Armament: AA-2 (IR, 14 km) in DS; guns only in CU and KO. |
| <img src="images/units/ac_mig21.png" width="200"> | **MiG-21 Fishbed** | Light fighter. Pulse radar, 40 km. Armament: AA-2 (IR, 14 km); AA-6 (IR, 50 km) in DS. Theaters: CU, KO, DS. |
| <img src="images/units/ac_mig23.png" width="200"> | **MiG-23 Flogger** | Fighter, the most common type. Pulse radar, 50 km. Armament: AA-2 (IR, 14 km) in CU, KO, DS, LB, ME; AA-8 (IR rear-aspect, 12 km) in CE; AA-6 (radar or IR, 50 km) in VN. |
| <img src="images/units/ac_mig25.png" width="200"> | **MiG-25 Foxbat / MiG-31 Foxhound** | Interceptors (same model). MiG-25: pulse radar 70 km, AA-6 (semi-active radar or IR, 50 km); CE, LB, NC. MiG-31: Doppler radar 100 km, AA-9 (semi-active radar, 82 km) in CE, NC, UA, GF, SG; AA-6 in ME, UA, GF, SG. |
| <img src="images/units/ac_mig29.png" width="200"> | **MiG-29 Fulcrum** | Fighter. Doppler radar, 80 km. Armament: AA-10 (active radar, 64 km) in CE, NC; AA-10 (IR rear-aspect, 64 km) in CU, KO, DS, LB, ME. |
| <img src="images/units/ac_su27.png" width="200"> | **Su-27 Flanker** | Fighter. Doppler radar, 80 km. Armament: AA-10 (IR rear-aspect, 64 km). Theaters: CE, KO, NC, UA, GF, SG. |
| <img src="images/units/ac_su27.png" width="200"> | **Su-34 Fullback** | The modern theaters' strike fighter (drawn with the Su-27 model). Doppler radar 80 km, AA-8 (IR rear-aspect, 12 km). Theaters: UA, GF, SG. |
| <img src="images/units/ac_su27.png" width="200"> | **Su-35 Flanker-E** | The modern theaters' fighter: taller fins and a longer tail sting than the Su-27. Doppler radar 100 km, AA-12 (active radar, fire and forget, 72 km). Theaters: UA, GF, SG; the Modern era of CE and NC, and of ME with the AA-10. |
| <img src="images/units/ac_su27.png" width="200"> | **Su-30SM Flanker-H** | Two-seat multirole fighter with canards, from 2012. Doppler radar 100 km, AA-12 (active radar, fire and forget, 72 km). Theaters: UA, GF, SG; the Modern era of CE, and of ME with the AA-10. |
| <img src="images/units/ac_su27.png" width="200"> | **Su-33 Flanker-D** | The Northern Fleet's carrier fighter with canards and folding wings, from 1998, flying from shore bases here. Doppler radar 80 km, AA-10 (active radar, 64 km). Theater: the Modern era of NC. |
| <img src="images/units/ac_yak38.png" width="200"> | **Yak-38 Forger** | Carrier-based fighter. Pulse radar, 50 km. Armament: AA-2 (IR, 14 km) in VN; AA-8 (IR rear-aspect, 12 km) in NC. |
| <img src="images/units/ac_mirage_f1.png" width="200"> | **Mirage F-1** | Fighter (Iraq). Doppler radar, 100 km. Armament: AA-6 (semi-active radar, 50 km). Theater: DS. |
| <img src="images/units/ac_f5.png" width="200"> | **F-5 Tiger** | Light fighter. Pulse radar, 40 km. Armament: AA-2 (IR, 14 km) in ME; AIM-7 (semi-active radar, 44 km) in PG. |
| <img src="images/units/ac_f4e.png" width="200"> | **F-4E Phantom** | Fighter. Enemy in PG: pulse radar 70 km, AIM-9 (IR rear-aspect, 12 km). Friendly and unarmed in CE, CU, KO, NC, UA, VN. |
| <img src="images/units/ac_f14.png" width="200"> | **F-14 Tomcat** | Fighter (Iran). Doppler radar, 80 km. Armament: AIM-9 (IR rear-aspect, 12 km). Theater: PG. |
| <img src="images/units/ac_il76.png" width="200"> | **IL-76 Mainstay** | Airborne early warning aircraft. Doppler radar, 200 km, sees all around. Armament listed: AA-10 (active radar, 64 km). Theaters: CE, NC, UA, GF, SG. |
| <img src="images/units/ac_an72.png" width="200"> | **An-72 Coaler** | Transport. No radar, unarmed. All theaters; a typical air-to-air mission target. |
| <img src="images/units/ac_mi24.png" width="200"> | **Mi-24 Hind** | Attack helicopter. Flies low, hovers, guns a low and slow player at close range; hunts a downed pilot (chapter 7.10). |
| <img src="images/units/ac_uh60.png" width="200"> | **UH-60 Black Hawk** | Friendly rescue helicopter (chapter 7.10). |
| <img src="images/units/ac_geran2.png" width="200"> | **Geran-2** (Shahed-136) | Attack drone (Ukraine). Piston engine and pusher propeller, about 185 km/h, low. No radar, unarmed: it flies straight at its target and dives into it. Shown on the TAC display as an open delta. |
| <img src="images/units/ac_geran3.png" width="200"> | **Geran-3** (Shahed-238) | The jet version: about 600 km/h, flies higher. Otherwise like the Geran-2. |
| <img src="images/units/ac_f18.png" width="200"> | **F/A-18C/D Hornet** | Friendly fighter. No threat. LB, ME, NC, PG, CE, GF. In the Modern era's campaigns it flies patrols and strikes, defending itself with AMRAAMs and Sidewinders. |
| <img src="images/units/ac_a4.png" width="200"> | **A-4E Skyhawk** | Friendly light attack jet of the carriers and of Israel. No threat. The Vietnam era of VN, CU, KO and ME, where it flies the campaign's strikes too, with a pair of Sidewinders. |
| <img src="images/units/ac_f15.png" width="200"> | **F-15 Eagle** | Friendly fighter. No threat. DS. |
| <img src="images/units/ac_a10.png" width="200"> | **A-10 Thunderbolt II** | Friendly ground attack aircraft. No threat. DS. |

## 13.2 Air defences

SAM sites appear on the map as radar sites. The site model differs by theater; the SAM type
determines radar and missile:

| CE / UA / GF / SG | LB | PG | KO | VN | DS |
|---|---|---|---|---|---|
| <img src="images/units/sam_ce.png" width="150"> | <img src="images/units/sam_lb.png" width="150"> | <img src="images/units/sam_pg.png" width="150"> | <img src="images/units/sam_ko.png" width="150"> | <img src="images/units/sam_vn.png" width="150"> | <img src="images/units/sam_ku.png" width="150"> |

| SAM | Radar | Radar range | Missile guidance | Lock range | Theaters |
|---|---|---|---|---|---|
| **SA-2** | Pulse | 200 | Radar command | 125 | CU, KO, DS, LB, ME, VN |
| **SA-5** | Pulse | 350 | Radar command | 150 | CE, CU, KO, DS, LB, ME, NC, VN |
| **SA-8B** | Pulse | 125 | Semi-active radar | 65 | KO |
| **SA-10** | Doppler | 320 | Active radar | 125 | CE, KO, NC, UA, GF, SG |
| **SA-11** | Pulse | 200 | Semi-active radar | 100 | CE |
| **SA-12** | Doppler | 250 | Active radar | 125 | CE, KO |
| **SA-13** | Pulse | 125 | IR (rear-aspect) | 65 | CE |
| **SA-21** (S-400) | Doppler | 400 | Active radar | 200 | UA, GF, SG |
| **SA-17** (Buk-M2) | Doppler | 250 | Semi-active radar | 110 | UA, GF, SG |
| **SA-22** (Pantsir) | Doppler | 130 | Semi-active radar | 60 | UA, GF, SG |
| **SA-15** (Tor-M2) | Doppler | 125 | Semi-active radar | 50 | UA, GF, SG |
| **Hawk** | Doppler | 175 | Semi-active radar | 125 | PG |
| **Rapier** | Pulse | 75 | Semi-active radar | 65 | PG |
| **Tiger** | Pulse | 65 | Radar command | 30 | PG |

| | Radar | Description |
|---|---|---|
| <img src="images/units/oth_ce.png" width="200"> | **OTH / LPAR radar** | Over-the-horizon and large phased-array early warning radars. Doppler, 500 km. No missiles; a detection raises the theater-wide alarm. CE, UA, GF, SG (OTH), NC (LPAR). |

## 13.3 Guns and MANPADS

With *Air defence* set to *Real* in the Realism section (the default), guns and shoulder-launched
missiles defend the enemy's airfields, the targets and the towns.

| Unit | Where | Sees you | Reach |
|---|---|---|---|
| **ZSU-23-4 Shilka** | 1-3 around each enemy airfield and target | Its Gun Dish radar (on the RWR as **A**: your EMV counts as against a SAM), or by eye | 2.5 km, below 2000 m. Fires bursts of 23 mm tracers |
| **S-60** | Batteries of 2-4 guns at airfields and targets (not in a cold war) | By eye only | 6 km, below 4500 m. Its 57 mm shells burst in black puffs around you |
| **ZSU-57-2** | One battery in three has these tracked twin S-60s instead of the towed guns | By eye only | As the S-60, two shells at a time |
| **KS-19** | In the Vietnam era (12.13) about half the batteries are 4-6 of these 100 mm guns, with their **SON-9 Fire Can** radar beside them | Laid on the Fire Can's track (on the RWR as **FC**: your EMV counts as against a SAM), by night and through cloud; without it by eye | 12.5 km, below 9000 m. Slow to fire, its big black bursts reach further than the S-60's |
| **MANPADS team** | In and around the towns | By eye only | 5 km, below 3500 m. Fires an SA-14 (IR) at most once a minute; no radar warning |
| **SA-9 / SA-13** | An SA-9 Gaskin (from 1968) or an SA-13 Gopher (from 1976) at the enemy's airfields (in a cold war at half of them), some of the targets, every fourth SAM site, the forward batteries, with every third armour column (9.7), and by the edge of about half the towns | By eye only | 4.2 km (SA-9), 5 km (SA-13), below 3500 m. Four IR missiles 12 s apart, then 90 s to reload; no radar warning |

Seeing by eye takes daylight or moonlight (about 8 km by day, 4 km under a full moon, 2 km on a
moonless night with the *Time of day* switch on) and a clear line of sight through the clouds.
Bombs, missiles and the gun destroy the guns and the teams; a HARM fired at a Shilka's or a Fire
Can's radar on the HARM page flies at the spot where it stands. Without their Fire Can a KS-19
battery's crews lay the guns and set the fuses by eye: they fire only at what they see, and their
bursts scatter several times wider.

## 13.4 Ships

Ships stand out on the open sea: they are drawn from about 25 km away and keep their detailed
models further out than other objects. Every ship shows on the HSD, where the cursor can lock it.

| | Ship | Description |
|---|---|---|
| <img src="images/units/ship_missileboat.png" width="200"> | **Missile boat / Patrol boat** | Armed with ship-based SAMs. Missile boat: SA-N-4 (Doppler 200 km, semi-active radar, 30 km), SA-N-5 (pulse 150 km, IR, 30 km) in LB, CU, KO; SA-N-6 (Doppler 320 km, active radar, 125 km) in KO; Seacat (pulse 200 km, radar command, 30 km) in PG. Patrol boat: SA-N-5, SA-N-7 (pulse 200 km, semi-active radar, 100 km) in CE, UA, GF, SG. |
| <img src="images/units/ship_destroyer.png" width="200"> | **Destroyer** | Warship. LB, PG, NC, VN, ME, DS, CU, KO. |
| <img src="images/units/ship_krivak.png" width="200"> | **Krivak** | Soviet frigate. NC. |
| <img src="images/units/ship_aegis.png" width="200"> | **Aegis cruiser** | Cruiser. PG. |
| <img src="images/units/ship_typhoon.png" width="200"> | **Typhoon** | Soviet ballistic missile submarine (surfaced). NC. |
| <img src="images/units/ship_tanker.png" width="200"> | **Oil tanker** | Tanker. LB, PG, CU. |
| <img src="images/units/ship_cargo.png" width="200"> | **Cargo ship** | Freighter. NC; merchant ships also appear in CU, ME, DS and KO. |
| <img src="images/units/ship_trawler.png" width="200"> | **Trawler** | Intelligence trawler. CU. |
| <img src="images/units/ship_fishing.png" width="200"> | **Armed fishing boat** | KO. |
| <img src="images/units/ship_carrier.png" width="200"> | **Aircraft carrier** | US carriers (USS America, Nimitz, Kennedy, ...). Friendly; takeoff and landing base in carrier missions (not for the F-117A; the Retro F-117 flies them). |

Only the missile boats and patrol boats carry air defences. The other ships have no air defences in
the game.

## 13.5 Armour

In the dynamic campaign each place has a garrison of tanks and infantry fighting vehicles, and armour
columns drive between the places (chapter 9.7). Your targeting pod tracks them as they move.

| | Vehicle | Side | Description |
|---|---|---|---|
| <img src="images/units/gnd_t90.png" width="200"> | **T-90** | Enemy | Main battle tank. 125 mm gun, 3 km. Two or three in each garrison, three in each column. |
| <img src="images/units/gnd_bmp2.png" width="200"> | **BMP-2** | Enemy | Infantry fighting vehicle. 30 mm autocannon, 2 km. Its infantry takes the places its column reaches. |
| <img src="images/units/gnd_shilka.png" width="200"> | **ZSU-23-4 Shilka** | Enemy | One in every third column, besides those at the airfields and targets (13.3). |
| | **ZSU-57-2** | Enemy | Twin 57 mm guns in an open turret: one in every third column, and in some of the S-60 batteries (13.3). Against vehicles out to 1.5 km. |
| <img src="images/units/gnd_leopard2.png" width="200"> | **Leopard 2** | Friendly | Main battle tank. 120 mm gun, 3 km. |
| <img src="images/units/gnd_bradley.png" width="200"> | **M2 Bradley** | Friendly | Infantry fighting vehicle. 25 mm autocannon, 2 km. |
| <img src="images/units/gnd_gepard.png" width="200"> | **Gepard** | Friendly | Anti-aircraft tank: two at each friendly airfield, one in each column, and the sites you build (chapter 9.13). |

## 13.6 Your own air defences

Your side's places are defended too: two Gepards and two Stinger teams at each airfield, a Stinger team
in each city, Patriot batteries at the airfields well behind the front, and whatever Gepard, Patriot and
drone sites the players build. They engage enemy aircraft and drones by themselves.


---

# 14. ANTI-SUBMARINE WARFARE

A submarine is the one enemy no radar sees. It runs deep and slow under the waves, listening, and
the first a carrier group may know of it is the noise of its torpedoes in the water. Against it the
navy sends helicopters: an MH-60R Seahawk can lay a field of listening buoys in minutes, hover to
lower its own sonar, sweep low over the sea with its magnetic anomaly detector, and drop a torpedo
that finds the submarine by itself. This chapter tells how to fly the hunt (chapter 3.15 tells of
the aircraft).

## 14.1 The hunt

Somewhere ahead a submarine is under way. You are told where it was last reported: the **datum**,
a few kilometres from where it really is. From there it is yours to find, track and sink before it
does what it came to do. Submarines are never seen: only heard, felt by the MAD, or, for a few
minutes now and then, glimpsed as the feather of spray a periscope cuts when one comes up to
periscope depth to snorkel.

Every so often a submarine **stops dead** and shuts down all it can for a few minutes: no passive
sensor hears it then, and its trace vanishes from the waterfalls. It does the same whenever it
hears a helicopter **hovering low near it** (within some 2.5 km), and stays silent for a couple
of minutes after the helicopter has gone. A ping still finds a silent submarine, and so does the
MAD.

**Single missions.** In the eight theaters with a friendly carrier, an MH-60R's mission is a hunt
from the carrier and back (`--asw-scenario blockade|convoy|carrier` picks one, else the seed does):

- **Blockade.** A submarine slips out of an enemy port to break our blockade. The line it must not
  cross lies between the port and the carrier group; the map shows it as a red dashed line.
- **Convoy.** It closes on one of the carrier's escorts to torpedo it.
- **Carrier.** It goes for the carrier itself.

The **Gulf of Finland** has no carrier: its hunt is always a blockade, flown from Helsinki. A
submarine of the Baltic Fleet slips out of the gulf toward the open sea, and the line it must not
cross runs from Helsinki to Tallinn. The gulf is shallow (100 m), its layer high.

With more opponents there are two. The hunt is won when every submarine is sunk; it is lost when a
submarine fires on its target (from some 8 km) or crosses the line. Then land back on the carrier.

**The campaign.** Theaters with a friendly carrier have an **ASW** offer on the mission board, which
only the MH-60R flies (and the MH-60R flies nothing else). Taking it, a submarine is reported closing
on the carrier's group some 22 to 28 km out; its datum is your first waypoint. Sinking it achieves
the objective. Leave it alone and it may torpedo one of the carrier's escorts. In the Gulf of
Finland the offer is the breakout past the Helsinki-Tallinn line instead (*ASW - submarine breaking
out past Helsinki and Tallinn*).

If nobody takes the hunt, the **AI flies it** like the board's other missions: two Seahawks from the
carrier (or Helsinki) search round the datum with their buoys and dips, hold the submarine after a
while near it, hover over it and drop their torpedoes. Its sinking achieves the mission and they
fly home.

## 14.2 The crew

The pilot flies; the **sensor operator** in the cabin runs the sonar and the weapons. You can be
either:

- **Alone.** The in-flight menu's **GUNNER'S SEAT** entry takes you back to the console (`--seat
  gunner[@seconds]`), and the AI flies: on along the route, or holding the dip hover you ask for
  (**HOVER**, 14.4). **LEAVE** takes you back to the pilot's seat.
- **With a friend.** In a campaign, a second player joins your Seahawk from the FLIGHTS tab (*JOIN
  AS GUNNER*) and sits at the console while you fly. He hears and sees what the sensors report; the
  route he lays becomes your waypoints; his torpedo release drops your torpedoes. If you leave or
  lose your connection, he carries on with the AI flying.

The pilot has the MAD (14.3) and can drop the torpedoes with his own release (the SMS page shows
them; the operator's program goes with them) and lower the dipping sonar from the MAD page.

## 14.3 The MAD

A submarine's steel hull bends the earth's magnetic field. The **magnetic anomaly detector** in its
towed body ("the bird") feels that, but only close: within some 700 m slant range, and so strongly
only right over the submarine that it is the tool for the last minutes of a hunt, to pin down a
contact the sonar has found, or to confirm one before a torpedo goes.

![The MAD page: a pass over a submarine, the trace far over the threshold, a mark made](images/mfd_mad.png)

The MAD is the pilot's: the **MAD** page is on his right MFD (or any MFD's format row).

- **MAD** (top left) lowers or raises the bird. Lower it at up to 120 kt. It feels a submarine only
  while you are at most **300 ft** over the sea; the height turns yellow above that, the speed red
  over 120 kt.
- The **trace** shows the last 30 seconds, newest on the right, against the red dashed **mark
  threshold**. The sea gives a little noise; a submarine a rising, then falling bulge as you pass
  over it, the higher the closer. **GN-** and **GN+** change the scale (±20 to ±2.5 nT).
- A pass over the threshold drops an **automatic mark**: a fix where the bird was, a red cross on
  the operator's map, which the tracker takes as a fix (**MARKS** counts them). **MARK** drops one by
  hand, where you are now.
- **DIP** lowers or raises the dipping sonar (from a low, slow hover: 14.4). When the operator asks
  for the dip hover, the page shows **DIP HOVER REQ** in yellow, and **IN DIP HOVER** in green once
  you are below 70 ft and 5 kt; a message on the HUD tells you too when he asks, and when he no
  longer needs it.

Fly MAD runs low and straight, 60 to 100 kt, across the area the sonar points to: a cloverleaf of
crossing runs over the estimated position finds it.

## 14.4 The sonar

The console's main display has three pages, chosen with the keys along its bottom bezel:
**SONAR**, **WPN** and **MAP**. The keyset beside it drops the buoys and works the sensors; the small
screen above shows who flies, the aircraft's height and speed, the dipping sonar's and the MAD's
state, the buoys left, the torpedoes and their arming, and the layer.

![The sensor operator's console in the cabin](images/asw_console.png)

### The sensors

| Sensor | What it does |
|---|---|
| **SSQ-53 DIFAR** buoy | Listens, and tells the **direction** of what it hears. Four carried. |
| **SSQ-62 DICASS** buoy | Listens all round (no direction), or **pings**: an echo gives range, bearing and closing speed. 24 pings, one every 10 s. Two carried. |
| **SSQ-36 BT** buoy | Measures the water's temperature down from the surface: it reports where the **layer** is some 25 s after it splashes, then sinks. Two carried. |
| **AQS-13F dipping sonar** | Lowered on its cable from the hover, to as deep as 440 ft (134 m): listens (with direction) or pings: a far more powerful ping than the DICASS's, finding submarines out to some 30 km (the DICASS 12 km). |

- **Dropping a buoy.** The **DIFAR**, **DICASS** and **BT** keys drop one at once, where the
  aircraft is: it falls on its chute (a few seconds) and splashes. On the MAP page, the **D**, **C**
  and **B** buttons drop one at a point instead: touch the map, and it goes when the aircraft passes
  over the point (a yellow square until then). At most **four buoys** are live at a time: scuttle one
  (its **SCUTTLE** button on the SONAR page) to drop another. A buoy lives 30 minutes.
- **Hydrophone depth.** The SONAR page's **HYD** button sets how deep the next buoys hang their
  hydrophones: **SHAL** (27 m) or **DEEP** (120 m).
- **The dip hover.** The sonar goes down only from a low, slow hover, and the pilot flies that:
  the **HOVER** button (in the SONAR page's title bar, and on the MAP page) asks him for it, and
  lights yellow while asked; press it again when you no longer need it.
  - *The AI flying* (you alone at the console): it slows down and comes to a hover where it is,
    then sinks slowly (some 8 ft a second) to **40 ft** over the sea and holds it there. The status
    screen's pilot line follows it: *AI (HOVER 180 FT)* on the way down, *AI (IN DIP HOVER)* once
    there, and the console tells you to lower the sonar. It keeps the hover while the sonar is in
    the water, even after you cancel the request; with the sonar up and the request cancelled it
    flies on along the route, climbing back to the height it flew before.
  - *A player flying*: he gets a message on his HUD, and his MAD page shows *DIP HOVER REQ* until
    he is there. Your status screen shows *DIP HOVER REQUESTED*, then *IN THE DIP HOVER*.
- **The dipping sonar.** **DIP** lowers it or raises it: only in the dip hover (at most 70 ft over
  the sea, at most 5 kt), else the console says so. **DEPTH-** and **DEPTH+** move it 10 m up or
  down. With the sonar in the water, flying faster than 15 kt or climbing 150 ft above it **parts
  the cable**: the sonar is lost for the sortie.
- **Pinging.** **PING** (or the sensor's own button on the SONAR page) switches the selected DICASS
  or the dipping sonar between listening and pinging. A ping finds what passive listening misses and
  gives the range, but every submarine within 25 km hears it: it turns away, sprints and goes deep
  under the layer for a while.

**The layer.** The sea's warm surface water lies over colder water below; sound bends away from the
boundary, the **layer**, some 30 to 120 m down. A sensor and a submarine on either side of it hear
each other much less (15 dB less, twice that for a ping's echo). Submarines like to run under it.
Drop a BT first: once it reports, the layer's depth is on the SONAR page and the status screen
("LAYER ?" until then). Then hang the hydrophones on the submarine's side of it: usually DEEP, and
the dipping sonar under it.

**What a sensor hears.** A submarine is louder the faster it runs, much louder when it cavitates
(fast and shallow) or snorkels at periscope depth. Ships are heard from far: the carrier and its
escorts too, so the waterfalls of buoys near the group are full of them. A torpedo in the water is
loud. A sensor also hears the pings of the other active sonars near it (25 km).

**Another sonar's ping** is a very loud event: every sensor near it hears it, whatever its cursor,
and the water rings on after it for several seconds, dying away. A moment later its **echoes** come
back off the submarines it reached, at their bearings, the later the longer the sound's way round
by them. An echo comes back however quietly the submarine runs, even stopped: one DICASS or the
dipping sonar pinging lights the submarines up on the DIFARs around it, each giving a bearing.

### The waterfalls

![The SONAR page: three DIFARs, each with the submarine marked A; a torpedo's trace curving across the first; the DICASS's pings](images/asw_sonar.png)

The SONAR page shows a **waterfall** for each sensor in the water, one under the other: the buoys
and, while it is down, the dipping sonar. Across each runs the **true bearing** from the sensor,
000 to 360; down it runs time, the newest report at the top, four a second (some 100 s in all). Each
row is how strongly the sensor hears each direction:

- the sea's noise is a fine speckle;
- a **contact** is a bright trace at its bearing, narrower the surer the bearing (the stronger it is
  heard); a ship's or a torpedo's cavitating screws make a broader one. As the contact moves past the
  sensor its trace **slants across** the waterfall: a slow drift for a submarine, a fast curve for a
  torpedo;
- another sonar's **ping** is a bright dash at its bearing, the whole row lit and a glow ringing on
  under it for some seconds; its **echoes** off submarines are short sharp dashes at their bearings,
  a moment after it; the sensor's own ping a bright row;
- a **DICASS** cannot tell direction, so its waterfall is a **frequency spectrum** instead (0 to
  250 Hz across): each contact is a set of thin vertical **tonal lines**, its machinery's hum (50 Hz
  on a diesel boat, 60 Hz on a nuclear one) and its blade rate (higher the faster it goes) with their
  harmonics; a ship's or a torpedo's cavitating screws wash broad noise under them. Pings show as
  lines near 200 Hz (a dipping sonar's) and 220 Hz (a DICASS's), an echo's shifted a little by its
  Doppler. The cursor there is a frequency, and a DICASS's contacts cannot be marked.

Each waterfall's header has the sensor (B2 DIFAR, DIP AQS-13F), its range from you, its hydrophone
depth and mode, and the strongest contact: its signal over the noise (SNR) and bearing, and after a
ping its range and Doppler (closing speed, kt). A BT buoy shows its temperature profile instead.
Touch a header to select the sensor (PING acts on it).

### Listening

The headset hears **one sensor in one direction**. Touch or drag on a waterfall: the yellow
**listening cursor** goes there, and you hear that sensor at that bearing, the bearing and the
signal of what is under it shown at the cursor's top. Drag along the waterfall to sweep round; drag
down onto another waterfall to listen to that sensor instead. **AUDIO** turns the headset off and on.

- Pointed **where nothing is**, you hear only the faint hiss of the sea.
- A **submarine** runs on electric drive with no cavitation: a smooth, low rush of water past its
  hull, its machinery's hum and its motor's thin whine faint under it.
- A **ship** is the churning beat of its screws, heavy and slow for the carrier, quicker for the
  smaller ships.
- A **torpedo** is a fast, high, cavitating whine: unmistakable.
- Another sonar's **ping** is loud whatever the cursor (louder pointed at it), and rings on for
  seconds; an **echo** is a short, fainter ping, heard with the cursor on its bearing.

Listening tells a submarine from the ships around it: on a waterfall full of traces, sweep the
cursor across them and listen for the one that is not a ship.

### Marks and triangulation

A DIFAR gives a bearing, not a range: two of them, or more, cross on the contact. **Mark** a trace
and the map draws its bearing line:

1. Choose the mark's letter with the **MARK ID** button in the SONAR page's title bar (A to H, a
   letter for each contact you follow).
2. Put the cursor on the trace and press **MARK**: a cyan triangle and the letter at the top of the
   waterfall, a dotted line down it.
3. Mark the **same contact with the same letter** on the other sensors that hear it.

A mark **follows its trace** as it moves across the waterfall. When the trace fades into the noise
the mark stays where it was and turns grey (lost) until the trace comes back near it. An **echo**
can be marked too, for half a minute after it went by: put the cursor on its dash and press MARK.
**MARK** on a marked trace deletes the mark (so does selecting it on the map and **DEL**).

Marks **fade** on the map over five minutes from when their trace was last seen (cyan, then grey,
then dark) and are gone after that; a fading mark's line still counts for its letter's estimate.

On the MAP page each mark is a dashed **bearing line** from its sensor, its letter boxed on it. A
letter on two or more sensors also shows where its lines cross: a **yellow ring** at the estimated
position, as wide as its likely error, labelled with the letter, the number of sensors and the
error (*A 3X 0.3KM*). The more sensors hold it, and the wider the angles between their lines, the
smaller the ring. Lines nearly parallel (sensors in a row with the contact) cross badly: lay your
buoys round where it may be.

### The tracker

Crossing the passive bearings is your work: the map draws no bearing lines of its own, only your
marks'. The console's tracker takes only the fixes that need no crossing: the range and bearing of
an echo of your own DICASS's or dipping sonar's ping, and the MAD's marks (the faint dots and red
crosses on the map). It fits **tracks** to them: a yellow diamond labelled S1, S2... with its course
and speed (*S1 040/6*), a line ahead where it will be in two minutes, and a ring as wide as its
error. Fixes and tracks fade over five minutes and are gone after that.

## 14.5 The map

![The MAP page at 4 km: three DIFARs' marks A crossing on the estimate ring; the route](images/asw_map.png)

The MAP page is the tactical picture, north up, round the aircraft (the green arrow):

- the **buoys** (D, C, B in a ring; grey while falling), a pinging DICASS ringed;
- the **dipping sonar** (DIP) while it is down;
- the **ships** (friendly blue, enemy red) and the **datum** (a yellow cross in a ring), a
  blockade's **line** (red; the campaign's Helsinki-Tallinn line too);
- the **marks**, their **estimates**, the tracker's **fixes** and **tracks** (14.4), all fading
  over five minutes;
- the **torpedoes**: white running, red homing;
- the **MAD trail** while the bird is out: the aircraft's path coloured by what the MAD felt there,
  blue in the sea's noise through green and yellow to red at the strongest reading on the trail
  (kept five minutes): the red is where you passed closest to the submarine. The MAD's trace (14.3)
  shows in a window in the bottom left corner, which takes no touches;
- the **route** (white, numbered), a buoy drop on it boxed in yellow with its letter, and the
  mission's own waypoints after it (grey, M1, M2... and LAND).

**Buttons.** **RNG-** and **RNG+** (or the keyset's ZOOM keys) zoom from 1 to 64 km; drag the sea to
pan, **CTR** to centre on the aircraft again. **D**, **C**, **B** put a drop waypoint at the next
point you touch: the route goes there and the buoy drops as the aircraft passes over it. **HOVER** asks the pilot for the dip hover (14.4).

**The route.** Touch the sea to add a waypoint after the selected one (or at the end); drag a
waypoint to move it; touch one to select it, **DEL** removes it (a drop waypoint with its buoy),
**CLR** the whole route and its drops. The mission's waypoints move and go the same way, all but
LAND; a waypoint added after a selected M point joins them. The route is shared: it becomes the
pilot's first waypoints, before the mission's own, on his HSD, map and WAY pages, and the AI flies
it when nobody is in the pilot's seat. A route waypoint is passed within 1 km of it (a drop
waypoint within about 100 m) and then leaves the route. Put several drop waypoints in a row to sow
a buoy field in one pass.

## 14.6 Torpedoes

The **Mk 54** is a lightweight homing torpedo. Dropped on a parachute, it enters the water, runs out
on its programmed heading, and after its **enable delay** starts its **search pattern**, listening
and pinging ahead of it. When it finds a submarine in its seeker's cone (35° either side, 1.5 km,
half that across the layer) it homes at 45 kt. It runs 8 minutes in all. A hit (within 15 m) sinks
the submarine: a column of water rises from the sea.

![The WPN page: the snake pattern sketched, one torpedo searching](images/asw_wpn.png)

The **WPN** page sets it up:

- **STATIONS**: the stores on each station; touch a torpedo's station to drop that one next.
- **MK 54 PROGRAM**:
  - **HDG**: the heading it runs out on (- and + in 15° steps; **AUTO**: the aircraft's heading at
    release).
  - **DELAY**: seconds it runs straight before it searches (0 to 60), to carry it from the drop
    point to where the submarine is.
  - **PATTERN**: **STRAIGHT** on, a **CIRCLE** some 700 m across, a **SNAKE** weaving either side of
    its heading, or a **HELIX** circling up and down between ceiling and floor.
  - **CEILING** and **FLOOR**: the depths it searches between.
- The **sketch** shows its first three minutes from the aircraft; the **TORPEDOES** list the ones in
  the water: running out, searching or homing, depth and time.
- **ARM**, then **RELEASE** (the keyset's big red key, which flashes while the release is armed).
  Each release needs arming again.

**Release limits.** Over the sea, at most **300 ft** and **100 kt**: lower and slower is better. Not
from the deck.

**Placing the drop.** A torpedo dropped right over a submarine may find it at once; one dropped
farther off needs its heading and delay to bring it to where the submarine will be, then a pattern
that covers the error of your fix: a circle or a helix round a good fix, a snake across a bearing.
Set the depths to bracket where it runs: under the layer if it has gone deep. A submarine that hears
a torpedo near it sprints away and may break its lock; a second torpedo after a miss often catches it.

**Hellfire.** A submarine at **periscope depth** leaves a small feather of spray on the sea. A
Hellfire striking within 25 m of it sinks it: lase the feather with the targeting pod and fire.

![A Mk 54's hit: the water thrown up over the sunk submarine](images/asw_plume.png)

## 14.7 Tactics

- **Start from the datum.** Fly there fast, then lay a field round it: a DIFAR on each side of where
  it may be, a few kilometres apart, a BT first to find the layer.
- **Listen before you ping.** Passive DIFARs give the submarine no warning. Find it, mark it on two
  or three buoys, and let the crossing pin it.
- **Don't hover over it.** A helicopter hovering low near a submarine makes it stop and go silent:
  lay the buoys in passing, and dip away from where you think it is.
- **A silent submarine still echoes.** If the traces are gone, one ping from a DICASS or the
  dipping sonar shows it on every DIFAR around as an echo: mark those. The dipping sonar's ping
  reaches much farther (some 30 km) than a DICASS's.
- **Then close in.** Ping with a DICASS or the dipping sonar for a range, or run the MAD over the
  estimate to be sure.
- **Shoot from a good fix.** Drop the torpedo over the estimate or ahead of the track's line, with a
  pattern that covers the error ring.
- **Mind the ships.** Near the carrier group the waterfalls are crowded: listen to each trace, mark
  the one that sounds like a submarine.
- **Mind the clock.** A submarine on its way to its target does not wait: the closer it gets, the less
  time is left.


---

# 15. ELECTRONIC WAR, STAND-OFF WEAPONS AND THE FLEET

The radars and the missiles keep moving on: jets that blind the radars, weapons the radars must
shoot down, a fleet that has to defend itself, and troops that come down by parachute.

## 15.1 The JSOW

The AGM-154C JSOW is a glide bomb: no motor, a pair of long wings that unfold off the pylon.
The F-16C, the Tornado and the F/A-18E carry it.

- It flies to the point you aim it at: the targeting pod's point or the ground lock, else the
  mission's primary target. Out of reach it stays on its pylon ("JSOW: target out of range");
  too close (under 6 km) as well.
- Its reach comes from your height and speed. A fast release trades speed for height first,
  then the bomb glides at its best speed and noses over into a steep dive onto the target.
  Low down it reaches some 20 km, from 30,000 ft well over 100 km. The HUD shows its launch
  zone like a missile's.
- It is small but not invisible: a SAM site that sees it close in may fire at it, and a hit
  brings it down ("JSOW shot down").

## 15.2 The MALD

The ADM-160 MALD is a decoy: a small jet that shows the air defences an aircraft's signature.
The F-16C, the F/A-18E and the EA-18G carry it.

- It flies at your altitude to the point you aim it at, then straight on for up to ten minutes.
- The sites see it as far as their missiles reach, come up tracking it (radars on the air are
  HARM targets) and fire at it. Every missile at a MALD is one not at you, and a site that
  just fired waits before it fires again.
- Launch the MALDs ahead of the strike, let the sites waste their salvoes, then go in.

## 15.3 The EA-18G Growler

The Growler is the Super Hornet's electronic attack two-seater. It flies like the F/A-18E, has
no gun, and carries the ALQ-218 receivers in its wingtip pods and up to three ALQ-99 jammer pods
(the centreline and the middle wing pylons), with HARMs, AMRAAMs and MALDs.

**The JAM page** (right DDI, only with jammer pods aboard):

| Button | Does |
|---|---|
| Left side | Picks one of the five strongest radars heard (symbol, range; J by those jammed) |
| POD1-POD3 (top) | Sets that pod on the picked radar; again with the same radar: off it |
| XMIT (top) | The transmitters on or off |
| FWD1-FWD3 (right) | Sets that pod on the 60-degree sector ahead, turning with the aircraft |

A radar jammed sees every friendly aircraft much less until it comes within about 10 km of it
(its burn-through range), and its missiles may lose their lock. It covers your whole package,
not only you. But the noise is seen: jamming raises your own EMV.

**The electronic warfare officer.** In a campaign another player can take the Growler's back
seat (as he would an Apache's front seat) and work the JAM page there while you fly. The owner
can also sit in back himself; the autopilot then flies on along the route at the altitude and
speed it had.

## 15.4 Enemy jammers

The MiG-29, MiG-31, Su-27, Su-30SM, Su-33, Su-34 and Su-35 carry self-protection jammers. On the A-A radar's
B-scope a jamming fighter beyond about 26 km is a dashed strobe on its bearing marked JAM: you
know where it is, not how far. The radar cannot track it until it burns through, and the
datalink shows it only where a friendly radar burns through its noise.

## 15.5 The fleet's defence

From 1991 on (the Cold War theaters and today; not the Vietnam era) the destroyers that escort a
carrier are **Arleigh Burke** class ships. In a campaign they defend the group with their
**Standard missiles**, out of the vertical launch cells fore and aft: the SM-2MR, out to 35 km,
and from 2013 the **SM-6** on its booster, out to 50 km. They go for the sea-skimming missiles on
their way at the ships first (from 20 km out), then for the enemy's aircraft and cruise missiles
in reach (the SM-6 for his ballistic missiles too). A ship has twelve ready, fires one every eight
seconds and makes another ready every ten minutes. The same ships fire the Tomahawks you order
(10.3b).

The carriers and their escorts defend themselves with Phalanx mounts too: two on each carrier, on
sponsons just under the flight deck, one on each escort. A mount fights the nearest threat in
its reach with bursts of its 20 mm gun (you hear the tearing buzz, you see the tracers) and may
knock it down. It is the last line, not the only one: some always get through.

**Submarine missiles.** An enemy submarine closing on the carrier group comes up to periscope
depth some 45 km out and fires a salvo of two to four sea-skimming missiles ("Missile launch
from a submarine!", a plume on the sea). They climb off the water, skim it, pop up and dive at
the end. An escort hit sinks; the carrier takes it. The launch gives the submarine away: hunt it.

**A submarine on the surface.** A helicopter passing low near a submarine may bring it up to the
surface: its crew fires SA-14s from the fin for a minute and a half, then it dives. On the
surface everyone sees it, and bombs, missiles and gun rounds can sink it. A helicopter hovering
over it to hunt it does not: then the submarine goes silent.

**Attack boats.** Unmanned explosive boats (like the Sea Baby) race in at the fleet in swarms,
weaving until the last few hundred metres, then straight at a ship's side. They are small and
low: the Phalanx gets few of them. Guns, rockets, Hellfires and the AC-130 stop them.

**The fleet defence mission** (campaign, FLEET-DEF on the board while a carrier is afloat):
your own swarm of attack boats comes at the carrier group. Sink every one before one reaches a
ship. The gunships, the MH-60R, the AC-130, the A-10, the F/A-18E and the AV-8B fly it.

## 15.6 Paratroopers

The C-5 and the CH-47 can fly an insertion and drop paratroopers instead of landing troops.

- Load: PARA (the C-5 two sticks of 40, the CH-47 one stick of 30), aboard for an insertion.
- The jump: 500 to 1500 ft over the ground, under 150 kt, the C-5's ramp down. Fire: the stick
  goes, one man after another; their chutes open after two seconds.
- When the last man is down, most of the stick inside the drop zone (900 m round the place)
  takes it, if its garrison is destroyed (see 9.6): paratroopers dropped on a defended place take
  nothing. Men landing in the water are lost.

## 15.7 Pages that come with their weapons

The modern avionics offer a weapon's page only with that weapon aboard: the HARM display with
HARMs or Sidearms, the SLAM page with SLAM-ERs, the JAM page with jammer pods, the MAV page with
Mavericks. A bottom button whose page is not offered stays blank.

The MAV page (on the right MFD's bottom row instead of the map) shows the Maverick seeker's
infrared picture under its white cross. It looks where the targeting pod and the locks do: make it
the SOI to slew it and to lock what it holds with the lock key, as on the pod's page. While
nothing is locked the cross leaves a wide gap in its middle; locked, the gap closes round the
target. The small pointing cross shows where the seeker looks off the nose: steady on a lock
within the launch limits, flashing outside them. The first top button (and the zoom keys with the
page the SOI) switches between the wide and the narrow field of view; the wide one shows the
narrow one's corners. With the pod's page up beside it, the picture goes to whichever of the two
is the SOI (the other waits: STBY).

# 16. AIRCRAFT OPERATIONS

The flight line (chapter 3) introduces every aircraft, and most of them share the avionics of
chapters 4 and 5. This chapter is for the aircraft that work differently enough to need their own
instructions: the A-6C and the F-14B, flown from their panels without MFD pages, the F-35C and the
Rafale, flown through their touchscreens, and the Typhoon with its dot-matrix keys. The last section
takes the F-16C from cold and dark to ready to taxi.

## 16.1 THE A-6C INTRUDER

The Grumman A-6 was the US Navy's all-weather attack aircraft from Vietnam to Desert Storm: a
blunt, subsonic twin-jet that carried a heavy bomb load off a carrier deck, at night, under the
weather, and put it on a target its crew never saw. It did so with two men side by side and a
computer between them. The pilot flies on a television picture of the world drawn by that
computer; the **bombardier/navigator** (B/N) beside him finds the target on radar and tells the
computer where it is. The A-6C added a turret under the fuselage with infrared and low-light
television sensors for finding trucks on the trails at night.

In the game the Intruder is a carrier jet without a gun, a HUD or a single MFD. Everything this
manual says about the MFD pages does not apply to it: its weapons are worked from the panels
described here. It flies at up to 566 kt at sea level (Mach 0.89 high up), pulls 6 g, has the
terrain following autopilot, and carries its stores on four wing stations; the centreline
holds the sensor turret.

![The pilot's cockpit in an attack: the VDI over the horizontal display, the armament panel at the right](images/cockpit_a6.png)

### 16.1.1 The crew

The pilot sits on the left, the B/N on the right and a little aft. You can fly it three ways:

- **Alone, in the left seat.** An **automatic B/N** works the right seat for you (16.1.6).
- **Alone, in the right seat.** The in-flight menu's **GUNNER'S SEAT** entry moves you across
  (`--seat gunner[@seconds]`); the autopilot then flies on along the route, climbing over
  ground in its way. **LEAVE SEAT** takes you back.
- **With a friend.** In a campaign a second player joins your Intruder from the FLIGHTS tab, as
  for the other two-seaters, and sits in the right seat. There is **one panel for both of you**:
  a button or switch either of you moves, moves in the other's cockpit too. The B/N lays the
  sensor turret and designates the target; the trigger stays the pilot's.

From either seat the whole panel is live: the other seat's displays and instruments show what
they show him, and his controls are within your reach too.

Every control is worked by clicking it. The square **pushbuttons** stay in when pressed and turn
45 degrees to show it: a button standing on its corner, its lamp lit, is the one that is in. In
each group one button is in at a time. A click on a **toggle switch** or a **knob** moves it to
its next position.

### 16.1.2 The pilot's displays

#### The VDI

The vertical display indicator in the middle of the panel is the pilot's main flight
instrument: a red television picture of the world as the computer has it, seen through the
windscreen.

![The VDI: an attack with the target ahead, terrain clearance, and the landing display below the glide path](images/a6_vdi.png)

| On the picture | Means |
|---|---|
| Sky with clouds over a ground of dark patches | Attitude. The horizon banks and pitches as the real one does; the patches stream towards you with your speed, faster the lower you fly. |
| The bright road | The **flight path** the computer wants. Its far end points at the commanded course: keep it standing upright in the middle. It leans all the way to one side for a turn of 26 degrees or more. |
| The ball on a stem | The **impact point**: where the aircraft is going. |
| The hollow square | The **steering symbol**. Bank until the ball sits in it: it moves aside by the bank still to take up (the computer never asks for more than 26 degrees). |
| The dark square in a bright frame | The **target**, once one is designated. |
| Two bars beside the ball, coming down the picture | The **release marker**: it reaches the ball as the computer releases. |
| A blinking arrowhead over the ball | **Pull up** (high loft). |
| Marks at the sides and the top | The fixed aircraft reference; the PITCH TRIM knob moves the side marks. |

Four lights sit under it:

| Light | Lit when |
|---|---|
| **ATTACK** | An attack button is in. |
| **IN RANGE** | The release is less than 20 seconds away, or the rockets or the locked missile would reach. |
| **COMPUTER** | An attack is on with no target to steer to, or the computer is off. |
| **PLATFORM** | Only in the lamp test (flight mode TEST). |

#### The control box

Under the right of the VDI is the box that sets what the two displays show.

![The pilot's control box](images/a6_control_box.png)

- **DISPLAY**: **CONT ANALOG** is the picture above. **TC** (terrain clearance) replaces the
  ground with what the track radar sees ahead: the ridges out to the range of the **RANGE
  MILES** buttons (4, 3, 2 or 1) as silhouettes, the nearer the brighter. A silhouette that
  reaches up to the ball is ground you are flying into. **STBY** and **OFF** blank the
  tube.
- **PATH BRIGHT** dims the road. **PITCH TRIM** moves the reference marks.
- **HORIZONTAL**: the switch at the left picks the round display's picture (below), the one at
  the right turns it on, to standby or off.
- **CLEAR 200 / 500 / 1000** sets the clearance in feet for the round display's terrain
  pictures. **SCALE MI 5 / 10** is their range.
- **ONE SCAN**, **ERASE** and the DISPLAY / TRACK / BORE SGT switch move but change nothing in
  the game.

#### The horizontal display

The round tube under the VDI, in a compass ring that turns with your heading. Its windows show
the **TIME** in seconds to the release (to the target, with no release coming) and the **RANGE**
to the target in tenths of a nautical mile.

![The round scopes: search radar, terrain clearance plan and elevation scan on the pilot's display; the B/N's radar indicator](images/a6_scopes.png)

| Mode | Shows |
|---|---|
| **SRCH** | The search radar's map of the ground ahead, 60 degrees either side of the nose, out to the B/N's range. Two cursors cross on the target: a line along its bearing and a short arc at its range. |
| **TCPPI** | A plan of the ground 30 degrees either side of the nose that stands higher than your altitude less the clearance: what is lit is in your way. |
| **E-SCAN** | A side view along the nose, from the aircraft at the left: the ground as a bright line, your flight path as a straight line, and under it the clearance line. Keep the ground under the clearance line. |

#### The sight

The Intruder has no HUD. On the glare shield stands an optical sight that shows reticles and
nothing else: speed, altitude and heading are on the round instruments.

![The sight in a computed attack: the movable reticle on the target, the in range arc closing round it](images/a6_sight.png)

- The **fixed reticle** marks where the nose points: a cross with a dot, a dashed circle of 50
  mils radius, and dots every 10 mils.
- The **movable reticle**, two rings of arcs round a pipper, is placed by the computer. In an
  attack the computer releases, it lies on the target. In a rocket attack, or with no attack
  button in, it lies on the point where a rocket or bomb let go now would hit.
- The **in range arc** round the movable reticle appears with the IN RANGE light and closes to
  a full circle as the release comes.
- Two **breakaway bars** blink either side when it is time to pull up: for a high loft, or when
  you are about to fly into the ground.

The three lamps beside the control box (**NAV**, **A-A**, **A-G**) show the master mode; F2
steps it, and an attack button sets A-G by itself.

### 16.1.3 The armament panel

Between the seats, in reach of both. Nothing leaves the aircraft unless this panel says so.

![The armament panel: stations 1, 2, 4 and 5 switched to BOMBS, GENERAL in, master arm on](images/a6_armament.png)

| Control | Does |
|---|---|
| **Station switches** (five, the middle one unused) | Up **BOMBS**, middle off, down **ROCKETS** (rockets and missiles). Only stations switched in release. Selecting a weapon with Space sets the switches for its stations; switching a station in selects its weapon. |
| **RESELECT** light | An attack is on and no station that holds the selected weapon is switched in. |
| **ATTACK** buttons | The computer's attack: LAB TGT, LAB IP, ROCKET, HI LOFT, STRAIGHT, GENERAL (16.1.4). A second press lets the button out. |
| **G** buttons (5 to 3) | The pull-up you plan for a high loft. |
| **FT OR SEC** counter, **INCR** / **DECR** | The spacing of a train of bombs in feet, in steps of 10. |
| **SALVO / TRN / STEP** | **STEP**: one bomb a release. **SALVO**: one from every station switched in, together. **TRN** (train): a stick of up to four, the counter's feet apart, laid across the target. |
| **MASTER ARM** | Off when you take the aircraft. Until it is on, and a station is switched in, the trigger does nothing. |

### 16.1.4 Attacking

Every attack starts the same way:

1. **Select the weapon** (Space). Its stations' switches go to BOMBS or ROCKETS.
2. Set the **release switch** (bombs) and the counter.
3. **MASTER ARM** on.
4. Get a **target** into the computer (16.1.5). Flying alone, the automatic B/N does it.

#### Bombs with the computer: GENERAL

For the free-fall and retarded bombs: Mk 82, Mk 83, Mk 84, Snakeye, Rockeye, the incendiaries
and mines.

1. Press **GENERAL**. ATTACK lights, the master mode goes to A-G.
2. With a target designated, the VDI's road points at it and its square shows on the ground;
   the sight's movable reticle lies on it; the horizontal display's cursors cross on it and
   TIME counts down to the release.
3. Steer the ball into the steering square and keep the road upright. Fly level or in a
   shallow dive, at any height that is safe for the bomb.
4. **Hold the trigger** (Return) once IN RANGE lights: holding it is your consent, not the
   release.
5. The release marker comes down to the ball, the in range arc closes, and the computer drops
   the bombs. Keep the trigger held and the wings level until they are gone.

In TRN the stick is laid so that its middle falls on the target. **STRAIGHT**, **LAB TGT** and
**LAB IP** release in the same way as GENERAL in the game.

#### High loft: HI LOFT

To throw bombs at a defended target without flying over it. Press **HI LOFT** and the **G**
button for the pull you intend, and run in low and fast, wings level, trigger held. When the
arrowhead blinks on the VDI and the breakaway bars on the sight, pull up at that g, straight
ahead. The computer lets the bombs go in the climb when they will reach; then roll away and get
back down.

#### Rockets: ROCKET

For the **Zuni** (four 127 mm rockets in a LAU-10 pod) and the Hydra 70 pods.

1. Select the pods; their stations go to ROCKETS. Press **ROCKET** and arm.
2. The movable reticle now shows where the rockets would land. In level flight it is at the
   bottom of its travel: dive at the target, 10 to 20 degrees, to bring it up.
3. Put the pipper on the target and press the trigger when **IN RANGE** is lit. Each press
   fires a pair, one from each side.
4. Pull out at once. The breakaway bars warn you when the ground is four seconds away.

#### Bombs by eye

With no attack button in, set the master mode to A-G (F2) and the movable reticle shows the
point where a bomb released now would land. Dive, put it on the target and press the trigger:
the bomb goes at once. It is the quick way for a target you come upon.

#### AGM-45 Shrike

The Shrike is the HARM's small forerunner: it homes on a radar that is transmitting, and on
nothing else. It reaches about 40 % as far as the HARM and its warhead is lighter, so it is fired
from inside the range of most of the sites it is meant for.

1. Select it; its stations go to ROCKETS. Arm.
2. In A-G its seeker takes the nearest transmitting radar ahead by itself. **B** steps to the next
   one farther out, **T** goes back to the nearest. The radar it has is boxed on the RWR, its
   square shows on the VDI, and TRACK lights on the B/N's indicator.
3. Fire when IN RANGE lights. A high, fast launch reaches farthest.

A radar that stops transmitting is lost to it. Fire it at a site that is looking at you. Fired
with no radar, it homes on one that comes on the air ahead of it (chapter 6.4, *Firing blind*).

The **HARM** chooses its radar the same way in the A-6C (B, T, the box on the RWR).

#### The other guided weapons

The HARM, Maverick, Harpoon and the laser-guided bombs are locked and fired as chapters 6.4 to
6.6 describe, with the keys or with the sensor turret from the right seat. The panel's part is
the same: stations in, master arm on. The Sidewinder is fired in A-A.

#### The bombs

| Bomb | Weight | Carried | |
|---|---|---|---|
| **Mk 82** | 500 lb | Three to a station | The general purpose bomb (6.7). |
| **Mk 83** | 1,000 lb | One to a station | A wider blast: a near miss still kills. |
| **Mk 84** | 2,000 lb | One to a station | The widest blast, for hardened and large targets. Stay well above it. |

### 16.1.5 The bombardier/navigator

![The B/N's cockpit](images/cockpit_a6_bn.png)

The right seat has no stick, no sight and no attitude display. Its work is the target.

![The direct view radar indicator with a ground lock, and the sensor scope](images/a6_bn_radar.png)

**The direct view radar indicator (DVRI)** is the big orange tube: the search radar's map, as on
the pilot's SRCH picture, with the cursors on the target. Under it:

| Control | Does |
|---|---|
| **ON / STBY / OFF** | The search radar. Transmitting, it is heard: enemy radars see you from farther (chapter 7.1). In STBY and OFF the map goes dark. |
| **RANGE** knob | 15, 30, 60 or 150 nautical miles across the picture. |
| **AMTI** | Dims the ground and leaves what moves bright: vehicles on the road. |
| **RANGE** window | Range to the target, tenths of a nautical mile. |

| Light | Lit when |
|---|---|
| **GROUND LOCK ON** | The computer has a designated point or object. |
| **DISCRETE LOCK ON** | The sensor turret is tracking a vehicle or gun. |
| **TRACK** | A lock is held. |
| **ATTACK**, **COMPUTER**, **RESELECT** | As on the pilot's side. |
| **ECM** | The jammer is transmitting. |

**The sensor scope** to its right shows the picture of the turret under the fuselage. It is
worked like the targeting pod of chapter 5.2: slew it with the keypad (the slew stick between
your knees), and lock what is under the reticle with keypad Enter. Its lower edge shows SLEW,
GROUND or TRACK and the range. The point it rests on **is** the computer's target: the pilot's
road, square and reticle go to it, and a computed release is aimed at it. The pilot has no
picture of his own from the turret.

**Designating without the turret:** T locks the nearest target ahead and B steps through them,
from either seat.

![The computer keyboard](images/a6_keyboard.png)

**The keyboard** on the pedestal is simplified. Press **TARGET** (it stays down) and then a
number: the route's point of that number becomes the point steered to. With TARGET down the
TEMPORARY STORAGE window shows the target's bearing from the nose (three digits) and its range in nautical
miles (three digits). The long **RELEASE** bar lets the address keys up again.

**Keying target coordinates:** the kneeboard's TARGET page gives each ground target's grid
coordinates under its photo, such as `N38969 E38780`: hundredths of a kilometre north and east
of the map's south-west corner (on a 1024 km theater the five digits step in fiftieths of a
kilometre, 20 m). Coordinates keyed within about 100 m of the mission's primary or secondary
target stand for the target itself. With **TARGET** down, press **N/+**, the five digits, **E**, the
five digits, and **POS**. The digits shift in from the right of the TEMPORARY STORAGE window as
you type, which shows the coordinate being keyed. The computer then steers to that point until
a lock or the pod's point takes over, and the automatic B/N looks for that target. If POS
refuses the coordinates (one of them missing, a south or west value, or a point off the map),
the window reads **ERROR** and the COMPUTER lights come on until you press a quantity key or
**CLEAR**. **CLEAR**
drops a coordinate being keyed; pressed again it drops the keyed target and the route's point is
steered to again (so does keying a route point's number). In a crew, the other seat gets the
keyed point to within some 130 m.

The **flight mode** buttons beside the armament panel belong to the B/N too:

![The flight and navigation mode panel](images/a6_mode_panel.png)

- **LAND** switches the landing system on and turns the VDI's road into the glide path (16.1.7).
- **FLIGHT** is the normal mode. **OFF** lights the COMPUTER lamp and **TEST** the advisory
  lamps; neither changes anything else.
- The other buttons and the navigation column latch but change nothing in the game.

**Bombing from the right seat.** Alone in the B/N's seat you can have the pilot bomb for you.
With bombs selected on the armament panel, MASTER ARM on and an **attack button in** (any but
ROCKET), designate something within some 6 km of the mission's primary or secondary target.
The pilot leaves the route and his terrain following, flies straight over the point (at least
4,000 ft above the ground) and releases as the release switch is set. While the designation
stays and bombs are left he comes round for another pass, which takes two to three minutes.
When the target is destroyed, or when you let the attack button out or drop the lock, he
flies on along the route.

### 16.1.6 The automatic B/N

With nobody in the right seat, an automatic B/N does the least a real one would. As soon as an
**attack button is in** he:

1. switches the search radar on (even if you had it in standby: you will be heard),
2. sets its range to hold the mission's target,
3. and, once the target is on the scope, puts the cursors on it and locks it.

He takes the nearest of the mission's primary and secondary targets and the route point you are
steering to that lies ahead. From then on the computer steers and releases as in 16.1.4. He does
not touch the armament panel: the weapon, the release switch and MASTER ARM are yours. He stops
the moment anyone sits in the right seat.

For a target that is not on the route, lock it yourself with T or B before or after pressing the
attack button; a lock of your own is never replaced.

### 16.1.7 Flying it home

Press **LAND**. On an approach to a runway, or within a few miles behind the carrier,
the VDI's road becomes the glide path: a strip running to the touchdown, whose square marks
the far end.

- Road **to one side**: you are off the centre line; fly towards it.
- Road **narrow and far below**: you are above the glide path. **Wide**, filling the lower
  picture: you are below it.
- The steering square sinks below the ball when you are high and rises above it when you are
  low: fly the ball into it.

Approach at about 115 kt with flaps and gear down. On the carrier the meatball and the LSO
(chapter 7.9) still have the last word.

### 16.1.8 What it does not have

- No gun, no HUD symbols, no MFD pages, no data entry display and no radar warning scope: threats
  show only as the lights of the countermeasures column between the seats.
- No camera: the Intruder cannot fly photo reconnaissance missions.
- The keyboard takes only target coordinates and route point numbers: no check points, aim
  points, wind or altitudes.

## 16.2 THE F-14B TOMCAT

The Grumman F-14 was the US Navy's fleet defence fighter: a big twin-engined jet with wings that
sweep back as it accelerates, built round the AWG-9 radar and the AIM-54 Phoenix missile so that
one aircraft could shoot at six bombers at once from beyond sixty miles. It takes two to work
it. The pilot flies and fights close in; the **radar intercept officer** (RIO) behind him runs
the radar, builds the picture and launches the long-range missiles. Late in its life it also
carried the LANTIRN targeting pod and dropped laser-guided bombs.

In the game the Tomcat is a carrier fighter with a HUD and a gun but no MFDs: the radar, the
missiles and the pod are worked from the panels described here. It reaches 660 kt at sea level
without afterburner and 817 kt with it (Mach 1.85 high up) and pulls 6.7 g. It carries Phoenixes
or Sparrows on the glove pylons and under the fuselage, Sidewinders on the shoulder rails, tanks
under the nacelles, bombs on the tunnel stations, and the LANTIRN pod under the right glove. A
mission against a target on the ground or at sea comes with laser-guided bombs in the tunnel for
the LANTIRN to guide, whatever weapon the briefing names; one against aircraft with Phoenixes
there.

**Cold start.** With *COLD START* (chapter 1.2) the Tomcat starts on the ground crew's carts and
the RIO aligns the INS: chapter 16.12.

### 16.2.1 The wings

The wings sweep by themselves: forward (20 degrees) below Mach 0.6, fully aft (68 degrees) by
Mach 0.95. The tape beside the ACM panel shows where they are.

- **Alt+G** sweeps them further aft by hand, a quarter of the travel a press, **Alt+F** forward
  again. By hand the wings only ever go further aft than the schedule, never further forward.
- **Alt+H**, or the sweep switch back to AUTO, hands them back to the schedule.

Swept wings turn worse and land faster: let them come forward for the approach.

### 16.2.2 The crew

The pilot sits in front, the RIO behind. As in the A-6 (16.1.1) you can fly it alone in front
with an **automatic RIO** (16.2.8), alone in the back seat with the autopilot flying the route
(**GUNNER'S SEAT** in the in-flight menu, `--seat gunner[@seconds]`), or with a friend who joins
from the campaign's FLIGHTS tab. There is **one panel for both of you**: a control either moves,
moves in the other's cockpit.

- The **pilot** keeps the gun, the Sidewinders and the trigger.
- The **RIO** sets the radar, hooks tracks and presses **LAUNCH** for the Phoenix or Sparrow the
  pilot has selected. He also lays the LANTIRN pod.
- If the pilot leaves the aircraft in the air, it flies on with the RIO.

The pilot's DISPLAYS panel uses the A-6's square pushbuttons that turn 45 degrees when in. The
RIO's lit pushbuttons sink and light their legend. Switches and knobs go to their next position
at a click.

### 16.2.3 The radar

The **WCS MODE** buttons on the RIO's radar panel set the AWG-9:

| Button | Mode | What it does |
|---|---|---|
| PULSE SRCH | Pulse search | Ranges at every aspect, shorter reach, blind looking down into the ground's clutter |
| PD SRCH | Pulse Doppler search | The longest reach; shows closing speed, not range. Aircraft flying across your nose below you drop out |
| RWS | Range while search | Pulse Doppler with ranges |
| TWS AUTO | Track while scan | Keeps a numbered track on up to 24 aircraft and ranks the six most urgent for the Phoenixes |
| TWS MAN | Track while scan | The same; the track you hook is shot first |
| PD STT / P STT | Single target track | Locks one aircraft: the Sparrow needs this all the way |

Aircraft seen further away than a mode's reach, behind a hill or outside the scan are not
tracked. A track not seen for a few sweeps is carried on by its last course, then dropped.

**Antenna elevation:** the EL UP / EL DN keys beside the elevation scale (or the antenna keys)
tilt the scan. **Range:** the buttons over the DDD.

**ACM.** The pilot raises the **ACM cover** on his panel: the radar scans wide ahead and locks
the first aircraft inside 5 nmi by itself. The antenna keys then step the mode down to the
vertical scan low, or up to the boresight (lock what the nose points at) and the vertical scan
high (for a target above you in a turn). Closing the cover gives the radar back to the RIO.

### 16.2.4 The RIO's displays

**The DDD** (detail data display, above) is the radar's raw picture on a lit tube: azimuth
across, range up (in PD SRCH closing speed up), a dark bar for each return, the scan's limits
dashed, the antenna's azimuth a white line up the scope and its elevation a caret on the left
edge. In a single target track it shows the gates on the target, and its range, closing speed
and speed along the top. The radar cannot tell friend from foe: a push of the **IFF** button (beside the WCS mode
buttons; it springs back) interrogates every aircraft the radar holds at that moment. From then
on a friendly return wears a grey bar over and under it and a hostile stays a plain bar, until
the radar loses the aircraft. One the radar finds later is unknown until the next push.

The six buttons either side of the DDD pick its picture:

| Button | The DDD shows |
|---|---|
| **PULSE VIDEO** | The raw returns by range: the nearer the stronger, and the ground's clutter speckles the scope while the antenna looks down. PD SRCH has no ranges, so it shows none (NO RANGE). |
| **PD** | The processed returns as described above. It is in when you start. |
| **ANT TRK** | Where the antenna looks: azimuth across, elevation up (60 degrees either way), the scan's bars as dashed lines, a ring where the beam is now and each return at its elevation. Use it to put the scan on a target's altitude. |
| **RDROT** | Closing speed up the scope in every mode, from -200 knots at the foot to 1,200 at the top (2,400 with the **Vc** switch at 2X): what comes at you fastest stands highest. |
| **JAT** | The jammers' strobes only, with their number: the bearings of the aircraft jamming you. |
| **IROT** | The infrared sensor's picture: a diamond for every hot aircraft ahead, by azimuth and elevation, without range. It needs no radar return, so it finds what jams or hides in the notch: a fighter from some 20 miles head on, 40 from behind. |

The hand controller's cursor and HOOK work on whatever the picture shows: on a strobe in JAT, on
a diamond in IROT.

**The TID** (tactical information display, the big round tube) is the picture the computer
builds: your aircraft, the tracks, the scan's limits and the route. Hostile
tracks wear a peaked hat, friendly ones a round one, unknown ones a square one: every track is
unknown until the IFF has interrogated it, and what it found shows in both cockpits (the pilot's
HSD in TID mode too). TWS AUTO ranks unknown tracks for the Phoenixes like hostile ones, so
interrogate before you shoot; the automatic RIO does it for every new aircraft. The **TID MODE**
knob turns the picture: north up, nose up, nose up with you at the foot (ATTK), or the pod's
video (TV). **TID RANGE** sets how far it reaches. **VEL VECTOR** adds a line from each track's
centre dot: its direction is the track's heading and its length its speed (the longest stands
for 1,800 knots). **ALT NUM** writes the track's altitude to the nearest ten thousand feet left
of it (4: between 35,000 and 45,000 feet). The number right of a track is its place in the
Phoenixes' **firing order** (1 is shot next).

The other buttons round the TID (all in at the start but CLSN):

- **CLSN** draws the collision course to the hooked track (or the single target track): a
  dashed line from your aircraft to the cross where you would meet it at your speed, with the
  course to fly and the time until then along the top. **NO CLSN**: it is faster than you and
  going away.
- **NON ATTK** shows the aircraft you may not shoot at, the friends. Out, only hostile and
  unknown ones are drawn.
- **JAM STROBE** draws a dashed line along the bearing of every jammer the radar hears.
- **DATA LINK** adds the aircraft the other friendly radars report and yours does not track:
  the lower half of the symbol (a bowl for a friend, a V for a hostile one). You cannot shoot
  at them until your own radar tracks them.
- **SYM ELEM** shows what stands round the symbols: the lines, the altitudes, the firing order
  and the times. Out, only the bare symbols are left.

**Launch zone vectors** replace the velocity lines of hostile tracks from a minute before they
come into the Phoenix's range. The line's length is the time until you are at the shortest
range (the longest line: three minutes or more); as it runs out the line draws back into the
track. The bright bar on it is the best launch range and the dot beyond it the longest: when
the line's end has come back to the dot you are in range, when it reaches the bar the shot is
at its best.

**The hand controller and HOOK.** The stick on the pedestal between your knees moves a cursor
(the slew keys do the same):

- In the **search modes** (PULSE SRCH, PD SRCH, RWS) it moves the two bars of the acquisition
  cursor on the **DDD**: left and right in azimuth, up and down the scope.
- In **track while scan** and in a single target track it moves the open cross on the **TID**.
- With the TID in **TV** it slews the pod instead.

**HOOK**, or the **lock** control you use for the targeting pod and the radar (Numpad Enter, your
HOTAS button, the VR controller's stick click), takes the return or the track under the cursor: it is boxed on both displays, and a
track's bearing and range, altitude, course and speed are written along the TID's foot. With
nothing under the cursor HOOK steps to the next track. What you hook is what **PD STT** or
**P STT** then locks, what the TCS looks at, and in TWS MAN what the next Phoenix goes for. The
pilot's displays and radar follow the same hooked aircraft. Once a Phoenix flies
at a track, its **time to impact** in seconds takes the firing order number's place; it flashes
three times a second when the missile's own seeker has come on.

**The ECMD** (the small round tube) shows the radars painting you round your aircraft, the most
dangerous in a diamond near the middle, those tracking you inside the others; a launch flashes.

### 16.2.5 The pilot's displays

**The VDI** repeats the HUD's symbols on its tube (a wider view of them), or with its switch at
**TV** shows the pod's video.
**The HSD** below it shows the compass rose with the course to the steering point, its range top
left and the destination's bearing, range and your speeds in the middle. Its mode switch puts
the TID's picture or the threats on it instead; **ECM ORIDE** brings the threats up by
themselves when a radar paints you. The station lights under the ACM panel show which stations
hold the selected weapon once MASTER ARM is on.

**The HUD** is the Tomcat's own, not the one of chapter 4:

- **Heading scale** along the top: a tick every 5 degrees with the tens under every other one
  (34 is 340 degrees), your heading under the caret; the open triangle under the scale is the
  bearing to the steering point.
- **Horizon and pitch ladder:** a bar every 5 degrees, solid above the horizon and dashed below
  it, each bar's inner end turned towards the horizon. The **flight path marker** is the arc
  on its wings with a caret beside it; the cross is the nose.
- **Airspeed** in the ring of dots on the left (the needle goes round once every 100 knots),
  the ground speed over it (G). **Altitude** in the ring on the right (once round every 1,000
  feet), the radar altitude over it (R) below 5,000 feet. Decluttered, both are boxed numbers.
- The HUD **DCLTR** switch on the DISPLAYS panel strips the glass to the heading scale, the
  speed and altitude as boxed numbers, the horizon with the flight path marker and the weapons'
  symbols (the steering circle, the target's box and data, the missiles' times, the bombing,
  gun and rocket cues).
- **Lower left:** angle of attack, Mach number and g; the radar's mode (TWSA, PDSTT ...); **BA**,
  the bearing and range in nautical miles to the steering point; in air-to-ground **CP** and
  the weapon.
- **Lower right:** the target's bearing (BRG), range in nautical miles (RNG), altitude in
  thousands of feet (ALT) and closing speed (VC); the steering point (WP) with its range, the
  time (Z), the time to go (TTG) and the time you get there (ETA). With radar missiles in
  flight the last row shows how many, and the soonest one's time: **ACT** until its seeker
  comes on, then **TTI** until impact.
- **Air-to-air:** the dashed **steering circle** under the nose. Its solid arc, from the top
  clockwise, is the target's range; the two triangles on it are the missile's longest and
  shortest launch ranges, so shoot when the arc ends between them. The small winged circle
  inside is the steering symbol: fly it to the middle. The locked target wears a **box with
  corner dots**, with **SHOOT** over it in range; in track while scan with nothing locked the
  next Phoenix's target wears a dotted box with its track number. The weapon and its rounds are
  under the circle (**SW** Sidewinder, **SP** Sparrow, **PH** Phoenix, **G** gun).
- In the ACM modes the boresight beam is a small circle on the nose and a vertical scan a narrow
  strip up the glass: put the target inside it.
- Bombing, gun and rocket cues are those of chapter 4.

**HUD modes.** The steering **MODE** buttons on the DISPLAYS panel pick the HUD's picture, its
name written over the lower left readouts:

| Mode | The HUD |
|---|---|
| **T.O.** | Take-off: the **waterline** (a W, the nose) replaces the cross, only the horizon is drawn, and the **rotation brackets** stand 10 degrees up: they wait dashed at the top of the glass and come down as you rotate; climb out with the W in them. Radar readouts are hidden. |
| **CRUISE** | Navigation: the ladder and the steering to the steering point. |
| **A/A** | Air-to-air: CRUISE with the radar's and the missiles' cues (the HUD's A-A mode). |
| **A/G** | Air-to-ground: CRUISE with the bombing cues (the HUD's A-G mode). |
| **LDG** | Landing: the waterline, the **AOA bracket** left of the flight path marker (the marker centred in it is on speed, high in it fast), a dashed **glide slope line** under the horizon (fly the marker on it: 3 degrees, 3.5 with the HUD's AWL knob at ACL), the ILS steering bars approaching a runway (*AWL*), and **GEAR** flashing with the gear up. Selecting LDG switches the ILS on, leaving it switches it off. |

The HUD's mode keys and the buttons follow each other: A-A and A-G press A/A and A/G, NAV goes
back to CRUISE (or stays in T.O. or LDG). You start in T.O. on the ground; raising the gear in
the air moves on to CRUISE, and lowering it in flight in CRUISE goes to LDG.

### 16.2.6 Phoenix and Sparrow

**AIM-54 Phoenix.** In track while scan, select the Phoenix and fire (or the RIO presses LAUNCH).
Each press sends one missile at the next ranked track that has none flying at it, so six presses
engage six aircraft. The radar guides each to its own track; ten miles from the target the
missile's own seeker comes on and it no longer needs you. Until then **keep the tracks in the
scan**: a missile whose track is dropped flies to where the target was last and looks there.

- Inside ten miles, or with **PH ACT** on, the Phoenix is active off the rail.
- **MSL OPTIONS** (the knob on the RIO's armament panel) sets what the radar does as a Phoenix
  or a Sparrow leaves the rail. **NORM**: it stays in its mode. **PD STT** and **PULSE STT**: it
  hooks the missile's target and goes into that single target track on it, the surest guidance
  for one missile, at the price of the other tracks. The third position fires the Phoenix
  active off the rail like PH ACT.
- It climbs high and comes down on its target: give it range to do so. Fired from far out it
  takes a minute or two.
- Flying through a Phoenix's smoke shakes the aircraft.

**AIM-7 Sparrow.** It homes on your radar's reflection from one target, all the way. Lock the
target (single target track), fire, and hold the lock until it hits. Break the lock and the
missile is lost.

### 16.2.7 The LANTIRN pod

On the RIO's LANTIRN panel set **POWER** to ON and **VIDEO** to the pod, then turn the TID to
TV (the pilot: the VDI to TV). The picture is always black and white; the FLIR key switches
between the television and the infrared picture, and **POLARITY** shows the infrared one white
hot or black hot (moving it brings the infrared picture up if the television one was). The pod is slewed and locked like any
targeting pod (5.2), and guides laser-guided bombs to the point it holds.

Over the picture: the pod's point in latitude and longitude, your altitude, ground speed and
dive angle top left, the heading top middle, the sensor and the field of view at the left, the
slant range, the pod's azimuth and elevation and the clock along the foot.

The fine line drawn across the picture is the pod's **field of regard**, a fixed map with
straight down in the middle and the nose up. The **dot** is where the pod looks now. The pod
hangs under the right wing glove, so the fuselage hides the ground to the left: when the dot
crosses the line, MASK flashes and the picture is of your own aircraft's belly. Turn towards the
target to keep it on the pod's side.

**The TCS.** With VIDEO at TCS the TV modes show the television camera under the nose instead.
It needs no pod and no power switch. It looks at the radar's single target track, else at the
hooked track, else at the track the next Phoenix would go for; with nothing tracked it looks
along the nose (BRST). **FOV** switches its wide and narrow fields of view; the track's range is
written at the lower right. Use it to see what a contact is before you shoot at it.

**Bombing from the back seat.** Alone in the RIO's seat you can have the pilot bomb for you.
With bombs aboard and the LANTIRN's picture on the TID, lock the pod onto something within
some 6 km of the mission's primary or secondary target. The pilot leaves the route, flies
straight over the point (at least 4,000 ft above the ground) and releases one bomb, or the
ripple set, so that it falls onto it; a laser-guided bomb steers to the point the pod holds, so
keep it there until the bomb lands. While the designation stays and bombs are left he comes
round for another pass, which takes two to three minutes. When the target is destroyed, or
when you turn the TID away from TV, switch VIDEO to TCS or drop the lock, he flies on along
the route.

### 16.2.8 The automatic RIO

With nobody in the back seat an automatic RIO does the routine work:

- He keeps the radar in **TWS AUTO**, with the DDD's and the TID's ranges and the antenna on the
  nearest hostile aircraft.
- With a **Sparrow or a Sidewinder selected and a lock**, he takes a single target track on it,
  and goes back to track while scan when the lock is gone. A selected Sidewinder's seeker takes
  the hostile aircraft the radar has nearest your nose by itself (within some 10 nmi and 15
  degrees); the **lock** control locks the hooked track, or the one the next shot is for.
- With **laser-guided bombs aboard** (whatever is selected, unless you have an aircraft locked)
  or any bomb selected he switches the LANTIRN on and, once it lies within 20 nmi ahead,
  designates and **lases the mission's primary target** (LASER at ARM, LASE lit, the pod's
  page shows L with the code); when the primary is destroyed he goes on to the **secondary**.
  With a bomb selected and neither left he designates the route point you steer to. A point
  you designate yourself stays until his target changes.

He never touches the radar while your ACM cover is up, never fires, and stops the moment anyone
sits in the back seat.

### 16.2.9 What it does not have

- No MFD pages: the radar, the stores and the pod are worked from the panels only.

## 16.3 THE F-35C LIGHTNING II

The F-35C has no HUD and no MFDs with buttons round their edges. One touchscreen fills the
panel: the **panoramic cockpit display** (PCD). You divide it into windows called **portals**, and
each portal shows one **format**: the tactical situation, the radar, the targeting pod, the stores,
the engine and so on. You work it by touch: click it with the mouse, touch it on a touchscreen, or
tap it with a fingertip in VR. The flight symbols are on your helmet (chapter 3.19).

![The F-35C's cockpit: the panoramic display across the panel, the standby flight display and the keypad under it](images/cockpit_f35c.png)

### 16.3.1 The panoramic display

![The panoramic display at the start: the top bar over four medium portals, TSD (with its two windows), SMS, ENG and FUEL](images/f35_pcd.png)

The **top bar** runs across the top. Under it the display has two **halves**. Each half is either
one **large portal** or two **medium portals**, so you can have two, three or four portals at a
time. The four medium portals work like four MFDs: each one shows one format, keeps its own
settings, and can be the **sensor of interest** (SOI), as on the F-16C's MFDs (chapter 4.10).

At the start all four portals are medium. From left to right they show the **TSD**, the
**SMS**, **ENG** and **FUEL**, and the TSD portal has two small windows under its page.

**A portal's labels are its buttons.** Each portal has its own row of five format tabs along
the bottom, and the format's own controls round its top and sides. These are the same labels the
other jets' MFD pages put beside their bezel buttons (chapter 4.10): RNG- and RNG+ on the TSD,
WPN, ORD, SEL and CCIP on the SMS. Touch a tab to bring its format up. Touch **SOI** (top right on
the pages that can have it) to make that portal the sensor of interest. The SOI then has its SOI
label lit, and the slew controls move its cursor.

| Portal (at the start) | Format tabs along its bottom |
|---|---|
| Far left (TSD) | TSD, FCR, SAR, TWD, RCS |
| Left middle (SMS) | SMS, TFLIR, SAR, FCR, TSD |
| Right middle (ENG) | ENG, FCS, ICAWS, CNI, TFLIR |
| Far right (FUEL) | FUEL, EFI, ICAWS, ENG, SMS |

If you choose a format that another portal already shows, the two portals swap formats, as the
MFDs do.

### 16.3.2 The formats

| Format | What it shows |
|---|---|
| **TSD** | The tactical situation display: the F-35's own TSD, with range rings round your aircraft, the route, the air tracks, threat triangles and the radar's coverage (the HSD of chapter 4.10). |
| **FCR** | The air-to-air radar (chapter 5.5). |
| **SAR** | The ground map radar (chapter 5.5). The F-35's scans twice as fast as the other jets' radars. It shows the picture one whole pass at a time, and stays dark until the first pass is done. |
| **TFLIR** | The targeting system's picture (chapter 5.2), filling the portal under its symbols. |
| **SMS** | The stores. **WPN** shows the jet from above with its bays and pylons. Touch a store to select it: the HUD goes to that weapon's mode (A-A for missiles, A-G for bombs). **ORD** shows the mission orders, **JETT** the selective jettison (then touch the station to jettison). |
| **ENG** | The engine: thrust, EGT, nozzle, N2, oil, fuel flow and the hydraulics. |
| **FUEL** | The tanks, the gross weight, the total, internal and external fuel, JOKER and BINGO. |
| **EFI** | The electronic flight instruments: the attitude, the speed and the altitude. |
| **TWD** | The threat warning display: the radars painting you, round your aircraft. |
| **ICAWS** | The list of cautions, advisories and warnings. |
| **FCS** | The flight controls: the control surfaces, AoA, g, the flaps and the gear. |
| **CNI** | The radios and the navigation aids. |
| **RCS** | Your radar return round the aircraft as a globe. The aspects where an enemy radar can see you are hatched red in a yellow outline, and so are the emitters that can see you now. Your RCS, the strongest signal and the margin are shown with a strip chart under them; **DETECTED** lights top right. Open the bays or hang stores on the pylons and you will see the globe grow. |

### 16.3.3 Joining and splitting portals

![The left half joined into one large TSD portal](images/f35_pcd_large.png)

Each medium portal has a small **triangle** in the bottom corner next to the other portal of
its half. Touch it to **join** the two into one large portal. The large portal shows the format
of the half's left portal at twice the size. Its labels stay the same size, so it has room for
more picture. Formats such as ENG, FUEL and the stores' page use the large portal's whole width.

A large portal has a triangle in **both** bottom corners: touch either one to **split** it into
two medium portals again.

### 16.3.4 The small windows

The little **window icon** in a medium portal's top left corner opens two small windows under its
page, or closes them. The windows show the formats that fit in a small space: **EFI**, **ENG**,
**FUEL**, **ICAWS**, **FCS**, **CNI** and **TWD**. Touch a window to put its format up in the
portal. If the portal's own format is one that fits in a window, it goes into that window: the
two change places.

### 16.3.5 MENU, SWAP and the top bar

![MENU (top) lists every format; after you pick one, each portal says where it will go (bottom)](images/f35_pcd_menu.png)

**MENU** on the top bar opens a list of every format over the portals. Touch a format, and each
portal says **TFLIR HERE** (or the name of the format you picked): touch the portal you want it
in. **CANCEL**, or MENU again, closes the list without changing anything.

**SWAP** swaps the two halves: their formats, how they are split and their windows.

The top bar, from left to right:

| Item | What it shows, and what a touch does |
|---|---|
| **TOT / INT / EXT** | The fuel: total, internal and external (thousands of lb). |
| **MRM / SRM / A-G**, **GUN** | The weapons left: AMRAAMs, Sidewinders, air-to-ground weapons, and the gun's rounds. |
| The aircraft symbol | **GEAR** while the gear is down, **DOORS** (amber) while the bays are open. |
| **ICAWS** | The number of cautions: green, amber with cautions, red with a warning. Touch it to put the ICAWS list up in the right-hand portal. |
| **AP** | The autopilot: touch to engage it or leave it (lit while it flies). |
| **SWAP** | Swaps the two halves. |
| **1**, **2** | The two radios' frequencies. |
| **NAV / TCN** | The navigation source. |
| **RECORD** | The recorder's clock: the time since the mission started. |
| **MENU** | The list of formats. |
| **HDG / SPD** | Your heading and speed. |
| **MAN** / **ALT HOLD**, **GCAS AUTO** | Hand flying or the autopilot's altitude hold, and the ground collision avoidance system. |
| **NAV** / **A/A** / **A/S** | The master mode: each touch steps to the next one (as the HUD mode keys do). |
| Time, **W** | The clock, and the wind (kt). |

### 16.3.6 A strike, step by step

![Ready to strike: SAR with the target triangle on the left, SMS, TFLIR in a medium portal, FUEL with its windows](images/f35_pcd_tflir.png)

1. Leave the TSD up on the left, and put **TFLIR** into one of the middle portals: either with its
   tab, or with MENU, TFLIR and a touch on the portal.
2. Touch **A/S** (the master mode button on the top bar, or the HUD mode key). The first time,
   the left portal shows **SAR**. Each master mode remembers how you set up the portals after that.
3. Lock the target (**T**, or slew and lock on the SAR or TFLIR, whichever is the SOI). The red
   triangle marks it on the TSD, the SAR and the TFLIR.
4. On the **SMS** portal touch the store you want, open the bays, and release as with any
   guided weapon (chapter 6).
5. For the fuel and the engine at a glance, open the right portal's windows, or join the right
   half and put the fuel up large.

**MFD5 and the MFD panels.** Give a monitor to **MFD5** (OPTIONS > CONTROLS > MFD PANELS) and it
shows the whole panoramic display: the mouse, or a touchscreen, works its portals there as in the
cockpit.

## 16.4 THE RAFALE

The Rafale's cockpit has three main displays and four small ones. Of the main displays, two are
touchscreens, and the third is a collimated screen:

- The **lateral displays** left and right are touchscreens. Each shows one **page** with its
  tabs in bands above and below it.
- The **head-level display** (HLD) in the middle, under the HUD, sits in its own hood. It is
  collimated like a HUD: its picture lies at infinity, so you can read it without refocusing from
  the world outside. It shows the tactical situation, or any lateral display's page that you send
  to it. It is not a touchscreen.
- The **small screens**: the **touch menu** left of the left display with the **autopilot**
  display under it; the **standby** attitude display right of the right display with the
  **fuel** display under it.

You work the touchscreens by clicking them with the mouse, touching them on a touchscreen, or
tapping them with a fingertip in VR.

![The Rafale's cockpit: the head-level display with the tactical situation in the middle, the lateral displays either side, the touch menu and the autopilot display on the left, the standby and fuel displays on the right](images/cockpit_rafale.png)

### 16.4.1 The lateral displays

![At the start: terrain following on the left display, the tactical situation on the head-level display, the engines on the right display](images/rafale_displays.png)

Each lateral display has **five tabs along the bottom** and **five along the top**. Touch one to
bring its page up. The lit tab (green on grey) is the page shown.

| Tab | Page |
|---|---|
| **NAV** | The navigation page: the HSI with the steerpoint, its distance, ETA, course, ground speed and the wind. |
| **TF** | Terrain following: the terrain profile ahead, and the route's height profile under it. |
| **ENG** | The engines: N1, T4, N2 and A8 for each engine, the fuel flow, the oil and the fuel. |
| **FUEL** | The tanks, the gross weight and the total, internal and external fuel. |
| **WPNS** | The weapons (see below). |
| **TGP** | The targeting pod's picture (chapter 5.2). |
| **GM** | The ground map radar (chapter 5.5). |
| **FCR** | The air-to-air radar (chapter 5.5). |
| **EW** | SPECTRA, the self-protection suite: its modes, the radars heard round the aircraft, and the chaff, decoys and flares left. |
| **HLD** | Not a page: it sends this display's page to the head-level display (16.4.3). |

![The lateral display's pages. Top: NAV, TF, ENG. Middle: FUEL, WPNS, TGP. Bottom: GM, FCR, EW](images/rafale_pages.png)

If you choose a page that the other display (or the HLD) already shows, the two displays swap
pages.

**The sensor of interest.** Touch a lateral display anywhere on its page (not on a tab) to make
that page the **sensor of interest** (SOI) if it can be one: the TGP, GM and FCR pages and the
situation display. A green frame round the page marks the SOI, on the lateral displays and on the
HLD. The slew controls move the SOI's cursor and the lock key locks what is under it, as on the
F-16C's MFDs (chapter 4.10). **SOI** on the touch menu's third page moves the SOI to the next
display that can have it.

**The weapons page.** WPNS shows the Rafale from above, each station's store where it hangs: the
selected weapon green, the other weapons cyan, the tanks white, an empty station a small grey
ring. A number under a store is how many it carries, as on a triple Hammer rack. The gun's box,
right of the nose, shows its rounds. On the left the page shows **REAL** (**JETT** while you
choose stores to jettison) and whether the selected weapon is **A/A** or **A/G**; on the right
**SEL** and the selected weapon. **Touch a store** to select its station's weapon, or the gun's
box for the cannon. The HUD goes to that weapon's mode: A-A for a missile, A-G for a bomb or a
Hammer.

### 16.4.2 The master modes

The touch menu's **A/A** and **A/S** keys (or the HUD mode keys) set the master mode. The first
time you select **A/A**, the left display shows the **FCR** as the SOI; the first time you select
**A/S**, it shows the **GM**. **NAV** leaves the displays as they are, because the situation is
already on the HLD. After that, each master mode remembers how you set up the three displays, and
brings that setup back when you return to it.

### 16.4.3 Changing the centre display

The head-level display starts with the **tactical situation** (TAC):

- a compass rose round your aircraft, heading up, over the dark moving map; your heading is boxed
  at the top;
- the route and its waypoint, the air tracks and the threats' rings; the rose's edge is 40 km
  out;
- top left, the steering to the waypoint (bearing / nautical miles) and the waypoint's number,
  bearing and range;
- top right, the safety height (**SFTY**, 1,000 ft over the ground under you), the map's scale
  and your speed;
- along the bottom, the display's mode legends **BTM**, **MOV** and **T**. They are only
  legends: the HLD is not a touchscreen.

**To put a page on the HLD,** bring it up on either lateral display and touch that display's
**HLD** tab (the last one along the top). The page moves to the HLD and the HLD's page moves to
that lateral display: the two swap. Touch **HLD** on the same display again to swap them back.

![The targeting pod sent to the head-level display: its picture, collimated, in the middle; the situation now on the right display; the GM on the left display as the SOI](images/rafale_hld_pod.png)

For example, to watch the targeting pod at head level:

1. Touch **TGP** on the right display: the pod's page comes up there.
2. Touch **HLD** on the right display: the pod's picture goes to the HLD, and the situation comes
   down to the right display (as a plain situation page, heading up).
3. Fly the attack with the pod at head level. You look from the HUD to the picture under it
   without refocusing.
4. Touch **HLD** on the right display again: the situation goes back to the HLD and the pod comes
   back down.

The HLD shows any page, the pod's picture included. The tactical situation with its compass rose
is drawn only there. In VR the HLD's picture keeps its size as you move your head: lean back and
the hood cuts off more of its edges, lean in and you see all of it.

### 16.4.4 The touch menu

![The touch menu's three pages, the autopilot display (top right) and the fuel display (bottom right)](images/rafale_small.png)

The touch menu, left of the left display, has nine keys and the mission's clock under them. The
last key turns to the next page (**>2**, **>3**, **>1**). A key lights yellow while its mode is on.

| Page | Key | What it does |
|---|---|---|
| 1 | **UPD** | Next steerpoint. |
| | **COM** | Radio menu (chapter 4.7a). |
| | **IFF** | IFF interrogate target |
| | **A/A**, **A/S** | HUD air-to-air and air-to-ground modes (16.4.2). |
| | **EMC** | Emission control: Toggle radar standby |
| | **APP** | Toggle ILS |
| | **FPL** | Flight plan: NAV page on the left display. |
| 2 | **NAV** | HUD navigation mode. |
| | **A/P** | Autopilot on and off. |
| | **NVG** | Night vision goggles. |
| | **JAM** | Jammer on / off. |
| | **DCY** | Release a decoy. |
| | **MAP** | Step the left display's page, as F3 does. |
| | **CAUT** | Silence master caution |
| | **TGT** | Lock nearest target ahead. |
| 3 | **SOI** | Move the sensor of interest to the next display that can have it. |
| | **FLIR** | Pod infrared mode picture on / off. |
| | **NEAR** | Lock nearest target ahead. |
| | **NEXT** | Next target. |
| | **NONE** | Drop target. |
| | **WPN** | Next weapon. |
| | **DTL** | Graphics detail level (Alt D). |

### 16.4.5 The autopilot, standby and fuel displays

**The autopilot display**, under the touch menu, has three hexagonal keys: **A/P**, **ALT SEL**
(**TF** while the autopilot follows the terrain) and **NAV**. Each one engages the autopilot, or
leaves it. Under them it shows the height the autopilot holds (**ALT**), your speed (**KT**), the
waypoint's bearing (**HDG**) and its number (**WP**).

**The standby display**, right of the right display, is the standby attitude indicator: the
horizon with the speed and altitude tapes, the heading under them, Mach and g.

**The fuel display** under it shows the two feeder tanks as bars with their contents (kg), the
**TOTAL** fuel (kg), the **FUEL FLOW** (tonnes an hour) and each engine's **N2**.

**MFD panels.** If you give a lateral display to an MFD panel's monitor (OPTIONS > CONTROLS > MFD
PANELS), it is a touchscreen there too: the mouse, or a touch, works its tabs, its stores and the
SOI as in the cockpit.

## 16.5 THE EUROFIGHTER TYPHOON

The Typhoon's cockpit has three square **multifunction head-down displays** (MHDDs), left,
centre and right, and almost every button in it is a **key with a dot-matrix display**: two
lines of up to eight characters, with a row of dots above the first line, between the lines and
under the second for its **bars**. A key's bars light when what it works is selected or on. The
lit dots glow green; the others are barely visible on the key's black face.

### 16.5.1 The MHDDs and their keys

Each MHDD has **seventeen keys**: six down each side and five along the bottom. The MHDDs show
their pages like the other aircraft's MFDs (chapter 4.10), but the button legends are not drawn on
the screen: each key shows its own legend. The pages fill the square screens; only the targeting
pod's picture keeps its own shape in the middle.

- The **bottom five keys** are the formats' row: press one to bring its format up, or press the
  key of the format already shown to open the format menu (chapter 4.10).
- The **side keys** carry the page's own buttons, in their order down the screen's edge: the
  left column has the top row's first three and the left edge's, the right column the top
  row's last two and the right edge's. A readout, like the radar's range between RNG+ and RNG-,
  is the second line of the key above it.
- On the stores page's **selective jettison** (S-J), the stations fill both side columns; WPN,
  JETT and any stations past twelve move to the bottom keys until you leave S-J with WPN.

At the start the left MHDD shows the air-to-air radar, the centre one the tactical situation and
the right one the stores. A hardware MFD panel (OPTIONS > CONTROLS > MFD PANELS) presses the
bezel buttons by their numbers as on every aircraft, and an MFD panel's monitor shows the
legends on the page (the cockpit's MHDD still leaves them to its keys).

### 16.5.2 The panel's keys

| Where | Keys | What they do |
|---|---|---|
| Glare shield, on the slant | **AP/AT**, HDG, TRK, ALT, DTR | AP/AT and ALT engage the autopilot (altitude hold); lit while it flies |
| Glare shield, top row | CLM, ATK, **APP**, **NVG** | APP: the approach (ILS); NVG: the night vision goggles (lit while on) |
| Glare shield | **NAV**, AIDS, MIDS, **NIS**, INT, XPDR | NAV: the navigation master mode; NIS: interrogate (IFF) |
| Glare shield, bottom row | A/S, **XMIT**, **RAD1**, **RAD2**, **DAS**, **MISC** | XMIT, RAD1, RAD2: the radio menu; DAS: the jammer; MISC: the flight menu |
| Glare shield, grid | **RWR PRI**, RWR MAN … RWR ALT, **CM CHFF**, **CM FLRE**, CM PROG, CM MODE | Threat priority; chaff; flares |
| Under the HUD | LOCK/VV, GS/M, **DCLT**, BARO/RAD, **FLIR** | DCLT: the HUD's declutter; FLIR: the pod's infrared picture |
| Right of the standby attitude display | **A/A**, **A/G**, **HMD**, **FLAP** | The air-to-air and air-to-ground master modes (lit while selected); the helmet display's mode (lit while on); the flaps (lit while down) |
| Up-front display | TWS/VS, MKR/LOC, AGE/AUTO, **DCLT/NOR+**, SCAN/AUTO, PPI/B-SP | DCLT: the HUD's declutter |
| Keypad (left) | A–D, 0–9, the arrows, CLR, ENT | — |

The keys in bold do something. The others show their legends but are not modelled. Scripts press
a key with `press=Typhoon(ApAt)`, or an MHDD's with `press=Typhoon(Mhdd(Left:13))` (the left
MHDD's second bottom key).

### 16.5.3 The small displays

- The **up-front display** under the HUD shows the steerpoint, the time, the target, the bearing
  and distance to the steerpoint with its ETA, the fuel and the radios.
- The **engine and fuel panel** under it shows each engine's NL on its dial, the forward, rear
  and total fuel in kilograms (amber under bingo) and the two radios' channels and frequencies.
- The **standby attitude display** right of the up-front display shows the horizon, the speed,
  the altitude and the heading.
- Over the keypad, the **radios' display** shows the UHF and VHF channels; beside it the
  **altimeter setting** and the **countermeasures' counts** (C: chaff, F: flares).
- Right of the right MHDD, the **TACAN and identification panel** shows the TACAN channel, the
  data link's nets (MIDS NET) and, under the printed NIS, IFF and XPDR, three tall windows
  of the identification systems' codes with each system's state at their feet.
- On the right console, the **dedicated warning panel** (DWP) lights its captions in orange for
  the warnings the game models: ENG, FIRE, FUEL, FUEL LOW, AVS (avionics), WPN SYS (fire
  control), DASS (jammer), A BRAKE (air brake out) and LOW SPD (stall). Its other captions
  stay dark.

### 16.5.4 Weapons

The Typhoon carries the **Meteor** (a ramjet air-to-air missile: fire and forget like the
AMRAAM, its motor burning for most of its flight, so it reaches twice as far) on its four
fuselage stations and the **ASRAAM** (an infrared missile like the Sidewinder, with a bigger
motor) on its outer wing pylons. Before 2016 the fuselage stations carry AMRAAMs; before 1998
the outer pylons Sidewinders.

## 16.6 THE F-16C: STARTING UP

With **COLD START** you get the F-16C as its ground crew leaves it: on the apron with the parking
brake set, the engine stopped and every switch off. This section takes you from there to ready to
taxi: the engine, the avionics' power, the inertial navigation system (INS), the HUD and the helmet
(HMCS). For the aircraft itself see chapter 3.2.

You find COLD START on the single mission screen, with the F-16C chosen at an airfield and **START
LINED UP** off (chapter 1.2). Without it, and in a campaign, the F-16C is handed over running, with
everything on and aligned.

| Step | Takes |
|---|---|
| Battery, jet fuel starter, engine to idle (16.6.1) | About a minute |
| Avionics power (16.6.2) | Seconds; the radar and the GPS a minute |
| INS alignment (16.6.3) | 90 seconds (STOR HDG) or 8 minutes (NORM) |
| HUD (16.6.4) and helmet (16.6.5), while the INS aligns | Under a minute |

**Working the switches.** Click a switch, or touch it with a fingertip in VR. Knobs and switches with
three positions go one way with a click and back with a right click (VR: the trigger, and the
thumbstick to the left). Once the HUD is on, it names the new position of the knobs. In OPTIONS >
CONTROLS you can bind each of them to a button of your own.

**The checklist, and AUTO START.** While you start, the kneeboard's BRIEF page lists the steps of the
start and ticks them off as you do them. **Alt =** (AUTO START) hands the start to the crew: they work
through the same checklist, a step every second or two, while you watch. Press it again to take over
where they are; it stops by itself when the checklist is done.

### 16.6.1 The engine

The two panels are on the left console behind the throttle: **ENG & JET START**, and **ELEC** aft of it.

![The left console during the start: the jet fuel starter at START 2 with its green RUN light, MAIN PWR on, the generators' lights still lit](images/f16_start_panels.png)

1. **MAIN PWR** to **BATT**: the FLCS RLY light comes on. Then to **MAIN PWR**: ENGINE, HYD/OIL PRESS,
   ELEC SYS, SEC, MAIN GEN and STBY GEN are lit. You are on the battery, which lasts five minutes;
   with MAIN PWR back at OFF the ground crew charges it.
2. **JET FUEL START** to **START 2** (a click; a right click gives START 1). The jet fuel starter runs
   up, its green **RUN** light comes on after about 15 seconds, and it turns the engine: watch the
   **RPM** rise. START 2 takes both accumulators, START 1 only one, more slowly. If the switch
   springs back to OFF they are empty: the ground crew pumps them up again within a minute.
3. At **20 % RPM** the SEC light goes out: bring the throttle from OFF to idle (**Alt -**, or click the
   throttle).
4. The engine lights within ten seconds. At 55 % the starter switches itself off, at 60 % the standby
   generator comes on line and seconds later the main generator: the lights go out. At idle the RPM
   stands at about 65 %, the FTIT below 650 degrees.

**If it goes wrong.** With the throttle out of OFF too early you get a *hung start* (the RPM stays below
idle) or, earlier still, a *hot start* (the FTIT goes off the scale). Put the throttle back to OFF, let
the starter turn the engine up to 20 %, and try again.

**Shutting down, and starting in the air.** Alt - with the throttle at idle also stops the engine. In
the air the emergency power unit then feeds the avionics, and the airflow turns the engine for
another start, the faster you fly the better. **ENG CONT** under its red guard switches to the secondary
engine control (SEC), which has no afterburner.

### 16.6.2 Power for the avionics

The avionics need a generator: wait until the STBY GEN light is out. Their two panels are on the right
console: **SNSR PWR** by your right knee, ahead of the stick, and **AVIONICS POWER** behind it, beside the
seat. The stick stands in front of the first one: **right click** the stick to hide it, and right click
where it stood to bring it back (or press **Alt K**).

![By the right knee, with the stick hidden: the SNSR PWR panel and, nearer to you, the HUD control panel](images/f16_knee_panels.png)

![Beside the seat: the AVIONICS POWER panel with its INS and MIDS LVT knobs, the HMCS knob ahead of it](images/f16_power_panels.png)

Switch on, in this order:

| Switch | What it powers | Ready after |
|---|---|---|
| **MMC** | The mission computer: the HUD's symbols, the weapons, the radar, the targeting pod, the datalink and the helmet all need it | 6 s |
| **ST STA** | The stores stations: nothing can be released without it | At once |
| **MFD** | The two MFDs | 4 s (*MFD TEST*) |
| **UFC** | The up-front controls: the keypad (ICP) and the data entry display (DED) | 3 s (*UFC TEST*) |
| **GPS** | The GPS receiver. It helps the INS in missions from 1994 on | 60 s |
| **MIDS LVT** to **ON** | The datalink | At once |
| **RIGHT HDPT** | The targeting pod | At once |
| **FCR** | The radar; after its test it transmits by itself | 60 s |
| **RDR ALT** to **ON** (two clicks, through STBY) | The radar altimeter | 5 s |

The four SNSR PWR switches are, from the left: LEFT HDPT, RIGHT HDPT, FCR and RDR ALT. LEFT HDPT, MAP and
DL do nothing on this F-16.

If the generators drop out, everything that is switched on runs its test again when they are back.

### 16.6.3 Aligning the INS

Until the INS is aligned and at **NAV** the aircraft does not know where it is: no steerpoints, no
distance, no bearing. The alignment needs the aircraft to **stand still**, so start it as soon as
the DED is up, and leave the parking brake on.

The **INS** knob on the AVIONICS POWER panel offers two ways:

| | STOR HDG | NORM |
|---|---|---|
| *Ready to navigate (RDY)* | After 17 seconds | After a minute and a half |
| *Fully aligned* | After 90 seconds | After 8 minutes |
| *Your position* | Taken as stored | To be confirmed within two minutes |
| *Drift without GPS* | 2.5 times as fast | About 0.8 nautical miles an hour |

Take **STOR HDG** when you are in a hurry or have GPS, **NORM** for a long flight without it.

1. Turn the **INS** knob to **STOR HDG** (one click from OFF) or on to **NORM** (two). The DED brings up the
   **INS page** by itself. If it does not, press **LIST**, then **6**.
2. **NORM only:** confirm your position within two minutes: with the stars round LAT on the INS page,
   press **ENTR**. You can also type another position, but a wrong one stays with you as an error
   for the whole flight. Without a confirmation the alignment stops short at 30, and the INS drifts far
   faster.
3. Watch the top line: `INS 00.4/60 RDY` is the time in minutes, the **status** and the ready sign. The
   status counts down from 99. At **70** the INS could navigate: RDY comes on, and the HUD shows
   **ALIGN**. At **10** it is fully aligned (6 with GPS), and both flash.
4. Turn the knob to **NAV**. ALIGN goes out, and the HUD shows the steerpoint and its distance. From STOR
   HDG the knob passes NORM: that is fine as long as you do not leave it there for five seconds,
   which would begin a NORM alignment from the start.

You may go to NAV at any time after RDY, but the higher the status you leave at, the faster the INS
drifts. Before RDY there is no navigation at all.

- **INTRP** on the INS page: the aircraft has moved, and the alignment has stopped. Stand still, turn the
  knob to OFF, and begin again.
- **In the air** you can align anew with the knob at **INFLT ALIGN**. It takes a minute and needs GPS.
- **The drift** shows as steerpoints that are not quite where they should be. GPS holds the error to some
  15 metres. Without it, take a fix: on the normal DED page (**RTN**) press **8 FIX**,
  fly over the steerpoint, and press **ENTR** as you pass it.

### 16.6.4 The HUD

The HUD needs three things: a generator, the MMC, and its brightness turned up. After a cold start it
is turned down all the way.

1. Roll the **SYM** wheel up: it is the upper wheel at the left edge of the ICP. Click its upper half, and
   each click makes the symbols a tenth brighter. The lower half dims them, down to off.
2. With the MMC on and tested the flight symbols appear. If you see only a ring with a dot in its
   middle, that is the **standby reticle**: the MMC is off, or still in its test (or DEPR RET on the HUD control
   panel, below, is at STBY).
3. With the INS at NAV the steerpoint's number, distance and time join them on the right.

The other wheels are not needed for the start: **RET DEPR** (upper right) moves the standby reticle, and
BRT and CONT do nothing.

The **HUD control panel** by your right knee (the picture in 16.6.2) sets what the HUD shows. It is left
ready to fly, so you need not touch it. Each switch has three positions: a click moves it forward, and
from the front one round to the back; a right click moves it back.

| Switch | Forward | Middle | Back |
|---|---|---|---|
| *Scales* | **VV/VAH**: the scales and the vertical velocity | **VAH**: without the vertical velocity | **OFF**: figures only |
| *Flight path* | **ATT/FPM**: the pitch ladder and the flight path marker | **FPM**: the marker only | **OFF** |
| *DED DATA* | The DED's lines at the bottom of the HUD | **PFL**: the list of faults | **OFF** |
| *DEPR RET* | **STBY**: the standby reticle alone | **PRI**: the reticle with the other symbols | **OFF** |
| *Velocity* | **CAS**: calibrated airspeed, a **C** over the figure | **TAS**: true airspeed (**T**) | **GND SPD**: speed over the ground (**G**) |
| *Altitude* | **ALT RADAR**: the radar altitude, with an **R** | **BARO** | **AUTO**: radar below 1,500 ft, else barometric |
| *Brightness* | **DAY** | **AUTO BRT**: dimmer as it gets dark | **NIGHT** |
| *TEST* | **STEP**: the next test picture | **ON** | **OFF** |

ALIGN, the cross of the next section and the HUD control panel work on the modern HUD only, not on the
classic one.

### 16.6.5 The helmet (HMCS)

**Switching it on.** Turn the **HMCS** knob on the right console, behind the stick, up from OFF to 1 to 5, the brightness
(the **H** key switches it on and off). It needs the MMC. Looking through the HUD the visor stays blank,
as the HUD shows there: look to the side to see it.

**Aligning it.** After a cold start the helmet sits a degree or two off and a little crooked, and so do its
symbols on the world. You line it up with a cross that the HUD shows for it, so have the HUD on first
(16.6.4):

1. On the ICP press **LIST**, **0** (MISC) and **RCL**: the DED shows *HMCS DISPLAY*. Press **SEQ** for
   *HMCS ALIGN*. Press **0** (M-SEL) to begin.
2. **COARSE.** The visor shows a cross with *READY* in its middle, the HUD another one. Look so that the two
   lie on each other, and press **0**. (Desktop: hold the right mouse button and move the view up a
   little. It stays there when you let go, and you can click the 0.)
3. **AZ/EL.** The cross, now marked *FA*, stands where the helmet takes the nose to be. Move it onto the
   HUD's with the cursor slew (the keypad's 8, 2, 4 and 6, your slew stick, or the left
   thumbstick in VR). Press **0**.
4. **ROLL.** The cross has a long vertical line. Slew left or right until the line is parallel to the
   HUD's, and press **0**. All three lines read *OK*.
5. **RTN** brings back the normal DED page.

![The three steps, the HUD above and the DED below: COARSE, AZ/EL and ROLL, each with the helmet's cross still a little beside the HUD's](images/f16_hmcs_align.png)

If you are not happy with it, press 0 on the HMCS ALIGN page to begin again. What the helmet shows, and how
to lock a Sidewinder with it, is in chapter 5.3.

### 16.6.6 Ready to taxi

- The warning lights are out, the RPM is at about 65 %.
- The MFDs show their pages, and the radar's minute is up.
- The INS knob is at **NAV**, and the HUD shows the steerpoint.
- The HUD and the helmet are bright enough, and the helmet is aligned.
- **ST STA** is on.

Release the brakes (**0**) and taxi. In a hurry you can take off with the engine running, the MMC on and
the HUD turned up. You then fly without steerpoints until you align the INS in the air, which needs GPS
(INFLT ALIGN).

## 16.7 THE A-10C: STARTING UP

With **COLD START** the A-10C stands on the apron with its engines stopped and every switch off, as
in chapter 16.6 for the F-16C. Its start is simpler: the auxiliary power unit (APU) gives the power
and the air, and each engine starts itself once its throttle leaves OFF. The kneeboard lists the
steps, and **Alt =** (AUTO START) lets the crew do them (chapter 16.6).

In this and every jet of the chapters below, the throttle can be clicked too (in VR: fingertip on it and
trigger) to move it between OFF and idle. With two engines its left half is the left throttle, its
right half the right one.

| Step | Takes |
|---|---|
| Battery, inverter, generators, APU (16.7.1) | About 40 seconds |
| Left engine, then right engine (16.7.2) | About 40 seconds each |
| Avionics (16.7.3) | Seconds; the EGI aligns in about 4 minutes |

![The right console: the auxiliary avionics panel (CDU, EGI) by the CDU's keys, ELECTRICAL POWER at the aft end](images/a10_start_panels.png)

### 16.7.1 Power and the APU

**ELECTRICAL POWER** is at the aft end of the right console, **ENGINE START** on the left console ahead
of the throttle.

1. **BATTERY** to **PWR**. The battery feeds the lights and starts the APU; on its own it lasts about
   ten minutes.
2. **INVERTER** to **STBY**: the standby instruments run on the battery.
3. **AC GEN L** and **R** to **PWR**. They come on line by themselves once their engines idle.
4. **APU** (ENGINE START) to **START**. Its RPM and EGT gauges, in the bottom row of the engine
   instruments, come alive: the EGT peaks at about 700 degrees and settles as the RPM reaches 100 %.
5. At 100 %, **APU GEN** to **PWR**: the avionics have power.

### 16.7.2 The engines

1. Left throttle from OFF to idle (**Alt [**). The APU's air turns the engine; at about 16 % core RPM the
   fuel and the ignition come on by themselves. The ITT jumps to some 850 degrees and falls back as the
   core reaches its idle of 56 %. Watch the CORE, FAN and ITT gauges.
2. Right throttle from OFF to idle (**Alt ]**), the same way. (**Alt -** moves both throttles together.)
3. With both engines at idle their generators carry the load: **APU GEN** to **OFF** and **APU** to **OFF**.

There is no hot or hung start: the fuel control waits for the right speed. But without the APU's air a
throttle at idle turns nothing, and without a generator the battery runs flat.

### 16.7.3 The avionics

1. **CDU** and **EGI** to **ON** (the auxiliary avionics panel on the right console, by the CDU's keys).
   The EGI aligns standing still in about four minutes; until then the HUD shows no steerpoint. Moving
   the aircraft interrupts it. From 1994 on it also holds its position with GPS.
2. **CICU** and **JTRS** to **ON** (the bottom row of the armament HUD control panel, left of the left
   MFCD). The MFCDs run their test and come on; the JTRS brings the datalink.
3. **IFFCC** to **ON**: a click takes it from OFF to TEST, another to ON (a right click back). After a few
   seconds the HUD comes on, and the weapons can be released.

When the EGI's steerpoint shows on the HUD, release the brakes (**0**) and taxi.

## 16.8 THE AV-8B: STARTING UP

With **COLD START** the Harrier stands on the apron with its engine stopped and every switch off.
Its start is short: a gas turbine starter (GTS) spins the Pegasus electrically, and the digital
engine control (DECS) brings the fuel in. The kneeboard lists the steps, and **Alt =** (AUTO START)
lets the crew do them (chapter 16.6).

| Step | Takes |
|---|---|
| Battery, generator, DECS, fuel (16.8.1) | Seconds |
| Engine start (16.8.1) | About 30 seconds |
| INS alignment (16.8.2) | About 3 minutes |

![The ENGINE panel on the left console, ahead of the throttle and the nozzle lever](images/av8b_start_panel.png)

### 16.8.1 The engine

**ELECTRICAL** is at the aft end of the right console, **ENGINE** on the left console ahead of the
throttle and the nozzle lever.

1. **BATTERY** to **BATT** and **GEN** to **GEN** (ELECTRICAL). The battery feeds the lights, the engine
   display and the starter; on its own it lasts about ten minutes.
2. **DECS** to **ON** and **FUEL SHUTOFF** to **ON** (ENGINE). Leave the throttle at OFF.
3. **ENG ST** to **START**. The GTS lights in about five seconds and spins the engine: watch the RPM rise.
4. As the RPM rises, bring the throttle to ground idle (**Alt -**). At about 10 % the DECS lets the fuel in
   and the engine lights; the JPT peaks under 545 degrees. ENG ST springs back to OFF by itself once
   the engine runs, and the RPM settles at about 28.5 %. The generator comes on line and the MPCDs and
   the HUD come on.

**If it goes wrong.** ENG ST does nothing with the throttle out of OFF (bring it back with Alt -), without
DECS, or without power. The GTS gives up if it is not running within 25 seconds, or if the engine does
not run by itself within 40 seconds of it turning: then the throttle was left at OFF. **FUEL SHUTOFF**
to OFF stops a running engine.

### 16.8.2 The INS

The **INS** mode knob is on the right console beside the keys. Click turns it clockwise, a right click
back: **OFF**, **SEA**, **GND**, **NAV**, **IFA**.

1. With the generator on line, turn it to **GND**. The INS aligns standing still in about three minutes
   (SEA, on a carrier, in two). Moving the aircraft interrupts it, and until it is aligned the HUD shows
   no steerpoint.
2. Then to **NAV**. **IFA** aligns again in the air, with GPS (a mission from 1994 on).

Release the brakes (**0**) and taxi.

## 16.9 THE F/A-18E AND EA-18G: STARTING UP

With **COLD START** the Super Hornet (and the Growler) stands on the apron with its engines stopped
and every switch off. The APU gives the air that turns the engines, one after the other, right engine
first. The kneeboard lists the steps, and **Alt =** (AUTO START) lets the crew do them (chapter 16.6).
In the Growler's back seat the pilot starts the aircraft for you.

| Step | Takes |
|---|---|
| Battery and APU (16.9.1) | About 20 seconds |
| Right engine, then left engine (16.9.1) | About 45 seconds each |
| INS alignment (16.9.2) | About 8 minutes |

![The right console: the INS knob, the APU panel with its green READY light, ELEC at the aft end](images/fa18_start_panels.png)

### 16.9.1 The engines

All three panels are on the right console: **ELEC** at its aft end, the **APU** panel and the **INS**
knob ahead of it.

1. **BATT** to **ON** (ELEC). The IFEI comes on: it shows each engine's RPM and TEMP during the start.
2. **APU** to **ON**. Its green **READY** light comes on after about 20 seconds.
3. **ENG CRANK** to **RIGHT** (a click; a right click turns it towards LEFT). The APU's air turns the right
   engine: watch its RPM on the IFEI.
4. At **25 %**, right throttle from OFF to idle (**Alt ]**). The engine lights, the TEMP peaks under 750
   degrees, the RPM settles at about 63 %. ENG CRANK drops back to OFF by itself at 50 %. The generator
   comes on line: the DDIs and the HUD come on.
5. **ENG CRANK** to **LEFT** and the same with the left throttle (**Alt [**) at 25 %.

A minute after both engines idle the APU shuts itself down.

**If it goes wrong.** With the throttle out of OFF before 25 % the start hangs, earlier still it burns
too hot: back to OFF (Alt [ or Alt ]), crank the engine up to 25 % and try again. ENG CRANK does not hold
without the APU's air.

### 16.9.2 The INS

Click the **INS** knob clockwise, a right click back: **OFF**, **CV**, **GND**, **NAV**, **IFA**.

1. With a generator on line, turn it to **GND** (**CV** on a carrier). The INS aligns standing still in
   about eight minutes; moving the aircraft interrupts it, and until it is aligned the HUD shows no
   steerpoint.
2. Then to **NAV**. **IFA** aligns again in the air, with GPS (a mission from 1994 on).

Release the brakes (**0**) and taxi.

## 16.10 THE F-15E: STARTING UP

With **COLD START** the Strike Eagle stands on the apron with its engines stopped and its switches off.
A jet fuel starter (JFS) turns the engines, one after the other, right engine first. The kneeboard
lists the steps, and **Alt =** (AUTO START) lets the crew do them (chapter 16.6). In the back seat the
pilot starts the aircraft for you.

| Step | Takes |
|---|---|
| Generators, engine masters, JFS (16.10.1) | About 15 seconds |
| Right engine, then left engine (16.10.1) | About a minute each |
| INS alignment (16.10.2) | 4 minutes (GC) or 40 seconds (STORE) |

![The engine panel on the left console, outboard of the throttle: the masters, JFS ENABLE, the JFS handle with its READY light, the finger lifts](images/f15e_start_panel.png)

### 16.10.1 The engines

The **ENGINE** panel runs along the left console outboard of the throttle; **GENERATORS** is at the aft end
of the right console, the **INS** knob ahead of it.

1. **L GEN** and **R GEN** to **ON**, **ENG MASTER L** and **R** to **ON**, **JFS ENABLE** to **ON**.
2. **JFS HANDLE** to **PULL**. The JFS runs up; its green **READY** light comes on within ten seconds.
3. **FINGER LIFT R**: the JFS turns the right engine (in the real aircraft the finger lifts are on the
   throttles; here they are two buttons on the panel). The engine's display comes on at 15 %.
4. At **26 %**, right throttle from OFF to idle (**Alt ]**). The engine lights, the FTIT peaks and settles
   at about 480 degrees, the RPM at 72 %. The JFS lets go at 55 %, the generator comes on line at 57 %:
   the MPDs and the HUD come on.
5. **FINGER LIFT L**, and the same with the left throttle (**Alt [**) at 26 %.

Once both engines run the JFS shuts down by itself.

**If it goes wrong.** A finger lift does nothing before the JFS is READY or with that throttle out of OFF.
With the throttle out of OFF before 26 % the start hangs, earlier still it burns too hot: back to OFF,
let the JFS turn the engine up again and try once more. An **ENG MASTER** at OFF stops its engine.

### 16.10.2 The INS

Click the **INS** knob clockwise, a right click back: **OFF**, **STORE**, **GC**, **NAV**.

1. With a generator on line, turn it to **GC** (gyrocompass): the INS aligns standing still in about four
   minutes. **STORE** (the heading stored on the last flight) takes forty seconds but drifts faster.
   Moving the aircraft interrupts the alignment, and until it is done the HUD shows no steerpoint.
2. Then to **NAV**.

Release the brakes (**0**) and taxi.

## 16.11 THE F-4E: STARTING UP

The Phantom has no starter of its own. With **COLD START** it stands on the apron with its engines
stopped; the ground crew brings an external power cart and a start air cart, and you start the
engines on them, right engine first. The kneeboard lists the steps, and **Alt =** (AUTO START) lets
the crew do them (chapter 16.6). The WSO aligns the INS as soon as there is power.

| Step | Takes |
|---|---|
| Ground power and start air (16.11.1) | About 20 seconds |
| Right engine, then left engine (16.11.1) | About 40 seconds each |
| INS alignment (the WSO) | About 3½ minutes |

![ENGINE START on the left console: the engine masters and the ignition buttons](images/f4e_start_panel.png)

### 16.11.1 The engines

**ENGINE START** is on the left console beside the throttles, **GENERATORS** on the right console.

1. Radio menu (**\\**), **5** GROUND CREW, **1** *Connect ground power*. After a few seconds: *GROUND:
   POWER ON*. Then **5**, **2** *Connect start air*.
2. **ENG MASTER R** to **ON**. The air turns the right engine: watch its RPM.
3. At **10 %**, press the right **IGNITION** button (on the throttle in the real cockpit; here a button
   on the panel, which holds the ignition for some seconds) and bring the right throttle from OFF to
   idle (**Alt ]**). The engine lights and runs up to 65 %, the EGT settling at 220 to 420 degrees.
4. **R GEN** to **ON**: from 60 % the generator carries the aircraft.
5. **ENG MASTER L**, the left **IGNITION** at 10 % and the left throttle (**Alt [**), then **L GEN**.
6. Radio menu, **5**, **3** *Disconnect*. (The carts come off by themselves if you move.)

**If it goes wrong.** Without the ignition the fuel does not light: back to OFF and try again. With
the throttle out of OFF too early the start hangs or burns hot. An **ENG MASTER** at OFF stops its
engine.

Release the brakes (**0**) and taxi once the INS is aligned and the HUD shows the steerpoint.

## 16.12 THE F-14B: STARTING UP

With **COLD START** the Tomcat stands on the apron with its engines stopped. Like the F-4E it starts
on the ground crew's carts: power, and air for its engines' starters, right engine first. The
kneeboard lists the steps, and **Alt =** (AUTO START) lets the crew do them (chapter 16.6). The RIO
aligns the INS as soon as there is power.

| Step | Takes |
|---|---|
| Ground power and start air | About 20 seconds |
| Right engine, then left engine | About 50 seconds each |
| INS alignment (the RIO) | About 6 minutes |

![ENGINE START at the front of the right console: ENG CRANK (L forward, R aft)](images/f14_start_panel.png)

1. Radio menu (**\\**), **5** GROUND CREW, **1** *Connect ground power*, then **5**, **2** *Connect
   start air*.
2. **ENG CRANK** to **R** (a right click turns it towards L): the air turns the right engine.
3. At **20 %**, right throttle from OFF to idle (**Alt ]**). The EGT rises within 5 to 15 seconds; at
   50 % ENG CRANK springs back to OFF; the engine idles at about 70 %, its EGT about 500 degrees, and its
   generator comes on line.
4. **ENG CRANK** to **L**, the left throttle (**Alt [**) at 20 %.
5. Radio menu, **5**, **3** *Disconnect*.

With one engine running, the other can be cranked on its bleed air without the cart (crossbleed).
With the throttle out of OFF before 20 % the start hangs or burns hot: back to OFF, crank again.

## 16.13 THE AH-64D: STARTING UP

With **COLD START** the Apache stands on the apron with its engines stopped, the rotor still and its
brake on. The APU gives the air for the engines' starters; each engine's power lever brings it to
idle, the rotor turning slowly, and both levers to FLY bring the rotor up to speed. The kneeboard
lists the steps, and **Alt =** (AUTO START) lets the crew do them (chapter 16.6). In the gunner's
seat the pilot starts the helicopter for you.

| Step | Takes |
|---|---|
| Battery and APU | About 25 seconds |
| Engine 1, then engine 2, to idle | About 30 seconds each |
| Power levers to FLY, rotor at 101 % | Seconds |
| EGI alignment | About 4 minutes |

![The engine panel at the front of the left console: MSTR IGN, the APU's button and ON light, RTR BRK, ENG START 1 and 2, the power levers](images/ah64_start_panel.png)

The **ENGINE** panel is at the front of the left side console, ahead of the target buttons.

1. **MSTR IGN** to **BATT**, then the **APU** button: its green **ON** light comes on after some
   20 seconds, and its generator powers the displays.
2. **RTR BRK** to **OFF**.
3. **ENG START 1**: the APU's air turns engine 1's gas generator (NG). Then **PWR LVR 1** to **IDLE**
   (a click moves it forward, a right click back; in the real cockpit the power levers are on a
   quadrant). The engine lights, its TGT stays under 851 degrees, the NG settles at 66 % and the rotor
   turns at 49 %.
4. **ENG START 2** and **PWR LVR 2** to **IDLE**: the rotor turns at 58 %.
5. Both power levers to **FLY**: the rotor comes up to 101 %, the main generators take over.
6. The **APU** button again: it shuts down.

The EGI aligns by itself once there is power, in about four minutes. A power lever back to OFF stops
its engine; with the rotor brake on the rotor does not turn.

# APPENDICES

## Appendix A: Key controls summary

Every key can be rebound in OPTIONS > CONTROLS (chapter 1.4); in flight, the in-flight menu's KEY GUIDE and
the kneeboard list them as bound. Keys are bound by their position on the keyboard and named here as on a US
keyboard. The complete table, with the classic game's keys, is in [keys.md](keys.md).

| Group | Action | Key |
|---|---|---|
| **Flight** | Stick (pitch / roll) | Arrow keys (rebindable); double-tap for full deflection |
| | Rudder (yaw) left / right | Q / E |
| | Stick sensitivity | Ins |
| | Throttle up / down | `=` / `-` |
| | Full / idle throttle | Shift `=` / Shift `-` |
| | Gear / autopilot / bay doors / flaps / brakes | 6 / 7 / 8 / 9 / 0 |
| | Eject | Shift F10 |
| | Harrier nozzles: one notch down / aft, to the hover stop / fully aft | F / R, Shift F / Shift R |
| | Master caution: silence the alarms | Alt C |
| **Weapons** | Select weapon / fire / gun | Space / Enter / Backspace |
| | Flare / chaff / IR jammer / ECM / decoy | 1 / 2 / 3 / 4 / 5 |
| | RWR priority mode / target separate | Alt W / Alt E |
| **Targeting** | Nearest target ahead | T |
| | Slew the SOI's cursor / lock the target under it / SOI to the other MFD (modern avionics) | keypad 1-9 / keypad Enter / Alt S |
| | Designate new target / next target / clear target | N / B / Shift B |
| | Tracking camera ahead / rear / right / left | `/` / `.` / `,` / M |
| | Tracking camera zoom in / out | `]` / `[` |
| **Displays** | HUD mode / declutter | F2 / V |
| | Bombsight CCIP / CCRP | Alt F2 |
| | MAP / TAC (left MFD) | F3 |
| | Map zoom in / out, north up / heading up | Alt Z / Alt X / Alt F3 |
| | Night vision goggles | F4 |
| | Weapons page / FLIR / ILS / mission orders | F5 / F6 / F9 / F10 |
| **Navigation** | Waypoint page / edit waypoints / reset waypoints | F7 / F8 / Shift F8 |
| | Kneeboard: show, next page, hide (chapter 4.8) | K |
| | Previous / next waypoint | PgUp / PgDn |
| **Views** | Cockpit | F1 |
| | Look ahead / rear / left / right | Shift `/` / Shift `.` / Shift `,` / Shift M |
| | Slot / chase / side / weapon / tactical / inverse tactical | Shift F1 … Shift F6 |
| | Free camera (W A S D, Q / E, Shift faster, Ctrl slower) | Shift F7 |
| | Observer camera round the nearest aircraft, missile or vehicle (again: the next) | Shift F9 |
| | Padlock: the cockpit view's head follows the locked target (again: ahead) | Shift P |
| | Fly-by camera: watches the aircraft go past, then waits ahead again | Shift F12 |
| | Zoom / unzoom / wide angle | Z / X / C |
| | Hide / show the stick and throttle (one alone: right click it) | Alt K |
| | Mouse flight on / off (desktop, chapter 1.4) | Alt M |
| | Look around (cockpit) / orbit (external views) | Right mouse button (bindable as *Mouse look*) |
| | Zoom in and out (cockpit: up to 6x; external views: the camera distance) | Mouse wheel with the right mouse button held, or hold Numpad `*` / Numpad `/` (bindable to joystick buttons as *View zoom in / out*, or to an axis) |
| | Recentre head tracking (chapter 1.4) | Home |
| **Time** | Time acceleration / normal | Shift Z / Shift X |
| **Game** | Settings menu (pauses) / detail / sound level | Esc, Pause, Alt P, gamepad Start / Alt D / Alt V |
| | Training / resupply / quit | Alt T / Alt R / Alt Q |
| | Accept the AWACS's divert (campaign, 9.5) | Alt A |
| | Chat (multiplayer, chapter 11) | Y |
| | Voice order, held (chapter 4.7b) | U |
| | Record an animated GIF: start / stop | F12 |
| | Fullscreen | Alt Enter, F11 |

## Appendix B: Your files

The game keeps everything it writes for you in one folder:

| System | Folder |
|---|---|
| Windows | `Documents\My Games\Stealth Mission 89` |
| macOS | `~/Library/Application Support/stealth-mission-89` |
| Linux, Steam Deck, Steam Frame | `~/.local/share/stealth-mission-89` |

In it: `saves` (single missions saved in flight), `pilots` (career), `campaigns` (dynamic
campaigns, and `pilots.roster.json`, every pilot's scores over all of them), `config` (your options and key bindings), `voices` and `speech` (the downloaded voices and speech model) and `tacview` (the recordings of your flights). Copy the
folder to keep your progress or to take it to another computer. With Steam Cloud, the saves,
pilots and campaigns follow you from one computer to another, also between Windows, macOS and
Linux; your options and bindings stay on each computer.

The game's log, which helps with a bug report, is kept where your system keeps programs' logs:

| System | Folder |
|---|---|
| Windows | `%LOCALAPPDATA%\Stealth Mission 89\logs` (type it into Explorer's address bar) |
| macOS | `~/Library/Logs/Stealth Mission 89` |
| Linux, Steam Deck, Steam Frame | `~/.local/state/stealth-mission-89` |

`stealth-mission-89.log` is the last start's, `stealth-mission-89-vr.log` the last VR flight's;
the starts before are kept as `.1.log` to `.4.log`.

## Appendix C: Glossary

| Term | Meaning |
|---|---|
| **AA / A-A** | Air-to-air. |
| **AG / A-G** | Air-to-ground. |
| **AOA** | Angle of attack: the angle between the wing and the airflow. |
| **APP-6** | NATO's standard for military map symbols. |
| **AWACS** | Airborne Warning and Control System: a radar aircraft. |
| **CAP** | Combat air patrol. |
| **CAS** | Close air support: attacks on enemy forces near your own. |
| **Burn-through** | The range inside which a radar sees its target through the jamming. |
| **B/N** | Bombardier/navigator: the A-6's right seat. |
| **CCIP / CCRP** | Continuously computed impact point / release point: the two bombsight modes. |
| **CIWS** | Close-in weapon system: a ship's Phalanx gun against missiles and boats. |
| **CSAR** | Combat search and rescue. |
| **DVRI** | Direct view radar indicator: the A-6 B/N's radar scope. |
| **DED** | Data entry display: the small text display under the HUD. |
| **ECM** | Electronic countermeasures: the radar jammer. |
| **EGR / EAR** | The F-117A's bar graph strips for ground and airborne radar signals. |
| **EWO** | Electronic warfare officer: the Growler's back seat. |
| **EMV** | Electromagnetic visibility: how visible your aircraft is to radar. |
| **E-scope** | The Tornado's terrain following radar display. |
| **FLIR** | Forward-looking infrared: a thermal camera. |
| **HMCS / HMD** | Helmet-mounted cueing system / helmet-mounted display. |
| **HSD / HSI** | Horizontal situation display / indicator. |
| **HUD** | Head-up display. |
| **ICP** | Integrated control panel: the F-16C's keypad under the HUD. |
| **IFV** | Infantry fighting vehicle: an armoured carrier with a gun, such as the Bradley or the BMP-2. |
| **ILS** | Instrument landing system. |
| **INS** | Inertial navigation system. |
| **IRJ** | Infrared jammer. |
| **MANPADS** | Man-portable air defence system: a shoulder-launched missile. |
| **MFD / MPD** | Multi-function display / multi-purpose display. |
| **OTH** | Over-the-horizon (radar). |
| **RCS** | Radar cross section. |
| **RWR** | Radar warning receiver. |
| **JSOW** | Joint stand-off weapon: a glide bomb. |
| **MALD** | Miniature air-launched decoy. |
| **SAM** | Surface-to-air missile. |
| **SEAD** | Suppression of enemy air defences. |
| **SMS** | Stores management system: the weapons page. |
| **SOI** | Sensor of interest: the display your slew controls move. |
| **SPI** | Sensor point of interest: the point the targeting pod marks. |
| **TFR** | Terrain following radar. |
| **TGP** | Targeting pod. |
| **VDI** | Vertical display indicator: the A-6 pilot's television picture of the flight. |
| **USV** | Unmanned surface vessel: an attack boat. |
| **V/STOL** | Vertical/short take-off and landing. |

## Appendix D: Acknowledgements

Six of the game's models are based on the work of other artists:

| Model | Based on | Licence |
|---|---|---|
| The aircraft carrier | ["USS Nimitz class aircraft carrier"](https://skfb.ly/pvWrZ) by Larcenie Grant | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The Mi-8 helicopter | ["Mi-8MTV (USSR)"](https://skfb.ly/pLV7A) by 42manako | [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/) |
| The F-35C | ["F-35 Lightning II"](https://sketchfab.com/3d-models/f-35-lightning-ii-a0186eeabcbf4a06ba05b68f665287ba) by CloudHubOmniTeam | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The Rafale's airframe, canopy and gear | ["Low poly Dassault Rafale"](https://sketchfab.com/3d-models/low-poly-dassault-rafale-1a4be5c0ebaa4e99b1ba2d7ea213818b) by SIpriv | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The Rafale's cockpit and stores | ["Rafale Fighter Jet"](https://sketchfab.com/3d-models/rafale-fighter-jet-f012d19259b44bca82dda214aee7a53f) by ALI1388 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| The ambient birds | "Bird flying animation" by [megam969](https://sketchfab.com/megam969) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |

All six were recoloured to the game's palette and adapted to its models. The other third-party
files and their licences are listed in `assets/LICENSE.md`.
