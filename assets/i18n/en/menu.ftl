# The main menu and the single mission screen (src/menu.rs).

## Theaters (stealth_host::theater::THEATERS)

theater-libya = Libya (1986)
    .facts =
        Gulf of Sidra and the Libyan coast
        Era of Operation El Dorado Canyon
        Clear desert skies most days
theater-persian_gulf = Persian Gulf (1984)
    .facts =
        Iran-Iraq Tanker War era
        Over water and coastal desert
        Clearest weather of all theaters
theater-north_cape = North Cape
    .facts =
        Arctic Norway and the Kola Peninsula
        Home of the Soviet Northern Fleet
        Frequent low overcast
theater-central_europe = Central Europe
    .facts =
        NATO vs Warsaw Pact over Germany
        Clear skies only 15% of the time
theater-vietnam = Vietnam
    .facts =
        Hanoi and Haiphong region
        Jungle and mountain terrain
        Thunderstorms in 30% of missions
theater-middle_east = Middle East
    .facts =
        Eastern Mediterranean and the Levant
        Mostly clear skies
theater-desert_storm = Desert Storm
    .facts =
        Kuwait and Iraq, 1991
        The F-117A's real combat debut
        Mostly clear desert skies
theater-cuba = Cuba
    .facts =
        Caribbean island theater
        Sea and land targets
        Tropical: storms in 15% of missions
theater-korea = Korea
    .facts =
        Korean peninsula north of the DMZ
        Mountainous terrain
        Changeable weather, any sky is likely
theater-ukraine = Ukraine (2026)
    .facts =
        Eastern Ukraine, Crimea and southern Russia
        Front line from Kharkiv to Kherson burns
        Open farmland, ruined towns at the front
theater-gulf_of_finland = Gulf of Finland (2027)
    .facts =
        Southern Finland, Estonia and the St Petersburg region
        War breaks out on the Finnish and Estonian borders
        Boreal forest, lakes and a grey northern sea
theater-suwalki = Suwałki Gap (2027)
    .facts =
        Kaliningrad, north-east Poland, Lithuania and western Belarus
        Russian pincers close on the Suwałki Gap
        Lakes, forests and farmland

## Situations (rules of engagement)

roe-0 = Cold War
    .facts =
        Covert peacetime operation
        Staying undetected matters most
        Fewer enemy aircraft on patrol
        Exact rules of engagement are in the briefing
roe-1 = Limited War
    .facts =
        Regional shooting conflict
        Enemy air defenses on alert
        More enemy aircraft than in Cold War
roe-2 = Conventional War
    .facts =
        Full-scale war
        All enemy forces active
        More enemy aircraft than in Cold War

## Mission kinds

kind-strike = Strike
    .facts =
        Destroy, reconnoitre or reach a ground target
        Primary and secondary objective
        Air-to-ground loadout
kind-air = Air to air
    .facts =
        Intercept an enemy aircraft
        Transports, bombers or fighter patrols
        Air-to-air missile loadout
kind-strike-training = Strike training
    .facts =
        Practice strike mission
        Learn weapons and navigation
kind-air-training = Air training
    .facts =
        Practice air-to-air mission
        Learn intercepts and missiles
kind-drone-defense = Drone defense
    .facts =
        Ukraine, Gulf of Finland and Suwałki Gap only
        Stop a wave of Geran attack drones before it hits a city or a nuclear plant
        Then bomb their launch site
kind-cap = Combat air patrol
    .facts =
        Defend an airfield or a place for some minutes against raids of strike aircraft
        No ground target; air-to-air missiles
kind-intercept = Intercept
    .facts =
        Shoot down strike aircraft on their way in, before they reach their target
        No ground target; air-to-air missiles
kind-cas = Close air support
    .facts =
        Destroy a group of tanks round a place, or a column on the move
        For the A-10, the helicopters and any strike jet
quick-patriot = Patriot battery
    .facts =
        Man a Patriot battery's console
        Enemy strike aircraft come at the airfield it guards
quick-gepard = Gepard
    .facts =
        Man a Gepard anti-aircraft gun
        Helicopters, aircraft and attack drones come at the airfield it guards
quick-drones = Drone command center
    .facts =
        Fly reconnaissance, attack and interceptor drones from the front
        Find and destroy the enemy's guns and SAMs nearby

## Opponents

