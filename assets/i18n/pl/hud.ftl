# Komunikaty gry na HUD i na nakładkach 2D lotu (src/hud, src/combat.rs, src/csar_view.rs,
# src/campaign). HUD wyświetla je wielkimi literami bez znaków diakrytycznych; słowa awioniki
# (CCIP, THR, KM, MAX...) pozostają po angielsku.

hud-no-ejection-seat = BRAK FOTELA WYRZUCANEGO
hud-catapult-power = PEŁNA MOC DO STARTU
hud-catapult-wait = OCZEKIWANIE NA KATAPULTĘ
hud-waypoint-reached = Osiągnięto waypoint { $waypoint }
hud-crew-landing = Pilot: podejście do lądowania
hud-crew-takeoff = Pilot: start
hud-select-camera = WYBIERZ KAMERĘ
hud-open-bay = OTWÓRZ KOMORĘ
hud-camera-page = STRONA { $page }
hud-target-in-view-shoot = CEL WIDOCZNY - ZDJĘCIE
hud-target-in-view = CEL WIDOCZNY
hud-aim-at-target = NAKIERUJ NA CEL
hud-photo = ZDJĘCIE { $state }
hud-rearmed = Uzbrojono i zatankowano
hud-jett-select = Wybierz węzeł do zrzutu awaryjnego
hud-jettisoned = Węzeł { $station } zrzucony
hud-jett-off = Selektywny zrzut wyłączony
hud-jett-station = Zrzut: węzeł { $station } { $store }
hud-iff = Zapytanie IFF
hud-observing = Obserwacja - zakończ misję w menu
hud-landed-rearm = Wylądowano - uzupełnij uzbrojenie lub zakończ lot bojowy
hud-divert-accept = Zmiana zadania: { $title } - { $key }, aby przyjąć
hud-objective-achieved = Cel osiągnięty

## Ekran końca misji

end-accomplished = wykonany
end-not-accomplished = niewykonany
end-primary = Cel główny { $result }
end-secondary = Cel drugorzędny { $result }
end-kills = Zniszczenia: samoloty { $air }, cele naziemne { $ground }
end-time = Czas misji { $time }
end-damage = Uszkodzenia: { $hits ->
    [one] { $hits } trafienie
    [few] { $hits } trafienia
    [many] { $hits } trafień
   *[other] { $hits } trafienia
}
end-training = Misja treningowa

## Panel zestrzelonego pilota

csar-flare = RACA SYGNAŁOWA
csar-faster = SZYBCIEJ
csar-normal = CZAS NORMALNY
csar-skip = POMINĄĆ EWAKUACJĘ
csar-parachute = SPADOCHRON OTWARTY
csar-on-ground = NA ZIEMI
csar-down = NA ZIEMI NA TERYTORIUM WROGA
csar-pickup = RATUNEK  UH-60 NAD POZYCJĄ - PODJĘCIE
csar-inbound = RATUNEK  UH-60 { $km } KM { $direction } - W DRODZE
csar-fire-flare = RATUNEK  UH-60 { $km } KM { $direction } - ODPAL RACĘ, GDY BĘDZIE BLISKO
csar-enemy = WRÓG     { $count } HIND, NAJBLIŻSZY { $km } KM
csar-flares = RACE     { $count }      NA ZIEMI OD { $time }

## Powiadomienia trybu kooperacji na panelu (src/player_notices.rs), uwaga konsoli obrony
## powietrznej

notice-joined = { $pilot } dołącza do gry
notice-left = { $pilot } opuszcza grę
notice-lost-connection = { $pilot } traci połączenie
st-select-track = Najpierw wybierz ślad
hud-auto-hover = AUTOMATYCZNY ZAWIS
hud-auto-start-on = AUTOMATYCZNY ROZRUCH
hud-auto-start-off = AUTOMATYCZNY ROZRUCH WYŁ
hud-auto-start-done = SILNIKI PRACUJĄ
hud-hover-too-fast = ZA SZYBKO NA ZAWIS (POWYŻEJ { $knots } KT)
csar-abort = PRZERWIJ
radio-wing-title = SKRZYDŁOWY
radio-wing-engage = Atakuj mój cel
radio-wing-sams = Atakuj SAM
radio-wing-cover = Osłaniaj mnie
radio-wing-rejoin = Dołącz
radio-wing-rtb = Wracaj do bazy
radio-wing-trail = W szyku za mną
radio-wing-spread = W szyku obok
radio-wing-ground = Atakuj cele naziemne
radio-wing-air = Atakuj cele powietrzne
radio-wing-type = Atakuj ten typ celów
radio-wing-callsign = Dwójka
radio-menu-title = RADIO
radio-station-wingman = Skrzydłowy
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Poproś o obraz sytuacji
radio-awacs-bogey-dope = Najbliższy wróg
radio-awacs-reinforce = Poproś o posiłki
radio-awacs-nearest-base = Najbliższa własna baza
radio-atc-title = ATC
radio-atc-approach = Poproś o podejście
radio-atc-weather = Poproś o pogodę
radio-station-ground = Obsługa naziemna
radio-ground-power = Podłącz zasilanie lotniskowe
radio-ground-air = Podłącz powietrze rozruchowe
radio-ground-disconnect = Odłącz
hud-ground-power = ZIEMIA: ZASILANIE
hud-ground-air = ZIEMIA: POWIETRZE
hud-ground-disconnected = ZIEMIA: ODŁĄCZONO
radio-panel-hint = DOTKNIJ + SPUST, LUB DRĄŻEK: GÓRA/DÓŁ, PRAWO = WYWOŁAJ, LEWO = WSTECZ
