# Menu główne i ekran pojedynczej misji (src/menu.rs).

## Teatry działań

theater-libya = Libia (1986)
    .facts =
        Zatoka Wielka Syrta i wybrzeże Libii
        Czasy operacji El Dorado Canyon
        Przez większość dni bezchmurne pustynne niebo
theater-persian_gulf = Zatoka Perska (1984)
    .facts =
        Czasy wojny tankowcowej Iran-Irak
        Nad morzem i nadmorską pustynią
        Najlepsza pogoda ze wszystkich teatrów działań
theater-north_cape = Przylądek Północny
    .facts =
        Arktyczna Norwegia i Półwysep Kolski
        Baza radzieckiej Floty Północnej
        Częste niskie zachmurzenie
theater-central_europe = Europa Środkowa
    .facts =
        NATO przeciw Układowi Warszawskiemu nad Niemcami
        Bezchmurne niebo tylko przez 15% czasu
theater-vietnam = Wietnam
    .facts =
        Rejon Hanoi i Hajfongu
        Dżungla i teren górzysty
        Burze w 30% misji
theater-middle_east = Bliski Wschód
    .facts =
        Wschodnia część Morza Śródziemnego i Lewant
        Przeważnie bezchmurne niebo
theater-desert_storm = Pustynna Burza
    .facts =
        Kuwejt i Irak, 1991
        Prawdziwy debiut bojowy F-117A
        Przeważnie bezchmurne pustynne niebo
theater-cuba = Kuba
    .facts =
        Wyspiarski teatr działań na Karaibach
        Cele na morzu i na lądzie
        Klimat tropikalny: burze w 15% misji
theater-korea = Korea
    .facts =
        Półwysep Koreański na północ od DMZ
        Teren górzysty
        Zmienna pogoda, każde niebo jest możliwe
theater-ukraine = Ukraina (2026)
    .facts =
        Wschodnia Ukraina, Krym i południowa Rosja
        Linia frontu płonie od Charkowa po Chersoń
        Otwarte pola uprawne, zrujnowane miasta na froncie
theater-gulf_of_finland = Zatoka Fińska (2027)
    .facts =
        Południowa Finlandia, Estonia i okolice Petersburga
        Na granicy fińskiej i estońskiej wybucha wojna
        Tajga, jeziora i szare północne morze
theater-suwalki = Przesmyk suwalski (2027)
    .facts =
        Obwód królewiecki, północno-wschodnia Polska, Litwa i zachodnia Białoruś
        Rosyjskie kleszcze zaciskają się na przesmyku suwalskim
        Jeziora, lasy i pola uprawne

## Sytuacje (zasady użycia siły)

roe-0 = Zimna wojna
    .facts =
        Tajna operacja w czasie pokoju
        Najważniejsze jest pozostanie niewykrytym
        Mniej wrogich samolotów na patrolu
        Dokładne zasady użycia siły są w odprawie
roe-1 = Wojna ograniczona
    .facts =
        Regionalny konflikt zbrojny
        Wroga obrona przeciwlotnicza w gotowości
        Więcej wrogich samolotów niż w zimnej wojnie
roe-2 = Wojna konwencjonalna
    .facts =
        Wojna na pełną skalę
        Wszystkie siły wroga aktywne
        Więcej wrogich samolotów niż w zimnej wojnie

## Rodzaje misji

kind-strike = Uderzenie
    .facts =
        Zniszczyć, sfotografować lub osiągnąć cel naziemny
        Cel główny i cel dodatkowy
        Uzbrojenie powietrze-ziemia
kind-air = Powietrze-powietrze
    .facts =
        Przechwycić wrogi samolot
        Transportowce, bombowce lub patrole myśliwców
        Uzbrojenie: pociski powietrze-powietrze
kind-strike-training = Trening uderzenia
    .facts =
        Ćwiczebna misja uderzeniowa
        Nauka uzbrojenia i nawigacji
kind-air-training = Trening powietrze-powietrze
    .facts =
        Ćwiczebna misja powietrze-powietrze
        Nauka przechwytywania i pocisków
