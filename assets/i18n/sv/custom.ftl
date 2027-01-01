# Egna uppdrag: EGET UPPDRAG i huvudmenyn, listan över spelarens uppdrag och
# uppdragseditorn (src/custom_mission/), samt briefingen för ett eget uppdrag
# (crates/stealth-mission/src/custom.rs).

## Huvudmeny

menu-custom-mission = EGET UPPDRAG
    .facts =
        Uppdrag som du bygger själv i uppdragseditorn
        Placera enheter, bestäm deras rutter, välj målen
        Spara, exportera och importera dem som filer

## Listan

cust-list-note = DINA UPPDRAG
cust-none = Inga egna uppdrag ännu. Tryck på NYTT för att bygga ett.
cust-unnamed = (namnlöst)
cust-row = { $theater } · { $date } { $time } · { $units } enheter
cust-row-issues = { $count ->
    [one] { $count } sak att rätta innan det kan flygas
   *[other] { $count } saker att rätta innan det kan flygas
}
cust-unreadable = Kunde inte läsas: { $error }
cust-new = NYTT
    .facts =
        Ett nytt uppdrag i editorn
cust-edit = REDIGERA
    .facts =
        Öppnar uppdraget i editorn
cust-copy = KOPIERA
    .facts =
        Sparar en kopia av uppdraget under ett nytt namn
cust-delete = TA BORT
    .facts =
        Tar bort uppdraget (frågar först)
cust-delete-confirm = TA BORT PÅ RIKTIGT
cust-export = EXPORTERA
    .facts =
        Skriver uppdraget till en JSON-fil att dela
cust-import = IMPORTERA
    .facts =
        Läser ett uppdrag från en JSON-fil
        På datorn: från exportmappen, eller släpp en fil på fönstret
cust-fly = FLYG
    .facts =
        Flyger uppdraget
    .issues = Rätta först det som editorn listar
cust-exported = Exporterat till { $path }
cust-downloaded = Exporterat: webbläsaren sparar filen
cust-copied = Kopierat till urklipp
cust-import-none = Inga JSON-filer att importera i { $path }
cust-import-pick = Välj en fil att importera:
cust-paste = Klistra in uppdragets JSON:
cust-imported = "{ $name }" importerat
cust-import-failed = Kunde inte importera: { $error }

## Editorn

cust-editor = UPPDRAGSEDITOR
cust-unsaved = INTE SPARAT
cust-name = Namn
    .hint = Uppdragets namn
cust-save = SPARA
    .facts =
        Sparar uppdraget bland dina uppdrag
    .unnamed = Ge uppdraget ett namn först
cust-saved = Sparat
cust-leave-unsaved = Uppdraget har ändringar som inte är sparade.
cust-leave = LÄMNA UTAN ATT SPARA
cust-theater-clears = Ett annat operationsområde eller en annan era tar bort enheterna, flygfältens sidor och målen.
cust-change-theater = BYT
cust-page-mission = UPPDRAG
cust-page-units = ENHETER
cust-date = Datum
cust-year = Å
cust-month = M
cust-day = D
cust-defences = Områdets försvar
    .switch = OMRÅDETS FÖRSVAR
    .facts =
        Operationsområdets egna SAM-platser och kanonerna runt fiendens platser
        Varje plats på samma sida som närmaste flygfält
cust-briefing = Briefing
    .hint = Det piloten får höra före flygningen
cust-help-mission = Ställ in operationsområde, datum och väder här och placera sedan enheterna på sidan ENHETER. Klicka på ett flygfält på kartan för att välja dess sida.
cust-blue = BLÅ
cust-red = RÖD
cust-cat-player = Ditt flygplan
cust-cat-aircraft = Flygplan
cust-cat-helicopters = Helikoptrar
cust-cat-air-defence = Luftvärn
cust-cat-armour = Pansar
cust-cat-ships = Fartyg
cust-cat-structures = Byggnader
cust-player-placed = Ditt flygplan är redan placerat: ett andra måste bort.
cust-other-side-types = Den andra sidans typer:
cust-battery = { $system }-batteri
cust-red-sam-sites = Ett batteri från listan kan stå var som helst, med avfyrningsramperna runt radarn. Även områdets egna SAM-ställningar kan slås på: klicka på en på kartan.
cust-help-place = Klicka på kartan för att placera den.
cust-help-units = Välj en enhet och klicka sedan på kartan för att placera den.
cust-in-water = Det här står i vattnet: det hör hemma på land.
cust-ship-aground = Det här fartyget eller en del av dess rutt ligger på land: fartyg behöver vatten.
cust-help-route = Klicka på kartan för att lägga till waypoints. ESC när du är klar.
cust-help-pick = Klicka på målet på kartan.
cust-help-select = Klicka på en enhet, ett flygfält, en SAM-plats eller en plats på kartan. Dra enheter och waypoints för att flytta dem.
cust-nothing-selected = Inget valt
cust-primary = PRIMÄRT
cust-secondary-optional = SEKUNDÄRT (VALFRITT)
cust-defend = FÖRSVARA
    .facts =
        Det ska överleva i stället för att förstöras
        Klart efter så här många minuter, eller när angriparna är borta
