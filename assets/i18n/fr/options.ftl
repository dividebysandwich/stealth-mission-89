# La fenêtre OPTIONS (src/options.rs) et ses pages du menu en vol.

options-title = OPTIONS
options-tab-game = JEU
options-tab-graphics = GRAPHISMES
options-tab-sound = SON
options-tab-controls = COMMANDES
options-footer = Enregistré pour les prochains vols ; les réglages de réalisme se choisissent à chaque partie

## JEU

options-section-language = Langue
options-section-classic-modern = Classique / Moderne
options-hud = HUD
    .facts =
        Moderne : HUD haute résolution vert façon F-16, avec les modes NAV, AA et AG
        Classique : le HUD de l'ère DOS
options-avionics = Avionique
    .facts =
        Moderne : pages MFD façon F-16 sur chaque MFD (situation, HARM, nacelle de désignation, carte, emports) avec un curseur mobile
        Classique : carte et TAC à gauche, caméra, WAY, WPN et ORD à droite
options-flight-model = Modèle de vol
    .facts =
        Moderne : modèle de vol aérodynamique avec commandes de vol électriques : le manche commande les vitesses de tangage et de roulis ; relâché, le nez reste en place et la trajectoire est tenue
        Classique : un modèle de vol de l'ère DOS
options-section-flying = Pilotage
options-auto-trim = Trim automatique
    .facts =
        Manche relâché, le trim tient l'assiette où vous l'avez laissée
        Hélicoptères : le nez ne se lève plus avec la vitesse ; jets : compense les gouvernes endommagées
        Trim manuel : Alt + flèches, Alt + Origine le recentre
options-keep-time-accel = Garder l'accélération
    .facts =
        L'accélération ne se coupe plus quand vous êtes détecté, larguez une arme ou êtes abattu
        Seuls le bouton TIME et { KEY("TimeAccel") } / { KEY("TimeNormal") } la modifient
options-tooltips = Tooltips du cockpit
    .facts = Ce qu'est une commande ou un écran du cockpit, sous la souris ou un doigt en VR
options-kill-cam = Caméra de destruction
    .facts = Quelques secondes de ce que votre arme a détruit (pas à basse altitude, sous missile ni en VR)
options-hit-feedback = Retour d'impact
    .facts = Quand votre arme détruit quelque chose : un signal de confirmation, une liste des destructions et une secousse du manche, des manettes VR ou de la manette
options-player-labels = Noms des joueurs
    .facts = Multijoueur : le nom des autres pilotes au-dessus de leur avion, quelle que soit la distance
options-unit-icons = Icônes des unités
    .facts = Signes au-dessus des avions, véhicules et navires en vue : nature, type, distance (km), bleu les nôtres, rouge l'ennemi. La taille des noms règle la leur
options-label-size =
    .facts =
        Taille des noms des joueurs
        50 % : par défaut
options-seat-height = Hauteur du siège
    .facts =
        La hauteur à laquelle vous êtes assis dans le cockpit, à l'écran et en VR
        0 cm : la hauteur des yeux normale de l'appareil
options-section-vr-size = Taille du cockpit en VR
options-vr-size =
    .facts =
        Taille du cockpit (et du monde) dans le casque
        100 % : taille réelle
options-section-updates = Mises à jour
options-update-check = Rechercher les nouvelles versions
    .facts =
        Demande à stealth-mission.com à chaque démarrage s'il existe une version plus récente
        Le menu principal l'affiche. Rien n'est téléchargé
options-section-gif = Enregistrement GIF
options-gif-size = TAILLE
options-gif-rate = CADENCE
options-gif-scale-100 =
    .facts = La pleine résolution de la fenêtre : fichiers volumineux
options-gif-scale-25 =
    .facts = Petits fichiers
options-gif-rate-50 =
    .facts = Seulement si le jeu tourne à 100 fps ou plus (une image sur deux est capturée)
options-gif-hint = F12 (sauf réaffectation) démarre et arrête ; enregistré dans votre dossier Images

