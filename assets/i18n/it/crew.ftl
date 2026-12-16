## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Equipaggio
crew-name-pilot = Pilota
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Mitragliere

## The menu's lines: what the player says

radio-crew-route = Rotta...
radio-crew-altitude = Quota...
radio-crew-pattern = Profilo d'attacco...
radio-crew-next-waypoint = Waypoint successivo
radio-crew-prev-waypoint = Waypoint precedente
radio-crew-direct-primary = Diretto al primario
radio-crew-direct-secondary = Diretto al secondario
radio-crew-home = Riportaci a casa
radio-crew-orbit = Orbita qui
radio-crew-noe = Portaci giù in NOE
radio-crew-low = Scendi a bassa quota
radio-crew-medium = Vai a media quota
radio-crew-high = Sali ad alta quota
radio-crew-level = Attacco in volo livellato
radio-crew-dive = Attacco in picchiata
radio-crew-popup = Attacco pop-up
radio-crew-laydown = Attacco laydown
radio-crew-loft = Attacco loft
radio-crew-abort = Interrompi l'attacco
radio-crew-attack-primary = Attacca il primario
radio-crew-attack-secondary = Attacca il secondario
radio-crew-engage-air = Ingaggia la minaccia aerea più vicina
radio-crew-engage-ground = Ingaggia la minaccia a terra più vicina
radio-crew-hold-fire = Non sparare
radio-crew-resume = Riprendi

## The AI pilot's answers and calls

crew-ack-waypoint = Ricevuto, dirigo al waypoint { $waypoint }
crew-ack-direct-primary = Ricevuto, diretto al primario
crew-ack-direct-secondary = Ricevuto, diretto al secondario
crew-ack-home = Ricevuto, si torna a casa
crew-ack-orbit = Ricevuto, orbito qui
crew-ack-noe = Ricevuto, scendiamo raso terra
crew-ack-low = Ricevuto, scendo a bassa quota
crew-ack-medium = Ricevuto, salgo a media quota
crew-ack-high = Ricevuto, salgo ad alta quota
crew-ack-level = Ricevuto, attacco livellato
crew-ack-dive = Ricevuto, lo prendiamo in picchiata
crew-ack-popup = Ricevuto, attacco pop-up
crew-ack-laydown = Ricevuto, laydown a bassa quota
crew-ack-loft = Ricevuto, sgancio in loft
crew-ack-abort = Ricevuto, via dal bersaglio, torno sulla rotta
crew-ack-resume = Ricevuto, riprendo
crew-unable-no-point = Negativo, quel punto non è sulla rotta
crew-unable-no-attack = Nessun attacco in corso
crew-say-reached = Waypoint { $waypoint }, proseguo sulla rotta
crew-say-taking-off = Decollo
crew-say-landing = In avvicinamento per l'atterraggio
crew-say-run-in = In corsa sul bersaglio
crew-say-bombs-away = Bombe sganciate
crew-say-shrike-away = Shrike lanciato
crew-say-again = Niente sgancio, rifaccio il giro
crew-say-off-target = Via dal bersaglio, torno sulla rotta
crew-say-target-destroyed = Bersaglio distrutto, torno sulla rotta
crew-say-engaging = Ingaggio il bandit
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Missile, break a sinistra
crew-say-break-right = Missile, break a destra
crew-say-rolling-in = Entro in picchiata
crew-say-popping-up = Pop-up
crew-say-pulling-up = Richiamo

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Ricevuto, lavoro il primario
crew-ack-attack-secondary = Ricevuto, lavoro il secondario
crew-ack-engage-air = Ricevuto, bandit a ore { $clock }, { $miles } miglia
crew-ack-engage-ground = Ricevuto, minaccia a ore { $clock }, { $miles } miglia
crew-ack-hold-fire = Non sparo
crew-unable-primary-done = Il primario è già fatto
crew-unable-secondary-done = Il secondario è già fatto
crew-unable-no-bandit = Nessun bandit sullo schermo
crew-unable-no-threat = Nessuna minaccia a terra in vista
crew-say-designated = Bersaglio designato, a ore { $clock }, { $miles } miglia
crew-say-locked = Agganciato, a ore { $clock }, { $miles } miglia
crew-say-primary-destroyed = Primario distrutto
crew-say-secondary-destroyed = Secondario distrutto
crew-say-splash = Splash one
crew-say-threat-destroyed = Bersaglio distrutto
crew-say-good-kill = Buon abbattimento
crew-say-good-hits = Buoni impatti
wing-say-splash = Splash one, bel colpo, leader
wing-say-good-hits = Buoni impatti, leader
crew-say-resuming = Riprendo
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Fuori dal gimbal, vira a sinistra
crew-say-bandit = Bandit, a ore { $clock }, { $miles } miglia
crew-say-spike = Spike, { $label }, a ore { $clock }
crew-say-launch = Lancio, a ore { $clock }
crew-say-contact = Contatto, a ore { $clock }, { $miles } miglia, interrogo
crew-say-friendly = L'IFF dice amico, lascialo
