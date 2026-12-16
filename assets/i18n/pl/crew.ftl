## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Załoga
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Strzelec

## The menu's lines: what the player says

radio-crew-route = Trasa...
radio-crew-altitude = Wysokość...
radio-crew-pattern = Profil ataku...
radio-crew-next-waypoint = Następny waypoint
radio-crew-prev-waypoint = Poprzedni waypoint
radio-crew-direct-primary = Leć prosto na cel główny
radio-crew-direct-secondary = Leć prosto na cel drugorzędny
radio-crew-home = Zabierz nas do domu
radio-crew-orbit = Krąż tutaj
radio-crew-noe = Sprowadź nas na NOE
radio-crew-low = Zejdź nisko
radio-crew-medium = Przejdź na średnią wysokość
radio-crew-high = Wejdź wysoko
radio-crew-level = Atak z lotu poziomego
radio-crew-dive = Atak z nurkowania
radio-crew-popup = Atak z wyskoku
radio-crew-laydown = Atak z małej wysokości
radio-crew-loft = Atak z podrzutu
radio-crew-abort = Przerwij atak
radio-crew-attack-primary = Atakuj cel główny
radio-crew-attack-secondary = Atakuj cel drugorzędny
radio-crew-engage-air = Zwalczaj najbliższe zagrożenie z powietrza
radio-crew-engage-ground = Zwalczaj najbliższe zagrożenie z ziemi
radio-crew-hold-fire = Wstrzymaj ogień
radio-crew-resume = Wznów

## The AI pilot's answers and calls

crew-ack-waypoint = Przyjąłem, kurs na waypoint { $waypoint }
crew-ack-direct-primary = Przyjąłem, prosto na cel główny
crew-ack-direct-secondary = Przyjąłem, prosto na cel drugorzędny
crew-ack-home = Przyjąłem, wracamy do domu
crew-ack-orbit = Przyjąłem, krążę tutaj
crew-ack-noe = Przyjąłem, schodzimy tuż nad ziemię
crew-ack-low = Przyjąłem, schodzę nisko
crew-ack-medium = Przyjąłem, wznoszę na średnią wysokość
crew-ack-high = Przyjąłem, idę wysoko
crew-ack-level = Przyjąłem, atak z lotu poziomego
crew-ack-dive = Przyjąłem, nurkujemy na cel
crew-ack-popup = Przyjąłem, atak z wyskoku
crew-ack-laydown = Przyjąłem, zrzut z małej wysokości
crew-ack-loft = Przyjąłem, zrzut z podrzutu
crew-ack-abort = Przyjąłem, odchodzę od celu, wracam na trasę
crew-ack-resume = Przyjąłem, wznawiam
crew-unable-no-point = Negatyw, nie ma takiego punktu na trasie
crew-unable-no-attack = Nie trwa żaden atak
crew-say-reached = Waypoint { $waypoint }, dalej po trasie
crew-say-taking-off = Startujemy
crew-say-landing = Podchodzimy do lądowania
crew-say-run-in = Nalot na cel
crew-say-bombs-away = Bomby poszły
crew-say-shrike-away = Shrike poszedł
crew-say-again = Bez zrzutu, zachodzimy jeszcze raz
crew-say-off-target = Odejście od celu, wracam na trasę
crew-say-target-destroyed = Cel zniszczony, wracam na trasę
crew-say-engaging = Atakuję bandytę
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Rakieta, unik w lewo
crew-say-break-right = Rakieta, unik w prawo
crew-say-rolling-in = Wchodzę w atak
crew-say-popping-up = Wyskok
crew-say-pulling-up = Wyciągam

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Przyjąłem, biorę cel główny
crew-ack-attack-secondary = Przyjąłem, biorę cel drugorzędny
crew-ack-engage-air = Przyjąłem, bandyta na godzinie { $clock }, odległość { $miles } mil
crew-ack-engage-ground = Przyjąłem, zagrożenie na godzinie { $clock }, odległość { $miles } mil
crew-ack-hold-fire = Wstrzymuję ogień
crew-unable-primary-done = Cel główny załatwiony
crew-unable-secondary-done = Cel drugorzędny załatwiony
crew-unable-no-bandit = Brak bandyty na ekranie
crew-unable-no-threat = Nie widać zagrożenia z ziemi
crew-say-designated = Cel wskazany, godzina { $clock }, odległość { $miles } mil
crew-say-locked = Przechwycony, godzina { $clock }, odległość { $miles } mil
crew-say-primary-destroyed = Cel główny zniszczony
crew-say-secondary-destroyed = Cel drugorzędny zniszczony
crew-say-splash = Splash one
crew-say-threat-destroyed = Cel zniszczony
crew-say-good-kill = Dobre zestrzelenie
crew-say-good-hits = Dobre trafienia
wing-say-splash = Splash one, ładny strzał, prowadzący
wing-say-good-hits = Dobre trafienia, prowadzący
crew-say-resuming = Wznawiam
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Poza zasięgiem głowicy, zakręć w lewo
crew-say-bandit = Bandyta, godzina { $clock }, odległość { $miles } mil
crew-say-spike = Spike, { $label }, godzina { $clock }
crew-say-launch = Odpalenie, godzina { $clock }
crew-say-contact = Kontakt, godzina { $clock }, odległość { $miles } mil, odpytuję
crew-say-friendly = IFF mówi swój, zostawiam go
