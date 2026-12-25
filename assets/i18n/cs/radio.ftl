## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Věž
atc-station-ground = { $base } Ground
atc-station-approach = { $base } Přiblížení
atc-station-departure = { $base } Odlet
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = bezvětří
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vítr { $from } stupňů { $knots } { $knots ->
        [one] uzel
        [few] uzly
        [many] uzlu
       *[other] uzlů
    }
atc-wind-gusting = vítr { $from } stupňů { $knots } { $knots ->
        [one] uzel
        [few] uzly
        [many] uzlu
       *[other] uzlů
    }, nárazy { $gust }
atc-visibility-good = dohlednost 10 kilometrů nebo více
atc-visibility = dohlednost { $km } { $km ->
        [one] kilometr
        [few] kilometry
        [many] kilometru
       *[other] kilometrů
    }
# $feet: cloud base.
atc-ceiling = základna oblačnosti { $feet } stop
atc-sky-clear = jasno
atc-field-ifr = na letišti podmínky IFR
atc-field-vfr = na letišti podmínky VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = severně
atc-northeast = severovýchodně
atc-east = východně
atc-southeast = jihovýchodně
atc-south = jižně
atc-southwest = jihozápadně
atc-west = západně
atc-northwest = severozápadně

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Všem stanicím, { $callsign }, zkouška spojení
atc-request-weather = { $station }, { $callsign }, žádám počasí
atc-request-approach = { $station }, { $callsign }, žádám přiblížení
atc-request-vectors = { $station }, { $callsign }, žádám vektorování
atc-ready-taxi = { $station }, { $callsign }, připraven k pojíždění
atc-ready-pad = { $station }, { $callsign }, připraven k odletu z heliportu
atc-ready-runway = { $station }, { $callsign }, připraven k odletu, dráha { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    } { $direction }, přilétávám
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    } { $direction }, přilétávám na přistání
atc-straight-in = { $station }, { $callsign }, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    }, přímé přiblížení, podvozek venku
atc-initial = { $station }, { $callsign }, initial, dráha { $runway }
atc-base = { $callsign }, třetí zatáčka, podvozek venku
atc-runway-in-sight = { $callsign }, dráhu vidím

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, jste na zemi, opakujte po vzletu
atc-radar-contact = { $callsign }, radarový kontakt, pokračujte
atc-vectors = { $callsign }, radarový kontakt, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    } { $direction } od letiště { $base }, leťte kurz { $heading }, hlaste { $report } { $report ->
        [one] míli
        [few] míle
        [many] míle
       *[other] mil
    }
