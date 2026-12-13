# L'écran des opérations de la campagne (src/campaign/ops.rs).

ops-thunderstorms = ORAGES
ops-wx-short = MÉTÉO { $now }, { $next } À { $at }
ops-wx-line = { $weather } Passage à { $next } à { $at }.
ops-clock = JOUR { $day }  { $time }
ops-landed-at = POSÉ À { $base }
ops-ground-crew = L'équipe au sol est prête
ops-rearm = RÉARMER ET RAVITAILLER
ops-end-sortie = TERMINER LA SORTIE
ops-on-server = SUR { $server }
ops-serving = SERVEUR
ops-tab-missions = MISSIONS
ops-tab-map = CARTE DE GUERRE
ops-tab-flights = VOLS
ops-tab-air-defence = DÉFENSE AÉRIENNE
ops-tab-forces = FORCES
ops-tab-players = JOUEURS
ops-tab-debrief = DÉBRIEFING
ops-tab-log = JOURNAL
ops-tab-chat = CHAT
ops-top-campaign = CAMPAGNE
ops-view-war = GUERRE
ops-view-ground = SOL
ops-view-weather = MÉTÉO
ops-bar-missions = Missions au tableau : { $count }
ops-bar-hint = Cliquez un repère d'objectif ou MISSIONS pour en choisir une, une unité pour la suivre en direct
ops-filter-all = TOUTES
ops-filter-attack = ATTAQUE
ops-filter-support = SOUTIEN
ops-watch = OBSERVER
ops-blue = BLEU { $count }
ops-red = ROUGE { $count }
ops-war-over = La guerre est finie
ops-running = Simulation de la guerre en cours
ops-save-exit = ENREGISTRER ET QUITTER
ops-disconnect = SE DÉCONNECTER
ops-leave-local = ENREGISTRER ET QUITTER LA CAMPAGNE ?
    .text = La guerre s'arrête jusqu'à ce que vous la repreniez. Les appareils en vol sont perdus ; les insertions en cours repartent de leur base.
ops-leave-host = ENREGISTRER ET ARRÊTER DE SERVIR LA CAMPAGNE ?
    .text = Les joueurs connectés sont déconnectés et la guerre s'arrête jusqu'à ce que vous la repreniez. Les appareils en vol sont perdus ; les insertions en cours repartent de leur base.
ops-leave-client = SE DÉCONNECTER DU SERVEUR ?
    .text = La campagne continue sur le serveur ; rien n'est enregistré ici. Votre sortie se termine.
ops-leave-stay = Pour rester, choisissez un autre bouton à gauche.
ops-unit-destroyed = { $unit } détruit : retour aux opérations

## Missions

ops-section-missions = Missions
ops-threat = MENACE { $threat }
ops-no-missions = Aucune mission : le front est calme
ops-ai-helicopter = Un hélicoptère de l'IA s'en charge dans { $time } si aucun pilote de UH-60 ne le fait
ops-defences = Défenses : { $sams } sites SAM, menace { $threat }
ops-recon-intel = RENSEIGNEMENT RECO
ops-order-insertion = ORDONNER L'INSERTION
    .facts = Volez l'escorte pour les couvrir, ou menez-les en UH-60
ops-from = Depuis
ops-planned-by-group = Planifié par le groupe
ops-stores = { $aircraft } - emports : { $stores }
ops-fly-uh60 = VOLER LE UH-60
ops-accept = ACCEPTER LA MISSION
ops-fly-with-ai = DÉCOLLER
ops-take-control = PRENDRE LES COMMANDES
    .facts = Continuez sur un appareil de la patrouille IA là où il est
ops-join-gunner = REJOINDRE COMME ARTILLEUR
    .facts = Prenez place à la console de l'artilleur de cet appareil : orientez la nacelle de désignation et tirez avec les canons latéraux pendant que son pilote vole
    .ai = Prenez place à la console de l'artilleur de cet appareil : l'IA orbite autour du point que vous tenez avec la nacelle de désignation
