# Okno OPCJE (src/options.rs) i jego strony w menu w locie.

options-title = OPCJE
options-tab-game = GRA
options-tab-graphics = GRAFIKA
options-tab-sound = DŹWIĘK
options-tab-controls = STEROWANIE
options-footer = Zapisywane na kolejne loty; przełączniki realizmu wybiera się w każdej grze

## GRA

options-section-language = Język
options-section-classic-modern = Klasyczny / Nowoczesny
options-hud = HUD
    .facts =
        Nowoczesny: zielony HUD wysokiej rozdzielczości w stylu F-16, z trybami NAV, AA i AG
        Klasyczny: HUD z czasów DOS-a
options-avionics = Awionika
    .facts =
        Nowoczesna: strony MFD w stylu F-16 na każdym MFD (sytuacja, HARM, zasobnik celowniczy, mapa, podwieszenia) z ruchomym kursorem
        Klasyczna: mapa i TAC po lewej, kamera, WAY, WPN i ORD po prawej
options-flight-model = Model lotu
    .facts =
        Nowoczesny: aerodynamiczny model lotu z fly-by-wire: drążek steruje prędkością pochylania i przechylania; po puszczeniu nos zostaje na miejscu, a tor lotu jest utrzymywany
        Klasyczny: model lotu z czasów DOS-a
options-section-flying = Pilotaż
options-auto-trim = Automatyczny trym
    .facts =
        Po puszczeniu drążka trym utrzymuje położenie, w jakim samolot został zostawiony
        Śmigłowce: nos nie unosi się już z prędkością; odrzutowce: kompensuje uszkodzone powierzchnie sterowe
        Trym ręczny: Alt + strzałki, Alt + Home go centruje
options-keep-time-accel = Zachowaj przyspieszenie czasu
    .facts =
        Przyspieszenie nie wyłącza się już po wykryciu, odpaleniu broni lub zestrzeleniu
        Zmieniają je tylko przycisk TIME oraz { KEY("TimeAccel") } / { KEY("TimeNormal") }
options-tooltips = Tooltipy kokpitu
    .facts = Czym jest element sterowania lub wyświetlacz kokpitu, pod myszą lub pod palcem w VR
options-kill-cam = Kamera zestrzelenia
    .facts = Kilka sekund tego, co zniszczyła twoja broń (nie nisko, z rakietą lecącą na ciebie ani w VR)
options-hit-feedback = Informacja o trafieniu
    .facts = Gdy twoja broń coś zniszczy: sygnał potwierdzenia, lista zniszczonych celów i szarpnięcie drążka, kontrolerów VR lub pada
options-player-labels = Nazwy graczy
    .facts = Gra wieloosobowa: nazwy innych pilotów nad ich samolotami, z każdej odległości
options-unit-icons = Ikony jednostek
    .facts = Znaki nad widocznymi samolotami, pojazdami i okrętami: co to jest, typ, odległość (km), niebieskie nasze, czerwone wroga. Rozmiar nazw ustala także ich rozmiar
options-label-size =
    .facts =
        Rozmiar nazw graczy
        50%: domyślnie
options-seat-height = Wysokość fotela
    .facts =
        Jak wysoko siedzisz w kokpicie, na ekranie i w VR
        0 cm: zwykła wysokość oczu w samolocie
options-section-vr-size = Rozmiar kokpitu w VR
options-vr-size =
    .facts =
        Rozmiar kokpitu (i świata) w goglach
        100%: naturalna wielkość
options-section-updates = Aktualizacje
options-update-check = Sprawdzaj nowe wersje
    .facts =
        Przy każdym uruchomieniu pyta stealth-mission.com, czy jest nowsza wersja
        Menu główne ją pokazuje. Nic nie jest pobierane
options-section-gif = Nagrywanie GIF
options-gif-size = ROZMIAR
options-gif-rate = KLATKI
options-gif-scale-100 =
    .facts = Pełna rozdzielczość okna: duże pliki
options-gif-scale-25 =
    .facts = Małe pliki
options-gif-rate-50 =
    .facts = Tylko gdy gra działa w 100 fps lub więcej (nagrywana jest co druga klatka)
options-gif-hint = F12 (o ile nie zmieniono) rozpoczyna i kończy; zapis w folderze Obrazy

