## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = Túr { $base }
atc-station-ground = Talamh { $base }
atc-station-approach = Cóngar { $base }
atc-station-departure = Imeacht { $base }
atc-station-gca = GCA { $base }

## Wind, weather and directions (parts of other calls)

atc-wind-calm = gaoth chiúin
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = gaoth { $from } ag { $knots } kt
atc-wind-gusting = gaoth { $from } ag { $knots } kt, séideáin { $gust } kt
atc-visibility-good = infheictheacht 10 gciliméadar nó níos mó
atc-visibility = infheictheacht { $km } { $km ->
        [one] chiliméadar
        [two] chiliméadar
        [few] chiliméadar
        [many] gciliméadar
       *[other] ciliméadar
    }
# $feet: cloud base.
atc-ceiling = bun na scamall { $feet }
atc-sky-clear = spéir ghlan
atc-field-ifr = aerpháirc faoi IFR
atc-field-vfr = aerpháirc faoi VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = lastuaidh
atc-northeast = lastoir thuaidh
atc-east = lastoir
atc-southeast = lastoir theas
atc-south = laisteas
atc-southwest = laistiar theas
atc-west = laistiar
atc-northwest = laistiar thuaidh

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Stáisiún ar bith, { $callsign }, seiceáil raidió
atc-request-weather = { $station }, { $callsign }, iarraim an aimsir
atc-request-approach = { $station }, { $callsign }, iarraim cóngar
atc-request-vectors = { $station }, { $callsign }, iarraim veicteoirí
atc-ready-taxi = { $station }, { $callsign }, réidh le tacsaíl
atc-ready-pad = { $station }, { $callsign }, réidh le himeacht ón héileafort
atc-ready-runway = { $station }, { $callsign }, réidh le himeacht, rúidbhealach { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } { $direction }, ag teacht isteach
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } { $direction }, ag teacht isteach le tuirlingt
atc-straight-in = { $station }, { $callsign }, cóngar díreach, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    }, gear síos
atc-initial = { $station }, { $callsign }, ag an initial, rúidbhealach { $runway }
atc-base = { $callsign }, ar base, gear síos
atc-runway-in-sight = { $callsign }, rúidbhealach i radharc

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, tá tú ar an talamh, abair arís nuair a bheidh tú san aer
atc-radar-contact = { $callsign }, teagmháil radair, lean ort
atc-vectors = { $callsign }, teagmháil radair, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } { $direction } de { $base }, eitil cúrsa { $heading }, tuairiscigh ag { $report } { $report ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    }
atc-taxi = { $callsign }, tacsaigh chuig rúidbhealach { $runway }, { $wind }
atc-line-up = { $callsign }, rúidbhealach { $runway }, téigh i líne agus fan, trácht ar an gcóngar deiridh
atc-takeoff-pad = { $callsign }, { $wind }, cead éirí de thalamh agat
atc-takeoff = { $callsign }, { $wind }, rúidbhealach { $runway }, cead éirí de thalamh agat
atc-frequency-change = { $callsign }, cead agat minicíocht a athrú
atc-departed = { $callsign }, teagmháil radair, dreap de réir an phlean eitilte, lean do nascleanúint féin
atc-closed-divert = { $callsign }, tá { $base } dúnta, atreoraigh chuig { $divert }, cúrsa { $heading }, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    }
atc-closed-no-divert = { $callsign }, tá { $base } dúnta, níl aerpháirc mhalartach ann, tuirling de réir do bhreithiúnais féin
atc-cleared-helipad = { $callsign }, cead tuirlingthe agat ag an héileafort
atc-expect-gca = { $callsign }, teagmháil radair, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } { $direction }, bí ag súil le GCA rúidbhealach { $runway }, eitil cúrsa { $heading }
atc-descend = ísligh agus fan ag 2,000
atc-expect-overhead = { $callsign }, teagmháil radair, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } { $direction }, bí ag súil le cóngar os cionn rúidbhealach { $runway }, tuairiscigh ag an initial
atc-service-terminated = { $callsign }, deireadh leis an tseirbhís radair
atc-break = { $callsign }, rúidbhealach { $runway }, bris ag na huimhreacha, tuairiscigh ar base, gear síos
atc-break-number-two = { $callsign }, rúidbhealach { $runway }, uimhir a dó, bris ag na huimhreacha, tuairiscigh ar base, gear síos
atc-go-around-gear = { $callsign }, téigh timpeall, téigh timpeall, tá do ghear thuas
atc-check-gear = { $callsign }, deimhnigh go bhfuil an gear síos
atc-missed-approach = { $callsign }, cóngar teipthe, eitil cúrsa an rúidbhealaigh, dreap agus fan ag 2,000
atc-re-enter = { $callsign }, téigh isteach ag an initial arís
atc-continue = { $callsign }, lean ort, trácht ar an rúidbhealach
atc-cleared-land = { $callsign }, { $wind }, rúidbhealach { $runway }, cead tuirlingthe agat
atc-go-around-traffic = { $callsign }, téigh timpeall, trácht ar an rúidbhealach
atc-welcome = { $callsign }, fáilte abhaile
atc-welcome-taxi = { $callsign }, fáilte abhaile, tacsaigh chuig an ionad páirceála
atc-turn-right = { $callsign }, cas ar dheis, cúrsa { $heading }
atc-turn-left = { $callsign }, cas ar chlé, cúrsa { $heading }
atc-established = { $callsign }, ar an gcúrsa, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } ón tadhall, ba chóir an gear a bheith síos, tosaigh ag ísliú ar an gconair ghlidithe
atc-too-far = { $callsign }, rófhada ón gcúrsa, dreap agus fan ag 2,000
atc-decision-height = { $callsign }, ag an airde chinnidh, abair an bhfuil an rúidbhealach i radharc?
atc-too-low = { $callsign }, ró-íseal, dreap láithreach

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } ón tadhall
atc-on-course = ar an gcúrsa
atc-slightly-right = beagán ar dheis ón gcúrsa, cas ar chúrsa { $heading }
atc-right = ar dheis ón gcúrsa, cas ar chúrsa { $heading }
atc-slightly-left = beagán ar chlé ón gcúrsa, cas ar chúrsa { $heading }
atc-left = ar chlé ón gcúrsa, cas ar chúrsa { $heading }
atc-on-glidepath = ar an gconair ghlidithe
atc-well-above = i bhfad os cionn na conaire glidithe
atc-slightly-above = beagán os cionn na conaire glidithe
atc-slightly-below = beagán faoin gconair ghlidithe
atc-below = faoin gconair ghlidithe, ceartaigh an ráta ísliúcháin
atc-check-wheels = deimhnigh go bhfuil na rothaí síos
atc-continue-traffic = lean ort, trácht ar an rúidbhealach
atc-cleared-runway = { $wind }, cead tuirlingthe agat ar rúidbhealach { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = iarraim an pictiúr
awacs-request-bogey-dope = bogey dope
awacs-request-support = iarraim tacaíocht trodairí
awacs-request-base = iarraim an bunáit chairdiúil is gaire
awacs-divert = { $callsign }, { $station }, atreorú: { $mission }, ar thuig tú?
awacs-wilco = { $station }, { $callsign }, wilco, ag atreorú

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grúpa ar treo { $bearing }, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    }
awacs-low = íseal
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = naimhdeach
awacs-hostile-helicopters = héileacaptair naimhdeacha
awacs-contacts = { $count } { $count ->
        [one] theagmháil
        [two] theagmháil
        [few] theagmháil
        [many] dteagmháil
       *[other] teagmháil
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = pictiúr glan
awacs-single = ceann amháin: { $group }
awacs-groups = { $count } { $count ->
        [one] ghrúpa
        [two] ghrúpa
        [few] ghrúpa
        [many] ngrúpa
       *[other] grúpa
    }
awacs-nearest = an ceann is gaire: { $group }
awacs-next = an chéad cheann eile: { $group }
awacs-third = an tríú ceann: { $group }
awacs-bogey-dope = bogey dope
awacs-clean = glan
awacs-field = an bunáit chairdiúil is gaire: { $base }, treo { $bearing }, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    }
awacs-deck = an clár eitilte cairdiúil is gaire: { $base }, treo { $bearing }, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    }
awacs-no-field = diúltach, níl aon bhunáit chairdiúil ar oscailt
awacs-primary-destroyed = éifeacht mhaith, príomhsprioc scriosta
awacs-secondary-destroyed = éifeacht mhaith, sprioc thánaisteach scriosta
awacs-splash = tuigthe, splash one
awacs-splash-clean = splash one, pictiúr glan

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] { $aircraft } amháin
        [2] péire { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = tuigthe, { $fighters } ag éirí de thalamh ó { $base }, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } uait
awacs-scrambling = tuigthe, { $fighters } ag éirí de thalamh
awacs-committing = tuigthe, { $fighters } ag teacht chugat, { $miles } { $miles ->
        [one] mhíle
        [two] mhíle
        [few] mhíle
       *[other] míle
    } amach
awacs-en-route = tá cabhair ar an mbealach cheana
awacs-unable = diúltach, níl trodairí ar fáil

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles i dteagmháil, glaoigh an ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Tuigthe, ball.
lso-wave-off = Téigh timpeall, téigh timpeall.
lso-wave-off-gear = Téigh timpeall, téigh timpeall. Gear.
lso-wave-off-foul-deck = Téigh timpeall, téigh timpeall. Clár eitilte bactha.
lso-power = Cumhacht.
lso-low = Tá tú íseal.
lso-high = Tá tú ard.
lso-come-left = Tar ar chlé.
lso-right-lineup = Ar dheis chun an líne lár.
lso-fast = Tá tú róthapa.
lso-slow = Tá tú rómhall.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = SCRIOSTA
