## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Équipage
crew-name-pilot = Pilote
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Tireur

## The menu's lines: what the player says

radio-crew-route = Route...
radio-crew-altitude = Altitude...
radio-crew-pattern = Profil d'attaque...
radio-crew-next-waypoint = Waypoint suivant
radio-crew-prev-waypoint = Waypoint précédent
radio-crew-direct-primary = Direct sur l'objectif principal
radio-crew-direct-secondary = Direct sur l'objectif secondaire
radio-crew-home = Ramène-nous à la base
radio-crew-orbit = Orbite ici
radio-crew-noe = Descends en NOE
radio-crew-low = Passe en basse altitude
radio-crew-medium = Passe en moyenne altitude
radio-crew-high = Passe en haute altitude
radio-crew-level = Attaque en palier
radio-crew-dive = Attaque en piqué
radio-crew-popup = Attaque en pop-up
radio-crew-laydown = Attaque à très basse altitude
radio-crew-loft = Attaque en loft
radio-crew-abort = Annule l'attaque
radio-crew-attack-primary = Attaque l'objectif principal
radio-crew-attack-secondary = Attaque l'objectif secondaire
radio-crew-engage-air = Engage la menace aérienne la plus proche
radio-crew-engage-ground = Engage la menace au sol la plus proche
radio-crew-hold-fire = Halte au feu
radio-crew-resume = Reprends

## The AI pilot's answers and calls

crew-ack-waypoint = Reçu, cap sur le waypoint { $waypoint }
crew-ack-direct-primary = Reçu, direct sur l'objectif principal
crew-ack-direct-secondary = Reçu, direct sur l'objectif secondaire
crew-ack-home = Reçu, on rentre
crew-ack-orbit = Reçu, j'orbite ici
crew-ack-noe = Reçu, on descend au ras du sol
crew-ack-low = Reçu, je descends
crew-ack-medium = Reçu, je monte en moyenne altitude
crew-ack-high = Reçu, je monte
crew-ack-level = Reçu, attaque en palier
crew-ack-dive = Reçu, on y va en piqué
crew-ack-popup = Reçu, attaque en pop-up
crew-ack-laydown = Reçu, passe à très basse altitude
crew-ack-loft = Reçu, on tire en loft
crew-ack-abort = Reçu, on dégage, retour sur la route
crew-ack-resume = Reçu, je reprends
crew-unable-no-point = Négatif, pas de point de ce numéro sur la route
crew-unable-no-attack = Pas d'attaque en cours
crew-say-reached = Waypoint { $waypoint }, on poursuit la route
crew-say-taking-off = Décollage
crew-say-landing = En approche pour l'atterrissage
crew-say-run-in = En passe sur l'objectif
crew-say-bombs-away = Bombes larguées
crew-say-shrike-away = Shrike parti
crew-say-again = Pas de largage, on refait un passage
crew-say-off-target = On dégage, retour sur la route
crew-say-target-destroyed = Cible détruite, retour sur la route
crew-say-engaging = J'engage le bandit
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Missile, je dégage à gauche
crew-say-break-right = Missile, je dégage à droite
crew-say-rolling-in = Je bascule
crew-say-popping-up = Ressource
crew-say-pulling-up = Je cabre

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Reçu, je m'occupe de l'objectif principal
crew-ack-attack-secondary = Reçu, je m'occupe de l'objectif secondaire
crew-ack-engage-air = Reçu, bandit à { $clock } heures, { $miles } nautiques
crew-ack-engage-ground = Reçu, menace à { $clock } heures, { $miles } nautiques
crew-ack-hold-fire = Je retiens le feu
crew-unable-primary-done = L'objectif principal est déjà traité
crew-unable-secondary-done = L'objectif secondaire est déjà traité
crew-unable-no-bandit = Pas de bandit au radar
crew-unable-no-threat = Pas de menace au sol en vue
crew-say-designated = Cible désignée, { $clock } heures, { $miles } nautiques
crew-say-locked = Accroché, { $clock } heures, { $miles } nautiques
crew-say-primary-destroyed = Objectif principal détruit
crew-say-secondary-destroyed = Objectif secondaire détruit
crew-say-splash = Splash one
crew-say-threat-destroyed = Cible détruite
crew-say-good-kill = Abattu, bien joué
crew-say-good-hits = Beaux impacts
wing-say-splash = Splash one, joli tir, leader
wing-say-good-hits = Beaux impacts, leader
crew-say-resuming = Je reprends
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Hors débattement, viens par la gauche
crew-say-bandit = Bandit, { $clock } heures, { $miles } nautiques
crew-say-spike = Spike, { $label }, { $clock } heures
crew-say-launch = Départ missile, { $clock } heures
crew-say-contact = Contact, { $clock } heures, { $miles } nautiques, j'interroge
crew-say-friendly = IFF ami, je le lâche