## GRAFIKA

options-section-rendering = Renderowanie
options-shaders = Shadery
    .facts =
        Nowoczesne: subtelne cieniowanie kierunkowe, łagodna mgiełka z odległością
        Klasyczne: płaskie cieniowanie
options-shadows = Cienie
    .facts =
        Nowoczesne: cienie od słońca w kokpicie i w świecie (kosztuje czas GPU)
        Klasyczne: bez cieni
options-point-lights = Światła punktowe
    .facts =
        Nowoczesne: oświetlenie kokpitu i wyświetlaczy; eksplozje, smugi ognia i światła pasa oświetlają scenę
        Klasyczne: tylko światło słońca i nieba
options-time-of-day = Pora dnia
    .facts =
        Nowoczesna: słońce i księżyc poruszają się zgodnie z zegarem misji, niebo ciemnieje i jaśnieje razem ze słońcem; nocą gwiazdy i faza księżyca
        Nowoczesna: światło księżyca określa, z jakiej odległości wrodzy piloci widzą samolot w nocy (2 km w bezksiężycową noc, 4 km przy pełni)
        Klasyczna: powolna zmiana kolorów i nieruchome słońce
options-msaa = Wygładzanie krawędzi (MSAA)
    .facts =
        Gładkie krawędzie: MSAA 4x, 2x w VR (kosztuje czas GPU)
        Wył.: ostre krawędzie pikseli
options-section-display = Ekran
options-fullscreen = Pełny ekran
    .facts = Okno wypełnia ekran (także Alt Enter lub F11)
options-window-size = Rozmiar okna
    .facts =
        Rozmiar okna w pikselach poza pełnym ekranem, zapamiętany do następnego uruchomienia. Lista zawiera rozmiary, które mieszczą się na tym ekranie
        Maksimum: cały pulpit, bez zasłaniania paska zadań
options-window-size-maximum = Maksimum
options-window-size-forced = Wyłączone, gdy pełny ekran jest włączony
options-vsync = Synchronizacja pionowa
    .facts = Klatki czekają na odświeżenie ekranu: bez rozrywania. Wył.: tyle klatek, ile komputer narysuje
options-fps-cap = Limit klatek
    .facts = Najwyżej tyle klatek na sekundę: mniej energii, ciepła i hałasu (laptopy)
options-fps-cap-off = Wył.
options-fps-cap-vr = W VR liczbę klatek ustala gogle
options-ui-scale = Rozmiar menu
    .facts = Rozmiar menu i okien, na ile pozwala ekran. 100%: ich własny rozmiar
options-preset = Ustawienie
options-preset-low = Niskie
    .facts = Klasyczne cieniowanie, proste chmury, bez kosztownych efektów: dla wolnych komputerów
options-preset-medium = Średnie
    .facts = Nowoczesne cieniowanie, średnie chmury, bez wygładzania, mgiełki i cieni chmur
options-preset-high = Wysokie
    .facts = Ustawienia nowego gracza: nowoczesne cieniowanie, wygładzanie, efekty włączone
options-preset-ultra = Ultra
    .facts = Wszystko włączone: cienie, światła punktowe, najlepsze chmury i wszystkie efekty, 15 km krajobrazu
options-preset-custom = (własne)
options-detect = WYKRYJ
    .facts = Mierzy liczbę klatek od Wysokich i obniża szczegóły, aż menu działa płynnie (kilka sekund)
options-reset = PRZYWRÓĆ KARTĘ
    .facts = Ustawienia tej karty wracają do domyślnych (najpierw pyta)
options-reset-confirm = PRZYWRÓCIĆ { $tab }?
    .text = Te ustawienia wracają do stanu nowego gracza. Język, głosy i klawisze zostają.
options-auto-detail = Automatyczna szczegółowość scenerii (VR)
    .facts =
        W goglach zasięg miast, lasów i pól maleje, gdy klatki się spóźniają, i rośnie z powrotem, gdy jest zapas czasu
        Ustawienia grafiki pozostają takie, jak wybrano
options-sun-moon = Słońce i księżyc
    .facts =
        Słońce na niebie w dzień, księżyc i gwiazdy w nocy
        Księżyc pokazuje fazę z misji
