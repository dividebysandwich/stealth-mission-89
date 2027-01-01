# Missions personnalisées : MISSION PERSONNALISÉE du menu principal, la liste des missions du joueur et
# l'éditeur de missions (src/custom_mission/), et le briefing d'une mission personnalisée
# (crates/stealth-mission/src/custom.rs).

## Menu principal

menu-custom-mission = MISSION PERSONNALISÉE
    .facts =
        Des missions que vous créez vous-même dans l'éditeur de missions
        Placez les unités, tracez leurs routes, choisissez les cibles
        Enregistrez-les, exportez-les et importez-les sous forme de fichiers

## La liste

cust-list-note = VOS MISSIONS
cust-none = Aucune mission personnalisée pour l'instant. Appuyez sur NOUVELLE pour en créer une.
cust-unnamed = (sans nom)
cust-row = { $theater } · { $date } { $time } · { $units } unités
cust-row-issues = { $count ->
    [one] { $count } point à corriger avant de pouvoir la voler
   *[other] { $count } points à corriger avant de pouvoir la voler
}
cust-unreadable = Lecture impossible : { $error }
cust-new = NOUVELLE
    .facts =
        Une nouvelle mission dans l'éditeur
cust-edit = MODIFIER
    .facts =
        Ouvre la mission dans l'éditeur
cust-copy = COPIER
    .facts =
        Enregistre une copie de la mission sous un nouveau nom
