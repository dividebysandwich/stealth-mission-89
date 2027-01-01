# Saját küldetések: a főmenü SAJÁT KÜLDETÉS pontja, a játékos küldetéseinek listája és a
# küldetésszerkesztő (src/custom_mission/), valamint a saját küldetés briefingje
# (crates/stealth-mission/src/custom.rs).

## Főmenü

menu-custom-mission = SAJÁT KÜLDETÉS
    .facts =
        Küldetések, amelyeket magad építesz a küldetésszerkesztőben
        Helyezd el az egységeket, add meg az útvonalukat, válaszd ki a célpontokat
        Mentsd, exportáld és importáld őket fájlként

## A lista

cust-list-note = SAJÁT KÜLDETÉSEID
cust-none = Még nincs saját küldetés. Nyomd meg az ÚJ gombot, és építs egyet.
cust-unnamed = (névtelen)
cust-row = { $theater } · { $date } { $time } · { $units } egység
cust-row-issues = { $count ->
    [one] { $count } javítanivaló, mielőtt repülni lehet
   *[other] { $count } javítanivaló, mielőtt repülni lehet
}
cust-unreadable = Nem olvasható: { $error }
cust-new = ÚJ
    .facts =
        Új küldetés a szerkesztőben
cust-edit = SZERKESZTÉS
    .facts =
        Megnyitja a küldetést a szerkesztőben
cust-copy = MÁSOLÁS
    .facts =
        Új néven menti a küldetés másolatát
cust-delete = TÖRLÉS
    .facts =
        Törli a küldetést (előbb rákérdez)
cust-delete-confirm = VÉGLEGES TÖRLÉS
cust-export = EXPORTÁLÁS
    .facts =
        JSON-fájlba írja a küldetést megosztáshoz
cust-import = IMPORTÁLÁS
    .facts =
        Beolvas egy küldetést JSON-fájlból
        Asztali gépen: az exportmappából, vagy húzz egy fájlt az ablakra
cust-fly = REPÜLÉS
    .facts =
        Elrepüli a küldetést
    .issues = Előbb javítsd, amit a szerkesztő felsorol
cust-exported = Exportálva ide: { $path }
cust-downloaded = Exportálva: a böngésző menti a fájlt
cust-copied = Vágólapra másolva
cust-import-none = Nincs importálható JSON-fájl itt: { $path }
cust-import-pick = Válassz egy importálandó fájlt:
cust-paste = Illeszd be a küldetés JSON-ját:
cust-imported = Importálva: „{ $name }”
cust-import-failed = Nem sikerült importálni: { $error }

## A szerkesztő

cust-editor = KÜLDETÉSSZERKESZTŐ
cust-unsaved = NINCS MENTVE
cust-name = Név
    .hint = A küldetés neve
cust-save = MENTÉS
    .facts =
        A küldetést a saját küldetéseid közé menti
    .unnamed = Előbb adj nevet a küldetésnek
cust-saved = Mentve
cust-leave-unsaved = A küldetésen nem mentett változtatások vannak.
cust-leave = KILÉPÉS MENTÉS NÉLKÜL
cust-theater-clears = Másik hadszíntér vagy korszak eltávolítja az egységeket, a repülőterek oldalait és a célpontokat.
cust-change-theater = MÓDOSÍTÁS
cust-page-mission = KÜLDETÉS
cust-page-units = EGYSÉGEK
cust-date = Dátum
cust-year = É
cust-month = H
cust-day = N
cust-defences = A hadszíntér légvédelme
    .switch = A HADSZÍNTÉR LÉGVÉDELME
    .facts =
        A hadszíntér saját SAM-állásai és a lövegek az ellenség helyszínei körül
        Minden állás a legközelebbi repülőtér oldalán
cust-briefing = Briefing
    .hint = Amit a pilóta a repülés előtt hall
cust-help-mission = Itt állítsd be a hadszínteret, a dátumot és az időjárást, aztán helyezd el az egységeket az EGYSÉGEK oldalon. Kattints egy repülőtérre a térképen az oldala beállításához.
cust-blue = KÉK
cust-red = PIROS
cust-cat-player = A géped
cust-cat-aircraft = Repülőgépek
cust-cat-helicopters = Helikopterek
cust-cat-air-defence = Légvédelem
cust-cat-armour = Páncélosok
cust-cat-ships = Hajók
cust-cat-structures = Épületek
cust-player-placed = A géped már el van helyezve: a másodiknak mennie kell.
cust-other-side-types = A másik oldal típusai:
cust-battery = { $system } üteg
cust-red-sam-sites = A lista ütegei bárhol állhatnak, indítóállványaik a radarjuk körül. A hadszíntér saját SAM-állásai is bekapcsolhatók: kattints egyre a térképen.
cust-help-place = Kattints a térképre az elhelyezéshez.
cust-help-units = Válassz egy egységet, aztán kattints a térképre az elhelyezéséhez.
cust-in-water = Ez a vízben áll: a szárazföldön a helye.
cust-ship-aground = Ez a hajó vagy útvonalának egy része a szárazföldön van: a hajóknak víz kell.
cust-help-route = Kattints a térképre waypointok hozzáadásához. ESC, ha kész.
cust-help-pick = Kattints a célpontra a térképen.
cust-help-select = Kattints egy egységre, repülőtérre, SAM-állásra vagy helyszínre a térképen. Az egységeket és a waypointokat húzással mozgathatod.
cust-nothing-selected = Nincs kijelölés
cust-primary = ELSŐDLEGES
cust-secondary-optional = MÁSODLAGOS (NEM KÖTELEZŐ)
cust-defend = VÉDENI
    .facts =
        Túl kell élnie, nem megsemmisülnie
        Teljesül ennyi perc után, vagy ha a támadók eltűntek
