## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Stolp
atc-station-ground = { $base } Zemlja
atc-station-approach = { $base } Prilet
atc-station-departure = { $base } Odhod
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = brezvetrje
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = veter { $from }, hitrost { $knots }
atc-wind-gusting = veter { $from }, hitrost { $knots }, sunki { $gust }
atc-visibility-good = vidljivost 10 kilometrov ali več
atc-visibility = vidljivost { $km } { $km ->
        [one] kilometer
        [two] kilometra
        [few] kilometri
       *[other] kilometrov
    }
# $feet: cloud base.
atc-ceiling = baza oblakov { $feet }
atc-sky-clear = jasno
atc-field-ifr = na letališču IFR pogoji
atc-field-vfr = na letališču VFR pogoji
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = severno
atc-northeast = severovzhodno
atc-east = vzhodno
atc-southeast = jugovzhodno
atc-south = južno
atc-southwest = jugozahodno
atc-west = zahodno
atc-northwest = severozahodno

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Katera koli postaja, { $callsign }, preizkus zveze
atc-request-weather = { $station }, { $callsign }, prosim za vreme
atc-request-approach = { $station }, { $callsign }, prosim za prilet
atc-request-vectors = { $station }, { $callsign }, prosim za vektoriranje
atc-ready-taxi = { $station }, { $callsign }, pripravljen za vožnjo
atc-ready-pad = { $station }, { $callsign }, pripravljen za vzlet s heliporta
atc-ready-runway = { $station }, { $callsign }, pripravljen za vzlet, steza { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    } { $direction }, prihajam
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    } { $direction }, prihajam na pristanek
atc-straight-in = { $station }, { $callsign }, neposredni prilet, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    }, podvozje spuščeno
atc-initial = { $station }, { $callsign }, initial, steza { $runway }
atc-base = { $callsign }, bazni del, podvozje spuščeno
atc-runway-in-sight = { $callsign }, stezo vidim

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, ste na tleh, javite se znova, ko boste v zraku
atc-radar-contact = { $callsign }, radarski stik, nadaljujte
atc-vectors = { $callsign }, radarski stik, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    } { $direction } od baze { $base }, letite v smeri { $heading }, javite { $report } { $report ->
        [one] miljo
        [two] milji
        [few] milje
       *[other] milj
    }