ops-planning = PLANIFIE : { $pilots }
ops-flying = EN VOL : { $pilots }
ops-package = PACKAGE avec { $kinds } : réussissez deux types ici en { $mins } min, +{ $bonus } points chacun
ops-sead-on-way = La SEAD de l'IA est en route
ops-request-sead = DEMANDER UNE SEAD DE L'IA ({ $cost } de matériel, { $aircraft } avions)
    .facts = Des avions d'attaque amis frappent un site SAM de ce lieu avant vous
    .disabled = Pas assez de matériel ou d'avions au sol (voir FORCES)

## Règles, matériel, forces

ops-rule-damage = dégâts réalistes
ops-rule-guidance = guidage réaliste
ops-rule-no-crashes = protection anti-crash
ops-rule-time = temps continu
ops-rule-friendly-fire = tirs fratricides
ops-rule-airframe-losses = les pertes coûtent des ressources
ops-rule-no-ai-missions = pas de missions de l'IA alliée
ops-rule-classic = classiques
ops-materiel = MATÉRIEL
ops-materiel-blue = BLEU { $materiel } (+{ $income }/h)
ops-materiel-red = ROUGE { $materiel } (+{ $income }/h)
ops-crew-tempo = RYTHME ENNEMI ×{ $pace }
ops-due = T-{ $mins } min
ops-due-now = EN COURS
ops-front-blue = FRONT : BLEU AVANCE
ops-front-red = FRONT : ROUGE AVANCE
ops-front-even = FRONT : STABLE
ops-operation = Prise de { $place } :
ops-friendly = AMIS
ops-enemy = ENNEMIS
ops-section-forces = Forces
ops-places-held = Lieux tenus
ops-materiel-row = Matériel
ops-income = Revenu par heure
ops-income-from = dont
ops-income-sources = { $base } + { $places } lieux x { $per_place } + { $cities } villes x { $per_city }
ops-fighters-ground = Chasseurs au sol
ops-helicopters-ground = Hélicoptères au sol
ops-in-air = En vol
ops-in-air-value = { $fighters } chasseurs, { $strike } d'attaque, { $helicopters } hélicoptères
ops-since-start = Depuis le début
ops-earned = gagné
ops-repairs = réparations
ops-operations = sorties, raids, insertions
ops-new-aircraft = nouveaux appareils
ops-lost = pertes (villes, pilotes)
ops-section-how = Fonctionnement
ops-how =
    Chaque camp gagne du matériel chaque heure : une part fixe, plus pour chaque lieu tenu et pour chaque ville intacte parmi eux. Bombardez les villes ennemies (INTERDICTION) pour réduire son revenu.
    L'IA paie tout ce qu'elle fait : réparations, chaque sortie de chasse, raids et ses propres insertions. À court de matériel, ses dégâts ne sont pas réparés et ses avions restent au sol.
    L'IA ne vole qu'avec les appareils qu'elle a ; abattus, ils sont perdus, posés, ils revolent. Chaque heure, chaque camp en achète de nouveaux tant que son matériel le permet.
    Vous ne manquez jamais de rien : vos appareils, vos bases (bombardées ou non) et les hélicoptères de vos propres ordres d'insertion sont toujours là.
ops-how-repairs = Chaque camp ne répare que quelques sites à la fois (davantage avec plus de villes intactes), les plus proches du front d'abord, et un site détruit de nouveau peu après sa réparation demande chaque fois plus de temps.
ops-how-airframes = Les pertes coûtent des ressources : chaque appareil qu'un pilote perd est un chasseur ou un hélicoptère de moins pour l'IA alliée.
ops-section-prices = Prix
ops-price-airfield = Réparation d'aérodrome
ops-price-sam = Réparation de site SAM
ops-price-city = Ville reconstruite
ops-price-ship = Réparation de navire
ops-price-gun = Canon ou équipe MANPADS
ops-price-sortie = Sortie de chasse
ops-price-raid = Raid
ops-price-insertion = Insertion de l'IA
ops-price-fighter = Nouveau chasseur
ops-price-helicopter = Nouvel hélicoptère
ops-price-city-lost = Ville détruite (perte)
ops-price-captured = Pilote capturé (perte)

