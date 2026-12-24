# Les messages du jeu sur le HUD et les panneaux 2D du vol. Le HUD les affiche en majuscules
# sans accents ; les mots de l'avionique (CCIP, THR, KM, MAX...) restent en anglais.

hud-no-ejection-seat = PAS DE SIÈGE ÉJECTABLE
hud-catapult-power = PLEINE PUISSANCE POUR LE LANCEMENT
hud-catapult-wait = EN ATTENTE DE CATAPULTE
hud-waypoint-reached = Waypoint { $waypoint } atteint
hud-crew-landing = Pilote : approche pour l'atterrissage
hud-crew-takeoff = Pilote : décollage
hud-select-camera = CHOISIR LA CAMÉRA
hud-open-bay = OUVRIR LA SOUTE
hud-camera-page = PAGE { $page }
hud-target-in-view-shoot = OBJECTIF EN VUE - PHOTO
hud-target-in-view = OBJECTIF EN VUE
hud-aim-at-target = VISER L'OBJECTIF
hud-photo = PHOTO { $state }
hud-rearmed = Réarmé et ravitaillé
hud-jett-select = Choisissez une station à larguer
hud-jettisoned = Station { $station } larguée
hud-jett-off = Largage sélectif désactivé
hud-jett-station = Largage : station { $station } { $store }
hud-iff = Interrogation IFF
hud-observing = Observation - terminez la mission depuis le menu
hud-landed-rearm = Posé - réarmez ou terminez la sortie
hud-divert-accept = Déroutement : { $title } - { $key } pour accepter
hud-objective-achieved = Objectif atteint

## Écran de fin de mission

end-accomplished = accompli
end-not-accomplished = non accompli
end-primary = Objectif principal { $result }
end-secondary = Objectif secondaire { $result }
end-kills = Victoires : { $air } appareils, { $ground } objectifs au sol
end-time = Durée de la mission { $time }
end-damage = Dégâts : { $hits } impacts
end-training = Mission d'entraînement

## Le panneau du pilote abattu

csar-flare = FUSÉE DE DÉTRESSE
csar-faster = PLUS VITE
csar-normal = TEMPS NORMAL
csar-skip = PASSER L'EXTRACTION
csar-parachute = PARACHUTE OUVERT
csar-on-ground = AU SOL
csar-down = AU SOL EN TERRITOIRE ENNEMI
csar-pickup = SAUVETAGE   UH-60 AU-DESSUS - RÉCUPÉRATION
csar-inbound = SAUVETAGE   UH-60 À { $km } KM { $direction } - EN APPROCHE
csar-fire-flare = SAUVETAGE   UH-60 À { $km } KM { $direction } - TIREZ UNE FUSÉE QUAND IL EST PROCHE
csar-enemy = ENNEMIS   { $count } HIND, LE PLUS PROCHE À { $km } KM
csar-flares = FUSÉES   { $count }      AU SOL DEPUIS { $time }

## Notifications de la coopération sur le panneau, note de la console de défense aérienne

notice-joined = { $pilot } a rejoint la partie
notice-left = { $pilot } est parti
notice-lost-connection = { $pilot } a perdu la connexion
st-select-track = Sélectionnez d'abord une piste
hud-auto-hover = STATIONNAIRE AUTO
hud-auto-start-on = DÉMARRAGE AUTO
hud-auto-start-off = DÉMARRAGE AUTO ARRÊTÉ
hud-auto-start-done = MOTEURS EN MARCHE
hud-hover-too-fast = TROP RAPIDE POUR LE STATIONNAIRE (AU-DESSUS DE { $knots } KT)
csar-abort = ABANDON
radio-wing-title = AILIER
radio-wing-engage = Engage ma cible
radio-wing-sams = Engage les SAM
radio-wing-cover = Couvre-moi
radio-wing-rejoin = Rejoins
radio-wing-rtb = Retour base
radio-wing-trail = En file
radio-wing-spread = En ligne
radio-wing-ground = Engage les cibles au sol
radio-wing-air = Engage les cibles aériennes
radio-wing-type = Engage ce type de cible
radio-wing-callsign = Deux
radio-menu-title = RADIO
radio-station-wingman = Ailier
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Demander la situation
radio-awacs-bogey-dope = Ennemi le plus proche
radio-awacs-reinforce = Demander des renforts
radio-awacs-nearest-base = Base amie la plus proche
radio-atc-title = ATC
radio-atc-approach = Demander l'approche
radio-atc-weather = Demander la météo
radio-station-ground = Mécaniciens
radio-ground-power = Brancher le groupe électrique
radio-ground-air = Brancher l'air de démarrage
radio-ground-disconnect = Débrancher
hud-ground-power = SOL : COURANT BRANCHÉ
hud-ground-air = SOL : AIR BRANCHÉ
hud-ground-disconnected = SOL : DÉBRANCHÉ
radio-panel-hint = TOUCHER + GÂCHETTE, OU STICK : HAUT/BAS, DROITE = APPELER, GAUCHE = RETOUR
