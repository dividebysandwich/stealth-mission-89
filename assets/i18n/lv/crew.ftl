## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Apkalpe
crew-name-pilot = Pilots
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Šāvējs

## The menu's lines: what the player says

radio-crew-route = Maršruts...
radio-crew-altitude = Augstums...
radio-crew-pattern = Uzbrukuma veids...
radio-crew-next-waypoint = Nākamais waypoint
radio-crew-prev-waypoint = Iepriekšējais waypoint
radio-crew-direct-primary = Taisni uz galveno mērķi
radio-crew-direct-secondary = Taisni uz papildu mērķi
radio-crew-home = Ved mūs mājās
radio-crew-orbit = Riņķo šeit
radio-crew-noe = Laidies lejā līdz NOE
radio-crew-low = Lido zemu
radio-crew-medium = Ej vidējā augstumā
radio-crew-high = Lido augstu
radio-crew-level = Uzbrukums līmeņlidojumā
radio-crew-dive = Uzbrukums pikējot
radio-crew-popup = Pop-up uzbrukums
radio-crew-laydown = Laydown uzbrukums
radio-crew-loft = Loft uzbrukums
radio-crew-abort = Pārtrauc uzbrukumu
radio-crew-attack-primary = Uzbrūc galvenajam mērķim
radio-crew-attack-secondary = Uzbrūc papildu mērķim
radio-crew-engage-air = Uzbrūc tuvākajam gaisa draudam
radio-crew-engage-ground = Uzbrūc tuvākajam zemes draudam
radio-crew-hold-fire = Nešauj
radio-crew-resume = Turpini

## The AI pilot's answers and calls

crew-ack-waypoint = Sapratu, kurss uz waypoint { $waypoint }
crew-ack-direct-primary = Sapratu, taisni uz galveno mērķi
crew-ack-direct-secondary = Sapratu, taisni uz papildu mērķi
crew-ack-home = Sapratu, lidojam mājās
crew-ack-orbit = Sapratu, riņķoju šeit
crew-ack-noe = Sapratu, laižos pie pašas zemes
crew-ack-low = Sapratu, eju zemu
crew-ack-medium = Sapratu, kāpju vidējā augstumā
crew-ack-high = Sapratu, kāpju augstu
crew-ack-level = Sapratu, uzbrukums līmeņlidojumā
crew-ack-dive = Sapratu, pikēsim uz to
crew-ack-popup = Sapratu, pop-up uzbrukums
crew-ack-laydown = Sapratu, zems laydown
crew-ack-loft = Sapratu, metīsim ar loft
crew-ack-abort = Sapratu, prom no mērķa, atpakaļ maršrutā
crew-ack-resume = Sapratu, turpinu
crew-unable-no-point = Nevaru, tāda punkta maršrutā nav
crew-unable-no-attack = Uzbrukums nenotiek
crew-say-reached = Waypoint { $waypoint }, tālāk pa maršrutu
crew-say-taking-off = Paceļos
crew-say-landing = Tuvojos nosēšanai
crew-say-run-in = Ieeju uz mērķi
crew-say-bombs-away = Bumbas nomestas
crew-say-shrike-away = Shrike palaista
crew-say-again = Nav nomests, eju otrā aplī
crew-say-off-target = Prom no mērķa, atpakaļ maršrutā
crew-say-target-destroyed = Mērķis iznīcināts, atpakaļ maršrutā
crew-say-engaging = Uzbrūku banditam
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Raķete, strauji pa kreisi
crew-say-break-right = Raķete, strauji pa labi
crew-say-rolling-in = Eju pikējumā
crew-say-popping-up = Lecu augšā
crew-say-pulling-up = Velku augšā

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Sapratu, strādāju ar galveno mērķi
crew-ack-attack-secondary = Sapratu, strādāju ar papildu mērķi
crew-ack-engage-air = Sapratu, bandits pulksten { $clock } virzienā, jūdzes: { $miles }
crew-ack-engage-ground = Sapratu, drauds pulksten { $clock } virzienā, jūdzes: { $miles }
crew-ack-hold-fire = Nešauju
crew-unable-primary-done = Galvenais mērķis jau nokārtots
crew-unable-secondary-done = Papildu mērķis jau nokārtots
crew-unable-no-bandit = Ekrānā banditu nav
crew-unable-no-threat = Zemes draudi nav redzami
crew-say-designated = Mērķis iezīmēts, pulksten { $clock } virzienā, jūdzes: { $miles }
crew-say-locked = Notverts, pulksten { $clock } virzienā, jūdzes: { $miles }
crew-say-primary-destroyed = Galvenais mērķis iznīcināts
crew-say-secondary-destroyed = Papildu mērķis iznīcināts
crew-say-splash = Splash one
crew-say-threat-destroyed = Mērķis iznīcināts
crew-say-good-kill = Laba notriekšana
crew-say-good-hits = Labi trāpījumi
wing-say-splash = Splash one, labs šāviens, līder
wing-say-good-hits = Labi trāpījumi, līder
crew-say-resuming = Turpinu
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Ārpus gimbala robežām, griez pa kreisi
crew-say-bandit = Bandits, pulksten { $clock } virzienā, jūdzes: { $miles }
crew-say-spike = Spike, { $label }, pulksten { $clock } virzienā
crew-say-launch = Palaišana, pulksten { $clock } virzienā
crew-say-contact = Kontakts, pulksten { $clock } virzienā, jūdzes: { $miles }, pieprasu IFF
crew-say-friendly = IFF rāda savējo, liec viņu mierā