kind-drone-defense = Obrona przed dronami
    .facts =
        Tylko Ukraina, Zatoka Fińska i przesmyk suwalski
        Zatrzymać falę dronów uderzeniowych Geran, zanim trafi w miasto lub elektrownię jądrową
        Następnie zbombardować ich miejsce startu
kind-cap = Bojowy patrol powietrzny
    .facts =
        Broń przez kilka minut lotniska lub miejsca przed samolotami uderzeniowymi
        Bez celu naziemnego; pociski powietrze-powietrze
kind-intercept = Przechwycenie
    .facts =
        Zestrzel samoloty uderzeniowe, zanim dotrą do celu
        Bez celu naziemnego; pociski powietrze-powietrze
kind-cas = Bliskie wsparcie lotnicze
    .facts =
        Zniszcz grupę czołgów wokół miejscowości albo kolumnę w marszu
        Dla A-10, śmigłowców i każdego samolotu uderzeniowego
quick-patriot = Bateria Patriot
    .facts =
        Obsadź konsolę baterii Patriot
        Wrogie samoloty szturmowe atakują lotnisko, którego broni
quick-gepard = Gepard
    .facts =
        Obsadź działo przeciwlotnicze Gepard
        Śmigłowce, samoloty i drony uderzeniowe atakują lotnisko, którego broni
quick-drones = Centrum dowodzenia dronami
    .facts =
        Steruj dronami rozpoznawczymi, uderzeniowymi i przechwytującymi z frontu
        Znajdź i zniszcz pobliskie działa i zestawy przeciwlotnicze wroga

## Przeciwnicy

opponents-0 = Nowicjusz
    .facts =
        Niedoświadczone wrogie załogi
        Najłatwiejszy poziom
opponents-1 = Standard
    .facts =
        Przeciętne wrogie załogi
        Poziom domyślny
opponents-2 = Weteran
    .facts =
        Wprawne wrogie załogi
        Więcej okrętów i patroli
opponents-3 = Elita
    .facts =
        Najlepsi wrodzy piloci i obsługi SAM
        Najtrudniejszy poziom
opponents-free = Lot swobodny
    .facts =
        Brak sił wroga, tylko sojusznicze samoloty
        Leć trasą nad losowymi miejscami albo dokądkolwiek
section-air-defences = Obrona przeciwlotnicza
air-defences-none = Brak
    .facts =
        Brak stanowisk SAM i działek
        Zagrażają tylko wrogie myśliwce
air-defences-low = Słaba
    .facts =
        Około połowy stanowisk SAM, starsze typy
        Połowa działek
air-defences-normal = Normalna
    .facts =
        Zgodnie z sytuacją i przeciwnikami
        Poziom domyślny
air-defences-high = Silna
    .facts =
        Wszystkie stanowiska SAM obsadzone, nowsze typy
        Dwa razy więcej działek
section-enemy-aircraft = Wrogie samoloty
enemy-aircraft-none = Brak
    .facts =
        Brak wrogich myśliwców
        Cel misji powietrznej nadal leci
enemy-aircraft-low = Mało
    .facts =
        Połowa patroli
        Najwyżej dwa starty alarmowe
enemy-aircraft-normal = Normalna
    .facts =
        Zgodnie z sytuacją i przeciwnikami
        Poziom domyślny
enemy-aircraft-high = Dużo
    .facts =
        Drugi patrol obok każdego
        Starty alarmowe dwa razy częściej
section-length = Długość misji
length-short = Krótka
    .facts =
        Cele blisko baz
        Krótkie odcinki, około połowy zwykłej trasy
length-medium = Średnia
    .facts =
        Zwykłe odległości
        Ustawienie standardowe
length-long = Długa
    .facts =
        Odległe bazy i cele
        Długie odcinki, około półtorej zwykłej trasy
section-support = Wsparcie
support-none = Brak
    .facts =
        Lecisz sam
support-wingman = Skrzydłowi
    .facts =
        Od 1 do 3 skrzydłowych SI w twoim typie samolotu
        Wykonują twoje rozkazy radiowe
support-sead = Pakiet SEAD
    .facts =
        F-16 startują przed tobą
        HARM-y na stanowiska SAM na twojej trasie