atc-taxi = { $callsign }, vozite do steze { $runway }, { $wind }
atc-line-up = { $callsign }, steza { $runway }, postavite se na stezo in počakajte, promet na zaključnem delu
atc-takeoff-pad = { $callsign }, { $wind }, vzlet dovoljen
atc-takeoff = { $callsign }, { $wind }, steza { $runway }, vzlet dovoljen
atc-frequency-change = { $callsign }, menjava frekvence odobrena
atc-departed = { $callsign }, radarski stik, vzpenjajte se po načrtu leta, nadaljujte z lastno navigacijo
atc-closed-divert = { $callsign }, baza { $base } je zaprta, preusmerite se v bazo { $divert }, smer { $heading }, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    }
atc-closed-no-divert = { $callsign }, baza { $base } je zaprta, nadomestnega letališča ni, pristanite po lastni presoji
atc-cleared-helipad = { $callsign }, pristanek na heliportu dovoljen
atc-expect-gca = { $callsign }, radarski stik, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    } { $direction }, pričakujte GCA na stezo { $runway }, letite v smeri { $heading }
atc-descend = spustite se in držite 2000
atc-expect-overhead = { $callsign }, radarski stik, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    } { $direction }, pričakujte overhead prilet, steza { $runway }, javite initial
atc-service-terminated = { $callsign }, radarska storitev končana
atc-break = { $callsign }, steza { $runway }, break nad pragom, javite bazni del, podvozje spuščeno
atc-break-number-two = { $callsign }, steza { $runway }, številka dve, break nad pragom, javite bazni del, podvozje spuščeno
atc-go-around-gear = { $callsign }, še en krog, še en krog, podvozje imate pospravljeno
atc-check-gear = { $callsign }, preverite, ali je podvozje spuščeno
atc-missed-approach = { $callsign }, neuspeli prilet, letite v smeri steze, vzpnite se in držite 2000
atc-re-enter = { $callsign }, znova na initial
atc-continue = { $callsign }, nadaljujte, promet na stezi
atc-cleared-land = { $callsign }, { $wind }, steza { $runway }, pristanek dovoljen
atc-go-around-traffic = { $callsign }, še en krog, promet na stezi
atc-welcome = { $callsign }, dobrodošli doma
atc-welcome-taxi = { $callsign }, dobrodošli doma, vozite na ploščad
atc-turn-right = { $callsign }, zavijte desno v smer { $heading }
atc-turn-left = { $callsign }, zavijte levo v smer { $heading }
atc-established = { $callsign }, v smeri, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    } do točke dotika, podvozje naj bo spuščeno, začnite spust po drsni poti
atc-too-far = { $callsign }, preveč ste iz smeri, vzpnite se in držite 2000
atc-decision-height = { $callsign }, na višini odločitve, ali vidite stezo?
atc-too-low = { $callsign }, prenizko, takoj se vzpnite

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    } do točke dotika
atc-on-course = v smeri
atc-slightly-right = rahlo desno od smeri, zavijte v smer { $heading }
atc-right = desno od smeri, zavijte v smer { $heading }
atc-slightly-left = rahlo levo od smeri, zavijte v smer { $heading }
atc-left = levo od smeri, zavijte v smer { $heading }
atc-on-glidepath = na drsni poti
atc-well-above = precej nad drsno potjo
atc-slightly-above = rahlo nad drsno potjo
atc-slightly-below = rahlo pod drsno potjo
atc-below = pod drsno potjo, popravite hitrost spuščanja
atc-check-wheels = preverite, ali je podvozje spuščeno
atc-continue-traffic = nadaljujte, promet na stezi
atc-cleared-runway = { $wind }, pristanek dovoljen, steza { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = prosim za sliko
awacs-request-bogey-dope = bogey dope
awacs-request-support = prosim za lovsko podporo
awacs-request-base = prosim za najbližje prijateljsko letališče
awacs-divert = { $callsign }, { $station }, preusmeritev: { $mission }, kako sprejemate
awacs-wilco = { $station }, { $callsign }, wilco, preusmerjam se

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = skupina, smer { $bearing }, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    }
awacs-low = nizko
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = sovražna
awacs-hostile-helicopters = sovražni helikopterji
awacs-contacts = { $count } { $count ->
        [one] kontakt
        [two] kontakta
        [few] kontakti
       *[other] kontaktov
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = slika čista
awacs-single = edina { $group }
awacs-groups = { $count } { $count ->
        [one] skupina
        [two] skupini
        [few] skupine
       *[other] skupin
    }
awacs-nearest = najbližja { $group }
awacs-next = naslednja { $group }
awacs-third = tretja { $group }
awacs-bogey-dope = bogey dope
awacs-clean = čisto
awacs-field = najbližje prijateljsko letališče { $base }, smer { $bearing }, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    }
awacs-deck = najbližja prijateljska paluba { $base }, smer { $bearing }, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    }
awacs-no-field = negativno, nobeno prijateljsko letališče ni odprto
awacs-primary-destroyed = dober učinek, glavni cilj uničen
awacs-secondary-destroyed = dober učinek, drugotni cilj uničen
awacs-splash = razumem, splash one
awacs-splash-clean = splash one, slika čista

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] eno letalo { $aircraft }
        [2] par letal { $aircraft }
        [one] { $count } letalo { $aircraft }
        [two] { $count } letali { $aircraft }
        [few] { $count } letala { $aircraft }
       *[other] { $count } letal { $aircraft }
    }
awacs-scrambling-from = razumem, iz baze { $base } dvigujemo { $fighters }, { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    } od vas
awacs-scrambling = razumem, dvigujemo { $fighters }
awacs-committing = razumem, k vam pošiljamo { $fighters }, razdalja { $miles } { $miles ->
        [one] milja
        [two] milji
        [few] milje
       *[other] milj
    }
awacs-en-route = pomoč je že na poti
awacs-unable = negativno, nobenega razpoložljivega lovca

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles kontakt, javi ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Podvozje.
lso-wave-off-foul-deck = Wave off, wave off. Paluba zasedena.
lso-power = Plin.
lso-low = Prenizko si.
lso-high = Previsoko si.
lso-come-left = Pojdi levo.
lso-right-lineup = Desno v os.
lso-fast = Prehiter si.
lso-slow = Prepočasen si.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = UNIČEN
