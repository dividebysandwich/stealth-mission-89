# A játék üzenetei a HUD-on és a repülés 2D-s rávetítésein (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). A HUD ékezet nélküli nagybetűkkel rajzolja őket; az avionika
# saját szavai (CCIP, THR, KM, MAX...) angolul maradnak.

hud-no-ejection-seat = NINCS KATAPULTÜLÉS
hud-catapult-power = TELJES TOLÓERŐ AZ INDÍTÁSHOZ
hud-catapult-wait = VÁRAKOZÁS A KATAPULTRA
hud-waypoint-reached = Útpont { $waypoint } elérve
hud-crew-landing = Pilóta: leszállási megközelítés
hud-crew-takeoff = Pilóta: felszállás
hud-select-camera = VÁLASSZ KAMERÁT
hud-open-bay = NYISD KI A REKESZT
hud-camera-page = { $page }. OLDAL
hud-target-in-view-shoot = CÉLPONT LÁTHATÓ - FÉNYKÉP
hud-target-in-view = CÉLPONT LÁTHATÓ
hud-aim-at-target = CÉLOZD A CÉLPONTOT
hud-photo = FÉNYKÉP { $state }
hud-rearmed = Újrafegyverezve és feltankolva
hud-jett-select = Válassza ki a ledobandó függesztési pontot
hud-jettisoned = { $station }. függesztési pont ledobva
hud-jett-off = Szelektív ledobás ki
hud-jett-station = Ledobás: { $station }. pont { $store }
hud-iff = IFF lekérdezés
hud-observing = Megfigyelés - a küldetést a menüben fejezheted be
hud-landed-rearm = Leszállt - fegyverezz újra, vagy fejezd be a bevetést
hud-divert-accept = Átirányítás: { $title } - { $key } az elfogadáshoz
hud-objective-achieved = Cél teljesítve

## A küldetés végi rávetítés

end-accomplished = teljesítve
end-not-accomplished = nem teljesítve
end-primary = Elsődleges cél: { $result }
end-secondary = Másodlagos cél: { $result }
end-kills = Lelövések: { $air } gép, { $ground } földi célpont
end-time = Küldetési idő: { $time }
end-damage = Sérülés: { $hits } találat
end-training = Gyakorló küldetés

## A lelőtt pilóta panelje

csar-flare = JELZŐFÁKLYA
csar-faster = GYORSABBAN
csar-normal = NORMÁL IDŐ
csar-skip = KIMENTÉS KIHAGYÁSA
csar-parachute = EJTŐERNYŐ KINYÍLT
csar-on-ground = A FÖLDÖN
csar-down = AZ ELLENSÉGES TERÜLETEN
csar-pickup = MENTÉS   UH-60 FELETTED - FELVÉTEL
csar-inbound = MENTÉS   UH-60 { $km } KM { $direction } - KÖZELEDIK
csar-fire-flare = MENTÉS   UH-60 { $km } KM { $direction } - LÖJ KI FÁKLYÁT, HA KÖZEL VAN
csar-enemy = ELLENSÉG    { $count } HIND, A LEGKÖZELEBBI { $km } KM
csar-flares = FÁKLYÁK   { $count }      A FÖLDÖN { $time } ÓTA

## Kooperatív értesítések a panelen (src/player_notices.rs), a légvédelmi konzol megjegyzése

notice-joined = { $pilot } csatlakozott
notice-left = { $pilot } kilépett
notice-lost-connection = { $pilot } elvesztette a kapcsolatot
st-select-track = Előbb válassz egy követett célt
hud-auto-hover = AUTOMATA LEBEGÉS
hud-auto-start-on = AUTOMATIKUS INDÍTÁS
hud-auto-start-off = AUTOMATIKUS INDÍTÁS KI
hud-auto-start-done = HAJTÓMŰVEK JÁRNAK
hud-hover-too-fast = TÚL GYORS A LEBEGÉSHEZ ({ $knots } KT FELETT)
csar-abort = MEGSZAKÍTÁS
radio-wing-title = KÍSÉRŐ
radio-wing-engage = Támadd a célomat
radio-wing-sams = Támadd a SAM-okat
radio-wing-cover = Fedezz
radio-wing-rejoin = Csatlakozz
radio-wing-rtb = Vissza a bázisra
radio-wing-trail = Mögöttem
radio-wing-spread = Mellettem
radio-wing-ground = Támadd a földi célokat
radio-wing-air = Támadd a légi célokat
radio-wing-type = Támadd ezt a céltípust
radio-wing-callsign = Kettes
radio-menu-title = RÁDIÓ
radio-station-wingman = Kísérő
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Légi helyzetkép kérése
radio-awacs-bogey-dope = Legközelebbi ellenség
radio-awacs-reinforce = Erősítés kérése
radio-awacs-nearest-base = Legközelebbi baráti bázis
radio-atc-title = ATC
radio-atc-approach = Megközelítés kérése
radio-atc-weather = Időjárás kérése
radio-station-ground = Földi személyzet
radio-ground-power = Földi áram csatlakoztatása
radio-ground-air = Indítólevegő csatlakoztatása
radio-ground-disconnect = Lecsatlakoztatás
hud-ground-power = FÖLD: ÁRAM BE
hud-ground-air = FÖLD: LEVEGŐ BE
hud-ground-disconnected = FÖLD: LECSATLAKOZTATVA
radio-panel-hint = ÉRINTÉS + RAVASZ, VAGY KAR: FEL/LE, JOBBRA = HÍVÁS, BALRA = VISSZA
