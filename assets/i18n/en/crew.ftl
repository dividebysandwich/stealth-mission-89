## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Crew
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Gunner

## The menu's lines: what the player says

radio-crew-route = Route...
radio-crew-altitude = Altitude...
radio-crew-pattern = Attack pattern...
radio-crew-next-waypoint = Next waypoint
radio-crew-prev-waypoint = Previous waypoint
radio-crew-direct-primary = Go direct to the primary
radio-crew-direct-secondary = Go direct to the secondary
radio-crew-home = Take us home
radio-crew-orbit = Orbit here
radio-crew-noe = Take us down to NOE
radio-crew-low = Go low
radio-crew-medium = Go to medium altitude
radio-crew-high = Go high
radio-crew-level = Level attack
radio-crew-dive = Dive attack
radio-crew-popup = Pop-up attack
radio-crew-laydown = Laydown attack
radio-crew-loft = Loft attack
radio-crew-abort = Abort the attack
radio-crew-attack-primary = Attack the primary
radio-crew-attack-secondary = Attack the secondary
radio-crew-engage-air = Engage the nearest air threat
radio-crew-engage-ground = Engage the nearest ground threat
radio-crew-hold-fire = Hold fire
radio-crew-resume = Resume

## The AI pilot's answers and calls

crew-ack-waypoint = Copy, steering to waypoint { $waypoint }
crew-ack-direct-primary = Copy, direct to the primary
crew-ack-direct-secondary = Copy, direct to the secondary
crew-ack-home = Copy, heading home
crew-ack-orbit = Copy, orbiting here
crew-ack-noe = Copy, taking us down on the deck
crew-ack-low = Copy, going low
crew-ack-medium = Copy, climbing to medium altitude
crew-ack-high = Copy, going high
crew-ack-level = Copy, level attack
crew-ack-dive = Copy, we'll dive on it
crew-ack-popup = Copy, pop-up attack
crew-ack-laydown = Copy, low laydown
crew-ack-loft = Copy, we'll loft it
crew-ack-abort = Copy, off target, back to the route
crew-ack-resume = Copy, resuming
crew-unable-no-point = Unable, no such point on the route
crew-unable-no-attack = No attack running
crew-say-reached = Waypoint { $waypoint }, on along the route
crew-say-taking-off = Taking off
crew-say-landing = Inbound to land
crew-say-run-in = Running in on the target
crew-say-bombs-away = Bombs away
crew-say-shrike-away = Shrike away
crew-say-again = No drop, coming round again
crew-say-off-target = Off target, back on the route
crew-say-target-destroyed = Target destroyed, back on the route
crew-say-engaging = Engaging the bandit
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Missile, breaking left
crew-say-break-right = Missile, breaking right
crew-say-rolling-in = Rolling in
crew-say-popping-up = Popping up
crew-say-pulling-up = Pulling up

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Copy, working the primary
crew-ack-attack-secondary = Copy, working the secondary
crew-ack-engage-air = Copy, bandit at { $clock } o'clock, { $miles } miles
crew-ack-engage-ground = Copy, threat at { $clock } o'clock, { $miles } miles
crew-ack-hold-fire = Holding fire
crew-unable-primary-done = The primary is done
crew-unable-secondary-done = The secondary is done
crew-unable-no-bandit = No bandit on the scope
crew-unable-no-threat = No ground threat in sight
crew-say-designated = Target designated, { $clock } o'clock, { $miles } miles
crew-say-locked = Locked, { $clock } o'clock, { $miles } miles
crew-say-primary-destroyed = Primary destroyed
crew-say-secondary-destroyed = Secondary destroyed
crew-say-splash = Splash one
crew-say-threat-destroyed = Target destroyed
crew-say-good-kill = Good kill
crew-say-good-hits = Good hits
wing-say-splash = Splash one, nice shot, lead
wing-say-good-hits = Good hits, lead
crew-say-resuming = Resuming
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Out of the gimbal, bring her round to the left
crew-say-bandit = Bandit, { $clock } o'clock, { $miles } miles
crew-say-spike = Spike, { $label }, { $clock } o'clock
crew-say-launch = Launch, { $clock } o'clock
crew-say-contact = Contact, { $clock } o'clock, { $miles } miles, interrogating
crew-say-friendly = IFF says friendly, off him
