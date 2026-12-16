## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Posádka
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Strelec

## The menu's lines: what the player says

radio-crew-route = Trasa...
radio-crew-altitude = Výška...
radio-crew-pattern = Spôsob útoku...
radio-crew-next-waypoint = Ďalší waypoint
radio-crew-prev-waypoint = Predchádzajúci waypoint
radio-crew-direct-primary = Priamo na hlavný cieľ
radio-crew-direct-secondary = Priamo na vedľajší cieľ
radio-crew-home = Vezmi nás domov
radio-crew-orbit = Krúž tu
radio-crew-noe = Zostúp na NOE
radio-crew-low = Choď nízko
radio-crew-medium = Choď do strednej výšky
radio-crew-high = Choď vysoko
radio-crew-level = Útok z vodorovného letu
radio-crew-dive = Strmhlavý útok
radio-crew-popup = Útok s výskokom
radio-crew-laydown = Útok z prízemného letu
radio-crew-loft = Zhoz zo stúpania
radio-crew-abort = Preruš útok
radio-crew-attack-primary = Napadni hlavný cieľ
radio-crew-attack-secondary = Napadni vedľajší cieľ
radio-crew-engage-air = Napadni najbližšiu vzdušnú hrozbu
radio-crew-engage-ground = Napadni najbližšiu pozemnú hrozbu
radio-crew-hold-fire = Zastav paľbu
radio-crew-resume = Pokračuj

## The AI pilot's answers and calls

crew-ack-waypoint = Rozumiem, letím na waypoint { $waypoint }
crew-ack-direct-primary = Rozumiem, priamo na hlavný cieľ
crew-ack-direct-secondary = Rozumiem, priamo na vedľajší cieľ
crew-ack-home = Rozumiem, letíme domov
crew-ack-orbit = Rozumiem, krúžim tu
crew-ack-noe = Rozumiem, idem tesne nad zem
crew-ack-low = Rozumiem, idem nízko
crew-ack-medium = Rozumiem, stúpam do strednej výšky
crew-ack-high = Rozumiem, idem vysoko
crew-ack-level = Rozumiem, útok z vodorovného letu
crew-ack-dive = Rozumiem, ideme strmhlav
crew-ack-popup = Rozumiem, útok s výskokom
crew-ack-laydown = Rozumiem, zhoz z prízemného letu
crew-ack-loft = Rozumiem, zhoz zo stúpania
crew-ack-abort = Rozumiem, preč od cieľa, späť na trasu
crew-ack-resume = Rozumiem, pokračujem
crew-unable-no-point = Nemôžem, taký bod na trase nie je
crew-unable-no-attack = Žiadny útok neprebieha
crew-say-reached = Waypoint { $waypoint }, pokračujem po trase
crew-say-taking-off = Štartujem
crew-say-landing = Idem na pristátie
crew-say-run-in = Nálet na cieľ
crew-say-bombs-away = Bomby preč
crew-say-shrike-away = Shrike preč
crew-say-again = Bez zhozu, idem na ďalší okruh
crew-say-off-target = Preč od cieľa, späť na trasu
crew-say-target-destroyed = Cieľ zničený, späť na trasu
crew-say-engaging = Útočím na banditu
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Raketa, únik vľavo
crew-say-break-right = Raketa, únik vpravo
crew-say-rolling-in = Idem do útoku
crew-say-popping-up = Výskok
crew-say-pulling-up = Priťahujem

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Rozumiem, pracujem na hlavnom cieli
crew-ack-attack-secondary = Rozumiem, pracujem na vedľajšom cieli
crew-ack-engage-air = Rozumiem, bandita na { $clock } hodinách, { $miles } míľ
crew-ack-engage-ground = Rozumiem, hrozba na { $clock } hodinách, { $miles } míľ
crew-ack-hold-fire = Paľbu zastavujem
crew-unable-primary-done = Hlavný cieľ je vybavený
crew-unable-secondary-done = Vedľajší cieľ je vybavený
crew-unable-no-bandit = Žiadny bandita na radare
crew-unable-no-threat = Žiadna pozemná hrozba v dohľade
crew-say-designated = Cieľ označený, { $clock } hodín, { $miles } míľ
crew-say-locked = Zamerané, { $clock } hodín, { $miles } míľ
crew-say-primary-destroyed = Hlavný cieľ zničený
crew-say-secondary-destroyed = Vedľajší cieľ zničený
crew-say-splash = Splash one
crew-say-threat-destroyed = Cieľ zničený
crew-say-good-kill = Dobrý zostrel
crew-say-good-hits = Dobré zásahy
wing-say-splash = Splash one, pekná rana, vedúci
wing-say-good-hits = Dobré zásahy, vedúci
crew-say-resuming = Pokračujem
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Mimo dosahu závesu, stoč to doľava
crew-say-bandit = Bandita, { $clock } hodín, { $miles } míľ
crew-say-spike = Spike, { $label }, { $clock } hodín
crew-say-launch = Odpal, { $clock } hodín
crew-say-contact = Kontakt, { $clock } hodín, { $miles } míľ, dopytujem
crew-say-friendly = IFF hlási vlastného, nechaj ho
