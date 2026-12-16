## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Besättning
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Skytt

## The menu's lines: what the player says

radio-crew-route = Rutt...
radio-crew-altitude = Höjd...
radio-crew-pattern = Anfallsprofil...
radio-crew-next-waypoint = Nästa waypoint
radio-crew-prev-waypoint = Föregående waypoint
radio-crew-direct-primary = Gå direkt mot primärmålet
radio-crew-direct-secondary = Gå direkt mot sekundärmålet
radio-crew-home = Ta oss hem
radio-crew-orbit = Kretsa här
radio-crew-noe = Ta oss ner till NOE
radio-crew-low = Gå lågt
radio-crew-medium = Gå till medelhöjd
radio-crew-high = Gå högt
radio-crew-level = Planflyktsanfall
radio-crew-dive = Dykanfall
radio-crew-popup = Pop-up-anfall
radio-crew-laydown = Lågfällning
radio-crew-loft = Kastfällning
radio-crew-abort = Avbryt anfallet
radio-crew-attack-primary = Anfall primärmålet
radio-crew-attack-secondary = Anfall sekundärmålet
radio-crew-engage-air = Bekämpa närmaste lufthot
radio-crew-engage-ground = Bekämpa närmaste markhot
radio-crew-hold-fire = Eld upphör
radio-crew-resume = Fortsätt

## The AI pilot's answers and calls

crew-ack-waypoint = Uppfattat, styr mot waypoint { $waypoint }
crew-ack-direct-primary = Uppfattat, direkt mot primärmålet
crew-ack-direct-secondary = Uppfattat, direkt mot sekundärmålet
crew-ack-home = Uppfattat, vi går hem
crew-ack-orbit = Uppfattat, kretsar här
crew-ack-noe = Uppfattat, tar oss ner på lägsta höjd
crew-ack-low = Uppfattat, går lågt
crew-ack-medium = Uppfattat, stiger till medelhöjd
crew-ack-high = Uppfattat, går högt
crew-ack-level = Uppfattat, planflyktsanfall
crew-ack-dive = Uppfattat, vi dyker på det
crew-ack-popup = Uppfattat, pop-up-anfall
crew-ack-laydown = Uppfattat, lågfällning
crew-ack-loft = Uppfattat, vi kastfäller
crew-ack-abort = Uppfattat, lämnar målet, tillbaka på rutten
crew-ack-resume = Uppfattat, fortsätter
crew-unable-no-point = Negativt, ingen sådan punkt på rutten
crew-unable-no-attack = Inget anfall pågår
crew-say-reached = Waypoint { $waypoint }, vidare längs rutten
crew-say-taking-off = Startar
crew-say-landing = På väg in för landning
crew-say-run-in = Anflyger målet
crew-say-bombs-away = Bomberna fällda
crew-say-shrike-away = Shrike iväg
crew-say-again = Ingen fällning, går runt igen
crew-say-off-target = Lämnar målet, tillbaka på rutten
crew-say-target-destroyed = Målet förstört, tillbaka på rutten
crew-say-engaging = Anfaller banditen
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Robot, bryter vänster
crew-say-break-right = Robot, bryter höger
crew-say-rolling-in = Går in
crew-say-popping-up = Drar upp för pop-up
crew-say-pulling-up = Drar upp

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Uppfattat, jobbar på primärmålet
crew-ack-attack-secondary = Uppfattat, jobbar på sekundärmålet
crew-ack-engage-air = Uppfattat, bandit klockan { $clock }, { $miles } miles
crew-ack-engage-ground = Uppfattat, hot klockan { $clock }, { $miles } miles
crew-ack-hold-fire = Håller elden
crew-unable-primary-done = Primärmålet är klart
crew-unable-secondary-done = Sekundärmålet är klart
crew-unable-no-bandit = Ingen bandit på skärmen
crew-unable-no-threat = Inget markhot i sikte
crew-say-designated = Målet utpekat, klockan { $clock }, { $miles } miles
crew-say-locked = Låst, klockan { $clock }, { $miles } miles
crew-say-primary-destroyed = Primärmålet förstört
crew-say-secondary-destroyed = Sekundärmålet förstört
crew-say-splash = Splash one
crew-say-threat-destroyed = Målet förstört
crew-say-good-kill = Bra nedskjutning
crew-say-good-hits = Bra träffar
wing-say-splash = Splash one, snyggt skott, lead
wing-say-good-hits = Bra träffar, lead
crew-say-resuming = Fortsätter
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Utanför gimbalens område, sväng runt åt vänster
crew-say-bandit = Bandit, klockan { $clock }, { $miles } miles
crew-say-spike = Spike, { $label }, klockan { $clock }
crew-say-launch = Avfyrning, klockan { $clock }
crew-say-contact = Kontakt, klockan { $clock }, { $miles } miles, frågar IFF
crew-say-friendly = IFF säger egen, släpp honom
