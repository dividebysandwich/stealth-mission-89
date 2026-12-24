## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Tower
atc-station-ground = { $base } Ground
atc-station-approach = { $base } Approach
atc-station-departure = { $base } Departure
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = riħ kalma
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = riħ { $from } b'{ $knots }
atc-wind-gusting = riħ { $from } b'{ $knots }, buffi ta' { $gust }
atc-visibility-good = viżibilità 10 kilometri jew aktar
atc-visibility = viżibilità { $km ->
        [one] { $km } kilometru
        [two] { $km } kilometri
        [few] { $km } kilometri
        [many] { $km }-il kilometru
       *[other] { $km } kilometru
    }
# $feet: cloud base.
atc-ceiling = bażi tas-sħab { $feet }
atc-sky-clear = sema ċar
atc-field-ifr = l-ajrudrom huwa IFR
atc-field-vfr = l-ajrudrom huwa VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = fit-tramuntana
atc-northeast = fil-grigal
atc-east = fil-lvant
atc-southeast = fix-xlokk
atc-south = fin-nofsinhar
atc-southwest = fil-lbiċ
atc-west = fil-punent
atc-northwest = fil-majjistral

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Kull stazzjon, { $callsign }, radio check
atc-request-weather = { $station }, { $callsign }, nitlob it-temp
atc-request-approach = { $station }, { $callsign }, nitlob l-avviċinament
atc-request-vectors = { $station }, { $callsign }, nitlob vectors
atc-ready-taxi = { $station }, { $callsign }, lest għat-taxi
atc-ready-pad = { $station }, { $callsign }, lest biex nitlaq mill-helipad
atc-ready-runway = { $station }, { $callsign }, lest biex nitlaq, runway { $runway }
atc-inbound = { $station }, { $callsign }, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } { $direction }, dieħel
atc-inbound-land = { $station }, { $callsign }, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } { $direction }, dieħel biex ninżel
atc-straight-in = { $station }, { $callsign }, straight-in minn { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    }, il-gear 'l isfel
atc-initial = { $station }, { $callsign }, initial, runway { $runway }
atc-base = { $callsign }, base, il-gear 'l isfel
atc-runway-in-sight = { $callsign }, nara r-runway

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, inti fl-art, erġa' sejjaħ meta tkun fl-ajru
atc-radar-contact = { $callsign }, radar contact, kompli
atc-vectors = { $callsign }, radar contact, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } { $direction } ta' { $base }, tir heading { $heading }, irrapporta f'{ $report ->
        [one] { $report } mil
        [two] { $report } mili
        [few] { $report } mili
        [many] { $report }-il mil
       *[other] { $report } mil
    }
