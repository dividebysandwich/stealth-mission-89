# The OPTIONS window (src/options.rs) and its pages in the in-flight menu.

options-title = OPTIONS
options-tab-game = GAME
options-tab-graphics = GRAPHICS
options-tab-sound = SOUND
options-tab-controls = CONTROLS
options-footer = Saved for the next flights; the realism switches are chosen with each game

## GAME

options-section-language = Language
options-section-classic-modern = Classic / Modern
options-hud = HUD
    .facts =
        Modern: high-resolution F-16 style HUD in green with NAV, AA and AG modes
        Classic: the DOS-era HUD
options-avionics = Avionics
    .facts =
        Modern: F-16 style MFD formats on either MFD (situation display, HARM, targeting pod, map, stores) with a slewable cursor
        Classic: map and TAC left, camera, WAY, WPN and ORD right
options-flight-model = Flight model
    .facts =
        Modern: aerodynamic flight model with fly-by-wire: the stick commands pitch and roll rate; released, the nose stays put and the flight path is held
        Classic: a DOS-era flight model
options-section-flying = Flying
options-auto-trim = Auto trim
    .facts =
        With the stick released, the trim holds the attitude where you left it
        Helicopters: no more nose rising with speed; jets: trims out damaged control surfaces
        Manual trim: Alt + arrow keys, Alt + Home centres it
options-keep-time-accel = Keep time acceleration
    .facts =
        The acceleration is no longer cut when you are detected, release a weapon or are shot down
        Only the TIME button and { KEY("TimeAccel") } / { KEY("TimeNormal") } change it
options-tooltips = Cockpit tooltips
    .facts = What a cockpit control or display is, under the mouse or a VR fingertip
options-kill-cam = Kill camera
    .facts = A few seconds of what your weapon destroyed (not low, with a missile at you, nor in VR)
options-hit-feedback = Hit feedback
    .facts = When your weapon destroys something: a confirmation chime, a kill list, and a jolt of the stick, the VR controllers or the gamepad
options-player-labels = Player labels
    .facts = Multiplayer: the other pilots' names over their aircraft, however far away
options-unit-icons = Unit icons
    .facts = Signs over the aircraft, vehicles and ships in sight: what it is, its type, its distance (km), blue ours, red the enemy's. The label size sets their size
options-label-size =
    .facts =
        Size of the player labels
        50%: the default
options-seat-height = Seat height
    .facts =
        How high you sit in the cockpit, on the desktop and in VR
        0 cm: the aircraft's normal eye height
options-section-vr-size = VR cockpit size
options-vr-size =
    .facts =
        Size of the cockpit (and the world) in the headset
        100%: life size
options-section-updates = Updates
options-update-check = Check for new versions
    .facts =
        Asks stealth-mission.com at every start whether there is a newer version
        The main menu shows it. Nothing is downloaded
options-section-gif = GIF recording
options-gif-size = SIZE
options-gif-rate = RATE
options-gif-scale-100 =
    .facts = The window's full resolution: large files
options-gif-scale-25 =
    .facts = Small files
options-gif-rate-50 =
    .facts = Only when the game runs at 100 fps or more (every other frame is captured)
options-gif-hint = F12 (unless rebound) starts and stops; saved in your Pictures folder

## GRAPHICS

options-section-rendering = Rendering
options-shaders = Shaders
    .facts =
        Modern: subtle directional shading, smooth distance haze
        Classic: flat shading
options-shadows = Shadows
    .facts =
        Modern: sun shadows in the cockpit and the world (costs GPU time)
        Classic: no shadows
options-point-lights = Point lights
    .facts =
        Modern: cockpit flood and display lights; explosions, plumes and runway lights light the scene
        Classic: sun and sky light only
options-time-of-day = Time of day
    .facts =
        Modern: the sun and the moon move with the mission clock, the sky darkens and brightens with the sun; stars and the moon's phase at night
        Modern: moonlight sets how far enemy pilots see you at night (2 km on a moonless night, 4 km under a full moon)
        Classic: a slow change of colours and a fixed sun
options-msaa-forced = Off while Pixelize (Retro) is on
options-msaa = Anti-aliasing (MSAA)
    .facts =
        Smooth edges: 4x MSAA, 2x in VR (costs GPU time)
        Off: hard pixel edges
options-section-display = Display
options-fullscreen = Fullscreen
    .facts = The window fills the screen (also Alt Enter or F11)
options-window-size = Window size
    .facts =
        The window's size in pixels out of fullscreen, kept for the next start. The list has the sizes that fit this screen
        Maximum: the whole desktop, without covering the taskbar
options-window-size-maximum = Maximum
options-window-size-forced = Off while Fullscreen is on
options-vsync = Vertical sync
    .facts = Frames wait for the screen's refresh: no tearing. Off: as many frames as the computer draws
