# Das OPTIONEN-Fenster (src/options.rs) und seine Seiten im Flugmenü.

options-title = OPTIONEN
options-tab-game = SPIEL
options-tab-graphics = GRAFIK
options-tab-sound = TON
options-tab-controls = STEUERUNG
options-footer = Für die nächsten Flüge gespeichert; die Realismus-Schalter werden mit jedem Spiel gewählt

## SPIEL

options-section-language = Sprache
options-section-classic-modern = Klassisch / Modern
options-hud = HUD
    .facts =
        Modern: hochauflösendes grünes HUD im F-16-Stil mit NAV-, AA- und AG-Modus
        Klassisch: das HUD der DOS-Zeit
options-avionics = Avionik
    .facts =
        Modern: MFD-Formate im F-16-Stil auf jedem MFD (Lagebild, HARM, Zielbehälter, Karte, Außenlasten) mit beweglichem Cursor
        Klassisch: Karte und TAC links, Kamera, WAY, WPN und ORD rechts
options-flight-model = Flugmodell
    .facts =
        Modern: aerodynamisches Flugmodell mit Fly-by-Wire: der Stick steuert Nick- und Rollrate; losgelassen bleibt die Nase stehen und die Flugbahn wird gehalten
        Klassisch: ein Flugmodell der DOS-Zeit
options-section-flying = Fliegen
options-auto-trim = Auto-Trimmung
    .facts =
        Bei losgelassenem Stick hält die Trimmung die Lage, in der Sie sie gelassen haben
        Hubschrauber: die Nase steigt nicht mehr mit der Fahrt; Jets: trimmt beschädigte Ruder aus
        Manuelle Trimmung: Alt + Pfeiltasten, Alt + Pos1 zentriert sie
options-keep-time-accel = Zeitraffer beibehalten
    .facts =
        Der Zeitraffer endet nicht mehr, wenn man entdeckt wird, eine Waffe abwirft oder abgeschossen wird
        Nur die TIME-Taste und { KEY("TimeAccel") } / { KEY("TimeNormal") } ändern ihn
options-tooltips = Cockpit-Tooltips
    .facts = Was ein Bedienelement oder Display des Cockpits ist, unter der Maus oder einer VR-Fingerspitze
options-kill-cam = Abschusskamera
    .facts = Ein paar Sekunden dessen, was deine Waffe zerstört hat (nicht tief, mit einer Rakete im Anflug oder in VR)
options-hit-feedback = Treffer-Rückmeldung
    .facts = Wenn deine Waffe etwas zerstört: ein Bestätigungston, eine Abschussliste und ein Ruck im Steuerknüppel, in den VR-Controllern oder im Gamepad
options-player-labels = Spielernamen
    .facts = Mehrspieler: die Namen der anderen Piloten über ihren Flugzeugen, egal wie weit entfernt
options-unit-icons = Einheitensymbole
    .facts = Zeichen über Flugzeugen, Fahrzeugen und Schiffen in Sicht: was es ist, Typ, Entfernung (km), blau eigene, rot feindliche. Die Namensgröße bestimmt ihre Größe
options-label-size =
    .facts =
        Größe der Spielernamen
        50 %: Standard
options-seat-height = Sitzhöhe
    .facts =
        Wie hoch du im Cockpit sitzt, am Bildschirm und in VR
        0 cm: die normale Augenhöhe des Flugzeugs
options-section-vr-size = VR-Cockpitgröße
options-vr-size =
    .facts =
        Größe des Cockpits (und der Welt) im Headset
        100 %: Originalgröße
options-section-updates = Updates
options-update-check = Nach neuen Versionen suchen
    .facts =
        Fragt bei jedem Start stealth-mission.com, ob es eine neuere Version gibt
        Das Hauptmenü zeigt sie an. Es wird nichts heruntergeladen
options-section-gif = GIF-Aufnahme
options-gif-size = GRÖSSE
options-gif-rate = RATE
options-gif-scale-100 =
    .facts = Die volle Auflösung des Fensters: große Dateien
options-gif-scale-25 =
    .facts = Kleine Dateien
options-gif-rate-50 =
    .facts = Nur wenn das Spiel mit 100 fps oder mehr läuft (jedes zweite Bild wird aufgenommen)
options-gif-hint = F12 (sofern nicht neu belegt) startet und stoppt; gespeichert in Ihrem Bilder-Ordner

