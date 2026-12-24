# Zprávy hry na HUD a ve 2D překryvech letu (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD je vykresluje velkými písmeny bez diakritiky;
# vlastní výrazy avioniky (CCIP, THR, KM, MAX...) zůstávají anglicky.

hud-no-ejection-seat = ŽÁDNÉ VYSTŘELOVACÍ SEDADLO
hud-catapult-power = PLNÝ VÝKON KE STARTU
hud-catapult-wait = ČEKÁNÍ NA KATAPULT
hud-waypoint-reached = Waypoint { $waypoint } dosažen
hud-crew-landing = Pilot: přiblížení na přistání
hud-crew-takeoff = Pilot: vzlet
hud-select-camera = VYBERTE KAMERU
hud-open-bay = OTEVŘETE ŠACHTU
hud-camera-page = STRANA { $page }
hud-target-in-view-shoot = CÍL V ZÁBĚRU - FOTO
hud-target-in-view = CÍL V ZÁBĚRU
hud-aim-at-target = NAMIŘTE NA CÍL
hud-photo = FOTO { $state }
hud-rearmed = Přezbrojeno a natankováno
hud-jett-select = Zvolte závěsník k odhození
hud-jettisoned = Závěsník { $station } odhozen
hud-jett-off = Selektivní odhoz vypnut
hud-jett-station = Odhoz: závěsník { $station } { $store }
hud-iff = Dotaz IFF
hud-observing = Pozorování - misi ukončíte z menu
hud-landed-rearm = Přistáno - přezbrojte nebo ukončete bojový let
hud-divert-accept = Přesměrování: { $title } - { $key } pro přijetí
hud-objective-achieved = Cíl splněn

## Překryv konce mise

end-accomplished = splněn
end-not-accomplished = nesplněn
end-primary = Hlavní cíl { $result }
end-secondary = Vedlejší cíl { $result }
end-kills = Sestřely: { $air } letadel, { $ground } pozemních cílů
end-time = Čas mise { $time }
end-damage = Poškození: { $hits } zásahů
end-training = Cvičná mise

## Panel sestřeleného pilota

csar-flare = SIGNÁLNÍ RAKETA
csar-faster = RYCHLEJI
csar-normal = NORMÁLNÍ ČAS
csar-skip = PŘESKOČIT EVAKUACI
csar-parachute = PADÁK OTEVŘEN
csar-on-ground = NA ZEMI
csar-down = NA ZEMI V NEPŘÁTELSKÉM ÚZEMÍ
csar-pickup = ZÁCHRANA   UH-60 NAD NÁMI - VYZVEDNUTÍ
csar-inbound = ZÁCHRANA   UH-60 { $km } KM { $direction } - LETÍ K VÁM
csar-fire-flare = ZÁCHRANA   UH-60 { $km } KM { $direction } - AŽ BUDE BLÍZKO, VYPALTE SIGNÁLNÍ RAKETU
csar-enemy = NEPŘÍTEL    { $count } HIND, NEJBLIŽŠÍ { $km } KM
csar-flares = SIGNÁLNÍ RAKETY   { $count }      NA ZEMI { $time }

## Oznámení kooperace na panelu (src/player_notices.rs), poznámka konzole protivzdušné obrany

notice-joined = { $pilot } se připojil
notice-left = { $pilot } odešel
notice-lost-connection = { $pilot } ztratil spojení
st-select-track = Nejprve vyberte stopu
hud-auto-hover = AUTOMATICKÉ VISENÍ
hud-auto-start-on = AUTOMATICKÉ SPUŠTĚNÍ
hud-auto-start-off = AUTOMATICKÉ SPUŠTĚNÍ VYP
hud-auto-start-done = MOTORY BĚŽÍ
hud-hover-too-fast = PŘÍLIŠ RYCHLE NA VISENÍ (NAD { $knots } KT)
csar-abort = PŘERUŠIT
radio-wing-title = WINGMAN
radio-wing-engage = Napadni můj cíl
radio-wing-sams = Napadni SAM
radio-wing-cover = Kryj mě
radio-wing-rejoin = Připoj se
radio-wing-rtb = Návrat na základnu
radio-wing-trail = Za mnou
radio-wing-spread = Vedle mě
radio-wing-ground = Napadni pozemní cíle
radio-wing-air = Napadni vzdušné cíle
radio-wing-type = Napadni tento typ cílů
radio-wing-callsign = Dvojka
radio-menu-title = RÁDIO
radio-station-wingman = Wingman
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Vyžádat situaci
radio-awacs-bogey-dope = Nejbližší nepřítel
radio-awacs-reinforce = Vyžádat posily
radio-awacs-nearest-base = Nejbližší vlastní základna
radio-atc-title = ATC
radio-atc-approach = Vyžádat přiblížení
radio-atc-weather = Vyžádat počasí
radio-station-ground = Pozemní obsluha
radio-ground-power = Připojit pozemní zdroj
radio-ground-air = Připojit spouštěcí vzduch
radio-ground-disconnect = Odpojit
hud-ground-power = OBSLUHA: ZDROJ PŘIPOJEN
hud-ground-air = OBSLUHA: VZDUCH PŘIPOJEN
hud-ground-disconnected = OBSLUHA: ODPOJENO
radio-panel-hint = DOTYK + SPOUŠŤ, NEBO PÁČKA: NAHORU/DOLŮ, VPRAVO = VOLAT, VLEVO = ZPĚT
