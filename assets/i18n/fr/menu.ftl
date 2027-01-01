# Le menu principal et l'écran de mission simple (src/menu.rs).

## Théâtres

theater-libya = Libye (1986)
    .facts =
        Golfe de Syrte et côte libyenne
        Époque de l'opération El Dorado Canyon
        Ciel désertique dégagé la plupart du temps
theater-persian_gulf = Golfe Persique (1984)
    .facts =
        Époque de la guerre des tankers Iran-Irak
        Au-dessus de la mer et du désert côtier
        La météo la plus dégagée de tous les théâtres
theater-north_cape = Cap Nord
    .facts =
        Norvège arctique et péninsule de Kola
        Port d'attache de la flotte soviétique du Nord
        Couche nuageuse basse fréquente
theater-central_europe = Europe centrale
    .facts =
        OTAN contre Pacte de Varsovie au-dessus de l'Allemagne
        Ciel dégagé seulement 15 % du temps
theater-vietnam = Vietnam
    .facts =
        Région de Hanoï et Haïphong
        Jungle et relief montagneux
        Orages dans 30 % des missions
theater-middle_east = Moyen-Orient
    .facts =
        Méditerranée orientale et Levant
        Ciel le plus souvent dégagé
theater-desert_storm = Tempête du désert
    .facts =
        Koweït et Irak, 1991
        Le vrai baptême du feu du F-117A
        Ciel désertique le plus souvent dégagé
theater-cuba = Cuba
    .facts =
        Théâtre insulaire des Caraïbes
        Objectifs en mer et à terre
        Tropical : orages dans 15 % des missions
theater-korea = Corée
    .facts =
        Péninsule coréenne au nord de la DMZ
        Relief montagneux
        Météo changeante, tous les ciels sont possibles
theater-ukraine = Ukraine (2026)
    .facts =
        Est de l'Ukraine, Crimée et sud de la Russie
        La ligne de front brûle de Kharkiv à Kherson
        Plaines agricoles, villes en ruine sur le front
theater-gulf_of_finland = Golfe de Finlande (2027)
    .facts =
        Sud de la Finlande, Estonie et région de Saint-Pétersbourg
        La guerre éclate aux frontières finlandaise et estonienne
        Forêt boréale, lacs et une mer grise du nord
theater-suwalki = Trouée de Suwałki (2027)
    .facts =
        Kaliningrad, nord-est de la Pologne, Lituanie et ouest de la Biélorussie
        Les tenailles russes se referment sur la trouée de Suwałki
        Lacs, forêts et terres agricoles

## Situations (règles d'engagement)

roe-0 = Guerre froide
    .facts =
        Opération clandestine en temps de paix
        Rester indétecté compte avant tout
        Moins d'avions ennemis en patrouille
        Les règles d'engagement exactes sont dans le briefing
roe-1 = Guerre limitée
    .facts =
        Conflit armé régional
        Défenses aériennes ennemies en alerte
        Plus d'avions ennemis qu'en guerre froide
roe-2 = Guerre conventionnelle
    .facts =
        Guerre totale
        Toutes les forces ennemies actives
        Plus d'avions ennemis qu'en guerre froide

## Types de mission

kind-strike = Frappe
    .facts =
        Détruire, photographier ou atteindre un objectif au sol
        Objectif principal et secondaire
        Armement air-sol
kind-air = Air-air
    .facts =
        Intercepter un avion ennemi
        Transports, bombardiers ou patrouilles de chasse
        Armement de missiles air-air
kind-strike-training = Entraînement frappe
    .facts =
        Mission de frappe d'entraînement
        Apprendre les armes et la navigation
kind-air-training = Entraînement air-air
    .facts =
        Mission air-air d'entraînement
        Apprendre les interceptions et les missiles
kind-drone-defense = Défense anti-drones
    .facts =
        Ukraine, golfe de Finlande et trouée de Suwałki uniquement
        Arrêter une vague de drones d'attaque Geran avant qu'elle ne frappe une ville ou une centrale nucléaire
        Puis bombarder leur site de lancement
kind-cap = Patrouille aérienne
    .facts =
        Défendre un aérodrome ou un lieu quelques minutes contre des avions d'attaque
        Aucune cible au sol ; missiles air-air
kind-intercept = Interception
    .facts =
        Abattre les avions d'attaque en route avant qu'ils n'atteignent leur cible
        Aucune cible au sol ; missiles air-air
