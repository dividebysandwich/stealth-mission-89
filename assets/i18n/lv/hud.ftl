# Spēles ziņojumi uz HUD un lidojuma 2D pārklājumos (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD tos zīmē lielajiem burtiem bez garumzīmēm; avionikas
# vārdi (CCIP, THR, KM, MAX...) paliek angļu valodā.

hud-no-ejection-seat = NAV KATAPULTĒŠANĀS SĒDEKĻA
hud-catapult-power = PILNA JAUDA STARTAM
hud-catapult-wait = GAIDA KATAPULTU
hud-waypoint-reached = Waypoint { $waypoint } sasniegts
hud-crew-landing = Pilots: pieeja nosēšanās
hud-crew-takeoff = Pilots: pacelšanās
hud-select-camera = IZVĒLIETIES KAMERU
hud-open-bay = ATVĒRT NODALĪJUMU
hud-camera-page = { $page } LAPA
hud-target-in-view-shoot = MĒRĶIS REDZAMS - FOTO
hud-target-in-view = MĒRĶIS REDZAMS
hud-aim-at-target = TĒMĒT UZ MĒRĶI
hud-photo = FOTO { $state }
hud-rearmed = Bruņojums un degviela papildināta
hud-jett-select = Izvēlieties nometamo piekares punktu
hud-jettisoned = Piekares punkts { $station } nomests
hud-jett-off = Selektīva nomešana izslēgta
hud-jett-station = Nomešana: punkts { $station } { $store }
hud-iff = IFF vaicājums
hud-observing = Vērošana - beidziet misiju izvēlnē
hud-landed-rearm = Nosēdies - papildiniet bruņojumu vai beidziet lidojumu
hud-divert-accept = Pārvirzīšana: { $title } - { $key }, lai pieņemtu
hud-objective-achieved = Uzdevums izpildīts

## Misijas beigu pārklājums

end-accomplished = izpildīts
end-not-accomplished = neizpildīts
end-primary = Galvenais uzdevums: { $result }
end-secondary = Papilduzdevums: { $result }
end-kills = Uzvaras: { $air } lidmašīnas, { $ground } zemes mērķi
end-time = Misijas ilgums { $time }
end-damage = Bojājumi: { $hits } trāpījumi
end-training = Treniņa misija

## Notriektā pilota panelis

csar-flare = SIGNĀLRAĶETE
csar-faster = ĀTRĀK
csar-normal = NORMĀLS LAIKS
csar-skip = PĀRLĒKT EVAKUĀCIJU
csar-parachute = IZPLETNIS ATVĒRTS
csar-on-ground = UZ ZEMES
csar-down = NOTRIEKTS IENAIDNIEKA TERITORIJĀ
csar-pickup = GLĀBŠANA   UH-60 VIRS GALVAS - PAŅEMŠANA
csar-inbound = GLĀBŠANA   UH-60 { $km } KM { $direction } - TUVOJAS
csar-fire-flare = GLĀBŠANA   UH-60 { $km } KM { $direction } - ŠAUJIET SIGNĀLRAĶETI, KAD TUVU
csar-enemy = IENAIDNIEKS    { $count } HIND, TUVĀKAIS { $km } KM
csar-flares = SIGNĀLRAĶETES   { $count }      UZ ZEMES { $time }

## Kopīgās spēles paziņojumi panelī, pretgaisa aizsardzības konsoles piezīme

notice-joined = Pievienojās: { $pilot }
notice-left = Aizgāja: { $pilot }
notice-lost-connection = Savienojums zaudēts: { $pilot }
st-select-track = Vispirms izvēlieties mērķi
hud-auto-hover = AUTOMĀTISKĀ PARAUGŠANA
hud-auto-start-on = AUTOMĀTISKA PALAIŠANA
hud-auto-start-off = AUTOMĀTISKA PALAIŠANA IZSLĒGTA
hud-auto-start-done = DZINĒJI DARBOJAS
hud-hover-too-fast = PĀRĀK ĀTRI PARAUGŠANAI (VIRS { $knots } KT)
csar-abort = PĀRTRAUKT
radio-wing-title = PĀRINIEKS
radio-wing-engage = Uzbrūc manam mērķim
radio-wing-sams = Uzbrūc SAM
radio-wing-cover = Sedz mani
radio-wing-rejoin = Pievienojies
radio-wing-rtb = Atpakaļ uz bāzi
radio-wing-trail = Rindā
radio-wing-spread = Blakus
radio-wing-ground = Uzbrūc zemes mērķiem
radio-wing-air = Uzbrūc gaisa mērķiem
radio-wing-type = Uzbrūc šā tipa mērķiem
radio-wing-callsign = Otrais
radio-menu-title = RADIO
radio-station-wingman = Pārinieks
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Pieprasīt situāciju
radio-awacs-bogey-dope = Tuvākais ienaidnieks
radio-awacs-reinforce = Pieprasīt papildspēkus
radio-awacs-nearest-base = Tuvākā draudzīgā bāze
radio-atc-title = ATC
radio-atc-approach = Pieprasīt pieeju
radio-atc-weather = Pieprasīt laikapstākļus
radio-station-ground = Zemes apkalpe
radio-ground-power = Pieslēgt zemes barošanu
radio-ground-air = Pieslēgt palaišanas gaisu
radio-ground-disconnect = Atslēgt
hud-ground-power = ZEME: BAROŠANA
hud-ground-air = ZEME: GAISS
hud-ground-disconnected = ZEME: ATSLĒGTS
radio-panel-hint = PIESKARIES + MĒLĪTE, VAI SVIRA: AUGŠUP/LEJUP, PA LABI = SAUKT, PA KREISI = ATPAKAĻ
