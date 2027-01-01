# Vlastné misie: položka VLASTNÁ MISIA v hlavnej ponuke, zoznam misií hráča a
# editor misií (src/custom_mission/) a briefing vlastnej misie
# (crates/stealth-mission/src/custom.rs).

## Hlavná ponuka

menu-custom-mission = VLASTNÁ MISIA
    .facts =
        Misie, ktoré si sami postavíte v editore misií
        Rozmiestnite jednotky, určte ich trasy, zvoľte ciele
        Ukladajte, exportujte a importujte ich ako súbory

## Zoznam

cust-list-note = VAŠE MISIE
cust-none = Zatiaľ žiadne vlastné misie. Stlačte NOVÁ a postavte si jednu.
cust-unnamed = (bez názvu)
cust-row = { $theater } · { $date } { $time } · jednotky: { $units }
cust-row-issues = { $count ->
    [one] { $count } vec na opravu, kým sa dá letieť
    [few] { $count } veci na opravu, kým sa dá letieť
   *[other] { $count } vecí na opravu, kým sa dá letieť
}
cust-unreadable = Nedá sa načítať: { $error }
cust-new = NOVÁ
    .facts =
        Nová misia v editore
cust-edit = UPRAVIŤ
    .facts =
        Otvorí misiu v editore
cust-copy = KOPÍROVAŤ
    .facts =
        Uloží kópiu misie pod novým názvom
cust-delete = ODSTRÁNIŤ
    .facts =
        Odstráni misiu (najprv sa opýta)
cust-delete-confirm = NAOZAJ ODSTRÁNIŤ
cust-export = EXPORTOVAŤ
    .facts =
        Zapíše misiu do súboru JSON na zdieľanie
cust-import = IMPORTOVAŤ
    .facts =
        Načíta misiu zo súboru JSON
        Na počítači: z priečinka exportov, alebo pustite súbor do okna
cust-fly = LIETAŤ
    .facts =
        Odletí misiu
    .issues = Najprv opravte, čo editor vypisuje
cust-exported = Exportované do { $path }
cust-downloaded = Exportované: prehliadač súbor uloží
cust-copied = Skopírované do schránky
cust-import-none = V { $path } nie sú žiadne súbory JSON na import
cust-import-pick = Vyberte súbor na import:
cust-paste = Vložte JSON misie:
cust-imported = Importované „{ $name }“
cust-import-failed = Import zlyhal: { $error }

## Editor

cust-editor = EDITOR MISIÍ
cust-unsaved = NEULOŽENÉ
cust-name = Názov
    .hint = Názov misie
cust-save = ULOŽIŤ
    .facts =
        Uloží misiu medzi vaše misie
    .unnamed = Najprv misiu pomenujte
cust-saved = Uložené
cust-leave-unsaved = Misia má neuložené zmeny.
cust-leave = ODÍSŤ BEZ ULOŽENIA
cust-theater-clears = Iný operačný priestor alebo éra odstráni jednotky, strany letísk aj ciele.
cust-change-theater = ZMENIŤ
cust-page-mission = MISIA
cust-page-units = JEDNOTKY
cust-date = Dátum
cust-year = R
cust-month = M
cust-day = D
cust-defences = Obrana operačného priestoru
    .switch = OBRANA OPERAČNÉHO PRIESTORU
    .facts =
        Vlastné stanovištia SAM operačného priestoru a kanóny okolo nepriateľských miest
        Každé stanovište na strane najbližšieho letiska
cust-briefing = Briefing
    .hint = Čo sa pilot dozvie pred letom
cust-help-mission = Tu nastavte operačný priestor, dátum a počasie, potom rozmiestnite jednotky na stránke JEDNOTKY. Kliknutím na letisko na mape nastavíte jeho stranu.
cust-blue = MODRÍ
cust-red = ČERVENÍ
cust-cat-player = Vaše lietadlo
cust-cat-aircraft = Lietadlá
cust-cat-helicopters = Vrtuľníky
cust-cat-air-defence = Protivzdušná obrana
cust-cat-armour = Obrnená technika
cust-cat-ships = Lode
cust-cat-structures = Budovy
cust-player-placed = Vaše lietadlo je už rozmiestnené: druhé musí preč.
cust-other-side-types = Typy druhej strany:
cust-battery = Batéria { $system }
cust-red-sam-sites = Batéria z tohto zoznamu môže stáť kdekoľvek, odpaľovacie zariadenia okolo svojho radaru. Zapnúť možno aj vlastné stanovištia SAM bojiska: kliknite na niektoré na mape.
cust-help-place = Kliknutím na mapu ho umiestnite.
cust-help-units = Vyberte jednotku a kliknutím na mapu ju umiestnite.
cust-in-water = Toto stojí vo vode: patrí na pevninu.
cust-ship-aground = Táto loď alebo časť jej trasy je na pevnine: lode potrebujú vodu.
cust-help-route = Klikaním na mapu pridávajte waypointy. ESC na ukončenie.
cust-help-pick = Kliknite na cieľ na mape.
cust-help-select = Kliknite na jednotku, letisko, stanovište SAM alebo miesto na mape. Jednotky a waypointy presuniete ťahaním.
cust-nothing-selected = Nič nie je vybrané
cust-primary = HLAVNÝ
cust-secondary-optional = VEDĽAJŠÍ (VOLITEĽNÉ)
cust-defend = BRÁNIŤ
    .facts =
        Má prežiť, nie byť zničený
        Splnené po týchto minútach, alebo keď útočníci zmiznú
