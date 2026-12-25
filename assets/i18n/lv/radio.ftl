## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Tornis
atc-station-ground = { $base } Zeme
atc-station-approach = { $base } Tuvošanās
atc-station-departure = { $base } Izlidošana
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = bezvējš
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vējš { $from }, { $knots } { $knots ->
        [zero] mezglu
        [one] mezgls
       *[other] mezgli
    }
atc-wind-gusting = vējš { $from }, { $knots } { $knots ->
        [zero] mezglu
        [one] mezgls
       *[other] mezgli
    }, brāzmās līdz { $gust }
atc-visibility-good = redzamība 10 kilometri vai vairāk
atc-visibility = redzamība { $km } { $km ->
        [zero] kilometru
        [one] kilometrs
       *[other] kilometri
    }
# $feet: cloud base.
atc-ceiling = mākoņu apakšējā robeža { $feet } pēdas
atc-sky-clear = skaidra debess
atc-field-ifr = lidlaukā IFR apstākļi
atc-field-vfr = lidlaukā VFR apstākļi
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = uz ziemeļiem
atc-northeast = uz ziemeļaustrumiem
atc-east = uz austrumiem
atc-southeast = uz dienvidaustrumiem
atc-south = uz dienvidiem
atc-southwest = uz dienvidrietumiem
atc-west = uz rietumiem
atc-northwest = uz ziemeļrietumiem

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Jebkura stacija, { $callsign }, sakaru pārbaude
atc-request-weather = { $station }, { $callsign }, pieprasu laikapstākļus
atc-request-approach = { $station }, { $callsign }, pieprasu pieeju
atc-request-vectors = { $station }, { $callsign }, pieprasu vektorus
atc-ready-taxi = { $station }, { $callsign }, gatavs manevrēšanai
atc-ready-pad = { $station }, { $callsign }, gatavs izlidošanai no laukuma
atc-ready-runway = { $station }, { $callsign }, gatavs izlidošanai, skrejceļš { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    } { $direction }, tuvojos
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    } { $direction }, tuvojos nosēšanai
atc-straight-in = { $station }, { $callsign }, taisna pieeja, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    }, šasija izlaista
atc-initial = { $station }, { $callsign }, sākumpunkts, skrejceļš { $runway }
atc-base = { $callsign }, bāzes posms, šasija izlaista
atc-runway-in-sight = { $callsign }, redzu skrejceļu

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, jūs esat uz zemes, atkārtojiet pēc pacelšanās
atc-radar-contact = { $callsign }, radara kontakts, turpiniet
atc-vectors = { $callsign }, radara kontakts, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    } { $direction } no bāzes { $base }, kurss { $heading }, ziņojiet { $report } { $report ->
        [one] jūdzes
       *[other] jūdžu
    } attālumā
