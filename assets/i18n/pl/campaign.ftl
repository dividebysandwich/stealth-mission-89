# Wiadomości, dziennik, tablica misji i odmowy kampanii dynamicznej (crates/stealth-campaign,
# stealth-host, stealth-net): tworzone na serwerze, tłumaczone przez grę każdego gracza. Nazwy
# miejsc i pilotów są przekazywane bez zmian.

## Wiadomości i dziennik

cl-campaign-started = Kampania rozpoczęta
cl-a-pilot = Pilot
cl-exclaim = { $text }!
cl-airfield-destroyed = Lotnisko { $place } zniszczone
cl-sam-destroyed = Stanowisko SAM - { $place } - zniszczone
cl-fx-sam = Stanowisko SAM { $place } wyeliminowane: naprawa potrwa { $mins } min lub dłużej
cl-fx-airfield = Lotnisko { $place } wyłączone z użytku na { $mins } min lub dłużej; następny nalot wroga opóźniony o { $delay } min
cl-fx-city = { $place } w ruinach: wróg traci { $loss } zasobów i { $income } na godzinę; jego następny konwój i desant opóźnione o { $delay } min
cl-fx-cap = Twój patrol CAP trzymał naloty i desanty wroga z dala od { $place }
cl-fx-escort = Twoja eskorta trzymała myśliwce wroga z dala od śmigłowców lecących do { $place }
cl-fx-lost-fighter = Twoja maszyna stracona: twoja strona ma o jeden myśliwiec mniej
cl-fx-lost-helicopter = Twój śmigłowiec stracony: twoja strona ma o jeden śmigłowiec mniej
cl-operation-go = Operacja { $place } przygotowana: śmigłowce lecą
cl-diverted = Przekierowano do { $title }
cl-ai-mission-launched = Klucz SI wystartował na { $title }: { $count } × { $aircraft }
cl-ai-mission-done = Klucz SI wykonał { $title }
cl-ai-mission-failed = Klucz SI wrócił, nie wykonując { $title }
cl-took-control = Przejęto maszynę SI: { $title }
cl-joined-crew = { $name } dołączył do załogi jako strzelec: { $title }
cl-handed-sortie = { $name } przejął maszynę z konsoli strzelca: { $title }
cl-ship-sunk = Okręt zatopiony
cl-why-all-lost = utracono wszystkie śmigłowce
cl-why-landed-short = śmigłowce wylądowały przed celem
cl-why-garrison = garnizon wciąż go utrzymywał
cl-why-lost = śmigłowce zostały utracone
cl-why-turned-back = śmigłowce zawróciły
cl-heli-lost = Stracono śmigłowiec - { $place }: pozostało { $left }
cl-enemy-heli-down = Zestrzelono śmigłowiec wroga - { $place }: pozostało { $left }
cl-insertion-failed-why = Desant - { $place } - nieudany: { $why }
cl-insertion-failed = Desant - { $place } - nieudany
cl-enemy-insertion-stopped = Desant wroga - { $place } - powstrzymany
cl-captured = Zdobyto: { $place }
cl-lost = Utracono na rzecz wroga: { $place }
cl-insertion-ordered = Zlecono desant - { $place }: śmigłowce startują z { $base } za { $mins } min
cl-insertion-command = Desant - { $place } - zlecony przez dowództwo: śmigłowce startują z { $base } za { $mins } min
cl-enemy-insertion-intel = Wywiad: śmigłowce wroga startują z { $base } za { $mins } min, cel: { $place }
cl-insertion-leads = Desant - { $place }: śmigłowce prowadzi { $who }
cl-helis-on-way = Śmigłowce w drodze, cel: { $place }
cl-helis-lift-off = Śmigłowce desantowe startują, cel: { $place }
cl-enemy-helis-on-way = Śmigłowce wroga w drodze, cel: { $place }
cl-enemy-helis-inbound = Śmigłowce wroga nadlatują, cel: { $place }!
cl-fighters-scrambled = Alarmowy start myśliwców wroga
cl-insertion-called-off = Desant - { $place } - odwołany: brak śmigłowców
cl-enemy-insertion-called-off = Desant wroga - { $place } - odwołany
cl-status-pending = Śmigłowce startują z { $base } za { $mins } min, potem ok. { $flight } min lotu, cel: { $place }
cl-status-enroute = Śmigłowce z { $base } nadlatują, cel: { $place }, przylot za ok. { $mins } min
cl-sam-repaired = { $place }: stanowisko SAM naprawione
cl-airfield-repaired = { $place }: lotnisko naprawione
cl-cap-scrambled = Alarmowy start CAP z { $base }
cl-raid-intel = Wywiad: samoloty uderzeniowe wroga zaatakują lotnisko { $place } za { $mins } min
cl-sead-intel = Wywiad: samoloty SEAD wroga zaatakują baterię SAM ({ $place }) za { $mins } min
cl-infra-intel = Wywiad: wrogie samoloty szturmowe zaatakują nasze stanowisko { $site } za { $mins } min
cl-raid-turned-back = { $raid } zawróciły - { $place }
cl-raid-on-way = { $raid } w drodze, cel: { $place }
cl-raid-inbound = { $raid } nadlatują, cel: { $place }!
cl-raid-hit = { $raid } trafiły cel: { $target }
cl-sead-hit = Samoloty SEAD wroga trafiły baterię SAM ({ $place })
cl-sam-battery-restored = { $place }: bateria SAM znów w gotowości bojowej
cl-infra-hit = Wrogie samoloty trafiły nasze stanowisko { $site }
cl-site-destroyed = Nasze stanowisko { $site } zniszczone
cl-ai-site-ordered = Dowództwo zarządza nowe stanowisko { $site } przeciw nalotom: jego ładunek jest na tablicy
cl-site-fast-tracked = { $who } przyspieszył budowę { $site } za { $cost } zasobów: gotowe do walki
cl-target-generic = cel
cl-target-airfield = lotnisko { $place }
cl-target-city = miasto { $place }
cl-target-sam = stanowisko SAM ({ $place })
cl-raid-missed = { $raid } nie przedarły się - { $place }
cl-drones-stopped = Atak dronów - { $place } - powstrzymany
cl-raid-repelled = Nalot wroga - { $place } - odparty
cl-victory = ZWYCIĘSTWO: wróg nie ma już żadnego lotniska
cl-defeat = PORAŻKA: nie zostało żadne sojusznicze lotnisko
cl-raid-ai-sead = Samoloty SEAD SI
cl-raid-drones = Drony wroga
cl-raid-strike = Samoloty uderzeniowe wroga
cl-raid-sead = Samoloty SEAD wroga
cl-battery-destroyed = Bateria wroga - { $place } - zniszczona
cl-battery-intel = Wywiad: wróg wysunął baterię działek w rejon: { $place }
cl-convoy-launched = Kolumna pancerna wyrusza z: { $from }, by zdobyć: { $place }
cl-enemy-convoy-intel = Wywiad: wroga kolumna pancerna wyrusza z: { $from } w kierunku: { $place }
cl-convoy-destroyed = Kolumna pancerna w kierunku: { $place } - zniszczona
cl-enemy-convoy-destroyed = Wroga kolumna pancerna w kierunku: { $place } - zniszczona
cl-convoy-lost = Nasza kolumna pancerna w kierunku: { $place } została zniszczona
cl-convoy-cleared = Pancerni oczyścili { $place } bez piechoty: śmigłowce mają to zająć
cl-enemy-convoy-cleared = Wrogie czołgi oczyściły { $place }: spodziewaj się śmigłowców
cl-awacs-home = AWACS wroga zawraca do bazy
cl-awacs-intel = Wywiad: AWACS wroga startuje za linią: { $place }; naprowadza myśliwce wroga, dopóki nie zostanie zestrzelony
cl-awacs-down = AWACS wroga zestrzelony
cl-awacs-down-news = AWACS wroga zestrzelony!
cl-awacs-landed = AWACS wroga wylądował
cl-awacs-landed-news = AWACS wroga wylądował
cl-drones-intel = Wywiad: drony szturmowe wroga zostaną wystrzelone za { $mins } min, cel: { $target }
cl-support = { $who } wzywa SEAD SI - { $place }: samoloty uderzeniowe z { $base }: { $count }, za { $mins } min
cl-sortie-from = { $title } - start: { $base }
cl-verdict-success = cel osiągnięty
cl-verdict-failed = cel nieosiągnięty
cl-verdict-raid = oczekiwanie na nalot
cl-verdict-rescue = oczekiwanie na ratunek
cl-verdict-insertion = oczekiwanie na desant
cl-sortie-ended = { $title }: { $end } - { $verdict }
cl-troops-out = Żołnierze wysadzeni - { $place }
cl-aboard = { $pilot } jest na pokładzie: odwieź go do bazy
cl-objective = { $title }: cel osiągnięty
cl-recon = Zdjęcia rozpoznawcze - { $place }: obrona miejsca rozpoznana
cl-package = Pakiet - { $place }: { $kinds } - +{ $bonus } dla: { $pilots }
cl-supply-patriot = bateria Patriot ({ $place })
cl-supply-hawk = bateria Hawk ({ $place })
cl-supply-nasams = bateria NASAMS ({ $place })
cl-supply-gepard = Gepard ({ $place })
cl-supply-m163 = M163 ({ $place })
cl-supply-chaparral = Chaparral ({ $place })
cl-supply-drones = centrum dowodzenia dronami ({ $place })
cl-resupply-requested = { $who } prosi o zaopatrzenie dla: { $unit }
cl-resupply-out-of-missiles = Brak rakiet w jednostce: { $unit } - zaopatrzenie zamówione
cl-resupply-out-of-rounds = Brak amunicji w jednostce: { $unit } - zaopatrzenie zamówione
cl-resupply-out-of-drones = Brak dronów w jednostce: { $unit } - zaopatrzenie zamówione
cl-resupply-lost-unit = Utracono: { $unit } - zaopatrzenie odwołane
cl-resupply-ai = UH-60 z { $base } przejmuje zaopatrzenie dla: { $unit }
cl-resupply-heli-lost = Utracono śmigłowiec z zaopatrzeniem dla: { $unit } - zadanie wraca na tablicę
cl-resupplied = Zaopatrzono: { $unit }
cl-resupplied-by = Zaopatrzono: { $unit } (dostarczył: { $who })
cl-pilot-down-near = { $pilot } na ziemi - { $place }: ratunek potrzebny w ciągu { $mins } min
cl-ai-rescue = Śmigłowiec ratowniczy wydostał pilota: { $pilot }
cl-pilot-captured = { $pilot } został pojmany przez wroga
cl-lost-with-heli = { $pilot } zginął wraz ze śmigłowcem
cl-rescued = { $pilot } uratowany!
cl-pilot-down = { $pilot } na ziemi na terytorium wroga: śmigłowiec ratowniczy jest w drodze
cl-extracted-fighter = { $pilot } ewakuowany - odzyskano zasoby: { $materiel } i myśliwiec
cl-extracted-materiel = { $pilot } ewakuowany - odzyskano zasoby: { $materiel }
cl-extracted = { $pilot } ewakuowany