## GRAFIK

options-section-rendering = Darstellung
options-shaders = Shader
    .facts =
        Modern: dezente gerichtete Schattierung, weicher Entfernungsdunst
        Klassisch: flache Schattierung
options-shadows = Schatten
    .facts =
        Modern: Sonnenschatten im Cockpit und in der Welt (kostet GPU-Zeit)
        Klassisch: keine Schatten
options-point-lights = Punktlichter
    .facts =
        Modern: Cockpit- und Displaybeleuchtung; Explosionen, Rauchfahnen und Pistenlichter beleuchten die Szene
        Klassisch: nur Sonnen- und Himmelslicht
options-time-of-day = Tageszeit
    .facts =
        Modern: Sonne und Mond folgen der Missionsuhr, der Himmel wird mit der Sonne dunkler und heller; nachts Sterne und Mondphase
        Modern: das Mondlicht bestimmt, wie weit feindliche Piloten Sie nachts sehen (2 km bei Neumond, 4 km bei Vollmond)
        Klassisch: ein langsamer Farbwechsel und eine feste Sonne
options-msaa = Kantenglättung (MSAA)
    .facts =
        Glatte Kanten: 4x MSAA, 2x in VR (kostet GPU-Zeit)
        Aus: harte Pixelkanten
options-section-display = Anzeige
options-fullscreen = Vollbild
    .facts = Das Fenster füllt den Bildschirm (auch Alt Enter oder F11)
options-window-size = Fenstergröße
    .facts =
        Größe des Fensters in Pixeln außerhalb des Vollbilds, bleibt für den nächsten Start. Die Liste enthält die Größen, die auf diesen Bildschirm passen
        Maximum: der ganze Desktop, ohne die Taskleiste zu verdecken
options-window-size-maximum = Maximum
options-window-size-forced = Aus, solange Vollbild an ist
options-vsync = Vertikale Synchronisation
    .facts = Bilder warten auf den Bildaufbau des Bildschirms: kein Tearing. Aus: so viele Bilder, wie der Rechner zeichnet
options-fps-cap = Bildratenbegrenzung
    .facts = Höchstens so viele Bilder pro Sekunde: weniger Strom, Wärme und Lüfterlärm (Laptops)
options-fps-cap-off = Aus
options-fps-cap-vr = In VR bestimmt das Headset die Bildrate
options-ui-scale = Menügröße
    .facts = Größe der Menüs und Fenster, soweit der Bildschirm Platz hat. 100 %: ihre eigene Größe
options-preset = Voreinstellung
options-preset-low = Niedrig
    .facts = Klassische Schattierung, einfache Wolken, keine teuren Effekte: für langsame Rechner
options-preset-medium = Mittel
    .facts = Moderne Schattierung, mittlere Wolken, ohne Kantenglättung, Dunst und Wolkenschatten
options-preset-high = Hoch
    .facts = Die Einstellungen eines neuen Spielers: moderne Schattierung, Kantenglättung, Effekte an
options-preset-ultra = Ultra
    .facts = Alles an: Schatten, Punktlichter, die besten Wolken und alle Effekte, 15 km Landschaft
options-preset-custom = (eigene)
options-detect = ERMITTELN
    .facts = Misst die Bildrate dieses Rechners ab Hoch und senkt die Details, bis das Menü flüssig läuft (einige Sekunden)
options-reset = REITER ZURÜCKSETZEN
    .facts = Die Einstellungen dieses Reiters zurück auf die Standardwerte (fragt vorher)
options-reset-confirm = { $tab } ZURÜCKSETZEN?
    .text = Diese Einstellungen gehen auf die eines neuen Spielers zurück. Sprache, Stimmen und Tastenbelegung bleiben.
options-auto-detail = Automatische Szenerie-Details (VR)
    .facts =
        Im Headset schrumpft die Reichweite von Städten, Wäldern und Feldern, solange Bilder zu spät kommen, und wächst wieder, wenn Zeit übrig ist
        Die Grafikeinstellungen bleiben wie gewählt
options-sun-moon = Sonne und Mond
    .facts =
        Tagsüber die Sonne am Himmel, nachts Mond und Sterne
        Der Mond zeigt die Phase der Mission
options-scenery-distance = Landschaftsreichweite
    .facts = Entfernte Ortschaften: 7–30 km; Felder: 24–30 km. Baumreichweiten bleiben unverändert. Automatische VR-Details können die Landschaftsreichweite verkürzen.
