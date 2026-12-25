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

atc-wind-calm = wind calm
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = wind { $from } at { $knots }
atc-wind-gusting = wind { $from } at { $knots }, gusting { $gust }
atc-visibility-good = visibility 10 kilometres or more
atc-visibility = visibility { $km } { $km ->
        [one] kilometre
       *[other] kilometres
    }
# $feet: cloud base.
atc-ceiling = ceiling { $feet }
atc-sky-clear = sky clear
atc-field-ifr = field is IFR
atc-field-vfr = field is VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = north
atc-northeast = northeast
atc-east = east
atc-southeast = southeast
atc-south = south
atc-southwest = southwest
atc-west = west
atc-northwest = northwest

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Any station, { $callsign }, radio check
atc-request-weather = { $station }, { $callsign }, request weather
atc-request-approach = { $station }, { $callsign }, request approach
atc-request-vectors = { $station }, { $callsign }, request vectors
atc-ready-taxi = { $station }, { $callsign }, ready to taxi
atc-ready-pad = { $station }, { $callsign }, ready for departure from the pad
atc-ready-runway = { $station }, { $callsign }, ready for departure, runway { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } miles { $direction }, inbound
atc-inbound-land = { $station }, { $callsign }, { $miles } miles { $direction }, inbound to land
atc-straight-in = { $station }, { $callsign }, { $miles } mile straight-in, gear down
atc-initial = { $station }, { $callsign }, initial, runway { $runway }
atc-base = { $callsign }, base, gear down
atc-runway-in-sight = { $callsign }, runway in sight

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, you are on the ground, say again when airborne
atc-radar-contact = { $callsign }, radar contact, continue
atc-vectors = { $callsign }, radar contact, { $miles } miles { $direction } of { $base }, fly heading { $heading }, report { $report } miles
atc-taxi = { $callsign }, taxi to runway { $runway }, { $wind }
atc-line-up = { $callsign }, runway { $runway }, line up and wait, traffic on final
atc-takeoff-pad = { $callsign }, { $wind }, cleared for takeoff
atc-takeoff = { $callsign }, { $wind }, runway { $runway }, cleared for takeoff
atc-frequency-change = { $callsign }, frequency change approved
atc-departed = { $callsign }, radar contact, climb as filed, resume own navigation
atc-closed-divert = { $callsign }, { $base } is closed, divert { $divert }, heading { $heading }, { $miles } miles
atc-closed-no-divert = { $callsign }, { $base } is closed, no divert field, land at your discretion
atc-cleared-helipad = { $callsign }, cleared to land at the helipad
atc-expect-gca = { $callsign }, radar contact, { $miles } miles { $direction }, expect GCA runway { $runway }, fly heading { $heading }
atc-descend = descend and maintain 2,000
atc-expect-overhead = { $callsign }, radar contact, { $miles } miles { $direction }, expect overhead runway { $runway }, report initial
atc-service-terminated = { $callsign }, radar service terminated
atc-break = { $callsign }, runway { $runway }, break at the numbers, report base, gear down
atc-break-number-two = { $callsign }, runway { $runway }, number two, break at the numbers, report base, gear down
atc-go-around-gear = { $callsign }, go around, go around, your gear is up
atc-check-gear = { $callsign }, check gear down
atc-missed-approach = { $callsign }, missed approach, fly runway heading, climb and maintain 2,000
atc-re-enter = { $callsign }, re-enter initial
atc-continue = { $callsign }, continue, traffic on the runway
atc-cleared-land = { $callsign }, { $wind }, runway { $runway }, cleared to land
atc-go-around-traffic = { $callsign }, go around, traffic on the runway
atc-welcome = { $callsign }, welcome home
atc-welcome-taxi = { $callsign }, welcome home, taxi to parking
atc-turn-right = { $callsign }, turn right heading { $heading }
atc-turn-left = { $callsign }, turn left heading { $heading }
atc-established = { $callsign }, on course, { $miles } miles from touchdown, wheels should be down, begin descent at the glidepath
atc-too-far = { $callsign }, too far off course, climb and maintain 2,000
atc-decision-height = { $callsign }, at decision height, say runway in sight?
atc-too-low = { $callsign }, too low, climb immediately

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] mile
       *[other] miles
    } from touchdown
atc-on-course = on course
atc-slightly-right = slightly right of course, turn heading { $heading }
atc-right = right of course, turn heading { $heading }
atc-slightly-left = slightly left of course, turn heading { $heading }
atc-left = left of course, turn heading { $heading }
atc-on-glidepath = on glidepath
atc-well-above = well above glidepath
atc-slightly-above = slightly above glidepath
atc-slightly-below = slightly below glidepath
atc-below = below glidepath, adjust rate of descent
atc-check-wheels = check wheels down
atc-continue-traffic = continue, traffic on the runway
atc-cleared-runway = { $wind }, cleared to land runway { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = request picture
awacs-request-bogey-dope = bogey dope
awacs-request-support = request fighter support
awacs-request-base = request nearest friendly field
awacs-divert = { $callsign }, { $station }, divert: { $mission }, how copy
awacs-wilco = { $station }, { $callsign }, wilco, diverting

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = group bearing { $bearing }, { $miles } miles
awacs-low = low
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = hostile
awacs-hostile-helicopters = hostile helicopters
awacs-contacts = { $count } contacts
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = picture clean
awacs-single = single { $group }
awacs-groups = { $count } groups
awacs-nearest = nearest { $group }
awacs-next = next { $group }
awacs-third = third { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = nearest friendly field { $base }, bearing { $bearing }, { $miles } miles
awacs-deck = nearest friendly deck { $base }, bearing { $bearing }, { $miles } miles
awacs-no-field = negative, no friendly field open
awacs-primary-destroyed = good effect, primary target destroyed
awacs-secondary-destroyed = good effect, secondary target destroyed
awacs-splash = copy splash one
awacs-splash-clean = splash one, picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] one { $aircraft }
        [2] a pair of { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = copy, { $fighters } scrambling from { $base }, { $miles } miles from you
awacs-scrambling = copy, { $fighters } scrambling
awacs-committing = copy, { $fighters } committing to you, { $miles } miles out
awacs-en-route = help is already on the way
awacs-unable = negative, no fighters available

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles contact, call the ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Gear.
lso-wave-off-foul-deck = Wave off, wave off. Foul deck.
lso-power = Power.
lso-low = You're low.
lso-high = You're high.
lso-come-left = Come left.
lso-right-lineup = Right for lineup.
lso-fast = You're fast.
lso-slow = You're slow.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = KILL
