## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Torn
atc-station-ground = { $base } Ground
atc-station-approach = { $base } Approach
atc-station-departure = { $base } Departure
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = vindstilla
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vind { $from } grader, { $knots } knop
atc-wind-gusting = vind { $from } grader, { $knots } knop, byar { $gust }
atc-visibility-good = sikt 10 kilometer eller mer
atc-visibility = sikt { $km } kilometer
# $feet: cloud base.
atc-ceiling = molnbas { $feet }
atc-sky-clear = molnfritt
atc-field-ifr = fältet är IFR
atc-field-vfr = fältet är VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = norr
atc-northeast = nordost
atc-east = öster
atc-southeast = sydost
atc-south = söder
atc-southwest = sydväst
atc-west = väster
atc-northwest = nordväst

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Alla stationer, { $callsign }, radiokontroll
atc-request-weather = { $station }, { $callsign }, begär väder
atc-request-approach = { $station }, { $callsign }, begär inflygning
atc-request-vectors = { $station }, { $callsign }, begär radarledning
atc-ready-taxi = { $station }, { $callsign }, klar att taxa
atc-ready-pad = { $station }, { $callsign }, klar för start från plattan
atc-ready-runway = { $station }, { $callsign }, klar för start, bana { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mile
       *[other] miles
    } { $direction }, på väg in
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] mile
       *[other] miles
    } { $direction }, på väg in för landning
atc-straight-in = { $station }, { $callsign }, rakt in, { $miles } { $miles ->
        [one] mile
       *[other] miles
    }, stället ute
atc-initial = { $station }, { $callsign }, initial, bana { $runway }
atc-base = { $callsign }, baslinjen, stället ute
atc-runway-in-sight = { $callsign }, banan i sikte

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, du står på marken, anropa igen när du är i luften
atc-radar-contact = { $callsign }, radarkontakt, fortsätt
atc-vectors = { $callsign }, radarkontakt, { $miles } { $miles ->
        [one] mile
       *[other] miles
    } { $direction } om { $base }, styr kurs { $heading }, rapportera { $report } { $report ->
        [one] mile
       *[other] miles
    }
atc-taxi = { $callsign }, taxa till bana { $runway }, { $wind }
atc-line-up = { $callsign }, bana { $runway }, ställ upp och vänta, trafik på final
atc-takeoff-pad = { $callsign }, { $wind }, klar att starta
atc-takeoff = { $callsign }, { $wind }, bana { $runway }, klar att starta
atc-frequency-change = { $callsign }, frekvensbyte godkänt
atc-departed = { $callsign }, radarkontakt, stig enligt färdplan, återuppta egen navigering
atc-closed-divert = { $callsign }, { $base } är stängt, gå till alternativet { $divert }, kurs { $heading }, { $miles } { $miles ->
        [one] mile
       *[other] miles
    }
atc-closed-no-divert = { $callsign }, { $base } är stängt, inget alternativfält, landa efter eget gottfinnande
atc-cleared-helipad = { $callsign }, klar att landa på helikopterplattan
atc-expect-gca = { $callsign }, radarkontakt, { $miles } { $miles ->
        [one] mile
       *[other] miles
    } { $direction }, vänta GCA bana { $runway }, styr kurs { $heading }
atc-descend = sjunk till 2 000 och håll
atc-expect-overhead = { $callsign }, radarkontakt, { $miles } { $miles ->
        [one] mile
       *[other] miles
    } { $direction }, vänta överflygningsvarv bana { $runway }, rapportera initial