opponents-0 = Green
    .facts =
        Inexperienced enemy crews
        Easiest setting
opponents-1 = Regular
    .facts =
        Average enemy crews
        Default setting
opponents-2 = Veteran
    .facts =
        Skilled enemy crews
        More ships and patrols
opponents-3 = Elite
    .facts =
        Best enemy pilots and SAM crews
        Hardest setting
opponents-free = Free flight
    .facts =
        No enemy forces, only friendly aircraft
        Fly a route over random places, or anywhere you like
section-air-defences = Air defences
air-defences-none = None
    .facts =
        No SAM sites or guns
        Only enemy fighters threaten you
air-defences-low = Light
    .facts =
        About half the SAM sites, older types
        Half the guns
air-defences-normal = Normal
    .facts =
        Set by the situation and opponents
        Default setting
air-defences-high = Heavy
    .facts =
        Every SAM site manned, newer types
        Twice the guns
section-enemy-aircraft = Enemy aircraft
enemy-aircraft-none = None
    .facts =
        No enemy fighters
        An air mission's target still flies
enemy-aircraft-low = Few
    .facts =
        Half the patrols
        Bases scramble twice at most
enemy-aircraft-normal = Normal
    .facts =
        Set by the situation and opponents
        Default setting
enemy-aircraft-high = Many
    .facts =
        A second patrol beside each
        Bases scramble twice as often
section-length = Mission length
length-short = Short
    .facts =
        Targets close to the bases
        Short legs, about half the usual route
length-medium = Medium
    .facts =
        The usual distances
        Standard setting
length-long = Long
    .facts =
        Distant bases and targets
        Long legs, about one and a half times the usual route
section-support = Support
support-none = None
    .facts =
        You fly alone
support-wingman = Wingmen
    .facts =
        1 to 3 AI wingmen in your aircraft type
        Take your radio calls
support-sead = SEAD package
    .facts =
        F-16s take off ahead of you
        HARMs at the SAM sites on your route
support-both = Wingmen + SEAD
    .facts =
        AI wingmen, and F-16s ahead of you
        HARMs at the SAM sites on your route
ff-title = Free Flight
ff-summary = No enemy forces anywhere: only friendly aircraft and units. Fly wherever you like.
ff-objective = Suggested route: { $route }, then back to { $base }.

## Weather

sky-random = Random
    .facts =
        Rolled from the theater's climate
        Changes with each new mission
        Clouds block line of sight for both sides
sky-clear = Clear
    .facts =
        No clouds
        Visibility 40 km
        The classic DOS era sky
sky-scattered = Scattered
    .facts =
        Cumulus 20-45%, base 2500-6000 ft
        Sometimes a thin altostratus high above
        Visibility 30 km
sky-broken = Broken
    .facts =
        Cumulus 45-70%, base 2000-5000 ft
        Often a stratocumulus layer above
        Visibility 25 km
sky-overcast = Overcast
    .facts =
        Stratus 80-100%, base 1500-5000 ft
        A few cumulus fragments below
        Visibility 20 km
sky-storm = Storm
    .facts =
        Cumulonimbus towers up to 40000 ft
        Low stratus and cumulus from 1000 ft
        Visibility 8 km
menu-random-cover = Random cover
    .facts =
        Main cloud layer cover rolled with the weather
        Uncheck to set it yourself
        Main layer: stratus for overcast and storm, cumulus otherwise
menu-cover-slider =
    .facts =
        Share of the sky the main layer covers
        No effect on a clear sky

## Moon

moon-date = Mission date
    .facts =
        The real moon of the briefing date
        Needs the time of day switch (modern)
moon-0 = New moon
    .facts =
        No moonlight: a black night, lights and stars only
        Enemy pilots see you at 2 km
moon-1 = Waxing crescent
    .facts = A thin moon in the evening sky, set before midnight
moon-2 = First quarter
    .facts = Half lit, up in the evening, sets around midnight
moon-3 = Waxing gibbous
    .facts = Bright, up from the afternoon until after midnight
moon-4 = Full moon
    .facts =
        Up all night, high at midnight
        Enemy pilots see you at 4 km
moon-5 = Waning gibbous
    .facts = Bright, rises in the evening, up until the morning
moon-6 = Last quarter
    .facts = Half lit, rises around midnight
moon-7 = Waning crescent
    .facts = A thin moon rising before dawn

## Aircraft

