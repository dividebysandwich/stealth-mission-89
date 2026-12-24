## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } torn
atc-station-ground = { $base } ruleerimine
atc-station-approach = { $base } lähenemine
atc-station-departure = { $base } väljumine
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = tuulevaikus
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = tuul { $from } kraadi, { $knots } { $knots ->
        [one] sõlm
       *[other] sõlme
    }
atc-wind-gusting = tuul { $from } kraadi, { $knots } { $knots ->
        [one] sõlm
       *[other] sõlme
    }, puhanguti { $gust }
atc-visibility-good = nähtavus 10 kilomeetrit või rohkem
atc-visibility = nähtavus { $km } { $km ->
        [one] kilomeeter
       *[other] kilomeetrit
    }
# $feet: cloud base.
atc-ceiling = pilvede alumine piir { $feet }
atc-sky-clear = taevas selge
atc-field-ifr = lennuväli on IFR
atc-field-vfr = lennuväli on VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = põhjas
atc-northeast = kirdes
atc-east = idas
atc-southeast = kagus
atc-south = lõunas
atc-southwest = edelas
atc-west = läänes
atc-northwest = loodes

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Kõik jaamad, { $callsign }, raadiokontroll
atc-request-weather = { $station }, { $callsign }, palun ilmateadet
atc-request-approach = { $station }, { $callsign }, palun lähenemisluba
atc-request-vectors = { $station }, { $callsign }, palun radarsuunamist
atc-ready-taxi = { $station }, { $callsign }, valmis ruleerima
atc-ready-pad = { $station }, { $callsign }, valmis väljumiseks kopteriväljakult
atc-ready-runway = { $station }, { $callsign }, valmis väljumiseks, rada { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] miil
       *[other] miili
    } { $direction }, saabun
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] miil
       *[other] miili
    } { $direction }, saabun maandumiseks
atc-straight-in = { $station }, { $callsign }, otselähenemine { $miles } miili pealt, telik väljas
atc-initial = { $station }, { $callsign }, initial, rada { $runway }
atc-base = { $callsign }, baaslõigul, telik väljas
atc-runway-in-sight = { $callsign }, rada näha

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, olete maapinnal, kutsuge uuesti õhus olles
atc-radar-contact = { $callsign }, radarikontakt, jätkake
atc-vectors = { $callsign }, radarikontakt, baasist { $base } { $miles } { $miles ->
        [one] miil
       *[other] miili
    } { $direction }, lennake kursil { $heading }, teatage { $report } miili peal
atc-taxi = { $callsign }, ruleerige rajale { $runway }, { $wind }
atc-line-up = { $callsign }, rada { $runway }, asuge rajale ja oodake, liiklus lõpusirgel
atc-takeoff-pad = { $callsign }, { $wind }, õhkutõus lubatud
atc-takeoff = { $callsign }, { $wind }, rada { $runway }, õhkutõus lubatud
atc-frequency-change = { $callsign }, sageduse vahetus lubatud
atc-departed = { $callsign }, radarikontakt, tõuske lennuplaani järgi, jätkake omal navigeerimisel
atc-closed-divert = { $callsign }, { $base } on suletud, suunduge varulennuväljale { $divert }, kurss { $heading }, { $miles } { $miles ->
        [one] miil
       *[other] miili
    }
atc-closed-no-divert = { $callsign }, { $base } on suletud, varulennuvälja pole, maanduge omal äranägemisel
atc-cleared-helipad = { $callsign }, maandumine kopteriväljakule lubatud
atc-expect-gca = { $callsign }, radarikontakt, { $miles } { $miles ->
        [one] miil
       *[other] miili
    } { $direction }, oodake GCA-lähenemist rajale { $runway }, lennake kursil { $heading }
atc-descend = laskuge ja hoidke 2000
atc-expect-overhead = { $callsign }, radarikontakt, { $miles } { $miles ->
        [one] miil
       *[other] miili
    } { $direction }, oodake overhead-lähenemist rajale { $runway }, teatage initial
