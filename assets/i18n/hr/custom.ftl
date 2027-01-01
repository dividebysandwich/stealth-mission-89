# Vlastite misije: stavka VLASTITA MISIJA u glavnom izborniku, popis igračevih misija i
# uređivač misija (src/custom_mission/) te briefing vlastite misije
# (crates/stealth-mission/src/custom.rs).

## Glavni izbornik

menu-custom-mission = VLASTITA MISIJA
    .facts =
        Misije koje sami složite u uređivaču misija
        Postavite postrojbe, odredite im rute, odaberite ciljeve
        Spremajte, izvozite i uvozite ih kao datoteke

## Popis

cust-list-note = VAŠE MISIJE
cust-none = Još nema vlastitih misija. Pritisnite NOVA i složite jednu.
cust-unnamed = (bez imena)
cust-row = { $theater } · { $date } { $time } · postrojbe: { $units }
cust-row-issues = { $count ->
    [one] { $count } stvar za ispravak prije leta
    [few] { $count } stvari za ispravak prije leta
   *[other] { $count } stvari za ispravak prije leta
}
cust-unreadable = Nije moguće pročitati: { $error }
cust-new = NOVA
    .facts =
        Nova misija u uređivaču
cust-edit = UREDI
    .facts =
        Otvara misiju u uređivaču
cust-copy = KOPIRAJ
    .facts =
        Sprema kopiju misije pod novim imenom
cust-delete = IZBRIŠI
    .facts =
        Briše misiju (prvo pita)
cust-delete-confirm = STVARNO IZBRIŠI
cust-export = IZVEZI
    .facts =
        Zapisuje misiju u datoteku JSON za dijeljenje
cust-import = UVEZI
    .facts =
        Čita misiju iz datoteke JSON
        Na računalu: iz mape izvoza ili ispustite datoteku na prozor
cust-fly = LETI
    .facts =
        Leti misiju
    .issues = Najprije ispravite ono što uređivač navodi
cust-exported = Izvezeno u { $path }
cust-downloaded = Izvezeno: preglednik sprema datoteku
cust-copied = Kopirano u međuspremnik
cust-import-none = U { $path } nema datoteka JSON za uvoz
cust-import-pick = Odaberite datoteku za uvoz:
cust-paste = Zalijepite JSON misije:
cust-imported = Uvezeno: „{ $name }”
cust-import-failed = Uvoz nije uspio: { $error }

## Uređivač

cust-editor = UREĐIVAČ MISIJA
cust-unsaved = NIJE SPREMLJENO
cust-name = Ime
    .hint = Ime misije
cust-save = SPREMI
    .facts =
        Sprema misiju među vaše misije
    .unnamed = Najprije dajte misiji ime
cust-saved = Spremljeno
cust-leave-unsaved = Misija ima nespremljene promjene.
cust-leave = IZAĐI BEZ SPREMANJA
cust-theater-clears = Drugo ratište ili razdoblje uklanja postrojbe, strane zračnih luka i ciljeve.
cust-change-theater = PROMIJENI
cust-page-mission = MISIJA
cust-page-units = POSTROJBE
cust-date = Datum
cust-year = G
cust-month = M
cust-day = D
cust-defences = Obrana ratišta
    .switch = OBRANA RATIŠTA
    .facts =
        Vlastita mjesta SAM ratišta i topovi oko neprijateljskih mjesta
        Svako mjesto na strani najbliže zračne luke
cust-briefing = Briefing
    .hint = Što pilot čuje prije leta
cust-help-mission = Ovdje postavite ratište, datum i vrijeme, zatim postavite postrojbe na stranici POSTROJBE. Kliknite zračnu luku na karti da biste joj postavili stranu.
cust-blue = PLAVI
cust-red = CRVENI
cust-cat-player = Vaš zrakoplov
cust-cat-aircraft = Zrakoplovi
cust-cat-helicopters = Helikopteri
cust-cat-air-defence = Protuzračna obrana
cust-cat-armour = Oklopna vozila
cust-cat-ships = Brodovi
cust-cat-structures = Zgrade
cust-player-placed = Vaš zrakoplov je već postavljen: drugi mora otići.
cust-other-side-types = Tipovi druge strane:
cust-battery = Bitnica { $system }
cust-red-sam-sites = Baterija s ovog popisa može stajati bilo gdje, s lanserima oko svog radara. Mogu se uključiti i vlastiti SAM položaji bojišta: kliknite na jedan na karti.
cust-help-place = Kliknite na kartu da ga postavite.
cust-help-units = Odaberite postrojbu, zatim kliknite na kartu da je postavite.
cust-in-water = Ovo stoji u vodi: mjesto mu je na kopnu.
cust-ship-aground = Ovaj brod ili dio njegove rute je na kopnu: brodovi trebaju vodu.
cust-help-route = Klikanjem na kartu dodajte waypointe. ESC za kraj.
cust-help-pick = Kliknite cilj na karti.
cust-help-select = Kliknite postrojbu, zračnu luku, mjesto SAM ili naselje na karti. Povlačenjem pomičete postrojbe i waypointe.
cust-nothing-selected = Ništa nije odabrano
cust-primary = GLAVNI
cust-secondary-optional = SEKUNDARNI (NEOBAVEZNO)
cust-defend = BRANI
    .facts =
        Mora preživjeti, a ne biti uništen
        Izvršeno nakon ovih minuta ili kad napadača više nema