aircraft-f117 =
    .facts =
        Stealth attack aircraft
        Subsonic, 7 g
        As the real one: 2 bays, no gun
aircraft-f117retro =
    .facts =
        The classic game's F-117A
        Classic cockpit, 4 bays, cannon
        Air-to-air missiles, larger radar return
aircraft-f16 =
    .facts =
        Multirole fighter
        Mach 2 class, 9 g, quick roll
        F-16 cockpit with RWR
aircraft-f22 =
    .facts =
        Stealth air superiority fighter
        Mach 2 class, supercruise, 9 g
        Internal weapons bays, thrust vectoring
aircraft-fa18e =
    .facts =
        Multirole fighter, from the carriers
        Mach 1.6, 7.5 g
        Glass cockpit, touchscreen UFC
aircraft-ea18g =
    .facts =
        Electronic attack, from the carriers
        Jams the enemy's radars for the strike
        Two seats: pilot and electronic warfare officer
aircraft-f14 =
    .facts =
        Carrier fleet defence fighter, two crew in tandem
        Mach 1.9, swing wings, Phoenix missiles
        Analog cockpit, the RIO's radar scopes
aircraft-f111 =
    .facts =
        Long-range low-level strike aircraft, two crew side by side
        Mach 2, swing wings, terrain following radar
        Pave Tack pod, analog cockpit with two MFDs
aircraft-f4e =
    .facts =
        Vietnam-era fighter-bomber, pilot and weapon systems officer
        Mach 2.2, M61 cannon under the nose
        Sparrows in four wells under the belly, Sidewinders
aircraft-f15e =
    .facts =
        Dual-role strike fighter, pilot and weapon systems officer
        Mach 2.3, M61 cannon, terrain following radar
        Bombs in rows on its conformal tanks, LANTIRN pods
aircraft-f35c =
    .facts =
        Carrier-based stealth multirole fighter
        Mach 1.6, 7.5 g, the panoramic touchscreen cockpit
        Internal weapons bays, wing pylons for heavy loads
aircraft-rafale =
    .facts =
        Omnirole canard delta fighter
        Mach 1.8, 9 g, 30 mm cannon, terrain following
        Touchscreen cockpit; MICA missiles, Hammer bombs
aircraft-typhoon =
    .facts =
        Agile canard delta fighter
        Mach 2, 9 g, 27 mm cannon, supercruise
        Dot-matrix keys; Meteor and ASRAAM missiles
aircraft-a6 =
    .facts =
        Carrier all-weather attack aircraft, two crew side by side
        Subsonic, 6.5 g, no afterburner
        Analog cockpit: VDI and radar scopes
aircraft-tornado =
    .facts =
        Low-level strike aircraft
        Swing wings sweep with speed
        Modern cockpit, three MFDs
aircraft-a10 =
    .facts =
        Close air support aircraft
        Slow and rugged, 30 mm cannon
        A-10C cockpit, two MFDs
aircraft-av8b =
    .facts =
        V/STOL attack aircraft
        Vectored thrust: hover, land anywhere
        Nozzle lever: R / F, Shift for the stops
aircraft-uh60 =
    .facts =
        Utility helicopter
        Inserts troops: land near the target
        Cyclic and collective
aircraft-ah1z =
    .facts =
        Attack helicopter
        Turret gun, Hellfires, AIM-9
        Gun and Hellfires follow the pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Attack helicopter, two seats
        Turret gun, Hellfires, Stingers
        A second player can fly as gunner
aircraft-mh60r =
    .facts =
        Anti-submarine helicopter, from the carriers
        Sonobuoys, dipping sonar, MAD, Mk 54
        A second player can be the sensor operator

## Sections and groups

section-theater = Theater
section-era = Era
era-native = Theater's own
    .facts =
        Each theater as it was built, in its own year
        Every aircraft and store
era-vietnam = Vietnam era (1960-1975)
    .facts =
        MiG-17s, MiG-21s and SA-2s
        The F-4, A-6 and F-111: no AMRAAM, HARM or stealth
era-cold-war = Cold War (1976-1999)
    .facts =
        MiG-29s, Flankers and the SA-10
        Stealth, the Tornado and the F-16
era-modern = Modern (2000-2030)
    .facts =
        Su-35s, S-400s and Pantsirs
        The F-22, the Super Hornet and NASAMS