atc-service-terminated = { $callsign }, radariteenindus lõpetatud
atc-break = { $callsign }, rada { $runway }, tehke lahkupööre numbrite kohal, teatage baaslõigul, telik välja
atc-break-number-two = { $callsign }, rada { $runway }, number kaks, tehke lahkupööre numbrite kohal, teatage baaslõigul, telik välja
atc-go-around-gear = { $callsign }, uuele ringile, uuele ringile, teie telik on üleval
atc-check-gear = { $callsign }, kontrollige, et telik on väljas
atc-missed-approach = { $callsign }, katkestatud lähenemine, lennake raja suunal, tõuske ja hoidke 2000
atc-re-enter = { $callsign }, tulge uuesti initial'ile
atc-continue = { $callsign }, jätkake, liiklus rajal
atc-cleared-land = { $callsign }, { $wind }, rada { $runway }, maandumine lubatud
atc-go-around-traffic = { $callsign }, uuele ringile, liiklus rajal
atc-welcome = { $callsign }, tere tulemast koju
atc-welcome-taxi = { $callsign }, tere tulemast koju, ruleerige seisuplatsile
atc-turn-right = { $callsign }, pöörake paremale, kurss { $heading }
atc-turn-left = { $callsign }, pöörake vasakule, kurss { $heading }
atc-established = { $callsign }, kursil, { $miles } { $miles ->
        [one] miil
       *[other] miili
    } puutepunktini, telik peaks olema väljas, alustage laskumist glissaadil
atc-too-far = { $callsign }, liiga kaugel kursist, tõuske ja hoidke 2000
atc-decision-height = { $callsign }, otsustuskõrgusel, kas rada on näha?
atc-too-low = { $callsign }, liiga madalal, tõuske kohe

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] miil
       *[other] miili
    } puutepunktini
atc-on-course = kursil
atc-slightly-right = veidi kursist paremal, pöörake kursile { $heading }
atc-right = kursist paremal, pöörake kursile { $heading }
atc-slightly-left = veidi kursist vasakul, pöörake kursile { $heading }
atc-left = kursist vasakul, pöörake kursile { $heading }
atc-on-glidepath = glissaadil
atc-well-above = tunduvalt glissaadist kõrgemal
atc-slightly-above = veidi glissaadist kõrgemal
atc-slightly-below = veidi glissaadist madalamal
atc-below = glissaadist madalamal, korrigeerige vertikaalkiirust
atc-check-wheels = kontrollige, et telik on väljas
atc-continue-traffic = jätkake, liiklus rajal
atc-cleared-runway = { $wind }, maandumine rajale { $runway } lubatud

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = palun olukorrapilti
awacs-request-bogey-dope = bogey dope
awacs-request-support = palun hävitajate toetust
awacs-request-base = palun lähimat oma lennuvälja
awacs-divert = { $callsign }, { $station }, ümbersuunamine: { $mission }, kuidas kuulsite?
awacs-wilco = { $station }, { $callsign }, wilco, suundun ümber

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grupp suunal { $bearing }, { $miles } { $miles ->
        [one] miil
       *[other] miili
    }
awacs-low = madalal
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = vaenlane
awacs-hostile-helicopters = vaenlase kopterid
awacs-contacts = { $count } { $count ->
        [one] kontakt
       *[other] kontakti
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = olukorrapilt puhas
awacs-single = üksik { $group }
awacs-groups = { $count } { $count ->
        [one] grupp
       *[other] gruppi
    }
awacs-nearest = lähim { $group }
awacs-next = järgmine { $group }
awacs-third = kolmas { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = lähim oma lennuväli { $base }, suund { $bearing }, { $miles } { $miles ->
        [one] miil
       *[other] miili
    }
awacs-deck = lähim oma lennutekk { $base }, suund { $bearing }, { $miles } { $miles ->
        [one] miil
       *[other] miili
    }
awacs-no-field = eitav, ühtegi oma lennuvälja pole avatud
awacs-primary-destroyed = hea tulemus, põhieesmärk hävitatud
awacs-secondary-destroyed = hea tulemus, teisene eesmärk hävitatud
awacs-splash = selge, splash one
awacs-splash-clean = splash one, olukorrapilt puhas

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] { $aircraft }, üks lennuk
        [2] { $aircraft }, kaks lennukit
       *[other] { $aircraft }, { $count } lennukit
    }
awacs-scrambling-from = selge, häirestart baasist { $base }, { $miles } { $miles ->
        [one] miil
       *[other] miili
    } teist: { $fighters }
awacs-scrambling = selge, häirestart: { $fighters }
awacs-committing = selge, teie poole on teel, kaugus { $miles } { $miles ->
        [one] miil
       *[other] miili
    }: { $fighters }
awacs-en-route = abi on juba teel
awacs-unable = eitav, vabu hävitajaid pole

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles kuuldel, teata ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Uuele ringile, uuele ringile.
lso-wave-off-gear = Uuele ringile, uuele ringile. Telik.
lso-wave-off-foul-deck = Uuele ringile, uuele ringile. Tekk pole vaba.
lso-power = Võimsust.
lso-low = Oled madalal.
lso-high = Oled kõrgel.
lso-come-left = Tule vasakule.
lso-right-lineup = Paremale, telgjoonele.
lso-fast = Oled kiire.
lso-slow = Oled aeglane.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = HÄVITATUD