## Jak zakończył się lot bojowy (dziennik) i tytuł omówienia

sortie-end-landed = Lądowanie
sortie-end-ejected = Katapultowanie
sortie-end-crashed = Zestrzelony / rozbity
sortie-end-aborted = Przerwany
sortie-end-rescued = Katapultowanie - ewakuowany
sortie-end-captured = Katapultowanie - pojmany
sortie-end-handed-over = Przekazano SI
debrief-sortie-ejected = Katapultowanie
debrief-sortie-rescued = Katapultowanie - ewakuowany przez śmigłowiec ratowniczy
debrief-sortie-captured = Katapultowanie - pojmany przez wroga
debrief-sortie-landed = Lot bojowy zakończony na ziemi
debrief-sortie-ejection-failed = Nieudane katapultowanie - pilot odzyskany
debrief-sortie-aborted = Lot bojowy przerwany
debrief-sortie-handed-over = Maszynę przekazano SI
debrief-sortie-bad-landing = Nieudane lądowanie
debrief-sortie-crashed = Zestrzelony / rozbity - pilot odzyskany

## Tytuły i rodzaje misji na tablicy

cb-intercept = Przechwycenie - { $place }
cb-drone-defense = Obrona przed dronami - { $place }
cb-defend = Obrona - lotnisko { $place }
cb-defend-sam = Obrona - bateria SAM ({ $place })
cb-defend-site = Bronić - { $site }
cb-awacs = AWACS - zestrzelić
cb-rescue = Ratunek - { $place }
cb-recon = Rozpoznanie - { $place }
cb-sead = SEAD - { $place }
cb-cas = CAS - { $place }
cb-strike = Uderzenie - lotnisko { $place }
cb-insertion = Desant - { $place }
cb-interdiction = Izolacja - { $place }
cb-deep-strike = Głębokie uderzenie - lotnisko { $place }
cb-cas-battery = CAS - bateria ({ $place })
cb-cas-armour = CAS - kolumna pancerna ({ $place })
cb-cas-support = CAS - wsparcie czołgów ({ $place })
cb-escort = Eskorta - desant ({ $place })
cb-anti-ship = Zwalczanie okrętów - okręt wroga
cb-asw = ZOP - okręt podwodny przy lotniskowcu
cb-fleet-defence = Obrona floty - łodzie szturmowe przy lotniskowcu
cb-asw-barrier = ZOP - okręt podwodny przełamuje linię { $a } - { $b }
cb-cap = CAP - { $place }
cb-insertion-of = desant - { $place }
cb-resupply = Zaopatrzenie - { $place }
ck-recon = ROZPOZN.
ck-sead = SEAD
ck-cap = CAP
ck-cas = CAS
ck-anti-ship = OKRĘTY
ck-asw = ZOP
ck-fleet-def = OBRONA FLOTY
ck-strike = UDERZENIE
ck-escort = ESKORTA
ck-insertion = DESANT
ck-intercept = PRZECHWYT
ck-defend = OBRONA
ck-interdict = IZOLACJA
ck-csar = CSAR
ck-awacs = AWACS
ck-resupply = ZAOPATRZ.
ck-airlift = TRANSPORT
ck-logistics = LOGISTYKA

