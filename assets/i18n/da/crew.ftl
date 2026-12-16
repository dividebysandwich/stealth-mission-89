## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Besætning
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Skytte

## The menu's lines: what the player says

radio-crew-route = Rute...
radio-crew-altitude = Højde...
radio-crew-pattern = Angrebsmønster...
radio-crew-next-waypoint = Næste waypoint
radio-crew-prev-waypoint = Forrige waypoint
radio-crew-direct-primary = Direkte til det primære mål
radio-crew-direct-secondary = Direkte til det sekundære mål
radio-crew-home = Flyv os hjem
radio-crew-orbit = Kredsløb her
radio-crew-noe = Tag os ned i NOE
radio-crew-low = Gå lavt
radio-crew-medium = Gå til mellemhøjde
radio-crew-high = Gå højt
radio-crew-level = Vandret angreb
radio-crew-dive = Dykangreb
radio-crew-popup = Pop-up-angreb
radio-crew-laydown = Laydown-angreb
radio-crew-loft = Loft-angreb
radio-crew-abort = Afbryd angrebet
radio-crew-attack-primary = Angrib det primære mål
radio-crew-attack-secondary = Angrib det sekundære mål
radio-crew-engage-air = Bekæmp nærmeste lufttrussel
radio-crew-engage-ground = Bekæmp nærmeste jordtrussel
radio-crew-hold-fire = Hold inde med ilden
radio-crew-resume = Fortsæt

## The AI pilot's answers and calls

crew-ack-waypoint = Modtaget, styrer mod waypoint { $waypoint }
crew-ack-direct-primary = Modtaget, direkte til det primære mål
crew-ack-direct-secondary = Modtaget, direkte til det sekundære mål
crew-ack-home = Modtaget, sætter kurs hjem
crew-ack-orbit = Modtaget, kredser her
crew-ack-noe = Modtaget, tager os helt ned i terrænet
crew-ack-low = Modtaget, går lavt
crew-ack-medium = Modtaget, stiger til mellemhøjde
crew-ack-high = Modtaget, går højt
crew-ack-level = Modtaget, vandret angreb
crew-ack-dive = Modtaget, vi dykker på det
crew-ack-popup = Modtaget, pop-up-angreb
crew-ack-laydown = Modtaget, laydown i lav højde
crew-ack-loft = Modtaget, vi lofter den
crew-ack-abort = Modtaget, væk fra målet, tilbage på ruten
crew-ack-resume = Modtaget, fortsætter
crew-unable-no-point = Kan ikke, intet sådant punkt på ruten
crew-unable-no-attack = Intet angreb i gang
crew-say-reached = Waypoint { $waypoint }, videre ad ruten
crew-say-taking-off = Starter
crew-say-landing = På vej ind til landing
crew-say-run-in = På vej ind mod målet
crew-say-bombs-away = Bomberne er væk
crew-say-shrike-away = Shrike afsted
crew-say-again = Intet kast, går rundt igen
crew-say-off-target = Væk fra målet, tilbage på ruten
crew-say-target-destroyed = Målet ødelagt, tilbage på ruten
crew-say-engaging = Angriber banditten
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Missil, bryder til venstre
crew-say-break-right = Missil, bryder til højre
crew-say-rolling-in = Ruller ind
crew-say-popping-up = Trækker op til pop-up
crew-say-pulling-up = Trækker op

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Modtaget, arbejder på det primære mål
crew-ack-attack-secondary = Modtaget, arbejder på det sekundære mål
crew-ack-engage-air = Modtaget, bandit klokken { $clock }, { $miles } sømil
crew-ack-engage-ground = Modtaget, trussel klokken { $clock }, { $miles } sømil
crew-ack-hold-fire = Holder inde med ilden
crew-unable-primary-done = Det primære mål er klaret
crew-unable-secondary-done = Det sekundære mål er klaret
crew-unable-no-bandit = Ingen bandit på skærmen
crew-unable-no-threat = Ingen jordtrussel i sigte
crew-say-designated = Mål udpeget, klokken { $clock }, { $miles } sømil
crew-say-locked = Låst, klokken { $clock }, { $miles } sømil
crew-say-primary-destroyed = Primært mål ødelagt
crew-say-secondary-destroyed = Sekundært mål ødelagt
crew-say-splash = Splash one
crew-say-threat-destroyed = Målet ødelagt
crew-say-good-kill = God nedskydning
crew-say-good-hits = Gode træffere
wing-say-splash = Splash one, flot skud, lead
wing-say-good-hits = Gode træffere, lead
crew-say-resuming = Fortsætter
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Uden for gimbalen, drej hende mod venstre
crew-say-bandit = Bandit, klokken { $clock }, { $miles } sømil
crew-say-spike = Spike, { $label }, klokken { $clock }
crew-say-launch = Affyring, klokken { $clock }
crew-say-contact = Kontakt, klokken { $clock }, { $miles } sømil, interrogerer
crew-say-friendly = IFF siger venlig, slipper ham
