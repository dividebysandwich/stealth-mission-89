## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Besatzung
crew-name-pilot = Pilot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Bordschütze

## The menu's lines: what the player says

radio-crew-route = Route...
radio-crew-altitude = Höhe...
radio-crew-pattern = Angriffsverfahren...
radio-crew-next-waypoint = Nächster Wegpunkt
radio-crew-prev-waypoint = Vorheriger Wegpunkt
radio-crew-direct-primary = Direkt zum Primärziel
radio-crew-direct-secondary = Direkt zum Sekundärziel
radio-crew-home = Bring uns nach Hause
radio-crew-orbit = Hier kreisen
radio-crew-noe = Runter auf NOE
radio-crew-low = Tief gehen
radio-crew-medium = Auf mittlere Höhe gehen
radio-crew-high = Hoch gehen
radio-crew-level = Horizontalangriff
radio-crew-dive = Sturzangriff
radio-crew-popup = Pop-up-Angriff
radio-crew-laydown = Laydown-Angriff
radio-crew-loft = Loft-Angriff
radio-crew-abort = Angriff abbrechen
radio-crew-attack-primary = Primärziel angreifen
radio-crew-attack-secondary = Sekundärziel angreifen
radio-crew-engage-air = Nächste Luftbedrohung bekämpfen
radio-crew-engage-ground = Nächste Bodenbedrohung bekämpfen
radio-crew-hold-fire = Feuer einstellen
radio-crew-resume = Weitermachen

## The AI pilot's answers and calls

crew-ack-waypoint = Verstanden, steuere Wegpunkt { $waypoint } an
crew-ack-direct-primary = Verstanden, direkt zum Primärziel
crew-ack-direct-secondary = Verstanden, direkt zum Sekundärziel
crew-ack-home = Verstanden, fliege nach Hause
crew-ack-orbit = Verstanden, kreise hier
crew-ack-noe = Verstanden, gehe runter in den Tiefstflug
crew-ack-low = Verstanden, gehe tief
crew-ack-medium = Verstanden, steige auf mittlere Höhe
crew-ack-high = Verstanden, gehe hoch
crew-ack-level = Verstanden, Horizontalangriff
crew-ack-dive = Verstanden, wir greifen im Sturzflug an
crew-ack-popup = Verstanden, Pop-up-Angriff
crew-ack-laydown = Verstanden, Laydown im Tiefflug
crew-ack-loft = Verstanden, wir werfen im Loft
crew-ack-abort = Verstanden, breche ab, zurück auf die Route
crew-ack-resume = Verstanden, mache weiter
crew-unable-no-point = Nicht möglich, kein solcher Punkt auf der Route
crew-unable-no-attack = Es läuft kein Angriff
crew-say-reached = Wegpunkt { $waypoint }, weiter auf der Route
crew-say-taking-off = Starte
crew-say-landing = Im Anflug zur Landung
crew-say-run-in = Zielanflug läuft
crew-say-bombs-away = Bomben los
crew-say-shrike-away = Shrike los
crew-say-again = Kein Abwurf, fliege noch einmal an
crew-say-off-target = Weg vom Ziel, zurück auf die Route
crew-say-target-destroyed = Ziel zerstört, zurück auf die Route
crew-say-engaging = Greife den Bandit an
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Rakete, breche nach links
crew-say-break-right = Rakete, breche nach rechts
crew-say-rolling-in = Kippe ab
crew-say-popping-up = Ziehe hoch zum Pop-up
crew-say-pulling-up = Ziehe hoch

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Verstanden, bearbeite das Primärziel
crew-ack-attack-secondary = Verstanden, bearbeite das Sekundärziel
crew-ack-engage-air = Verstanden, Bandit auf { $clock } Uhr, { $miles } Meilen
crew-ack-engage-ground = Verstanden, Bedrohung auf { $clock } Uhr, { $miles } Meilen
crew-ack-hold-fire = Stelle Feuer ein
crew-unable-primary-done = Das Primärziel ist erledigt
crew-unable-secondary-done = Das Sekundärziel ist erledigt
crew-unable-no-bandit = Kein Bandit auf dem Schirm
crew-unable-no-threat = Keine Bodenbedrohung in Sicht
crew-say-designated = Ziel markiert, { $clock } Uhr, { $miles } Meilen
crew-say-locked = Aufgeschaltet, { $clock } Uhr, { $miles } Meilen
crew-say-primary-destroyed = Primärziel zerstört
crew-say-secondary-destroyed = Sekundärziel zerstört
crew-say-splash = Splash one
crew-say-threat-destroyed = Ziel zerstört
crew-say-good-kill = Guter Abschuss
crew-say-good-hits = Gute Treffer
wing-say-splash = Splash one, schöner Schuss, Lead
wing-say-good-hits = Gute Treffer, Lead
crew-say-resuming = Mache weiter
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Außerhalb des Schwenkbereichs, dreh sie nach links
crew-say-bandit = Bandit, { $clock } Uhr, { $miles } Meilen
crew-say-spike = Spike, { $label }, { $clock } Uhr
crew-say-launch = Raketenstart, { $clock } Uhr
crew-say-contact = Kontakt, { $clock } Uhr, { $miles } Meilen, frage ab
crew-say-friendly = IFF meldet Freund, lasse von ihm ab