## GRAPHISMES

options-section-rendering = Rendu
options-shaders = Shaders
    .facts =
        Moderne : ombrage directionnel discret, brume de distance douce
        Classique : ombrage plat
options-shadows = Ombres
    .facts =
        Moderne : ombres du soleil dans le cockpit et le monde (coûte du temps GPU)
        Classique : pas d'ombres
options-point-lights = Lumières ponctuelles
    .facts =
        Moderne : éclairage du cockpit et des écrans ; explosions, panaches et feux de piste éclairent la scène
        Classique : lumière du soleil et du ciel seulement
options-time-of-day = Heure du jour
    .facts =
        Moderne : le soleil et la lune suivent l'horloge de la mission, le ciel s'assombrit et s'éclaircit avec le soleil ; étoiles et phase de la lune la nuit
        Moderne : le clair de lune règle à quelle distance les pilotes ennemis vous voient la nuit (2 km sans lune, 4 km sous la pleine lune)
        Classique : un lent changement de couleurs et un soleil fixe
options-msaa = Anticrénelage (MSAA)
    .facts =
        Bords lissés : MSAA 4x, 2x en VR (coûte du temps GPU)
        Désactivé : bords de pixels nets
options-section-display = Affichage
options-fullscreen = Plein écran
    .facts = La fenêtre remplit l'écran (aussi Alt Entrée ou F11)
options-window-size = Taille de la fenêtre
    .facts =
        La taille de la fenêtre en pixels hors du plein écran, gardée pour le prochain démarrage. La liste donne les tailles qui tiennent sur cet écran
        Maximum : tout le bureau, sans couvrir la barre des tâches
options-window-size-maximum = Maximum
options-window-size-forced = Désactivée tant que le plein écran est actif
options-vsync = Synchronisation verticale
    .facts = Les images attendent le rafraîchissement de l'écran : pas de déchirure. Désactivée : autant d'images que l'ordinateur en dessine
options-fps-cap = Limite d'images
    .facts = Au plus tant d'images par seconde : moins d'énergie, de chaleur et de bruit (portables)
options-fps-cap-off = Désactivé
options-fps-cap-vr = En VR, le casque fixe la cadence d'images
options-ui-scale = Taille des menus
    .facts = La taille des menus et des fenêtres, dans la limite de l'écran. 100 % : leur taille propre
options-preset = Préréglage
options-preset-low = Bas
    .facts = Ombrage classique, nuages simples, sans effets coûteux : pour les ordinateurs lents
options-preset-medium = Moyen
    .facts = Ombrage moderne, nuages moyens, sans anticrénelage, brume ni ombres de nuages
options-preset-high = Élevé
    .facts = Les réglages d'un nouveau joueur : ombrage moderne, anticrénelage, effets actifs
options-preset-ultra = Ultra
    .facts = Tout activé : ombres, lumières ponctuelles, les meilleurs nuages et tous les effets, 15 km de paysage
options-preset-custom = (personnalisé)
options-detect = DÉTECTER
    .facts = Mesure la cadence de cet ordinateur depuis Élevé et baisse les détails jusqu'à ce que le menu soit fluide (quelques secondes)
