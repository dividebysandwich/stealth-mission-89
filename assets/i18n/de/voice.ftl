vd-title = STIMMEN
vd-back = Zurück zu den Optionen
vd-radio-voices = Funkstimmen
vd-none-yet = Noch keine Stimme: unten eine herunterladen. Bis dahin sind die Rufe Text.
vd-pilot = PILOT
vd-controllers = LOTSEN
vd-none = Keine (nur Text)
vd-speaker = Sprecher
    .one = Einer der Sprecher der Stimme (ziehen, oder klicken und eintippen)
    .corpus = { $corpus } in den Aufnahmen
    .preview = Vorhören
vd-preview = VORHÖREN
    .facts = Im Funk anhören
vd-vary = Ein anderer Lotse an jeder Station
    .facts =
        Turm, Anflug, Abflug und GCA sprechen jeweils mit einem anderen Sprecher der Stimme
        Der des Turms ist der oben gewählte
vd-installed = Installiert
vd-licence-unknown = Lizenz unbekannt: siehe das MODEL_CARD der Stimme
vd-speakers = Sprecher: { $count }
vd-beside-game = neben dem Spiel
    .facts = In einem Stimmenordner neben dem Spiel gefunden: dort entfernen
vd-keep = BEHALTEN
vd-delete =
    .facts = Entfernt ihre Dateien (fragt noch einmal)
vd-deleted = { $name } gelöscht
vd-download = Herunterladen
vd-no-folder = Kein Ordner für die Stimmen (kein Benutzerverzeichnis)
vd-download-button = HERUNTERLADEN
    .facts =
        Von huggingface.co/rhasspy/piper-voices
        Wird vor der Verwendung geprüft
vd-open = ÖFFNEN
    .facts =
        Öffnet den Stimmenordner
        Hier abgelegte Piper-Stimmen (.onnx mit ihrer .onnx.json) werden auch gefunden
vd-folder = Stimmenordner: { $path }
vd-downloading = { $name } wird heruntergeladen
vd-installed-ok = { $name } installiert
vd-cancelled = { $name }: Download abgebrochen
vd-failed = { $name }: Download fehlgeschlagen: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } im Funk
vr-transmitting = Sendet
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Hört zu...
vo-not-an-order = Sprache: kein Befehl
vo-heard = Sprache: "{ $words }" ist kein Befehl
vo-nothing-heard = Sprache: nichts gehört
vo-unavailable = Sprache: "{ $order }" ist gerade nicht möglich
vo-no-model = Sprachbefehle: Sprachmodell unter Optionen > Ton herunterladen
vo-error = Sprachbefehle: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Turm
# OPTIONS > SOUND.
vo-section = Sprachbefehle
vo-privacy = Erkennung auf Ihrem Computer: Ihre Stimme wird nirgendwohin gesendet
vo-installed = Sprachmodell: Whisper tiny
vo-download = SPRACHMODELL HERUNTERLADEN ({ $size } MB)
    .facts =
        Whisper tiny von OpenAI, von huggingface.co/onnx-community
        Wird vor der Verwendung geprüft
vo-downloading = Sprachmodell wird heruntergeladen
vo-failed = Download fehlgeschlagen: { $error }
vo-delete =
    .facts = Entfernt die Dateien des Sprachmodells (fragt noch einmal)
vo-mode-off = Aus
    .facts = Ohne Stimme: nur Funkmenü und Tasten
vo-mode-key = Push-to-Talk
    .facts =
        Sprachbefehlstaste halten ({ $key }, oder eine Joystick- oder VR-Taste, die darauf gelegt ist), den Befehl sagen, loslassen
        Die Zeile aus dem Funkmenü sagen, allein oder nach dem Angerufenen: "Zwei, gib mir Deckung"
        Auch Cockpitbefehle lassen sich sagen: "Fahrwerk"
vo-mode-auto = Automatisch
    .facts =
        Sagen Sie jederzeit einen Befehl: Er wird übernommen, sobald Sie eine Pause machen
        Am besten mit Headset; während der Funk spricht, wird nichts gehört
        Die Sprachbefehlstaste funktioniert ebenfalls
vo-english = Sprachbefehle auf Englisch
    .facts = Die Befehle auf Englisch sagen, unabhängig von der Sprache des Spiels
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = BEFEHLSLISTE
    .facts = Alle Sätze, die man sagen kann, in der erkannten Sprache
vo-list-intro = Sagen Sie einen Satz allein oder nach dem Namen des Angerufenen. Welche Befehle angeboten werden, hängt vom Flugzeug und von der Lage ab.
vo-list-language = Sprache der Befehle: { $language }
vo-list-callers = Davor möglich: { $names }
vo-list-to-pilot = Besatzung: Ihr Pilot
vo-list-to-seat = Besatzung: der andere Sitz
