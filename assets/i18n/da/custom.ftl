# Egne missioner: EGEN MISSION i hovedmenuen, listen over spillerens missioner og
# missionseditoren (src/custom_mission/), samt briefingen til en egen mission
# (crates/stealth-mission/src/custom.rs).

## Hovedmenu

menu-custom-mission = EGEN MISSION
    .facts =
        Missioner, du selv bygger i missionseditoren
        Placér enheder, fastlæg deres ruter, vælg målene
        Gem, eksportér og importér dem som filer

## Listen

cust-list-note = DINE MISSIONER
cust-none = Ingen egne missioner endnu. Tryk på NY for at bygge en.
cust-unnamed = (unavngivet)
cust-row = { $theater } · { $date } { $time } · { $units } enheder
cust-row-issues = { $count ->
    [one] { $count } ting at rette, før den kan flyves
   *[other] { $count } ting at rette, før den kan flyves
}
cust-unreadable = Kunne ikke læses: { $error }
cust-new = NY
    .facts =
        En ny mission i editoren
cust-edit = REDIGÉR
    .facts =
        Åbner missionen i editoren
cust-copy = KOPIÉR
    .facts =
        Gemmer en kopi af missionen under et nyt navn
cust-delete = SLET
    .facts =
        Sletter missionen (spørger først)
cust-delete-confirm = SLET VIRKELIG
cust-export = EKSPORTÉR
    .facts =
        Skriver missionen til en JSON-fil, der kan deles
cust-import = IMPORTÉR
    .facts =
        Læser en mission fra en JSON-fil
        På computeren: fra eksportmappen, eller slip en fil på vinduet
cust-fly = FLYV
    .facts =
        Flyver missionen
    .issues = Ret først det, editoren viser
cust-exported = Eksporteret til { $path }
cust-downloaded = Eksporteret: browseren gemmer filen
cust-copied = Kopieret til udklipsholderen
cust-import-none = Ingen JSON-filer at importere i { $path }
cust-import-pick = Vælg en fil at importere:
cust-paste = Indsæt missionens JSON:
cust-imported = "{ $name }" importeret
cust-import-failed = Kunne ikke importere: { $error }

## Editoren

cust-editor = MISSIONSEDITOR
cust-unsaved = IKKE GEMT
cust-name = Navn
    .hint = Missionens navn
cust-save = GEM
    .facts =
        Gemmer missionen blandt dine missioner
    .unnamed = Giv missionen et navn først
cust-saved = Gemt
cust-leave-unsaved = Missionen har ændringer, der ikke er gemt.
cust-leave = FORLAD UDEN AT GEMME
cust-theater-clears = Et andet operationsområde eller en anden æra fjerner enhederne, flyvepladsernes sider og målene.
cust-change-theater = SKIFT
cust-page-mission = MISSION
cust-page-units = ENHEDER
cust-date = Dato
cust-year = Å
cust-month = M
cust-day = D
cust-defences = Områdets forsvar
    .switch = OMRÅDETS FORSVAR
    .facts =
        Operationsområdets egne SAM-steder og kanonerne omkring fjendens steder
        Hvert sted på samme side som den nærmeste flyveplads
cust-briefing = Briefing
    .hint = Det, piloten får at vide før flyvningen
cust-help-mission = Indstil operationsområde, dato og vejr her, og placér derefter enhederne på siden ENHEDER. Klik på en flyveplads på kortet for at vælge dens side.
cust-blue = BLÅ
cust-red = RØD
cust-cat-player = Dit fly
cust-cat-aircraft = Fly
cust-cat-helicopters = Helikoptere
cust-cat-air-defence = Luftforsvar
cust-cat-armour = Panser
cust-cat-ships = Skibe
cust-cat-structures = Bygninger
cust-player-placed = Dit fly er allerede placeret: et andet skal væk.
cust-other-side-types = Den anden sides typer:
cust-battery = { $system }-batteri
cust-red-sam-sites = Et batteri fra denne liste kan stå hvor som helst med affyringsramperne omkring radaren. Operationsområdets egne SAM-stillinger kan også slås til: klik på en på kortet.
cust-help-place = Klik på kortet for at placere den.
cust-help-units = Vælg en enhed, og klik så på kortet for at placere den.
cust-in-water = Dette står i vandet: det hører til på land.
cust-ship-aground = Dette skib eller en del af dets rute ligger på land: skibe skal have vand under sig.
cust-help-route = Klik på kortet for at tilføje waypoints. ESC, når du er færdig.
cust-help-pick = Klik på målet på kortet.
cust-help-select = Klik på en enhed, en flyveplads, et SAM-sted eller et sted på kortet. Træk enheder og waypoints for at flytte dem.
cust-nothing-selected = Intet valgt
cust-primary = PRIMÆRT
cust-secondary-optional = SEKUNDÆRT (VALGFRIT)
cust-defend = FORSVAR
    .facts =
        Det skal overleve i stedet for at blive ødelagt
        Klaret efter disse minutter, eller når angriberne er væk