options-scenery-distance = Zasięg scenerii
    .facts = Odległe miejscowości: 7–30 km; pola: 24–30 km. Zasięgi drzew pozostają bez zmian. Automatyczna szczegółowość VR może zmniejszyć zasięgi scenerii.
options-city-light-distance = Zasięg świateł miejskich
    .facts = Latarnie, okna i światła ostrzegawcze budynków, niezależnie od zasięgu scenerii. Pogoda może ograniczyć widoczność.
options-render-scale = Skala renderowania
    .facts = Rysuje widok 3D w niższej rozdzielczości i rozciąga go do okna: szybciej na słabych kartach graficznych i ekranach o wysokiej rozdzielczości, nieco mniej ostro. Menu pozostają ostre. Nie w VR.
options-render-scale-forced = Pełna rozdzielczość, gdy włączony jest Pixelize (Retro)
options-cloud-quality = Chmury
cloud-quality-auto = Auto
    .facts = Niska w VR, wysoka na ekranie; określa też szczegółowość wybuchów
cloud-quality-billboard = Billboard
    .facts = Płaskie kłęby zwrócone do oka zamiast chmur wolumetrycznych (najszybsze)
cloud-quality-polygon = Wielokąty
    .facts = Płasko cieniowane wielokąty, także pełne zachmurzenie, bez cirrusów: jak w starych symulatorach lotu na DOS
cloud-quality-low = Niska
    .facts = Zgrubne chmury w jednej trzeciej rozdzielczości (najszybciej)
cloud-quality-medium = Średnia
    .facts = Połowa rozdzielczości, drobniejsze szczegóły
cloud-quality-high = Wysoka
    .facts = Pełna rozdzielczość, najdrobniejsze szczegóły i własny cień (kosztuje czas GPU)
cloud-quality-ultra = Ultra
    .facts = Warstwa chmur, cumulusy i burze jako bryły, przez które się leci (najwięcej czasu GPU)

## DŹWIĘK

options-section-volume = Głośność
options-volume-master = Ogólna
    .facts = Wszystkie dźwięki
options-volume-engine = Silnik
    .facts = Własny silnik lub wirnik oraz maszyny słyszane wokół
options-volume-effects = Efekty
    .facts = Uzbrojenie, eksplozje, podwozie, radio i cała reszta
options-volume-warnings = Ostrzeżenia
    .facts = Sygnał przeciągnięcia, ostrzeżenia radarowe i przed pociskami, syrena pożarowa, tony Sidewindera
options-volume-rwr = RWR
    .facts = Tony ostrzeżeń radarowych, jako część głośności ostrzeżeń
options-section-rwr-tones = Tony ostrzeżeń radarowych
rwr-tones-all = WSZYSTKIE
    .facts = Radar, który cię oświetla, każde omiecenie, które cię wykrywa, odpalenia pocisków
rwr-tones-detect = TYLKO WYKRYCIE
    .facts =
        Jeden ton, gdy radar cię wykryje (ponownie, gdy radary na chwilę cię zgubią)
        Oraz odpalenia pocisków
rwr-tones-launch = TYLKO ODPALENIA
    .facts = Tylko pociski odpalone w ciebie
rwr-tones-off = BRAK
    .facts = Bez tonów ostrzeżeń radarowych (lampki i wyświetlacze nadal ostrzegają)
options-section-cockpit = Kokpit
options-low-pass = Filtr dolnoprzepustowy silnika
    .facts =
        Wewnątrz maszyny silnik brzmi głucho (osłona kabiny i hełm tłumią wysokie tony)
        Wył.: tak samo jak na zewnątrz

## STEROWANIE

options-section-bindings = Przypisania
options-keys-joystick = KLAWISZE I JOYSTICK
    .facts =
        Przypisać klawisze oraz osie i przyciski joysticka i HOTAS
        Zapisywane na kolejne loty
options-mfd-panels = PANELE MFD
    .facts =
        Twoje własne MFD: monitory pokazujące wyświetlacze kokpitu oraz ich przyciski
options-section-mouse-flight = Lot myszą
mouse-flight-relative = Względny
    .facts = Mysz przesuwa punkt sterowania na ekranie: na środku lecisz prosto, dalej skręcasz szybciej
