## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Wieża
atc-station-ground = { $base } Ground
atc-station-approach = { $base } Zbliżanie
atc-station-departure = { $base } Odlot
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = wiatr cisza
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = wiatr { $from } stopni { $knots } { $knots ->
        [one] węzeł
        [few] węzły
       *[many] węzłów
        [other] węzła
    }
atc-wind-gusting = wiatr { $from } stopni { $knots } { $knots ->
        [one] węzeł
        [few] węzły
       *[many] węzłów
        [other] węzła
    }, w porywach { $gust }
atc-visibility-good = widzialność 10 kilometrów lub więcej
atc-visibility = widzialność { $km } { $km ->
        [one] kilometr
        [few] kilometry
       *[many] kilometrów
        [other] kilometra
    }
# $feet: cloud base.
atc-ceiling = podstawa chmur { $feet } stóp
atc-sky-clear = bezchmurnie
atc-field-ifr = na lotnisku warunki IFR
atc-field-vfr = na lotnisku warunki VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = na północ
atc-northeast = na północny wschód
atc-east = na wschód
atc-southeast = na południowy wschód
atc-south = na południe
atc-southwest = na południowy zachód
atc-west = na zachód
atc-northwest = na północny zachód

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Do wszystkich stacji, { $callsign }, próba łączności
atc-request-weather = { $station }, { $callsign }, proszę o pogodę
atc-request-approach = { $station }, { $callsign }, proszę o podejście
atc-request-vectors = { $station }, { $callsign }, proszę o wektory
atc-ready-taxi = { $station }, { $callsign }, gotowy do kołowania
atc-ready-pad = { $station }, { $callsign }, gotowy do startu z lądowiska
atc-ready-runway = { $station }, { $callsign }, gotowy do startu, pas { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    } { $direction }, w dolocie
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    } { $direction }, w dolocie do lądowania
atc-straight-in = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    }, podejście z prostej, podwozie wypuszczone
atc-initial = { $station }, { $callsign }, initial, pas { $runway }
atc-base = { $callsign }, trzeci zakręt, podwozie wypuszczone
atc-runway-in-sight = { $callsign }, widzę pas

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, jesteś na ziemi, powtórz po starcie
atc-radar-contact = { $callsign }, kontakt radarowy, kontynuuj
atc-vectors = { $callsign }, kontakt radarowy, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    } { $direction } od lotniska { $base }, leć kursem { $heading }, zgłoś { $report } { $report ->
        [one] milę
        [few] mile
       *[many] mil
        [other] mili
    }