options-fps-cap = Frame rate limit
    .facts = The most frames a second: less power, heat and fan noise (laptops)
options-fps-cap-off = Off
options-fps-cap-vr = In VR the headset sets the frame rate
options-ui-scale = Menu size
    .facts = The size of the menus and windows, as far as the screen has room. 100%: their own size
options-preset = Preset
options-preset-low = Low
    .facts = Classic shading, simple clouds, no costly effects: for slow computers
options-preset-medium = Medium
    .facts = Modern shading, medium clouds, no anti-aliasing, mist or cloud shadows
options-preset-high = High
    .facts = A new player's settings: modern shading, anti-aliasing, the effects on
options-preset-ultra = Ultra
    .facts = Everything on: shadows, point lights, the best clouds and every effect, 15 km of scenery
options-preset-custom = (your own)
options-detect = DETECT
    .facts = Measures this computer's frame rate from High and lowers the detail until the menu runs smoothly (a few seconds)
options-reset = RESET TAB
    .facts = This tab's settings back to their defaults (asks first)
options-reset-confirm = RESET { $tab }?
    .text = These settings go back to what a new player has. The language, voices and key bindings stay.
options-auto-detail = Automatic scenery detail (VR)
    .facts =
        In the headset, the range of towns, forests and fields shrinks while frames run late and grows back when there is time to spare
        The graphics settings stay as chosen
options-sun-moon = Sun and moon
    .facts =
        The sun in the sky by day, the moon and the stars by night
        The moon shows the mission's phase
options-scenery-distance = Scenery distance
    .facts = Distant towns: 7–30 km; farmland: 24–30 km. Tree ranges stay unchanged. Automatic VR detail may shorten scenery ranges.
options-city-light-distance = City-light distance
    .facts = Street lamps, windows and building beacons, independent of scenery distance. Weather may limit visibility.
options-render-scale = Render scale
    .facts = Draws the 3D view at a lower resolution and stretches it to the window: faster on slow graphics cards and high-resolution screens, a little blurrier. Menus stay sharp. Not in VR.
options-render-scale-forced = Full resolution while Pixelize (Retro) is on
options-cloud-quality = Clouds
cloud-quality-auto = Auto
    .facts = Low in VR, high on the screen; also sets the detail of explosions