kind-cas = Appui aérien rapproché
    .facts =
        Détruire un groupe de chars autour d'un lieu ou une colonne en marche
        Pour l'A-10, les hélicoptères et tout avion d'attaque
quick-patriot = Batterie Patriot
    .facts =
        Prenez la console d'une batterie Patriot
        Des avions d'attaque ennemis visent l'aérodrome qu'elle protège
quick-gepard = Gepard
    .facts =
        Prenez un char antiaérien Gepard
        Hélicoptères, avions et drones d'attaque visent l'aérodrome qu'il protège
quick-drones = Centre de commandement de drones
    .facts =
        Pilotez des drones de reconnaissance, d'attaque et d'interception depuis le front
        Trouvez et détruisez les canons et SAM ennemis proches

## Adversaires

opponents-0 = Novice
    .facts =
        Équipages ennemis inexpérimentés
        Niveau le plus facile
opponents-1 = Standard
    .facts =
        Équipages ennemis moyens
        Niveau par défaut
opponents-2 = Vétéran
    .facts =
        Équipages ennemis aguerris
        Plus de navires et de patrouilles
opponents-3 = Élite
    .facts =
        Les meilleurs pilotes et servants de SAM ennemis
        Niveau le plus difficile
opponents-free = Vol libre
    .facts =
        Aucune force ennemie, seulement des avions amis
        Suivez une route au-dessus de lieux au hasard, ou allez où vous voulez
section-air-defences = Défense aérienne
air-defences-none = Aucune
    .facts =
        Aucun site SAM ni canon
        Seuls les chasseurs ennemis sont une menace
air-defences-low = Légère
    .facts =
        Environ la moitié des sites SAM, types plus anciens
        Moitié moins de canons
air-defences-normal = Normale
    .facts =
        Selon la situation et les adversaires
        Niveau par défaut
air-defences-high = Lourde
    .facts =
        Tous les sites SAM armés, types plus récents
        Deux fois plus de canons
section-enemy-aircraft = Avions ennemis
enemy-aircraft-none = Aucune
    .facts =
        Aucun chasseur ennemi
        La cible d'une mission aérienne vole quand même
enemy-aircraft-low = Peu
    .facts =
        Moitié moins de patrouilles
        Deux décollages d'alerte au plus
enemy-aircraft-normal = Normale
    .facts =
        Selon la situation et les adversaires
        Niveau par défaut
enemy-aircraft-high = Beaucoup
    .facts =
        Une deuxième patrouille près de chacune
        Décollages d'alerte deux fois plus fréquents
section-length = Durée de la mission
length-short = Courte
    .facts =
        Cibles proches des bases
        Branches courtes, environ la moitié du trajet habituel
length-medium = Moyenne
    .facts =
        Les distances habituelles
        Réglage standard
length-long = Longue
    .facts =
        Bases et cibles éloignées
        Longues branches, environ une fois et demie le trajet habituel
section-support = Soutien
support-none = Aucune
    .facts =
        Vous volez seul
support-wingman = Ailiers
    .facts =
        1 à 3 ailiers IA sur votre type d'avion
        Obéissent à vos ordres radio
support-sead = Groupe SEAD
    .facts =
        Des F-16 décollent avant vous
        Des HARM sur les sites SAM de votre route
support-both = Ailiers + SEAD
    .facts =
        Des ailiers IA, et des F-16 avant vous
        Des HARM sur les sites SAM de votre route
ff-title = Vol libre
ff-summary = Aucune force ennemie nulle part : seulement des avions et des unités amis. Volez où vous voulez.
ff-objective = Route suggérée : { $route }, puis retour à { $base }.

## Météo

sky-random = Aléatoire
    .facts =
        Tirée du climat du théâtre
        Change à chaque nouvelle mission
        Les nuages bloquent la vue des deux camps
sky-clear = Dégagé
    .facts =
        Aucun nuage
        Visibilité 40 km
        Le ciel classique de l'ère DOS
sky-scattered = Épars
    .facts =
        Cumulus 20-45 %, base 2500-6000 ft
        Parfois un mince altostratus très haut
        Visibilité 30 km
sky-broken = Fragmenté
    .facts =
        Cumulus 45-70 %, base 2000-5000 ft
        Souvent une couche de stratocumulus au-dessus
        Visibilité 25 km
sky-overcast = Couvert
    .facts =
        Stratus 80-100 %, base 1500-5000 ft
        Quelques fragments de cumulus en dessous
        Visibilité 20 km
