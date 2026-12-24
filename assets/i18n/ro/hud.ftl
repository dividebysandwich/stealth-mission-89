# Mesajele jocului de pe HUD și din panourile 2D ale zborului (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD-ul le desenează cu majuscule, fără diacritice;
# cuvintele avionicii (CCIP, THR, KM, MAX...) rămân în engleză.

hud-no-ejection-seat = FĂRĂ SCAUN EJECTABIL
hud-catapult-power = PUTERE MAXIMĂ PENTRU LANSARE
hud-catapult-wait = SE AȘTEAPTĂ CATAPULTA
hud-waypoint-reached = Waypoint { $waypoint } atins
hud-crew-landing = Pilot: apropiere pentru aterizare
hud-crew-takeoff = Pilot: decolare
hud-select-camera = ALEGEȚI CAMERA
hud-open-bay = DESCHIDEȚI SOUTA
hud-camera-page = PAGINA { $page }
hud-target-in-view-shoot = ȚINTĂ ÎN VIZOR - FOTOGRAFIAȚI
hud-target-in-view = ȚINTĂ ÎN VIZOR
hud-aim-at-target = ÎNDREPTAȚI SPRE ȚINTĂ
hud-photo = FOTO { $state }
hud-rearmed = Reînarmat și realimentat
hud-jett-select = Selectați o stație de largat
hud-jettisoned = Stația { $station } largată
hud-jett-off = Largare selectivă oprită
hud-jett-station = Largare: stația { $station } { $store }
hud-iff = Interogare IFF
hud-observing = Observare - încheiați misiunea din meniu
hud-landed-rearm = Aterizat - reînarmați sau încheiați zborul
hud-divert-accept = Redirecționare: { $title } - { $key } pentru a accepta
hud-objective-achieved = Obiectiv îndeplinit

## Ecranul de sfârșit al misiunii

end-accomplished = îndeplinit
end-not-accomplished = neîndeplinit
end-primary = Obiectiv principal { $result }
end-secondary = Obiectiv secundar { $result }
end-kills = Victorii: { $air } aeronave, { $ground } ținte la sol
end-time = Durata misiunii { $time }
end-damage = Avarii: { $hits } lovituri
end-training = Misiune de instruire

## Panoul pilotului doborât

csar-flare = RACHETĂ DE SEMNALIZARE
csar-faster = MAI RAPID
csar-normal = TIMP NORMAL
csar-skip = SARIȚI PESTE EXTRACȚIE
csar-parachute = PARAȘUTĂ DESCHISĂ
csar-on-ground = PE SOL
csar-down = PE SOL ÎN TERITORIU INAMIC
csar-pickup = SALVARE   UH-60 DEASUPRA - RIDICARE
csar-inbound = SALVARE   UH-60 LA { $km } KM { $direction } - ÎN APROPIERE
csar-fire-flare = SALVARE   UH-60 LA { $km } KM { $direction } - TRAGEȚI O RACHETĂ CÂND ESTE APROAPE
csar-enemy = INAMIC    { $count } HIND, CEL MAI APROPIAT LA { $km } KM
csar-flares = RACHETE   { $count }      PE SOL DE { $time }

## Notificările cooperării pe panou, nota consolei de apărare antiaeriană

notice-joined = { $pilot } s-a alăturat
notice-left = { $pilot } a plecat
notice-lost-connection = { $pilot } a pierdut conexiunea
st-select-track = Alegeți mai întâi o pistă
hud-auto-hover = STAȚIONARE AUTOMATĂ
hud-auto-start-on = PORNIRE AUTOMATĂ
hud-auto-start-off = PORNIRE AUTOMATĂ OPRITĂ
hud-auto-start-done = MOTOARELE FUNCȚIONEAZĂ
hud-hover-too-fast = PREA RAPID PENTRU STAȚIONARE (PESTE { $knots } KT)
csar-abort = ABANDON
radio-wing-title = COECHIPIER
radio-wing-engage = Atacă ținta mea
radio-wing-sams = Atacă SAM-urile
radio-wing-cover = Acoperă-mă
radio-wing-rejoin = Revino în formație
radio-wing-rtb = Întoarce-te la bază
radio-wing-trail = În șir
radio-wing-spread = Alături
radio-wing-ground = Atacă ținte la sol
radio-wing-air = Atacă ținte aeriene
radio-wing-type = Atacă acest tip de ținte
radio-wing-callsign = Doi
radio-menu-title = RADIO
radio-station-wingman = Coechipier
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Cere situația
radio-awacs-bogey-dope = Cel mai apropiat inamic
radio-awacs-reinforce = Cere întăriri
radio-awacs-nearest-base = Cea mai apropiată bază prietenă
radio-atc-title = ATC
radio-atc-approach = Cere apropierea
radio-atc-weather = Cere vremea
radio-station-ground = Echipa de sol
radio-ground-power = Conectați alimentarea de la sol
radio-ground-air = Conectați aerul de pornire
radio-ground-disconnect = Deconectați
hud-ground-power = SOL: ALIMENTARE
hud-ground-air = SOL: AER
hud-ground-disconnected = SOL: DECONECTAT
radio-panel-hint = ATINGE + TRĂGACI, SAU MANȘĂ: SUS/JOS, DREAPTA = APEL, STÂNGA = ÎNAPOI