atc-taxi = { $callsign }, ħu t-taxi sar-runway { $runway }, { $wind }
atc-line-up = { $callsign }, runway { $runway }, idħol fuq ir-runway u stenna, traffiku fuq final
atc-takeoff-pad = { $callsign }, { $wind }, awtorizzat għat-tlugħ
atc-takeoff = { $callsign }, { $wind }, runway { $runway }, awtorizzat għat-tlugħ
atc-frequency-change = { $callsign }, bidla ta' frekwenza approvata
atc-departed = { $callsign }, radar contact, itla' skont il-pjan tat-titjira, kompli bin-navigazzjoni tiegħek
atc-closed-divert = { $callsign }, l-ajrudrom ta' { $base } magħluq, devja lejn { $divert }, heading { $heading }, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    }
atc-closed-no-divert = { $callsign }, l-ajrudrom ta' { $base } magħluq, m'hemmx ajrudrom alternattiv, inżel skont il-ġudizzju tiegħek
atc-cleared-helipad = { $callsign }, awtorizzat tinżel fuq il-helipad
atc-expect-gca = { $callsign }, radar contact, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } { $direction }, stenna GCA runway { $runway }, tir heading { $heading }
atc-descend = inżel u żomm 2,000
atc-expect-overhead = { $callsign }, radar contact, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } { $direction }, stenna overhead runway { $runway }, irrapporta initial
atc-service-terminated = { $callsign }, is-servizz tar-radar intemm
atc-break = { $callsign }, runway { $runway }, break fuq in-numri, irrapporta base, il-gear 'l isfel
atc-break-number-two = { $callsign }, runway { $runway }, numru tnejn, break fuq in-numri, irrapporta base, il-gear 'l isfel
atc-go-around-gear = { $callsign }, go around, go around, il-gear għadu 'l fuq
atc-check-gear = { $callsign }, iċċekkja li l-gear 'l isfel
atc-missed-approach = { $callsign }, missed approach, tir fuq il-heading tar-runway, itla' u żomm 2,000
atc-re-enter = { $callsign }, erġa' idħol fl-initial
atc-continue = { $callsign }, kompli, hemm traffiku fuq ir-runway
atc-cleared-land = { $callsign }, { $wind }, runway { $runway }, awtorizzat tinżel
atc-go-around-traffic = { $callsign }, go around, hemm traffiku fuq ir-runway
atc-welcome = { $callsign }, merħba lura
atc-welcome-taxi = { $callsign }, merħba lura, ħu t-taxi lejn il-parkeġġ
atc-turn-right = { $callsign }, dur lejn il-lemin, heading { $heading }
atc-turn-left = { $callsign }, dur lejn ix-xellug, heading { $heading }
atc-established = { $callsign }, fuq il-course, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } mit-touchdown, ir-roti għandhom ikunu 'l isfel, ibda nieżel fuq il-glidepath
atc-too-far = { $callsign }, wisq barra mill-course, itla' u żomm 2,000
atc-decision-height = { $callsign }, fid-decision height, qed tara r-runway?
atc-too-low = { $callsign }, baxx wisq, itla' minnufih

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } mit-touchdown
atc-on-course = fuq il-course
atc-slightly-right = ftit lejn il-lemin tal-course, dur għal heading { $heading }
atc-right = lejn il-lemin tal-course, dur għal heading { $heading }
atc-slightly-left = ftit lejn ix-xellug tal-course, dur għal heading { $heading }
atc-left = lejn ix-xellug tal-course, dur għal heading { $heading }
atc-on-glidepath = fuq il-glidepath
atc-well-above = ħafna 'l fuq mill-glidepath
atc-slightly-above = ftit 'il fuq mill-glidepath
atc-slightly-below = ftit taħt il-glidepath
atc-below = taħt il-glidepath, irranġa r-rata tal-inżul
atc-check-wheels = iċċekkja li r-roti 'l isfel
atc-continue-traffic = kompli, hemm traffiku fuq ir-runway
atc-cleared-runway = { $wind }, awtorizzat tinżel fuq runway { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = nitlob l-istampa
awacs-request-bogey-dope = bogey dope
awacs-request-support = nitlob appoġġ tal-fighters
awacs-request-base = nitlob l-eqreb bażi ħabiba
awacs-divert = { $callsign }, { $station }, devjazzjoni: { $mission }, ikkonferma li rċevejt
awacs-wilco = { $station }, { $callsign }, wilco, qed niddevja

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grupp bearing { $bearing }, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    }
awacs-low = baxx
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = hostile
awacs-hostile-helicopters = ħelikopters hostile
awacs-contacts = { $count ->
        [one] { $count } kuntatt
        [two] { $count } kuntatti
        [few] { $count } kuntatti
        [many] { $count }-il kuntatt
       *[other] { $count } kuntatt
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = wieħed biss, { $group }
awacs-groups = { $count ->
        [one] { $count } grupp
        [two] { $count } gruppi
        [few] { $count } gruppi
        [many] { $count }-il grupp
       *[other] { $count } grupp
    }
awacs-nearest = l-eqreb { $group }
awacs-next = li jmiss, { $group }
awacs-third = it-tielet { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = l-eqreb bażi ħabiba { $base }, bearing { $bearing }, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    }
awacs-deck = l-eqreb deck ħabib { $base }, bearing { $bearing }, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    }
awacs-no-field = negattiv, l-ebda bażi ħabiba miftuħa
awacs-primary-destroyed = effett tajjeb, il-mira primarja meqruda
awacs-secondary-destroyed = effett tajjeb, il-mira sekondarja meqruda
awacs-splash = irċevut, splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] { $aircraft } wieħed
        [2] par { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = irċevut, scramble ta' { $fighters } minn { $base }, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } 'il bogħod minnek
awacs-scrambling = irċevut, scramble ta' { $fighters }
awacs-committing = irċevut, qed nibagħtulek { $fighters }, { $miles ->
        [one] { $miles } mil
        [two] { $miles } mili
        [few] { $miles } mili
        [many] { $miles }-il mil
       *[other] { $miles } mil
    } 'il bogħod
awacs-en-route = l-għajnuna diġà fi triqitha
awacs-unable = negattiv, m'hemmx fighters disponibbli

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles contact, irrapporta l-ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Il-gear.
lso-wave-off-foul-deck = Wave off, wave off. Id-deck mhux ħieles.
lso-power = Power.
lso-low = Int baxx.
lso-high = Int għoli.
lso-come-left = Ejja lejn ix-xellug.
lso-right-lineup = Lemin għal-lineup.
lso-fast = Int mgħaġġel wisq.
lso-slow = Int bil-mod wisq.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = MEQRUD