mouse-flight-absolute = Bezwzględny
    .facts = Samolot przechyla się i pochyla, dopóki mysz się porusza, i zatrzymuje się razem z nią
options-section-head-tracking = Śledzenie głowy i oczu
options-head-tracking = Śledzenie głowy i oczu
    .facts =
        Ruchy głowy obracają i przesuwają widok w kokpicie (na monitorze; w VR robią to gogle)
        Program śledzący (OpenTrack...): wyjście FreeTrack lub UDP na 127.0.0.1 port 4242
        Home: bieżące położenie głowy staje się środkiem
options-tracking = Śledzenie aktywne ({ $source })
options-no-tracker = Brak sygnału śledzenia: uruchomić program śledzący

## EFFECTS

options-section-effects = Efekty
options-section-retro = Retro
effect-shake = Drgania kamery
    .facts =
        Widok drży przy strzale z działka, pobliskich wybuchach, przeciągnięciu, lądowaniach i na pasie
        VR: kokpit wibruje, głowa pozostaje nieruchoma
effect-flashes = Błyski bitewne
    .facts = Wybuchy pocisków przeciwlotniczych, eksplozje i starty rakiet na chwilę oświetlają chmury, ziemię i kokpit
effect-barrage = Nocny ostrzał zaporowy
    .facts =
        Wojna konwencjonalna nocą: działa miast strzelają na oślep pociskami smugowymi w niebo, reflektory omiatają je
        Wrogie drony nad miastem są łapane przez jego reflektory i ściągają ogień jego dział
        Tylko dla efektu: ostrzał niczego nie trafia
effect-cockpit-night = Nocne oświetlenie kokpitu
    .facts =
        Przygaszone czerwone światło w kokpicie po zmroku (niebiesko-zielone pod goglami)
        Master caution pulsuje bursztynowo nad panelem, dopóki trwa ostrzeżenie
effect-cockpit-sky = Światło nieba w kokpicie
    .facts =
        Niebo oświetla kokpit z góry, a ziemia z dołu, nie równomiernie
        Zakręty i przechylenia zmieniają, które powierzchnie łapią światło
effect-cockpit-occlusion = Okluzja otoczenia w kokpicie
    .facts =
        Zacienia kokpit tam, gdzie jego części zasłaniają niebo: przestrzeń na nogi, pod osłoną przeciwodblaskową
        Obliczana przy wczytywaniu kokpitu
effect-screen-glare = Słońce na ekranach
    .facts =
        Słońce i niebo odbijają się w szkle ekranów i wybielają obraz
        W cieniu osłony przeciwodblaskowej pozostają czytelne
effect-dial-glass = Szkło przyrządów
    .facts =
        Słońce błyszczy, a niebo odbija się w szkle przyrządów
        Nie w cieniu osłony przeciwodblaskowej
effect-nvg = Gogle noktowizyjne
    .facts =
        Jasne światła rozlewają się w halo, obraz bardziej ziarnisty w ciemności
        Pulpit: okrągłe pole widzenia gogli
effect-snow = Śnieg
    .facts = Powyżej poziomu zamarzania burze przynoszą śnieg zamiast deszczu: nisko w północnej zimie, wysoko latem
effect-mist = Mgła przy ziemi
    .facts =
        Nowoczesne shadery: mgła leży nad niżem i morzem o świcie, o zmierzchu i w nocy
        Rzadka na pustyniach, brak podczas burz
effect-cloud-shadows = Cienie chmur
    .facts = Nowoczesne shadery: cienie chmur na ziemi poniżej
effect-ground-detail = Szczegóły podłoża
    .facts =
        Nowoczesne shadery: płaski teren z bliska pokazuje swoją powierzchnię
        Rzędy upraw na polach, kępy w trawie, ziarno betonu i asfaltu
effect-city-lights = Światła miast
    .facts =
        Nowoczesne shadery: nocą miasta migoczą miękkimi światłami, najgęściej w centrach
        Wysokie budynki mają oświetlone okna
effect-world-light = Oświetlenie świata
    .facts =
        Nowoczesne shadery: słońce oświetla świat własnym kolorem, niebo i ziemia rozjaśniają cienie
        Lakier samolotów lśni i odbija niebo, mgiełka jaśnieje w stronę słońca
