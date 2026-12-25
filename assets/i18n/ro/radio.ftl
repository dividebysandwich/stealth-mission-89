## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Turn
atc-station-ground = { $base } Sol
atc-station-approach = { $base } Apropiere
atc-station-departure = { $base } Plecare
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = vânt calm
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vânt { $from } cu { $knots } { $knots ->
        [one] nod
       *[few] noduri
        [other] de noduri
    }
atc-wind-gusting = vânt { $from } cu { $knots } { $knots ->
        [one] nod
       *[few] noduri
        [other] de noduri
    }, rafale { $gust }
atc-visibility-good = vizibilitate 10 kilometri sau mai mult
atc-visibility = vizibilitate { $km } { $km ->
        [one] kilometru
       *[few] kilometri
        [other] de kilometri
    }
# $feet: cloud base.
atc-ceiling = plafon { $feet }
atc-sky-clear = cer senin
atc-field-ifr = aerodrom în condiții IFR
atc-field-vfr = aerodrom în condiții VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = la nord
atc-northeast = la nord-est
atc-east = la est
atc-southeast = la sud-est
atc-south = la sud
atc-southwest = la sud-vest
atc-west = la vest
atc-northwest = la nord-vest

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Orice stație, { $callsign }, control radio
atc-request-weather = { $station }, { $callsign }, solicit vremea
atc-request-approach = { $station }, { $callsign }, solicit apropierea
atc-request-vectors = { $station }, { $callsign }, solicit vectorizare
atc-ready-taxi = { $station }, { $callsign }, gata de rulare
atc-ready-pad = { $station }, { $callsign }, gata de decolare de pe heliport
atc-ready-runway = { $station }, { $callsign }, gata de decolare, pista { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    } { $direction }, în apropiere
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    } { $direction }, vin la aterizare
atc-straight-in = { $station }, { $callsign }, finală directă de { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    }, tren scos
atc-initial = { $station }, { $callsign }, în inițial, pista { $runway }
atc-base = { $callsign }, în bază, tren scos
atc-runway-in-sight = { $callsign }, pista în vedere

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, sunteți la sol, repetați după decolare
atc-radar-contact = { $callsign }, contact radar, continuați
atc-vectors = { $callsign }, contact radar, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    } { $direction } de { $base }, luați cap { $heading }, raportați la { $report } { $report ->
        [one] milă
       *[few] mile
        [other] de mile
    }
