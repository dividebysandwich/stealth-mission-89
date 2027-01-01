# Lastne misije: vnos LASTNA MISIJA v glavnem meniju, seznam igralčevih misij in
# urejevalnik misij (src/custom_mission/) ter briefing lastne misije
# (crates/stealth-mission/src/custom.rs).

## Glavni meni

menu-custom-mission = LASTNA MISIJA
    .facts =
        Misije, ki jih sami sestavite v urejevalniku misij
        Postavite enote, določite njihove poti, izberite cilje
        Shranjujte, izvažajte in uvažajte jih kot datoteke

## Seznam

cust-list-note = VAŠE MISIJE
cust-none = Lastnih misij še ni. Pritisnite NOVA in sestavite eno.
cust-unnamed = (brez imena)
cust-row = { $theater } · { $date } { $time } · enote: { $units }
cust-row-issues = { $count ->
    [one] { $count } stvar za popravilo pred letom
    [two] { $count } stvari za popravilo pred letom
    [few] { $count } stvari za popravilo pred letom
   *[other] { $count } stvari za popravilo pred letom
}
cust-unreadable = Ni bilo mogoče prebrati: { $error }
cust-new = NOVA
    .facts =
        Nova misija v urejevalniku
cust-edit = UREDI
    .facts =
        Odpre misijo v urejevalniku
cust-copy = KOPIRAJ
    .facts =
        Shrani kopijo misije pod novim imenom
cust-delete = IZBRIŠI
    .facts =
        Izbriše misijo (najprej vpraša)
cust-delete-confirm = RES IZBRIŠI
cust-export = IZVOZI
    .facts =
        Zapiše misijo v datoteko JSON za deljenje
cust-import = UVOZI
    .facts =
        Prebere misijo iz datoteke JSON
        Na računalniku: iz mape izvozov ali spustite datoteko na okno
cust-fly = LETI
    .facts =
        Odleti misijo
    .issues = Najprej popravite, kar navaja urejevalnik
cust-exported = Izvoženo v { $path }
cust-downloaded = Izvoženo: brskalnik shrani datoteko
cust-copied = Kopirano v odložišče
cust-import-none = V { $path } ni datotek JSON za uvoz
cust-import-pick = Izberite datoteko za uvoz:
cust-paste = Prilepite JSON misije:
cust-imported = Uvoženo: »{ $name }«
cust-import-failed = Uvoz ni uspel: { $error }

## Urejevalnik

cust-editor = UREJEVALNIK MISIJ
cust-unsaved = NI SHRANJENO
cust-name = Ime
    .hint = Ime misije
cust-save = SHRANI
    .facts =
        Shrani misijo med vaše misije
    .unnamed = Najprej misiji dajte ime
cust-saved = Shranjeno
cust-leave-unsaved = Misija ima neshranjene spremembe.
cust-leave = ZAPUSTI BREZ SHRANJEVANJA
cust-theater-clears = Drugo bojišče ali obdobje odstrani enote, strani letališč in cilje.
cust-change-theater = SPREMENI
cust-page-mission = MISIJA
cust-page-units = ENOTE
cust-date = Datum
cust-year = L
cust-month = M
cust-day = D
cust-defences = Obramba bojišča
    .switch = OBRAMBA BOJIŠČA
    .facts =
        Bojiščeva lastna mesta SAM in topovi okoli sovražnikovih krajev
        Vsako mesto na strani najbližjega letališča
cust-briefing = Briefing
    .hint = Kaj pilot izve pred letom
cust-help-mission = Tukaj nastavite bojišče, datum in vreme, nato postavite enote na strani ENOTE. S klikom na letališče na zemljevidu nastavite njegovo stran.
cust-blue = MODRI
cust-red = RDEČI
cust-cat-player = Vaše letalo
cust-cat-aircraft = Letala
cust-cat-helicopters = Helikopterji
cust-cat-air-defence = Protizračna obramba
cust-cat-armour = Oklepna vozila
cust-cat-ships = Ladje
cust-cat-structures = Stavbe
cust-player-placed = Vaše letalo je že postavljeno: drugo mora proč.
cust-other-side-types = Tipi druge strani:
cust-battery = Baterija { $system }
cust-red-sam-sites = Baterija s tega seznama lahko stoji kjer koli, z lanserji okoli svojega radarja. Vklopite lahko tudi lastne položaje SAM bojišča: kliknite enega na zemljevidu.
cust-help-place = Kliknite na zemljevid, da ga postavite.
cust-help-units = Izberite enoto, nato kliknite na zemljevid, da jo postavite.
cust-in-water = To stoji v vodi: spada na kopno.
cust-ship-aground = Ta ladja ali del njene poti je na kopnem: ladje potrebujejo vodo.
cust-help-route = S klikanjem na zemljevid dodajajte waypointe. ESC za konec.
cust-help-pick = Kliknite cilj na zemljevidu.
cust-help-select = Kliknite enoto, letališče, mesto SAM ali kraj na zemljevidu. Enote in waypointe premikate z vlečenjem.
cust-nothing-selected = Nič ni izbrano
cust-primary = GLAVNI
cust-secondary-optional = SEKUNDARNI (NEOBVEZNO)
cust-defend = BRANI
    .facts =
        Preživeti mora, ne biti uničen
        Izpolnjeno po teh minutah ali ko napadalcev ni več