era-any-aircraft = Any aircraft
    .facts =
        Fly aircraft and stores of any era
        The enemy and its air defences stay in the era
section-opponents = Opponents
section-situation = Situation
section-mission = Mission
section-moon = Moon
section-start-time = Start time
section-weather = Weather
section-realism = Realism
section-tacview = Tacview
section-mission-summary = Mission summary
section-briefing = Briefing
group-mission = Mission
group-conditions = Conditions
group-vehicle = Vehicle
group-simulation = Simulation

## Options of the mission

menu-start-random = Random
    .facts =
        Rolled with each new mission, as in classic mode
        06:00-08:00 by day or 18:00-20:00 by night
        Uncheck to choose the hour
menu-start-slider =
    .facts =
        Takeoff time
        Night from 18:00 to 06:00
        Kept by NEW MISSION
menu-crash-protection = Crash protection
    .facts =
        Pulls up automatically near the ground (gear up)
        Ground contact and collisions are not fatal
        Off: the ground can always be hit
menu-tacview-real-time = Real-time telemetry
    .facts =
        Sends the flight to Tacview while you fly
        In Tacview: Record > Real-Time Telemetry
        Address 127.0.0.1, port 42674 (--tacview-address)
switch-game = GAME
switch-real = REAL
menu-damage = Damage
    .facts =
        Weapon damage
        Game: classic damage; hits add up but never bring the aircraft down
        Realistic: a missile hit can destroy the aircraft (eject!), damages more systems and often starts a fire, which burns out or blows the aircraft up
        Realistic: damaged control surfaces put the aircraft out of trim or make it oscillate
menu-guidance = Guidance
    .facts =
        Missile guidance
        Classic: missiles flying straight at their target
        Realistic: proportional navigation to the collision point; motors burn out and the missiles glide on, losing speed with every turn (smoke only while the motor burns)
        Realistic: SAMs loft against distant targets; the AIM-120 flies straight for 3 s (pull up to lob it)
menu-ai-flight = AI flight
    .facts =
        AI aircraft
        Classic: the AI's jets fly on rails at a fixed speed and ignore the missiles fired at them
        Realistic: a flight model like yours (thrust, drag, g limits): hard turns and climbs cost them speed
        Realistic: they defend against the missiles they notice: cranking from side to side against distant shots, diving away with flares or chaff from close ones
menu-terrain = Terrain
    .facts =
        Terrain elevation
        Classic: the flat ground of the original game (mountains stay)
        Realistic: rolling hills and higher highlands; ground units, SAM sites and pilots can hide behind them