cust-defend-row = Brani: { $target } ({ $minutes } min)
cust-target = Cilj
cust-owner = Strana
cust-sam-site = Mjesto SAM
cust-place = Naselje
cust-sam-radar = Sustav SAM
cust-site-off = Isključeno
cust-site-theater = Prema ratištu
cust-site-help = Na početku misije ovdje stoji neprijateljsko mjesto ovog sustava.
cust-player-unit = Vaš zrakoplov
cust-side = Strana
cust-type = Vrsta
cust-waiting-soldier = Animacija vojnika
cust-soldier-lookout = 1. Promatra obzor
cust-soldier-kneeling = 2. Kleči i maše
cust-soldier-waving = 3. Stoji i maše
cust-cat-rescue = Spašavanje
cust-soldier = Vojnik koji čeka
cust-soldier-placed = Vojnik je postavljen: misija ima samo jednoga.
cust-soldier-help = Vlastiti vojnik kojeg treba pokupiti: sletite helikopterom na manje od 40 m od njega i mirujte 10 sekundi.
cust-soldier-only-target = Njegov ukrcaj jedini je cilj misije.
cust-issue-two-soldiers = na ukrcaj može čekati samo jedan vojnik
cust-issue-soldier-target = vojnik mora biti jedini cilj
cust-issue-soldier-settings = izbrišite vojnika i ponovno ga postavite
cust-issue-soldier-helicopter = za prihvat vojnika potreban je helikopter
cust-aircraft = Zrakoplov
cust-count = zrakoplovi
cust-wingmen = pratitelji
cust-vehicles = vozila
cust-start = Početak
cust-start-air = U ZRAKU
cust-start-ground = ZRAČNA LUKA
cust-start-carrier = NOSAČ ZRAKOPLOVA
cust-starts-at = Polijeće iz: { $base }
cust-snap-other = Ondje nema baze njegove strane: polijeće iz baze druge strane.
cust-snap-none = Takve baze nema na ratištu: počinje u zraku.
cust-heading = Kurs
cust-delay = Počinje nakon
cust-route = Ruta
cust-add-waypoints = DODAJ WAYPOINTE
    .facts =
        Zatim klikanjem na kartu dodajte waypointe
        Povlačenjem pomičete waypointe, desni klik uklanja jedan
cust-adding-waypoints = ZAVRŠI DODAVANJE
cust-loop = PETLJA
    .facts =
        Nakon posljednjeg waypointa ponovno leti (vozi) rutu
cust-action-continue = Nastavak
cust-action-attack = Napad
cust-action-cap = CAP
cust-action-armed-recon = Naoružano izviđanje
cust-action-sead = SEAD
cust-action-hold = Čekanje
cust-action-land = Slijetanje
cust-remove-waypoint = Ukloni waypoint
cust-no-target = Još nema cilja
cust-pick = ODABERI
cust-lands-at = Slijeće u: { $base }
cust-altitude = Visina
cust-delete-unit = IZBRIŠI POSTROJBU
cust-ready = Spremno za let.
cust-issues = Za ispravak:
cust-issue-no-player = postavite svoj zrakoplov (POSTROJBE, Vaš zrakoplov)
cust-issue-two-players = samo jedan zrakoplov može biti vaš
cust-issue-no-primary = odaberite glavni cilj
cust-issue-missing-target = jedan cilj je nestao
cust-issue-no-base = { $unit }: nema baze za polijetanje
cust-issue-enemy-base = { $unit }: polijeće iz baze druge strane
cust-issue-player-loop = vaša ruta ne može biti petlja
cust-issue-theater = nepoznato ratište
cust-zoom-in = Povećaj
cust-zoom-out = Smanji
cust-zoom-fit = Cijelo ratište

## Briefing

cust-briefing-title = Vlastita misija
cust-briefing-none = Nema
cust-briefing-primary = Uništi: { $targets }
cust-briefing-secondary = Sekundarni: { $targets }
cust-briefing-defend = Brani: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Nad ciljem { $place } očekuju se neprijateljski jurišni zrakoplovi. Drži nebo dok ne budu odbijeni: i samo jedan koji prođe može ga izbaciti iz uporabe.
scen-intercept = Rano upozorenje javlja: { $aircraft } na putu prema cilju { $place }. Obori ih prije nego što stignu.
scen-escorted = Prate ih lovci.
scen-cas-column = Neprijateljska kolona oklopnih vozila ({ $count }) kreće se u blizini: { $place }. Pronađi je i uništi.
scen-cas-group = Neprijateljska oklopna vozila ({ $count }) okupila su se oko mjesta { $place }. Uništi ih prije nego što krenu dalje.
scen-armour = Oklopna vozila ({ $count }) kod mjesta { $place }