cust-defend-row = Försvara: { $target } ({ $minutes } min)
cust-target = Mål
cust-owner = Sida
cust-sam-site = SAM-plats
cust-place = Plats
cust-sam-radar = SAM-system
cust-site-off = Av
cust-site-theater = Områdets eget
cust-site-help = En fientlig plats med detta system står här när uppdraget börjar.
cust-player-unit = Ditt flygplan
cust-side = Sida
cust-type = Typ
cust-waiting-soldier = Soldatens animering
cust-soldier-lookout = 1. Spanar mot horisonten
cust-soldier-kneeling = 2. På knä och vinkar
cust-soldier-waving = 3. Står och vinkar
cust-cat-rescue = Räddning
cust-soldier = Väntande soldat
cust-soldier-placed = Soldaten är utplacerad: ett uppdrag har bara en.
cust-soldier-help = En egen soldat att hämta: landa en helikopter inom 40 m från honom och stå stilla i 10 sekunder.
cust-soldier-only-target = Att hämta honom är uppdragets enda mål.
cust-issue-two-soldiers = bara en soldat kan vänta på upphämtning
cust-issue-soldier-target = soldaten måste vara det enda målet
cust-issue-soldier-settings = ta bort soldaten och placera ut honom igen
cust-issue-soldier-helicopter = det krävs en helikopter för att hämta soldaten
cust-aircraft = Flygplan
cust-count = flygplan
cust-wingmen = rotekamrater
cust-vehicles = fordon
cust-start = Start
cust-start-air = I LUFTEN
cust-start-ground = FLYGFÄLT
cust-start-carrier = HANGARFARTYG
cust-starts-at = Start: { $base }
cust-snap-other = Ingen bas för dess sida där: den startar från den andra sidans.
cust-snap-none = Ingen sådan bas i operationsområdet: den startar i luften.
cust-heading = Kurs
cust-delay = Startar efter
cust-route = Rutt
cust-add-waypoints = LÄGG TILL WAYPOINTS
    .facts =
        Klicka sedan på kartan för att lägga till waypoints
        Dra waypoints för att flytta dem, högerklick tar bort ett
cust-adding-waypoints = KLAR
cust-loop = SLINGA
    .facts =
        Efter sin sista waypoint flyger (kör) den rutten igen
cust-action-continue = Fortsätt
cust-action-attack = Anfall
cust-action-cap = CAP
cust-action-armed-recon = Väpnad spaning
cust-action-sead = SEAD
cust-action-hold = Vänta
cust-action-land = Landa
cust-remove-waypoint = Ta bort waypointen
cust-no-target = Inget mål ännu
cust-pick = VÄLJ
cust-lands-at = Landning: { $base }
cust-altitude = Höjd
cust-delete-unit = TA BORT ENHET
cust-ready = Klart att flyga.
cust-issues = Att rätta:
cust-issue-no-player = placera ditt flygplan (ENHETER, Ditt flygplan)
cust-issue-two-players = bara ett flygplan kan vara ditt
cust-issue-no-primary = välj ett primärt mål
cust-issue-missing-target = ett mål har försvunnit
cust-issue-no-base = { $unit } har ingen bas att starta från
cust-issue-enemy-base = { $unit } startar från den andra sidans bas
cust-issue-player-loop = din rutt kan inte gå i slinga
cust-issue-theater = okänt operationsområde
cust-zoom-in = Zooma in
cust-zoom-out = Zooma ut
cust-zoom-fit = Hela operationsområdet

## Briefingen

cust-briefing-title = Eget uppdrag
cust-briefing-none = Inga
cust-briefing-primary = Förstör: { $targets }
cust-briefing-secondary = Sekundära: { $targets }
cust-briefing-defend = Försvara: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Fientligt attackflyg väntas över { $place }. Håll luftrummet tills de har slagits tillbaka: ett enda som tar sig igenom kan slå ut målet.
scen-intercept = Förvarningen rapporterar { $aircraft } på väg mot { $place }. Skjut ner dem innan de kommer fram.
scen-escorted = Jaktflyg eskorterar dem.
scen-cas-column = En fientlig kolonn med { $count } pansarfordon är i rörelse nära { $place }. Hitta den och förstör den.
scen-cas-group = { $count } fientliga pansarfordon har samlats runt { $place }. Förstör dem innan de drar vidare.
scen-armour = { $count } pansarfordon nära { $place }
