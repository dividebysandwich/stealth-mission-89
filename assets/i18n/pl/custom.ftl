# Misje własne: pozycja MISJA WŁASNA w menu głównym, lista misji gracza i
# edytor misji (src/custom_mission/) oraz odprawa misji własnej
# (crates/stealth-mission/src/custom.rs).

## Menu główne

menu-custom-mission = MISJA WŁASNA
    .facts =
        Misje budowane samodzielnie w edytorze misji
        Rozmieścić jednostki, wyznaczyć ich trasy, wybrać cele
        Zapisywać, eksportować i importować je jako pliki

## Lista

cust-list-note = TWOJE MISJE
cust-none = Nie ma jeszcze misji własnych. Naciśnij NOWA, aby zbudować pierwszą.
cust-unnamed = (bez nazwy)
cust-row = { $theater } · { $date } { $time } · jednostki: { $units }
cust-row-issues = { $count ->
    [one] { $count } rzecz do poprawienia przed lotem
    [few] { $count } rzeczy do poprawienia przed lotem
    [many] { $count } rzeczy do poprawienia przed lotem
   *[other] { $count } rzeczy do poprawienia przed lotem
}
cust-unreadable = Nie udało się odczytać: { $error }
cust-new = NOWA
    .facts =
        Nowa misja w edytorze
cust-edit = EDYTOWAĆ
    .facts =
        Otwiera misję w edytorze
cust-copy = KOPIOWAĆ
    .facts =
        Zapisuje kopię misji pod nową nazwą
cust-delete = USUNĄĆ
    .facts =
        Usuwa misję (najpierw pyta)
cust-delete-confirm = NAPRAWDĘ USUNĄĆ
cust-export = EKSPORTOWAĆ
    .facts =
        Zapisuje misję do pliku JSON do udostępnienia
cust-import = IMPORTOWAĆ
    .facts =
        Wczytuje misję z pliku JSON
        Na komputerze: z folderu eksportu albo upuść plik na okno
cust-fly = LECIEĆ
    .facts =
        Lot w tej misji
    .issues = Najpierw popraw to, co wymienia edytor
cust-exported = Wyeksportowano do { $path }
cust-downloaded = Wyeksportowano: przeglądarka zapisuje plik
cust-copied = Skopiowano do schowka
cust-import-none = Brak plików JSON do zaimportowania w { $path }
cust-import-pick = Wybierz plik do zaimportowania:
cust-paste = Wklej JSON misji:
cust-imported = Zaimportowano „{ $name }”
cust-import-failed = Nie udało się zaimportować: { $error }

## Edytor

cust-editor = EDYTOR MISJI
cust-unsaved = NIEZAPISANA
cust-name = Nazwa
    .hint = Nazwa misji
cust-save = ZAPISAĆ
    .facts =
        Zapisuje misję wśród twoich misji
    .unnamed = Najpierw nadaj misji nazwę
cust-saved = Zapisano
cust-leave-unsaved = Misja ma niezapisane zmiany.
cust-leave = WYJŚĆ BEZ ZAPISU
cust-theater-clears = Inny teatr działań lub epoka usuwa jednostki, strony lotnisk i cele.
cust-change-theater = ZMIENIĆ
cust-page-mission = MISJA
cust-page-units = JEDNOSTKI
cust-date = Data
cust-year = R
cust-month = M
cust-day = D
cust-defences = Obrona teatru działań
    .switch = OBRONA TEATRU DZIAŁAŃ
    .facts =
        Własne stanowiska SAM teatru działań i działka wokół miejsc wroga
        Każde stanowisko po stronie najbliższego lotniska
cust-briefing = Odprawa
    .hint = Co pilot usłyszy przed lotem
cust-help-mission = Tutaj ustaw teatr działań, datę i pogodę, a potem rozmieść jednostki na stronie JEDNOSTKI. Kliknij lotnisko na mapie, aby ustawić jego stronę.
cust-blue = NIEBIESCY
cust-red = CZERWONI
cust-cat-player = Twój samolot
cust-cat-aircraft = Samoloty
cust-cat-helicopters = Śmigłowce
cust-cat-air-defence = Obrona przeciwlotnicza
cust-cat-armour = Pojazdy pancerne
cust-cat-ships = Okręty i statki
cust-cat-structures = Budynki
cust-player-placed = Twój samolot jest już rozmieszczony: drugi trzeba usunąć.
cust-other-side-types = Typy drugiej strony:
cust-battery = Bateria { $system }
cust-red-sam-sites = Bateria z tej listy może stać wszędzie, z wyrzutniami wokół radaru. Można też włączyć własne stanowiska SAM teatru: kliknij jedno na mapie.
cust-help-place = Kliknij na mapie, aby to umieścić.
cust-help-units = Wybierz jednostkę, a potem kliknij na mapie, aby ją umieścić.
cust-in-water = To stoi w wodzie: jego miejsce jest na lądzie.
cust-ship-aground = Ten okręt lub część jego trasy jest na lądzie: okręty potrzebują wody.
cust-help-route = Klikaj na mapie, aby dodać waypointy. ESC kończy.
cust-help-pick = Kliknij cel na mapie.
cust-help-select = Kliknij jednostkę, lotnisko, stanowisko SAM lub miejsce na mapie. Przeciągaj jednostki i waypointy, aby je przesunąć.
cust-nothing-selected = Nic nie wybrano
cust-primary = GŁÓWNY
cust-secondary-optional = DODATKOWY (OPCJONALNIE)
cust-defend = BROŃ
    .facts =
        Ma przetrwać, a nie zostać zniszczony
        Wykonane po tylu minutach albo gdy nie ma już napastników