support-both = Skrzydłowi + SEAD
    .facts =
        Skrzydłowi SI i F-16 przed tobą
        HARM-y na stanowiska SAM na twojej trasie
ff-title = Lot swobodny
ff-summary = Nigdzie nie ma sił wroga: tylko sojusznicze samoloty i jednostki. Leć, dokąd chcesz.
ff-objective = Proponowana trasa: { $route }, potem powrót do { $base }.

## Pogoda

sky-random = Losowa
    .facts =
        Losowana z klimatu teatru działań
        Zmienia się z każdą nową misją
        Chmury zasłaniają widok obu stronom
sky-clear = Bezchmurnie
    .facts =
        Brak chmur
        Widzialność 40 km
        Klasyczne niebo z czasów DOS-a
sky-scattered = Rozproszone
    .facts =
        Cumulus 20-45%, podstawa 2500-6000 ft
        Czasem cienki altostratus wysoko w górze
        Widzialność 30 km
sky-broken = Poprzerywane
    .facts =
        Cumulus 45-70%, podstawa 2000-5000 ft
        Często warstwa stratocumulusów powyżej
        Widzialność 25 km
sky-overcast = Całkowite
    .facts =
        Stratus 80-100%, podstawa 1500-5000 ft
        Kilka strzępów cumulusów poniżej
        Widzialność 20 km
sky-storm = Burza
    .facts =
        Wieże cumulonimbusów do 40000 ft
        Niskie stratusy i cumulusy od 1000 ft
        Widzialność 8 km
menu-random-cover = Losowe pokrycie
    .facts =
        Pokrycie głównej warstwy chmur losowane razem z pogodą
        Odznaczyć, aby ustawić je samodzielnie
        Główna warstwa: stratus przy zachmurzeniu całkowitym i burzy, w innych przypadkach cumulus
menu-cover-slider =
    .facts =
        Część nieba pokryta przez główną warstwę
        Bez wpływu przy bezchmurnym niebie

## Księżyc

moon-date = Data misji
    .facts =
        Prawdziwy księżyc w dniu z odprawy
        Wymaga przełącznika pory dnia (nowoczesny)
moon-0 = Nów
    .facts =
        Brak światła księżyca: czarna noc, tylko światła i gwiazdy
        Wrodzy piloci widzą samolot z 2 km
moon-1 = Sierp przybywający
    .facts = Cienki księżyc na wieczornym niebie, zachodzi przed północą
moon-2 = Pierwsza kwadra
    .facts = W połowie oświetlony, widoczny wieczorem, zachodzi około północy
moon-3 = Garb przybywający
    .facts = Jasny, widoczny od popołudnia do po północy
moon-4 = Pełnia
    .facts =
        Widoczny całą noc, wysoko o północy
        Wrodzy piloci widzą samolot z 4 km
moon-5 = Garb ubywający
    .facts = Jasny, wschodzi wieczorem, widoczny do rana
moon-6 = Ostatnia kwadra
    .facts = W połowie oświetlony, wschodzi około północy
moon-7 = Sierp ubywający
    .facts = Cienki księżyc wschodzący przed świtem

## Maszyny

aircraft-f117 =
    .facts =
        Samolot szturmowy stealth
        Poddźwiękowy, 7 g
        Jak prawdziwy: 2 komory, bez działka
aircraft-f117retro =
    .facts =
        F-117A z klasycznej gry
        Klasyczny kokpit, 4 komory, działko
        Pociski powietrze-powietrze, większa sygnatura radarowa
aircraft-f16 =
    .facts =
        Wielozadaniowy myśliwiec
        Klasa Mach 2, 9 g, szybki przechył
        Kokpit F-16 z RWR
aircraft-f22 =
    .facts =
        Myśliwiec przewagi powietrznej stealth
        Klasa Mach 2, superprzelot, 9 g
        Wewnętrzne komory uzbrojenia, wektorowanie ciągu
aircraft-fa18e =
    .facts =
        Wielozadaniowy myśliwiec, z lotniskowców
        Mach 1,6 – 7,5 g
        Szklany kokpit, dotykowy UFC