cloud-quality-billboard = Billboard
    .facts = Flat puffs facing the eye instead of volumetric clouds (fastest; the Steam Frame's default)
cloud-quality-polygon = Polygon
    .facts = Flat shaded polygons, the overcast too, and no cirrus: clouds as in the old DOS flight simulators
cloud-quality-low = Low
    .facts = Coarse clouds at a third of the resolution (fastest)
cloud-quality-medium = Medium
    .facts = Half the resolution, finer detail
cloud-quality-high = High
    .facts = Full resolution, finest detail and self shadow (costs GPU time)
cloud-quality-ultra = Ultra
    .facts = Overcast deck, cumulus and thunderstorms as volumes you fly through (costs the most GPU time)

## SOUND

options-section-volume = Volume
options-volume-master = Master
    .facts = Every sound
options-volume-engine = Engine
    .facts = Your engine or rotor, and the aircraft heard around you
options-volume-effects = Effects
    .facts = Weapons, explosions, gear, radio and the rest
options-volume-warnings = Warnings
    .facts = Stall horn, radar and missile warnings, the fire siren, the Sidewinder tones
options-volume-rwr = RWR
    .facts = The radar warning tones, as a part of the warnings' volume
options-volume-radio = Radio
    .facts = The other players talking on the coop radio, and the spoken ATC
options-volume-atc = ATC voice
    .facts = The spoken ATC calls, as a part of the radio's volume
options-volume-music = Music
    .facts = The main menu's music
options-radio-ducking = Radio ducking
    .facts = How far the engine and the effects go down while a voice is on the radio (ATC, wingman, other players). 0%: not at all
options-section-rwr-tones = Radar warning tones
options-section-atc = Spoken ATC
options-section-radio = Coop radio
options-push-to-talk = Push-to-talk
    .facts =
        Hold the talk key (CapsLock, or a joystick or VR button mapped to PTT) and every player hears you
        The microphone opens the first time you press it
options-mic-gain = MIC GAIN
    .facts =
        How loud your microphone goes out
        100%: as it is
options-mic-default = Default
options-voice-text-only = text only
options-voices-line = Controllers: { $controllers }   Pilot: { $pilot }
options-voices = VOICES
    .facts =
        Download voices for the radio calls, delete them
        Choose the controllers' and your own, and hear them
options-voices-web = Text only in the browser
options-radio-english = Radio messages in English
    .facts = The radio menu and calls on the message panel in English, as the voices say them
rwr-tones-all = ALL
    .facts = A radar painting you, every sweep that detects you, missile launches
rwr-tones-detect = DETECT ONLY
    .facts =
        One tone when a radar detects you (again after the radars let go for a while)
        And missile launches
rwr-tones-launch = LAUNCH ONLY
    .facts = Only missiles launched at you
rwr-tones-off = OFF
    .facts = No radar warning tones (the lights and displays still warn)
options-section-cockpit = Cockpit
options-low-pass = Engine low-pass
    .facts =
        Inside the aircraft the engine sounds muffled (the canopy and helmet take the highs off)
        Off: the same as outside

## CONTROLS

options-section-bindings = Bindings
options-keys-joystick = KEYS AND JOYSTICK
    .facts =
        Map keys, joystick and HOTAS axes and buttons
        Saved for the next flights
options-mfd-panels = MFD PANELS
    .facts =
        Your own MFDs: monitors that show the cockpit's displays, and their bezel buttons
options-section-mouse-flight = Mouse flight
mouse-flight-relative = Relative
    .facts = The mouse moves a steering point on the screen: in the middle you fly straight, further out you turn faster
mouse-flight-absolute = Absolute
    .facts = The aircraft rolls and pitches while the mouse moves, and stops when it stops
options-section-head-tracking = Head/eye tracking
options-tracking-mouse = Mouse look while tracking
    .facts =
        On: the right mouse button still turns and zooms the cockpit view
        Off: while the tracker sends, the right mouse button does nothing in the cockpit
options-tracking-level = Level view while tracking
    .facts =
        On: while the tracker sends, the forward cockpit view looks level with the horizon
        Off: the forward view stays tilted down to the instrument panel
options-tracking-zoom = Zoom by leaning
    .facts =
        On: lean towards the screen to zoom in, back to widen the view (the lean no longer moves the eye)
        Off: leaning moves the eye in the cockpit
options-tracking-fov-default = Field of view, centred
options-tracking-fov-min = Field of view, leaned in
options-tracking-fov-max = Field of view, leaned back
options-head-tracking = Head/Eye Tracking
    .facts =
        Your head turns and moves the view in the cockpit (desktop; in VR the headset does)
        Tracking program (OpenTrack...): FreeTrack output, or UDP to 127.0.0.1 port 4242
        Home: the current head position becomes the centre
options-tracking = Tracking ({ $source })
options-no-tracker = No tracker heard: start the tracking program

## EFFECTS

options-section-effects = Effects
options-section-retro = Retro
effect-shake = Camera shake
    .facts =
        The view shakes with the gun, nearby blasts, stall buffet, touchdowns and the runway
        VR: the cockpit vibrates, your head stays still
effect-flashes = Combat flashes
    .facts =
        Flak bursts, explosions and missile launches light the clouds, the ground and the cockpit for a moment
effect-barrage = Night barrage
    .facts =
        Conventional war at night: the towns' guns fire tracer blindly into the sky, searchlights sweep over them
        Enemy drones over a town are caught by its searchlights and draw its guns' fire
        Only for the look: the barrage hits nothing
effect-cockpit-night = Cockpit night lighting
    .facts =
        A dim red flood light in the cockpit after dark (blue-green under the goggles)
        The master caution pulses amber over the panel while a warning is on
effect-cockpit-sky = Cockpit sky light
    .facts =
        The sky lights the cockpit from above and the ground from below, not evenly
        Turning and rolling change which surfaces catch the light
effect-cockpit-occlusion = Cockpit ambient occlusion
    .facts =
        Shades the cockpit where its own parts hide the sky: the footwells, under the glare shield
        Worked out when the cockpit loads
effect-screen-glare = Sunlight on the screens
    .facts =
        The sun and the sky reflect in the screens' glass and wash their pictures out
        Out of the sun, under the glare shield, they stay clear
effect-dial-glass = Instrument glass
    .facts =
        The sun glints and the sky reflects in the instruments' cover glass
        Not in the shade of the glare shield
effect-nvg = Night vision goggles
    .facts =
        Bright lights bloom into halos, the picture grains more in the dark
        Desktop: the goggles' round field of view
effect-snow = Snow
    .facts =
        Above the freezing level storms snow instead of rain: low in a northern winter, high in summer
effect-mist = Ground mist
    .facts =
        Modern shaders: mist lies over the low ground and the sea at dawn, dusk and night
        Thin in the deserts, none in storms
effect-cloud-shadows = Cloud shadows
    .facts =
        Modern shaders: the clouds' shadows on the ground below
effect-ground-detail = Ground detail
    .facts =
        Modern shaders: the flat ground shows its surface up close
        Crop rows on the fields, tufts on the grass, grain on concrete and tarmac
effect-city-lights = City lights
    .facts =
        Modern shaders: towns at night glitter with soft lights, densest in the centres
        Tall buildings show lit windows
effect-world-light = World lighting
    .facts =
        Modern shaders: the sun lights the world in its own colour, the sky and the ground fill the shade
        Aircraft paint glints and mirrors the sky, the haze glows towards the sun
effect-glass = Glass reflections
    .facts =
        Modern shaders: glass mirrors the sky
        Canopies, windows and glass towers catch the sun's and the moon's glint
effect-water = Water reflections
    .facts =
        Modern shaders: the sea and the lakes mirror the sky in their waves
        The sun's and the moon's light sparkles on the water
        On calm water seen at a flat angle the ships, the shore and aircraft mirror in it too (desktop)
effect-ocean-waves = Simulated ocean
    .facts =
        With water reflections: the open sea's waves simulated from the wind's spectrum
        Real swells rise round the aircraft, ships and carriers ride them
        Off: the lighter rippled sea, for the Steam Frame and phones
effect-vapour = Vapour and downwash
    .facts =
        Pulling hard, vapour trails from the wingtips
        Near the speed of sound, a vapour cone wraps round the jet
        A helicopter hovering low whips up dust, or spray over water
        Vehicles on the move raise dust behind them
effect-polygon-explosions = Polygonal explosions
    .facts =
        Big explosions as flat polygons, as in the first 3D flight simulators: yellow and red fire, grey smoke
        Instead of the volumetric ones or the puffs, whatever the cloud quality
effect-night-sky = Night sky
    .facts =
        Shooting stars now and then, the stars low over the horizon twinkle
        The northern lights over the North Cape
effect-vga = VGA colours
    .facts =
        The 1989 look with modern shading: 256 colours at a time, as on a VGA card, in flat steps instead of soft gradients
effect-scanlines = Scanlines
    .facts =
        A CRT monitor's scanlines (not in VR)
options-atc = Air traffic control
    .facts =
        Tower, approach and GCA radio calls at the friendly airfields
        Takeoff clearance, overhead break, and a talkdown in low cloud or poor visibility
        The carrier's landing signal officer: ball call, corrections and wave-offs
options-pixel-block = Pixelize block size
    .facts = The side of a block, in screen pixels (2: fine, 5: coarse)
effect-pixelize = Pixelize
    .facts =
        The whole 3D view (terrain, aircraft, buildings, the cockpit) in big square pixels, as on an MS-DOS PC; the menus and tooltips stay sharp (not in VR)
        The slider sets the size of a block, in screen pixels (2: fine, 5: coarse)
        Anti-aliasing is off while it is on
        The four switches under it leave the HUD, the cockpit, the MFDs, gauges and kneeboard, or the clouds and the sky sharp
effect-sharp-hud = Exclude HUD
    .facts =
        Pixelize: the HUD (and the helmet display) is drawn sharp over the pixelized view, so its thin symbols stay readable
effect-sharp-cockpit = Exclude cockpit (buttons, toggles...)
    .facts =
        Pixelize: the cockpit's panel, frame, seat, buttons, toggles, stick and throttle are drawn sharp
effect-sharp-gauges = Exclude MFDs, gauges, kneeboard
    .facts =
        Pixelize: the MFDs, the attitude ball, the gauges, the lamps, the readouts, the labels and the kneeboard are drawn sharp
effect-sharp-sky = Exclude clouds and sky
    .facts =
        Pixelize: the clouds and the sky stay smooth
options-needs-pixelize = Needs Pixelize
options-needs-cockpit-lighting = Needs Shadows or Point lights
options-needs-shadows = Needs Shadows

## LANGUAGE NAMES

lang-name-en = English
lang-name-bg = Bulgarian
lang-name-zh-Hans = Chinese (Simplified)
lang-name-hr = Croatian
lang-name-cs = Czech
lang-name-da = Danish
lang-name-nl = Dutch
lang-name-et = Estonian
lang-name-fi = Finnish
lang-name-fr = French
lang-name-de = German
lang-name-el = Greek
lang-name-hu = Hungarian
lang-name-id = Indonesian
lang-name-ga = Irish
lang-name-it = Italian
lang-name-ja = Japanese
lang-name-ko = Korean
lang-name-lv = Latvian
lang-name-lt = Lithuanian
lang-name-mt = Maltese
lang-name-pl = Polish
lang-name-pt-BR = Portuguese (Brazil)
lang-name-ro = Romanian
lang-name-ru = Russian
lang-name-sk = Slovak
lang-name-sl = Slovenian
lang-name-es = Spanish
lang-name-sv = Swedish
lang-name-uk = Ukrainian

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Browser language: { $language }. Play the game in this language?
language-offer-yes = Yes
language-offer-no = No
language-offer-never = Do not ask again
detail-benchmark-lowered = Graphics detail lowered to suit this device's frame rate. OPTIONS > GRAPHICS can raise it again.
effect-sunbeams = Sunbeams
    .facts =
        Shafts of sunlight through the gaps of a broken overcast