effect-glass = Odbicia w szkle
    .facts =
        Nowoczesne shadery: szkło odbija niebo
        Osłony kabin, okna i szklane wieżowce łapią blask słońca i księżyca
effect-water = Odbicia w wodzie
    .facts =
        Nowoczesne shadery: morze i jeziora odbijają niebo w falach
        Światło słońca i księżyca skrzy się na wodzie
        W spokojnej wodzie widzianej pod niskim kątem odbijają się też statki, brzeg i samoloty (komputer)
effect-ocean-waves = Symulowany ocean
    .facts =
        Z odbiciami w wodzie: fale otwartego morza symulowane z widma wiatru
        Prawdziwa martwa fala wokół samolotu, okręty i lotniskowce się na niej kołyszą
        Wyłączone: lżejsze zmarszczone morze dla Steam Frame i telefonów
effect-vapour = Para i podmuch wirnika
    .facts =
        Przy ostrych manewrach smugi pary z końców skrzydeł
        Blisko prędkości dźwięku samolot otula stożek pary
        Śmigłowiec w niskim zawisie wzbija kurz albo pył wodny nad wodą
        Jadące pojazdy wzbijają za sobą kurz
effect-polygon-explosions = Wielokątne eksplozje
    .facts =
        Duże eksplozje z płaskich wielokątów, jak w pierwszych symulatorach 3D: żółty i czerwony ogień, szary dym
        Zamiast wolumetrycznych lub obłoczków, niezależnie od jakości chmur
effect-night-sky = Nocne niebo
    .facts =
        Od czasu do czasu spadające gwiazdy, gwiazdy nisko nad horyzontem migoczą
        Zorza polarna nad Przylądkiem Północnym
effect-vga = Kolory VGA
    .facts = Wygląd z 1989 roku z nowoczesnym cieniowaniem: 256 kolorów naraz, jak na karcie VGA, płaskimi stopniami zamiast łagodnych przejść
effect-scanlines = Linie skanowania
    .facts = Linie skanowania monitora CRT (nie w VR)

## LANGUAGE NAMES

lang-name-en = angielski
lang-name-bg = bułgarski
lang-name-zh-Hans = chiński (uproszczony)
lang-name-hr = chorwacki
lang-name-cs = czeski
lang-name-da = duński
lang-name-nl = niderlandzki
lang-name-et = estoński
lang-name-fi = fiński
lang-name-fr = francuski
lang-name-de = niemiecki
lang-name-el = grecki
lang-name-hu = węgierski
lang-name-id = indonezyjski
lang-name-ga = irlandzki
lang-name-it = włoski
lang-name-ja = japoński
lang-name-ko = koreański
lang-name-lv = łotewski
lang-name-lt = litewski
lang-name-mt = maltański
lang-name-pl = polski
lang-name-pt-BR = portugalski (Brazylia)
lang-name-ro = rumuński
lang-name-ru = rosyjski
lang-name-sk = słowacki
lang-name-sl = słoweński
lang-name-es = hiszpański
lang-name-sv = szwedzki
lang-name-uk = ukraiński

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Język przeglądarki: { $language }. Grać w tym języku?
language-offer-yes = Tak
language-offer-no = Nie
language-offer-never = Nie pytaj ponownie
detail-benchmark-lowered = Szczegółowość grafiki została obniżona do liczby klatek tego urządzenia. W OPCJE > GRAFIKA można ją ponownie zwiększyć.
effect-sunbeams = Promienie słońca
    .facts = Smugi światła słonecznego przez szczeliny w przerywanym zachmurzeniu
options-msaa-forced = Wyłączone, gdy pikselizacja (retro) jest włączona
options-volume-radio = Radio
    .facts = Pozostali gracze mówiący w radiu kooperacji oraz mówiony ATC
options-volume-atc = Głos ATC
    .facts = Mówione komunikaty ATC, jako część głośności radia
options-volume-music = Muzyka
    .facts = Muzyka menu głównego
options-radio-ducking = Ściszanie przy radiu
    .facts = Jak bardzo cichną silnik i efekty, gdy w radiu mówi głos (ATC, skrzydłowy, inni gracze). 0%: wcale