sky-storm = Orage
    .facts =
        Tours de cumulonimbus jusqu'à 40000 ft
        Stratus et cumulus bas dès 1000 ft
        Visibilité 8 km
menu-random-cover = Couverture aléatoire
    .facts =
        Couverture de la couche principale tirée avec la météo
        Décocher pour la régler soi-même
        Couche principale : stratus par temps couvert et orageux, cumulus sinon
menu-cover-slider =
    .facts =
        Part du ciel couverte par la couche principale
        Sans effet par ciel dégagé

## Lune

moon-date = Date de la mission
    .facts =
        La vraie lune à la date du briefing
        Demande l'heure du jour en mode moderne
moon-0 = Nouvelle lune
    .facts =
        Pas de clair de lune : nuit noire, lumières et étoiles seulement
        Les pilotes ennemis vous voient à 2 km
moon-1 = Premier croissant
    .facts = Une lune fine dans le ciel du soir, couchée avant minuit
moon-2 = Premier quartier
    .facts = À moitié éclairée, visible le soir, se couche vers minuit
moon-3 = Gibbeuse croissante
    .facts = Brillante, visible de l'après-midi à après minuit
moon-4 = Pleine lune
    .facts =
        Visible toute la nuit, haute à minuit
        Les pilotes ennemis vous voient à 4 km
moon-5 = Gibbeuse décroissante
    .facts = Brillante, se lève le soir, visible jusqu'au matin
moon-6 = Dernier quartier
    .facts = À moitié éclairée, se lève vers minuit
moon-7 = Dernier croissant
    .facts = Une lune fine qui se lève avant l'aube

## Appareils

aircraft-f117 =
    .facts =
        Avion d'attaque furtif
        Subsonique, 7 g
        Comme le vrai : 2 soutes, sans canon
aircraft-f117retro =
    .facts =
        Le F-117A du jeu classique
        Cockpit classique, 4 soutes, canon
        Missiles air-air, signature radar plus grande
aircraft-f16 =
    .facts =
        Chasseur multirôle
        Classe Mach 2, 9 g, roulis rapide
        Cockpit de F-16 avec RWR
aircraft-f22 =
    .facts =
        Chasseur furtif de supériorité aérienne
        Classe Mach 2, supercroisière, 9 g
        Soutes à armement internes, poussée vectorielle
aircraft-fa18e =
    .facts =
        Chasseur multirôle, depuis les porte-avions
        Mach 1,6 – 7,5 g
        Cockpit tout écran, UFC tactile
aircraft-ea18g =
    .facts =
        Attaque électronique, depuis les porte-avions
        Brouille les radars ennemis pour le raid
        Deux places : pilote et officier de guerre électronique
aircraft-f14 =
    .facts =
        Chasseur embarqué de défense de la flotte, deux membres d'équipage en tandem
        Mach 1,9, ailes à géométrie variable, missiles Phoenix
        Cockpit analogique, les écrans radar du RIO
aircraft-f111 =
    .facts =
        Avion d'attaque à long rayon d'action à basse altitude, deux hommes côte à côte
        Mach 2, ailes à flèche variable, radar de suivi de terrain
        Nacelle Pave Tack, cockpit analogique avec deux MFD
aircraft-f4e =
    .facts =
        Chasseur-bombardier de l'époque du Vietnam, pilote et officier systèmes d'armes
        Mach 2,2, canon M61 sous le nez
        Sparrow dans quatre logements sous le ventre, Sidewinder
aircraft-f15e =
    .facts =
        Chasseur d'attaque à double rôle, pilote et officier systèmes d'armes
        Mach 2,3, canon M61, radar de suivi de terrain
        Bombes en rangées sur ses réservoirs conformes, nacelles LANTIRN
aircraft-f35c =
    .facts =
        Chasseur multirôle furtif embarqué
        Mach 1,6, 7,5 g, cockpit panoramique à écran tactile
        Soutes à armement internes, pylônes d'aile pour charges lourdes
aircraft-rafale =
    .facts =
        Avion de combat omnirôle à aile delta et plans canard
        Mach 1,8, 9 g, canon de 30 mm, suivi de terrain
        Cockpit à écrans tactiles ; missiles MICA, bombes Hammer
aircraft-typhoon =
    .facts =
        Chasseur agile à aile delta et plans canard
        Mach 2, 9 g, canon de 27 mm, supercroisière
        Touches à afficheurs matriciels ; missiles Meteor et ASRAAM
