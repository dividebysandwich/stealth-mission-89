# Správy hry na HUD a v 2D prekryvoch letu (src/hud, src/combat.rs, src/csar_view.rs,
# src/campaign). HUD ich vykresľuje veľkými písmenami bez diakritiky; vlastné výrazy
# avioniky (CCIP, THR, KM, MAX...) zostávajú po anglicky.

hud-no-ejection-seat = ŽIADNE VYSTRELOVACIE SEDADLO
hud-catapult-power = PLNÝ VÝKON NA ŠTART
hud-catapult-wait = ČAKANIE NA KATAPULT
hud-waypoint-reached = Waypoint { $waypoint } dosiahnutý
hud-crew-landing = Pilot: priblíženie na pristátie
hud-crew-takeoff = Pilot: vzlet
hud-select-camera = VYBERTE KAMERU
hud-open-bay = OTVORTE ŠACHTU
hud-camera-page = STRANA { $page }
hud-target-in-view-shoot = CIEĽ V ZÁBERE - FOTO
hud-target-in-view = CIEĽ V ZÁBERE
hud-aim-at-target = NAMIERTE NA CIEĽ
hud-photo = FOTO { $state }
hud-rearmed = Prezbrojené a natankované
hud-jett-select = Zvoľte závesník na odhodenie
hud-jettisoned = Závesník { $station } odhodený
hud-jett-off = Selektívny odhoz vypnutý
hud-jett-station = Odhoz: závesník { $station } { $store }
hud-iff = Dopyt IFF
hud-observing = Pozorovanie - misiu ukončíte z ponuky
hud-landed-rearm = Pristáli ste - prezbrojte sa alebo ukončite bojový let
hud-divert-accept = Presmerovanie: { $title } - { $key } na prijatie
hud-objective-achieved = Cieľ splnený

## Prekryv konca misie

end-accomplished = splnený
end-not-accomplished = nesplnený
end-primary = Hlavný cieľ { $result }
end-secondary = Vedľajší cieľ { $result }
end-kills = Zostrely: { $air } lietadiel, { $ground } pozemných cieľov
end-time = Čas misie { $time }
end-damage = Poškodenie: { $hits } zásahov
end-training = Cvičná misia

## Panel zostreleného pilota

csar-flare = SIGNÁLNA RAKETA
csar-faster = RÝCHLEJŠIE
csar-normal = NORMÁLNY ČAS
csar-skip = PRESKOČIŤ EVAKUÁCIU
csar-parachute = PADÁK OTVORENÝ
csar-on-ground = NA ZEMI
csar-down = NA ZEMI V NEPRIATEĽSKOM ÚZEMÍ
csar-pickup = ZÁCHRANA   UH-60 NAD VAMI - VYZDVIHNUTIE
csar-inbound = ZÁCHRANA   UH-60 { $km } KM { $direction } - LETÍ K VÁM
csar-fire-flare = ZÁCHRANA   UH-60 { $km } KM { $direction } - AK BUDE BLÍZKO, VYPÁĽTE SIGNÁLNU RAKETU
csar-enemy = NEPRIATEĽ    { $count } HIND, NAJBLIŽŠÍ { $km } KM
csar-flares = SIGNÁLNE RAKETY   { $count }      NA ZEMI { $time }

## Oznámenia kooperácie na paneli (src/player_notices.rs), poznámka konzoly protivzdušnej obrany

notice-joined = { $pilot } sa pripojil
notice-left = { $pilot } odišiel
notice-lost-connection = { $pilot } stratil spojenie
st-select-track = Najprv vyberte stopu
hud-auto-hover = AUTOMATICKÉ VISENIE
hud-auto-start-on = AUTOMATICKÉ SPUSTENIE
hud-auto-start-off = AUTOMATICKÉ SPUSTENIE VYP
hud-auto-start-done = MOTORY BEŽIA
hud-hover-too-fast = PRÍLIŠ RÝCHLO NA VISENIE (NAD { $knots } KT)
csar-abort = PRERUŠIŤ
radio-wing-title = WINGMAN
radio-wing-engage = Napadni môj cieľ
radio-wing-sams = Napadni SAM
radio-wing-cover = Kry ma
radio-wing-rejoin = Pripoj sa
radio-wing-rtb = Návrat na základňu
radio-wing-trail = Za mnou
radio-wing-spread = Vedľa mňa
radio-wing-ground = Napadni pozemné ciele
radio-wing-air = Napadni vzdušné ciele
radio-wing-type = Napadni tento typ cieľov
radio-wing-callsign = Dvojka
radio-menu-title = RÁDIO
radio-station-wingman = Wingman
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Vyžiadať situáciu
radio-awacs-bogey-dope = Najbližší nepriateľ
radio-awacs-reinforce = Vyžiadať posily
radio-awacs-nearest-base = Najbližšia vlastná základňa
radio-atc-title = ATC
radio-atc-approach = Vyžiadať priblíženie
radio-atc-weather = Vyžiadať počasie
radio-station-ground = Pozemná obsluha
radio-ground-power = Pripojiť pozemný zdroj
radio-ground-air = Pripojiť spúšťací vzduch
radio-ground-disconnect = Odpojiť
hud-ground-power = OBSLUHA: ZDROJ PRIPOJENÝ
hud-ground-air = OBSLUHA: VZDUCH PRIPOJENÝ
hud-ground-disconnected = OBSLUHA: ODPOJENÉ
radio-panel-hint = DOTYK + SPÚŠŤ, ALEBO PÁKA: HORE/DOLE, VPRAVO = VOLAŤ, VĽAVO = SPÄŤ
