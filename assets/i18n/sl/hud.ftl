# Sporočila igre na HUD-u in 2D prekrivnih elementih leta (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD jih riše z velikimi črkami brez strešic; besede
# avionike (CCIP, THR, KM, MAX...) ostanejo v angleščini.

hud-no-ejection-seat = BREZ IZSTRELNEGA SEDEŽA
hud-catapult-power = POLNA MOČ ZA IZSTRELITEV
hud-catapult-wait = ČAKANJE NA KATAPULT
hud-waypoint-reached = Waypoint { $waypoint } dosežen
hud-crew-landing = Pilot: prilet za pristanek
hud-crew-takeoff = Pilot: vzlet
hud-select-camera = IZBERITE KAMERO
hud-open-bay = ODPRITE BOMBNIK
hud-camera-page = STRAN { $page }
hud-target-in-view-shoot = CILJ V VIDEU - FOTOGRAFIRAJTE
hud-target-in-view = CILJ V VIDEU
hud-aim-at-target = NAMERITE NA CILJ
hud-photo = FOTO { $state }
hud-rearmed = Ponovno oboroženo in natočeno gorivo
hud-jett-select = Izberite nosilec za odvrženje
hud-jettisoned = Nosilec { $station } odvržen
hud-jett-off = Selektivno odvrženje izklopljeno
hud-jett-station = Odvrženje: nosilec { $station } { $store }
hud-iff = Poizvedba IFF
hud-observing = Opazovanje - misijo končajte v meniju
hud-landed-rearm = Pristali - ponovno oborožite ali končajte bojni let
hud-divert-accept = Preusmeritev: { $title } - { $key } za sprejem
hud-objective-achieved = Cilj dosežen

## Prekrivni zaslon ob koncu misije

end-accomplished = izpolnjen
end-not-accomplished = ni izpolnjen
end-primary = Glavni cilj { $result }
end-secondary = Drugotni cilj { $result }
end-kills = Zadetki: { $air } letal, { $ground } kopenskih ciljev
end-time = Čas misije { $time }
end-damage = Škoda: { $hits } zadetkov
end-training = Vadbena misija

## Plošča sestreljenega pilota

csar-flare = SIGNALNA RAKETA
csar-faster = HITREJE
csar-normal = NORMALEN ČAS
csar-skip = PRESKOČI EVAKUACIJO
csar-parachute = PADALO ODPRTO
csar-on-ground = NA TLEH
csar-down = SESTRELJENI NA SOVRAŽNEM OZEMLJU
csar-pickup = REŠEVANJE   UH-60 NAD VAMI - PODVZEM
csar-inbound = REŠEVANJE   UH-60 { $km } KM { $direction } - PRIBLIŽUJE SE
csar-fire-flare = REŠEVANJE   UH-60 { $km } KM { $direction } - IZSTRELITE SIGNALNO RAKETO, KO BO BLIZU
csar-enemy = SOVRAŽNIK   { $count } HIND, NAJBLIŽJI { $km } KM
csar-flares = SIGNALNE RAKETE   { $count }      NA TLEH { $time }

## Obvestila sodelovanja na plošči, opomba konzole protizračne obrambe

notice-joined = { $pilot } se je pridružil
notice-left = { $pilot } je odšel
notice-lost-connection = { $pilot } je izgubil povezavo
st-select-track = Najprej izberite sled
hud-auto-hover = SAMODEJNO LEBDENJE
hud-auto-start-on = SAMODEJNI ZAGON
hud-auto-start-off = SAMODEJNI ZAGON IZKLOPLJEN
hud-auto-start-done = MOTORJI DELUJEJO
hud-hover-too-fast = PREHITRO ZA LEBDENJE (NAD { $knots } KT)
csar-abort = PREKINI
radio-wing-title = KRILNI PILOT
radio-wing-engage = Napadi moj cilj
radio-wing-sams = Napadi SAM
radio-wing-cover = Krij me
radio-wing-rejoin = Pridruži se
radio-wing-rtb = Vrni se v bazo
radio-wing-trail = V koloni
radio-wing-spread = Ob meni
radio-wing-ground = Napadi zemeljske cilje
radio-wing-air = Napadi zračne cilje
radio-wing-type = Napadi to vrsto ciljev
radio-wing-callsign = Dvojka
radio-menu-title = RADIO
radio-station-wingman = Krilni pilot
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Zahtevaj sliko
radio-awacs-bogey-dope = Najbližji sovražnik
radio-awacs-reinforce = Zahtevaj okrepitve
radio-awacs-nearest-base = Najbližja prijateljska baza
radio-atc-title = ATC
radio-atc-approach = Zahtevaj prilet
radio-atc-weather = Zahtevaj vreme
radio-station-ground = Zemeljska posadka
radio-ground-power = Priklopi zemeljsko napajanje
radio-ground-air = Priklopi zagonski zrak
radio-ground-disconnect = Odklopi
hud-ground-power = ZEMLJA: NAPAJANJE
hud-ground-air = ZEMLJA: ZRAK
hud-ground-disconnected = ZEMLJA: ODKLOPLJENO
radio-panel-hint = DOTIK + SPROŽILEC, ALI PALICA: GOR/DOL, DESNO = KLIČI, LEVO = NAZAJ
