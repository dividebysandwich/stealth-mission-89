## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Bokštas
atc-station-ground = { $base } Žemė
atc-station-approach = { $base } Artėjimas
atc-station-departure = { $base } Išvykimas
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = vėjo nėra
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vėjas { $from }, { $knots } { $knots ->
        [one] mazgas
        [few] mazgai
        [many] mazgo
       *[other] mazgų
    }
atc-wind-gusting = vėjas { $from }, { $knots } { $knots ->
        [one] mazgas
        [few] mazgai
        [many] mazgo
       *[other] mazgų
    }, gūsiai iki { $gust }
atc-visibility-good = matomumas 10 kilometrų ar daugiau
atc-visibility = matomumas { $km } { $km ->
        [one] kilometras
        [few] kilometrai
        [many] kilometro
       *[other] kilometrų
    }
# $feet: cloud base.
atc-ceiling = debesų apatinė riba { $feet } pėdų
atc-sky-clear = dangus giedras
atc-field-ifr = aerodrome IFR sąlygos
atc-field-vfr = aerodrome VFR sąlygos
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = į šiaurę
atc-northeast = į šiaurės rytus
atc-east = į rytus
atc-southeast = į pietryčius
atc-south = į pietus
atc-southwest = į pietvakarius
atc-west = į vakarus
atc-northwest = į šiaurės vakarus

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Bet kuri stotis, { $callsign }, ryšio patikrinimas
atc-request-weather = { $station }, { $callsign }, prašau orų
atc-request-approach = { $station }, { $callsign }, prašau artėjimo
atc-request-vectors = { $station }, { $callsign }, prašau vektorių
atc-ready-taxi = { $station }, { $callsign }, pasiruošęs riedėti
atc-ready-pad = { $station }, { $callsign }, pasiruošęs kilti iš aikštelės
atc-ready-runway = { $station }, { $callsign }, pasiruošęs kilti, takas { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    } { $direction }, artėju
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    } { $direction }, artėju tūpti
atc-straight-in = { $station }, { $callsign }, tiesioginis artėjimas, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    }, važiuoklė išleista
atc-initial = { $station }, { $callsign }, pradinis taškas, takas { $runway }
atc-base = { $callsign }, bazinė atkarpa, važiuoklė išleista
atc-runway-in-sight = { $callsign }, matau taką

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, esate ant žemės, pakartokite pakilę
atc-radar-contact = { $callsign }, radaro kontaktas, tęskite
atc-vectors = { $callsign }, radaro kontaktas, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    } { $direction } nuo bazės { $base }, kursas { $heading }, praneškite, kai liks { $report } { $report ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    }
atc-taxi = { $callsign }, riedėkite į taką { $runway }, { $wind }
atc-line-up = { $callsign }, takas { $runway }, išriedėkite į taką ir laukite, orlaivis galinėje tiesiojoje
atc-takeoff-pad = { $callsign }, { $wind }, leidžiama kilti
atc-takeoff = { $callsign }, { $wind }, takas { $runway }, leidžiama kilti
atc-frequency-change = { $callsign }, leidžiama keisti dažnį
atc-departed = { $callsign }, radaro kontaktas, kilkite pagal skrydžio planą, toliau naviguokite savarankiškai
atc-closed-divert = { $callsign }, bazė { $base } uždaryta, atsarginis aerodromas: { $divert }, kursas { $heading }, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    }
atc-closed-no-divert = { $callsign }, bazė { $base } uždaryta, atsarginio aerodromo nėra, tūpkite savo nuožiūra
atc-cleared-helipad = { $callsign }, leidžiama tūpti sraigtasparnių aikštelėje
atc-expect-gca = { $callsign }, radaro kontaktas, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    } { $direction }, laukite GCA artėjimo, takas { $runway }, kursas { $heading }
atc-descend = leiskitės ir išlaikykite 2 000
atc-expect-overhead = { $callsign }, radaro kontaktas, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    } { $direction }, laukite artėjimo virš aerodromo, takas { $runway }, praneškite pradinį tašką
atc-service-terminated = { $callsign }, radaro aptarnavimas baigtas
atc-break = { $callsign }, takas { $runway }, break ties tako numeriais, praneškite bazinę atkarpą, važiuoklė išleista
atc-break-number-two = { $callsign }, takas { $runway }, esate antras, break ties tako numeriais, praneškite bazinę atkarpą, važiuoklė išleista
atc-go-around-gear = { $callsign }, į antrą ratą, į antrą ratą, jūsų važiuoklė neišleista
atc-check-gear = { $callsign }, patikrinkite, ar išleista važiuoklė
atc-missed-approach = { $callsign }, nutrauktas artėjimas, skriskite tako kursu, kilkite ir išlaikykite 2 000
atc-re-enter = { $callsign }, grįžkite į pradinį tašką
atc-continue = { $callsign }, tęskite, ant tako eismas
atc-cleared-land = { $callsign }, { $wind }, takas { $runway }, leidžiama tūpti
atc-go-around-traffic = { $callsign }, į antrą ratą, ant tako eismas
atc-welcome = { $callsign }, sveiki sugrįžę
atc-welcome-taxi = { $callsign }, sveiki sugrįžę, riedėkite į stovėjimo vietą
atc-turn-right = { $callsign }, sukite dešinėn, kursas { $heading }
atc-turn-left = { $callsign }, sukite kairėn, kursas { $heading }
atc-established = { $callsign }, esate kurse, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    } iki žemės palietimo, važiuoklė turi būti išleista, pasiekę glisadą pradėkite leistis
atc-too-far = { $callsign }, per toli nuo kurso, kilkite ir išlaikykite 2 000
atc-decision-height = { $callsign }, sprendimo aukštis, ar matote taką?
atc-too-low = { $callsign }, per žemai, nedelsdami kilkite

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    } iki žemės palietimo
atc-on-course = kurse
atc-slightly-right = šiek tiek dešiniau kurso, sukite kursu { $heading }
atc-right = dešiniau kurso, sukite kursu { $heading }
atc-slightly-left = šiek tiek kairiau kurso, sukite kursu { $heading }
atc-left = kairiau kurso, sukite kursu { $heading }
atc-on-glidepath = glisadoje
atc-well-above = gerokai virš glisados
atc-slightly-above = šiek tiek virš glisados
atc-slightly-below = šiek tiek žemiau glisados
atc-below = žemiau glisados, koreguokite žemėjimo greitį
atc-check-wheels = patikrinkite, ar išleista važiuoklė
atc-continue-traffic = tęskite, ant tako eismas
atc-cleared-runway = { $wind }, leidžiama tūpti, takas { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = prašau situacijos
awacs-request-bogey-dope = bogey dope
awacs-request-support = prašau naikintuvų paramos
awacs-request-base = prašau artimiausio draugiško aerodromo
awacs-divert = { $callsign }, { $station }, nukreipimas: { $mission }, ar supratote?
awacs-wilco = { $station }, { $callsign }, wilco, keičiu kursą

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grupė azimutu { $bearing }, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    }
awacs-low = žemai
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = priešas
awacs-hostile-helicopters = priešo sraigtasparniai
awacs-contacts = { $count } { $count ->
        [one] kontaktas
        [few] kontaktai
        [many] kontakto
       *[other] kontaktų
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = oro erdvė švari
awacs-single = viena { $group }
awacs-groups = { $count } { $count ->
        [one] grupė
        [few] grupės
        [many] grupės
       *[other] grupių
    }
awacs-nearest = artimiausia { $group }
awacs-next = kita { $group }
awacs-third = trečia { $group }
awacs-bogey-dope = bogey dope
awacs-clean = švaru
awacs-field = artimiausias draugiškas aerodromas: { $base }, azimutas { $bearing }, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    }
awacs-deck = artimiausias draugiškas denis: { $base }, azimutas { $bearing }, { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    }
awacs-no-field = neigiamai, atvirų draugiškų aerodromų nėra
awacs-primary-destroyed = geras poveikis, pagrindinis taikinys sunaikintas
awacs-secondary-destroyed = geras poveikis, antrinis taikinys sunaikintas
awacs-splash = supratau, splash one
awacs-splash-clean = splash one, oro erdvė švari

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] vienas { $aircraft }
        [2] pora { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = supratau, kyla { $fighters } iš bazės { $base }, iki jūsų { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    }
awacs-scrambling = supratau, kyla { $fighters }
awacs-committing = supratau, pas jus skrenda { $fighters }, atstumas { $miles } { $miles ->
        [one] mylia
        [few] mylios
        [many] mylios
       *[other] mylių
    }
awacs-en-route = pagalba jau pakeliui
awacs-unable = neigiamai, laisvų naikintuvų nėra

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles girdi, praneškite ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Į antrą ratą, į antrą ratą.
lso-wave-off-gear = Į antrą ratą, į antrą ratą. Važiuoklė.
lso-wave-off-foul-deck = Į antrą ratą, į antrą ratą. Denis užimtas.
lso-power = Traukos.
lso-low = Per žemai.
lso-high = Per aukštai.
lso-come-left = Kairiau.
lso-right-lineup = Dešiniau, į ašį.
lso-fast = Per greitai.
lso-slow = Per lėtai.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = SUNAIKINTA