aircraft-ea18g =
    .facts =
        Atak elektroniczny, z lotniskowców
        Zakłóca wrogie radary przed uderzeniem
        Dwa miejsca: pilot i oficer walki elektronicznej
aircraft-f14 =
    .facts =
        Pokładowy myśliwiec obrony floty, dwóch członków załogi w tandemie
        Mach 1,9, skrzydła o zmiennej geometrii, pociski Phoenix
        Analogowy kokpit, ekrany radaru RIO
aircraft-f111 =
    .facts =
        Samolot uderzeniowy dalekiego zasięgu do lotów na małej wysokości, dwuosobowa załoga obok siebie
        Mach 2, skrzydła o zmiennej geometrii, radar śledzenia rzeźby terenu
        Zasobnik Pave Tack, analogowy kokpit z dwoma MFD
aircraft-f4e =
    .facts =
        Myśliwiec-bombowiec z epoki Wietnamu, pilot i oficer systemów uzbrojenia
        Mach 2,2, działko M61 pod nosem
        Sparrowy w czterech gniazdach pod kadłubem, Sidewindery
aircraft-f15e =
    .facts =
        Dwurolowy myśliwiec uderzeniowy, pilot i oficer systemów uzbrojenia
        Mach 2,3, działko M61, radar śledzenia rzeźby terenu
        Bomby w rzędach na zbiornikach konforemnych, zasobniki LANTIRN
aircraft-f35c =
    .facts =
        Pokładowy wielozadaniowy myśliwiec stealth
        Mach 1,6, 7,5 g, panoramiczny dotykowy kokpit
        Wewnętrzne komory uzbrojenia, pylony podskrzydłowe na ciężkie ładunki
aircraft-rafale =
    .facts =
        Wielozadaniowy myśliwiec w układzie kaczki z deltą
        Mach 1,8, 9 g, działko 30 mm, lot z omijaniem terenu
        Kabina z ekranami dotykowymi; pociski MICA, bomby Hammer
aircraft-typhoon =
    .facts =
        Zwrotny myśliwiec z kaczkami i skrzydłem delta
        Mach 2, 9 g, działko 27 mm, lot naddźwiękowy bez dopalacza
        Przyciski z wyświetlaczami matrycowymi; pociski Meteor i ASRAAM
aircraft-a6 =
    .facts =
        Pokładowy samolot szturmowy na każdą pogodę, dwóch członków załogi obok siebie
        Poddźwiękowy, 6,5 g, bez dopalacza
        Kokpit analogowy: VDI i ekrany radarowe
aircraft-tornado =
    .facts =
        Samolot uderzeniowy do lotów na małej wysokości
        Skrzydła o zmiennej geometrii zmieniają skos wraz z prędkością
        Nowoczesny kokpit, trzy MFD
aircraft-a10 =
    .facts =
        Samolot bezpośredniego wsparcia powietrznego
        Wolny i wytrzymały, działko 30 mm
        Kokpit A-10C, dwa MFD
aircraft-av8b =
    .facts =
        Samolot szturmowy V/STOL
        Wektorowanie ciągu: zawis, lądowanie wszędzie
        Dźwignia dysz: R / F, Shift do oporów
aircraft-uh60 =
    .facts =
        Śmigłowiec wielozadaniowy
        Desantuje żołnierzy: wylądować blisko celu
        Drążek sterowania okresowego i dźwignia skoku ogólnego
aircraft-ah1z =
    .facts =
        Śmigłowiec szturmowy
        Działko w wieżyczce, Hellfire, AIM-9
        Działko i Hellfire podążają za zasobnikiem
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Dwumiejscowy śmigłowiec szturmowy
        Działko w wieżyczce, Hellfire, Stinger
        Drugi gracz może lecieć jako strzelec
aircraft-mh60r =
    .facts =
        Śmigłowiec do zwalczania okrętów podwodnych, z lotniskowców
        Pławy sonarowe, sonar opuszczany, MAD, Mk 54
        Drugi gracz może być operatorem sensorów

## Sekcje i grupy