cust-defend-row = Brani: { $target } ({ $minutes } min)
cust-target = Cilj
cust-owner = Stran
cust-sam-site = Mesto SAM
cust-place = Kraj
cust-sam-radar = Sistem SAM
cust-site-off = Izklopljeno
cust-site-theater = Po bojišču
cust-site-help = Ob začetku misije tu stoji sovražno mesto tega sistema.
cust-player-unit = Vaše letalo
cust-side = Stran
cust-type = Vrsta
cust-waiting-soldier = Animacija vojaka
cust-soldier-lookout = 1. Opazuje obzorje
cust-soldier-kneeling = 2. Kleči in maha
cust-soldier-waving = 3. Stoji in maha
cust-cat-rescue = Reševanje
cust-soldier = Čakajoči vojak
cust-soldier-placed = Vojak je postavljen: misija ima samo enega.
cust-soldier-help = Lasten vojak, ki ga je treba pobrati: s helikopterjem pristanite manj kot 40 m od njega in 10 sekund mirujte.
cust-soldier-only-target = Njegov vkrcaj je edini cilj misije.
cust-issue-two-soldiers = na pobiranje lahko čaka samo en vojak
cust-issue-soldier-target = vojak mora biti edini cilj
cust-issue-soldier-settings = izbrišite vojaka in ga znova postavite
cust-issue-soldier-helicopter = za pobiranje vojaka je potreben helikopter
cust-aircraft = Letalo
cust-count = letala
cust-wingmen = krilni piloti
cust-vehicles = vozila
cust-start = Začetek
cust-start-air = V ZRAKU
cust-start-ground = LETALIŠČE
cust-start-carrier = LETALONOSILKA
cust-starts-at = Začne na: { $base }
cust-snap-other = Tam ni baze njegove strani: začne na bazi druge strani.
cust-snap-none = Take baze na bojišču ni: začne v zraku.
cust-heading = Smer
cust-delay = Začne po
cust-route = Pot
cust-add-waypoints = DODAJ WAYPOINTE
    .facts =
        Nato s klikanjem na zemljevid dodajajte waypointe
        Waypointe premikate z vlečenjem, desni klik enega odstrani
cust-adding-waypoints = KONČAJ DODAJANJE
cust-loop = ZANKA
    .facts =
        Po zadnjem waypointu znova leti (vozi) po poti
cust-action-continue = Nadaljuj
cust-action-attack = Napad
cust-action-cap = CAP
cust-action-armed-recon = Oboroženo izvidovanje
cust-action-sead = SEAD
cust-action-hold = Čakanje
cust-action-land = Pristanek
cust-remove-waypoint = Odstrani waypoint
cust-no-target = Še brez cilja
cust-pick = IZBERI
cust-lands-at = Pristane na: { $base }
cust-altitude = Višina
cust-delete-unit = IZBRIŠI ENOTO
cust-ready = Pripravljeno za let.
cust-issues = Za popravilo:
cust-issue-no-player = postavite svoje letalo (ENOTE, Vaše letalo)
cust-issue-two-players = vaše je lahko le eno letalo
cust-issue-no-primary = izberite glavni cilj
cust-issue-missing-target = en cilj je izginil
cust-issue-no-base = { $unit }: nima baze za začetek
cust-issue-enemy-base = { $unit }: začne na bazi druge strani
cust-issue-player-loop = vaša pot ne more biti zanka
cust-issue-theater = neznano bojišče
cust-zoom-in = Povečaj
cust-zoom-out = Pomanjšaj
cust-zoom-fit = Celo bojišče

## Briefing

cust-briefing-title = Lastna misija
cust-briefing-none = Brez
cust-briefing-primary = Uniči: { $targets }
cust-briefing-secondary = Sekundarni: { $targets }
cust-briefing-defend = Brani: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Nad ciljem { $place } pričakujemo sovražna jurišna letala. Drži nebo, dokler niso odbita: že eno, ki se prebije, ga lahko onesposobi.
scen-intercept = Zgodnje opozarjanje javlja: { $aircraft } na poti proti cilju { $place }. Sestreli jih, preden prispejo.
scen-escorted = Spremljajo jih lovci.
scen-cas-column = Sovražna kolona oklepnih vozil ({ $count }) je na pohodu v bližini: { $place }. Najdi jo in uniči.
scen-cas-group = Sovražna oklepna vozila ({ $count }) so se zbrala v okolici: { $place }. Uniči jih, preden krenejo dalje.
scen-armour = Oklepna vozila ({ $count }) v bližini: { $place }