cust-defend-row = Bronić: { $target } ({ $minutes } min)
cust-target = Cel
cust-owner = Strona
cust-sam-site = Stanowisko SAM
cust-place = Miejsce
cust-sam-radar = System SAM
cust-site-off = Wyłączone
cust-site-theater = Jak w teatrze działań
cust-site-help = Gdy misja się zaczyna, stoi tu wrogie stanowisko tego systemu.
cust-player-unit = Twój samolot
cust-side = Strona
cust-type = Typ
cust-waiting-soldier = Animacja żołnierza
cust-soldier-lookout = 1. Wypatruje na horyzoncie
cust-soldier-kneeling = 2. Klęczy i macha
cust-soldier-waving = 3. Stoi i macha
cust-cat-rescue = Ratunek
cust-soldier = Czekający żołnierz
cust-soldier-placed = Żołnierz jest już ustawiony: misja ma tylko jednego.
cust-soldier-help = Własny żołnierz do podjęcia: wyląduj śmigłowcem mniej niż 40 m od niego i stój nieruchomo przez 10 sekund.
cust-soldier-only-target = Jego podjęcie to jedyny cel misji.
cust-issue-two-soldiers = na podjęcie może czekać tylko jeden żołnierz
cust-issue-soldier-target = żołnierz musi być jedynym celem
cust-issue-soldier-settings = usuń żołnierza i ustaw go ponownie
cust-issue-soldier-helicopter = do podjęcia żołnierza potrzebny jest śmigłowiec
cust-aircraft = Samolot
cust-count = samoloty
cust-wingmen = skrzydłowi
cust-vehicles = pojazdy
cust-start = Start
cust-start-air = W POWIETRZU
cust-start-ground = LOTNISKO
cust-start-carrier = LOTNISKOWIEC
cust-starts-at = Startuje z: { $base }
cust-snap-other = Brak tam bazy jego strony: startuje z bazy drugiej strony.
cust-snap-none = Brak takiej bazy w teatrze działań: startuje w powietrzu.
cust-heading = Kurs
cust-delay = Start po
cust-route = Trasa
cust-add-waypoints = DODAĆ WAYPOINTY
    .facts =
        Potem kliknij na mapie, aby dodać waypointy
        Przeciągaj waypointy, aby je przesunąć; prawy przycisk usuwa waypoint
cust-adding-waypoints = ZAKOŃCZYĆ DODAWANIE
cust-loop = PĘTLA
    .facts =
        Po ostatnim waypoincie leci (jedzie) trasą od nowa
cust-action-continue = Dalej
cust-action-attack = Atak
cust-action-cap = CAP
cust-action-armed-recon = Rozpoznanie zbrojne
cust-action-sead = SEAD
cust-action-hold = Oczekiwanie
cust-action-land = Lądowanie
cust-remove-waypoint = Usuń waypoint
cust-no-target = Jeszcze brak celu
cust-pick = WYBRAĆ
cust-lands-at = Ląduje w: { $base }
cust-altitude = Wysokość
cust-delete-unit = USUNĄĆ JEDNOSTKĘ
cust-ready = Gotowa do lotu.
cust-issues = Do poprawienia:
cust-issue-no-player = rozmieść swój samolot (JEDNOSTKI, Twój samolot)
cust-issue-two-players = tylko jeden samolot może być twój
cust-issue-no-primary = wybierz cel główny
cust-issue-missing-target = jeden z celów zniknął
cust-issue-no-base = { $unit }: brak bazy do startu
cust-issue-enemy-base = { $unit }: startuje z bazy drugiej strony
cust-issue-player-loop = twoja trasa nie może być pętlą
cust-issue-theater = nieznany teatr działań
cust-zoom-in = Przybliż
cust-zoom-out = Oddal
cust-zoom-fit = Cały teatr działań

## Odprawa

cust-briefing-title = Misja własna
cust-briefing-none = Brak
cust-briefing-primary = Zniszczyć: { $targets }
cust-briefing-secondary = Dodatkowe: { $targets }
cust-briefing-defend = Bronić: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Nad celem { $place } spodziewane są wrogie samoloty uderzeniowe. Utrzymaj niebo, aż zostaną odparte: nawet jeden, który się przedrze, może wyłączyć go z walki.
scen-intercept = Wczesne ostrzeganie melduje: { $aircraft } w drodze do celu { $place }. Zestrzel je, zanim tam dotrą.
scen-escorted = Eskortują je myśliwce.
scen-cas-column = Wroga kolumna pojazdów pancernych ({ $count }) jest w marszu w pobliżu: { $place }. Znajdź ją i zniszcz.
scen-cas-group = Wrogie pojazdy pancerne ({ $count }) zebrały się wokół: { $place }. Zniszcz je, zanim ruszą dalej.
scen-armour = Pojazdy pancerne ({ $count }) w pobliżu: { $place }
