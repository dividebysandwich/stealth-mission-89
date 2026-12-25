## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Turm
atc-station-ground = { $base } Rollkontrolle
atc-station-approach = { $base } Anflug
atc-station-departure = { $base } Abflug
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = Wind still
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = Wind { $from } Grad, { $knots } Knoten
atc-wind-gusting = Wind { $from } Grad, { $knots } Knoten, in Böen { $gust }
atc-visibility-good = Sicht 10 Kilometer oder mehr
atc-visibility = Sicht { $km } Kilometer
# $feet: cloud base.
atc-ceiling = Wolkenuntergrenze { $feet }
atc-sky-clear = wolkenlos
atc-field-ifr = Platz ist IFR
atc-field-vfr = Platz ist VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = nördlich
atc-northeast = nordöstlich
atc-east = östlich
atc-southeast = südöstlich
atc-south = südlich
atc-southwest = südwestlich
atc-west = westlich
atc-northwest = nordwestlich

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = An alle Stationen, { $callsign }, Funkprobe
atc-request-weather = { $station }, { $callsign }, erbitte Wetter
atc-request-approach = { $station }, { $callsign }, erbitte Anflug
atc-request-vectors = { $station }, { $callsign }, erbitte Radarführung
atc-ready-taxi = { $station }, { $callsign }, rollbereit
atc-ready-pad = { $station }, { $callsign }, abflugbereit am Landeplatz
atc-ready-runway = { $station }, { $callsign }, abflugbereit, Piste { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    } { $direction }, im Anflug
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    } { $direction }, im Anflug zur Landung
atc-straight-in = { $station }, { $callsign }, Direktanflug, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    }, Fahrwerk ausgefahren
atc-initial = { $station }, { $callsign }, Initial, Piste { $runway }
atc-base = { $callsign }, Queranflug, Fahrwerk ausgefahren
atc-runway-in-sight = { $callsign }, Piste in Sicht

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, Sie sind am Boden, rufen Sie erneut, wenn Sie in der Luft sind
atc-radar-contact = { $callsign }, Radarkontakt, weiter so
atc-vectors = { $callsign }, Radarkontakt, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    } { $direction } von { $base }, fliegen Sie Steuerkurs { $heading }, melden Sie bei { $report } { $report ->
        [one] Meile
       *[other] Meilen
    }
