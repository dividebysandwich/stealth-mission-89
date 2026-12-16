## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Echipaj
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Tunar

## The menu's lines: what the player says

radio-crew-route = Rută...
radio-crew-altitude = Altitudine...
radio-crew-pattern = Profil de atac...
radio-crew-next-waypoint = Waypointul următor
radio-crew-prev-waypoint = Waypointul anterior
radio-crew-direct-primary = Mergi direct la obiectivul principal
radio-crew-direct-secondary = Mergi direct la obiectivul secundar
radio-crew-home = Du-ne acasă
radio-crew-orbit = Orbitează aici
radio-crew-noe = Coboară-ne la NOE
radio-crew-low = Coboară jos
radio-crew-medium = Treci la altitudine medie
radio-crew-high = Urcă sus
radio-crew-level = Atac din zbor orizontal
radio-crew-dive = Atac în picaj
radio-crew-popup = Atac pop-up
radio-crew-laydown = Atac laydown
radio-crew-loft = Atac loft
radio-crew-abort = Întrerupe atacul
radio-crew-attack-primary = Atacă obiectivul principal
radio-crew-attack-secondary = Atacă obiectivul secundar
radio-crew-engage-air = Atacă cea mai apropiată amenințare aeriană
radio-crew-engage-ground = Atacă cea mai apropiată amenințare de la sol
radio-crew-hold-fire = Nu trage
radio-crew-resume = Reia

## The AI pilot's answers and calls

crew-ack-waypoint = Recepționat, cap spre waypointul { $waypoint }
crew-ack-direct-primary = Recepționat, direct la obiectivul principal
crew-ack-direct-secondary = Recepționat, direct la obiectivul secundar
crew-ack-home = Recepționat, ne întoarcem acasă
crew-ack-orbit = Recepționat, orbitez aici
crew-ack-noe = Recepționat, coborâm la firul ierbii
crew-ack-low = Recepționat, cobor jos
crew-ack-medium = Recepționat, urc la altitudine medie
crew-ack-high = Recepționat, urc sus
crew-ack-level = Recepționat, atac din zbor orizontal
crew-ack-dive = Recepționat, intrăm în picaj pe țintă
crew-ack-popup = Recepționat, atac pop-up
crew-ack-laydown = Recepționat, laydown la joasă înălțime
crew-ack-loft = Recepționat, o lansăm în loft
crew-ack-abort = Recepționat, ies de pe țintă, înapoi pe rută
crew-ack-resume = Recepționat, reiau
crew-unable-no-point = Negativ, nu există acest punct pe rută
crew-unable-no-attack = Niciun atac în desfășurare
crew-say-reached = Waypoint { $waypoint }, continuăm pe rută
crew-say-taking-off = Decolăm
crew-say-landing = Venim la aterizare
crew-say-run-in = Intrăm pe țintă
crew-say-bombs-away = Bombe lansate
crew-say-shrike-away = Shrike lansat
crew-say-again = Fără lansare, mai facem o trecere
crew-say-off-target = Ies de pe țintă, înapoi pe rută
crew-say-target-destroyed = Țintă distrusă, înapoi pe rută
crew-say-engaging = Atac banditul
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Rachetă, degajez stânga
crew-say-break-right = Rachetă, degajez dreapta
crew-say-rolling-in = Intru la atac
crew-say-popping-up = Urc în pop-up
crew-say-pulling-up = Redresez

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Recepționat, lucrez obiectivul principal
crew-ack-attack-secondary = Recepționat, lucrez obiectivul secundar
crew-ack-engage-air = Recepționat, bandit la ora { $clock }, distanță { $miles } mile
crew-ack-engage-ground = Recepționat, amenințare la ora { $clock }, distanță { $miles } mile
crew-ack-hold-fire = Nu trag
crew-unable-primary-done = Obiectivul principal e rezolvat
crew-unable-secondary-done = Obiectivul secundar e rezolvat
crew-unable-no-bandit = Niciun bandit pe ecran
crew-unable-no-threat = Nicio amenințare de la sol la vedere
crew-say-designated = Țintă desemnată, ora { $clock }, distanță { $miles } mile
crew-say-locked = Încadrat, ora { $clock }, distanță { $miles } mile
crew-say-primary-destroyed = Obiectiv principal distrus
crew-say-secondary-destroyed = Obiectiv secundar distrus
crew-say-splash = Splash one
crew-say-threat-destroyed = Țintă distrusă
crew-say-good-kill = Doborâre bună
crew-say-good-hits = Lovituri bune
wing-say-splash = Splash one, frumoasă lovitură, lider
wing-say-good-hits = Lovituri bune, lider
crew-say-resuming = Reiau
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = În afara cardanului, virează spre stânga
crew-say-bandit = Bandit, ora { $clock }, distanță { $miles } mile
crew-say-spike = Spike, { $label }, ora { $clock }
crew-say-launch = Lansare, ora { $clock }
crew-say-contact = Contact, ora { $clock }, distanță { $miles } mile, interoghez
crew-say-friendly = IFF spune prieten, îl las