options-city-light-distance = Stadtlichtreichweite
    .facts = Straßenlampen, Fenster und Gebäudewarnlichter, unabhängig von der Landschaftsreichweite. Das Wetter kann die Sicht begrenzen.
options-render-scale = Renderskalierung
    .facts = Zeichnet die 3D-Ansicht in geringerer Auflösung und streckt sie auf das Fenster: schneller auf schwachen Grafikkarten und hochauflösenden Bildschirmen, etwas unschärfer. Menüs bleiben scharf. Nicht in VR.
options-render-scale-forced = Volle Auflösung, solange Pixelize (Retro) an ist
options-cloud-quality = Wolken
cloud-quality-auto = Auto
    .facts = Niedrig in VR, hoch am Bildschirm; bestimmt auch die Detailstufe der Explosionen
cloud-quality-billboard = Billboard
    .facts = Flache, dem Auge zugewandte Wolkenballen statt Volumenwolken (am schnellsten)
cloud-quality-polygon = Polygone
    .facts = Flach schattierte Polygone, auch die geschlossene Wolkendecke, ohne Zirren: wie in alten DOS-Flugsimulatoren
cloud-quality-low = Niedrig
    .facts = Grobe Wolken in einem Drittel der Auflösung (am schnellsten)
cloud-quality-medium = Mittel
    .facts = Halbe Auflösung, feinere Details
cloud-quality-high = Hoch
    .facts = Volle Auflösung, feinste Details und Eigenschatten (kostet GPU-Zeit)
cloud-quality-ultra = Ultra
    .facts = Wolkendecke, Haufen- und Gewitterwolken als durchfliegbare Volumen (am teuersten für die GPU)

## TON

options-section-volume = Lautstärke
options-volume-master = Gesamt
    .facts = Alle Töne
options-volume-engine = Triebwerk
    .facts = Ihr Triebwerk oder Rotor und die Flugzeuge um Sie herum
options-volume-effects = Effekte
    .facts = Waffen, Explosionen, Fahrwerk, Funk und der Rest
options-volume-warnings = Warnungen
    .facts = Überziehwarnung, Radar- und Raketenwarnungen, Feuersirene, Sidewinder-Töne
options-volume-rwr = RWR
    .facts = Die Radarwarntöne, als Anteil an der Lautstärke der Warnungen
options-section-rwr-tones = Radarwarntöne
rwr-tones-all = ALLE
    .facts = Ein Radar, das Sie erfasst, jeder Suchstrahl, der Sie ortet, Raketenstarts
rwr-tones-detect = NUR ORTUNG
    .facts =
        Ein Ton, wenn ein Radar Sie ortet (erneut, nachdem die Radare Sie eine Weile verloren haben)
        Und Raketenstarts
rwr-tones-launch = NUR STARTS
    .facts = Nur auf Sie abgefeuerte Raketen
rwr-tones-off = AUS
    .facts = Keine Radarwarntöne (Leuchten und Displays warnen weiterhin)
options-section-cockpit = Cockpit
options-low-pass = Triebwerks-Tiefpass
    .facts =
        Im Flugzeug klingt das Triebwerk gedämpft (Haube und Helm nehmen die Höhen weg)
        Aus: wie draußen

## STEUERUNG

options-section-bindings = Belegungen
options-keys-joystick = TASTEN UND JOYSTICK
    .facts =
        Tasten, Joystick- und HOTAS-Achsen und -Knöpfe belegen
        Für die nächsten Flüge gespeichert
options-mfd-panels = MFD-PANELS
    .facts =
        Eigene MFDs: Monitore, die die Displays des Cockpits zeigen, und ihre Randtasten
options-section-mouse-flight = Maussteuerung
mouse-flight-relative = Relativ
    .facts = Die Maus bewegt einen Steuerpunkt auf dem Bildschirm: in der Mitte geht es geradeaus, weiter außen dreht das Flugzeug schneller
mouse-flight-absolute = Absolut
    .facts = Das Flugzeug rollt und nickt, solange sich die Maus bewegt, und hört mit ihr auf
