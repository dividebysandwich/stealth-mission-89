## The TOOLS screen and the recordings (src/recordings)

menu-tools = WERKZEUGE
    .facts = Der Lackierungseditor, das Nachschlagewerk und Ihre Aufzeichnungen
rec-title = AUFZEICHNUNGEN
    .facts = Sehen Sie Ihre Flüge noch einmal, aus jedem Flugzeug darin
menu-auto-record = Jeden Flug aufzeichnen
    .facts =
        Speichert jeden Flug als Tacview-Aufzeichnung (.acmi)
        Sie finden sie unter: WERKZEUGE > AUFZEICHNUNGEN
rec-none = Noch keine Aufzeichnungen. Ihre Flüge erscheinen hier.
rec-play = ABSPIELEN
    .facts = Spielt die Aufzeichnung in der Welt des Spiels ab
rec-delete-all = ALLE LÖSCHEN
    .facts = Alle Aufzeichnungen löschen
rec-delete-all-ask = ALLE AUFZEICHNUNGEN LÖSCHEN?
rec-count = Aufzeichnungen: { $count }
rec-reading = Aufzeichnung wird gelesen...
rec-not-in-vr = Aufzeichnungen laufen nur auf dem Monitor, nicht in VR.
rec-error-read = Die Datei kann nicht gelesen werden: { $error }
rec-error-format = Das ist keine ACMI-Textdatei.
rec-error-theater = Diese Aufzeichnung stammt aus keinem Einsatzgebiet des Spiels.
rec-error-empty = In dieser Aufzeichnung gibt es nichts zu sehen.

## The bar while one plays

rec-bar =
    .play = Abspielen (Leertaste)
    .pause = Pause (Leertaste)
    .back = 10 Sekunden zurück (Pfeil links)
    .forward = 10 Sekunden vor (Pfeil rechts)
    .previous = Voriges Flugzeug (Bild auf)
    .next = Nächstes Flugzeug (Bild ab)
rec-speed = Tempo
rec-free-camera = Freie Kamera
    .facts = Fliegen mit { KEY("FreeCamera") }, Umschalt: schneller, Strg: langsamer
rec-hide = AUSBLENDEN
    .facts = Esc bringt die Leiste zurück
rec-gone = weg
fm-end-playback = ZURÜCK ZU DEN AUFZEICHNUNGEN
