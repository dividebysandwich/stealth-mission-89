## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Posada
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Strijelac

## The menu's lines: what the player says

radio-crew-route = Ruta...
radio-crew-altitude = Visina...
radio-crew-pattern = Način napada...
radio-crew-next-waypoint = Sljedeći waypoint
radio-crew-prev-waypoint = Prethodni waypoint
radio-crew-direct-primary = Izravno na glavni cilj
radio-crew-direct-secondary = Izravno na sporedni cilj
radio-crew-home = Vodi nas kući
radio-crew-orbit = Kruži ovdje
radio-crew-noe = Spusti nas na NOE
radio-crew-low = Idi nisko
radio-crew-medium = Idi na srednju visinu
radio-crew-high = Idi visoko
radio-crew-level = Napad iz horizontalnog leta
radio-crew-dive = Napad iz obrušavanja
radio-crew-popup = Napad sa skokom
radio-crew-laydown = Napad iz brišućeg leta
radio-crew-loft = Napad iz propinjanja
radio-crew-abort = Prekini napad
radio-crew-attack-primary = Napadni glavni cilj
radio-crew-attack-secondary = Napadni sporedni cilj
radio-crew-engage-air = Napadni najbližu prijetnju u zraku
radio-crew-engage-ground = Napadni najbližu prijetnju na zemlji
radio-crew-hold-fire = Ne otvaraj vatru
radio-crew-resume = Nastavi

## The AI pilot's answers and calls

crew-ack-waypoint = Primljeno, kurs na waypoint { $waypoint }
crew-ack-direct-primary = Primljeno, izravno na glavni cilj
crew-ack-direct-secondary = Primljeno, izravno na sporedni cilj
crew-ack-home = Primljeno, idemo kući
crew-ack-orbit = Primljeno, kružim ovdje
crew-ack-noe = Primljeno, spuštam nas tik nad zemlju
crew-ack-low = Primljeno, idem nisko
crew-ack-medium = Primljeno, penjem na srednju visinu
crew-ack-high = Primljeno, idem visoko
crew-ack-level = Primljeno, napad iz horizontalnog leta
crew-ack-dive = Primljeno, obrušavamo se na njega
crew-ack-popup = Primljeno, napad sa skokom
crew-ack-laydown = Primljeno, nisko preko cilja
crew-ack-loft = Primljeno, bacamo iz propinjanja
crew-ack-abort = Primljeno, odvajam se od cilja, natrag na rutu
crew-ack-resume = Primljeno, nastavljam
crew-unable-no-point = Ne mogu, nema te točke na ruti
crew-unable-no-attack = Nema napada u tijeku
crew-say-reached = Waypoint { $waypoint }, dalje po ruti
crew-say-taking-off = Polijećem
crew-say-landing = Prilazim na slijetanje
crew-say-run-in = Nalet na cilj
crew-say-bombs-away = Bombe odbačene
crew-say-shrike-away = Shrike lansiran
crew-say-again = Nije odbačeno, idem u novi krug
crew-say-off-target = Odvajam se od cilja, natrag na rutu
crew-say-target-destroyed = Cilj uništen, natrag na rutu
crew-say-engaging = Napadam bandita
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Raketa, oštro ulijevo
crew-say-break-right = Raketa, oštro udesno
crew-say-rolling-in = Ulazim u napad
crew-say-popping-up = Iskačem
crew-say-pulling-up = Izvlačim

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Primljeno, radim glavni cilj
crew-ack-attack-secondary = Primljeno, radim sporedni cilj
crew-ack-engage-air = Primljeno, bandit na { $clock } sati, { $miles } milja
crew-ack-engage-ground = Primljeno, prijetnja na { $clock } sati, { $miles } milja
crew-ack-hold-fire = Ne otvaram vatru
crew-unable-primary-done = Glavni cilj je riješen
crew-unable-secondary-done = Sporedni cilj je riješen
crew-unable-no-bandit = Nema bandita na ekranu
crew-unable-no-threat = Nema prijetnje na zemlji na vidiku
crew-say-designated = Cilj označen, na { $clock } sati, { $miles } milja
crew-say-locked = Zahvaćen, na { $clock } sati, { $miles } milja
crew-say-primary-destroyed = Glavni cilj uništen
crew-say-secondary-destroyed = Sporedni cilj uništen
crew-say-splash = Splash one
crew-say-threat-destroyed = Cilj uništen
crew-say-good-kill = Dobro obaranje
crew-say-good-hits = Dobri pogoci
wing-say-splash = Splash one, lijep pogodak, vođo
wing-say-good-hits = Dobri pogoci, vođo
crew-say-resuming = Nastavljam
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Izvan kuta kardana, okreni ulijevo
crew-say-bandit = Bandit, na { $clock } sati, { $miles } milja
crew-say-spike = Spike, { $label }, na { $clock } sati
crew-say-launch = Lansiranje, na { $clock } sati
crew-say-contact = Kontakt, na { $clock } sati, { $miles } milja, ispitujem
crew-say-friendly = IFF kaže naš, puštam ga