cust-defend-row = Brániť: { $target } ({ $minutes } min)
cust-target = Cieľ
cust-owner = Strana
cust-sam-site = Stanovište SAM
cust-place = Miesto
cust-sam-radar = Systém SAM
cust-site-off = Vypnuté
cust-site-theater = Podľa operačného priestoru
cust-site-help = Na začiatku misie tu stojí nepriateľské stanovište tohto systému.
cust-player-unit = Vaše lietadlo
cust-side = Strana
cust-type = Typ
cust-waiting-soldier = Animácia vojaka
cust-soldier-lookout = 1. Vyzerá do diaľky
cust-soldier-kneeling = 2. Kľačí a máva
cust-soldier-waving = 3. Stojí a máva
cust-cat-rescue = Záchrana
cust-soldier = Čakajúci vojak
cust-soldier-placed = Vojak je umiestnený: misia má len jedného.
cust-soldier-help = Vlastný vojak na vyzdvihnutie: pristaňte s vrtuľníkom do 40 m od neho a 10 sekúnd stojte.
cust-soldier-only-target = Jeho vyzdvihnutie je jediným cieľom misie.
cust-issue-two-soldiers = na vyzdvihnutie môže čakať len jeden vojak
cust-issue-soldier-target = vojak musí byť jediným cieľom
cust-issue-soldier-settings = vojaka zmažte a umiestnite znova
cust-issue-soldier-helicopter = na vyzdvihnutie vojaka je potrebný vrtuľník
cust-aircraft = Lietadlo
cust-count = lietadlá
cust-wingmen = wingmani
cust-vehicles = vozidlá
cust-start = Štart
cust-start-air = VO VZDUCHU
cust-start-ground = LETISKO
cust-start-carrier = LIETADLOVÁ LOĎ
cust-starts-at = Štartuje z: { $base }
cust-snap-other = Nie je tam žiadna základňa jeho strany: štartuje zo základne druhej strany.
cust-snap-none = Taká základňa v operačnom priestore nie je: štartuje vo vzduchu.
cust-heading = Kurz
cust-delay = Štartuje po
cust-route = Trasa
cust-add-waypoints = PRIDAŤ WAYPOINTY
    .facts =
        Potom kliknutím na mapu pridávajte waypointy
        Waypointy presuniete ťahaním, pravé tlačidlo jeden odoberie
cust-adding-waypoints = UKONČIŤ PRIDÁVANIE
cust-loop = SLUČKA
    .facts =
        Po poslednom waypointe letí (ide) trasu znova
cust-action-continue = Pokračovať
cust-action-attack = Útok
cust-action-cap = CAP
cust-action-armed-recon = Ozbrojený prieskum
cust-action-sead = SEAD
cust-action-hold = Vyčkávanie
cust-action-land = Pristátie
cust-remove-waypoint = Odobrať waypoint
cust-no-target = Zatiaľ bez cieľa
cust-pick = VYBRAŤ
cust-lands-at = Pristane na: { $base }
cust-altitude = Výška
cust-delete-unit = ODSTRÁNIŤ JEDNOTKU
cust-ready = Pripravené na let.
cust-issues = Na opravu:
cust-issue-no-player = rozmiestnite svoje lietadlo (JEDNOTKY, Vaše lietadlo)
cust-issue-two-players = vaše môže byť len jedno lietadlo
cust-issue-no-primary = zvoľte hlavný cieľ
cust-issue-missing-target = jeden cieľ zmizol
cust-issue-no-base = { $unit }: nemá základňu, odkiaľ štartovať
cust-issue-enemy-base = { $unit }: štartuje zo základne druhej strany
cust-issue-player-loop = vaša trasa nemôže byť slučka
cust-issue-theater = neznámy operačný priestor
cust-zoom-in = Priblížiť
cust-zoom-out = Oddialiť
cust-zoom-fit = Celý operačný priestor

## Briefing

cust-briefing-title = Vlastná misia
cust-briefing-none = Žiadne
cust-briefing-primary = Zničiť: { $targets }
cust-briefing-secondary = Vedľajšie: { $targets }
cust-briefing-defend = Brániť: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Nad { $place } sa očakávajú nepriateľské bitevné lietadlá. Udržte tam vzdušný priestor, kým nebudú odrazené: aj jediné, ktoré prenikne, môže cieľ vyradiť.
scen-intercept = Včasná výstraha hlási: { $aircraft } smeruje na { $place }. Zostreľte ich skôr, než tam dorazia.
scen-escorted = Sprevádzajú ich stíhačky.
scen-cas-column = Nepriateľská kolóna obrnených vozidiel ({ $count }) je na pochode blízko { $place }. Nájdite ju a zničte.
scen-cas-group = Okolo { $place } sa zhromaždili nepriateľské obrnené vozidlá ({ $count }). Zničte ich, kým nevyrazia ďalej.
scen-armour = Obrnené vozidlá blízko { $place }: { $count }
