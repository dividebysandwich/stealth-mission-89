# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = PAŠU MISIJA
    .facts =
        Misijas, ko jūs paši veidojat misiju redaktorā
        Izvietojiet vienības, nosakiet to maršrutus, izvēlieties mērķus
        Saglabājiet, eksportējiet un importējiet tās kā failus

## The list

cust-list-note = JŪSU MISIJAS
cust-none = Pašu misiju vēl nav. Nospiediet JAUNA, lai to izveidotu.
cust-unnamed = (bez nosaukuma)
cust-row = { $theater } · { $date } { $time } · vienības: { $units }
cust-row-issues = { $count ->
    [zero] Pirms lidojuma jālabo { $count } lietu
    [one] Pirms lidojuma jālabo { $count } lieta
   *[other] Pirms lidojuma jālabo { $count } lietas
}
cust-unreadable = Neizdevās nolasīt: { $error }
cust-new = JAUNA
    .facts =
        Jauna misija redaktorā
cust-edit = REDIĢĒT
    .facts =
        Atver misiju redaktorā
cust-copy = KOPĒT
    .facts =
        Saglabā misijas kopiju ar jaunu nosaukumu
cust-delete = DZĒST
    .facts =
        Dzēš misiju (vispirms pajautā)
cust-delete-confirm = TIEŠĀM DZĒST
cust-export = EKSPORTĒT
    .facts =
        Ieraksta misiju JSON failā, lai to kopīgotu
cust-import = IMPORTĒT
    .facts =
        Nolasa misiju no JSON faila
        Datorā: no eksporta mapes, vai nometiet failu uz loga
cust-fly = LIDOT
    .facts =
        Lido misiju
    .issues = Vispirms izlabojiet to, ko uzskaita redaktors
cust-exported = Eksportēts uz { $path }
cust-downloaded = Eksportēts: failu saglabā pārlūks
cust-copied = Nokopēts starpliktuvē
cust-import-none = Mapē { $path } nav JSON failu, ko importēt
cust-import-pick = Izvēlieties failu, ko importēt:
cust-paste = Ielīmējiet misijas JSON:
cust-imported = Importēts “{ $name }”
cust-import-failed = Neizdevās importēt: { $error }

## The editor

cust-editor = MISIJU REDAKTORS
cust-unsaved = NAV SAGLABĀTS
cust-name = Nosaukums
    .hint = Misijas nosaukums
cust-save = SAGLABĀT
    .facts =
        Saglabā misiju jūsu misijās
    .unnamed = Vispirms piešķiriet misijai nosaukumu
cust-saved = Saglabāts
cust-leave-unsaved = Misijā ir nesaglabātas izmaiņas.
cust-leave = IZIET BEZ SAGLABĀŠANAS
cust-theater-clears = Cits operāciju teātris vai laikmets noņem vienības, lidlauku puses un mērķus.
cust-change-theater = MAINĪT
cust-page-mission = MISIJA
cust-page-units = VIENĪBAS
cust-date = Datums
cust-year = G
cust-month = M
cust-day = D
cust-defences = Teātra pretgaisa aizsardzība
    .switch = TEĀTRA PRETGAISA AIZSARDZĪBA
    .facts =
        Paša teātra SAM vietas un lielgabali ap ienaidnieka vietām
        Katra vieta tuvākā lidlauka pusē
cust-briefing = Brīfings
    .hint = Ko pilotam pastāsta pirms lidojuma
cust-help-mission = Šeit iestatiet teātri, datumu un laikapstākļus, tad lapā VIENĪBAS izvietojiet vienības. Noklikšķiniet uz lidlauka kartē, lai noteiktu tā pusi.
cust-blue = ZILIE
cust-red = SARKANIE
cust-cat-player = Jūsu lidaparāts
cust-cat-aircraft = Lidaparāti
cust-cat-helicopters = Helikopteri
cust-cat-air-defence = Pretgaisa aizsardzība
cust-cat-armour = Bruņutehnika
cust-cat-ships = Kuģi
cust-cat-structures = Ēkas
cust-player-placed = Jūsu lidaparāts jau ir izvietots: otrais jānoņem.
cust-other-side-types = Otras puses tipi:
cust-battery = { $system } baterija
cust-red-sam-sites = Šī saraksta baterija var atrasties jebkur, palaišanas iekārtas ap tās radaru. Var ieslēgt arī paša reģiona SAM pozīcijas: noklikšķiniet uz kādas kartē.
cust-help-place = Noklikšķiniet kartē, lai to izvietotu.
cust-help-units = Izvēlieties vienību, tad noklikšķiniet kartē, lai to izvietotu.
cust-in-water = Tas atrodas ūdenī: tā vieta ir uz sauszemes.
cust-ship-aground = Šis kuģis vai daļa tā maršruta ir uz sauszemes: kuģiem vajag ūdeni.
cust-help-route = Noklikšķiniet kartē, lai pievienotu maršruta punktus. ESC — pabeigt.
cust-help-pick = Noklikšķiniet uz mērķa kartē.
cust-help-select = Noklikšķiniet kartē uz vienības, lidlauka, SAM vietas vai apdzīvotas vietas. Velciet vienības un maršruta punktus, lai tos pārvietotu.
cust-nothing-selected = Nekas nav atlasīts
cust-primary = GALVENAIS
cust-secondary-optional = SEKUNDĀRAIS (NEOBLIGĀTI)
cust-defend = AIZSARGĀT
    .facts =
        Tam jāizdzīvo, nevis jātiek iznīcinātam
        Izpildīts pēc šīm minūtēm vai kad uzbrucēju vairs nav