## Odrzucone polecenia

ce-uh60-only = UH-60 wykonuje desanty, akcje ratunkowe i zaopatrzenie
ce-resupply-uh60 = Zaopatrzenie wozi się UH-60 lub CH-47
ce-insertion-uh60 = Desanty wykonuje się w UH-60 lub zleca załogom śmigłowców
ce-no-place = Nie ma takiego miejsca
ce-not-enemy = { $place } nie jest w rękach wroga
ce-not-front = { $place } nie leży na froncie
ce-insertion-under-way = Desant - { $place } - już trwa
ce-nothing-to-land = Brak miejsca do lądowania
ce-no-base-in-range = Brak sojuszniczej bazy w zasięgu śmigłowców od celu: { $place }
ce-no-helicopters = Za mało śmigłowców
ce-no-materiel = Za mało zasobów
ce-tomahawk-no-ships = Żaden okręt grupy lotniskowca nie może odpalić Tomahawków
ce-tomahawk-busy = Okręty przyjmą następny rozkaz Tomahawk za { $mins } min
ce-tomahawk-target = To nie cel dla Tomahawków
ce-war-over = Wojna się skończyła
ce-site-gone = To stanowisko nie czeka już na ładunek
ce-mission-gone = Ta misja już nie istnieje
ce-no-place-support = Brak miejsca do wsparcia
ce-support-enemy = Wsparcie kieruje się przeciw miejscom wroga
ce-sead-under-way = SEAD SI - { $place } - jest już w drodze
ce-no-sam = { $place }: nie zostało żadne stanowisko SAM
ce-no-airfield-range = Brak sojuszniczego lotniska w zasięgu
ce-no-strike-aircraft = Brak samolotów uderzeniowych na ziemi
ce-off-board = Tej misji nie ma już na tablicy
ce-already-flying = Lot bojowy już trwa
ce-no-ai-aircraft = Brak maszyny SI do przejęcia
ce-not-flying = Brak lotu bojowego
ce-not-in-the-air = Nie w powietrzu
ce-no-divert = Brak zmiany zadania na tę misję
ce-target-destroyed = Ten cel jest już zniszczony
ce-not-friendly-base = To nie jest sojusznicza baza
ce-too-many-points = Za dużo punktów trasy
ce-not-planning = Ta misja nie jest planowana
ce-route-locked = Trasa jest zablokowana podczas wykonywania misji
ce-not-plan-lead = Tylko planista misji może udostępnić uzbrojenie
ce-resupply-requested = Zaopatrzenie już zamówione
ce-resupply-on-way = Śmigłowiec z zaopatrzeniem jest w drodze
ce-no-supply-airfield = Brak sojuszniczego lotniska, z którego można wystartować
ce-finish-sortie = Najpierw zakończ lot bojowy
ce-stockpile-full = Zapas jest pełny
ce-nothing-to-resupply = Nie ma tu czego zaopatrywać

