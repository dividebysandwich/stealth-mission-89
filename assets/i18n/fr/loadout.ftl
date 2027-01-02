# L'éditeur d'armement (src/loadout.rs). Les noms des armes sont les vrais, non traduits.

loadout-none = Aucun
loadout-briefed = BRIEFING
    .facts = Les emports prévus par le briefing de la mission
loadout-own = Votre propre armement : il revient pour les prochaines missions de ce type avec cet avion. { loadout-briefed } rétablit celui de la mission.
loadout-clear = VIDER
    .facts = Tous les points d'emport vides
loadout-sync = SYNCHRO PATROUILLE
    .facts = Les autres de cette mission encore au briefing reçoivent cet avion et cet armement
loadout-synced = Avion et armement de { $name }, le planificateur de la mission
loadout-done = OK
loadout-no-hardpoints = Aucun point d'emport
loadout-no-stores = Cet appareil n'emporte pas de charges
loadout-fantasy = N'existe pas sur l'avion réel
loadout-empty = Vide
loadout-out-of-stock = Aucun en stock pour cette mission
loadout-mirror = Pareil des deux côtés
    .facts = Charge aussi { $station }
loadout-stores = Emports
loadout-stations = Points d'emport
loadout-click-drawing = Ou cliquez un point d'emport sur le dessin
loadout-needs-equipment = La mission a besoin de sa caméra ou de son équipement spécial

## À quoi sert chaque arme

# AIM-9M Sidewinder
weapon-role-0 = Air-air, guidage infrarouge, courte portée
# AIM-120A AMRAAM
weapon-role-1 = Air-air, guidage radar, moyenne portée
# AGM-88A HARM
weapon-role-2 = Missile antiradar : radars et sites SAM
# Penguin 3 ASM
weapon-role-3 = Missile antinavire
# AGM-84A Harpoon
weapon-role-4 = Missile antinavire à longue portée
# AGM-65 Maverick
weapon-role-5 = Missile à guidage TV : véhicules, bunkers, bâtiments
# GBU-12 Paveway
weapon-role-6 = Bombe à guidage laser : cibles durcies
# Mk 20 Rockeye
weapon-role-7 = Bombe à sous-munitions : cibles légères et étendues
# Durandal
weapon-role-8 = Bombe anti-piste
# Mk 82 LDGP
weapon-role-9 = Bombe lisse de 500 lb
# Mk 82 Snakeye
weapon-role-10 = Bombe freinée de 500 lb pour les largages à basse altitude
# Mk 20 Rockeye II
weapon-role-11 = Bombe à sous-munitions : blindés et cibles étendues
# Mk 122 Fireye
weapon-role-12 = Bombe incendiaire
# CBU-72 FAE
weapon-role-13 = Explosif air-carburant : cibles étendues
# Mk 35 incendiary
weapon-role-14 = Bombe à sous-munitions incendiaire
# ISCB-1 mines
weapon-role-15 = Mines d'interdiction de zone
# IR/optical camera
weapon-role-16 = Photos de reconnaissance de l'objectif
# 1900 lb fuel tank
weapon-role-17 = Carburant supplémentaire, transféré au largage
# Special cargo
weapon-role-18 = Ravitaillement ou cargaison pour la mission
# 20 mm cannon
weapon-role-19 = Le canon (pas une charge)
# AGM-114 Hellfire
weapon-role-20 = Missile antichar à guidage laser : vole vers le point visé par la nacelle

## Emploi de chaque arme (portées en km du HUD, altitudes en pieds)

employment-0 = Portée : 1-12 km, plus de face
employment-1 = Portée : 1-38 km, plus de face
employment-2 =
    Portée : 9-50 km
    Tir : 5 000-20 000 ft
employment-3 =
    Portée : 6-14 km (guidage classique : 13-14 km)
    Tir : 100-500 ft
employment-4 =
    Portée : 6-41 km
    Tir : 2 000-5 000 ft
employment-5 =
    Portée : 5-10 km
    Tir : 2 000-5 000 ft
employment-6 =
    Portée : de 1,5 km à 2,5 fois la hauteur, LOCK fixe (14 km depuis 15 000 ft, 18 km depuis 25 000 ft)
    Largage : 15 000-25 000 ft
employment-8 =
    Portée : 0,9-1,3 km avant la piste
    Largage : 200-500 ft
employment-9 =
    Portée : 5-11 km avant l'objectif
    Largage : 3 000-20 000 ft
employment-12 =
    Portée : 0,9-2,2 km avant l'objectif
    Largage : 100-500 ft