## Carte de guerre

ops-click-to-watch = { $unit } - cliquer pour suivre
ops-section-legend = Légende
ops-legend-friendly-airfield = Aérodrome ami
ops-legend-enemy-airfield = Aérodrome ennemi
ops-legend-city = Ville amie / ennemie
ops-legend-airfield = Aérodrome ami / ennemi
ops-legend-insertion = Route d'insertion
ops-legend-missions = Missions au tableau
ops-legend-defence-reach = Sites de défense aérienne et portée
ops-watch-hint = Cliquez sur une unité pour la suivre en direct
ops-map-hint = Molette : zoom, glisser : déplacer
ops-patriot = Batterie Patriot
ops-nasams = Batterie NASAMS
ops-manned-by = Servie par { $pilot }
ops-manned-by-other = Servie par un autre joueur
ops-control = PRENDRE LES COMMANDES
    .facts = Prendre sa console

## Débriefing, fin, journal, chat

ops-no-sortie = Aucune sortie volée pour l'instant
ops-section-sortie = Sortie
ops-achieved = OBJECTIF ATTEINT
ops-not-achieved = OBJECTIF NON ATTEINT
ops-waiting-raid = EN ATTENTE DU RAID
ops-waiting-insertion = EN ATTENTE DE L'INSERTION
ops-flight-time = Temps de vol { $mins } min
ops-kills = Victoires : { $air } appareils, { $ground } au sol
ops-kill-near = { $what } - { $place }
ops-kill-weapon = { $what } - { $place } ({ $weapon }, { $km } km)
ops-crew = Équipage : { $names }
ops-points = { $points } points
ops-points-bonus = { $points } points (bonus de package +{ $bonus })
ops-campaign-points = { $rank } - { $points } points de campagne
ops-campaign-record = Campagne : { $sorties } sorties, { $won } objectifs atteints
ops-section-meanwhile = Pendant ce temps
ops-section-effects = Votre effet sur la guerre
ops-victory = VICTOIRE
    .text = L'ennemi ne tient plus aucun aérodrome : le théâtre est à nous.
ops-defeat = DÉFAITE
    .text = Il ne reste plus aucun aérodrome ami : le théâtre est perdu.
ops-end-day = Jour { $day }. Lieux amis { $friendly }, lieux ennemis { $enemy }.
ops-next-campaign = LA PROCHAINE CAMPAGNE COMMENCE DANS { $time }
ops-next-campaign-now = LA PROCHAINE CAMPAGNE COMMENCE
ops-next-from-menu = Lancez la prochaine campagne depuis le menu principal.
ops-section-log = Journal de campagne
ops-section-chat = Chat
ops-no-messages = Aucun message pour l'instant
ops-message = Message
    .hint = Tapez un message, Entrée l'envoie
ops-send = ENVOYER

## Briefing

ops-briefing = BRIEFING DE MISSION
ops-briefing-line = Depuis { $base } - { $km } km jusqu'à l'objectif - { $aircraft } - emports : { $stores }
brief-choose-aircraft = CHOISISSEZ VOTRE APPAREIL
brief-aircraft-for = Appareils à { $base } pour { $kind }
brief-next = SUIVANT : { $step }
brief-from = { $aircraft } depuis { $base }, { $km } km jusqu'à l'objectif
ops-route-locked = Route verrouillée : { $pilots } la vole
ops-route-threats = ROUTE ET MENACES
ops-take-off = DÉCOLLER
ops-radars-shown = Radars affichés : détectés par des appareils amis, encore debout

## Joueurs