aircraft-a6 =
    .facts =
        Avion d'attaque embarqué tout temps, deux membres d'équipage côte à côte
        Subsonique, 6,5 g, sans postcombustion
        Cockpit analogique : VDI et écrans radar
aircraft-tornado =
    .facts =
        Avion d'attaque à basse altitude
        Ailes à géométrie variable selon la vitesse
        Cockpit moderne, trois MFD
aircraft-a10 =
    .facts =
        Avion d'appui aérien rapproché
        Lent et robuste, canon de 30 mm
        Cockpit A-10C, deux MFD
aircraft-av8b =
    .facts =
        Avion d'attaque ADAC/V
        Poussée vectorielle : vol stationnaire, se pose partout
        Levier des tuyères : R / F, Maj pour les butées
aircraft-uh60 =
    .facts =
        Hélicoptère de transport
        Dépose des troupes : se poser près de l'objectif
        Cyclique et collectif
aircraft-ah1z =
    .facts =
        Hélicoptère d'attaque
        Canon en tourelle, Hellfire, AIM-9
        Le canon et les Hellfire suivent la nacelle
aircraft-humvee =
    .facts =
        Véhicule terrestre blindé, deux postes
        M2 de 12,7 mm en tourelle à 360°
        Conduisez, ou prenez la tourelle pendant que l'IA conduit
aircraft-ah64 =
    .facts =
        Hélicoptère d'attaque biplace
        Canon en tourelle, Hellfire, Stinger
        Un second joueur peut voler comme tireur
aircraft-mh60r =
    .facts =
        Hélicoptère de lutte anti-sous-marine, depuis les porte-avions
        Bouées acoustiques, sonar trempé, MAD, Mk 54
        Un second joueur peut être l'opérateur capteurs

## Sections et groupes

section-theater = Théâtre
section-era = Époque
era-native = Celle du théâtre
    .facts =
        Chaque théâtre tel qu'il est construit, à son année
        Tous les avions et armements
era-vietnam = Époque du Vietnam (1960-1975)
    .facts =
        MiG-17, MiG-21 et SA-2
        F-4, A-6 et F-111 : ni AMRAAM, ni HARM, ni furtivité
era-cold-war = Guerre froide (1976-1999)
    .facts =
        MiG-29, Flanker et SA-10
        La furtivité, le Tornado et le F-16
era-modern = Époque moderne (2000-2030)
    .facts =
        Su-35, S-400 et Pantsir
        Le F-22, le Super Hornet et le NASAMS
era-any-aircraft = Tous les avions
    .facts =
        Piloter les avions et armements de toute époque
        L'ennemi et sa défense aérienne restent de l'époque
section-opponents = Adversaires
section-situation = Situation
section-mission = Mission
section-moon = Lune
section-start-time = Heure de départ
section-weather = Météo
section-realism = Réalisme
section-tacview = Tacview
section-mission-summary = Résumé de la mission
section-briefing = Briefing
group-mission = Mission
group-conditions = Conditions
group-vehicle = Appareil
group-simulation = Simulation

## Options de la mission

menu-start-random = Aléatoire
    .facts =
        Tirée à chaque nouvelle mission, comme en mode classique
        06:00-08:00 de jour ou 18:00-20:00 de nuit
        Décocher pour choisir l'heure
menu-start-slider =
    .facts =
        Heure de décollage
        Nuit de 18:00 à 06:00
        Conservée par NOUVELLE MISSION
menu-crash-protection = Protection anti-crash
    .facts =
        Redresse automatiquement près du sol (train rentré)
        Les contacts avec le sol et les collisions ne sont pas fatals
        Désactivée : le sol peut toujours être percuté
menu-tacview-real-time = Télémétrie en temps réel
    .facts =
        Envoie le vol à Tacview pendant que vous volez
        Dans Tacview : Record > Real-Time Telemetry
        Adresse 127.0.0.1, port 42674 (--tacview-address)
switch-game = JEU
switch-real = RÉEL
menu-damage = Dégâts
    .facts =
        Dégâts des armes
        Jeu : dégâts classiques ; les impacts s'additionnent mais n'abattent jamais l'avion
        Réaliste : un missile peut détruire l'avion (éjectez-vous !), endommage plus de systèmes et déclenche souvent un incendie, qui s'éteint ou fait exploser l'avion
        Réaliste : des gouvernes endommagées dérèglent le trim ou font osciller l'avion