options-section-head-tracking = Kopf-/Augen-Tracking
options-head-tracking = Kopf-/Augen-Tracking
    .facts =
        Ihr Kopf dreht und bewegt die Sicht im Cockpit (am Bildschirm; in VR macht das das Headset)
        Tracking-Programm (OpenTrack...): FreeTrack-Ausgabe oder UDP an 127.0.0.1 Port 4242
        Pos1: die aktuelle Kopfposition wird zur Mitte
options-tracking = Tracking ({ $source })
options-no-tracker = Kein Tracker empfangen: Starten Sie das Tracking-Programm

## EFFECTS

options-section-effects = Effekte
options-section-retro = Retro
effect-shake = Kamerawackeln
    .facts =
        Die Ansicht wackelt mit der Kanone, nahen Explosionen, Strömungsabriss, Landungen und der Piste
        VR: das Cockpit vibriert, der Kopf bleibt ruhig
effect-flashes = Kampfblitze
    .facts = Flak-Sprengpunkte, Explosionen und Raketenstarts erhellen Wolken, Boden und Cockpit kurz
effect-barrage = Nächtliches Sperrfeuer
    .facts =
        Konventioneller Krieg bei Nacht: die Geschütze der Städte feuern Leuchtspur blind in den Himmel, Suchscheinwerfer streichen darüber
        Feindliche Drohnen über einer Stadt werden von ihren Scheinwerfern erfasst und ziehen das Feuer ihrer Geschütze an
        Nur fürs Auge: die Sperre trifft nichts
effect-cockpit-night = Cockpitbeleuchtung bei Nacht
    .facts =
        Ein schwaches rotes Flutlicht im Cockpit nach Einbruch der Dunkelheit (blaugrün unter dem Nachtsichtgerät)
        Die Master Caution pulsiert bernsteinfarben über der Tafel, solange eine Warnung anliegt
effect-cockpit-sky = Himmelslicht im Cockpit
    .facts =
        Der Himmel beleuchtet das Cockpit von oben, der Boden von unten, nicht gleichmäßig
        Kurven und Rollen ändern, welche Flächen das Licht treffen
effect-cockpit-occlusion = Umgebungsverdeckung im Cockpit
    .facts =
        Schattiert das Cockpit, wo seine eigenen Teile den Himmel verdecken: Fußraum, unter der Blendschutzhaube
        Wird beim Laden des Cockpits berechnet
effect-screen-glare = Sonnenlicht auf den Bildschirmen
    .facts =
        Sonne und Himmel spiegeln sich im Glas der Bildschirme und bleichen das Bild aus
        Im Schatten der Blendschutzhaube bleiben sie klar
effect-dial-glass = Instrumentenglas
    .facts =
        Die Sonne glänzt und der Himmel spiegelt sich im Deckglas der Instrumente
        Nicht im Schatten der Blendschutzhaube
effect-nvg = Nachtsichtgerät
    .facts =
        Helle Lichter blühen zu Lichthöfen auf, das Bild körnt im Dunkeln stärker
        Desktop: das runde Sichtfeld des Geräts
effect-snow = Schnee
    .facts = Über der Nullgradgrenze schneit es bei Gewittern statt zu regnen: tief im nördlichen Winter, hoch im Sommer
effect-mist = Bodennebel
    .facts =
        Moderne Shader: Nebel liegt bei Morgen- und Abenddämmerung und nachts über dem Tiefland und dem Meer
        Dünn in den Wüsten, keiner bei Sturm
effect-cloud-shadows = Wolkenschatten
    .facts = Moderne Shader: die Schatten der Wolken auf dem Boden darunter
effect-ground-detail = Bodendetails
    .facts =
        Moderne Shader: der flache Boden zeigt aus der Nähe seine Oberfläche
        Saatreihen auf den Feldern, Büschel im Gras, Körnung auf Beton und Asphalt
effect-city-lights = Stadtlichter
    .facts =
        Moderne Shader: Städte funkeln nachts mit weichen Lichtern, am dichtesten im Zentrum
        Hohe Gebäude zeigen beleuchtete Fenster
effect-world-light = Weltbeleuchtung
    .facts =
        Moderne Shader: Die Sonne beleuchtet die Welt in ihrer eigenen Farbe, Himmel und Boden hellen die Schatten auf
        Der Lack der Flugzeuge glänzt und spiegelt den Himmel, der Dunst leuchtet zur Sonne hin
effect-glass = Glasspiegelungen
    .facts =
        Moderne Shader: Glas spiegelt den Himmel
        Kanzeln, Fenster und Glastürme fangen das Glitzern von Sonne und Mond ein
