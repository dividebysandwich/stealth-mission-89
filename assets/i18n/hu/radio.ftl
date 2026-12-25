## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Torony
atc-station-ground = { $base } Gurító
atc-station-approach = { $base } Megközelítés
atc-station-departure = { $base } Indulás
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = szélcsend
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = szél { $from } fok, { $knots } csomó
atc-wind-gusting = szél { $from } fok, { $knots } csomó, lökésekben { $gust }
atc-visibility-good = látástávolság legalább 10 kilométer
atc-visibility = látástávolság { $km } kilométer
# $feet: cloud base.
atc-ceiling = felhőalap { $feet } láb
atc-sky-clear = derült ég
atc-field-ifr = a repülőtéren IFR körülmények
atc-field-vfr = a repülőtéren VFR körülmények
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = északra
atc-northeast = északkeletre
atc-east = keletre
atc-southeast = délkeletre
atc-south = délre
atc-southwest = délnyugatra
atc-west = nyugatra
atc-northwest = északnyugatra

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Bármely állomás, { $callsign }, rádiópróba
atc-request-weather = { $station }, { $callsign }, időjárást kérek
atc-request-approach = { $station }, { $callsign }, megközelítést kérek
atc-request-vectors = { $station }, { $callsign }, vektorokat kérek
atc-ready-taxi = { $station }, { $callsign }, gurulásra kész
atc-ready-pad = { $station }, { $callsign }, indulásra kész a leszállóhelyről
atc-ready-runway = { $station }, { $callsign }, indulásra kész, futópálya { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } mérföldre { $direction }, közeledem
atc-inbound-land = { $station }, { $callsign }, { $miles } mérföldre { $direction }, közeledem leszálláshoz
atc-straight-in = { $station }, { $callsign }, egyenes megközelítés, { $miles } mérföld, futó kint
atc-initial = { $station }, { $callsign }, kezdőpont, futópálya { $runway }
atc-base = { $callsign }, harmadik fal, futó kint
atc-runway-in-sight = { $callsign }, látom a pályát

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, Ön a földön van, ismételje meg felszállás után
atc-radar-contact = { $callsign }, radarkapcsolat, folytassa
atc-vectors = { $callsign }, radarkapcsolat, { $base } bázistól { $miles } mérföldre { $direction }, tartson { $heading } irányt, jelentkezzen { $report } mérföldnél
atc-taxi = { $callsign }, gurulás engedélyezve, futópálya { $runway }, { $wind }
atc-line-up = { $callsign }, futópálya { $runway }, sorakozzon fel és várjon, forgalom a végső egyenesen
atc-takeoff-pad = { $callsign }, { $wind }, felszállás engedélyezve
atc-takeoff = { $callsign }, { $wind }, futópálya { $runway }, felszállás engedélyezve
atc-frequency-change = { $callsign }, frekvenciaváltás engedélyezve
atc-departed = { $callsign }, radarkapcsolat, emelkedjen a repülési terv szerint, folytassa saját navigációval
atc-closed-divert = { $callsign }, { $base } bázis zárva, kitérő repülőtér: { $divert }, irány { $heading }, { $miles } mérföld
atc-closed-no-divert = { $callsign }, { $base } bázis zárva, nincs kitérő repülőtér, szálljon le saját belátása szerint
atc-cleared-helipad = { $callsign }, leszállás a helikopter-leszállóhelyre engedélyezve
atc-expect-gca = { $callsign }, radarkapcsolat, { $miles } mérföldre { $direction }, számítson GCA megközelítésre, futópálya { $runway }, tartson { $heading } irányt
atc-descend = süllyedjen 2000-re és tartsa
atc-expect-overhead = { $callsign }, radarkapcsolat, { $miles } mérföldre { $direction }, számítson overhead megközelítésre, futópálya { $runway }, jelentse a kezdőpontot
atc-service-terminated = { $callsign }, radarszolgáltatás vége
atc-break = { $callsign }, futópálya { $runway }, break a pályaszámoknál, jelentse a harmadik falat, futó kint
atc-break-number-two = { $callsign }, futópálya { $runway }, Ön a kettes, break a pályaszámoknál, jelentse a harmadik falat, futó kint
atc-go-around-gear = { $callsign }, átstartolni, átstartolni, a futóműve nincs kiengedve
atc-check-gear = { $callsign }, ellenőrizze: futó kint
atc-missed-approach = { $callsign }, megszakított megközelítés, tartsa a pályairányt, emelkedjen 2000-re és tartsa
atc-re-enter = { $callsign }, térjen vissza a kezdőpontra
atc-continue = { $callsign }, folytassa, forgalom a pályán
atc-cleared-land = { $callsign }, { $wind }, futópálya { $runway }, leszállás engedélyezve
atc-go-around-traffic = { $callsign }, átstartolni, forgalom a pályán
atc-welcome = { $callsign }, üdv itthon
atc-welcome-taxi = { $callsign }, üdv itthon, guruljon az állóhelyre
atc-turn-right = { $callsign }, forduljon jobbra, irány { $heading }
atc-turn-left = { $callsign }, forduljon balra, irány { $heading }
atc-established = { $callsign }, irányon, { $miles } mérföld a földet érésig, a futónak kint kell lennie, a siklópályán kezdje meg a süllyedést
atc-too-far = { $callsign }, túlságosan letért az irányról, emelkedjen 2000-re és tartsa
atc-decision-height = { $callsign }, elhatározási magasság, látja a pályát?
atc-too-low = { $callsign }, túl alacsonyan van, azonnal emelkedjen

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } mérföld a földet érésig
atc-on-course = irányon
atc-slightly-right = kissé jobbra az iránytól, forduljon { $heading } irányra
atc-right = jobbra az iránytól, forduljon { $heading } irányra
atc-slightly-left = kissé balra az iránytól, forduljon { $heading } irányra
atc-left = balra az iránytól, forduljon { $heading } irányra
atc-on-glidepath = siklópályán
atc-well-above = jóval a siklópálya felett
atc-slightly-above = kissé a siklópálya felett
atc-slightly-below = kissé a siklópálya alatt
atc-below = siklópálya alatt, módosítsa a süllyedési sebességet
atc-check-wheels = ellenőrizze: futó kint
atc-continue-traffic = folytassa, forgalom a pályán
atc-cleared-runway = { $wind }, futópálya { $runway }, leszállás engedélyezve

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = légi helyzetképet kérek
awacs-request-bogey-dope = bogey dope
awacs-request-support = vadásztámogatást kérek
awacs-request-base = kérem a legközelebbi baráti repülőteret
awacs-divert = { $callsign }, { $station }, átirányítás: { $mission }, vette?
awacs-wilco = { $station }, { $callsign }, wilco, átirányulok

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = csoport, irányszög { $bearing }, { $miles } mérföld
awacs-low = alacsonyan
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = ellenséges
awacs-hostile-helicopters = ellenséges helikopterek
awacs-contacts = { $count } kontakt
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = a légtér tiszta
awacs-single = egyetlen { $group }
awacs-groups = { $count } csoport
awacs-nearest = legközelebbi { $group }
awacs-next = következő { $group }
awacs-third = harmadik { $group }
awacs-bogey-dope = bogey dope
awacs-clean = tiszta
awacs-field = a legközelebbi baráti repülőtér: { $base }, irányszög { $bearing }, { $miles } mérföld
awacs-deck = a legközelebbi baráti fedélzet: { $base }, irányszög { $bearing }, { $miles } mérföld
awacs-no-field = negatív, nincs nyitva baráti repülőtér
awacs-primary-destroyed = jó hatás, elsődleges cél megsemmisítve
awacs-secondary-destroyed = jó hatás, másodlagos cél megsemmisítve
awacs-splash = vettem, splash one
awacs-splash-clean = splash one, a légtér tiszta

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] egy { $aircraft }
        [2] egy pár { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = vettem, riasztva: { $fighters }, indulási hely: { $base }, { $miles } mérföldre Öntől
awacs-scrambling = vettem, riasztva: { $fighters }
awacs-committing = vettem, Önhöz tart: { $fighters }, távolság { $miles } mérföld
awacs-en-route = a segítség már úton van
awacs-unable = negatív, nincs elérhető vadászgép

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles kontakt, jelentse a ball-t.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Átstartolni, átstartolni.
lso-wave-off-gear = Átstartolni, átstartolni. Futómű.
lso-wave-off-foul-deck = Átstartolni, átstartolni. Foglalt fedélzet.
lso-power = Gázt.
lso-low = Alacsony.
lso-high = Magas.
lso-come-left = Jöjjön balra.
lso-right-lineup = Jobbra, a középvonalra.
lso-fast = Gyors.
lso-slow = Lassú.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = MEGSEMMISÍTVE
