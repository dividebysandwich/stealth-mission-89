# Vlastní mise: položka VLASTNÍ MISE v hlavní nabídce, seznam misí hráče a
# editor misí (src/custom_mission/) a briefing vlastní mise
# (crates/stealth-mission/src/custom.rs).

## Hlavní nabídka

menu-custom-mission = VLASTNÍ MISE
    .facts =
        Mise, které si sami postavíte v editoru misí
        Rozmístěte jednotky, určete jejich trasy, zvolte cíle
        Ukládejte, exportujte a importujte je jako soubory

## Seznam

cust-list-note = VAŠE MISE
cust-none = Zatím žádné vlastní mise. Stiskněte NOVÁ a postavte si jednu.
cust-unnamed = (bez názvu)
cust-row = { $theater } · { $date } { $time } · jednotky: { $units }
cust-row-issues = { $count ->
    [one] { $count } věc k opravě, než se dá letět
    [few] { $count } věci k opravě, než se dá letět
   *[other] { $count } věcí k opravě, než se dá letět
}
cust-unreadable = Nelze načíst: { $error }
cust-new = NOVÁ
    .facts =
        Nová mise v editoru
cust-edit = UPRAVIT
    .facts =
        Otevře misi v editoru
cust-copy = KOPÍROVAT
    .facts =
        Uloží kopii mise pod novým názvem
cust-delete = SMAZAT
    .facts =
        Smaže misi (nejdřív se zeptá)
cust-delete-confirm = OPRAVDU SMAZAT
cust-export = EXPORTOVAT
    .facts =
        Zapíše misi do souboru JSON ke sdílení
cust-import = IMPORTOVAT
    .facts =
        Načte misi ze souboru JSON
        Na počítači: ze složky exportů, nebo pusťte soubor do okna
cust-fly = LETĚT
    .facts =
        Odletí misi
    .issues = Nejdřív opravte, co editor vypisuje
cust-exported = Exportováno do { $path }
cust-downloaded = Exportováno: prohlížeč soubor uloží
cust-copied = Zkopírováno do schránky
cust-import-none = V { $path } nejsou žádné soubory JSON k importu
cust-import-pick = Vyberte soubor k importu:
cust-paste = Vložte JSON mise:
cust-imported = Importováno „{ $name }“
cust-import-failed = Import se nezdařil: { $error }

## Editor

cust-editor = EDITOR MISÍ
cust-unsaved = NEULOŽENO
cust-name = Název
    .hint = Název mise
cust-save = ULOŽIT
    .facts =
        Uloží misi mezi vaše mise
    .unnamed = Nejdřív misi pojmenujte
cust-saved = Uloženo
cust-leave-unsaved = Mise má neuložené změny.
cust-leave = ODEJÍT BEZ ULOŽENÍ
cust-theater-clears = Jiný operační prostor nebo éra odstraní jednotky, strany letišť i cíle.
cust-change-theater = ZMĚNIT
cust-page-mission = MISE
cust-page-units = JEDNOTKY
cust-date = Datum
cust-year = R
cust-month = M
cust-day = D
cust-defences = Obrana operačního prostoru
    .switch = OBRANA OPERAČNÍHO PROSTORU
    .facts =
        Vlastní stanoviště SAM operačního prostoru a kanóny kolem nepřátelských míst
        Každé stanoviště na straně nejbližšího letiště
cust-briefing = Briefing
    .hint = Co se pilot dozví před letem
cust-help-mission = Zde nastavte operační prostor, datum a počasí, pak rozmístěte jednotky na stránce JEDNOTKY. Kliknutím na letiště na mapě nastavíte jeho stranu.
cust-blue = MODŘÍ
cust-red = ČERVENÍ
cust-cat-player = Vaše letadlo
cust-cat-aircraft = Letadla
cust-cat-helicopters = Vrtulníky
cust-cat-air-defence = Protivzdušná obrana
cust-cat-armour = Obrněná technika
cust-cat-ships = Lodě
cust-cat-structures = Budovy
cust-player-placed = Vaše letadlo už je rozmístěno: druhé musí pryč.
cust-other-side-types = Typy druhé strany:
cust-battery = Baterie { $system }
cust-red-sam-sites = Baterie z tohoto seznamu může stát kdekoli, odpalovací zařízení kolem svého radaru. Zapnout lze i vlastní stanoviště SAM bojiště: klikněte na některé na mapě.
cust-help-place = Kliknutím na mapu ho umístíte.
cust-help-units = Vyberte jednotku a kliknutím na mapu ji umístěte.
cust-in-water = Tohle stojí ve vodě: patří na pevninu.
cust-ship-aground = Tato loď nebo část její trasy je na pevnině: lodě potřebují vodu.
cust-help-route = Klikáním na mapu přidávejte waypointy. ESC pro ukončení.
cust-help-pick = Klikněte na cíl na mapě.
cust-help-select = Klikněte na jednotku, letiště, stanoviště SAM nebo místo na mapě. Jednotky a waypointy přesunete tažením.
cust-nothing-selected = Nic není vybráno
cust-primary = HLAVNÍ
cust-secondary-optional = VEDLEJŠÍ (VOLITELNÉ)
cust-defend = BRÁNIT
    .facts =
        Má přežít, ne být zničen
        Splněno po těchto minutách, nebo když útočníci zmizí
