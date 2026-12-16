## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Személyzet
crew-name-pilot = Pilóta
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Lövész

## The menu's lines: what the player says

radio-crew-route = Útvonal...
radio-crew-altitude = Magasság...
radio-crew-pattern = Támadási mód...
radio-crew-next-waypoint = Következő útpont
radio-crew-prev-waypoint = Előző útpont
radio-crew-direct-primary = Egyenesen az elsődleges célra
radio-crew-direct-secondary = Egyenesen a másodlagos célra
radio-crew-home = Vigyél haza
radio-crew-orbit = Körözz itt
radio-crew-noe = Vigyél le NOE-ra
radio-crew-low = Menj alacsonyra
radio-crew-medium = Menj közepes magasságra
radio-crew-high = Menj magasra
radio-crew-level = Támadás vízszintes repülésből
radio-crew-dive = Zuhanótámadás
radio-crew-popup = Felugrásos támadás
radio-crew-laydown = Támadás mélyrepülésből
radio-crew-loft = Támadás felhúzásból
radio-crew-abort = Szakítsd meg a támadást
radio-crew-attack-primary = Támadd az elsődleges célt
radio-crew-attack-secondary = Támadd a másodlagos célt
radio-crew-engage-air = Támadd a legközelebbi légi fenyegetést
radio-crew-engage-ground = Támadd a legközelebbi földi fenyegetést
radio-crew-hold-fire = Tüzet szüntess
radio-crew-resume = Folytasd

## The AI pilot's answers and calls

crew-ack-waypoint = Vettem, irány: útpont { $waypoint }
crew-ack-direct-primary = Vettem, egyenesen az elsődleges célra
crew-ack-direct-secondary = Vettem, egyenesen a másodlagos célra
crew-ack-home = Vettem, irány haza
crew-ack-orbit = Vettem, itt körözök
crew-ack-noe = Vettem, leviszem a gépet a föld közelébe
crew-ack-low = Vettem, megyek alacsonyra
crew-ack-medium = Vettem, emelkedem közepes magasságra
crew-ack-high = Vettem, megyek magasra
crew-ack-level = Vettem, támadás vízszintes repülésből
crew-ack-dive = Vettem, zuhanásból támadunk
crew-ack-popup = Vettem, felugrásos támadás
crew-ack-laydown = Vettem, mélyrepülésből oldjuk
crew-ack-loft = Vettem, felhúzásból dobjuk
crew-ack-abort = Vettem, leválok a célról, vissza az útvonalra
crew-ack-resume = Vettem, folytatom
crew-unable-no-point = Nem megy, nincs ilyen pont az útvonalon
crew-unable-no-attack = Nincs folyamatban támadás
crew-say-reached = Útpont { $waypoint }, tovább az útvonalon
crew-say-taking-off = Felszállok
crew-say-landing = Leszálláshoz közelítek
crew-say-run-in = Rárepülök a célra
crew-say-bombs-away = Bombák kioldva
crew-say-shrike-away = Shrike elment
crew-say-again = Nem oldott, még egy kör
crew-say-off-target = Leváltam a célról, vissza az útvonalra
crew-say-target-destroyed = Cél megsemmisítve, vissza az útvonalra
crew-say-engaging = Támadom a banditát
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Rakéta, kitérek balra
crew-say-break-right = Rakéta, kitérek jobbra
crew-say-rolling-in = Rádöntök
crew-say-popping-up = Felugrom
crew-say-pulling-up = Felhúzok

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Vettem, dolgozom az elsődleges célon
crew-ack-attack-secondary = Vettem, dolgozom a másodlagos célon
crew-ack-engage-air = Vettem, bandita { $clock } óra irányban, { $miles } mérföld
crew-ack-engage-ground = Vettem, fenyegetés { $clock } óra irányban, { $miles } mérföld
crew-ack-hold-fire = Nem tüzelek
crew-unable-primary-done = Az elsődleges cél már megvan
crew-unable-secondary-done = A másodlagos cél már megvan
crew-unable-no-bandit = Nincs bandita a képernyőn
crew-unable-no-threat = Nem látok földi fenyegetést
crew-say-designated = Cél megjelölve, { $clock } óra irányban, { $miles } mérföld
crew-say-locked = Befogva, { $clock } óra irányban, { $miles } mérföld
crew-say-primary-destroyed = Elsődleges cél megsemmisítve
crew-say-secondary-destroyed = Másodlagos cél megsemmisítve
crew-say-splash = Splash one
crew-say-threat-destroyed = Cél megsemmisítve
crew-say-good-kill = Szép lelövés
crew-say-good-hits = Jó találatok
wing-say-splash = Splash one, szép lövés, vezér
wing-say-good-hits = Jó találatok, vezér
crew-say-resuming = Folytatom
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Kívül a kardán határán, fordulj balra
crew-say-bandit = Bandita, { $clock } óra irányban, { $miles } mérföld
crew-say-spike = Spike, { $label }, { $clock } óra irányban
crew-say-launch = Indítás, { $clock } óra irányban
crew-say-contact = Kontakt, { $clock } óra irányban, { $miles } mérföld, lekérdezem
crew-say-friendly = Az IFF szerint saját, békén hagyom