menu-guidance = Guidage
    .facts =
        Guidage des missiles
        Classique : les missiles volent droit sur leur cible
        Réaliste : navigation proportionnelle vers le point de collision ; les moteurs s'éteignent et les missiles planent ensuite en perdant de la vitesse à chaque virage (fumée seulement moteur allumé)
        Réaliste : les SAM prennent de la hauteur contre les cibles lointaines ; l'AIM-120 vole droit pendant 3 s (cabrez pour le lober)
menu-air-defence = Défense aérienne
    .facts =
        Défenses aériennes à basse altitude
        Classique : seulement les sites SAM et les chasseurs
        Réaliste : des canons ZSU-23-4 guidés par radar (leur radar vous voit comme celui d'un SAM) et des batteries de flak S-60 gardent les aérodromes et les objectifs ; des équipes MANPADS dans les villes tirent des SA-14 sur ce qu'elles voient
        Voler bas au-dessus des lieux défendus devient dangereux ; bombes et canon détruisent les pièces

## Écran principal

menu-title = STEALTH MISSION 89
menu-subtitle = SYSTÈME DE PLANIFICATION DE MISSION
menu-single-mission = MISSION SIMPLE
    .facts =
        Une mission dans le théâtre de votre choix
        Choisissez les options, planifiez la route et l'armement
menu-career = CARRIÈRE
    .facts =
        Dossiers des pilotes : grade, décorations, sorties
        Tour d'opérations : 12 sorties dans un théâtre
        Ce que vous détruisez reste détruit
menu-campaign = CAMPAGNE DYNAMIQUE
    .facts =
        Campagne dynamique en temps réel
        Prenez les villes et les aérodromes de l'ennemi
        Des missions tirées de la situation en cours
menu-multiplayer = MULTIJOUEUR
    .facts = Coopération dans la campagne dynamique
    .join = Rejoindre un serveur de la liste publique
    .host = Rejoindre un serveur, ou héberger une campagne et y voler
menu-reference = RÉFÉRENCE
    .facts =
        Tous les avions, véhicules, navires et défenses antiaériennes des deux camps
        Faites pivoter et zoomez leurs modèles 3D
ref-helicopters = HÉLICOPTÈRES
ref-vehicles = VÉHICULES TERRESTRES
ref-ships = NAVIRES
ref-missiles = MISSILES
ref-hint = Glisser pour tourner, molette pour zoomer
ref-view-external = VUE EXTÉRIEURE
ref-view-front = VUE DU PILOTE
ref-view-back = VUE DU SIÈGE ARRIÈRE
ref-view-side = VUE DU SIÈGE LATÉRAL
ref-fishing-boat = Bateau de pêche armé
ref-trawler = Chalutier
ref-submarine = Sous-marin
menu-options = OPTIONS
    .facts =
        Jeu : style du cockpit, du HUD et de l'avionique, trim automatique
        Graphismes, volumes sonores, touches et joystick
        Enregistrées pour les prochains vols
    .short = Jeu, graphismes, son et commandes
menu-download = TÉLÉCHARGER
    .facts =
        Le jeu de bureau pour Windows, Linux et macOS
        Avec la VR et le multijoueur
        Steam Deck et Steam Frame : l'AppImage Linux
menu-discord = DISCORD
    .facts =
        Volez ensemble, signalez les bugs et partagez des missions
        Suivez le développement
menu-quit = QUITTER
    .facts = Retour au bureau
menu-quit-confirm = QUITTER LE JEU ?
    .text = Retour au bureau.
menu-version = VERSION { $version }
menu-new-version = NOUVELLE VERSION { $version } DISPONIBLE
    .facts = Ouvre la page de téléchargement

## Écran de mission simple

menu-career-sortie = SORTIE DE CARRIÈRE
menu-tour-sortie = { $pilot }  //  SORTIE { $sortie } SUR { $length } DU TOUR
menu-msn = SYSTÈME DE PLANIFICATION DE MISSION  //  MSN { $seed }
menu-no-targets = Plus aucun objectif debout pour ce tour
menu-plan-route = PLANIFIER LA ROUTE
    .facts =
        La carte du théâtre avec la couverture des radars et des SAM ennemis
        Ajoutez, déplacez et supprimez des points de navigation
        Les objectifs et la base d'atterrissage restent fixes
menu-loadout = ARMEMENT
    .facts =
        Choisissez les emports de chaque soute ou pylône
        Commence avec les armes du briefing
menu-generating = GÉNÉRATION...
menu-back-records = Retour aux dossiers des pilotes
menu-back-main = Retour au menu principal
menu-new-sortie = NOUVELLE SORTIE
menu-new-mission = NOUVELLE MISSION
    .facts =
        Tire d'autres objectifs
        Conserve toutes les options et l'heure de départ
menu-load = CHARGER
    .facts =
        Les missions enregistrées en vol (menu : ENREGISTRER LA MISSION)
        Reprenez le vol là où il a été enregistré
menu-fly = VOLER
    .facts = Décoller pour la mission du briefing
menu-lined-up = DÉPART ALIGNÉ
    .facts =
        Oui : vous commencez sur la piste, prêt au décollage
        Non : vous commencez sur l'aire de stationnement et roulez jusqu'à la piste ; vos ailiers roulent derrière vous
menu-cold-start = DÉMARRAGE À FROID
    .facts =
        Activé : sur le parking tout est éteint : démarrez le moteur, allumez l'avionique et alignez l'INS
        Désactivé : tout est allumé et aligné
menu-fly-vr = VOLER EN VR
    .facts =
        Relance le jeu dans le casque VR
        Vole exactement cette mission
    .no-mission = Générez d'abord une mission
    .no-runtime = Aucun runtime OpenXR (Monado, WiVRn, SteamVR) n'est actif
menu-vr-failed = impossible de démarrer en VR : { $error }

## Résumé de la mission

summary-theater = THÉÂTRE
summary-situation = SITUATION
summary-mission = MISSION
summary-opponents = ADVERSAIRES
summary-time = HEURE
summary-weather = MÉTÉO
summary-fuel = CARBURANT
summary-night = Nuit
summary-day = Jour
summary-time-value = { $daytime }  départ { $depart }
summary-weather-value = { $sky }  vis. { $vis } km
summary-fuel-value = { $fuel } lb
summary-armament = Armement : { $stores }
summary-intelligence = RENSEIGNEMENT
aircraft-rah66 =
    .facts =
        Hélicoptère d'éclairage furtif
        Soutes : Hellfire ou Stinger
        Difficile à voir au radar, lent ou en stationnaire
menu-ai-flight = Vol de l'IA
    .facts =
        Avions de l'IA
        Classique : les jets de l'IA volent sur des rails à vitesse fixe et ignorent les missiles tirés sur eux
        Réaliste : un modèle de vol comme le vôtre (poussée, traînée, limites en g) : virages serrés et montées leur coûtent de la vitesse
        Réaliste : ils se défendent contre les missiles qu'ils remarquent : « crank » d'un côté à l'autre contre les tirs lointains, piqué avec leurres ou paillettes contre les tirs proches
menu-terrain = Terrain
    .facts =
        Relief du terrain
        Classique : le sol plat du jeu d'origine (les montagnes restent)
        Réaliste : collines et hauts plateaux vallonnés ; les unités au sol, les sites SAM et les pilotes peuvent s'y cacher
aircraft-oh58 =
    .facts =
        Hélicoptère d'éclairage armé, agile
        Pylônes : Hellfire, Stinger ou nacelles de 12,7 mm
        Viseur sur mât, affichage casque
aircraft-ch47 =
    .facts =
        Hélicoptère cargo à rotors en tandem
        Élingue les charges de ravitaillement et de logistique
        Pas de couple à compenser : les rotors s'annulent
aircraft-c5 =
    .facts =
        Quadriréacteur de transport stratégique
        Achemine les munitions entre les bases aériennes
        Lourd : lent en roulis et à la rotation
aircraft-ac130 =
    .facts =
        Avion-canonnière à tir latéral
        Canons de 40 mm et 105 mm pointés par la nacelle
        Orbitez à gauche pour pointer les canons

menu-wind = Vent
wind-random = Aléatoire
    .facts =
        Selon la météo : les orages soufflent le plus fort
        Change à chaque nouvelle mission
wind-calm = Calme
    .facts =
        0-3 kt
        Air calme, mer d'huile
wind-light = Faible
    .facts =
        5-10 kt
        Petites vagues
wind-moderate = Modéré
    .facts =
        12-18 kt, rafales jusqu'à 25 kt
        Moutons, les navires roulent un peu
wind-strong = Fort
    .facts =
        20-30 kt, rafales jusqu'à 45 kt
        Turbulences à basse altitude, mer agitée
wind-gale = Tempête
    .facts =
        32-45 kt, rafales jusqu'à 65 kt
        Fortes turbulences, mer forte, ponts de porte-avions mobiles