cust-defend-row = Megvédendő: { $target } ({ $minutes } min)
cust-target = Célpont
cust-owner = Oldal
cust-sam-site = SAM-állás
cust-place = Helyszín
cust-sam-radar = SAM-rendszer
cust-site-off = Ki
cust-site-theater = A hadszíntéré
cust-site-help = A küldetés kezdetén ennek a rendszernek egy ellenséges állása áll itt.
cust-player-unit = A géped
cust-side = Oldal
cust-type = Típus
cust-waiting-soldier = Katona animációja
cust-soldier-lookout = 1. A horizontot kémleli
cust-soldier-kneeling = 2. Térdelve integet
cust-soldier-waving = 3. Állva integet
cust-cat-rescue = Mentés
cust-soldier = Várakozó katona
cust-soldier-placed = A katona el van helyezve: egy küldetésben csak egy lehet.
cust-soldier-help = Saját katona, akit fel kell venni: szálljon le helikopterrel 40 m-en belül, és maradjon mozdulatlan 10 másodpercig.
cust-soldier-only-target = A felvétele a küldetés egyetlen célja.
cust-issue-two-soldiers = csak egy katona várhat felvételre
cust-issue-soldier-target = a katonának kell az egyetlen célnak lennie
cust-issue-soldier-settings = törölje a katonát, és helyezze el újra
cust-issue-soldier-helicopter = a katona felvételéhez helikopter kell
cust-aircraft = Repülőgép
cust-count = gép
cust-wingmen = kísérő
cust-vehicles = jármű
cust-start = Indulás
cust-start-air = A LEVEGŐBEN
cust-start-ground = REPÜLŐTÉR
cust-start-carrier = HORDOZÓ
cust-starts-at = Indulás innen: { $base }
cust-snap-other = Ott nincs az oldalához tartozó bázis: a másik oldal bázisáról indul.
cust-snap-none = Nincs ilyen bázis a hadszíntéren: a levegőben indul.
cust-heading = Irány
cust-delay = Késleltetés
cust-route = Útvonal
cust-add-waypoints = WAYPOINTOK HOZZÁADÁSA
    .facts =
        Aztán kattints a térképre waypointok hozzáadásához
        A waypointokat húzással mozgathatod, jobb kattintás eltávolít egyet
cust-adding-waypoints = HOZZÁADÁS KÉSZ
cust-loop = ISMÉTLÉS
    .facts =
        Az utolsó waypoint után újra végigrepüli (végigjárja) az útvonalat
cust-action-continue = Továbbhaladás
cust-action-attack = Támadás
cust-action-cap = CAP
cust-action-armed-recon = Fegyveres felderítés
cust-action-sead = SEAD
cust-action-hold = Várakozás
cust-action-land = Leszállás
cust-remove-waypoint = Waypoint eltávolítása
cust-no-target = Még nincs célpont
cust-pick = KIVÁLASZTÁS
cust-lands-at = Leszállás itt: { $base }
cust-altitude = Magasság
cust-delete-unit = EGYSÉG TÖRLÉSE
cust-ready = Repülésre kész.
cust-issues = Javítandó:
cust-issue-no-player = helyezd el a gépedet (EGYSÉGEK, A géped)
cust-issue-two-players = csak egy gép lehet a tiéd
cust-issue-no-primary = válassz elsődleges célpontot
cust-issue-missing-target = egy célpont eltűnt
cust-issue-no-base = { $unit }: nincs bázis, ahonnan indulhatna
cust-issue-enemy-base = { $unit }: a másik oldal bázisáról indul
cust-issue-player-loop = a te útvonalad nem lehet ismétlődő
cust-issue-theater = ismeretlen hadszíntér
cust-zoom-in = Nagyítás
cust-zoom-out = Kicsinyítés
cust-zoom-fit = Az egész hadszíntér

## A briefing

cust-briefing-title = Saját küldetés
cust-briefing-none = Nincs
cust-briefing-primary = Megsemmisítendő: { $targets }
cust-briefing-secondary = Másodlagos: { $targets }
cust-briefing-defend = Megvédendő: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Ellenséges csapásmérő gépek várhatók itt: { $place }. Tartsd a légteret, amíg vissza nem vertük őket: egyetlen áttörő gép is harcképtelenné teheti.
scen-intercept = A korai előrejelzés jelenti: { $aircraft } úton ide: { $place }. Lődd le őket, mielőtt odaérnek.
scen-escorted = Vadászgépek kísérik őket.
scen-cas-column = { $count } páncélozott járműből álló ellenséges oszlop mozog itt: { $place }. Találd meg és semmisítsd meg.
scen-cas-group = { $count } ellenséges páncélozott jármű gyűlt össze itt: { $place }. Semmisítsd meg őket, mielőtt továbbindulnak.
scen-armour = { $count } páncélozott jármű itt: { $place }
