## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Tårn
atc-station-ground = { $base } Ground
atc-station-approach = { $base } Indflyvning
atc-station-departure = { $base } Afgang
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = vind stille
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vind { $from } grader { $knots } knob
atc-wind-gusting = vind { $from } grader { $knots } knob, vindstød { $gust }
atc-visibility-good = sigtbarhed 10 kilometer eller mere
atc-visibility = sigtbarhed { $km } { $km ->
        [one] kilometer
       *[other] kilometer
    }
# $feet: cloud base.
atc-ceiling = skyhøjde { $feet }
atc-sky-clear = skyfrit
atc-field-ifr = pladsen er IFR
atc-field-vfr = pladsen er VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = nord
atc-northeast = nordøst
atc-east = øst
atc-southeast = sydøst
atc-south = syd
atc-southwest = sydvest
atc-west = vest
atc-northwest = nordvest

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Alle stationer, { $callsign }, radiotjek
atc-request-weather = { $station }, { $callsign }, anmoder om vejret
atc-request-approach = { $station }, { $callsign }, anmoder om indflyvning
atc-request-vectors = { $station }, { $callsign }, anmoder om vektorer
atc-ready-taxi = { $station }, { $callsign }, klar til taxi
atc-ready-pad = { $station }, { $callsign }, klar til afgang fra helipladsen
atc-ready-runway = { $station }, { $callsign }, klar til afgang, bane { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } sømil { $direction }, indflyvende
atc-inbound-land = { $station }, { $callsign }, { $miles } sømil { $direction }, indflyvende til landing
atc-straight-in = { $station }, { $callsign }, { $miles } sømil straight-in, understel nede
atc-initial = { $station }, { $callsign }, initial, bane { $runway }
atc-base = { $callsign }, base, understel nede
atc-runway-in-sight = { $callsign }, banen i sigte

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, du er på jorden, kald igen, når du er i luften
atc-radar-contact = { $callsign }, radarkontakt, fortsæt
atc-vectors = { $callsign }, radarkontakt, { $miles } sømil { $direction } for { $base }, flyv kurs { $heading }, meld ved { $report } sømil
atc-taxi = { $callsign }, taxi til bane { $runway }, { $wind }
atc-line-up = { $callsign }, bane { $runway }, line up og vent, trafik på finalen
atc-takeoff-pad = { $callsign }, { $wind }, klar til start
atc-takeoff = { $callsign }, { $wind }, bane { $runway }, klar til start
atc-frequency-change = { $callsign }, frekvensskift godkendt
atc-departed = { $callsign }, radarkontakt, stig efter flyveplanen, genoptag egen navigation
atc-closed-divert = { $callsign }, { $base } er lukket, omdiriger til { $divert }, kurs { $heading }, { $miles } sømil
atc-closed-no-divert = { $callsign }, { $base } er lukket, ingen alternativ plads, land efter eget skøn
atc-cleared-helipad = { $callsign }, klar til landing på helipladsen
atc-expect-gca = { $callsign }, radarkontakt, { $miles } sømil { $direction }, forvent GCA til bane { $runway }, flyv kurs { $heading }
atc-descend = synk til og hold 2000
atc-expect-overhead = { $callsign }, radarkontakt, { $miles } sømil { $direction }, forvent overhead til bane { $runway }, meld initial
atc-service-terminated = { $callsign }, radartjeneste ophørt
atc-break = { $callsign }, bane { $runway }, break ved banenumrene, meld base, understel nede
atc-break-number-two = { $callsign }, bane { $runway }, nummer to, break ved banenumrene, meld base, understel nede
atc-go-around-gear = { $callsign }, gå rundt, gå rundt, dit understel er oppe
atc-check-gear = { $callsign }, tjek understel nede
atc-missed-approach = { $callsign }, afbrudt indflyvning, flyv banekurs, stig til og hold 2000
atc-re-enter = { $callsign }, gå ind på initial igen
atc-continue = { $callsign }, fortsæt, trafik på banen
atc-cleared-land = { $callsign }, { $wind }, bane { $runway }, klar til landing
atc-go-around-traffic = { $callsign }, gå rundt, trafik på banen
atc-welcome = { $callsign }, velkommen hjem
atc-welcome-taxi = { $callsign }, velkommen hjem, taxi til parkering
atc-turn-right = { $callsign }, drej til højre, kurs { $heading }
atc-turn-left = { $callsign }, drej til venstre, kurs { $heading }
atc-established = { $callsign }, på kurs, { $miles } sømil fra sætningspunktet, hjulene bør være nede, begynd nedstigningen på glidebanen
atc-too-far = { $callsign }, for langt fra kursen, stig til og hold 2000
atc-decision-height = { $callsign }, ved beslutningshøjde, har du banen i sigte?
atc-too-low = { $callsign }, for lavt, stig straks

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] sømil
       *[other] sømil
    } fra sætningspunktet
atc-on-course = på kurs
atc-slightly-right = lidt til højre for kursen, drej kurs { $heading }
atc-right = til højre for kursen, drej kurs { $heading }
atc-slightly-left = lidt til venstre for kursen, drej kurs { $heading }
atc-left = til venstre for kursen, drej kurs { $heading }
atc-on-glidepath = på glidebanen
atc-well-above = højt over glidebanen
atc-slightly-above = lidt over glidebanen
atc-slightly-below = lidt under glidebanen
atc-below = under glidebanen, juster synkehastigheden
atc-check-wheels = tjek hjulene nede
atc-continue-traffic = fortsæt, trafik på banen
atc-cleared-runway = { $wind }, klar til landing bane { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = anmoder om luftbillede
awacs-request-bogey-dope = bogey dope
awacs-request-support = anmoder om jagerstøtte
awacs-request-base = anmoder om nærmeste venlige plads
awacs-divert = { $callsign }, { $station }, omdirigering: { $mission }, er det modtaget?
awacs-wilco = { $station }, { $callsign }, wilco, omdirigerer

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = gruppe pejling { $bearing }, { $miles } sømil
awacs-low = lavt
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = hostile
awacs-hostile-helicopters = hostile helikoptere
awacs-contacts = { $count } { $count ->
        [one] kontakt
       *[other] kontakter
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = en enkelt { $group }
awacs-groups = { $count } { $count ->
        [one] gruppe
       *[other] grupper
    }
awacs-nearest = nærmeste { $group }
awacs-next = næste { $group }
awacs-third = tredje { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = nærmeste venlige plads { $base }, pejling { $bearing }, { $miles } sømil
awacs-deck = nærmeste venlige dæk { $base }, pejling { $bearing }, { $miles } sømil
awacs-no-field = negativ, ingen venlig plads åben
awacs-primary-destroyed = god effekt, primært mål ødelagt
awacs-secondary-destroyed = god effekt, sekundært mål ødelagt
awacs-splash = modtaget, splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] en { $aircraft }
        [2] et par { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = modtaget, { $fighters } scrambler fra { $base }, { $miles } sømil fra dig
awacs-scrambling = modtaget, { $fighters } scrambler
awacs-committing = modtaget, { $fighters } på vej til dig, { $miles } sømil ude
awacs-en-route = hjælpen er allerede på vej
awacs-unable = negativ, ingen jagere til rådighed

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles kontakt, call the ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Understel.
lso-wave-off-foul-deck = Wave off, wave off. Dækket er ikke klar.
lso-power = Gas.
lso-low = Du er lav.
lso-high = Du er høj.
lso-come-left = Kom til venstre.
lso-right-lineup = Højre, ind på centerlinjen.
lso-fast = Du er hurtig.
lso-slow = Du er langsom.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = NEDKÆMPET