section-theater = Teatr działań
section-era = Epoka
era-native = Właściwa teatrowi
    .facts =
        Każdy teatr taki, jak go zbudowano, w swoim roku
        Wszystkie samoloty i uzbrojenie
era-vietnam = Epoka Wietnamu (1960-1975)
    .facts =
        MiG-17, MiG-21 i SA-2
        F-4, A-6 i F-111: bez AMRAAM, HARM i stealth
era-cold-war = Zimna wojna (1976-1999)
    .facts =
        MiG-29, Flankery i SA-10
        Stealth, Tornado i F-16
era-modern = Współczesność (2000-2030)
    .facts =
        Su-35, S-400 i Pancyry
        F-22, Super Hornet i NASAMS
era-any-aircraft = Dowolny samolot
    .facts =
        Lataj samolotami i uzbrojeniem z każdej epoki
        Wróg i jego obrona powietrzna pozostają w epoce
section-opponents = Przeciwnicy
section-situation = Sytuacja
section-mission = Misja
section-moon = Księżyc
section-start-time = Godzina startu
section-weather = Pogoda
section-realism = Realizm
section-tacview = Tacview
section-mission-summary = Podsumowanie misji
section-briefing = Odprawa
group-mission = Misja
group-conditions = Warunki
group-vehicle = Maszyna
group-simulation = Symulacja

## Opcje misji

menu-start-random = Losowa
    .facts =
        Losowana z każdą nową misją, jak w trybie klasycznym
        06:00-08:00 w dzień lub 18:00-20:00 w nocy
        Odznaczyć, aby wybrać godzinę
menu-start-slider =
    .facts =
        Godzina startu
        Noc od 18:00 do 06:00
        Zachowywana przez NOWA MISJA
menu-crash-protection = Ochrona przed rozbiciem
    .facts =
        Automatycznie wyprowadza w pobliżu ziemi (podwozie schowane)
        Kontakt z ziemią i kolizje nie są śmiertelne
        Wył.: w ziemię zawsze można uderzyć
menu-tacview-real-time = Telemetria w czasie rzeczywistym
    .facts =
        Wysyła lot do Tacview w trakcie lotu
        W Tacview: Record > Real-Time Telemetry
        Adres 127.0.0.1, port 42674 (--tacview-address)
switch-game = GRA
switch-real = REALIZM
menu-damage = Uszkodzenia
    .facts =
        Uszkodzenia od uzbrojenia
        Gra: klasyczne uszkodzenia; trafienia się sumują, ale nigdy nie strącają samolotu
        Realizm: trafienie pociskiem może zniszczyć samolot (katapultować się!), uszkadza więcej systemów i często wywołuje pożar, który gaśnie albo rozrywa samolot
        Realizm: uszkodzone powierzchnie sterowe rozstrajają trym lub wywołują oscylacje samolotu
menu-guidance = Naprowadzanie
    .facts =
        Naprowadzanie pocisków
        Klasyczne: pociski lecą prosto na cel
        Realizm: nawigacja proporcjonalna do punktu kolizji; silniki się wypalają i pociski dalej szybują, tracąc prędkość z każdym zakrętem (dym tylko podczas pracy silnika)
        Realizm: SAM-y wznoszą się przeciw odległym celom; AIM-120 leci prosto przez 3 s (poderwać nos, aby wystrzelić go po łuku)
menu-air-defence = Obrona przeciwlotnicza
    .facts =
        Obrona przeciwlotnicza na małych wysokościach
        Klasyczna: tylko stanowiska SAM i myśliwce
        Realizm: działka ZSU-23-4 naprowadzane radarem (ich radar widzi samolot jak radar SAM) i baterie artylerii S-60 strzegą lotnisk i celów; zespoły MANPADS w miastach strzelają pociskami SA-14 do tego, co widzą
        Niski lot nad bronionymi miejscami staje się niebezpieczny; bomby i działko niszczą stanowiska artylerii

## Ekran główny

menu-title = STEALTH MISSION 89
menu-subtitle = SYSTEM PLANOWANIA MISJI
menu-single-mission = POJEDYNCZA MISJA
    .facts =
        Jedna misja w wybranym teatrze działań
        Wybrać opcje, zaplanować trasę i uzbrojenie