cust-defend-row = Forsvar: { $target } ({ $minutes } min)
cust-target = Mål
cust-owner = Side
cust-sam-site = SAM-sted
cust-place = Sted
cust-sam-radar = SAM-system
cust-site-off = Fra
cust-site-theater = Områdets eget
cust-site-help = Et fjendtligt sted med dette system står her, når missionen begynder.
cust-player-unit = Dit fly
cust-side = Side
cust-type = Type
cust-waiting-soldier = Soldatens animation
cust-soldier-lookout = 1. Spejder mod horisonten
cust-soldier-kneeling = 2. På knæ og vinker
cust-soldier-waving = 3. Står og vinker
cust-cat-rescue = Redning
cust-soldier = Ventende soldat
cust-soldier-placed = Soldaten er placeret: en mission har kun én.
cust-soldier-help = En venligsindet soldat, der skal hentes: land en helikopter inden for 40 m af ham, og hold stille i 10 sekunder.
cust-soldier-only-target = At hente ham er missionens eneste mål.
cust-issue-two-soldiers = kun én soldat kan vente på afhentning
cust-issue-soldier-target = soldaten skal være det eneste mål
cust-issue-soldier-settings = slet soldaten, og placer ham igen
cust-issue-soldier-helicopter = der skal en helikopter til at hente soldaten
cust-aircraft = Fly
cust-count = fly
cust-wingmen = wingmen
cust-vehicles = køretøjer
cust-start = Start
cust-start-air = I LUFTEN
cust-start-ground = FLYVEPLADS
cust-start-carrier = HANGARSKIB
cust-starts-at = Start: { $base }
cust-snap-other = Ingen base for dens side der: den starter fra den anden sides.
cust-snap-none = Ingen sådan base i operationsområdet: den starter i luften.
cust-heading = Kurs
cust-delay = Starter efter
cust-route = Rute
cust-add-waypoints = TILFØJ WAYPOINTS
    .facts =
        Klik derefter på kortet for at tilføje waypoints
        Træk waypoints for at flytte dem, højreklik fjerner et
cust-adding-waypoints = FÆRDIG
cust-loop = SLØJFE
    .facts =
        Efter sit sidste waypoint flyver (kører) den ruten igen
cust-action-continue = Fortsæt
cust-action-attack = Angrib
cust-action-cap = CAP
cust-action-armed-recon = Væbnet rekognoscering
cust-action-sead = SEAD
cust-action-hold = Vent
cust-action-land = Land
cust-remove-waypoint = Fjern waypointet
cust-no-target = Intet mål endnu
cust-pick = VÆLG
cust-lands-at = Landing: { $base }
cust-altitude = Højde
cust-delete-unit = SLET ENHED
cust-ready = Klar til at flyve.
cust-issues = Skal rettes:
cust-issue-no-player = placér dit fly (ENHEDER, Dit fly)
cust-issue-two-players = kun ét fly kan være dit
cust-issue-no-primary = vælg et primært mål
cust-issue-missing-target = et mål er forsvundet
cust-issue-no-base = { $unit } har ingen base at starte fra
cust-issue-enemy-base = { $unit } starter fra den anden sides base
cust-issue-player-loop = din rute kan ikke køre i sløjfe
cust-issue-theater = ukendt operationsområde
cust-zoom-in = Zoom ind
cust-zoom-out = Zoom ud
cust-zoom-fit = Hele operationsområdet

## Briefingen

cust-briefing-title = Egen mission
cust-briefing-none = Ingen
cust-briefing-primary = Ødelæg: { $targets }
cust-briefing-secondary = Sekundære: { $targets }
cust-briefing-defend = Forsvar: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Fjendtlige angrebsfly ventes over { $place }. Hold luftrummet, til de er slået tilbage: blot et enkelt, der slipper igennem, kan sætte stedet ud af spillet.
scen-intercept = Tidlig varsling melder { $aircraft } på vej mod { $place }. Skyd dem ned, før de når frem.
scen-escorted = Jagerfly eskorterer dem.
scen-cas-column = En fjendtlig kolonne på { $count } pansrede køretøjer er på vej nær { $place }. Find den og ødelæg den.
scen-cas-group = { $count } fjendtlige pansrede køretøjer har samlet sig omkring { $place }. Ødelæg dem, før de rykker videre.
scen-armour = { $count } pansrede køretøjer nær { $place }
