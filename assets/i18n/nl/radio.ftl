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

atc-wind-calm = windstil
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = wind { $from } graden, { $knots } knopen
atc-wind-gusting = wind { $from } graden, { $knots } knopen, windstoten { $gust }
atc-visibility-good = zicht 10 kilometer of meer
atc-visibility = zicht { $km } kilometer
# $feet: cloud base.
atc-ceiling = wolkenbasis { $feet }
atc-sky-clear = onbewolkt
atc-field-ifr = veld is IFR
atc-field-vfr = veld is VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = ten noorden
atc-northeast = ten noordoosten
atc-east = ten oosten
atc-southeast = ten zuidoosten
atc-south = ten zuiden
atc-southwest = ten zuidwesten
atc-west = ten westen
atc-northwest = ten noordwesten

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Alle stations, { $callsign }, radiocheck
atc-request-weather = { $station }, { $callsign }, verzoek weerbericht
atc-request-approach = { $station }, { $callsign }, verzoek nadering
atc-request-vectors = { $station }, { $callsign }, verzoek vectoren
atc-ready-taxi = { $station }, { $callsign }, gereed om te taxiën
atc-ready-pad = { $station }, { $callsign }, gereed voor vertrek vanaf het platform
atc-ready-runway = { $station }, { $callsign }, gereed voor vertrek, baan { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } mijl { $direction }, inbound
atc-inbound-land = { $station }, { $callsign }, { $miles } mijl { $direction }, inbound voor landing
atc-straight-in = { $station }, { $callsign }, { $miles } mijl straight-in, landingsgestel uit
atc-initial = { $station }, { $callsign }, initial, baan { $runway }
atc-base = { $callsign }, base, landingsgestel uit
atc-runway-in-sight = { $callsign }, baan in zicht

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, je staat aan de grond, meld je opnieuw als je in de lucht bent
atc-radar-contact = { $callsign }, radarcontact, ga door
atc-vectors = { $callsign }, radarcontact, { $miles } mijl { $direction } van { $base }, vlieg koers { $heading }, meld { $report } mijl
atc-taxi = { $callsign }, taxi naar baan { $runway }, { $wind }
atc-line-up = { $callsign }, baan { $runway }, oplijnen en wachten, verkeer op final
atc-takeoff-pad = { $callsign }, { $wind }, toestemming voor take-off
atc-takeoff = { $callsign }, { $wind }, baan { $runway }, toestemming voor take-off
atc-frequency-change = { $callsign }, frequentiewissel goedgekeurd
atc-departed = { $callsign }, radarcontact, klim volgens vliegplan, hervat eigen navigatie
atc-closed-divert = { $callsign }, { $base } is gesloten, wijk uit naar { $divert }, koers { $heading }, { $miles } mijl
atc-closed-no-divert = { $callsign }, { $base } is gesloten, geen uitwijkveld, land naar eigen inzicht
atc-cleared-helipad = { $callsign }, toestemming voor landing op de helipad
atc-expect-gca = { $callsign }, radarcontact, { $miles } mijl { $direction }, verwacht GCA baan { $runway }, vlieg koers { $heading }
atc-descend = daal naar 2000 en handhaaf
atc-expect-overhead = { $callsign }, radarcontact, { $miles } mijl { $direction }, verwacht overhead baan { $runway }, meld initial
atc-service-terminated = { $callsign }, radardienst beëindigd
atc-break = { $callsign }, baan { $runway }, break boven de drempel, meld base, landingsgestel uit
atc-break-number-two = { $callsign }, baan { $runway }, nummer twee, break boven de drempel, meld base, landingsgestel uit
atc-go-around-gear = { $callsign }, doorstarten, doorstarten, je landingsgestel is in
atc-check-gear = { $callsign }, controleer landingsgestel uit
atc-missed-approach = { $callsign }, afgebroken nadering, vlieg baankoers, klim naar 2000 en handhaaf
atc-re-enter = { $callsign }, vlieg opnieuw initial aan
atc-continue = { $callsign }, ga door, verkeer op de baan
atc-cleared-land = { $callsign }, { $wind }, baan { $runway }, toestemming voor landing
atc-go-around-traffic = { $callsign }, doorstarten, verkeer op de baan
atc-welcome = { $callsign }, welkom thuis
atc-welcome-taxi = { $callsign }, welkom thuis, taxi naar de parkeerplaats
atc-turn-right = { $callsign }, draai rechts, koers { $heading }
atc-turn-left = { $callsign }, draai links, koers { $heading }
atc-established = { $callsign }, op koers, { $miles } mijl tot touchdown, landingsgestel moet uit zijn, begin te dalen op het glijpad
atc-too-far = { $callsign }, te ver van de koers, klim naar 2000 en handhaaf
atc-decision-height = { $callsign }, op beslissingshoogte, meld: baan in zicht?
atc-too-low = { $callsign }, te laag, onmiddellijk klimmen

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } mijl tot touchdown
atc-on-course = op koers
atc-slightly-right = iets rechts van de koers, draai naar koers { $heading }
atc-right = rechts van de koers, draai naar koers { $heading }
atc-slightly-left = iets links van de koers, draai naar koers { $heading }
atc-left = links van de koers, draai naar koers { $heading }
atc-on-glidepath = op het glijpad
atc-well-above = ruim boven het glijpad
atc-slightly-above = iets boven het glijpad
atc-slightly-below = iets onder het glijpad
atc-below = onder het glijpad, pas je daalsnelheid aan
atc-check-wheels = controleer wielen uit
atc-continue-traffic = ga door, verkeer op de baan
atc-cleared-runway = { $wind }, toestemming voor landing baan { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = verzoek luchtbeeld
awacs-request-bogey-dope = bogey dope
awacs-request-support = verzoek jagersteun
awacs-request-base = verzoek dichtstbijzijnde eigen vliegveld
awacs-divert = { $callsign }, { $station }, omleiding: { $mission }, hoe begrepen?
awacs-wilco = { $station }, { $callsign }, wilco, ik wijk uit

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = groep peiling { $bearing }, { $miles } mijl
awacs-low = laag
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = vijandelijk
awacs-hostile-helicopters = vijandelijke helikopters
awacs-contacts = { $count } { $count ->
        [one] contact
       *[other] contacten
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = één { $group }
awacs-groups = { $count } { $count ->
        [one] groep
       *[other] groepen
    }
awacs-nearest = Dichtstbijzijnde { $group }
awacs-next = Volgende { $group }
awacs-third = Derde { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = dichtstbijzijnde eigen vliegveld { $base }, peiling { $bearing }, { $miles } mijl
awacs-deck = dichtstbijzijnde eigen dek { $base }, peiling { $bearing }, { $miles } mijl
awacs-no-field = negatief, geen eigen vliegveld open
awacs-primary-destroyed = goed effect, primair doel vernietigd
awacs-secondary-destroyed = goed effect, secundair doel vernietigd
awacs-splash = begrepen, splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] één { $aircraft }
        [2] twee { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = begrepen, alarmstart van { $fighters } vanaf { $base }, { $miles } mijl van jou
awacs-scrambling = begrepen, alarmstart van { $fighters }
awacs-committing = begrepen, { $fighters } onderweg naar jou, nog { $miles } mijl
awacs-en-route = hulp is al onderweg
awacs-unable = negatief, geen jagers beschikbaar

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles contact, meld de ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Doorstarten, doorstarten.
lso-wave-off-gear = Doorstarten, doorstarten. Landingsgestel.
lso-wave-off-foul-deck = Doorstarten, doorstarten. Dek niet vrij.
lso-power = Vermogen.
lso-low = Je zit te laag.
lso-high = Je zit te hoog.
lso-come-left = Kom naar links.
lso-right-lineup = Naar rechts voor de line-up.
lso-fast = Je bent te snel.
lso-slow = Je bent te langzaam.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = KILL