options-section-atc = Mówiony ATC
options-section-radio = Radio kooperacji
options-push-to-talk = Naciśnij i mów
    .facts =
        Przytrzymaj klawisz mówienia (Caps Lock lub przycisk joysticka albo VR przypisany do PTT), a wszyscy gracze cię słyszą
        Mikrofon otwiera się przy pierwszym naciśnięciu
options-mic-gain = WZMOCNIENIE MIK.
    .facts =
        Jak głośno wychodzi twój mikrofon
        100%: bez zmian
options-mic-default = Domyślne
options-voice-text-only = tylko tekst
options-voices-line = Kontrolerzy: { $controllers }   Pilot: { $pilot }
options-voices = GŁOSY
    .facts =
        Pobierz głosy do komunikatów radiowych, usuń je
        Wybierz głosy kontrolerów i własny, i posłuchaj ich
options-voices-web = Tylko tekst w przeglądarce
options-radio-english = Komunikaty radiowe po angielsku
    .facts = Menu radia i rozmowy w panelu komunikatów po angielsku, tak jak mówią je głosy
options-tracking-mouse = Rozglądanie myszą przy trackingu
    .facts =
        Włączone: prawy przycisk myszy nadal obraca i przybliża widok kokpitu
        Wyłączone: gdy tracker nadaje, prawy przycisk myszy nic nie robi w kokpicie
options-tracking-level = Poziomy widok przy trackingu
    .facts =
        Włączone: gdy tracker nadaje, widok z kokpitu do przodu patrzy poziomo na horyzont
        Wyłączone: widok do przodu pozostaje pochylony w dół ku tablicy przyrządów
options-tracking-zoom = Zoom przez pochylenie
    .facts =
        Wł.: pochyl się do ekranu, by przybliżyć, do tyłu, by poszerzyć widok (pochylenie nie przesuwa już oka)
        Wył.: pochylenie przesuwa oko w kabinie
options-tracking-fov-default = Pole widzenia, na środku
options-tracking-fov-min = Pole widzenia, pochylony do przodu
options-tracking-fov-max = Pole widzenia, odchylony do tyłu
options-atc = Kontrola ruchu lotniczego
    .facts =
        Komunikaty radiowe wieży, podejścia i GCA na lotniskach sojuszniczych
        Zgoda na start, overhead break i talkdown przy niskich chmurach lub słabej widoczności
        Oficer sygnalizacji lądowania lotniskowca: wywołanie „ball”, poprawki i odejście na drugi krąg
options-pixel-block = Rozmiar bloku pikselizacji
    .facts = Bok bloku w pikselach ekranu (2: drobny, 5: gruby)
effect-pixelize = Pikselizacja
    .facts =
        Cały widok 3D (teren, samoloty, budynki, kokpit) w dużych kwadratowych pikselach, jak na komputerze z MS-DOS; menu i podpowiedzi pozostają ostre (nie w VR)
        Suwak ustawia rozmiar bloku w pikselach ekranu (2: drobny, 5: gruby)
        Antyaliasing jest wyłączony, dopóki jest włączona
        Cztery przełączniki pod nią zostawiają ostre HUD, kokpit, MFD, przyrządy i Kneeboard albo chmury i niebo
effect-sharp-hud = Bez HUD
    .facts =
        Pikselizacja: HUD (i wyświetlacz w hełmie) jest rysowany ostro nad spikselizowanym obrazem, aby jego cienkie symbole pozostały czytelne
effect-sharp-cockpit = Bez kokpitu (przyciski, przełączniki...)
    .facts =
        Pikselizacja: panel, rama, fotel, przyciski, przełączniki, drążek sterowy i przepustnica kokpitu są rysowane ostro
effect-sharp-gauges = Bez MFD, przyrządów i Kneeboardu
    .facts =
        Pikselizacja: MFD, sztuczny horyzont, przyrządy, lampki, wskazania, podpisy i Kneeboard są rysowane ostro
effect-sharp-sky = Bez chmur i nieba
    .facts =
        Pikselizacja: chmury i niebo pozostają gładkie
options-needs-pixelize = Wymaga pikselizacji
options-needs-cockpit-lighting = Wymaga cieni lub świateł punktowych
options-needs-shadows = Wymaga cieni
