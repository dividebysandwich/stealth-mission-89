# Spillets meddelelser på HUD'en og flyvningens 2D-overlays (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD'en tegner dem med store bogstaver uden accenter;
# avionikkens egne ord (CCIP, THR, KM, MAX...) forbliver på engelsk.

hud-no-ejection-seat = INTET UDSKYDNINGSSÆDE
hud-catapult-power = FULD KRAFT TIL START
hud-catapult-wait = VENTER PÅ KATAPULT
hud-waypoint-reached = Waypoint { $waypoint } nået
hud-crew-landing = Pilot: indflyvning til landing
hud-crew-takeoff = Pilot: letter
hud-select-camera = VÆLG KAMERA
hud-open-bay = ÅBN BOMBERUM
hud-camera-page = SIDE { $page }
hud-target-in-view-shoot = MÅL I SYNE - FOTOGRAFÉR
hud-target-in-view = MÅL I SYNE
hud-aim-at-target = SIG PÅ MÅL
hud-photo = FOTO { $state }
hud-rearmed = Genbevæbnet og tanket op
hud-jett-select = Vælg en station at kaste af
hud-jettisoned = Station { $station } kastet af
hud-jett-off = Selektiv afkastning fra
hud-jett-station = Afkastning: station { $station } { $store }
hud-iff = IFF-forespørgsel
hud-observing = Observerer - afslut missionen fra menuen
hud-landed-rearm = Landet - genbevæbn eller afslut flyvningen
hud-divert-accept = Omdirigering: { $title } - { $key } for at acceptere
hud-objective-achieved = Mål nået

## Skærm ved missionens slutning

end-accomplished = gennemført
end-not-accomplished = ikke gennemført
end-primary = Primært mål { $result }
end-secondary = Sekundært mål { $result }
end-kills = Nedskydninger: { $air } fly, { $ground } jordmål
end-time = Missionstid { $time }
end-damage = Skade: { $hits } træffere
end-training = Træningsmission

## Den nedskudte pilots panel

csar-flare = NØDBLUS
csar-faster = HURTIGERE
csar-normal = NORMAL TID
csar-skip = SPRING UDHENTNING OVER
csar-parachute = FALDSKÆRM UDFOLDET
csar-on-ground = PÅ JORDEN
csar-down = NEDE PÅ FJENDENS OMRÅDE
csar-pickup = REDNING   UH-60 OVER DIG - OPSAMLING
csar-inbound = REDNING   UH-60 { $km } KM { $direction } - INDFLYVENDE
csar-fire-flare = REDNING   UH-60 { $km } KM { $direction } - AFFYR NØDBLUS, NÅR DEN ER TÆT PÅ
csar-enemy = FJENDE    { $count } HIND, NÆRMESTE { $km } KM
csar-flares = NØDBLUS   { $count }      PÅ JORDEN { $time }

## Coop-beskeder på panelet (src/player_notices.rs), luftforsvarskonsollens note

notice-joined = { $pilot } er kommet med
notice-left = { $pilot } er gået
notice-lost-connection = { $pilot } mistede forbindelsen
st-select-track = Vælg først et spor
hud-auto-hover = AUTOSVÆV
hud-auto-start-on = AUTOMATISK START
hud-auto-start-off = AUTOMATISK START FRA
hud-auto-start-done = MOTORER KØRER
hud-hover-too-fast = FOR HURTIGT TIL SVÆV (OVER { $knots } KT)
csar-abort = AFBRYD
radio-wing-title = WINGMAN
radio-wing-engage = Angrib mit mål
radio-wing-sams = Angrib SAM
radio-wing-cover = Dæk mig
radio-wing-rejoin = Slut op
radio-wing-rtb = Retur til basen
radio-wing-trail = På række
radio-wing-spread = Side om side
radio-wing-ground = Angrib jordmål
radio-wing-air = Angrib luftmål
radio-wing-type = Angrib denne måltype
radio-wing-callsign = To
radio-menu-title = RADIO
radio-station-wingman = Wingman
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Anmod om luftbillede
radio-awacs-bogey-dope = Nærmeste fjende
radio-awacs-reinforce = Anmod om forstærkninger
radio-awacs-nearest-base = Nærmeste venlige base
radio-atc-title = ATC
radio-atc-approach = Anmod om indflyvning
radio-atc-weather = Anmod om vejr
radio-station-ground = Jordpersonel
radio-ground-power = Tilslut jordstrøm
radio-ground-air = Tilslut startluft
radio-ground-disconnect = Frakobl
hud-ground-power = JORD: STRØM PÅ
hud-ground-air = JORD: LUFT PÅ
hud-ground-disconnected = JORD: FRAKOBLET
radio-panel-hint = BERØR + AFTRÆKKER, ELLER STICK: OP/NED, HØJRE = KALD, VENSTRE = TILBAGE