atc-taxi = { $callsign }, rulați la pista { $runway }, { $wind }
atc-line-up = { $callsign }, pista { $runway }, aliniați și așteptați, trafic în finală
atc-takeoff-pad = { $callsign }, { $wind }, autorizat decolarea
atc-takeoff = { $callsign }, { $wind }, pista { $runway }, autorizat decolarea
atc-frequency-change = { $callsign }, schimbarea frecvenței aprobată
atc-departed = { $callsign }, contact radar, urcați conform planului de zbor, reluați navigația proprie
atc-closed-divert = { $callsign }, aerodromul { $base } este închis, degajați la { $divert }, cap { $heading }, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    }
atc-closed-no-divert = { $callsign }, aerodromul { $base } este închis, nu există aerodrom de rezervă, aterizați la latitudinea dumneavoastră
atc-cleared-helipad = { $callsign }, autorizat aterizarea pe heliport
atc-expect-gca = { $callsign }, contact radar, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    } { $direction }, așteptați GCA pista { $runway }, luați cap { $heading }
atc-descend = coborâți și mențineți 2.000
atc-expect-overhead = { $callsign }, contact radar, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    } { $direction }, așteptați intrare pe la verticală pista { $runway }, raportați inițialul
atc-service-terminated = { $callsign }, serviciul radar încheiat
atc-break = { $callsign }, pista { $runway }, break la prag, raportați în bază, tren scos
atc-break-number-two = { $callsign }, pista { $runway }, numărul doi, break la prag, raportați în bază, tren scos
atc-go-around-gear = { $callsign }, întrerupeți aterizarea, întrerupeți aterizarea, aveți trenul escamotat
atc-check-gear = { $callsign }, verificați trenul scos
atc-missed-approach = { $callsign }, apropiere întreruptă, mențineți capul pistei, urcați și mențineți 2.000
atc-re-enter = { $callsign }, reintrați în inițial
atc-continue = { $callsign }, continuați, trafic pe pistă
atc-cleared-land = { $callsign }, { $wind }, pista { $runway }, autorizat aterizarea
atc-go-around-traffic = { $callsign }, întrerupeți aterizarea, trafic pe pistă
atc-welcome = { $callsign }, bine ați revenit
atc-welcome-taxi = { $callsign }, bine ați revenit, rulați la parcare
atc-turn-right = { $callsign }, virați dreapta, cap { $heading }
atc-turn-left = { $callsign }, virați stânga, cap { $heading }
atc-established = { $callsign }, pe ax, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    } până la contact, trenul trebuie să fie scos, începeți coborârea pe pantă
atc-too-far = { $callsign }, prea departe de ax, urcați și mențineți 2.000
atc-decision-height = { $callsign }, la înălțimea de decizie, confirmați pista în vedere?
atc-too-low = { $callsign }, prea jos, urcați imediat

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    } până la contact
atc-on-course = pe ax
atc-slightly-right = ușor la dreapta axului, virați cap { $heading }
atc-right = la dreapta axului, virați cap { $heading }
atc-slightly-left = ușor la stânga axului, virați cap { $heading }
atc-left = la stânga axului, virați cap { $heading }
atc-on-glidepath = pe pantă
atc-well-above = mult deasupra pantei
atc-slightly-above = ușor deasupra pantei
atc-slightly-below = ușor sub pantă
atc-below = sub pantă, corectați rata de coborâre
atc-check-wheels = verificați trenul scos
atc-continue-traffic = continuați, trafic pe pistă
atc-cleared-runway = { $wind }, autorizat aterizarea pista { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = solicit situația
awacs-request-bogey-dope = bogey dope
awacs-request-support = solicit sprijin de vânătoare
awacs-request-base = solicit cea mai apropiată bază prietenă
awacs-divert = { $callsign }, { $station }, redirecționare: { $mission }, cum ați recepționat?
awacs-wilco = { $station }, { $callsign }, wilco, mă redirecționez

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grup la relevment { $bearing }, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    }
awacs-low = jos
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = ostil
awacs-hostile-helicopters = elicoptere ostile
awacs-contacts = { $count } { $count ->
        [one] contact
       *[few] contacte
        [other] de contacte
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = situație curată
awacs-single = un singur { $group }
awacs-groups = { $count } { $count ->
        [one] grup
       *[few] grupuri
        [other] de grupuri
    }
awacs-nearest = cel mai apropiat { $group }
awacs-next = următorul { $group }
awacs-third = al treilea { $group }
awacs-bogey-dope = bogey dope
awacs-clean = curat
awacs-field = cea mai apropiată bază prietenă: { $base }, relevment { $bearing }, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    }
awacs-deck = cea mai apropiată punte prietenă: { $base }, relevment { $bearing }, { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    }
awacs-no-field = negativ, nicio bază prietenă deschisă
awacs-primary-destroyed = efect bun, ținta principală distrusă
awacs-secondary-destroyed = efect bun, ținta secundară distrusă
awacs-splash = recepționat, splash one
awacs-splash-clean = splash one, situație curată

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] un { $aircraft }
        [2] o pereche de { $aircraft }
        [one] { $count } { $aircraft }
       *[few] { $count } { $aircraft }
        [other] { $count } de { $aircraft }
    }
awacs-scrambling-from = recepționat, { $fighters } decolează de la { $base }, la { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    } de dumneavoastră
awacs-scrambling = recepționat, { $fighters } decolează de alarmă
awacs-committing = recepționat, { $fighters } se îndreaptă spre dumneavoastră, distanță { $miles } { $miles ->
        [one] milă
       *[few] mile
        [other] de mile
    }
awacs-en-route = ajutorul este deja pe drum
awacs-unable = negativ, niciun avion de vânătoare disponibil

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles în contact, anunță bila.
lso-ball = { $callsign }, bila, { $fuel }.
lso-roger = Recepționat, bila.
lso-wave-off = Întrerupe, întrerupe.
lso-wave-off-gear = Întrerupe, întrerupe. Trenul.
lso-wave-off-foul-deck = Întrerupe, întrerupe. Punte ocupată.
lso-power = Gaze.
lso-low = Ești jos.
lso-high = Ești sus.
lso-come-left = Vino la stânga.
lso-right-lineup = Dreapta pe ax.
lso-fast = Ai viteză mare.
lso-slow = Ai viteză mică.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = DISTRUS