menu-career = KARIERA
    .facts =
        Akta pilotów: stopień, odznaczenia, loty bojowe
        Tura służby: 12 lotów bojowych w jednym teatrze działań
        Co zostanie zniszczone, pozostaje zniszczone
menu-campaign = KAMPANIA DYNAMICZNA
    .facts =
        Kampania dynamiczna w czasie rzeczywistym
        Zdobywanie miast i lotnisk wroga
        Misje wynikające z bieżącej sytuacji
menu-multiplayer = GRA WIELOOSOBOWA
    .facts = Kooperacja w kampanii dynamicznej
    .join = Dołączyć do serwera z listy publicznej
    .host = Dołączyć do serwera albo założyć kampanię i w niej latać
menu-reference = KOMPENDIUM
    .facts =
        Wszystkie samoloty, pojazdy, okręty i obrona przeciwlotnicza obu stron
        Obracaj i przybliżaj ich modele 3D
ref-helicopters = ŚMIGŁOWCE
ref-vehicles = POJAZDY NAZIEMNE
ref-ships = OKRĘTY
ref-missiles = POCISKI
ref-hint = Przeciągnij, aby obrócić, przewiń, aby przybliżyć
ref-view-external = WIDOK ZEWNĘTRZNY
ref-view-front = WIDOK Z PRZEDNIEGO FOTELA
ref-view-back = WIDOK Z TYLNEGO FOTELA
ref-view-side = WIDOK Z SĄSIEDNIEGO FOTELA
ref-fishing-boat = Uzbrojony kuter rybacki
ref-trawler = Trawler
ref-submarine = Okręt podwodny
menu-options = OPCJE
    .facts =
        Gra: styl kokpitu, HUD i awioniki, automatyczny trym
        Grafika, głośność dźwięków, klawisze i joystick
        Zapisywane na kolejne loty
    .short = Gra, grafika, dźwięk i sterowanie
menu-download = POBRAĆ
    .facts =
        Wersja gry na komputer: Windows, Linux i macOS
        Z VR i grą wieloosobową
        Steam Deck i Steam Frame: AppImage dla Linuksa
menu-discord = DISCORD
    .facts =
        Wspólne latanie, zgłaszanie błędów i dzielenie się misjami
        Śledzenie postępów prac
menu-quit = WYJŚĆ
    .facts = Wyjście do pulpitu
menu-quit-confirm = WYJŚĆ Z GRY?
    .text = Powrót na pulpit.
menu-version = WERSJA { $version }
menu-new-version = DOSTĘPNA NOWA WERSJA { $version }
    .facts = Otwiera stronę pobierania

## Ekran pojedynczej misji

menu-career-sortie = LOT BOJOWY W KARIERZE
menu-tour-sortie = { $pilot }  //  LOT BOJOWY { $sortie } Z { $length } W TURZE
menu-msn = SYSTEM PLANOWANIA MISJI  //  MSN { $seed }
menu-no-targets = W tej turze nie pozostał żaden cel
menu-plan-route = ZAPLANOWAĆ TRASĘ
    .facts =
        Mapa teatru działań z pokryciem wrogich radarów i SAM
        Dodawać, przesuwać i usuwać punkty nawigacyjne
        Cele i baza lądowania pozostają stałe
menu-loadout = UZBROJENIE
    .facts =
        Wybrać podwieszenia w każdej komorze lub na każdym pylonie
        Na początek uzbrojenie z odprawy
menu-generating = GENEROWANIE...
menu-back-records = Powrót do akt pilotów
menu-back-main = Powrót do menu głównego
menu-new-sortie = NOWY LOT BOJOWY
menu-new-mission = NOWA MISJA
    .facts =
        Losuje inne cele
        Zachowuje wszystkie opcje i godzinę startu
menu-load = WCZYTAĆ
    .facts =
        Misje zapisane w locie (menu: ZAPISAĆ MISJĘ)
        Kontynuacja lotu od miejsca zapisu
menu-fly = LECIEĆ
    .facts = Start do misji z odprawy