cust-delete = SUPPRIMER
    .facts =
        Supprime la mission (demande d'abord)
cust-delete-confirm = VRAIMENT SUPPRIMER
cust-export = EXPORTER
    .facts =
        Écrit la mission dans un fichier JSON à partager
cust-import = IMPORTER
    .facts =
        Lit une mission depuis un fichier JSON
        Sur ordinateur : depuis le dossier des exports, ou déposez un fichier sur la fenêtre
cust-fly = VOLER
    .facts =
        Vole la mission
    .issues = Corrigez d'abord ce que l'éditeur indique
cust-exported = Exportée vers { $path }
cust-downloaded = Exportée : le navigateur enregistre le fichier
cust-copied = Copiée dans le presse-papiers
cust-import-none = Aucun fichier JSON à importer dans { $path }
cust-import-pick = Choisissez un fichier à importer :
cust-paste = Collez le JSON de la mission :
cust-imported = « { $name } » importée
cust-import-failed = Import impossible : { $error }

## L'éditeur

cust-editor = ÉDITEUR DE MISSIONS
cust-unsaved = NON ENREGISTRÉE
cust-name = Nom
    .hint = Nom de la mission
cust-save = ENREGISTRER
    .facts =
        Enregistre la mission parmi vos missions
    .unnamed = Donnez d'abord un nom à la mission
cust-saved = Enregistrée
cust-leave-unsaved = La mission a des modifications non enregistrées.
cust-leave = QUITTER SANS ENREGISTRER
cust-theater-clears = Un autre théâtre ou une autre époque retire les unités, les camps des aérodromes et les cibles.
cust-change-theater = CHANGER
cust-page-mission = MISSION
cust-page-units = UNITÉS
cust-date = Date
cust-year = A
cust-month = M
cust-day = J
cust-defences = Défenses du théâtre
    .switch = DÉFENSES DU THÉÂTRE
    .facts =
        Les sites SAM propres au théâtre et les canons autour des lieux de l'ennemi
        Chaque site dans le camp de son aérodrome le plus proche
cust-briefing = Briefing
    .hint = Ce qu'on dit au pilote avant le vol
cust-help-mission = Choisissez ici le théâtre, la date et la météo, puis placez les unités sur la page UNITÉS. Cliquez sur un aérodrome de la carte pour choisir son camp.
cust-blue = BLEU
cust-red = ROUGE
cust-cat-player = Votre appareil
cust-cat-aircraft = Avions
cust-cat-helicopters = Hélicoptères
cust-cat-air-defence = Défense aérienne
cust-cat-armour = Blindés
cust-cat-ships = Navires
cust-cat-structures = Bâtiments
cust-player-placed = Votre appareil est déjà placé : il faut retirer le second.
cust-other-side-types = Les types de l'autre camp :
cust-battery = Batterie { $system }
cust-red-sam-sites = Une batterie de cette liste se place n'importe où, ses lanceurs autour de son radar. Les sites SAM propres au théâtre peuvent aussi être activés : cliquez dessus sur la carte.
cust-help-place = Cliquez sur la carte pour le placer.
cust-help-units = Choisissez une unité, puis cliquez sur la carte pour la placer.
cust-in-water = Ceci se trouve dans l'eau : sa place est à terre.
cust-ship-aground = Ce navire ou une partie de sa route est à terre : les navires ont besoin d'eau.
cust-help-route = Cliquez sur la carte pour ajouter des waypoints. ESC pour terminer.
cust-help-pick = Cliquez sur la cible sur la carte.
cust-help-select = Cliquez sur une unité, un aérodrome, un site SAM ou un lieu de la carte. Faites glisser les unités et les waypoints pour les déplacer.
cust-nothing-selected = Rien de sélectionné
cust-primary = PRINCIPALE
cust-secondary-optional = SECONDAIRE (FACULTATIF)
cust-defend = DÉFENDRE
    .facts =
        Elle doit survivre au lieu d'être détruite
        Accompli après ces minutes ou quand il n'y a plus d'assaillants
cust-defend-row = Défendre : { $target } ({ $minutes } min)
cust-target = Cible
cust-owner = Camp
cust-sam-site = Site SAM
cust-place = Lieu
cust-sam-radar = Système SAM
cust-site-off = Désactivé
cust-site-theater = Celui du théâtre
cust-site-help = Un site ennemi de ce système se trouve ici au début de la mission.
cust-player-unit = Votre appareil
cust-side = Camp
cust-type = Type
cust-waiting-soldier = Animation du soldat
cust-soldier-lookout = 1. Guet debout
cust-soldier-kneeling = 2. À genou, fait signe
cust-soldier-waving = 3. Debout, fait signe
cust-cat-rescue = Sauvetage
cust-soldier = Soldat en attente
cust-soldier-placed = Le soldat est placé : une mission en compte un seul.
cust-soldier-help = Un soldat ami à récupérer : posez un hélicoptère à moins de 40 m de lui et restez immobile 10 secondes.
cust-soldier-only-target = Son embarquement est le seul objectif de la mission.
cust-issue-two-soldiers = un seul soldat peut attendre d'être récupéré
cust-issue-soldier-target = le soldat doit être le seul objectif
cust-issue-soldier-settings = supprimez le soldat et placez-le de nouveau
cust-issue-soldier-helicopter = il faut un hélicoptère pour récupérer le soldat
cust-aircraft = Appareil
cust-count = appareils
cust-wingmen = ailiers
cust-vehicles = véhicules
cust-start = Départ
cust-start-air = EN VOL
cust-start-ground = AÉRODROME
cust-start-carrier = PORTE-AVIONS
cust-starts-at = Départ : { $base }
cust-snap-other = Aucune base de son camp à cet endroit : il part de celle de l'autre camp.
cust-snap-none = Aucune base de ce type sur le théâtre : il part en vol.
cust-heading = Cap
cust-delay = Départ après
cust-route = Route
cust-add-waypoints = AJOUTER DES WAYPOINTS
    .facts =
        Puis cliquez sur la carte pour ajouter des waypoints
        Faites glisser les waypoints pour les déplacer, un clic droit en retire un
cust-adding-waypoints = TERMINÉ
cust-loop = BOUCLE
    .facts =
        Après son dernier waypoint, il vole (roule) à nouveau sur la route
cust-action-continue = Continuer
cust-action-attack = Attaquer
cust-action-cap = CAP
cust-action-armed-recon = Reconnaissance armée
cust-action-sead = SEAD
cust-action-hold = Attente
cust-action-land = Atterrir
cust-remove-waypoint = Retirer le waypoint
cust-no-target = Pas encore de cible
cust-pick = CHOISIR
cust-lands-at = Atterrissage : { $base }
cust-altitude = Altitude
cust-delete-unit = SUPPRIMER L'UNITÉ
cust-ready = Prête à voler.
cust-issues = À corriger :
cust-issue-no-player = placez votre appareil (UNITÉS, Votre appareil)
cust-issue-two-players = un seul appareil peut être le vôtre
cust-issue-no-primary = choisissez une cible principale
cust-issue-missing-target = une cible a disparu
cust-issue-no-base = { $unit } n'a pas de base d'où partir
cust-issue-enemy-base = { $unit } part de la base de l'autre camp
cust-issue-player-loop = votre route ne peut pas boucler
cust-issue-theater = théâtre inconnu
cust-zoom-in = Zoom avant
cust-zoom-out = Zoom arrière
cust-zoom-fit = Tout le théâtre

## Le briefing

cust-briefing-title = Mission personnalisée
cust-briefing-none = Aucune
cust-briefing-primary = Détruire : { $targets }
cust-briefing-secondary = Secondaire : { $targets }
cust-briefing-defend = Défendre : { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Des avions d'attaque ennemis sont attendus au-dessus de { $place }. Tenez le ciel jusqu'à ce qu'ils soient repoussés : un seul qui passe peut mettre le site hors de combat.
scen-intercept = L'alerte avancée signale { $aircraft } en route vers { $place }. Abattez-les avant leur arrivée.
scen-escorted = Des chasseurs les escortent.
scen-cas-column = Une colonne ennemie de { $count } véhicules blindés se déplace près de { $place }. Trouvez-la et détruisez-la.
scen-cas-group = { $count } véhicules blindés ennemis se sont rassemblés autour de { $place }. Détruisez-les avant qu'ils ne repartent.
scen-armour = { $count } véhicules blindés près de { $place }
