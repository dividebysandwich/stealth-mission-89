# Eigen missies: EIGEN MISSIE in het hoofdmenu, de lijst met missies van de speler en de
# missie-editor (src/custom_mission/), en de briefing van een eigen missie
# (crates/stealth-mission/src/custom.rs).

## Hoofdmenu

menu-custom-mission = EIGEN MISSIE
    .facts =
        Missies die je zelf in de missie-editor bouwt
        Plaats eenheden, bepaal hun routes, kies de doelen
        Opslaan, exporteren en importeren als bestanden

## De lijst

cust-list-note = JOUW MISSIES
cust-none = Nog geen eigen missies. Druk op NIEUW om er een te bouwen.
cust-unnamed = (naamloos)
cust-row = { $theater } · { $date } { $time } · { $units } eenheden
cust-row-issues = { $count ->
    [one] { $count } punt op te lossen voordat ze gevlogen kan worden
   *[other] { $count } punten op te lossen voordat ze gevlogen kan worden
}
cust-unreadable = Kon niet worden gelezen: { $error }
cust-new = NIEUW
    .facts =
        Een nieuwe missie in de editor
cust-edit = BEWERKEN
    .facts =
        Opent de missie in de editor
cust-copy = KOPIËREN
    .facts =
        Slaat een kopie van de missie op onder een nieuwe naam
cust-delete = VERWIJDEREN
    .facts =
        Verwijdert de missie (vraagt eerst)
cust-delete-confirm = ECHT VERWIJDEREN
cust-export = EXPORTEREN
    .facts =
        Schrijft de missie naar een JSON-bestand om te delen
cust-import = IMPORTEREN
    .facts =
        Leest een missie uit een JSON-bestand
        Op de desktop: uit de exportmap, of sleep een bestand op het venster
cust-fly = VLIEGEN
    .facts =
        Vliegt de missie
    .issues = Los eerst op wat de editor opsomt
cust-exported = Geëxporteerd naar { $path }
cust-downloaded = Geëxporteerd: de browser slaat het bestand op
cust-copied = Naar het klembord gekopieerd
cust-import-none = Geen JSON-bestanden om te importeren in { $path }
cust-import-pick = Kies een bestand om te importeren:
cust-paste = Plak de JSON van de missie:
cust-imported = "{ $name }" geïmporteerd
cust-import-failed = Importeren mislukt: { $error }

## De editor

cust-editor = MISSIE-EDITOR
cust-unsaved = NIET OPGESLAGEN
cust-name = Naam
    .hint = Naam van de missie
cust-save = OPSLAAN
    .facts =
        Slaat de missie op bij je missies
    .unnamed = Geef de missie eerst een naam
cust-saved = Opgeslagen
cust-leave-unsaved = De missie heeft wijzigingen die niet zijn opgeslagen.
cust-leave = VERLATEN ZONDER OPSLAAN
cust-theater-clears = Een ander operatiegebied of tijdperk verwijdert de eenheden, de kanten van de vliegvelden en de doelen.
cust-change-theater = WIJZIGEN
cust-page-mission = MISSIE
cust-page-units = EENHEDEN
cust-date = Datum
cust-year = J
cust-month = M
cust-day = D
cust-defences = Verdediging van het gebied
    .switch = VERDEDIGING VAN HET GEBIED
    .facts =
        De eigen SAM-sites van het operatiegebied en de kanonnen rond de plaatsen van de vijand
        Elke site aan de kant van het dichtstbijzijnde vliegveld
cust-briefing = Briefing
    .hint = Wat de piloot voor de vlucht te horen krijgt
cust-help-mission = Stel hier het operatiegebied, de datum en het weer in en plaats daarna de eenheden op de pagina EENHEDEN. Klik op een vliegveld op de kaart om de kant ervan te kiezen.
cust-blue = BLAUW
cust-red = ROOD
cust-cat-player = Jouw toestel
cust-cat-aircraft = Vliegtuigen
cust-cat-helicopters = Helikopters
cust-cat-air-defence = Luchtverdediging
cust-cat-armour = Pantser
cust-cat-ships = Schepen
cust-cat-structures = Gebouwen
cust-player-placed = Jouw toestel staat al op de kaart: het tweede moet weg.
cust-other-side-types = De typen van de andere kant:
cust-battery = { $system }-batterij
cust-red-sam-sites = Een batterij uit deze lijst kan overal staan, de lanceerinrichtingen rond de radar. Ook de eigen SAM-stellingen van het gebied kunnen aan: klik er een aan op de kaart.
cust-help-place = Klik op de kaart om hem te plaatsen.
cust-help-units = Kies een eenheid en klik dan op de kaart om haar te plaatsen.
cust-in-water = Dit staat in het water: het hoort op het land.
cust-ship-aground = Dit schip of een deel van de route ligt op het land: schepen hebben water nodig.
cust-help-route = Klik op de kaart om waypoints toe te voegen. ESC als je klaar bent.
cust-help-pick = Klik op het doel op de kaart.
cust-help-select = Klik op een eenheid, een vliegveld, een SAM-site of een plaats op de kaart. Sleep eenheden en waypoints om ze te verplaatsen.
cust-nothing-selected = Niets geselecteerd
cust-primary = PRIMAIR
cust-secondary-optional = SECUNDAIR (OPTIONEEL)
cust-defend = VERDEDIGEN
    .facts =
        Het moet overleven in plaats van vernietigd worden
        Volbracht na deze minuten, of als de aanvallers weg zijn