atc-taxi = { $callsign }, kołuj do pasa { $runway }, { $wind }
atc-line-up = { $callsign }, zajmij pas { $runway } i czekaj, ruch na prostej
atc-takeoff-pad = { $callsign }, { $wind }, zezwalam na start
atc-takeoff = { $callsign }, { $wind }, pas { $runway }, zezwalam na start
atc-frequency-change = { $callsign }, zezwalam na zmianę częstotliwości
atc-departed = { $callsign }, kontakt radarowy, wznoś się zgodnie z planem lotu, nawigacja własna
atc-closed-divert = { $callsign }, lotnisko { $base } zamknięte, lotnisko zapasowe: { $divert }, kurs { $heading }, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    }
atc-closed-no-divert = { $callsign }, lotnisko { $base } zamknięte, brak lotniska zapasowego, ląduj według własnego uznania
atc-cleared-helipad = { $callsign }, zezwalam na lądowanie na lądowisku
atc-expect-gca = { $callsign }, kontakt radarowy, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    } { $direction }, spodziewaj się GCA, pas { $runway }, leć kursem { $heading }
atc-descend = zniżaj się i utrzymuj 2000
atc-expect-overhead = { $callsign }, kontakt radarowy, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    } { $direction }, spodziewaj się podejścia overhead, pas { $runway }, zgłoś initial
atc-service-terminated = { $callsign }, koniec obsługi radarowej
atc-break = { $callsign }, pas { $runway }, rozejście nad progiem, zgłoś trzeci zakręt, podwozie wypuszczone
atc-break-number-two = { $callsign }, pas { $runway }, numer dwa, rozejście nad progiem, zgłoś trzeci zakręt, podwozie wypuszczone
atc-go-around-gear = { $callsign }, odejdź na drugi krąg, odejdź na drugi krąg, masz schowane podwozie
atc-check-gear = { $callsign }, sprawdź, czy podwozie wypuszczone
atc-missed-approach = { $callsign }, nieudane podejście, leć kursem pasa, wznoś się i utrzymuj 2000
atc-re-enter = { $callsign }, wróć na initial
atc-continue = { $callsign }, kontynuuj, ruch na pasie
atc-cleared-land = { $callsign }, { $wind }, pas { $runway }, zezwalam na lądowanie
atc-go-around-traffic = { $callsign }, odejdź na drugi krąg, ruch na pasie
atc-welcome = { $callsign }, witamy w domu
atc-welcome-taxi = { $callsign }, witamy w domu, kołuj na stojankę
atc-turn-right = { $callsign }, w prawo na kurs { $heading }
atc-turn-left = { $callsign }, w lewo na kurs { $heading }
atc-established = { $callsign }, na kursie, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    } od przyziemienia, podwozie powinno być wypuszczone, rozpocznij zniżanie na ścieżce
atc-too-far = { $callsign }, zbyt duże odchylenie od kursu, wznoś się i utrzymuj 2000
atc-decision-height = { $callsign }, wysokość decyzji, widzisz pas?
atc-too-low = { $callsign }, za nisko, natychmiast się wznoś

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    } od przyziemienia
atc-on-course = na kursie
atc-slightly-right = lekko w prawo od kursu, skręć na kurs { $heading }
atc-right = w prawo od kursu, skręć na kurs { $heading }
atc-slightly-left = lekko w lewo od kursu, skręć na kurs { $heading }
atc-left = w lewo od kursu, skręć na kurs { $heading }
atc-on-glidepath = na ścieżce
atc-well-above = znacznie powyżej ścieżki
atc-slightly-above = lekko powyżej ścieżki
atc-slightly-below = lekko poniżej ścieżki
atc-below = poniżej ścieżki, skoryguj zniżanie
atc-check-wheels = sprawdź wypuszczone podwozie
atc-continue-traffic = kontynuuj, ruch na pasie
atc-cleared-runway = { $wind }, zezwalam na lądowanie, pas { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = proszę o obraz sytuacji
awacs-request-bogey-dope = bogey dope
awacs-request-support = proszę o wsparcie myśliwców
awacs-request-base = proszę o najbliższe własne lotnisko
awacs-divert = { $callsign }, { $station }, zmiana zadania: { $mission }, jak zrozumiałeś
awacs-wilco = { $station }, { $callsign }, wilco, zmieniam zadanie

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grupa, namiar { $bearing }, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    }
awacs-low = nisko
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = wroga
awacs-hostile-helicopters = wrogie śmigłowce
awacs-contacts = { $count } { $count ->
        [one] kontakt
        [few] kontakty
       *[many] kontaktów
        [other] kontaktu
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = pojedyncza { $group }
awacs-groups = { $count } { $count ->
        [one] grupa
        [few] grupy
       *[many] grup
        [other] grupy
    }
awacs-nearest = najbliższa { $group }
awacs-next = następna { $group }
awacs-third = trzecia { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = najbliższe własne lotnisko: { $base }, namiar { $bearing }, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    }
awacs-deck = najbliższy własny pokład: { $base }, namiar { $bearing }, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    }
awacs-no-field = negatyw, brak otwartych własnych lotnisk
awacs-primary-destroyed = dobry efekt, cel główny zniszczony
awacs-secondary-destroyed = dobry efekt, cel drugorzędny zniszczony
awacs-splash = przyjąłem, splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] jeden { $aircraft }
        [2] para { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = przyjąłem, startuje wsparcie: { $fighters }, lotnisko { $base }, { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    } od ciebie
awacs-scrambling = przyjąłem, startuje wsparcie: { $fighters }
awacs-committing = przyjąłem, leci do ciebie wsparcie: { $fighters }, odległość { $miles } { $miles ->
        [one] mila
        [few] mile
       *[many] mil
        [other] mili
    }
awacs-en-route = pomoc jest już w drodze
awacs-unable = negatyw, brak wolnych myśliwców

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles, kontakt, zgłoś ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Odejście, odejście.
lso-wave-off-gear = Odejście, odejście. Podwozie.
lso-wave-off-foul-deck = Odejście, odejście. Pokład zajęty.
lso-power = Moc.
lso-low = Jesteś nisko.
lso-high = Jesteś wysoko.
lso-come-left = W lewo.
lso-right-lineup = W prawo, do osi.
lso-fast = Za szybko.
lso-slow = Za wolno.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = ZNISZCZONO