effect-water = Wasserspiegelungen
    .facts =
        Moderne Shader: Meer und Seen spiegeln den Himmel in ihren Wellen
        Das Licht von Sonne und Mond glitzert auf dem Wasser
        In ruhigem Wasser spiegeln sich bei flachem Blickwinkel auch Schiffe, Küste und Flugzeuge (Desktop)
effect-ocean-waves = Simulierter Ozean
    .facts =
        Mit Wasserspiegelungen: die Wellen der offenen See aus dem Windspektrum simuliert
        Echte Dünung um das Flugzeug, Schiffe und Träger reiten darauf
        Aus: die leichtere gekräuselte See, für Steam Frame und Handys
effect-vapour = Kondensstreifen und Abwind
    .facts =
        Bei harten Manövern Kondensstreifen an den Flügelspitzen
        Nahe der Schallgeschwindigkeit hüllt ein Dampfkegel den Jet ein
        Ein tief schwebender Hubschrauber wirbelt Staub auf, über Wasser Gischt
        Fahrende Fahrzeuge ziehen eine Staubfahne hinter sich her
effect-polygon-explosions = Polygon-Explosionen
    .facts =
        Große Explosionen aus flachen Polygonen wie in den ersten 3D-Flugsimulatoren: gelbes und rotes Feuer, grauer Rauch
        Statt der volumetrischen oder der Rauchwölkchen, unabhängig von der Wolkenqualität
effect-night-sky = Nachthimmel
    .facts =
        Ab und zu Sternschnuppen, die Sterne tief über dem Horizont funkeln
        Das Nordlicht über dem Nordkap
effect-vga = VGA-Farben
    .facts = Der Look von 1989 mit moderner Schattierung: 256 Farben gleichzeitig wie bei einer VGA-Karte, in flachen Stufen statt weicher Verläufe
effect-scanlines = Scanlines
    .facts = Die Zeilen eines Röhrenmonitors (nicht in VR)

## LANGUAGE NAMES

lang-name-en = Englisch
lang-name-bg = Bulgarisch
lang-name-zh-Hans = Chinesisch (vereinfacht)
lang-name-hr = Kroatisch
lang-name-cs = Tschechisch
lang-name-da = Dänisch
lang-name-nl = Niederländisch
lang-name-et = Estnisch
lang-name-fi = Finnisch
lang-name-fr = Französisch
lang-name-de = Deutsch
lang-name-el = Griechisch
lang-name-hu = Ungarisch
lang-name-id = Indonesisch
lang-name-ga = Irisch
lang-name-it = Italienisch
lang-name-ja = Japanisch
lang-name-ko = Koreanisch
lang-name-lv = Lettisch
lang-name-lt = Litauisch
lang-name-mt = Maltesisch
lang-name-pl = Polnisch
lang-name-pt-BR = Portugiesisch (Brasilien)
lang-name-ro = Rumänisch
lang-name-ru = Russisch
lang-name-sk = Slowakisch
lang-name-sl = Slowenisch
lang-name-es = Spanisch
lang-name-sv = Schwedisch
lang-name-uk = Ukrainisch

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Browsersprache: { $language }. Das Spiel in dieser Sprache spielen?
language-offer-yes = Ja
language-offer-no = Nein
language-offer-never = Nicht mehr fragen
detail-benchmark-lowered = Grafikdetails wurden an die Bildrate dieses Geräts angepasst und verringert. Unter OPTIONEN > GRAFIK lassen sie sich wieder erhöhen.
effect-sunbeams = Sonnenstrahlen
    .facts = Lichtbündel der Sonne durch die Lücken einer aufgelockerten Wolkendecke
options-msaa-forced = Aus, solange Pixelierung (Retro) an ist
options-volume-radio = Funk
    .facts = Die anderen Spieler im Koop-Funk und der gesprochene ATC
options-volume-atc = ATC-Stimme
    .facts = Die gesprochenen ATC-Aufrufe, als Teil der Funklautstärke
options-volume-music = Musik
    .facts = Die Musik des Hauptmenüs
options-radio-ducking = Funk-Absenkung
    .facts = Wie weit Triebwerk und Effekte leiser werden, solange eine Stimme im Funk spricht (ATC, Rottenflieger, andere Spieler). 0 %: gar nicht