atc-taxi = { $callsign }, pojíždějte k dráze { $runway }, { $wind }
atc-line-up = { $callsign }, vstupte na dráhu { $runway } a čekejte, provoz na finále
atc-takeoff-pad = { $callsign }, { $wind }, vzlet povolen
atc-takeoff = { $callsign }, { $wind }, dráha { $runway }, vzlet povolen
atc-frequency-change = { $callsign }, změna kmitočtu schválena
atc-departed = { $callsign }, radarový kontakt, stoupejte podle letového plánu, pokračujte vlastní navigací
atc-closed-divert = { $callsign }, letiště { $base } je uzavřeno, náhradní letiště: { $divert }, kurz { $heading }, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    }
atc-closed-no-divert = { $callsign }, letiště { $base } je uzavřeno, náhradní letiště není, přistaňte dle vlastního uvážení
atc-cleared-helipad = { $callsign }, přistání na heliportu povoleno
atc-expect-gca = { $callsign }, radarový kontakt, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    } { $direction }, očekávejte GCA, dráha { $runway }, leťte kurz { $heading }
atc-descend = klesejte a udržujte 2000
atc-expect-overhead = { $callsign }, radarový kontakt, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    } { $direction }, očekávejte overhead, dráha { $runway }, hlaste initial
atc-service-terminated = { $callsign }, radarové služby ukončeny
atc-break = { $callsign }, dráha { $runway }, break nad prahem, hlaste třetí zatáčku, podvozek venku
atc-break-number-two = { $callsign }, dráha { $runway }, jste číslo dva, break nad prahem, hlaste třetí zatáčku, podvozek venku
atc-go-around-gear = { $callsign }, opakujte okruh, opakujte okruh, máte zasunutý podvozek
atc-check-gear = { $callsign }, zkontrolujte vysunutý podvozek
atc-missed-approach = { $callsign }, nezdařené přiblížení, leťte v kurzu dráhy, stoupejte a udržujte 2000
atc-re-enter = { $callsign }, vraťte se na initial
atc-continue = { $callsign }, pokračujte, provoz na dráze
atc-cleared-land = { $callsign }, { $wind }, dráha { $runway }, přistání povoleno
atc-go-around-traffic = { $callsign }, opakujte okruh, provoz na dráze
atc-welcome = { $callsign }, vítejte doma
atc-welcome-taxi = { $callsign }, vítejte doma, pojíždějte na stání
atc-turn-right = { $callsign }, točte vpravo, kurz { $heading }
atc-turn-left = { $callsign }, točte vlevo, kurz { $heading }
atc-established = { $callsign }, na kurzu, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    } od dosednutí, podvozek má být vysunutý, zahajte klesání po sestupové rovině
atc-too-far = { $callsign }, příliš velká odchylka od kurzu, stoupejte a udržujte 2000
atc-decision-height = { $callsign }, výška rozhodnutí, vidíte dráhu?
atc-too-low = { $callsign }, příliš nízko, ihned stoupejte

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    } od dosednutí
atc-on-course = na kurzu
atc-slightly-right = mírně vpravo od kurzu, točte na kurz { $heading }
atc-right = vpravo od kurzu, točte na kurz { $heading }
atc-slightly-left = mírně vlevo od kurzu, točte na kurz { $heading }
atc-left = vlevo od kurzu, točte na kurz { $heading }
atc-on-glidepath = na sestupové rovině
atc-well-above = výrazně nad sestupovou rovinou
atc-slightly-above = mírně nad sestupovou rovinou
atc-slightly-below = mírně pod sestupovou rovinou
atc-below = pod sestupovou rovinou, upravte klesání
atc-check-wheels = zkontrolujte vysunutý podvozek
atc-continue-traffic = pokračujte, provoz na dráze
atc-cleared-runway = { $wind }, přistání povoleno, dráha { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = žádám situaci
awacs-request-bogey-dope = bogey dope
awacs-request-support = žádám stíhací podporu
awacs-request-base = žádám nejbližší vlastní letiště
awacs-divert = { $callsign }, { $station }, přesměrování: { $mission }, jak rozumíte
awacs-wilco = { $station }, { $callsign }, wilco, měním kurz

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = skupina, azimut { $bearing }, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    }
awacs-low = nízko
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = nepřátelská
awacs-hostile-helicopters = nepřátelské vrtulníky
awacs-contacts = { $count } { $count ->
        [one] kontakt
        [few] kontakty
        [many] kontaktu
       *[other] kontaktů
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = jediná { $group }
awacs-groups = { $count } { $count ->
        [one] skupina
        [few] skupiny
        [many] skupiny
       *[other] skupin
    }
awacs-nearest = nejbližší { $group }
awacs-next = další { $group }
awacs-third = třetí { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = nejbližší vlastní letiště: { $base }, azimut { $bearing }, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    }
awacs-deck = nejbližší vlastní paluba: { $base }, azimut { $bearing }, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    }
awacs-no-field = negativ, žádné vlastní letiště není otevřené
awacs-primary-destroyed = dobrý účinek, hlavní cíl zničen
awacs-secondary-destroyed = dobrý účinek, vedlejší cíl zničen
awacs-splash = rozumím, splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] jeden { $aircraft }
        [2] dvojice { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = rozumím, startuje podpora: { $fighters }, letiště { $base }, { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    } od vás
awacs-scrambling = rozumím, startuje podpora: { $fighters }
awacs-committing = rozumím, míří k vám podpora: { $fighters }, vzdálenost { $miles } { $miles ->
        [one] míle
        [few] míle
        [many] míle
       *[other] mil
    }
awacs-en-route = pomoc už je na cestě
awacs-unable = negativ, žádné stíhačky nejsou k dispozici

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles, kontakt, hlaste ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Průlet, průlet.
lso-wave-off-gear = Průlet, průlet. Podvozek.
lso-wave-off-foul-deck = Průlet, průlet. Paluba není volná.
lso-power = Výkon.
lso-low = Jste nízko.
lso-high = Jste vysoko.
lso-come-left = Doleva.
lso-right-lineup = Doprava do osy.
lso-fast = Jste rychlý.
lso-slow = Jste pomalý.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = ZNIČENO
