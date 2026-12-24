## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Veža
atc-station-ground = { $base } Ground
atc-station-approach = { $base } Priblíženie
atc-station-departure = { $base } Odlet
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = bezvetrie
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vietor { $from } stupňov { $knots } { $knots ->
        [one] uzol
        [few] uzly
        [many] uzla
       *[other] uzlov
    }
atc-wind-gusting = vietor { $from } stupňov { $knots } { $knots ->
        [one] uzol
        [few] uzly
        [many] uzla
       *[other] uzlov
    }, nárazy { $gust }
atc-visibility-good = dohľadnosť 10 kilometrov alebo viac
atc-visibility = dohľadnosť { $km } { $km ->
        [one] kilometer
        [few] kilometre
        [many] kilometra
       *[other] kilometrov
    }
# $feet: cloud base.
atc-ceiling = základňa oblačnosti { $feet } stôp
atc-sky-clear = jasno
atc-field-ifr = na letisku podmienky IFR
atc-field-vfr = na letisku podmienky VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = severne
atc-northeast = severovýchodne
atc-east = východne
atc-southeast = juhovýchodne
atc-south = južne
atc-southwest = juhozápadne
atc-west = západne
atc-northwest = severozápadne

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Všetkým staniciam, { $callsign }, skúška spojenia
atc-request-weather = { $station }, { $callsign }, žiadam počasie
atc-request-approach = { $station }, { $callsign }, žiadam priblíženie
atc-request-vectors = { $station }, { $callsign }, žiadam vektorovanie
atc-ready-taxi = { $station }, { $callsign }, pripravený na rolovanie
atc-ready-pad = { $station }, { $callsign }, pripravený na odlet z heliportu
atc-ready-runway = { $station }, { $callsign }, pripravený na odlet, dráha { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    } { $direction }, prilietam
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    } { $direction }, prilietam na pristátie
atc-straight-in = { $station }, { $callsign }, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    }, priame priblíženie, podvozok vonku
atc-initial = { $station }, { $callsign }, initial, dráha { $runway }
atc-base = { $callsign }, tretia zákruta, podvozok vonku
atc-runway-in-sight = { $callsign }, dráhu vidím

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, ste na zemi, opakujte po vzlete
atc-radar-contact = { $callsign }, radarový kontakt, pokračujte
atc-vectors = { $callsign }, radarový kontakt, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    } { $direction } od letiska { $base }, leťte kurz { $heading }, hláste { $report } { $report ->
        [one] míľu
        [few] míle
        [many] míle
       *[other] míľ
    }
