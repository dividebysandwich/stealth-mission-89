# Eigene Missionen: EIGENE MISSION im Hauptmenü, die Liste der Missionen des Spielers und der
# Missionseditor (src/custom_mission/) sowie das Briefing einer eigenen Mission
# (crates/stealth-mission/src/custom.rs).

## Hauptmenü

menu-custom-mission = EIGENE MISSION
    .facts =
        Selbst im Missionseditor gebaute Missionen
        Einheiten platzieren, ihre Routen festlegen, Ziele wählen
        Als Dateien speichern, exportieren und importieren

## Die Liste

cust-list-note = IHRE MISSIONEN
cust-none = Noch keine eigenen Missionen. Mit NEU eine bauen.
cust-unnamed = (unbenannt)
cust-row = { $theater } · { $date } { $time } · { $units } Einheiten
cust-row-issues = { $count ->
    [one] { $count } Punkt zu beheben, bevor sie geflogen werden kann
   *[other] { $count } Punkte zu beheben, bevor sie geflogen werden kann
}
cust-unreadable = Konnte nicht gelesen werden: { $error }
cust-new = NEU
    .facts =
        Eine neue Mission im Editor
cust-edit = BEARBEITEN
    .facts =
        Öffnet die Mission im Editor
cust-copy = KOPIEREN
    .facts =
        Speichert eine Kopie der Mission unter einem neuen Namen
cust-delete = LÖSCHEN
    .facts =
        Löscht die Mission (fragt vorher nach)
cust-delete-confirm = WIRKLICH LÖSCHEN
cust-export = EXPORTIEREN
    .facts =
        Schreibt die Mission zum Weitergeben in eine JSON-Datei
cust-import = IMPORTIEREN
    .facts =
        Liest eine Mission aus einer JSON-Datei
        Am Desktop: aus dem Exportordner, oder eine Datei auf das Fenster ziehen
cust-fly = FLIEGEN
    .facts =
        Fliegt die Mission
    .issues = Erst beheben, was der Editor auflistet
cust-exported = Exportiert nach { $path }
cust-downloaded = Exportiert: der Browser speichert die Datei
cust-copied = In die Zwischenablage kopiert
cust-import-none = Keine JSON-Dateien zum Importieren in { $path }
cust-import-pick = Datei zum Importieren wählen:
cust-paste = Das JSON der Mission einfügen:
cust-imported = „{ $name }“ importiert
cust-import-failed = Import fehlgeschlagen: { $error }

## Der Editor

cust-editor = MISSIONSEDITOR
cust-unsaved = NICHT GESPEICHERT
cust-name = Name
    .hint = Name der Mission
cust-save = SPEICHERN
    .facts =
        Speichert die Mission bei Ihren Missionen
    .unnamed = Der Mission zuerst einen Namen geben
cust-saved = Gespeichert
cust-leave-unsaved = Die Mission hat Änderungen, die nicht gespeichert sind.
cust-leave = OHNE SPEICHERN VERLASSEN
cust-theater-clears = Ein anderer Schauplatz oder eine andere Ära entfernt die Einheiten, die Seiten der Flugplätze und die Ziele.
cust-change-theater = ÄNDERN
cust-page-mission = MISSION
cust-page-units = EINHEITEN
cust-date = Datum
cust-year = J
cust-month = M
cust-day = T
cust-defences = Abwehr des Schauplatzes
    .switch = ABWEHR DES SCHAUPLATZES
    .facts =
        Die eigenen SAM-Stellungen des Schauplatzes und die Geschütze um die Orte des Feindes
        Jede Stellung auf der Seite ihres nächsten Flugplatzes
cust-briefing = Briefing
    .hint = Was dem Piloten vor dem Flug gesagt wird
cust-help-mission = Hier Schauplatz, Datum und Wetter festlegen, dann die Einheiten auf der Seite EINHEITEN platzieren. Einen Flugplatz auf der Karte anklicken, um seine Seite festzulegen.
cust-blue = BLAU
cust-red = ROT
cust-cat-player = Ihr Flugzeug
cust-cat-aircraft = Flugzeuge
cust-cat-helicopters = Hubschrauber
cust-cat-air-defence = Luftabwehr
cust-cat-armour = Panzer
cust-cat-ships = Schiffe
cust-cat-structures = Gebäude
cust-player-placed = Ihr Flugzeug ist schon platziert: das zweite muss weg.
cust-other-side-types = Die Typen der anderen Seite:
cust-battery = { $system }-Batterie
cust-red-sam-sites = Eine Batterie aus dieser Liste kann überall stehen, die Startgeräte rund um ihr Radar. Auch die eigenen SAM-Stellungen des Schauplatzes lassen sich einschalten: auf der Karte anklicken.
cust-help-place = Auf die Karte klicken, um sie zu platzieren.
cust-help-units = Eine Einheit wählen, dann auf die Karte klicken, um sie zu platzieren.
cust-in-water = Dies steht im Wasser: Es gehört an Land.
cust-ship-aground = Dieses Schiff oder ein Teil seiner Route liegt an Land: Schiffe brauchen Wasser unter sich.
cust-help-route = Auf die Karte klicken, um Wegpunkte hinzuzufügen. ESC, wenn fertig.
cust-help-pick = Das Ziel auf der Karte anklicken.
cust-help-select = Eine Einheit, einen Flugplatz, eine SAM-Stellung oder einen Ort auf der Karte anklicken. Einheiten und Wegpunkte ziehen, um sie zu verschieben.
cust-nothing-selected = Nichts ausgewählt
cust-primary = PRIMÄR
cust-secondary-optional = SEKUNDÄR (OPTIONAL)
cust-defend = VERTEIDIGEN
    .facts =
        Es soll überleben statt zerstört werden
        Erfüllt nach diesen Minuten oder wenn die Angreifer weg sind