## Odmowy konsoli obrony powietrznej (crates/stealth-sim station.rs)

st-no-campaign = Brak kampanii
st-not-at-a-console = Brak konsoli
st-no-such-track = Nie ma takiego śladu
st-resupply-goes-through-the-campaign = Zaopatrzenie odbywa się przez kampanię
st-no-such-unit = Nie ma takiej jednostki
st-only-friendly-air-defence-can-be-manned = Obsadzić można tylko sojusznicze baterie Patriot, Gepardy i centra dowodzenia dronami
st-another-player-mans-it = Obsługuje ją inny gracz
crew-own-aircraft = To twoja własna maszyna
crew-at-a-console = Najpierw opuść swoją konsolę
crew-seat-taken = Miejsce strzelca jest zajęte
crew-not-a-gunner = Nie siedzisz przy konsoli strzelca
crew-no-such-seat = Ta maszyna nie ma miejsca strzelca
crew-seat-left = Maszyny już nie ma: powrót do operacji
st-no-track-locked = Brak namierzonego śladu
st-radar-off = Radar wyłączony
st-track-lost = Utracono ślad
st-friendly-track-weapons-hold = Ślad sojuszniczy: wstrzymać ogień
st-no-missiles-here = Brak tu rakiet
st-out-of-range = Poza zasięgiem
st-launcher-not-ready = Wyrzutnia niegotowa
st-not-this-battery-s-launcher = To nie jest wyrzutnia tej baterii
st-no-gun-here = Brak tu działka
st-firing = Ogień
st-out-of-ammunition = Brak amunicji
st-nothing-to-refill-there = Nie ma tu czego uzupełniać
st-destroyed = Zniszczona
st-already-refilling = Uzupełnianie już trwa
st-not-empty-yet = Jeszcze nie pusta
st-stockpile-empty = Zapas pusty
st-stockpile-short = Za mało pocisków w magazynie
st-no-launcher-ready = Brak gotowej wyrzutni
st-unit-destroyed = Zniszczono: { $unit }