atc-taxi = { $callsign }, rolujte k dráhe { $runway }, { $wind }
atc-line-up = { $callsign }, vstúpte na dráhu { $runway } a čakajte, prevádzka na finále
atc-takeoff-pad = { $callsign }, { $wind }, vzlet povolený
atc-takeoff = { $callsign }, { $wind }, dráha { $runway }, vzlet povolený
atc-frequency-change = { $callsign }, zmena frekvencie schválená
atc-departed = { $callsign }, radarový kontakt, stúpajte podľa letového plánu, pokračujte vlastnou navigáciou
atc-closed-divert = { $callsign }, letisko { $base } je uzavreté, náhradné letisko: { $divert }, kurz { $heading }, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    }
atc-closed-no-divert = { $callsign }, letisko { $base } je uzavreté, náhradné letisko nie je, pristaňte podľa vlastného uváženia
atc-cleared-helipad = { $callsign }, pristátie na heliporte povolené
atc-expect-gca = { $callsign }, radarový kontakt, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    } { $direction }, očakávajte GCA, dráha { $runway }, leťte kurz { $heading }
atc-descend = klesajte a udržiavajte 2000
atc-expect-overhead = { $callsign }, radarový kontakt, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    } { $direction }, očakávajte overhead, dráha { $runway }, hláste initial
atc-service-terminated = { $callsign }, radarové služby ukončené
atc-break = { $callsign }, dráha { $runway }, break nad prahom, hláste tretiu zákrutu, podvozok vonku
atc-break-number-two = { $callsign }, dráha { $runway }, ste číslo dva, break nad prahom, hláste tretiu zákrutu, podvozok vonku
atc-go-around-gear = { $callsign }, opakujte okruh, opakujte okruh, máte zasunutý podvozok
atc-check-gear = { $callsign }, skontrolujte vysunutý podvozok
atc-missed-approach = { $callsign }, nevydarené priblíženie, leťte v kurze dráhy, stúpajte a udržiavajte 2000
atc-re-enter = { $callsign }, vráťte sa na initial
atc-continue = { $callsign }, pokračujte, prevádzka na dráhe
atc-cleared-land = { $callsign }, { $wind }, dráha { $runway }, pristátie povolené
atc-go-around-traffic = { $callsign }, opakujte okruh, prevádzka na dráhe
atc-welcome = { $callsign }, vitajte doma
atc-welcome-taxi = { $callsign }, vitajte doma, rolujte na státie
atc-turn-right = { $callsign }, točte doprava, kurz { $heading }
atc-turn-left = { $callsign }, točte doľava, kurz { $heading }
atc-established = { $callsign }, na kurze, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    } od dosadnutia, podvozok má byť vysunutý, začnite klesať po zostupovej rovine
atc-too-far = { $callsign }, príliš veľká odchýlka od kurzu, stúpajte a udržiavajte 2000
atc-decision-height = { $callsign }, výška rozhodnutia, vidíte dráhu?
atc-too-low = { $callsign }, príliš nízko, ihneď stúpajte

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    } od dosadnutia
atc-on-course = na kurze
atc-slightly-right = mierne vpravo od kurzu, točte na kurz { $heading }
atc-right = vpravo od kurzu, točte na kurz { $heading }
atc-slightly-left = mierne vľavo od kurzu, točte na kurz { $heading }
atc-left = vľavo od kurzu, točte na kurz { $heading }
atc-on-glidepath = na zostupovej rovine
atc-well-above = výrazne nad zostupovou rovinou
atc-slightly-above = mierne nad zostupovou rovinou
atc-slightly-below = mierne pod zostupovou rovinou
atc-below = pod zostupovou rovinou, upravte klesanie
atc-check-wheels = skontrolujte vysunutý podvozok
atc-continue-traffic = pokračujte, prevádzka na dráhe
atc-cleared-runway = { $wind }, pristátie povolené, dráha { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = žiadam situáciu
awacs-request-bogey-dope = bogey dope
awacs-request-support = žiadam stíhaciu podporu
awacs-request-base = žiadam najbližšie vlastné letisko
awacs-divert = { $callsign }, { $station }, presmerovanie: { $mission }, ako rozumiete
awacs-wilco = { $station }, { $callsign }, wilco, mením kurz

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = skupina, azimut { $bearing }, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    }
awacs-low = nízko
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = nepriateľská
awacs-hostile-helicopters = nepriateľské vrtuľníky
awacs-contacts = { $count } { $count ->
        [one] kontakt
        [few] kontakty
        [many] kontaktu
       *[other] kontaktov
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = jediná { $group }
awacs-groups = { $count } { $count ->
        [one] skupina
        [few] skupiny
        [many] skupiny
       *[other] skupín
    }
awacs-nearest = najbližšia { $group }
awacs-next = ďalšia { $group }
awacs-third = tretia { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = najbližšie vlastné letisko: { $base }, azimut { $bearing }, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    }
awacs-deck = najbližšia vlastná paluba: { $base }, azimut { $bearing }, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    }
awacs-no-field = negatív, žiadne vlastné letisko nie je otvorené
awacs-primary-destroyed = dobrý účinok, hlavný cieľ zničený
awacs-secondary-destroyed = dobrý účinok, vedľajší cieľ zničený
awacs-splash = rozumiem, splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] jeden { $aircraft }
        [2] dvojica { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = rozumiem, štartuje podpora: { $fighters }, letisko { $base }, { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    } od vás
awacs-scrambling = rozumiem, štartuje podpora: { $fighters }
awacs-committing = rozumiem, mieri k vám podpora: { $fighters }, vzdialenosť { $miles } { $miles ->
        [one] míľa
        [few] míle
        [many] míle
       *[other] míľ
    }
awacs-en-route = pomoc je už na ceste
awacs-unable = negatív, žiadne stíhačky nie sú k dispozícii

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles, kontakt, hláste ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Prelet, prelet.
lso-wave-off-gear = Prelet, prelet. Podvozok.
lso-wave-off-foul-deck = Prelet, prelet. Paluba nie je voľná.
lso-power = Výkon.
lso-low = Ste nízko.
lso-high = Ste vysoko.
lso-come-left = Doľava.
lso-right-lineup = Doprava do osi.
lso-fast = Ste rýchly.
lso-slow = Ste pomalý.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = ZNIČENÉ
