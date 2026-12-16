## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Posadka
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Strelec

## The menu's lines: what the player says

radio-crew-route = Pot...
radio-crew-altitude = Višina...
radio-crew-pattern = Način napada...
radio-crew-next-waypoint = Naslednji waypoint
radio-crew-prev-waypoint = Prejšnji waypoint
radio-crew-direct-primary = Naravnost na glavni cilj
radio-crew-direct-secondary = Naravnost na drugotni cilj
radio-crew-home = Pelji naju domov
radio-crew-orbit = Kroži tukaj
radio-crew-noe = Spusti se na NOE
radio-crew-low = Pojdi nizko
radio-crew-medium = Pojdi na srednjo višino
radio-crew-high = Pojdi visoko
radio-crew-level = Napad iz vodoravnega leta
radio-crew-dive = Strmoglavi napad
radio-crew-popup = Napad s poskokom
radio-crew-laydown = Napad iz nizkega preleta
radio-crew-loft = Odmet v vzpenjanju
radio-crew-abort = Prekini napad
radio-crew-attack-primary = Napadi glavni cilj
radio-crew-attack-secondary = Napadi drugotni cilj
radio-crew-engage-air = Napadi najbližjo grožnjo v zraku
radio-crew-engage-ground = Napadi najbližjo grožnjo na tleh
radio-crew-hold-fire = Ne streljaj
radio-crew-resume = Nadaljuj

## The AI pilot's answers and calls

crew-ack-waypoint = Razumem, letim na waypoint { $waypoint }
crew-ack-direct-primary = Razumem, naravnost na glavni cilj
crew-ack-direct-secondary = Razumem, naravnost na drugotni cilj
crew-ack-home = Razumem, letiva domov
crew-ack-orbit = Razumem, krožim tukaj
crew-ack-noe = Razumem, grem tik nad tla
crew-ack-low = Razumem, grem nizko
crew-ack-medium = Razumem, vzpenjam se na srednjo višino
crew-ack-high = Razumem, grem visoko
crew-ack-level = Razumem, napad iz vodoravnega leta
crew-ack-dive = Razumem, greva strmoglavo
crew-ack-popup = Razumem, napad s poskokom
crew-ack-laydown = Razumem, odmet iz nizkega preleta
crew-ack-loft = Razumem, odmet v vzpenjanju
crew-ack-abort = Razumem, stran od cilja, nazaj na pot
crew-ack-resume = Razumem, nadaljujem
crew-unable-no-point = Ne morem, te točke ni na poti
crew-unable-no-attack = Noben napad ne poteka
crew-say-reached = Waypoint { $waypoint }, naprej po poti
crew-say-taking-off = Vzletam
crew-say-landing = Prihajam na pristanek
crew-say-run-in = Nalet na cilj
crew-say-bombs-away = Bombe odvržene
crew-say-shrike-away = Shrike izstreljen
crew-say-again = Brez odmeta, grem še en krog
crew-say-off-target = Stran od cilja, nazaj na pot
crew-say-target-destroyed = Cilj uničen, nazaj na pot
crew-say-engaging = Napadam bandita
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Raketa, umik levo
crew-say-break-right = Raketa, umik desno
crew-say-rolling-in = Grem v napad
crew-say-popping-up = Poskok
crew-say-pulling-up = Vlečem gor

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Razumem, delam na glavnem cilju
crew-ack-attack-secondary = Razumem, delam na drugotnem cilju
crew-ack-engage-air = Razumem, bandit na { $clock }. uri, { $miles } milj
crew-ack-engage-ground = Razumem, grožnja na { $clock }. uri, { $miles } milj
crew-ack-hold-fire = Ne streljam
crew-unable-primary-done = Glavni cilj je opravljen
crew-unable-secondary-done = Drugotni cilj je opravljen
crew-unable-no-bandit = Na radarju ni bandita
crew-unable-no-threat = Na tleh ni videti grožnje
crew-say-designated = Cilj označen, na { $clock }. uri, { $miles } milj
crew-say-locked = Zaklenjen, na { $clock }. uri, { $miles } milj
crew-say-primary-destroyed = Glavni cilj uničen
crew-say-secondary-destroyed = Drugotni cilj uničen
crew-say-splash = Splash one
crew-say-threat-destroyed = Cilj uničen
crew-say-good-kill = Dober sestrel
crew-say-good-hits = Dobri zadetki
wing-say-splash = Splash one, lep strel, vodja
wing-say-good-hits = Dobri zadetki, vodja
crew-say-resuming = Nadaljujem
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Zunaj dosega kardana, zavij levo
crew-say-bandit = Bandit, na { $clock }. uri, { $miles } milj
crew-say-spike = Spike, { $label }, na { $clock }. uri
crew-say-launch = Izstrelitev, na { $clock }. uri
crew-say-contact = Kontakt, na { $clock }. uri, { $miles } milj, poizvedujem
crew-say-friendly = IFF pravi, da je naš, pusti ga