cust-defend-row = Bránit: { $target } ({ $minutes } min)
cust-target = Cíl
cust-owner = Strana
cust-sam-site = Stanoviště SAM
cust-place = Místo
cust-sam-radar = Systém SAM
cust-site-off = Vypnuto
cust-site-theater = Podle operačního prostoru
cust-site-help = Na začátku mise tu stojí nepřátelské stanoviště tohoto systému.
cust-player-unit = Vaše letadlo
cust-side = Strana
cust-type = Typ
cust-waiting-soldier = Animace vojáka
cust-soldier-lookout = 1. Vyhlíží do dálky
cust-soldier-kneeling = 2. Klečí a mává
cust-soldier-waving = 3. Stojí a mává
cust-cat-rescue = Záchrana
cust-soldier = Čekající voják
cust-soldier-placed = Voják je umístěn: mise má jen jednoho.
cust-soldier-help = Vlastní voják k vyzvednutí: přistaňte s vrtulníkem do 40 m od něj a 10 sekund stůjte.
cust-soldier-only-target = Jeho vyzvednutí je jediným cílem mise.
cust-issue-two-soldiers = na vyzvednutí může čekat jen jeden voják
cust-issue-soldier-target = voják musí být jediným cílem
cust-issue-soldier-settings = vojáka smažte a umístěte znovu
cust-issue-soldier-helicopter = k vyzvednutí vojáka je potřeba vrtulník
cust-aircraft = Letadlo
cust-count = letadla
cust-wingmen = wingmani
cust-vehicles = vozidla
cust-start = Start
cust-start-air = VE VZDUCHU
cust-start-ground = LETIŠTĚ
cust-start-carrier = LETADLOVÁ LOĎ
cust-starts-at = Startuje z: { $base }
cust-snap-other = Není tam žádná základna jeho strany: startuje ze základny druhé strany.
cust-snap-none = Taková základna v operačním prostoru není: startuje ve vzduchu.
cust-heading = Kurz
cust-delay = Startuje po
cust-route = Trasa
cust-add-waypoints = PŘIDAT WAYPOINTY
    .facts =
        Pak kliknutím na mapu přidávejte waypointy
        Waypointy přesunete tažením, pravé tlačítko jeden odebere
cust-adding-waypoints = UKONČIT PŘIDÁVÁNÍ
cust-loop = SMYČKA
    .facts =
        Po posledním waypointu letí (jede) trasu znovu
cust-action-continue = Pokračovat
cust-action-attack = Útok
cust-action-cap = CAP
cust-action-armed-recon = Ozbrojený průzkum
cust-action-sead = SEAD
cust-action-hold = Vyčkávání
cust-action-land = Přistání
cust-remove-waypoint = Odebrat waypoint
cust-no-target = Zatím bez cíle
cust-pick = VYBRAT
cust-lands-at = Přistane na: { $base }
cust-altitude = Výška
cust-delete-unit = SMAZAT JEDNOTKU
cust-ready = Připraveno k letu.
cust-issues = K opravě:
cust-issue-no-player = rozmístěte své letadlo (JEDNOTKY, Vaše letadlo)
cust-issue-two-players = vaše může být jen jedno letadlo
cust-issue-no-primary = zvolte hlavní cíl
cust-issue-missing-target = jeden cíl zmizel
cust-issue-no-base = { $unit }: nemá základnu, odkud startovat
cust-issue-enemy-base = { $unit }: startuje ze základny druhé strany
cust-issue-player-loop = vaše trasa nemůže být smyčka
cust-issue-theater = neznámý operační prostor
cust-zoom-in = Přiblížit
cust-zoom-out = Oddálit
cust-zoom-fit = Celý operační prostor

## Briefing

cust-briefing-title = Vlastní mise
cust-briefing-none = Žádné
cust-briefing-primary = Zničit: { $targets }
cust-briefing-secondary = Vedlejší: { $targets }
cust-briefing-defend = Bránit: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Nad { $place } se očekávají nepřátelské bitevní letouny. Udržte tam vzdušný prostor, dokud nebudou odraženy: i jediný, který pronikne, může cíl vyřadit.
scen-intercept = Včasná výstraha hlásí: { $aircraft } míří na { $place }. Sestřelte je dřív, než tam dorazí.
scen-escorted = Doprovázejí je stíhačky.
scen-cas-column = Nepřátelská kolona obrněných vozidel ({ $count }) je na pochodu poblíž { $place }. Najděte ji a zničte.
scen-cas-group = Kolem { $place } se shromáždila nepřátelská obrněná vozidla ({ $count }). Zničte je, než vyrazí dál.
scen-armour = Obrněná vozidla poblíž { $place }: { $count }