atc-taxi = { $callsign }, manevrējiet uz skrejceļu { $runway }, { $wind }
atc-line-up = { $callsign }, skrejceļš { $runway }, ieņemiet starta pozīciju un gaidiet, satiksme uz pēdējās taisnes
atc-takeoff-pad = { $callsign }, { $wind }, pacelšanās atļauta
atc-takeoff = { $callsign }, { $wind }, skrejceļš { $runway }, pacelšanās atļauta
atc-frequency-change = { $callsign }, frekvences maiņa atļauta
atc-departed = { $callsign }, radara kontakts, uzņemiet augstumu pēc lidojuma plāna, turpiniet patstāvīgu navigāciju
atc-closed-divert = { $callsign }, bāze { $base } slēgta, rezerves lidlauks: { $divert }, kurss { $heading }, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    }
atc-closed-no-divert = { $callsign }, bāze { $base } slēgta, rezerves lidlauka nav, nosēdieties pēc saviem ieskatiem
atc-cleared-helipad = { $callsign }, atļauta nosēšanās helikopteru laukumā
atc-expect-gca = { $callsign }, radara kontakts, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    } { $direction }, gaidiet GCA pieeju, skrejceļš { $runway }, kurss { $heading }
atc-descend = nolaidieties un saglabājiet 2000
atc-expect-overhead = { $callsign }, radara kontakts, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    } { $direction }, gaidiet pieeju virs lidlauka, skrejceļš { $runway }, ziņojiet sākumpunktu
atc-service-terminated = { $callsign }, radara apkalpošana pārtraukta
atc-break = { $callsign }, skrejceļš { $runway }, break virs skrejceļa numuriem, ziņojiet bāzes posmu, šasija izlaista
atc-break-number-two = { $callsign }, skrejceļš { $runway }, esat otrais, break virs skrejceļa numuriem, ziņojiet bāzes posmu, šasija izlaista
atc-go-around-gear = { $callsign }, otrā aplī, otrā aplī, šasija nav izlaista
atc-check-gear = { $callsign }, pārbaudiet, vai šasija izlaista
atc-missed-approach = { $callsign }, pārtraukta pieeja, lidojiet skrejceļa kursā, uzņemiet un saglabājiet 2000
atc-re-enter = { $callsign }, atgriezieties sākumpunktā
atc-continue = { $callsign }, turpiniet, satiksme uz skrejceļa
atc-cleared-land = { $callsign }, { $wind }, skrejceļš { $runway }, nosēšanās atļauta
atc-go-around-traffic = { $callsign }, otrā aplī, satiksme uz skrejceļa
atc-welcome = { $callsign }, laipni lūdzam mājās
atc-welcome-taxi = { $callsign }, laipni lūdzam mājās, manevrējiet uz stāvvietu
atc-turn-right = { $callsign }, pagriezieties pa labi, kurss { $heading }
atc-turn-left = { $callsign }, pagriezieties pa kreisi, kurss { $heading }
atc-established = { $callsign }, esat uz kursa, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    } līdz pieskārienam, šasijai jābūt izlaistai, sasniedzot glisādi, sāciet nolaišanos
atc-too-far = { $callsign }, pārāk tālu no kursa, uzņemiet un saglabājiet 2000
atc-decision-height = { $callsign }, lēmuma augstums, vai redzat skrejceļu?
atc-too-low = { $callsign }, par zemu, nekavējoties uzņemiet augstumu

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    } līdz pieskārienam
atc-on-course = uz kursa
atc-slightly-right = nedaudz pa labi no kursa, pagriezieties uz kursu { $heading }
atc-right = pa labi no kursa, pagriezieties uz kursu { $heading }
atc-slightly-left = nedaudz pa kreisi no kursa, pagriezieties uz kursu { $heading }
atc-left = pa kreisi no kursa, pagriezieties uz kursu { $heading }
atc-on-glidepath = uz glisādes
atc-well-above = krietni virs glisādes
atc-slightly-above = nedaudz virs glisādes
atc-slightly-below = nedaudz zem glisādes
atc-below = zem glisādes, koriģējiet nolaišanās ātrumu
atc-check-wheels = pārbaudiet, vai šasija izlaista
atc-continue-traffic = turpiniet, satiksme uz skrejceļa
atc-cleared-runway = { $wind }, nosēšanās atļauta, skrejceļš { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = pieprasu situāciju
awacs-request-bogey-dope = bogey dope
awacs-request-support = pieprasu iznīcinātāju atbalstu
awacs-request-base = pieprasu tuvāko draudzīgo lidlauku
awacs-divert = { $callsign }, { $station }, pārvirzīšana: { $mission }, vai sapratāt?
awacs-wilco = { $station }, { $callsign }, wilco, pārvirzos

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grupa, azimuts { $bearing }, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    }
awacs-low = zemu
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = ienaidnieks
awacs-hostile-helicopters = ienaidnieka helikopteri
awacs-contacts = { $count } { $count ->
        [zero] kontaktu
        [one] kontakts
       *[other] kontakti
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = gaisa telpa tīra
awacs-single = viena { $group }
awacs-groups = { $count } { $count ->
        [zero] grupu
        [one] grupa
       *[other] grupas
    }
awacs-nearest = tuvākā { $group }
awacs-next = nākamā { $group }
awacs-third = trešā { $group }
awacs-bogey-dope = bogey dope
awacs-clean = tīrs
awacs-field = tuvākais draudzīgais lidlauks: { $base }, azimuts { $bearing }, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    }
awacs-deck = tuvākais draudzīgais klājs: { $base }, azimuts { $bearing }, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    }
awacs-no-field = negatīvi, neviens draudzīgs lidlauks nav atvērts
awacs-primary-destroyed = labs efekts, galvenais mērķis iznīcināts
awacs-secondary-destroyed = labs efekts, papildu mērķis iznīcināts
awacs-splash = sapratu, splash one
awacs-splash-clean = splash one, gaisa telpa tīra

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] viens { $aircraft }
        [2] pāris { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = sapratu, no bāzes { $base } paceļas { $fighters }, { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    } no jums
awacs-scrambling = sapratu, paceļas { $fighters }
awacs-committing = sapratu, pie jums dodas { $fighters }, attālums { $miles } { $miles ->
        [zero] jūdžu
        [one] jūdze
       *[other] jūdzes
    }
awacs-en-route = palīdzība jau ir ceļā
awacs-unable = negatīvi, brīvu iznīcinātāju nav

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles klausās, ziņojiet ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Otrā aplī, otrā aplī.
lso-wave-off-gear = Otrā aplī, otrā aplī. Šasija.
lso-wave-off-foul-deck = Otrā aplī, otrā aplī. Klājs aizņemts.
lso-power = Gāzi.
lso-low = Par zemu.
lso-high = Par augstu.
lso-come-left = Pa kreisi.
lso-right-lineup = Pa labi, uz ass līniju.
lso-fast = Par ātru.
lso-slow = Par lēnu.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = IZNĪCINĀTS
