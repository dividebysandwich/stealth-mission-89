# The game's messages on the HUD and the flight's 2D overlays (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). The HUD draws them in capitals without accents; the
# avionics' own words (CCIP, THR, KM, MAX...) stay in English.

hud-no-ejection-seat = NO EJECTION SEAT
hud-catapult-power = FULL POWER FOR LAUNCH
hud-catapult-wait = WAITING FOR CATAPULT
hud-waypoint-reached = Waypoint { $waypoint } reached
hud-crew-landing = Pilot: inbound to land
hud-crew-takeoff = Pilot: taking off
hud-auto-hover = AUTO HOVER
hud-auto-start-on = AUTO START
hud-auto-start-off = AUTO START OFF
hud-auto-start-done = ENGINES RUNNING
hud-hover-too-fast = TOO FAST TO HOVER (OVER { $knots } KT)
hud-select-camera = SELECT CAMERA
hud-open-bay = OPEN BAY
hud-camera-page = { $page } PAGE
hud-target-in-view-shoot = TARGET IN VIEW - SHOOT
hud-target-in-view = TARGET IN VIEW
hud-aim-at-target = AIM AT TGT
hud-photo = PHOTO { $state }
hud-rearmed = Rearmed and refuelled
hud-jett-select = Select a station to jettison
hud-jettisoned = Station { $station } jettisoned
hud-jett-off = Selective jettison off
hud-jett-station = Jettison: station { $station } { $store }
hud-iff = IFF interrogation
hud-observing = Observing - end the mission from the menu
hud-landed-rearm = Landed - rearm or end the sortie
hud-divert-accept = Divert: { $title } - { $key } to accept
hud-objective-achieved = Objective achieved

## End of mission overlay

end-accomplished = accomplished
end-not-accomplished = not accomplished
end-primary = Primary objective { $result }
end-secondary = Secondary objective { $result }
end-kills = Kills: { $air } aircraft, { $ground } ground targets
end-time = Mission time { $time }
end-damage = Damage: { $hits } hits
end-training = Training mission

## The downed pilot's panel

csar-flare = SIGNAL FLARE
csar-faster = FASTER
csar-normal = NORMAL TIME
csar-skip = SKIP EXTRACTION
csar-abort = ABORT
csar-parachute = PARACHUTE DEPLOYED
csar-on-ground = ON THE GROUND
csar-down = DOWN IN ENEMY TERRITORY
csar-pickup = RESCUE   UH-60 OVERHEAD - PICKUP
csar-inbound = RESCUE   UH-60 { $km } KM { $direction } - INBOUND
csar-fire-flare = RESCUE   UH-60 { $km } KM { $direction } - FIRE A FLARE WHEN CLOSE
csar-enemy = ENEMY    { $count } HIND, NEAREST { $km } KM
csar-flares = FLARES   { $count }      ON THE GROUND { $time }

## Coop notices on the panel (src/player_notices.rs), the air defence console's note

notice-joined = { $pilot } joined
notice-left = { $pilot } left
notice-lost-connection = { $pilot } lost connection
st-select-track = Select a track first
radio-wing-title = WINGMAN
radio-wing-engage = Engage my target
radio-wing-sams = Engage SAMs
radio-wing-cover = Cover me
radio-wing-rejoin = Rejoin
radio-wing-rtb = Return to base
radio-wing-trail = Go trail
radio-wing-spread = Go spread
radio-wing-ground = Engage ground
radio-wing-air = Engage air
radio-wing-type = Engage target type
radio-wing-callsign = Two
radio-menu-title = RADIO
radio-station-wingman = Wingman
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Request picture
radio-awacs-bogey-dope = Bogey dope (nearest bandit)
radio-awacs-reinforce = Request reinforcements
radio-awacs-nearest-base = Nearest friendly base
radio-atc-title = ATC
radio-atc-approach = Request approach
radio-atc-weather = Request weather
radio-station-ground = Ground crew
radio-ground-power = Connect ground power
radio-ground-air = Connect start air
radio-ground-disconnect = Disconnect
hud-ground-power = GROUND: POWER ON
hud-ground-air = GROUND: AIR ON
hud-ground-disconnected = GROUND: DISCONNECTED
radio-panel-hint = TOUCH + TRIGGER, OR STICK: UP/DOWN, RIGHT = CALL, LEFT = BACK
