## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } torni
atc-station-ground = { $base } rullaus
atc-station-approach = { $base } lähestyminen
atc-station-departure = { $base } lähtö
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = tyyntä
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = tuuli { $from } astetta, { $knots } { $knots ->
        [one] solmu
       *[other] solmua
    }
atc-wind-gusting = tuuli { $from } astetta, { $knots } { $knots ->
        [one] solmu
       *[other] solmua
    }, puuskissa { $gust }
atc-visibility-good = näkyvyys vähintään 10 kilometriä
atc-visibility = näkyvyys { $km } { $km ->
        [one] kilometri
       *[other] kilometriä
    }
# $feet: cloud base.
atc-ceiling = pilvikorkeus { $feet }
atc-sky-clear = taivas selkeä
atc-field-ifr = kenttä on IFR
atc-field-vfr = kenttä on VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = pohjoispuolella
atc-northeast = koillispuolella
atc-east = itäpuolella
atc-southeast = kaakkoispuolella
atc-south = eteläpuolella
atc-southwest = lounaispuolella
atc-west = länsipuolella
atc-northwest = luoteispuolella

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Kaikki asemat, { $callsign }, radiokoe
atc-request-weather = { $station }, { $callsign }, pyydän säätiedot
atc-request-approach = { $station }, { $callsign }, pyydän lähestymistä
atc-request-vectors = { $station }, { $callsign }, pyydän tutkavektoreita
atc-ready-taxi = { $station }, { $callsign }, valmis rullaukseen
atc-ready-pad = { $station }, { $callsign }, valmis lähtöön helikopteripaikalta
atc-ready-runway = { $station }, { $callsign }, valmis lähtöön, kiitotie { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    } { $direction }, saapumassa
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    } { $direction }, saapumassa laskuun
atc-straight-in = { $station }, { $callsign }, { $miles } mailin suora loppuosa, telineet alhaalla
atc-initial = { $station }, { $callsign }, initial, kiitotie { $runway }
atc-base = { $callsign }, perusosalla, telineet alhaalla
atc-runway-in-sight = { $callsign }, kiitotie näkyvissä

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, olette maassa, kutsukaa uudelleen ilmassa
atc-radar-contact = { $callsign }, tutkayhteys, jatkakaa
atc-vectors = { $callsign }, tutkayhteys, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    } tukikohdan { $base } { $direction }, lentäkää ohjaussuuntaan { $heading }, ilmoittakaa { $report } mailin kohdalla
atc-taxi = { $callsign }, rullatkaa kiitotielle { $runway }, { $wind }
atc-line-up = { $callsign }, kiitotie { $runway }, rullatkaa paikalle ja odottakaa, liikennettä loppuosalla
atc-takeoff-pad = { $callsign }, { $wind }, selvä lentoonlähtöön
atc-takeoff = { $callsign }, { $wind }, kiitotie { $runway }, selvä lentoonlähtöön
atc-frequency-change = { $callsign }, taajuudenvaihto hyväksytty
atc-departed = { $callsign }, tutkayhteys, nouskaa lentosuunnitelman mukaan, jatkakaa omalla suunnistuksella
atc-closed-divert = { $callsign }, { $base } on suljettu, siirtykää varakentälle { $divert }, ohjaussuunta { $heading }, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    }
atc-closed-no-divert = { $callsign }, { $base } on suljettu, varakenttää ei ole, laskeutukaa oman harkinnan mukaan
atc-cleared-helipad = { $callsign }, selvä laskuun helikopteripaikalle
atc-expect-gca = { $callsign }, tutkayhteys, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    } { $direction }, odottakaa GCA-lähestymistä kiitotielle { $runway }, lentäkää ohjaussuuntaan { $heading }
atc-descend = vajotkaa ja säilyttäkää 2000
atc-expect-overhead = { $callsign }, tutkayhteys, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    } { $direction }, odottakaa overhead-lähestymistä kiitotielle { $runway }, ilmoittakaa initial
atc-service-terminated = { $callsign }, tutkapalvelu päättyy
atc-break = { $callsign }, kiitotie { $runway }, kaartakaa numeroiden kohdalla, ilmoittakaa perusosalla, telineet alas
atc-break-number-two = { $callsign }, kiitotie { $runway }, numero kaksi, kaartakaa numeroiden kohdalla, ilmoittakaa perusosalla, telineet alas
atc-go-around-gear = { $callsign }, ylösveto, ylösveto, telineenne ovat ylhäällä
atc-check-gear = { $callsign }, varmistakaa telineet alhaalla
atc-missed-approach = { $callsign }, keskeytetty lähestyminen, lentäkää kiitotien suuntaan, nouskaa ja säilyttäkää 2000
atc-re-enter = { $callsign }, liittykää uudelleen initialille
atc-continue = { $callsign }, jatkakaa, liikennettä kiitotiellä
atc-cleared-land = { $callsign }, { $wind }, kiitotie { $runway }, selvä laskuun
atc-go-around-traffic = { $callsign }, ylösveto, liikennettä kiitotiellä
atc-welcome = { $callsign }, tervetuloa kotiin
atc-welcome-taxi = { $callsign }, tervetuloa kotiin, rullatkaa seisontapaikalle
atc-turn-right = { $callsign }, kaartakaa oikealle, ohjaussuunta { $heading }
atc-turn-left = { $callsign }, kaartakaa vasemmalle, ohjaussuunta { $heading }
atc-established = { $callsign }, suunnassa, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    } kosketuskohtaan, telineiden tulisi olla alhaalla, aloittakaa vajoaminen liukupolulla
atc-too-far = { $callsign }, liian kaukana suunnasta, nouskaa ja säilyttäkää 2000
atc-decision-height = { $callsign }, ratkaisukorkeudessa, onko kiitotie näkyvissä?
atc-too-low = { $callsign }, liian matalalla, nouskaa välittömästi

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] maili
       *[other] mailia
    } kosketuskohtaan
