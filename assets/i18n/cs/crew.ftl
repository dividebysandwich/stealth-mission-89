## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Posádka
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Střelec

## The menu's lines: what the player says

radio-crew-route = Trasa...
radio-crew-altitude = Výška...
radio-crew-pattern = Způsob útoku...
radio-crew-next-waypoint = Další waypoint
radio-crew-prev-waypoint = Předchozí waypoint
radio-crew-direct-primary = Přímo na hlavní cíl
radio-crew-direct-secondary = Přímo na vedlejší cíl
radio-crew-home = Vezmi nás domů
radio-crew-orbit = Kruž tady
radio-crew-noe = Vezmi nás dolů na NOE
radio-crew-low = Jdi nízko
radio-crew-medium = Jdi do střední výšky
radio-crew-high = Jdi vysoko
radio-crew-level = Útok z vodorovného letu
radio-crew-dive = Útok střemhlav
radio-crew-popup = Útok pop-up
radio-crew-laydown = Útok laydown
radio-crew-loft = Útok loft
radio-crew-abort = Přeruš útok
radio-crew-attack-primary = Zaútoč na hlavní cíl
radio-crew-attack-secondary = Zaútoč na vedlejší cíl
radio-crew-engage-air = Napadni nejbližší vzdušnou hrozbu
radio-crew-engage-ground = Napadni nejbližší pozemní hrozbu
radio-crew-hold-fire = Zastav palbu
radio-crew-resume = Pokračuj

## The AI pilot's answers and calls

crew-ack-waypoint = Rozumím, mířím na waypoint { $waypoint }
crew-ack-direct-primary = Rozumím, přímo na hlavní cíl
crew-ack-direct-secondary = Rozumím, přímo na vedlejší cíl
crew-ack-home = Rozumím, mířím domů
crew-ack-orbit = Rozumím, kroužím tady
crew-ack-noe = Rozumím, jdeme dolů těsně nad terén
crew-ack-low = Rozumím, jdu nízko
crew-ack-medium = Rozumím, stoupám do střední výšky
crew-ack-high = Rozumím, jdu vysoko
crew-ack-level = Rozumím, útok z vodorovného letu
crew-ack-dive = Rozumím, půjdeme na něj střemhlav
crew-ack-popup = Rozumím, útok pop-up
crew-ack-laydown = Rozumím, laydown z malé výšky
crew-ack-loft = Rozumím, hodíme to loftem
crew-ack-abort = Rozumím, odpoutávám se od cíle, zpět na trasu
crew-ack-resume = Rozumím, pokračuji
crew-unable-no-point = Nemohu, takový bod na trase není
crew-unable-no-attack = Žádný útok neprobíhá
crew-say-reached = Waypoint { $waypoint }, pokračuji po trase
crew-say-taking-off = Startuji
crew-say-landing = Přibližuji se na přistání
crew-say-run-in = Nalétávám na cíl
crew-say-bombs-away = Bomby odhozeny
crew-say-shrike-away = Shrike odpálen
crew-say-again = Bez odhozu, jdu na další okruh
crew-say-off-target = Pryč od cíle, zpět na trasu
crew-say-target-destroyed = Cíl zničen, zpět na trasu
crew-say-engaging = Útočím na bandita
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Raketa, uhýbám doleva
crew-say-break-right = Raketa, uhýbám doprava
crew-say-rolling-in = Jdu do útoku
crew-say-popping-up = Stoupám na pop-up
crew-say-pulling-up = Vybírám

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Rozumím, pracuji na hlavním cíli
crew-ack-attack-secondary = Rozumím, pracuji na vedlejším cíli
crew-ack-engage-air = Rozumím, bandit na { $clock }. hodině, { $miles } mil
crew-ack-engage-ground = Rozumím, hrozba na { $clock }. hodině, { $miles } mil
crew-ack-hold-fire = Zastavuji palbu
crew-unable-primary-done = Hlavní cíl je vyřízený
crew-unable-secondary-done = Vedlejší cíl je vyřízený
crew-unable-no-bandit = Žádný bandit na obrazovce
crew-unable-no-threat = Žádná pozemní hrozba v dohledu
crew-say-designated = Cíl označen, { $clock }. hodina, { $miles } mil
crew-say-locked = Zaměřeno, { $clock }. hodina, { $miles } mil
crew-say-primary-destroyed = Hlavní cíl zničen
crew-say-secondary-destroyed = Vedlejší cíl zničen
crew-say-splash = Splash one
crew-say-threat-destroyed = Cíl zničen
crew-say-good-kill = Dobrý sestřel
crew-say-good-hits = Dobré zásahy
wing-say-splash = Splash one, pěkná rána, vedoucí
wing-say-good-hits = Dobré zásahy, vedoucí
crew-say-resuming = Pokračuji
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Mimo rozsah závěsu, stoč ji doleva
crew-say-bandit = Bandit, { $clock }. hodina, { $miles } mil
crew-say-spike = Spike, { $label }, { $clock }. hodina
crew-say-launch = Odpal, { $clock }. hodina
crew-say-contact = Kontakt, { $clock }. hodina, { $miles } mil, dotazuji
crew-say-friendly = IFF hlásí vlastního, nechávám ho