menu-lined-up = START NA PASIE
    .facts =
        Wł.: zaczynasz na pasie, gotowy do startu
        Wył.: zaczynasz na płycie postojowej i kołujesz na pas; skrzydłowi kołują za tobą
menu-cold-start = ZIMNY START
    .facts =
        Wł.: na płycie wszystko jest wyłączone: uruchom silnik, włącz awionikę i wyrównaj INS
        Wył.: wszystko włączone i wyrównane
menu-fly-vr = LECIEĆ W VR
    .facts =
        Uruchamia grę ponownie w goglach VR
        Dokładnie ta sama misja
    .no-mission = Najpierw wygenerować misję
    .no-runtime = Brak aktywnego środowiska OpenXR (Monado, WiVRn, SteamVR)
menu-vr-failed = nie udało się uruchomić w VR: { $error }

## Podsumowanie misji

summary-theater = TEATR DZIAŁAŃ
summary-situation = SYTUACJA
summary-mission = MISJA
summary-opponents = PRZECIWNICY
summary-time = GODZINA
summary-weather = POGODA
summary-fuel = PALIWO
summary-night = Noc
summary-day = Dzień
summary-time-value = { $daytime }  start { $depart }
summary-weather-value = { $sky }  widz. { $vis } km
summary-fuel-value = { $fuel } lb
summary-armament = Uzbrojenie: { $stores }
summary-intelligence = ROZPOZNANIE
aircraft-rah66 =
    .facts =
        Śmigłowiec rozpoznawczy typu stealth
        Komory: Hellfire lub Stinger
        Trudno go zobaczyć na radarze, wolny lub w zawisie
menu-ai-flight = Lot SI
    .facts =
        Samoloty SI
        Klasyczne: odrzutowce SI lecą jak po szynach ze stałą prędkością i ignorują wystrzelone w nie pociski
        Realizm: model lotu taki jak twój (ciąg, opór, limity g): ciasne zakręty i wznoszenie kosztują je prędkość
        Realizm: bronią się przed pociskami, które zauważą: crank z boku na bok przy dalekich strzałach, nurkowanie z flarami lub dipolami przy bliskich
menu-terrain = Teren
    .facts =
        Rzeźba terenu
        Klasyczna: płaski grunt oryginalnej gry (góry zostają)
        Realistyczna: pofałdowane wzgórza i wyższe wyżyny; jednostki naziemne, stanowiska SAM i piloci mogą się za nimi ukryć
aircraft-oh58 =
    .facts =
        Uzbrojony śmigłowiec zwiadowczy, zwrotny
        Pylony: Hellfire, Stinger lub gondole 12,7 mm
        Celownik na maszcie, wyświetlacz hełmu
aircraft-ch47 =
    .facts =
        Śmigłowiec transportowy z wirnikami tandem
        Podwiesza ładunki zaopatrzeniowe i logistyczne
        Brak momentu do skompensowania: wirniki znoszą się nawzajem
aircraft-c5 =
    .facts =
        Czterosilnikowy strategiczny samolot transportowy
        Przewozi amunicję między bazami lotniczymi
        Ciężki: wolno się przechyla i podrywa nos
aircraft-ac130 =
    .facts =
        Samolot ogniowy strzelający w bok
        Działa 40 mm i 105 mm celowane zasobnikiem
        Krąż w lewo, by działa sięgnęły celu

menu-wind = Wiatr
wind-random = Losowy
    .facts =
        Zgodny z pogodą: burze wieją najmocniej
        Zmienia się z każdą nową misją
wind-calm = Cisza
    .facts =
        0-3 kt
        Spokojne powietrze, gładkie morze
wind-light = Słaby
    .facts =
        5-10 kt
        Małe fale
wind-moderate = Umiarkowany
    .facts =
        12-18 kt, w porywach do 25 kt
        Białe grzywy, okręty lekko się kołyszą
wind-strong = Silny
    .facts =
        20-30 kt, w porywach do 45 kt
        Turbulencje nisko nad ziemią, wzburzone morze
wind-gale = Sztorm
    .facts =
        32-45 kt, w porywach do 65 kt
        Silne turbulencje, wysoka fala, ruchome pokłady lotniskowców