options-section-atc = Gesprochener ATC
options-section-radio = Koop-Funk
options-push-to-talk = Push-to-Talk
    .facts =
        Sprechtaste halten (Feststelltaste, oder eine Joystick- oder VR-Taste, die auf PTT gelegt ist) und alle Spieler hören Sie
        Das Mikrofon öffnet sich beim ersten Drücken
options-mic-gain = MIKRO-PEGEL
    .facts =
        Wie laut Ihr Mikrofon gesendet wird
        100 %: unverändert
options-mic-default = Standard
options-voice-text-only = nur Text
options-voices-line = Lotsen: { $controllers }   Pilot: { $pilot }
options-voices = STIMMEN
    .facts =
        Stimmen für die Funkrufe herunterladen, löschen
        Die der Lotsen und die eigene wählen und anhören
options-voices-web = Im Browser nur Text
options-radio-english = Funkmeldungen auf Englisch
    .facts = Funkmenü und Funksprüche im Meldungsfeld auf Englisch, so wie die Stimmen sie sprechen
options-tracking-mouse = Mausblick beim Tracking
    .facts =
        Ein: die rechte Maustaste dreht und zoomt die Cockpitansicht weiterhin
        Aus: solange der Tracker sendet, tut die rechte Maustaste im Cockpit nichts
options-tracking-level = Waagrechter Blick beim Tracking
    .facts =
        Ein: solange der Tracker sendet, blickt die Cockpitansicht nach vorn waagrecht zum Horizont
        Aus: der Blick nach vorn bleibt zum Instrumentenbrett hin nach unten geneigt
options-tracking-zoom = Zoom durch Vorbeugen
    .facts =
        Ein: zum Bildschirm vorbeugen zoomt hinein, zurücklehnen weitet die Sicht (das Vorbeugen bewegt das Auge nicht mehr)
        Aus: Vorbeugen bewegt das Auge im Cockpit
options-tracking-fov-default = Sichtfeld, mittig
options-tracking-fov-min = Sichtfeld, vorgebeugt
options-tracking-fov-max = Sichtfeld, zurückgelehnt
options-atc = Flugverkehrskontrolle
    .facts =
        Funkrufe von Turm, Anflug und GCA auf den eigenen Flugplätzen
        Starterlaubnis, Overhead-Break und ein Talkdown bei tiefen Wolken oder schlechter Sicht
        Der Landesignaloffizier des Flugzeugträgers: Ball-Ruf, Korrekturen und Wave-off
options-pixel-block = Blockgröße der Pixelierung
    .facts = Die Seitenlänge eines Blocks in Bildschirmpixeln (2: fein, 5: grob)
effect-pixelize = Pixelierung
    .facts =
        Die ganze 3D-Ansicht (Gelände, Flugzeuge, Gebäude, Cockpit) in großen quadratischen Pixeln, wie auf einem MS-DOS-PC; die Menüs und Tooltips bleiben scharf (nicht in VR)
        Der Regler stellt die Größe eines Blocks in Bildschirmpixeln ein (2: fein, 5: grob)
        Die Kantenglättung ist aus, solange sie an ist
        Die vier Schalter darunter lassen das HUD, das Cockpit, die MFDs, Instrumente und das Kniebrett oder die Wolken und den Himmel scharf
effect-sharp-hud = Ohne HUD
    .facts =
        Pixelierung: Das HUD (und das Helmdisplay) wird scharf über der pixelierten Ansicht gezeichnet, damit seine dünnen Symbole lesbar bleiben
effect-sharp-cockpit = Ohne Cockpit (Knöpfe, Schalter ...)
    .facts =
        Pixelierung: Panel, Rahmen, Sitz, Knöpfe, Schalter, Steuerknüppel und Schubhebel des Cockpits werden scharf gezeichnet
effect-sharp-gauges = Ohne MFDs, Instrumente und Kniebrett
    .facts =
        Pixelierung: Die MFDs, der künstliche Horizont, die Instrumente, die Lampen, die Anzeigen, die Beschriftungen und das Kniebrett werden scharf gezeichnet
effect-sharp-sky = Ohne Wolken und Himmel
    .facts =
        Pixelierung: Die Wolken und der Himmel bleiben glatt
options-needs-pixelize = Benötigt Pixelierung
options-needs-cockpit-lighting = Benötigt Schatten oder Punktlichter
options-needs-shadows = Benötigt Schatten
