## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Bemanning
crew-name-pilot = Vlieger
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Boordschutter

## The menu's lines: what the player says

radio-crew-route = Route...
radio-crew-altitude = Hoogte...
radio-crew-pattern = Aanvalspatroon...
radio-crew-next-waypoint = Volgend waypoint
radio-crew-prev-waypoint = Vorig waypoint
radio-crew-direct-primary = Rechtstreeks naar het primaire doel
radio-crew-direct-secondary = Rechtstreeks naar het secundaire doel
radio-crew-home = Breng ons naar huis
radio-crew-orbit = Cirkel hier
radio-crew-noe = Breng ons omlaag naar NOE
radio-crew-low = Ga laag
radio-crew-medium = Ga naar middelbare hoogte
radio-crew-high = Ga hoog
radio-crew-level = Horizontale aanval
radio-crew-dive = Duikaanval
radio-crew-popup = Pop-up-aanval
radio-crew-laydown = Laydown-aanval
radio-crew-loft = Loft-aanval
radio-crew-abort = Breek de aanval af
radio-crew-attack-primary = Val het primaire doel aan
radio-crew-attack-secondary = Val het secundaire doel aan
radio-crew-engage-air = Val de dichtstbijzijnde luchtdreiging aan
radio-crew-engage-ground = Val de dichtstbijzijnde gronddreiging aan
radio-crew-hold-fire = Niet vuren
radio-crew-resume = Hervatten

## The AI pilot's answers and calls

crew-ack-waypoint = Begrepen, koers naar waypoint { $waypoint }
crew-ack-direct-primary = Begrepen, rechtstreeks naar het primaire doel
crew-ack-direct-secondary = Begrepen, rechtstreeks naar het secundaire doel
crew-ack-home = Begrepen, op weg naar huis
crew-ack-orbit = Begrepen, ik cirkel hier
crew-ack-noe = Begrepen, we gaan vlak over de grond
crew-ack-low = Begrepen, ik ga laag
crew-ack-medium = Begrepen, ik klim naar middelbare hoogte
crew-ack-high = Begrepen, ik ga hoog
crew-ack-level = Begrepen, horizontale aanval
crew-ack-dive = Begrepen, we duiken erop
crew-ack-popup = Begrepen, pop-up-aanval
crew-ack-laydown = Begrepen, lage laydown
crew-ack-loft = Begrepen, we loften hem
crew-ack-abort = Begrepen, weg van het doel, terug naar de route
crew-ack-resume = Begrepen, ik hervat
crew-unable-no-point = Negatief, dat punt staat niet op de route
crew-unable-no-attack = Er loopt geen aanval
crew-say-reached = Waypoint { $waypoint }, verder langs de route
crew-say-taking-off = We stijgen op
crew-say-landing = Aanvliegen voor de landing
crew-say-run-in = Aanloop naar het doel
crew-say-bombs-away = Bommen los
crew-say-shrike-away = Shrike los
crew-say-again = Niet afgeworpen, we komen nog een keer rond
crew-say-off-target = Weg van het doel, terug op de route
crew-say-target-destroyed = Doel vernietigd, terug op de route
crew-say-engaging = Ik val de bandit aan
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Raket, break links
crew-say-break-right = Raket, break rechts
crew-say-rolling-in = Ik rol in
crew-say-popping-up = Pop-up
crew-say-pulling-up = Ik trek op

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Begrepen, ik neem het primaire doel
crew-ack-attack-secondary = Begrepen, ik neem het secundaire doel
crew-ack-engage-air = Begrepen, bandit op { $clock } uur, { $miles } mijl
crew-ack-engage-ground = Begrepen, dreiging op { $clock } uur, { $miles } mijl
crew-ack-hold-fire = Ik vuur niet
crew-unable-primary-done = Het primaire doel is afgehandeld
crew-unable-secondary-done = Het secundaire doel is afgehandeld
crew-unable-no-bandit = Geen bandit op het scherm
crew-unable-no-threat = Geen gronddreiging in zicht
crew-say-designated = Doel aangewezen, { $clock } uur, { $miles } mijl
crew-say-locked = Lock, { $clock } uur, { $miles } mijl
crew-say-primary-destroyed = Primair doel vernietigd
crew-say-secondary-destroyed = Secundair doel vernietigd
crew-say-splash = Splash one
crew-say-threat-destroyed = Doel vernietigd
crew-say-good-kill = Goede kill
crew-say-good-hits = Goede treffers
wing-say-splash = Splash one, mooi schot, lead
wing-say-good-hits = Goede treffers, lead
crew-say-resuming = Ik hervat
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Buiten het richtbereik, draai haar naar links
crew-say-bandit = Bandit, { $clock } uur, { $miles } mijl
crew-say-spike = Spike, { $label }, { $clock } uur
crew-say-launch = Lancering, { $clock } uur
crew-say-contact = Contact, { $clock } uur, { $miles } mijl, ik ondervraag
crew-say-friendly = IFF zegt eigen toestel, ik laat hem los