menu-air-defence = Air defence
    .facts =
        Low-level air defences
        Classic: only the SAM sites and fighters
        Realistic: radar-laid ZSU-23-4 guns (their radar sees you like a SAM's) and S-60 flak batteries guard the airfields and the targets; MANPADS teams in the towns fire SA-14s at what they see
        Flying low over defended places becomes dangerous; bombs and guns destroy the guns

## Main screen

menu-title = STEALTH MISSION 89
menu-subtitle = MISSION PLANNING SYSTEM
menu-single-mission = SINGLE MISSION
    .facts =
        One mission in the theater of your choice
        Choose the options, plan the route and the loadout
menu-career = CAREER
    .facts =
        Pilot records: rank, decorations, sorties
        Tour of duty: 12 sorties in one theater
        What you destroy stays destroyed
menu-campaign = DYNAMIC CAMPAIGN
    .facts =
        Dynamic campaign in real time
        Take the enemy's cities and airfields
        Missions from the live situation
menu-multiplayer = MULTIPLAYER
    .facts = Coop in the dynamic campaign
    .join = Join a server on the public list
    .host = Join a server, or host a campaign and fly in it
menu-reference = REFERENCE
    .facts =
        Every aircraft, vehicle, ship and air defence of both sides
        Turn and zoom their 3D models
ref-helicopters = HELICOPTERS
ref-vehicles = GROUND VEHICLES
ref-ships = SHIPS
ref-missiles = MISSILES
ref-hint = Drag to turn, scroll to zoom
ref-view-external = EXTERNAL VIEW
ref-view-front = FRONT SEAT VIEW
ref-view-back = BACK SEAT VIEW
ref-view-side = SIDE SEAT VIEW
ref-fishing-boat = Armed Fishing Boat
ref-trawler = Trawler
ref-submarine = Submarine
menu-options = OPTIONS
    .facts =
        Game: cockpit, HUD and avionics style, auto trim
        Graphics, sound volumes, key and joystick bindings
        Saved for the next flights
    .short = Game, graphics, sound and controls
menu-download = DOWNLOAD
    .facts =
        The desktop game for Windows, Linux and macOS
        With VR and multiplayer
        Steam Deck and Steam Frame: the Linux AppImage
menu-discord = DISCORD
    .facts =
        Fly together, report bugs and share missions
        Follow development
menu-quit = QUIT
    .facts = Exit to the desktop
menu-quit-confirm = QUIT THE GAME?
    .text = Back to the desktop.
menu-version = VERSION { $version }
menu-new-version = NEW VERSION { $version } AVAILABLE
    .facts = Opens the download page

## Single mission screen

menu-career-sortie = CAREER SORTIE
menu-tour-sortie = { $pilot }  //  TOUR SORTIE { $sortie } OF { $length }
menu-msn = MISSION PLANNING SYSTEM  //  MSN { $seed }
menu-no-targets = No targets left standing for this tour
menu-plan-route = PLAN ROUTE
    .facts =
        The theater map with the enemy radar and SAM coverage
        Add, move and remove navigation points
        Targets and the landing base stay fixed
menu-loadout = LOADOUT
    .facts =
        Choose the stores on each bay or pylon
        Starts with the briefed weapons
menu-generating = GENERATING...
menu-back-records = Back to the pilot records
menu-back-main = Back to the main menu
menu-new-sortie = NEW SORTIE
menu-new-mission = NEW MISSION
    .facts =
        Rolls different objectives
        Keeps all the options and the start time
menu-load = LOAD
    .facts =
        Missions saved in flight (menu: SAVE MISSION)
        Fly on from where they were saved
menu-fly = FLY
    .facts = Take off on the briefed mission
menu-lined-up = START LINED UP
    .facts =
        On: start on the runway, ready for takeoff
        Off: start on the apron and taxi out to the runway; your wingmen taxi behind you
menu-cold-start = COLD START
    .facts =
        On: on the apron everything is off: start the engine, power up the avionics and align the INS
        Off: everything on and aligned
menu-fly-vr = FLY IN VR
    .facts =
        Restarts the game in the VR headset
        Flies this exact mission
    .no-mission = Generate a mission first
    .no-runtime = No OpenXR runtime (Monado, WiVRn, SteamVR) is active
menu-vr-failed = could not start in VR: { $error }

## Mission summary

summary-theater = THEATER
summary-situation = SITUATION
summary-mission = MISSION
summary-opponents = OPPONENTS
summary-time = TIME
summary-weather = WEATHER
summary-fuel = FUEL
summary-night = Night
summary-day = Day
summary-time-value = { $daytime }  dep { $depart }
summary-weather-value = { $sky }  vis { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Armament: { $stores }
summary-intelligence = INTELLIGENCE
aircraft-rah66 =
    .facts =
        Stealth scout helicopter
        Bays: Hellfires or Stingers
        Hard to see on radar, slow or hovering
aircraft-oh58 =
    .facts =
        Armed scout helicopter, nimble
        Pylons: Hellfires, Stingers or .50 cal pods
        Mast-mounted sight, helmet display
aircraft-ch47 =
    .facts =
        Tandem-rotor cargo helicopter
        Slings resupply and logistics loads
        No torque to hold: the rotors cancel
aircraft-c5 =
    .facts =
        Four-engined strategic airlifter
        Flies munitions between the airbases
        Heavy: slow to roll and to rotate
aircraft-ac130 =
    .facts =
        Side-firing gunship
        40 mm and 105 mm guns aimed with the pod
        Orbit left to bring the guns to bear

menu-wind = Wind
wind-random = Random
    .facts =
        Fits the weather: storms blow hardest
        Changes with each new mission
wind-calm = Calm
    .facts =
        0-3 kt
        Smooth air, glassy sea
wind-light = Light
    .facts =
        5-10 kt
        Small waves
wind-moderate = Moderate
    .facts =
        12-18 kt, gusts to 25 kt
        Whitecaps, ships roll a little
wind-strong = Strong
    .facts =
        20-30 kt, gusts to 45 kt
        Turbulence low down, rough sea
wind-gale = Gale
    .facts =
        32-45 kt, gusts to 65 kt
        Severe turbulence, high sea, moving carrier decks