employment-16 = Portée : photos à 2-8 km (plus il y a d'adversaires, plus près), nez sur l'objectif
employment-18 = Portée : larguer à « Drop supplies now », à moins de 4 km de la zone de largage
employment-20 =
    Portée : 4-8 km
    Tir : 2 000-3 000 ft
employment-guided-cluster =
    Portée : de 1,5 km à 2,5 fois la hauteur, LOCK fixe (3,7 km depuis 3 000 ft, 6 km depuis 5 000 ft)
    Largage : 3 000-5 000 ft
employment-medium-retarded =
    Portée : 1,1-1,6 km avant l'objectif
    Largage : 300-1 000 ft
employment-low-retarded =
    Portée : 0,9-1,3 km avant l'objectif
    Largage : 200-500 ft

## Points d'emport

hardpoint-left-bay = Soute gauche
hardpoint-right-bay = Soute droite
hardpoint-left-wing-bay = Soute d'aile gauche
hardpoint-right-wing-bay = Soute d'aile droite
hardpoint-station-1-left-wingtip = Station 1, saumon d'aile gauche
hardpoint-station-2-left-outer-wing = Station 2, aile gauche extérieure
hardpoint-station-3-left-wing = Station 3, aile gauche
hardpoint-station-4-left-inner-wing = Station 4, aile gauche intérieure
hardpoint-station-5-centreline = Station 5, ventrale
hardpoint-station-6-right-inner-wing = Station 6, aile droite intérieure
hardpoint-station-7-right-wing = Station 7, aile droite
hardpoint-station-8-right-outer-wing = Station 8, aile droite extérieure
hardpoint-station-9-right-wingtip = Station 9, saumon d'aile droit
hardpoint-station-1-left-wingtip-rail = Station 1, rail de saumon gauche
hardpoint-station-2-left-outer-pylon = Station 2, pylône gauche extérieur
hardpoint-station-3-left-inner-pylon = Station 3, pylône gauche intérieur
hardpoint-station-4-right-inner-pylon = Station 4, pylône droit intérieur
hardpoint-station-5-right-outer-pylon = Station 5, pylône droit extérieur
hardpoint-station-6-right-wingtip-rail = Station 6, rail de saumon droit
hardpoint-tornado-left-wing-rail = Aile gauche, rail Sidewinder
hardpoint-tornado-left-wing-pylon = Pylône de l'aile gauche
hardpoint-tornado-left-shoulder-forward = Épaule gauche, avant
hardpoint-tornado-left-shoulder-aft = Épaule gauche, arrière
hardpoint-tornado-right-shoulder-aft = Épaule droite, arrière
hardpoint-tornado-right-shoulder-forward = Épaule droite, avant
hardpoint-tornado-right-wing-pylon = Pylône de l'aile droite
hardpoint-tornado-right-wing-rail = Aile droite, rail Sidewinder
hardpoint-a10-1-left-outer-wing = Station 1, aile gauche extérieure
hardpoint-a10-2-left-wing = Station 2, aile gauche
hardpoint-a10-3-left-wing = Station 3, aile gauche
hardpoint-a10-4-left-centre-wing = Station 4, aile gauche centrale
hardpoint-a10-5-left-fuselage = Station 5, fuselage gauche
hardpoint-a10-6-centreline = Station 6, axe
hardpoint-a10-7-right-fuselage = Station 7, fuselage droit
hardpoint-a10-8-right-centre-wing = Station 8, aile droite centrale
hardpoint-a10-9-right-wing = Station 9, aile droite
hardpoint-a10-10-right-wing = Station 10, aile droite
hardpoint-a10-11-right-outer-wing = Station 11, aile droite extérieure
hardpoint-av8b-1-left-rail = Station 1, rail Sidewinder gauche
hardpoint-av8b-3-left-middle-wing = Station 3, aile gauche intermédiaire
hardpoint-av8b-4-left-inboard-wing = Station 4, aile gauche intérieure
hardpoint-av8b-6-right-inboard-wing = Station 6, aile droite intérieure
hardpoint-av8b-7-right-middle-wing = Station 7, aile droite intermédiaire
hardpoint-av8b-9-right-rail = Station 9, rail Sidewinder droit
hardpoint-f22-left-side-bay = Soute latérale gauche (Sidewinder)
hardpoint-f22-left-main-bay = Soute principale, moitié gauche
hardpoint-f22-right-main-bay = Soute principale, moitié droite
hardpoint-f22-right-side-bay = Soute latérale droite (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Station 4, soute gauche, extérieure
hardpoint-f35c-5-left-inner-bay = Station 5, soute gauche, intérieure (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Station 7, soute droite, intérieure (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Station 8, soute droite, extérieure
hardpoint-fa18e-8-right-inner-wing = Station 8, aile droite intérieure
hardpoint-fa18e-10-right-outer-wing = Station 10, aile droite extérieure
hardpoint-fa18e-11-right-wingtip = Station 11, saumon d'aile droit
hardpoint-a6-1-left-outer-wing = Station 1, aile gauche extérieure
hardpoint-a6-2-left-inner-wing = Station 2, aile gauche intérieure
hardpoint-a6-4-right-inner-wing = Station 4, aile droite intérieure
hardpoint-a6-5-right-outer-wing = Station 5, aile droite extérieure
hardpoint-f14-1a-left-shoulder = Station 1A, rail d'épaule gauche
hardpoint-f14-1b-left-glove = Station 1B, pylône d'emplanture gauche
hardpoint-f14-2-left-nacelle = Station 2, nacelle gauche
hardpoint-f14-3-left-front-tunnel = Station 3, tunnel avant, gauche
hardpoint-f14-4-left-rear-tunnel = Station 4, tunnel arrière, gauche
hardpoint-f14-5-right-rear-tunnel = Station 5, tunnel arrière, droite
hardpoint-f14-6-right-front-tunnel = Station 6, tunnel avant, droite
hardpoint-f14-7-right-nacelle = Station 7, nacelle droite
hardpoint-f14-8b-right-glove = Station 8B, pylône d'emplanture droit
hardpoint-f14-8a-right-shoulder = Station 8A, rail d'épaule droit
hardpoint-f111-3a-left-rail = Station 3A, rail Sidewinder gauche
hardpoint-f111-3-left-outer-wing = Station 3, aile gauche extérieure
hardpoint-f111-4-left-inner-wing = Station 4, aile gauche intérieure
hardpoint-f111-5-right-inner-wing = Station 5, aile droite intérieure
hardpoint-f111-6-right-outer-wing = Station 6, aile droite extérieure
hardpoint-f111-6a-right-rail = Station 6A, rail Sidewinder droit
hardpoint-f4-1-left-outboard = Station 1, pylône extérieur gauche
hardpoint-f4-2a-left-outer-rail = Station 2A, rail Sidewinder extérieur gauche
hardpoint-f4-2-left-inboard = Station 2, pylône intérieur gauche
hardpoint-f4-2b-left-inner-rail = Station 2B, rail Sidewinder intérieur gauche
hardpoint-f4-3-left-forward-well = Station 3, logement Sparrow avant gauche
hardpoint-f4-4-left-aft-well = Station 4, logement Sparrow arrière gauche
hardpoint-f4-5-centreline = Station 5, ventrale
hardpoint-f4-6-right-aft-well = Station 6, logement Sparrow arrière droit
hardpoint-f4-7-right-forward-well = Station 7, logement Sparrow avant droit
hardpoint-f4-8b-right-inner-rail = Station 8B, rail Sidewinder intérieur droit
hardpoint-f4-8-right-inboard = Station 8, pylône intérieur droit
hardpoint-f4-8a-right-outer-rail = Station 8A, rail Sidewinder extérieur droit
hardpoint-f4-9-right-outboard = Station 9, pylône extérieur droit
hardpoint-f15e-2a-left-outer-rail = Station 2A, rail missile extérieur gauche
hardpoint-f15e-2-left-wing = Station 2, pylône d'aile gauche
hardpoint-f15e-2b-left-inner-rail = Station 2B, rail missile intérieur gauche
hardpoint-f15e-lcft-outer = Réservoir conforme gauche, rangée extérieure
hardpoint-f15e-lcft-inner = Réservoir conforme gauche, rangée intérieure
hardpoint-f15e-3c-left-forward-cft = Station 3C, réservoir conforme gauche, missile avant
hardpoint-f15e-4c-left-aft-cft = Station 4C, réservoir conforme gauche, missile arrière
hardpoint-f15e-7c-right-aft-cft = Station 7C, réservoir conforme droit, missile arrière
hardpoint-f15e-6c-right-forward-cft = Station 6C, réservoir conforme droit, missile avant
hardpoint-f15e-rcft-inner = Réservoir conforme droit, rangée intérieure
hardpoint-f15e-rcft-outer = Réservoir conforme droit, rangée extérieure
hardpoint-f15e-8b-right-inner-rail = Station 8B, rail missile intérieur droit
hardpoint-f15e-8-right-wing = Station 8, pylône d'aile droit
hardpoint-f15e-8a-right-outer-rail = Station 8A, rail missile extérieur droit
hardpoint-c5-hold = Soute (palettes de largage)
hardpoint-ch47-cabin = Cabine (parachutistes)
weapon-role-21 = Air-air, guidage infrarouge, très courte portée
employment-21 = Portée : 1-6 km, plus loin de face
loadout-none-in-stock = (plus en stock)
loadout-empties = Vide la station { $stations } une fois chargé
loadout-empties-two = Vide les stations { $first } et { $second } une fois chargé
hardpoint-oh58-left-pylon = Pylône d'armement gauche
hardpoint-oh58-right-pylon = Pylône d'armement droit
hardpoint-mh60r-left-outer = Point d'emport extérieur gauche (lanceur Hellfire)
hardpoint-mh60r-left-inner = Point d'emport intérieur gauche
hardpoint-mh60r-right-inner = Point d'emport intérieur droit
hardpoint-typhoon-5-left-front-fuselage = Station 5, fuselage gauche, avant
hardpoint-typhoon-6-left-rear-fuselage = Station 6, fuselage gauche, arrière
hardpoint-typhoon-7-centreline = Station 7, axe
hardpoint-typhoon-8-right-rear-fuselage = Station 8, fuselage droit, arrière
hardpoint-typhoon-9-right-front-fuselage = Station 9, fuselage droit, avant
hardpoint-typhoon-10-right-inner-wing = Station 10, aile droite intérieure
hardpoint-typhoon-11-right-wing = Station 11, aile droite
hardpoint-typhoon-12-right-wing = Station 12, aile droite
hardpoint-typhoon-13-right-outer-wing = Station 13, aile droite extérieure
weapon-role-22 = Nacelle de mitrailleuse : tire comme le canon, dans l'axe du nez
employment-22 = Portée : jusqu'à 1,5 km, 500 cartouches par nacelle
weapon-role-23 = Arme à fusée sensorielle : quarante skeets tirent vers le bas sur les véhicules
employment-23 =
    Guidée vers le point marqué avec le pod de désignation au largage
    Largage : au-dessus de l'altitude d'ouverture réglée sur la page SMS (500-3 000 ft)
weapon-role-24 = Torpille légère : descend sous parachute, cherche sous l'eau et se guide sur un sous-marin
employment-24 =
    Programmée sur la page WPN de l'opérateur capteurs : cap, délai d'activation, schéma de recherche
    Largage : au-dessus de l'eau, sous 300 ft et 100 kt
weapon-role-25 = Missile d'attaque au sol à distance de sécurité : vole jusqu'à sa cible, puis le pilote le guide grâce à l'image de son autodirecteur
employment-25 =
    Programmé sur la page SLAM : altitude de croisière, distance d'activation de l'autodirecteur, cible principale ou secondaire
    Portée : jusqu'à 250 km, quatre en vol à la fois
weapon-role-26 = Bombe planante : plane jusqu'au point désigné, sa portée croît avec l'altitude et la vitesse de largage
employment-26 =
    Visée sur le point de la nacelle ou l'accrochage sol, sinon l'objectif principal
    Portée : environ 20 km à basse altitude, jusqu'à 130 km de haut ; la défense aérienne peut l'abattre
weapon-role-27 = Leurre aéroporté : présente la signature d'un avion à la défense aérienne et attire ses missiles
employment-27 =
    Vole jusqu'au point désigné, puis tout droit jusqu'à 10 minutes
    Inoffensif pour les cibles
weapon-role-28 = Parachutistes : un stick de soldats à larguer sur un lieu qu'ils prennent
employment-28 =
    Par les portes du C-5 (deux sticks) ou la rampe du CH-47 (un stick) au-dessus de la zone de saut
    Saut entre 500 et 1500 ft sol, sous 150 kt ; la plupart d'un stick doit atterrir dans la zone
weapon-role-29 = Nacelle de brouillage tactique : réduit les radars visés à leur portée de percée
employment-29 =
    Réglée sur la page JAM : un radar ou un secteur par nacelle, marche ou arrêt
    Brouiller vous rend visible de plus loin
weapon-role-30 = Dispenseur d'attaque d'aérodrome : sème des bombettes de cratérisation et des mines antichars sous parachute sur une bande de 500 m
employment-30 =
    Reste sur le pylône et largue pendant deux secondes ; volez en palier et bas au-dessus de l'objectif
    Depuis 1000 ft sol au plus ; trois cratères ferment une piste, les mines attendent les véhicules
weapon-role-31 = Roquettes de 70 mm non guidées en panier : par paires ou en salves contre véhicules et troupes à découvert
employment-31 =
    Visez avec le réticule roquettes (CCIP) : il montre où tombe une roquette tirée maintenant
    Appuyez pour une paire, maintenez pour une salve ; idéal en piqué léger à moins de 4 km
weapon-role-32 = Roquettes de 70 mm guidées laser : chacune se dirige vers la tache laser de la nacelle
employment-32 =
    Pointez la nacelle de désignation sur la cible et tirez dans l'axe ; elles virent vers la tache
    Jusqu'à 6 km ; gardez la nacelle sur la cible jusqu'à l'impact
weapon-role-33 = Bombe lisse de 1000 lb
weapon-role-34 = Bombe lisse de 2000 lb
weapon-role-35 = Missile antiradar : radars et sites SAM, à courte portée
employment-35 =
    Portée : 9-20 km
    Tir : 3 000-10 000 ft
weapon-role-36 = Roquettes de 127 mm non guidées en panier : par paires ou en salves contre véhicules et troupes à découvert
employment-36 =
    Visez avec le réticule roquettes (CCIP) : il montre où tombe une roquette tirée maintenant
    Appuyez pour une paire, maintenez pour une salve ; idéal en piqué léger à moins de 6 km
weapon-role-37 = Missile antiradar dérivé du Sidewinder : radars et sites SAM, depuis un hélicoptère ou à basse altitude
employment-37 =
    Portée : 1-10 km
    Sous 1 000 ft, il cabre puis plonge sur le radar par le dessus
# AIM-54C Phoenix
weapon-role-38 = Air-air, guidage radar, longue portée : jusqu'à six cibles à la fois
employment-38 =
    Portée : 2-76 km, plus de face
    Le radar le guide sur sa piste ; son propre autodirecteur dès 10 nm (PH ACT : dès le rail)
# AIM-7M Sparrow
weapon-role-39 = Air-air, autoguidage radar semi-actif, moyenne portée
employment-39 =
    Portée : 1-31 km, plus de face
    Gardez la poursuite monocible du radar jusqu'à l'impact
# AIM-174B
weapon-role-40 = Air-air, guidage radar, longue portée
employment-40 = Portée : 3-112 km, plus de face
# ALARM
weapon-role-41 = Missile antiradar avec mode d'attente : radars et sites SAM
employment-41 =
    Portée : 9-32 km contre un radar verrouillé
    Sinon il monte au-dessus du point, reste 30 s sous son parachute et plonge sur un radar qui s'allume en dessous
# MICA IR
weapon-role-42 = Air-air, guidage infrarouge, moyenne portée
employment-42 = Portée : 1-22 km, plus de face
# MICA EM
weapon-role-43 = Air-air, guidage radar, moyenne portée
employment-43 = Portée : 1-36 km, plus de face
# AASM Hammer
weapon-role-44 = Bombe planante propulsée : plane jusqu'au point désigné, sa portée croît avec l'altitude et la vitesse de largage
employment-44 =
    Visée sur le point de la nacelle ou l'accrochage sol, sinon l'objectif principal
    Portée : environ 14 km à basse altitude, jusqu'à 55 km de haut ; la défense aérienne peut l'abattre
# Meteor
weapon-role-45 = Air-air, guidage radar, longue portée
employment-45 = Portée : 1-72 km, plus de face
# ASRAAM
weapon-role-46 = Air-air, guidage infrarouge, courte portée
employment-46 = Portée : 1-27 km, plus de face
loadout-wingmen = AILIERS
    .facts = 1 à 3 ailiers IA du même avion avec le même armement décollent avec vous en échelon (ou vous rejoignent en l'air) et volent en V ; le menu radio ({ KEY("RadioMenu") }) leur donne leurs ordres

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Recueillir du renseignement sur une cible suivie au DLIR
employment-sigint =
    Choisir SIGINT POD ; Entrée active ou coupe la collecte.
    Ouvrir la soute et garder la cible de reconnaissance accrochée au DLIR, à portée de collecte.
    Masquage, mémoire, perte de suivi, météo et trappes fermées suspendent la collecte ; la progression est gardée pour chaque cible.
    La portée et la durée requises dépendent de la difficulté ; la progression s'affiche sur le MFD central.