options-reset = RÉINITIALISER L'ONGLET
    .facts = Les réglages de cet onglet reviennent aux valeurs par défaut (demande d'abord)
options-reset-confirm = RÉINITIALISER { $tab } ?
    .text = Ces réglages reviennent à ceux d'un nouveau joueur. La langue, les voix et les touches restent.
options-auto-detail = Détail automatique du décor (VR)
    .facts =
        Dans le casque, la portée des villes, forêts et champs diminue quand les images prennent du retard et revient quand il reste du temps
        Les réglages graphiques restent tels que choisis
options-sun-moon = Soleil et lune
    .facts =
        Le soleil dans le ciel le jour, la lune et les étoiles la nuit
        La lune montre la phase de la mission
options-scenery-distance = Distance du décor
    .facts = Villes lointaines : 7–30 km ; champs : 24–30 km. Les distances des arbres restent inchangées. Le détail automatique en VR peut réduire les distances du décor.
options-city-light-distance = Distance des lumières urbaines
    .facts = Lampadaires, fenêtres et balises des bâtiments, indépendamment de la distance du décor. La météo peut limiter la visibilité.
options-render-scale = Échelle de rendu
    .facts = Dessine la vue 3D à une résolution plus basse et l'étire à la fenêtre : plus rapide sur les cartes graphiques lentes et les écrans haute résolution, un peu plus flou. Les menus restent nets. Pas en RV.
options-render-scale-forced = Pleine résolution tant que Pixelize (Rétro) est activé
options-cloud-quality = Nuages
cloud-quality-auto = Auto
    .facts = Faible en VR, élevée à l'écran ; règle aussi le détail des explosions
cloud-quality-billboard = Billboard
    .facts = Nuages plats tournés vers l'œil au lieu de nuages volumétriques (le plus rapide)
cloud-quality-polygon = Polygones
    .facts = Polygones à ombrage plat, le ciel couvert aussi, et sans cirrus : comme dans les vieux simulateurs de vol DOS
cloud-quality-low = Faible
    .facts = Nuages grossiers au tiers de la résolution (le plus rapide)
cloud-quality-medium = Moyenne
    .facts = Moitié de la résolution, détails plus fins
cloud-quality-high = Élevée
    .facts = Pleine résolution, détails les plus fins et ombre propre (coûte du temps GPU)
cloud-quality-ultra = Ultra
    .facts = Couche nuageuse, cumulus et orages en volumes que l’on traverse (le plus coûteux pour le GPU)

## SON

options-section-volume = Volume
options-volume-master = Général
    .facts = Tous les sons
options-volume-engine = Moteur
    .facts = Votre moteur ou votre rotor, et les appareils entendus autour de vous
options-volume-effects = Effets
    .facts = Armes, explosions, train, radio et le reste
options-volume-warnings = Alarmes
    .facts = Alarme de décrochage, alertes radar et missile, sirène d'incendie, tonalités du Sidewinder
options-volume-rwr = RWR
    .facts = Les tonalités d'alerte radar, en part du volume des alarmes
options-section-rwr-tones = Tonalités d'alerte radar
rwr-tones-all = TOUTES
    .facts = Un radar qui vous illumine, chaque balayage qui vous détecte, les tirs de missiles
rwr-tones-detect = DÉTECTION SEULE
    .facts =
        Une tonalité quand un radar vous détecte (de nouveau après que les radars vous ont lâché un moment)
        Et les tirs de missiles
rwr-tones-launch = TIRS SEULS
    .facts = Seulement les missiles tirés sur vous
rwr-tones-off = AUCUNE
    .facts = Aucune tonalité d'alerte radar (les voyants et les écrans avertissent toujours)
options-section-cockpit = Cockpit
options-low-pass = Filtre passe-bas du moteur
    .facts =
        Dans l'appareil, le moteur sonne étouffé (la verrière et le casque coupent les aigus)
        Désactivé : le même son qu'à l'extérieur

## COMMANDES

options-section-bindings = Affectations
options-keys-joystick = TOUCHES ET JOYSTICK
    .facts =
        Affecter les touches, les axes et les boutons du joystick et du HOTAS
        Enregistré pour les prochains vols
options-mfd-panels = PANNEAUX MFD
    .facts =
        Vos propres MFD : les moniteurs qui affichent les écrans du cockpit, et leurs boutons
options-section-mouse-flight = Pilotage à la souris
mouse-flight-relative = Relatif
    .facts = La souris déplace un point de pilotage à l'écran : au centre vous volez droit, plus loin vous tournez plus vite
mouse-flight-absolute = Absolu
    .facts = L'avion roule et tangue tant que la souris bouge, et s'arrête avec elle
options-section-head-tracking = Suivi de la tête et des yeux
options-head-tracking = Suivi de la tête et des yeux
    .facts =
        Votre tête tourne et déplace la vue dans le cockpit (sur écran ; en VR, c'est le casque)
        Programme de suivi (OpenTrack...) : sortie FreeTrack, ou UDP vers 127.0.0.1 port 4242
        Origine : la position actuelle de la tête devient le centre
options-tracking = Suivi actif ({ $source })
options-no-tracker = Aucun suivi détecté : lancez le programme de suivi

## EFFECTS

options-section-effects = Effets
options-section-retro = Rétro
effect-shake = Secousses de la caméra
    .facts =
        La vue tremble avec le canon, les explosions proches, le buffeting de décrochage, les posés et la piste
        VR : le cockpit vibre, votre tête reste immobile
effect-flashes = Éclairs de combat
    .facts =
        Les tirs de DCA, explosions et départs de missiles éclairent un instant les nuages, le sol et le cockpit
effect-barrage = Barrage nocturne
    .facts =
        Guerre conventionnelle de nuit : les canons des villes tirent des traçantes à l'aveugle dans le ciel, des projecteurs balaient le ciel
        Les drones ennemis au-dessus d'une ville sont pris par ses projecteurs et attirent le tir de ses canons
        Pour l'effet seulement : le barrage ne touche rien
effect-cockpit-night = Éclairage nocturne du cockpit
    .facts =
        Un faible éclairage rouge dans le cockpit à la nuit tombée (bleu-vert sous les jumelles)
        Le voyant d'alerte générale pulse en ambre sur le tableau tant qu'une alarme est active
effect-cockpit-sky = Lumière du ciel dans le cockpit
    .facts =
        Le ciel éclaire le cockpit par le haut et le sol par le bas, pas uniformément
        Virer ou s'incliner change les surfaces qui captent la lumière
effect-cockpit-occlusion = Occlusion ambiante du cockpit
    .facts =
        Assombrit le cockpit là où ses propres pièces cachent le ciel : le plancher, sous l'auvent
        Calculée au chargement du cockpit
effect-screen-glare = Soleil sur les écrans
    .facts =
        Le soleil et le ciel se reflètent dans le verre des écrans et en délavent l'image
        À l'ombre de l'auvent, ils restent nets
effect-dial-glass = Verre des instruments
    .facts =
        Le soleil scintille et le ciel se reflète dans le verre des instruments
        Pas à l'ombre de l'auvent
effect-nvg = Jumelles de vision nocturne
    .facts =
        Les lumières vives forment des halos, l'image est plus granuleuse dans l'obscurité
        Bureau : le champ de vision rond des jumelles
effect-snow = Neige
    .facts =
        Au-dessus de l'isotherme zéro, les orages donnent de la neige au lieu de la pluie : bas en hiver nordique, haut en été
effect-mist = Brume au sol
    .facts =
        Shaders modernes : de la brume couvre les basses terres et la mer à l'aube, au crépuscule et la nuit
        Fine dans les déserts, absente par orage
effect-cloud-shadows = Ombres des nuages
    .facts =
        Shaders modernes : les ombres des nuages sur le sol en dessous
effect-ground-detail = Détail du sol
    .facts =
        Shaders modernes : le sol plat montre sa surface de près
        Rangs de culture dans les champs, touffes dans l'herbe, grain du béton et du bitume
effect-city-lights = Lumières des villes
    .facts =
        Shaders modernes : la nuit, les villes scintillent de lumières douces, plus denses au centre
        Les immeubles montrent des fenêtres éclairées
effect-world-light = Éclairage du monde
    .facts =
        Shaders modernes : le soleil éclaire le monde de sa propre couleur, le ciel et le sol éclaircissent les ombres
        La peinture des avions brille et reflète le ciel, la brume s'illumine vers le soleil
effect-glass = Reflets sur le verre
    .facts =
        Shaders modernes : le verre reflète le ciel
        Verrières, fenêtres et tours de verre captent l'éclat du soleil et de la lune
effect-water = Reflets sur l'eau
    .facts =
        Shaders modernes : la mer et les lacs reflètent le ciel dans leurs vagues
        La lumière du soleil et de la lune scintille sur l'eau
        Sur une eau calme vue sous un angle rasant, les navires, la côte et les avions s'y reflètent aussi (ordinateur)
effect-ocean-waves = Océan simulé
    .facts =
        Avec les reflets de l'eau : les vagues du large simulées d'après le spectre du vent
        Une vraie houle autour de l'avion, navires et porte-avions la suivent
        Désactivé : la mer ridée plus légère, pour le Steam Frame et les téléphones
effect-vapour = Vapeur et souffle du rotor
    .facts =
        En virage serré, de la vapeur se forme aux bouts d'aile
        Près de la vitesse du son, un cône de vapeur enveloppe l'avion
        Un hélicoptère en vol stationnaire bas soulève de la poussière, ou des embruns au-dessus de l'eau
        Les véhicules en mouvement soulèvent de la poussière derrière eux
effect-polygon-explosions = Explosions polygonales
    .facts =
        Grandes explosions en polygones plats, comme dans les premiers simulateurs 3D : feu jaune et rouge, fumée grise
        Au lieu des explosions volumétriques ou des bouffées, quelle que soit la qualité des nuages
effect-night-sky = Ciel nocturne
    .facts =
        Des étoiles filantes de temps en temps, les étoiles basses sur l'horizon scintillent
        Les aurores boréales au-dessus du Cap Nord
effect-vga = Couleurs VGA
    .facts =
        Le look de 1989 avec l'ombrage moderne : 256 couleurs à la fois, comme sur une carte VGA, en aplats au lieu de dégradés doux
effect-scanlines = Lignes de balayage
    .facts =
        Les lignes de balayage d'un moniteur cathodique (pas en VR)

## LANGUAGE NAMES

lang-name-en = anglais
lang-name-bg = bulgare
lang-name-zh-Hans = chinois (simplifié)
lang-name-hr = croate
lang-name-cs = tchèque
lang-name-da = danois
lang-name-nl = néerlandais
lang-name-et = estonien
lang-name-fi = finnois
lang-name-fr = français
lang-name-de = allemand
lang-name-el = grec
lang-name-hu = hongrois
lang-name-id = indonésien
lang-name-ga = irlandais
lang-name-it = italien
lang-name-ja = japonais
lang-name-ko = coréen
lang-name-lv = letton
lang-name-lt = lituanien
lang-name-mt = maltais
lang-name-pl = polonais
lang-name-pt-BR = portugais (Brésil)
lang-name-ro = roumain
lang-name-ru = russe
lang-name-sk = slovaque
lang-name-sl = slovène
lang-name-es = espagnol
lang-name-sv = suédois
lang-name-uk = ukrainien

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Langue du navigateur : { $language }. Jouer dans cette langue ?
language-offer-yes = Oui
language-offer-no = Non
language-offer-never = Ne plus me demander
detail-benchmark-lowered = Le niveau de détail graphique a été réduit pour s'adapter à la fréquence d'images de cet appareil. OPTIONS > GRAPHISMES permet de le relever.
effect-sunbeams = Rayons de soleil
    .facts =
        Des rayons de soleil passent entre les trouées d'une couverture nuageuse fragmentée
options-msaa-forced = Désactivée tant que la pixelisation (rétro) est active
options-volume-radio = Radio
    .facts = Les autres joueurs qui parlent à la radio coop, et l'ATC parlé
options-volume-atc = Voix ATC
    .facts = Les appels ATC parlés, dans le volume de la radio
options-volume-music = Musique
    .facts = La musique du menu principal
options-radio-ducking = Atténuation radio
    .facts = De combien le moteur et les effets baissent pendant qu'une voix parle à la radio (ATC, ailier, autres joueurs). 0 % : pas du tout
options-section-atc = ATC parlé
options-section-radio = Radio coop
options-push-to-talk = Appuyer pour parler
    .facts =
        Maintenez la touche de parole (Verr. Maj, ou un bouton de joystick ou de VR associé à PTT) et tous les joueurs vous entendent
        Le micro s'ouvre la première fois que vous appuyez
options-mic-gain = GAIN MICRO
    .facts =
        Le volume de votre micro à l'émission
        100 % : tel quel
options-mic-default = Par défaut
options-voice-text-only = texte seul
options-voices-line = Contrôleurs : { $controllers }   Pilote : { $pilot }
options-voices = VOIX
    .facts =
        Télécharger des voix pour les appels radio, les supprimer
        Choisir celles des contrôleurs et la vôtre, et les écouter
options-voices-web = Texte seul dans le navigateur
options-radio-english = Messages radio en anglais
    .facts = Le menu radio et les échanges du panneau des messages en anglais, tels que les voix les disent
options-tracking-mouse = Vue souris pendant le tracking
    .facts =
        Activé : le bouton droit de la souris tourne et zoome toujours la vue du cockpit
        Désactivé : tant que le tracker émet, le bouton droit de la souris ne fait rien dans le cockpit
options-tracking-level = Vue horizontale pendant le tracking
    .facts =
        Activé : tant que le tracker émet, la vue avant du cockpit regarde à l'horizontale
        Désactivé : la vue avant reste inclinée vers le tableau de bord
options-tracking-zoom = Zoom en se penchant
    .facts =
        Oui : penchez-vous vers l'écran pour zoomer, en arrière pour élargir la vue (se pencher ne déplace plus l'œil)
        Non : se pencher déplace l'œil dans le cockpit
options-tracking-fov-default = Champ de vision, centré
options-tracking-fov-min = Champ de vision, penché en avant
options-tracking-fov-max = Champ de vision, penché en arrière
options-atc = Contrôle aérien
    .facts =
        Appels radio de la tour, de l'approche et du GCA sur les aérodromes amis
        Autorisation de décollage, break et guidage GCA par nuages bas ou mauvaise visibilité
        L'officier d'appontage du porte-avions : appel « ball », corrections et remises des gaz
options-pixel-block = Taille des blocs de la pixelisation
    .facts = Le côté d'un bloc, en pixels d'écran (2 : fin, 5 : grossier)
effect-pixelize = Pixelisation
    .facts =
        Toute la vue 3D (terrain, avions, bâtiments, cockpit) en gros pixels carrés, comme sur un PC MS-DOS ; les menus et les tooltips restent nets (pas en VR)
        Le curseur règle la taille d'un bloc, en pixels d'écran (2 : fin, 5 : grossier)
        L'anticrénelage est désactivé tant qu'elle est active
        Les quatre interrupteurs en dessous laissent le HUD, le cockpit, les MFD, instruments et planchette, ou les nuages et le ciel nets
effect-sharp-hud = Sans HUD
    .facts =
        Pixelisation : le HUD (et l'affichage du casque) est dessiné net par-dessus la vue pixelisée, pour que ses symboles fins restent lisibles
effect-sharp-cockpit = Sans cockpit (boutons, interrupteurs...)
    .facts =
        Pixelisation : le panneau, le cadre, le siège, les boutons, les interrupteurs, le manche et la manette des gaz du cockpit sont dessinés nets
effect-sharp-gauges = Sans MFD, instruments ni planchette
    .facts =
        Pixelisation : les MFD, la boule d'attitude, les instruments, les voyants, les affichages, les étiquettes et la planchette sont dessinés nets
effect-sharp-sky = Sans nuages ni ciel
    .facts =
        Pixelisation : les nuages et le ciel restent lisses
options-needs-pixelize = Nécessite la Pixelisation
options-needs-cockpit-lighting = Nécessite les Ombres ou les Lumières ponctuelles
options-needs-shadows = Nécessite les Ombres