cust-defend-row = Verdedigen: { $target } ({ $minutes } min)
cust-target = Doel
cust-owner = Kant
cust-sam-site = SAM-site
cust-place = Plaats
cust-sam-radar = SAM-systeem
cust-site-off = Uit
cust-site-theater = Van het gebied
cust-site-help = Een vijandelijke site van dit systeem staat hier als de missie begint.
cust-player-unit = Jouw toestel
cust-side = Kant
cust-type = Type
cust-waiting-soldier = Animatie van de soldaat
cust-soldier-lookout = 1. Speurt de horizon af
cust-soldier-kneeling = 2. Knielt en zwaait
cust-soldier-waving = 3. Staat en zwaait
cust-cat-rescue = Redding
cust-soldier = Wachtende soldaat
cust-soldier-placed = De soldaat is geplaatst: een missie heeft er maar één.
cust-soldier-help = Een eigen soldaat om op te halen: land een helikopter binnen 40 m van hem en blijf 10 seconden stilstaan.
cust-soldier-only-target = Hem ophalen is het enige doel van de missie.
cust-issue-two-soldiers = er kan maar één soldaat op ophalen wachten
cust-issue-soldier-target = de soldaat moet het enige doel zijn
cust-issue-soldier-settings = verwijder de soldaat en plaats hem opnieuw
cust-issue-soldier-helicopter = voor het ophalen van de soldaat is een helikopter nodig
cust-aircraft = Toestel
cust-count = toestellen
cust-wingmen = wingmen
cust-vehicles = voertuigen
cust-start = Start
cust-start-air = IN DE LUCHT
cust-start-ground = VLIEGVELD
cust-start-carrier = VLIEGDEKSCHIP
cust-starts-at = Start: { $base }
cust-snap-other = Daar geen basis van zijn kant: hij start bij die van de andere kant.
cust-snap-none = Geen zulke basis in het operatiegebied: hij start in de lucht.
cust-heading = Koers
cust-delay = Start na
cust-route = Route
cust-add-waypoints = WAYPOINTS TOEVOEGEN
    .facts =
        Klik dan op de kaart om waypoints toe te voegen
        Sleep waypoints om ze te verplaatsen, rechtsklik haalt er een weg
cust-adding-waypoints = KLAAR
cust-loop = LUS
    .facts =
        Na het laatste waypoint vliegt (rijdt) hij de route opnieuw
cust-action-continue = Doorgaan
cust-action-attack = Aanvallen
cust-action-cap = CAP
cust-action-armed-recon = Gewapende verkenning
cust-action-sead = SEAD
cust-action-hold = Wachten
cust-action-land = Landen
cust-remove-waypoint = Waypoint verwijderen
cust-no-target = Nog geen doel
cust-pick = KIEZEN
cust-lands-at = Landing: { $base }
cust-altitude = Hoogte
cust-delete-unit = EENHEID VERWIJDEREN
cust-ready = Klaar om te vliegen.
cust-issues = Op te lossen:
cust-issue-no-player = plaats je toestel (EENHEDEN, Jouw toestel)
cust-issue-two-players = maar één toestel kan van jou zijn
cust-issue-no-primary = kies een primair doel
cust-issue-missing-target = een doel is verdwenen
cust-issue-no-base = { $unit } heeft geen basis om van te starten
cust-issue-enemy-base = { $unit } start bij de basis van de andere kant
cust-issue-player-loop = jouw route kan geen lus zijn
cust-issue-theater = onbekend operatiegebied
cust-zoom-in = Inzoomen
cust-zoom-out = Uitzoomen
cust-zoom-fit = Het hele operatiegebied

## De briefing

cust-briefing-title = Eigen missie
cust-briefing-none = Geen
cust-briefing-primary = Vernietigen: { $targets }
cust-briefing-secondary = Secundair: { $targets }
cust-briefing-defend = Verdedigen: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Er worden vijandelijke aanvalsvliegtuigen verwacht boven { $place }. Houd het luchtruim tot ze zijn afgeslagen: één die doorkomt kan het al uitschakelen.
scen-intercept = De vroegtijdige waarschuwing meldt { $aircraft } op weg naar { $place }. Schiet ze neer voordat ze er zijn.
scen-escorted = Jagers begeleiden ze.
scen-cas-column = Een vijandelijke colonne van { $count } pantservoertuigen is onderweg bij { $place }. Vind en vernietig die.
scen-cas-group = { $count } vijandelijke pantservoertuigen hebben zich verzameld rond { $place }. Vernietig ze voordat ze verder trekken.
scen-armour = { $count } pantservoertuigen bij { $place }
