# Il-messaġġi tal-logħba fuq l-HUD u fuq l-overlays 2D tat-titjira (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). L-HUD jiżbaljahom bil-kapitali mingħajr aċċenti; il-kliem
# tal-avjonika nnifisha (CCIP, THR, KM, MAX...) jibqa' bl-Ingliż.

hud-no-ejection-seat = L-EBDA SEDJA TAL-EJEZZJONI
hud-catapult-power = QAWWA SĦIĦA GĦAT-TLUQ
hud-catapult-wait = STENNA GĦALL-KATAPULTA
hud-waypoint-reached = Waypoint { $waypoint } intlaħaq
hud-crew-landing = Pilota: avviċinament għall-inżul
hud-crew-takeoff = Pilota: tlugħ
hud-select-camera = AGĦŻEL IL-KAMERA
hud-open-bay = IFTAĦ IL-BAY
hud-camera-page = PAĠNA { $page }
hud-target-in-view-shoot = MIRA FIL-VIST - RITRATT
hud-target-in-view = MIRA FIL-VIST
hud-aim-at-target = IMMIRA LEJN IL-MIRA
hud-photo = RITRATT { $state }
hud-rearmed = Armat mill-ġdid u mimli bil-fuel
hud-jett-select = Agħżel stazzjon biex tarmi
hud-jettisoned = Stazzjon { $station } mormi
hud-jett-off = Rimi selettiv mitfi
hud-jett-station = Rimi: stazzjon { $station } { $store }
hud-iff = Mistoqsija IFF
hud-observing = Qed tosserva - temm il-missjoni mill-menu
hud-landed-rearm = Inżilt - erġa' armi jew għalaq it-titjira
hud-divert-accept = Devjazzjoni: { $title } - { $key } biex taċċetta
hud-objective-achieved = Għan milħuq

## Overlay tat-tmiem tal-missjoni

end-accomplished = mwettaq
end-not-accomplished = mhux mwettaq
end-primary = Għan primarju { $result }
end-secondary = Għan sekondarju { $result }
end-kills = Qtil: { $air } inġenji tal-ajru, { $ground } miri fl-art
end-time = Ħin tal-missjoni { $time }
end-damage = Ħsara: { $hits } daqqiet
end-training = Missjoni ta' taħriġ

## Il-pannell tal-pilota mwaqqa'

csar-flare = FLARE TA' SINJAL
csar-faster = AKTAR MALAJR
csar-normal = ĦIN NORMALI
csar-skip = TOLOQ L-ESTRAZZJONI
csar-parachute = PARAXUT MIFTUĦ
csar-on-ground = FL-ART
csar-down = MWAQQA' FIT-TERRITORJU TAL-GĦADU
csar-pickup = SALVATAĠĠ   UH-60 FUQNA - ĠBIR
csar-inbound = SALVATAĠĠ   UH-60 { $km } KM { $direction } - JIĠI
csar-fire-flare = SALVATAĠĠ   UH-60 { $km } KM { $direction } - SPARA FLARE META JERSAQ
csar-enemy = GĦADU    { $count } HIND, L-AQRAB { $km } KM
csar-flares = FLARES   { $count }      FL-ART { $time }

## Avviżi tal-coop fuq il-pannell (src/player_notices.rs), nota tal-console tad-difiża tal-ajru

notice-joined = { $pilot } ingħaqad
notice-left = { $pilot } ħalla
notice-lost-connection = { $pilot } tilef il-konnessjoni
st-select-track = Agħżel track l-ewwel
hud-auto-hover = IMMUNTAR AWTOMATIKU
hud-auto-start-on = BIDU AWTOMATIKU
hud-auto-start-off = BIDU AWTOMATIKU MITFI
hud-auto-start-done = MAGNI JAĦDMU
hud-hover-too-fast = QUIX WISQ MIN-NAĦA GĦALL-IMMUNTAR (FUQ { $knots } KT)
csar-abort = ABORTA
radio-wing-title = WINGMAN
radio-wing-engage = Attakka l-mira tiegħi
radio-wing-sams = Attakka s-SAM
radio-wing-cover = Kopri lili
radio-wing-rejoin = Erġa' ingħaqad
radio-wing-rtb = Lura lejn il-bażi
radio-wing-trail = Wara xulxin
radio-wing-spread = Ħdejja
radio-wing-ground = Attakka miri tal-art
radio-wing-air = Attakka miri tal-ajru
radio-wing-type = Attakka dan it-tip ta' mira
radio-wing-callsign = Tnejn
radio-menu-title = RADJU
radio-station-wingman = Wingman
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Itlob l-istampa
radio-awacs-bogey-dope = L-eqreb għadu
radio-awacs-reinforce = Itlob rinforzi
radio-awacs-nearest-base = L-eqreb bażi ħabiba
radio-atc-title = ATC
radio-atc-approach = Itlob l-avviċinament
radio-atc-weather = Itlob it-temp
radio-station-ground = Ekwipaġġ tal-art
radio-ground-power = Qabbad il-qawwa tal-art
radio-ground-air = Qabbad l-arja tal-bidu
radio-ground-disconnect = Aqla'
hud-ground-power = ART: QAWWA MIXGĦULA
hud-ground-air = ART: ARJA MIXGĦULA
hud-ground-disconnected = ART: MAQLUGĦ
radio-panel-hint = MISS + GRILLU, JEW STICK: FUQ/ISFEL, LEMIN = SEJĦA, XELLUG = LURA