cust-defend-row = Aizsargāt: { $target } ({ $minutes } min)
cust-target = Mērķis
cust-owner = Puse
cust-sam-site = SAM vieta
cust-place = Apdzīvota vieta
cust-sam-radar = SAM sistēma
cust-site-off = Izslēgta
cust-site-theater = Kā teātrī
cust-site-help = Misijas sākumā šeit atrodas šīs sistēmas ienaidnieka vieta.
cust-player-unit = Jūsu lidaparāts
cust-side = Puse
cust-type = Tips
cust-waiting-soldier = Karavīra animācija
cust-soldier-lookout = 1. Vēro apvārsni
cust-soldier-kneeling = 2. Uz ceļa, māj ar roku
cust-soldier-waving = 3. Stāv un māj ar roku
cust-cat-rescue = Glābšana
cust-soldier = Gaidošs karavīrs
cust-soldier-placed = Karavīrs ir izvietots: misijā var būt tikai viens.
cust-soldier-help = Savs karavīrs, kas jāpaņem: nosēdiniet helikopteru mazāk nekā 40 m no viņa un 10 sekundes nekustieties.
cust-soldier-only-target = Viņa uzņemšana ir vienīgais misijas mērķis.
cust-issue-two-soldiers = paņemšanu var gaidīt tikai viens karavīrs
cust-issue-soldier-target = karavīram jābūt vienīgajam mērķim
cust-issue-soldier-settings = izdzēsiet karavīru un novietojiet viņu no jauna
cust-issue-soldier-helicopter = karavīra paņemšanai vajadzīgs helikopters
cust-aircraft = Lidaparāts
cust-count = lidaparāti
cust-wingmen = pārinieki
cust-vehicles = mašīnas
cust-start = Starts
cust-start-air = GAISĀ
cust-start-ground = LIDLAUKS
cust-start-carrier = BĀZESKUĢIS
cust-starts-at = Startē no { $base }
cust-snap-other = Tur nav tā puses bāzes: tas startē no otras puses bāzes.
cust-snap-none = Tādas bāzes teātrī nav: tas startē gaisā.
cust-heading = Kurss
cust-delay = Startē pēc
cust-route = Maršruts
cust-add-waypoints = PIEVIENOT PUNKTUS
    .facts =
        Tad noklikšķiniet kartē, lai pievienotu maršruta punktus
        Velciet punktus, lai tos pārvietotu, labais klikšķis noņem punktu
cust-adding-waypoints = GATAVS
cust-loop = ATKĀRTOT
    .facts =
        Pēc pēdējā punkta tas atkal lido (brauc) pa maršrutu
cust-action-continue = Turpināt
cust-action-attack = Uzbrukt
cust-action-cap = CAP
cust-action-armed-recon = Bruņota izlūkošana
cust-action-sead = SEAD
cust-action-hold = Gaidīt
cust-action-land = Nosēsties
cust-remove-waypoint = Noņemt punktu
cust-no-target = Mērķa vēl nav
cust-pick = IZVĒLĒTIES
cust-lands-at = Nosēžas { $base }
cust-altitude = Augstums
cust-delete-unit = DZĒST VIENĪBU
cust-ready = Gatavs lidojumam.
cust-issues = Jālabo:
cust-issue-no-player = izvietojiet savu lidaparātu (VIENĪBAS, Jūsu lidaparāts)
cust-issue-two-players = jūsu var būt tikai viens lidaparāts
cust-issue-no-primary = izvēlieties galveno mērķi
cust-issue-missing-target = kāda mērķa vairs nav
cust-issue-no-base = { $unit }: nav bāzes, no kuras startēt
cust-issue-enemy-base = { $unit }: startē no otras puses bāzes
cust-issue-player-loop = jūsu maršrutu nevar atkārtot
cust-issue-theater = nezināms teātris
cust-zoom-in = Tuvināt
cust-zoom-out = Attālināt
cust-zoom-fit = Viss teātris

## The briefing

cust-briefing-title = Pašu misija
cust-briefing-none = Nav
cust-briefing-primary = Iznīcināt: { $targets }
cust-briefing-secondary = Sekundārie: { $targets }
cust-briefing-defend = Aizsargāt: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Virs { $place } gaidāmas ienaidnieka triecienlidmašīnas. Turiet gaisa telpu, līdz tās atsistas: pat viena, kas izlaužas, var to izsist no ierindas.
scen-intercept = Agrā brīdināšana ziņo: { $aircraft } ceļā uz { $place }. Notrieciet tās, pirms tās ierodas.
scen-escorted = Tās pavada iznīcinātāji.
scen-cas-column = Ienaidnieka bruņumašīnu kolonna ({ $count }) pārvietojas pie { $place }. Atrodiet un iznīciniet to.
scen-cas-group = Ap { $place } sapulcējušās ienaidnieka bruņumašīnas ({ $count }). Iznīciniet tās, pirms tās dodas tālāk.
scen-armour = Bruņumašīnas pie { $place }: { $count }