## Połączenia (crates/stealth-net)

net-version = Inna wersja gry (protokół { $client }, serwer { $server })
net-no-name = Brak nazwy
net-name-taken = { $name } już gra
net-full = W kampanii nie ma miejsca dla kolejnych pilotów
net-timed-out = Przekroczono limit czasu
net-no-answer = Brak odpowiedzi
net-server-full = Serwer jest pełny
net-reconnected = Połączono ponownie
net-relay-idle = Przekaźnik: bezczynny
net-campaign-over = Kampania się zakończyła. Rozpoczęła się następna: dołącz ponownie
net-shutting-down = Serwer jest wyłączany
net-host-left = Host opuścił grę

## Odprawy kampanii (crates/stealth-host glue.rs)

brief-battery-task = Zniszcz działka baterii wroga wysuniętej w pobliże naszej bazy
brief-sead-defence-task = Zestrzel samoloty SEAD wroga, zanim ich pociski przeciwradiolokacyjne zniszczą radar baterii SAM
brief-armour-task = Zatrzymaj wrogą kolumnę pancerną: zniszcz jej czołgi i transportery, zanim dotrą do naszych linii
brief-support-task = Utoruj drogę naszej kolumnie pancernej: zniszcz czołgi i działka broniące miejsca
brief-shape-guns = DZIAŁKA I MANPADS
brief-shape-battery = BATERIA DZIAŁEK
brief-shape-armour = KOLUMNA PANCERNA
brief-shape-armour-guns = CZOŁGI I DZIAŁKA
brief-shape-airfield = LOTNISKO
brief-shape-carrier = LOTNISKOWIEC
brief-shape-city = MIASTO
brief-shape-sam = STANOWISKO SAM
brief-shape-ship = OKRĘT
brief-recon = Sfotografuj cel { $place } wraz z jego obroną.
brief-sead = { $count ->
    [one] Tego miejsca broni { $count } stanowisko SAM lub radar.
    [few] Tego miejsca bronią { $count } stanowiska SAM i radary.
    [many] Tego miejsca broni { $count } stanowisk SAM i radarów.
   *[other] Tego miejsca broni { $count } stanowiska SAM i radarów.
}
brief-cas = { $count ->
    [one] Tego miejsca broni { $count } działko lub zespół MANPADS.
    [few] Tego miejsca bronią { $count } działka i zespoły MANPADS.
    [many] Tego miejsca broni { $count } działek i zespołów MANPADS.
   *[other] Tego miejsca broni { $count } działka i zespołów MANPADS.
}
brief-battery = { $count ->
    [one] Wysunięta bateria wroga: { $count } działko i zespół MANPADS. Zniszcz je.
    [few] Wysunięta bateria wroga: { $count } działka i zespół MANPADS. Zniszcz je.
    [many] Wysunięta bateria wroga: { $count } działek i zespół MANPADS. Zniszcz je.
   *[other] Wysunięta bateria wroga: { $count } działka i zespół MANPADS. Zniszcz je.
}
brief-armour = { $count ->
    [one] { $count } wrogi pojazd (czołgi, transportery i Szyłka) na drodze do: { $place }. Znajdź je w pobliżu punktu z odprawy i zatrzymaj.
    [few] { $count } wrogie pojazdy (czołgi, transportery i Szyłka) na drodze do: { $place }. Znajdź je w pobliżu punktu z odprawy i zatrzymaj.
    [many] { $count } wrogich pojazdów (czołgi, transportery i Szyłka) na drodze do: { $place }. Znajdź je w pobliżu punktu z odprawy i zatrzymaj.
   *[other] { $count } wrogiego pojazdu (czołgi, transportery i Szyłka) na drodze do: { $place }. Znajdź je w pobliżu punktu z odprawy i zatrzymaj.
}
brief-support = { $count ->
    [one] Nasze czołgi atakują: { $place }; broni go { $count } czołg, działko lub zespół MANPADS. Zniszcz je, zanim dotrze nasza kolumna.
    [few] Nasze czołgi atakują: { $place }; bronią go { $count } czołgi, działka i zespoły MANPADS. Zniszcz je, zanim dotrze nasza kolumna.
    [many] Nasze czołgi atakują: { $place }; broni go { $count } czołgów, działek i zespołów MANPADS. Zniszcz je, zanim dotrze nasza kolumna.
   *[other] Nasze czołgi atakują: { $place }; broni go { $count } czołgu, działka i zespołu MANPADS. Zniszcz je, zanim dotrze nasza kolumna.
}
brief-strike = Lotnisko { $place }.
brief-interdict = Miasto { $place }: jego magazyny i fabryki zaopatrują wroga.
brief-anti-ship = Okręt wroga u wybrzeża.
brief-asw = Wrogi okręt podwodny zbliża się do zespołu { $carrier }.
brief-fleet-defence = Bezzałogowe łodzie szturmowe pędzą na zespół { $carrier }. Zatop je wszystkie, zanim któraś dotrze do okrętu.
brief-asw-barrier = Wrogi okręt podwodny próbuje prześlizgnąć się przez linię między { $a } a { $b }. Zatop go, zanim się przedrze.
brief-resupply = { $unit }: potrzebny nowy zapas. { $task }
brief-airlift = { $base } nie ma amunicji: { $count } szt. czeka w { $from }.
brief-status = { $status }. { $task }
brief-task-recon = Sfotografuj cel: jego obrona będzie wtedy znana przez godzinę (wykrywana z dwukrotnie większej odległości, krótszy zasięg radarów)
brief-task-sead = Zniszcz stanowiska SAM i radary broniące tego miejsca
brief-task-cap = Utrzymaj panowanie w powietrzu nad punktem przez 10 minut lub zestrzel tam dwa samoloty wroga; utrata sojuszniczego samolotu w tym rejonie zeruje zegar
brief-task-cas = Zniszcz działka i zespoły MANPADS wokół tego miejsca
brief-task-anti-ship = Zatop okręt wroga
brief-task-asw = Znajdź i zatop okręt podwodny
brief-task-fleet-def = Zatop każdą łódź szturmową, zanim któraś dotrze do okrętu zespołu
brief-task-strike = Zniszcz lotnisko: żaden samolot wroga nie wystartuje z niego, dopóki nie zostanie naprawione
brief-task-escort = Osłaniaj śmigłowce desantowe aż do ich lądowania
brief-task-insertion = Śmigłowce przewożą żołnierzy z najbliższej sojuszniczej bazy; jedno lądowanie wystarcza do zajęcia miejsca; najpierw trzeba zniszczyć garnizon (działa i pancerz)
brief-task-intercept = Zestrzel śmigłowce desantowe wroga, zanim wylądują: jedno lądowanie wystarcza do zajęcia miejsca
brief-task-defend = Zestrzel samoloty uderzeniowe wroga, zanim zbombardują lotnisko
brief-task-interdict = Uderz na tyły wroga: miasto od razu kosztuje go zasoby i przychód aż do odbudowy, lotnisko - stacjonujące tam samoloty
brief-task-csar = Utrzymaj panowanie w powietrzu w promieniu 5 km od zestrzelonego pilota przez 2 minuty, gdy śmigłowiec go podejmuje
brief-task-awacs = Zestrzel AWACS wroga: dopóki jest w powietrzu, wróg wysyła więcej patroli i kieruje je na ciebie
brief-task-resupply = Przetransportuj zapas z lotniska do jednostki obrony powietrznej: zawiśnij poniżej 30 m w odległości do 50 m od niej na 10 s, aż ładunek zostanie opuszczony
brief-task-heli-insertion = Przewieź żołnierzy razem ze skrzydłowymi: wyląduj w odległości do 1,5 km od celu i pozostań na ziemi przez 15 s, aż wysiądą, by zająć miejsce; najpierw trzeba zniszczyć garnizon (działa i pancerz)
brief-task-heli-csar = Wyląduj w odległości do 200 m od zestrzelonego pilota, odczekaj 30 s, aż wejdzie na pokład, a potem wyląduj z nim w sojuszniczej bazie
brief-task-drones = Zestrzel drony szturmowe, zanim zanurkują w cel: jeden, który się przedrze, niszczy go
ce-logistics-uh60 = Logistykę wozi się UH-60 lub CH-47
brief-task-logistics = Zaczep skrzynię z ładunkiem obok pasa lotniska (zawis nad nią poniżej 50 ft) i zanieś ją na lądowisko nowego stanowiska: odstaw ją w promieniu 90 m od lądowiska
brief-task-airlift = Wystartuj z ładunkiem, dolec do bazy i zatrzymaj się na jej pasie do rozładunku
ce-ch47-only = CH-47 wykonuje loty zaopatrzeniowe i logistyczne
ce-c5-only = C-5 wykonuje misje transportu lotniczego
ce-ac130-only = AC-130 lata tylko bliskie wsparcie lotnicze
ce-asw-mh60r = Tylko MH-60R poluje na okręty podwodne
ce-mh60r-only = MH-60R lata tylko na misje ZOP
ce-ac130-sams = Wrogie stanowiska SAM są za blisko celu dla AC-130
ce-not-in-era = { $aircraft } nie jest w służbie w tej epoce
ce-airlift-c5 = Transport lotniczy wykonuje C-5
ce-airlift-no-handover = Dostarcz ładunek do bazy samodzielnie
cl-wingman-lost = Skrzydłowy gracza { $player } został zestrzelony
cl-wingman-no-sortie = Skrzydłowy leci tylko z misją
cl-tel-preparing = Wyrzutnia Iskander rozwija się koło { $place }: może strzelić w { $target } za { $mins } min
cl-tel-destroyed = Wyrzutnia Iskander koło { $place } została zniszczona przed odpaleniem
cl-launcher-lost = Nasza wyrzutnia rakiet koło { $place } została zniszczona
cl-tbm-launch = Start pocisków balistycznych! { $count } { $missile } na { $target }, uderzenie za około { $secs } s
cl-cm-launch = Start pocisków manewrujących! { $count } { $missile } w kierunku { $target }, około { $mins } min drogi
cl-blue-missile-launch = { $count } { $missile } odpalone na { $target }, uderzenie za około { $mins } min
cl-missile-strike-over = Uderzenie { $missile } na { $target }: { $hits } trafień, { $down } zestrzelonych
cl-blue-strike-over = Nasze uderzenie { $missile } na { $target }: { $hits } trafień, { $down } zestrzelonych
cl-tomahawk-ordered = { $who } zamówił { $count } Tomahawk na { $target } za { $cost } zasobów: start za około { $mins } min
cl-tomahawk-called-off = Uderzenie Tomahawk na { $target } odwołane: celu już nie ma, zasoby zwrócono
cb-tel-hunt = Zniszcz wyrzutnię Iskander koło { $place }
cl-supply-fp7 = stanowisko startowe FP-7 koło { $place }
cl-supply-flamingo = stanowisko startowe Flamingo koło { $place }
cl-launch-site-posted = Dowództwo rozkazuje nowe { $site }: ładunek jest na tablicy logistyki
cl-supply-iskander = stanowisko startowe Iskander koło { $place }
cl-red-launch-site-posted = Wywiad: wróg buduje stanowisko startowe Iskander koło { $place }; Mi-24 dowożą sprzęt
cl-red-launch-site-built = Wywiad: wrogie stanowisko startowe Iskander koło { $place } jest gotowe do działania
cl-red-launch-site-destroyed = Wrogie stanowisko startowe Iskander koło { $place } zostało zniszczone
cb-iskander-site = Zniszcz stanowisko startowe Iskander koło { $place }
fac-drone-factory = Fabryka dronów
fac-tank-factory = Fabryka czołgów
fac-headquarters = Kwatera główna
fac-ammo-storage = Skład amunicji
fac-power-plant = Elektrownia
fac-fuel-depot = Skład paliwa
cl-facility-destroyed = Nasz obiekt ({ $what }) koło { $place } zniszczony
cl-enemy-facility-destroyed = Obiekt wroga ({ $what }) koło { $place } zniszczony
cl-facility-restored = Nasz obiekt ({ $what }) koło { $place } znów działa
st-unit-offline = { $unit } nie działa: brak prądu i paliwa
cl-convoy-no-armour = Za mało czołgów w rezerwie na konwój: czeka na fabrykę czołgów
cl-fx-drone-factory = Wroga fabryka dronów koło { $place } nie działa: brak nowych dronów przez { $hours } h
cl-fx-tank-factory = Wroga fabryka czołgów koło { $place } nie działa: brak nowych czołgów przez { $hours } h
cl-fx-headquarters = Wroga kwatera główna koło { $place } zniszczona: przez { $hours } h jego wojna zwalnia, a dochody spadają o połowę
cl-fx-ammo-storage = Amunicja w { $place } przepadła; przez { $hours } h nic tam nie jest składowane
cl-fx-power-plant = Wokół { $place } gasną światła: naprawy i starty w regionie są wolniejsze przez { $hours } h
cl-fx-fuel-depot = Pojazdy wroga wokół { $place } są bez paliwa przez { $hours } h
cb-facility = Uderzenie - { $what } koło { $place }
brief-facility-task = Zniszczyć strategiczny obiekt wroga
brief-shape-facility = OBIEKT
brief-facility = Obiekt wroga ({ $what }) koło { $place }: budynek, który trzeba zniszczyć bombami lub pociskami (działka i niekierowane rakiety mu nie szkodzą). Jego zniszczenie opóźni wroga o kilka dni.
cl-facility-captured = Obiekt wroga ({ $what }) koło { $place } jest teraz nasz
cl-facility-lost = Nasz obiekt ({ $what }) koło { $place } wpadł w ręce wroga
cl-hq-moved = Nasza kwatera główna wycofuje się od frontu, koło { $place }
ce-frag-kind = Tego rodzaju misji nie można utworzyć jako FRAG
ce-frag-era = Żaden samolot z tej epoki nie lata tej misji
ce-frag-limit = Masz już { $max } otwarte FRAG-i. Najpierw anuluj jeden
ce-frag-target = Wybierz prawidłowy cel dla tej misji
ce-frag-sites = Wybierz od 1 do { $max } stanowisk SAM
ce-frag-unknown = To stanowisko SAM nie jest znane. Najpierw znajdź je rozpoznaniem lub RWR
ce-frag-spread = Stanowiska SAM są zbyt daleko od siebie na jedną misję
ce-frag-range = Cel jest poza zasięgiem własnych baz
ce-frag-exists = Ta misja ma już FRAG
ce-frag-not-yours = Tylko pilot, który utworzył FRAG, może go anulować
ce-frag-flown = Ten FRAG jest właśnie latany
cl-fragged = { $who } utworzył FRAG { $title }
cl-frag-cancelled = { $who } anulował FRAG { $title }
cl-frag-expired = FRAG wygasł: { $title }
cl-frag-done = FRAG zamknięty: { $title }
