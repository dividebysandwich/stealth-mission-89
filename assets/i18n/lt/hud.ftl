# Žaidimo pranešimai HUD ir skrydžio 2D skydeliuose (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD juos piešia didžiosiomis raidėmis be diakritikų;
# avionikos žodžiai (CCIP, THR, KM, MAX...) lieka angliški.

hud-no-ejection-seat = NĖRA KATAPULTOS
hud-catapult-power = VISA GALIA STARTUI
hud-catapult-wait = LAUKIAMA KATAPULTOS
hud-waypoint-reached = Waypoint { $waypoint } pasiektas
hud-crew-landing = Pilotas: artėjimas tūpti
hud-crew-takeoff = Pilotas: kilimas
hud-select-camera = PASIRINKTI KAMERĄ
hud-open-bay = ATIDARYTI SKYRIŲ
hud-camera-page = { $page } PUSLAPIS
hud-target-in-view-shoot = TAIKINYS MATOMAS - FOTOGRAFUOKITE
hud-target-in-view = TAIKINYS MATOMAS
hud-aim-at-target = TAIKYKITĖS Į TAIKINĮ
hud-photo = NUOTRAUKA { $state }
hud-rearmed = Ginklai ir kuras papildyti
hud-jett-select = Pasirinkite numetamą pakabinimo tašką
hud-jettisoned = Pakabinimo taškas { $station } numestas
hud-jett-off = Atrankinis numetimas išjungtas
hud-jett-station = Numetimas: taškas { $station } { $store }
hud-iff = IFF užklausa
hud-observing = Stebėjimas - misiją baikite meniu
hud-landed-rearm = Nusileista - papildykite arba baikite skrydį
hud-divert-accept = Nukreipimas: { $title } - { $key } priimti
hud-objective-achieved = Užduotis įvykdyta

## Misijos pabaigos užsklanda

end-accomplished = įvykdyta
end-not-accomplished = neįvykdyta
end-primary = Pagrindinė užduotis: { $result }
end-secondary = Antrinė užduotis: { $result }
end-kills = Pergalės: orlaivių { $air }, žemės taikinių { $ground }
end-time = Misijos trukmė: { $time }
end-damage = Pažeidimai: pataikymų { $hits }
end-training = Mokomoji misija

## Numušto piloto skydelis

csar-flare = SIGNALINĖ RAKETA
csar-faster = GREITIAU
csar-normal = ĮPRASTAS LAIKAS
csar-skip = PRALEISTI EVAKUACIJĄ
csar-parachute = PARAŠIUTAS ATSIVĖRĖ
csar-on-ground = ANT ŽEMĖS
csar-down = NUMUŠTAS PRIEŠO TERITORIJOJE
csar-pickup = GELBĖJIMAS   UH-60 VIRŠ JŪSŲ - PAIMA
csar-inbound = GELBĖJIMAS   UH-60 { $km } KM { $direction } - ARTĖJA
csar-fire-flare = GELBĖJIMAS   UH-60 { $km } KM { $direction } - ARTI PALEISKITE SIGNALINĘ RAKETĄ
csar-enemy = PRIEŠAS    HIND: { $count }, ARTIMIAUSIAS { $km } KM
csar-flares = RAKETOS   { $count }      ANT ŽEMĖS { $time }

## Bendro žaidimo pranešimai skydelyje (src/player_notices.rs), priešlėktuvinės gynybos pulto pastaba

notice-joined = { $pilot } prisijungė
notice-left = { $pilot } išėjo
notice-lost-connection = { $pilot } prarado ryšį
st-select-track = Pirmiausia pasirinkite takelį
hud-auto-hover = AUTOMATINIS SKLANDYMAS
hud-auto-start-on = AUTOMATINIS PALEIDIMAS
hud-auto-start-off = AUTOMATINIS PALEIDIMAS IŠJUNGTAS
hud-auto-start-done = VARIKLIAI VEIKIA
hud-hover-too-fast = PER GREITAI SKLANDYTI (VIRŠ { $knots } KT)
csar-abort = NUTRAUKTI
radio-wing-title = SPARNININKAS
radio-wing-engage = Pulk mano taikinį
radio-wing-sams = Pulk SAM
radio-wing-cover = Pridenk mane
radio-wing-rejoin = Prisijunk
radio-wing-rtb = Grįžk į bazę
radio-wing-trail = Iš paskos
radio-wing-spread = Šalia
radio-wing-ground = Pulk žemės taikinius
radio-wing-air = Pulk oro taikinius
radio-wing-type = Pulk šio tipo taikinius
radio-wing-callsign = Antrasis
radio-menu-title = RADIJAS
radio-station-wingman = Sparnininkas
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Prašyti situacijos
radio-awacs-bogey-dope = Artimiausias priešas
radio-awacs-reinforce = Prašyti pastiprinimo
radio-awacs-nearest-base = Artimiausia sava bazė
radio-atc-title = ATC
radio-atc-approach = Prašyti artėjimo
radio-atc-weather = Prašyti orų
radio-station-ground = Antžeminė įgula
radio-ground-power = Prijungti antžeminį maitinimą
radio-ground-air = Prijungti paleidimo orą
radio-ground-disconnect = Atjungti
hud-ground-power = ŽEMĖ: MAITINIMAS
hud-ground-air = ŽEMĖ: ORAS
hud-ground-disconnected = ŽEMĖ: ATJUNGTA
radio-panel-hint = PALIESK + GAIDUKAS, ARBA SVIRTIS: AUKŠTYN/ŽEMYN, DEŠINĖN = KVIESTI, KAIRĖN = ATGAL