atc-taxi = { $callsign }, rollen Sie zur Piste { $runway }, { $wind }
atc-line-up = { $callsign }, Piste { $runway }, aufrollen und warten, Verkehr im Endanflug
atc-takeoff-pad = { $callsign }, { $wind }, Start frei
atc-takeoff = { $callsign }, { $wind }, Piste { $runway }, Start frei
atc-frequency-change = { $callsign }, Frequenzwechsel genehmigt
atc-departed = { $callsign }, Radarkontakt, steigen Sie gemäß Flugplan, Eigennavigation
atc-closed-divert = { $callsign }, { $base } ist geschlossen, weichen Sie nach { $divert } aus, Steuerkurs { $heading }, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    }
atc-closed-no-divert = { $callsign }, { $base } ist geschlossen, kein Ausweichplatz, landen Sie nach eigenem Ermessen
atc-cleared-helipad = { $callsign }, Landung auf dem Hubschrauberlandeplatz frei
atc-expect-gca = { $callsign }, Radarkontakt, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    } { $direction }, erwarten Sie GCA Piste { $runway }, fliegen Sie Steuerkurs { $heading }
atc-descend = sinken Sie auf 2.000 und halten
atc-expect-overhead = { $callsign }, Radarkontakt, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    } { $direction }, erwarten Sie Overhead Piste { $runway }, melden Sie Initial
atc-service-terminated = { $callsign }, Radardienst beendet
atc-break = { $callsign }, Piste { $runway }, Break an der Schwelle, melden Sie Queranflug, Fahrwerk ausfahren
atc-break-number-two = { $callsign }, Piste { $runway }, Nummer zwei, Break an der Schwelle, melden Sie Queranflug, Fahrwerk ausfahren
atc-go-around-gear = { $callsign }, durchstarten, durchstarten, Ihr Fahrwerk ist eingefahren
atc-check-gear = { $callsign }, prüfen Sie Fahrwerk ausgefahren
atc-missed-approach = { $callsign }, Fehlanflug, fliegen Sie Pistenkurs, steigen Sie auf 2.000 und halten
atc-re-enter = { $callsign }, fliegen Sie erneut Initial an
atc-continue = { $callsign }, Anflug fortsetzen, Verkehr auf der Piste
atc-cleared-land = { $callsign }, { $wind }, Piste { $runway }, Landung frei
atc-go-around-traffic = { $callsign }, durchstarten, Verkehr auf der Piste
atc-welcome = { $callsign }, willkommen zurück
atc-welcome-taxi = { $callsign }, willkommen zurück, rollen Sie zur Parkposition
atc-turn-right = { $callsign }, drehen Sie rechts, Steuerkurs { $heading }
atc-turn-left = { $callsign }, drehen Sie links, Steuerkurs { $heading }
atc-established = { $callsign }, auf Anflugkurs, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    } bis zum Aufsetzen, Fahrwerk sollte ausgefahren sein, am Gleitpfad Sinkflug beginnen
atc-too-far = { $callsign }, zu weit vom Kurs ab, steigen Sie auf 2.000 und halten
atc-decision-height = { $callsign }, Entscheidungshöhe, melden Sie: Piste in Sicht?
atc-too-low = { $callsign }, zu tief, sofort steigen

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    } bis zum Aufsetzen
atc-on-course = auf Kurs
atc-slightly-right = leicht rechts vom Kurs, drehen Sie Steuerkurs { $heading }
atc-right = rechts vom Kurs, drehen Sie Steuerkurs { $heading }
atc-slightly-left = leicht links vom Kurs, drehen Sie Steuerkurs { $heading }
atc-left = links vom Kurs, drehen Sie Steuerkurs { $heading }
atc-on-glidepath = auf dem Gleitpfad
atc-well-above = deutlich über dem Gleitpfad
atc-slightly-above = leicht über dem Gleitpfad
atc-slightly-below = leicht unter dem Gleitpfad
atc-below = unter dem Gleitpfad, Sinkrate anpassen
atc-check-wheels = Fahrwerk prüfen
atc-continue-traffic = Anflug fortsetzen, Verkehr auf der Piste
atc-cleared-runway = { $wind }, Landung Piste { $runway } frei

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = erbitte Lagebild
awacs-request-bogey-dope = Bogey Dope
awacs-request-support = erbitte Jagdunterstützung
awacs-request-base = erbitte nächsten eigenen Platz
awacs-divert = { $callsign }, { $station }, Umleitung: { $mission }, wie verstanden?
awacs-wilco = { $station }, { $callsign }, wilco, leite um

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = Gruppe Peilung { $bearing }, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    }
awacs-low = tief
awacs-angels = Angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = feindlich
awacs-hostile-helicopters = feindliche Hubschrauber
awacs-contacts = { $count } { $count ->
        [one] Kontakt
       *[other] Kontakte
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = Picture clean
awacs-single = einzelne { $group }
awacs-groups = { $count } { $count ->
        [one] Gruppe
       *[other] Gruppen
    }
awacs-nearest = Nächste { $group }
awacs-next = Zweite { $group }
awacs-third = Dritte { $group }
awacs-bogey-dope = Bogey Dope
awacs-clean = clean
awacs-field = nächster eigener Platz { $base }, Peilung { $bearing }, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    }
awacs-deck = nächstes eigenes Deck { $base }, Peilung { $bearing }, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    }
awacs-no-field = negativ, kein eigener Platz offen
awacs-primary-destroyed = gute Wirkung, Primärziel zerstört
awacs-secondary-destroyed = gute Wirkung, Sekundärziel zerstört
awacs-splash = Verstanden, Splash one
awacs-splash-clean = Splash one, Picture clean

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] ein Jäger { $aircraft }
        [2] eine Rotte { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = Verstanden, Alarmstart ab { $base }: { $fighters }, { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    } von Ihnen
awacs-scrambling = Verstanden, Alarmstart: { $fighters }
awacs-committing = Verstanden, { $fighters } unterwegs zu Ihnen, noch { $miles } { $miles ->
        [one] Meile
       *[other] Meilen
    }
awacs-en-route = Hilfe ist bereits unterwegs
awacs-unable = negativ, keine Jäger verfügbar

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles hat Kontakt, Ball melden.
lso-ball = { $callsign }, Ball, { $fuel }.
lso-roger = Roger, Ball.
lso-wave-off = Durchstarten, durchstarten.
lso-wave-off-gear = Durchstarten, durchstarten. Fahrwerk.
lso-wave-off-foul-deck = Durchstarten, durchstarten. Deck nicht frei.
lso-power = Schub.
lso-low = Sie sind zu tief.
lso-high = Sie sind zu hoch.
lso-come-left = Nach links.
lso-right-lineup = Rechts zur Mittellinie.
lso-fast = Sie sind zu schnell.
lso-slow = Sie sind zu langsam.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = ZERSTÖRT