atc-on-course = suunnassa
atc-slightly-right = hieman suunnasta oikealla, kaartakaa suuntaan { $heading }
atc-right = suunnasta oikealla, kaartakaa suuntaan { $heading }
atc-slightly-left = hieman suunnasta vasemmalla, kaartakaa suuntaan { $heading }
atc-left = suunnasta vasemmalla, kaartakaa suuntaan { $heading }
atc-on-glidepath = liukupolulla
atc-well-above = selvästi liukupolun yläpuolella
atc-slightly-above = hieman liukupolun yläpuolella
atc-slightly-below = hieman liukupolun alapuolella
atc-below = liukupolun alapuolella, korjatkaa vajoamisnopeutta
atc-check-wheels = tarkistakaa telineet alhaalla
atc-continue-traffic = jatkakaa, liikennettä kiitotiellä
atc-cleared-runway = { $wind }, selvä laskuun kiitotielle { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = pyydän tilannekuvaa
awacs-request-bogey-dope = bogey dope
awacs-request-support = pyydän hävittäjätukea
awacs-request-base = pyydän lähintä omaa kenttää
awacs-divert = { $callsign }, { $station }, uudelleenohjaus: { $mission }, kuitatkaa
awacs-wilco = { $station }, { $callsign }, wilco, siirryn uuteen tehtävään

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = ryhmä suunnassa { $bearing }, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    }
awacs-low = matalalla
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = vihollinen
awacs-hostile-helicopters = vihollisen helikoptereita
awacs-contacts = { $count } { $count ->
        [one] kontakti
       *[other] kontaktia
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = tilannekuva puhdas
awacs-single = yksi { $group }
awacs-groups = { $count } { $count ->
        [one] ryhmä
       *[other] ryhmää
    }
awacs-nearest = lähin { $group }
awacs-next = seuraava { $group }
awacs-third = kolmas { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = lähin oma kenttä { $base }, suunta { $bearing }, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    }
awacs-deck = lähin oma lentokansi { $base }, suunta { $bearing }, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    }
awacs-no-field = kielteinen, yhtään omaa kenttää ei ole auki
awacs-primary-destroyed = hyvä vaikutus, päätavoite tuhottu
awacs-secondary-destroyed = hyvä vaikutus, sivutavoite tuhottu
awacs-splash = kuitti, splash one
awacs-splash-clean = splash one, tilannekuva puhdas

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] { $aircraft }, yksi kone
        [2] { $aircraft }, kaksi konetta
       *[other] { $aircraft }, { $count } konetta
    }
awacs-scrambling-from = kuitti, hälytyslähtö tukikohdasta { $base }, { $miles } { $miles ->
        [one] maili
       *[other] mailia
    } teistä: { $fighters }
awacs-scrambling = kuitti, hälytyslähtö: { $fighters }
awacs-committing = kuitti, teitä kohti tulossa, etäisyys { $miles } { $miles ->
        [one] maili
       *[other] mailia
    }: { $fighters }
awacs-en-route = apu on jo matkalla
awacs-unable = kielteinen, hävittäjiä ei ole käytettävissä

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles kuulolla, ilmoita ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Ylösveto, ylösveto.
lso-wave-off-gear = Ylösveto, ylösveto. Telineet.
lso-wave-off-foul-deck = Ylösveto, ylösveto. Kansi ei ole selvä.
lso-power = Tehoa.
lso-low = Olet matalalla.
lso-high = Olet korkealla.
lso-come-left = Korjaa vasemmalle.
lso-right-lineup = Oikealle, keskilinjalle.
lso-fast = Olet nopea.
lso-slow = Olet hidas.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = TUHOTTU
