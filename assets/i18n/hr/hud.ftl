# Poruke igre na HUD-u i 2D zaslonima leta (src/hud, src/combat.rs, src/csar_view.rs,
# src/campaign). HUD ih crta velikim slovima bez dijakritika; riječi avionike (CCIP, THR,
# KM, MAX...) ostaju na engleskom.

hud-no-ejection-seat = NEMA IZBACIVOG SJEDALA
hud-catapult-power = PUNA SNAGA ZA LANSIRANJE
hud-catapult-wait = ČEKANJE NA KATAPULT
hud-waypoint-reached = Waypoint { $waypoint } dosegnut
hud-crew-landing = Pilot: prilaz za slijetanje
hud-crew-takeoff = Pilot: polijetanje
hud-select-camera = ODABERITE KAMERU
hud-open-bay = OTVORITE SPREMNIK
hud-camera-page = STRANICA { $page }
hud-target-in-view-shoot = CILJ U VIDU - SNIMITE
hud-target-in-view = CILJ U VIDU
hud-aim-at-target = ZAUZMITE CILJ
hud-photo = FOTO { $state }
hud-rearmed = Naoružan i napunjen gorivom
hud-jett-select = Odaberite nosač za odbacivanje
hud-jettisoned = Nosač { $station } odbačen
hud-jett-off = Selektivno odbacivanje isključeno
hud-jett-station = Odbacivanje: nosač { $station } { $store }
hud-iff = IFF upit
hud-observing = Promatranje - misiju završite iz izbornika
hud-landed-rearm = Sletjeli ste - naoružajte se ili završite borbeni let
hud-divert-accept = Preusmjeravanje: { $title } - { $key } za prihvat
hud-objective-achieved = Cilj postignut

## Zaslon završetka misije

end-accomplished = izvršen
end-not-accomplished = nije izvršen
end-primary = Glavni cilj: { $result }
end-secondary = Sporedni cilj: { $result }
end-kills = Uništeno: zrakoplova { $air }, ciljeva na tlu { $ground }
end-time = Trajanje misije { $time }
end-damage = Oštećenja: pogodaka { $hits }
end-training = Vježbovna misija

## Ploča oborenog pilota

csar-flare = SIGNALNA RAKETA
csar-faster = BRŽE
csar-normal = NORMALNO VRIJEME
csar-skip = PRESKOČI IZVLAČENJE
csar-parachute = PADOBRAN OTVOREN
csar-on-ground = NA TLU
csar-down = PALI STE NA NEPRIJATELJSKOM PODRUČJU
csar-pickup = SPAŠAVANJE   UH-60 IZNAD - PREUZIMANJE
csar-inbound = SPAŠAVANJE   UH-60 { $km } KM { $direction } - NA PUTU
csar-fire-flare = SPAŠAVANJE   UH-60 { $km } KM { $direction } - ISPALITE SIGNALNU RAKETU KAD BUDE BLIZU
csar-enemy = NEPRIJATELJ    HIND: { $count }, NAJBLIŽI { $km } KM
csar-flares = SIGNALNE RAKETE   { $count }      NA TLU { $time }

## Obavijesti kooperacije na ploči, napomena konzole protuzračne obrane

notice-joined = { $pilot } se pridružio
notice-left = { $pilot } je otišao
notice-lost-connection = { $pilot } je izgubio vezu
st-select-track = Prvo odaberite trag
hud-auto-hover = AUTOMATSKO LEBDENJE
hud-auto-start-on = AUTOMATSKO POKRETANJE
hud-auto-start-off = AUTOMATSKO POKRETANJE ISKLJUČENO
hud-auto-start-done = MOTORI RADE
hud-hover-too-fast = PREBRZO ZA LEBDENJE (IZNAD { $knots } KT)
csar-abort = PREKINI
radio-wing-title = PRATITELJ
radio-wing-engage = Napadni moj cilj
radio-wing-sams = Napadni SAM
radio-wing-cover = Pokrij me
radio-wing-rejoin = Priključi se
radio-wing-rtb = Povratak u bazu
radio-wing-trail = U koloni
radio-wing-spread = Uz mene
radio-wing-ground = Napadni zemaljske ciljeve
radio-wing-air = Napadni zračne ciljeve
radio-wing-type = Napadni ovu vrstu ciljeva
radio-wing-callsign = Dvojka
radio-menu-title = RADIO
radio-station-wingman = Pratitelj
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Zatraži sliku
radio-awacs-bogey-dope = Najbliži neprijatelj
radio-awacs-reinforce = Zatraži pojačanje
radio-awacs-nearest-base = Najbliža prijateljska baza
radio-atc-title = ATC
radio-atc-approach = Zatraži prilaz
radio-atc-weather = Zatraži vrijeme
radio-station-ground = Zemaljska posada
radio-ground-power = Priključi zemaljsko napajanje
radio-ground-air = Priključi zrak za pokretanje
radio-ground-disconnect = Odspoji
hud-ground-power = ZEMLJA: NAPAJANJE
hud-ground-air = ZEMLJA: ZRAK
hud-ground-disconnected = ZEMLJA: ODSPOJENO
radio-panel-hint = DODIR + OKIDAČ, ILI PALICA: GORE/DOLJE, DESNO = POZOVI, LIJEVO = NATRAG