atc-service-terminated = { $callsign }, radartjänsten upphör
atc-break = { $callsign }, bana { $runway }, bryt vid tröskeln, rapportera baslinjen, stället ut
atc-break-number-two = { $callsign }, bana { $runway }, nummer två, bryt vid tröskeln, rapportera baslinjen, stället ut
atc-go-around-gear = { $callsign }, pådrag, pådrag, stället är inne
atc-check-gear = { $callsign }, kontrollera stället ute
atc-missed-approach = { $callsign }, avbruten inflygning, styr bankursen, stig till 2 000 och håll
atc-re-enter = { $callsign }, gå in på initial igen
atc-continue = { $callsign }, fortsätt, trafik på banan
atc-cleared-land = { $callsign }, { $wind }, bana { $runway }, klar att landa
atc-go-around-traffic = { $callsign }, pådrag, trafik på banan
atc-welcome = { $callsign }, välkommen hem
atc-welcome-taxi = { $callsign }, välkommen hem, taxa till uppställningsplatsen
atc-turn-right = { $callsign }, sväng höger till kurs { $heading }
atc-turn-left = { $callsign }, sväng vänster till kurs { $heading }
atc-established = { $callsign }, på kurslinjen, { $miles } { $miles ->
        [one] mile
       *[other] miles
    } till sättning, stället ska vara ute, börja sjunka på glidbanan
atc-too-far = { $callsign }, för långt från kurslinjen, stig till 2 000 och håll
atc-decision-height = { $callsign }, på beslutshöjd, rapportera: banan i sikte?
atc-too-low = { $callsign }, för lågt, stig omedelbart

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] mile
       *[other] miles
    } till sättning
atc-on-course = på kurslinjen
atc-slightly-right = något till höger om kurslinjen, sväng till kurs { $heading }
atc-right = till höger om kurslinjen, sväng till kurs { $heading }
atc-slightly-left = något till vänster om kurslinjen, sväng till kurs { $heading }
atc-left = till vänster om kurslinjen, sväng till kurs { $heading }
atc-on-glidepath = på glidbanan
atc-well-above = högt över glidbanan
atc-slightly-above = något över glidbanan
atc-slightly-below = något under glidbanan
atc-below = under glidbanan, justera sjunkhastigheten
atc-check-wheels = kontrollera hjulen ute
atc-continue-traffic = fortsätt, trafik på banan
atc-cleared-runway = { $wind }, klar att landa bana { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = begär luftläge
awacs-request-bogey-dope = bogey dope
awacs-request-support = begär jaktunderstöd
awacs-request-base = begär närmaste egna flygfält
awacs-divert = { $callsign }, { $station }, omdirigering: { $mission }, hur uppfattat?
awacs-wilco = { $station }, { $callsign }, wilco, ändrar kurs

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grupp bäring { $bearing }, { $miles } { $miles ->
        [one] mile
       *[other] miles
    }
awacs-low = låg
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = fientlig
awacs-hostile-helicopters = fientliga helikoptrar
awacs-contacts = { $count } { $count ->
        [one] kontakt
       *[other] kontakter
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = en { $group }
awacs-groups = { $count } { $count ->
        [one] grupp
       *[other] grupper
    }
awacs-nearest = Närmaste { $group }
awacs-next = Nästa { $group }
awacs-third = Tredje { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = närmaste egna flygfält { $base }, bäring { $bearing }, { $miles } { $miles ->
        [one] mile
       *[other] miles
    }
awacs-deck = närmaste egna däck { $base }, bäring { $bearing }, { $miles } { $miles ->
        [one] mile
       *[other] miles
    }
awacs-no-field = negativt, inget eget flygfält öppet
awacs-primary-destroyed = god verkan, primärmålet förstört
awacs-secondary-destroyed = god verkan, sekundärmålet förstört
awacs-splash = uppfattat, splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] en { $aircraft }
        [2] en rote { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = uppfattat, { $fighters } startar från { $base }, { $miles } { $miles ->
        [one] mile
       *[other] miles
    } från dig
awacs-scrambling = uppfattat, { $fighters } startar
awacs-committing = uppfattat, { $fighters } på väg till dig, { $miles } { $miles ->
        [one] mile
       *[other] miles
    } kvar
awacs-en-route = hjälp är redan på väg
awacs-unable = negativt, inget jaktflyg tillgängligt

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles kontakt, rapportera ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Pådrag, pådrag.
lso-wave-off-gear = Pådrag, pådrag. Stället.
lso-wave-off-foul-deck = Pådrag, pådrag. Däcket inte klart.
lso-power = Gas.
lso-low = Du ligger lågt.
lso-high = Du ligger högt.
lso-come-left = Kom vänster.
lso-right-lineup = Höger mot centrumlinjen.
lso-fast = Du är för snabb.
lso-slow = Du är för långsam.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = UTSLAGEN