ops-section-players = Joueurs
ops-col-name = NOM
ops-col-status = STATUT
ops-col-sorties = SORTIES
ops-col-points = POINTS
ops-col-pilot = PILOTE
ops-col-objectives = OBJECTIFS
ops-col-kills = VICT. AIR/SOL
ops-col-medal = MEILLEURE MÉDAILLE
ops-you = (vous)
ops-host = HÔTE
ops-status-planning = Planifie : { $title }
ops-status-board = Au tableau des missions
ops-status-flying = En vol : { $title } - { $aircraft }
ops-status-reconnecting = Connexion perdue - appareil maintenu { $seconds } s
ops-status-gunner = Artilleur avec { $pilot } : { $title } - { $aircraft }
ops-flown = { $flown } ({ $won } réussies)
ops-section-leaderboard = Classement
ops-alone = En solo. Pour voler ensemble, hébergez cette campagne depuis MULTIJOUEUR dans le menu principal.
ops-rules = Règles de cette campagne (fixées à son début) : { $rules }
ops-no-sorties = Aucune sortie volée pour l'instant
ops-ai-load = Un hélicoptère IA prend une charge dans { $time } si aucun pilote d'UH-60 ne le fait
ops-ai-takes-off = Décollage dans { $time }
ops-ai-aircraft = IA { $aircraft }
ops-cargo-in = Cargaison { $delivered } sur { $loads } livrée - l'hélipad attend encore { $time } h
ops-rule-classic-terrain = terrain classique
ops-rule-classic-ai-flight = vol de l'IA classique
ops-layers-hint = COUCHES (en haut à droite) : ce que la carte affiche
ops-map-tab = CARTE
ops-on-radio = À LA RADIO
ops-mute = COUPER
    .facts = Entendre (ou non) ce joueur à la radio
ops-unmute = RÉTABLIR

## Flights

ops-section-flights = Vols amis
ops-no-flights = Aucun appareil ami en vol ou en attente de décollage
ops-flight-pilot = Pilote :
ops-flight-gunner = Artilleur :
ops-seat-ai = IA
ops-seat-free = libre
ops-flight-airborne = En vol
ops-flight-on-ground = Au sol
ops-flight-starting = Mise en route
ops-wind-rising = Vent forcissant jusqu'à environ { $kt } kt.
ops-filter-frags = FRAG
ops-fragged-by = FRAG de { $pilot }
fr-frag-mission = MISSION FRAG
    .facts = Créez votre propre mission : choisissez le type de mission et l'objectif sur la carte
fr-title = MISSION FRAG
fr-banner = FRAG { $kind } : cliquez sur l'objectif sur la carte
fr-hint-sead = Cliquez sur 1 à { $max } sites SAM ou radars ennemis connus sur la carte, tous à moins de 30 km du premier
fr-hint-strike = Cliquez sur un aérodrome ennemi sur la carte
fr-hint-interdiction = Cliquez sur une ville, un aérodrome ou une installation stratégique ennemis sur la carte
fr-hint-cas = Cliquez sur une localité avec des canons ennemis, une batterie, un TEL ou un site de lancement Iskander, ou une colonne blindée sur la carte (une colonne ennemie à arrêter, une colonne amie à qui ouvrir la voie)
fr-hint-recon = Cliquez sur une localité ennemie sur la carte
fr-hint-anti-ship = Cliquez sur un navire ennemi sur la carte
fr-hint-cap = Cliquez sur le point à tenir sur la carte
fr-none-picked = Aucun objectif choisi
fr-remove = Retirer
tk-strike = FRAPPE TOMAHAWK
    .facts = Demander des missiles de croisière aux escorteurs du groupe aéronaval sur une cible de la carte, contre du matériel
tk-banner = FRAPPE TOMAHAWK : cliquez la cible sur la carte
tk-hint = Cliquez sur la carte un site SAM ennemi connu, un aérodrome, un navire, une installation ou une batterie
tk-missiles = Missiles
tk-cost = { $cost } de matériel · impact environ { $mins } min après l'ordre
tk-order = ORDONNER
fr-open = Vos FRAG ouverts : { $count } sur { $max }
fr-targets = Objectifs : { $count }
fr-frag = FRAG
    .facts = Mettre la mission au tableau. Vous, d'autres joueurs ou l'IA pouvez la voler
fr-cancel-frag = ANNULER LE FRAG