cust-defend-row = Verteidigen: { $target } ({ $minutes } min)
cust-target = Ziel
cust-owner = Seite
cust-sam-site = SAM-Stellung
cust-place = Ort
cust-sam-radar = SAM-System
cust-site-off = Aus
cust-site-theater = Wie der Schauplatz
cust-site-help = Eine feindliche Stellung dieses Systems steht hier, wenn die Mission beginnt.
cust-player-unit = Ihr Flugzeug
cust-side = Seite
cust-type = Typ
cust-waiting-soldier = Soldatenanimation
cust-soldier-lookout = 1. Hält Ausschau
cust-soldier-kneeling = 2. Kniend, winkt
cust-soldier-waving = 3. Stehend, winkt
cust-cat-rescue = Rettung
cust-soldier = Wartender Soldat
cust-soldier-placed = Der Soldat ist platziert: Eine Mission hat nur einen.
cust-soldier-help = Ein eigener Soldat, der abgeholt werden muss: Lande einen Hubschrauber näher als 40 m und bleib 10 Sekunden stehen.
cust-soldier-only-target = Seine Aufnahme ist das einzige Missionsziel.
cust-issue-two-soldiers = nur ein Soldat kann auf Abholung warten
cust-issue-soldier-target = der Soldat muss das einzige Ziel sein
cust-issue-soldier-settings = lösche den Soldaten und platziere ihn neu
cust-issue-soldier-helicopter = zum Abholen des Soldaten ist ein Hubschrauber nötig
cust-aircraft = Flugzeug
cust-count = Flugzeuge
cust-wingmen = Rottenflieger
cust-vehicles = Fahrzeuge
cust-start = Start
cust-start-air = IN DER LUFT
cust-start-ground = FLUGPLATZ
cust-start-carrier = TRÄGER
cust-starts-at = Start: { $base }
cust-snap-other = Dort keine Basis seiner Seite: es startet an der Basis der anderen Seite.
cust-snap-none = Keine solche Basis auf dem Schauplatz: es startet in der Luft.
cust-heading = Kurs
cust-delay = Startet nach
cust-route = Route
cust-add-waypoints = WEGPUNKTE HINZUFÜGEN
    .facts =
        Dann auf die Karte klicken, um Wegpunkte hinzuzufügen
        Wegpunkte ziehen, um sie zu verschieben, Rechtsklick entfernt einen
cust-adding-waypoints = FERTIG
cust-loop = SCHLEIFE
    .facts =
        Nach seinem letzten Wegpunkt fliegt (fährt) es die Route erneut
cust-action-continue = Weiter
cust-action-attack = Angreifen
cust-action-cap = CAP
cust-action-armed-recon = Bewaffnete Aufklärung
cust-action-sead = SEAD
cust-action-hold = Warten
cust-action-land = Landen
cust-remove-waypoint = Wegpunkt entfernen
cust-no-target = Noch kein Ziel
cust-pick = WÄHLEN
cust-lands-at = Landung: { $base }
cust-altitude = Höhe
cust-delete-unit = EINHEIT LÖSCHEN
cust-ready = Bereit zum Flug.
cust-issues = Zu beheben:
cust-issue-no-player = Ihr Flugzeug platzieren (EINHEITEN, Ihr Flugzeug)
cust-issue-two-players = nur ein Flugzeug kann Ihres sein
cust-issue-no-primary = ein Primärziel wählen
cust-issue-missing-target = ein Ziel ist weg
cust-issue-no-base = { $unit } hat keine Basis zum Starten
cust-issue-enemy-base = { $unit } startet an der Basis der anderen Seite
cust-issue-player-loop = Ihre Route kann keine Schleife fliegen
cust-issue-theater = unbekannter Schauplatz
cust-zoom-in = Hineinzoomen
cust-zoom-out = Herauszoomen
cust-zoom-fit = Der ganze Schauplatz

## Das Briefing

cust-briefing-title = Eigene Mission
cust-briefing-none = Keine
cust-briefing-primary = Zerstören: { $targets }
cust-briefing-secondary = Sekundär: { $targets }
cust-briefing-defend = Verteidigen: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Feindliche Jagdbomber werden über { $place } erwartet. Halten Sie den Luftraum, bis sie abgewehrt sind: Schon ein einziger, der durchkommt, kann das Ziel ausschalten.
scen-intercept = Die Frühwarnung meldet { $aircraft } im Anflug auf { $place }. Schießen Sie sie ab, bevor sie ankommen.
scen-escorted = Jäger begleiten sie.
scen-cas-column = Eine feindliche Kolonne aus { $count } Panzerfahrzeugen ist bei { $place } unterwegs. Finden und zerstören Sie sie.
scen-cas-group = { $count } feindliche Panzerfahrzeuge haben sich um { $place } gesammelt. Zerstören Sie sie, bevor sie weiterziehen.
scen-armour = { $count } Panzerfahrzeuge bei { $place }
