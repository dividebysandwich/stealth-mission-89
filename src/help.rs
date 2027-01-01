//! `--help` / `-h`: the command line options (the dedicated server has its own, see
//! `dedicated.rs`).

const USAGE: &str = "\
stealth-mission-89 [options]

Without options the game starts in the menu.

Starting
  --mission <seed>             fly a generated mission directly
    --theater-index <n>        its theater by index (default: --theater's, else 3)
    --kind <0..7>              air, strike, air training, strike training, drone defence,
                               combat air patrol, intercept, close air support
                               (default 1)
    --roe <0..2>               cold war .. conventional war (default 1)
    --opponents <0..3>         enemy skill (default 1)
    --free-flight              no enemy at all, a route over random places
    --air-defences <level>     none, low, normal, high: the enemy's SAM sites and guns
    --enemy-aircraft <level>   none, low, normal, high: the enemy's fighters
    --sead                     a SEAD package takes off ahead of the player
    --start-hour <0..23>       takeoff time
    --moon <0..7>              moon phase in eighths (0 new, 4 full; default: the date's)
    --start-base <name>        take off from another airfield
    --apron-start              start on the apron and taxi out (else lined up on the runway)
    --career <pilot>           a tour sortie of that pilot
    --route <file>             a route planned in the menu (JSON)
    --loadout <file>           stores chosen in the menu (JSON)
    --print-mission            print the generated mission's summary
  --theater <id>               fly from the menu's defaults in this theater, skipping the menu:
                               central_europe, cuba, desert_storm, gulf_of_finland, korea, libya,
                               middle_east, north_cape, persian_gulf, suwalki, ukraine, vietnam
  --fly                        fly from the menu's defaults, skipping the menu
    --base <name>              the airfield to start from
    --night                    a night flight
  --load <save>                fly on a single mission saved in flight (its file name in the
                               saves folder of the player's files, without .json)
  --campaign <name>            straight into a saved campaign, or a new one under that name
                               (--theater, --roe, --opponents, --seed, --sky-ratio, --start-hour)
  --vr                         OpenXR headset (without a runtime it runs on the desktop)
  --viewer                     browse the game's 3D models
    --file <name> --model <n>  the model shown first
    --pitch <deg> --yaw <deg> --distance <m>
                               the view of it
    --lights                   with its lights
    --no-label                 without the model label
    --slots <slot=value,...>   state slots held, e.g. 5=1,8=2 (gear down, bay doors open)
  --freecam                    free debug camera
    --at <place>               at a place by name, or primary / secondary (the targets)
    --pos <x,z>                at a ground position in metres
    --alt <m>                  height (default 300)
    --yaw <deg> --look-pitch <deg>
                               view direction (default 0, -15)

Aircraft and rules
  --aircraft f117|f117retro|f16|f22|fa18e|ea18g|f14|a6|f111|f4e|f15e|tornado|a10|av8b|c5|ac130|
             uh60|mh60r|ch47|ah1z|ah64|rah66|oh58
                               the flown aircraft (default f117: the real F-117A's 2 bays, no
                               air-to-air missiles, no carrier operations; f117retro: the
                               classic cockpit, 4 bays, cannon, air-to-air missiles)
  --asw-scenario blockade|convoy|carrier
                               the MH-60R's submarine hunt (default: by the seed)
  --humvee-scenario supply|rescue|ambush
                               the HMMWV's mission (default: the seed's)
  --classic-guidance           DOS era missile guidance instead of the realistic
  --realistic-damage           realistic weapon damage
  --no-crashes                 crash protection: collisions and ground contact are not fatal
  --keep-time-accel            no automatic stop of the time acceleration (detection, weapon release)
  --no-auto-trim               no auto trim (the trim keys still trim)
  --continuous-time            moving sun and moon; moonlight sets the enemy's visual range
  --sun-moon                   without --continuous-time: sun by day, moon and stars by night
  --air-defence                low-level air defences
  --weather <sky>              random, clear, scattered, broken, overcast, storm
                               (default: rolled from the seed), or one kind of sky:
                               blue, cirrus, veil (clear); fair, streets, trade, mackerel,
                               waves, castellanus (scattered); towering, stratocumulus,
                               altocumulus, open-cells (broken); low-stratus, deck,
                               warm-front, rain (overcast); air-mass, squall-line,
                               supercells, embedded (storm)
  --cloud-cover <percent>      coverage of the main cloud layer (default: rolled)
  --wind <strength>            random, calm, light, moderate, strong, gale (default: random)

Cockpit and graphics
  --classic-hud                DOS era low-resolution HUD
  --classic-avionics           DOS era MFD pages
  --classic-flight             DOS era flight model (default for --script runs)
  --modern-flight              the modern flight model also in --script runs
  --modern                     modern rendering (smooth gradients and haze, shading)
  --no-msaa                    no MSAA anti-aliasing
  --shadows                    sun shadows
  --local-lights               cockpit lamps, explosions, flares, missile motors, runway lights
  --no-auto-detail             VR: keep full scenery detail (else it follows the frame rate)
  --clouds <quality>           auto, billboard (flat puffs), polygon (flat shaded faces),
                               low, medium, high (volumetric), ultra (layered: deck, cumulus, storms)
  --effects <list>             atmosphere effects: names on, -name off, all, none
                               (shake, flashes, barrage, cockpit-night, nvg, snow, mist,
                               cloud-shadows, ground-detail, city-lights, glass, water,
                               sunbeams, vapour, night-sky; off by default:
                               polygon-explosions; retro, off by default: vga, scanlines,
                               pixelize, sharp-hud, sharp-cockpit, sharp-gauges, sharp-sky)
  --head-tracking              head/eye tracking through OpenTrack (FreeTrack or UDP 4242)
  --tracking-tilt              keep the forward view's tilt down to the panel while tracking
  --vr-cockpit-scale <percent> cockpit size in VR
  --seat-height <cm>           eye higher (or lower) in the cockpit
  --window-size <WxH>          window size
  --novsync                    uncapped frame rate
  --mfd-display <n>=<monitor>[:<deg>]
                               MFD panel n's screen on that monitor, the picture
                               turned clockwise (OPTIONS > CONTROLS > MFD PANELS)
  --fps-cap <n>                at most n frames a second (OPTIONS > GRAPHICS)
  --no-loading-screen          no loading screen over a flight's start (desktop)
  --loading-screen             the loading screen even with --screenshot or --script
  --kill-cam                   the kill camera on (OPTIONS > GAME)
  --unit-icons                 icons over the units in sight (OPTIONS > GAME)
  --no-hit-feedback            no kill chime, kill list or jolts (OPTIONS > GAME)
  --detail-benchmark           lower the graphics detail to the menu's frame rate (the
                               browser build does this on its first visit)
  --ui-zoom <f>                interface scale (default: fit the window)
  --no-update-check            do not ask the game's site for a newer version (OPTIONS > GAME)

Tacview
  --no-recording               do not record the flights (Tacview ACMI files)
  --tacview                    record them whatever the options say
  --tacview-real-time          send the flight to Tacview while it is flown
  --tacview-address <ip[:port]|port>
                               where it is hosted (default 127.0.0.1:42674; 0.0.0.0 lets
                               another computer join)
  --tacview-password <text>    the password Tacview must give to join
  --export-tacview-terrain <folder>
                               write the theaters' terrain for Tacview and exit: copy it into
                               %APPDATA%\\Tacview (done by itself on Windows with Tacview)

Multiplayer
  --connect <host[:port]>      join a server
  --host                       serve a new campaign (in --theater)
  --name <pilot>               the pilot name (default: the saved one)
  --master <url>               the server list (default https://sm-master.playspoon.com)
  --dedicated                  run a coop server without a window
                               (--dedicated --help lists its options)

Testing and screenshots
  --window-hidden              run without showing a window or making a sound, for tests in the
                               background (at 1920x1080 unless --window-size is given, never
                               fullscreen): --script flies it and --screenshot shows it; the
                               mouse and the keyboard don't reach it
  --script <steps>             replay timed actions, e.g. \"0:ThrottleMax,7:pitch=0.35,14:Gear\"
                               (SaveMission: save the flight as the menu's SAVE MISSION;
                               LoadMission: open the list of saves as its LOAD MISSION)
  --log-flight / --log-sim     print the flight / simulation state
  --readout                    on-screen text readout of the flight state
  --touch                      the touch flight controls (the Android app's), the left
                               mouse button as a finger
  --time-scale <x>             run the game time x times faster
  --diag                       frame time and entity count diagnostics in the log
  --write-relief               with --freecam --theater <id>: save the theater's mountains
                               for the AI (assets/theaters/<id>.relief) and exit
  --write-helipads             with --freecam --theater <id>: save the airfields' helipads,
                               runways and apron spots for the AI (assets/theaters/
                               <id>.helipads, .runways, .parking) and exit
  --write-hills                with --freecam --theater <id>: save where the theater's
                               rolling hills rise (assets/theaters/<id>.hills) and exit
  --menu-video <file>          record the main menu's scenes without the menu (16:9,
                               1920x1080 or --window-size) through ffmpeg and exit
                               (.mp4/.mkv H.264, .webm VP9, name_%05d.png frames)
    --menu-video-seconds <s>   its length (default 30)
    --menu-video-fps <n>       its frame rate (default 30)
  --screenshot <file.png>      save a screenshot and exit (the MFD panels' screens beside it,
                               <file>_mfd1.png)
    --shot-frames <n>          after n frames (default 90)
    --shot-time <s>            after s seconds of flight
    --shots <s,s,..>           several, at these flight times
    --shot-debrief             frames counted from the debrief on
  --head-look <yaw,pitch>      initial cockpit view direction (degrees)
  --start-final <km[,ft[,kt]]> start on final approach (default 3 km, 500 ft, 170 kt)
  --start-target <km[,ft[,kt]]> start in the air south of the primary target, heading at it
  --start-orbit <km[,ft[,kt]]>  start in the air east of the primary target, banked left round it
  --orbit <yaw,pitch>           turn the external views by these degrees at the start
                               (default 8 km, 2000 ft, 350 kt)
  --start-chase <k[,m[,kt]]>   start in the air behind drone k (default 300 m, 250 kt)
  --stage-cam <mode[,dist,height]>
                               staged camera: front, behind, side, high, missile, drone,
                               target (the primary)
  --damage <bits,hits>         start damaged
  --strike <ground|cloud>      a frozen lightning strike early in the flight
  --flak <m>                   a flak burst that far ahead every 1.5 s
  --blast <kind[,m]>           a test blast that far ahead every 20 s: bomb, water, air, kill,
                               crash, shell, vehicle, site, structure, ammo, fuel, ship,
                               industry
  --tod-seed <n>               the palette's time of day fade (0..15)
  --sky-golden <base[,intensity[,warmth]]>, --sky-hours <h>, --sky-phase <0..1>
                               sky test looks
  --debrief-map                open the debrief's flight map at mid-flight
  --export-maps <dir>          write every theater's map picture and exit
  --open-mission, --open-planner, --open-loadout, --open-career, --open-campaign,
  --open-multiplayer, --open-host, --open-keyboard, --open-saves
                               start with that screen or window open
  --open-tools, --open-recordings
                               start with TOOLS or its RECORDINGS open
  --play-recording <file>      play that recording (.acmi)
  --playback-script <s:what[=value],...>
                               done to it that long after it starts: seek=<s>, speed=<x>,
                               pause, next, free, hide, esc, shot=<file.png>, leave,
                               quit
  --open-options <tab>         start with OPTIONS open: game, graphics, sound, controls
  --open-input                 start with the input mapping dialog open
  --open-mfd-panels            start with its MFD PANELS page open
  --open-reference [name]      start with the REFERENCE open, on the unit of that name
  --reference-view <yaw,pitch,zoom>
                               hold its preview at that view (degrees)
  --reference-seat <front|back|side>
                               show that seat's cockpit (--reference-view: its look)
  --open-voices                start with the VOICES dialog open
  --atc-voice, --pilot-voice <voice[:speaker]>
                               the spoken ATC's voices (test runs, which skip the prefs)
  --say <text>                 say it in the ATC voice at the start
  --campaign-tab <tab>         board, map, players, debrief, log
  --campaign-take <n>          take the n-th mission of the board
  --campaign-accept map|loadout
                               open the first mission's briefing on that page
  --campaign-insert            order an insertion against the nearest enemy place
  --convoy-now                 both sides send an armour column at once
  --supply-now                 the enemy sends a supply convoy to each base it supplies by road
  --convoy-speed <m/s>         the columns (and supply convoys) drive this fast
  --map-view <x>,<y>,<scale>   frame the war map at map point x, y (map units per point)
  --fp2-strike [m]             an attack drone at the enemy column's Shilka once it drove m
                               (with --convoy-now)
  --campaign-watch armour|fp2|zsu|nasams|supply|supply-road|facility|ks19|firecan|hawk|m163|chaparral
                               watch a tank on the move, the attack drone, the column's Shilka,
                               a friendly NASAMS launcher, an enemy strategic facility, an
                               enemy KS-19 or its Fire Can radar, a friendly I-Hawk launcher,
                               M163 or Chaparral (eras)
  --campaign-watch facility=<kind>
                               an enemy dronefactory, tankfactory, headquarters, ammodepot,
                               powerplant or fueldepot
  --campaign-watch sam[=<i>]   watch the first enemy SAM site (or world object i)
  --watch-orbit <yaw>,<pitch>,<m>
                               the watching camera's place (radians from behind, above)
  --watch-ir                   the watching window starts in infrared
  --campaign-watch             watch the first friendly aircraft
  --campaign-ai-now            the AI flies the boards' missions at once (not 5 minutes after)
  --campaign-take-control [s]  take over the first friendly AI aircraft up s seconds (60)
  --campaign-leave [s]         leave the aircraft to the AI s seconds into the sortie (20)
  --campaign-tomahawk [n|panel]
                               order n (2) Tomahawks at the first target the campaign offers
                               (a theater with a carrier group, from 1983 on), or open the
                               MISSIONS pane's order with it picked
  --campaign-designate gepard|patriot|nasams|drones|chaparral[+built]
                               designate a new air defence site near the parked base (and
                               fast-track it)
  --campaign-drones [front [n]] put (n) drone command centers near the front, man one
  --campaign-man <n>|drone|nasams
                               man the n-th friendly console, or a free drone center (NASAMS)
  --campaign-geran <n> [km]    an enemy Geran-2 raid km (2) ahead of the first interceptor up
  --drone-launch stork|fp2|int|x12[,...]
                               at it, launch drones at the nearest enemy air defence (a
                               hunter towards the nearest enemy aircraft)
  --drone-manual               flown by hand
  --drone-forward              its forward-looking camera
  --drone-flir                 its camera in FLIR (thermal)

  -h, --help                   this list
";

/// Prints the options and exits when the command line asks for them.
pub fn run_if_asked() {
    if std::env::args().skip(1).any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        std::process::exit(0);
    }
}
