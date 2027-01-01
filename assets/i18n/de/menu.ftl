# Hauptmenü und Einzelmissionsbildschirm (src/menu.rs).

## Schauplätze

theater-libya = Libyen (1986)
    .facts =
        Golf von Syrte und libysche Küste
        Zeit der Operation El Dorado Canyon
        Meist klarer Wüstenhimmel
theater-persian_gulf = Persischer Golf (1984)
    .facts =
        Zeit des Tankerkriegs zwischen Iran und Irak
        Über Wasser und Küstenwüste
        Das klarste Wetter aller Schauplätze
theater-north_cape = Nordkap
    .facts =
        Arktisches Norwegen und Halbinsel Kola
        Heimat der sowjetischen Nordflotte
        Häufig tiefe geschlossene Bewölkung
theater-central_europe = Mitteleuropa
    .facts =
        NATO gegen Warschauer Pakt über Deutschland
        Nur 15 % der Zeit klarer Himmel
theater-vietnam = Vietnam
    .facts =
        Raum Hanoi und Haiphong
        Dschungel und Gebirge
        Gewitter in 30 % der Missionen
theater-middle_east = Naher Osten
    .facts =
        Östliches Mittelmeer und Levante
        Meist klarer Himmel
theater-desert_storm = Desert Storm
    .facts =
        Kuwait und Irak, 1991
        Der echte Kampfeinsatz der F-117A
        Meist klarer Wüstenhimmel
theater-cuba = Kuba
    .facts =
        Inselschauplatz in der Karibik
        Ziele auf See und an Land
        Tropisch: Gewitter in 15 % der Missionen
theater-korea = Korea
    .facts =
        Koreanische Halbinsel nördlich der DMZ
        Gebirgiges Gelände
        Wechselhaftes Wetter, jeder Himmel ist möglich
theater-ukraine = Ukraine (2026)
    .facts =
        Ostukraine, Krim und Südrussland
        Die Front brennt von Charkiw bis Cherson
        Offenes Ackerland, zerstörte Städte an der Front
theater-gulf_of_finland = Finnischer Meerbusen (2027)
    .facts =
        Südfinnland, Estland und das Gebiet um Sankt Petersburg
        Krieg bricht an der finnischen und estnischen Grenze aus
        Nadelwald, Seen und ein graues Nordmeer
theater-suwalki = Suwałki-Lücke (2027)
    .facts =
        Kaliningrad, Nordostpolen, Litauen und Westbelarus
        Russische Zangen schließen sich um die Suwałki-Lücke
        Seen, Wälder und Ackerland

## Lagen (Einsatzregeln)

roe-0 = Kalter Krieg
    .facts =
        Verdeckte Operation im Frieden
        Unentdeckt bleiben ist das Wichtigste
        Weniger feindliche Flugzeuge auf Patrouille
        Die genauen Einsatzregeln stehen im Briefing
roe-1 = Begrenzter Krieg
    .facts =
        Regionaler bewaffneter Konflikt
        Feindliche Luftabwehr in Alarmbereitschaft
        Mehr feindliche Flugzeuge als im Kalten Krieg
roe-2 = Konventioneller Krieg
    .facts =
        Krieg in vollem Umfang
        Alle feindlichen Kräfte aktiv
        Mehr feindliche Flugzeuge als im Kalten Krieg

## Missionsarten

kind-strike = Angriff
    .facts =
        Ein Bodenziel zerstören, fotografieren oder erreichen
        Primär- und Sekundärziel
        Luft-Boden-Bewaffnung
kind-air = Luft-Luft
    .facts =
        Ein feindliches Flugzeug abfangen
        Transporter, Bomber oder Jägerpatrouillen
        Luft-Luft-Raketen
kind-strike-training = Angriffsübung
    .facts =
        Übungs-Angriffsmission
        Waffen und Navigation lernen
kind-air-training = Luftkampfübung
    .facts =
        Übungs-Luft-Luft-Mission
        Abfangen und Raketen lernen
kind-drone-defense = Drohnenabwehr
    .facts =
        Nur Ukraine, Finnischer Meerbusen und Suwałki-Lücke
        Eine Welle von Geran-Kampfdrohnen aufhalten, bevor sie eine Stadt oder ein Kernkraftwerk trifft
        Danach ihren Startplatz bombardieren
kind-cap = Luftpatrouille
    .facts =
        Einen Flugplatz oder Ort einige Minuten gegen Angriffe von Jagdbombern verteidigen
        Kein Bodenziel; Luft-Luft-Raketen
kind-intercept = Abfangen
    .facts =
        Anfliegende Jagdbomber abschießen, bevor sie ihr Ziel erreichen
        Kein Bodenziel; Luft-Luft-Raketen
kind-cas = Luftnahunterstützung
    .facts =
        Eine Panzergruppe um einen Ort oder eine fahrende Kolonne zerstören
        Für die A-10, die Hubschrauber und jeden Jagdbomber
quick-patriot = Patriot-Batterie
    .facts =
        Die Konsole einer Patriot-Batterie besetzen
        Feindliche Bomber greifen den Flugplatz an, den sie schützt
quick-gepard = Gepard
    .facts =
        Einen Flakpanzer Gepard besetzen
        Hubschrauber, Flugzeuge und Kampfdrohnen greifen den Flugplatz an, den er schützt
quick-drones = Drohnen-Kommandozentrale
    .facts =
        Aufklärungs-, Angriffs- und Abfangdrohnen von der Front aus fliegen
        Feindliche Flak und SAM-Stellungen in der Nähe finden und zerstören

## Gegner

opponents-0 = Unerfahren
    .facts =
        Unerfahrene feindliche Besatzungen
        Leichteste Stufe
opponents-1 = Normal
    .facts =
        Durchschnittliche feindliche Besatzungen
        Standardstufe
opponents-2 = Veteran
    .facts =
        Erfahrene feindliche Besatzungen
        Mehr Schiffe und Patrouillen
opponents-3 = Elite
    .facts =
        Die besten feindlichen Piloten und SAM-Besatzungen
        Schwerste Stufe
opponents-free = Freier Flug
    .facts =
        Keine feindlichen Kräfte, nur eigene Flugzeuge
        Eine Route über zufällige Orte fliegen, oder wohin du willst
section-air-defences = Luftabwehr
air-defences-none = Keine
    .facts =
        Keine SAM-Stellungen oder Flak
        Nur feindliche Jäger sind eine Gefahr
air-defences-low = Schwach
    .facts =
        Etwa die Hälfte der SAM-Stellungen, ältere Typen
        Halb so viel Flak
air-defences-normal = Normal
    .facts =
        Wie Lage und Gegner sie vorgeben
        Standardstufe
air-defences-high = Stark
    .facts =
        Jede SAM-Stellung besetzt, neuere Typen
        Doppelt so viel Flak
section-enemy-aircraft = Feindflugzeuge
enemy-aircraft-none = Keine
    .facts =
        Keine feindlichen Jäger
        Das Ziel eines Luftkampfeinsatzes fliegt trotzdem
enemy-aircraft-low = Wenige
    .facts =
        Halb so viele Patrouillen
        Höchstens zwei Alarmstarts
enemy-aircraft-normal = Normal
    .facts =
        Wie Lage und Gegner sie vorgeben
        Standardstufe
enemy-aircraft-high = Viele
    .facts =
        Eine zweite Patrouille neben jeder
        Doppelt so häufige Alarmstarts
section-length = Einsatzlänge
length-short = Kurz
    .facts =
        Ziele nahe den Stützpunkten
        Kurze Etappen, etwa die halbe übliche Strecke
length-medium = Mittel
    .facts =
        Die üblichen Entfernungen
        Standardstufe
length-long = Lang
    .facts =
        Weit entfernte Stützpunkte und Ziele
        Lange Etappen, etwa das Anderthalbfache der üblichen Strecke
section-support = Unterstützung
support-none = Keine
    .facts =
        Allein unterwegs
support-wingman = Rottenflieger
    .facts =
        1 bis 3 KI-Rottenflieger im eigenen Flugzeugtyp
        Nehmen Funkbefehle an
support-sead = SEAD-Verband
    .facts =
        F-16 starten vorab
        HARMs auf die SAM-Stellungen an der Route
support-both = Rottenflieger + SEAD
    .facts =
        KI-Rottenflieger und F-16 vorab
        HARMs auf die SAM-Stellungen an der Route
ff-title = Freier Flug
ff-summary = Nirgends feindliche Kräfte: nur eigene Flugzeuge und Einheiten. Flieg, wohin du willst.
ff-objective = Vorgeschlagene Route: { $route }, dann zurück nach { $base }.

## Wetter

sky-random = Zufällig
    .facts =
        Aus dem Klima des Schauplatzes gewürfelt
        Ändert sich mit jeder neuen Mission
        Wolken versperren beiden Seiten die Sicht
sky-clear = Klar
    .facts =
        Keine Wolken
        Sicht 40 km
        Der klassische Himmel der DOS-Zeit
sky-scattered = Aufgelockert
    .facts =
        Cumulus 20-45 %, Basis 2500-6000 ft
        Manchmal dünner Altostratus weit oben
        Sicht 30 km
sky-broken = Durchbrochen
    .facts =
        Cumulus 45-70 %, Basis 2000-5000 ft
        Oft eine Stratocumulusschicht darüber
        Sicht 25 km
sky-overcast = Bedeckt
    .facts =
        Stratus 80-100 %, Basis 1500-5000 ft
        Einige Cumulusfetzen darunter
        Sicht 20 km
sky-storm = Gewitter
    .facts =
        Cumulonimbustürme bis 40000 ft
        Tiefer Stratus und Cumulus ab 1000 ft
        Sicht 8 km
menu-random-cover = Zufällige Bedeckung
    .facts =
        Bedeckung der Hauptwolkenschicht mit dem Wetter gewürfelt
        Abwählen, um sie selbst einzustellen
        Hauptschicht: Stratus bei Bedeckt und Gewitter, sonst Cumulus
menu-cover-slider =
    .facts =
        Anteil des Himmels, den die Hauptschicht bedeckt
        Ohne Wirkung bei klarem Himmel

## Mond

moon-date = Missionsdatum
    .facts =
        Der echte Mond des Briefingdatums
        Benötigt den Tageszeit-Schalter (modern)
moon-0 = Neumond
    .facts =
        Kein Mondlicht: schwarze Nacht, nur Lichter und Sterne
        Feindliche Piloten sehen Sie auf 2 km
moon-1 = Zunehmende Sichel
    .facts = Eine schmale Mondsichel am Abendhimmel, vor Mitternacht untergegangen
moon-2 = Erstes Viertel
    .facts = Halb beleuchtet, abends sichtbar, geht gegen Mitternacht unter
moon-3 = Zunehmender Mond
    .facts = Hell, vom Nachmittag bis nach Mitternacht sichtbar
moon-4 = Vollmond
    .facts =
        Die ganze Nacht sichtbar, um Mitternacht hoch
        Feindliche Piloten sehen Sie auf 4 km
moon-5 = Abnehmender Mond
    .facts = Hell, geht abends auf, bis zum Morgen sichtbar
moon-6 = Letztes Viertel
    .facts = Halb beleuchtet, geht gegen Mitternacht auf
moon-7 = Abnehmende Sichel
    .facts = Eine schmale Sichel, die vor der Dämmerung aufgeht

## Flugzeuge

aircraft-f117 =
    .facts =
        Tarnkappen-Angriffsflugzeug
        Unterschall, 7 g
        Wie das echte: 2 Schächte, keine Kanone
aircraft-f117retro =
    .facts =
        Die F-117A des klassischen Spiels
        Klassisches Cockpit, 4 Schächte, Kanone
        Luft-Luft-Raketen, größere Radarsignatur
aircraft-f16 =
    .facts =
        Mehrzweckjäger
        Mach-2-Klasse, 9 g, schnelle Rolle
        F-16-Cockpit mit RWR
aircraft-f22 =
    .facts =
        Tarnkappen-Luftüberlegenheitsjäger
        Mach-2-Klasse, Supercruise, 9 g
        Interne Waffenschächte, Schubvektorsteuerung
aircraft-fa18e =
    .facts =
        Mehrzweckjäger, von den Flugzeugträgern
        Mach 1,6 – 7,5 g
        Glascockpit, Touchscreen-UFC
aircraft-ea18g =
    .facts =
        Elektronischer Kampf, von den Trägern
        Stört die feindlichen Radare für den Angriff
        Zwei Sitze: Pilot und Waffensystemoffizier für elektronische Kampfführung
aircraft-f14 =
    .facts =
        Trägergestützter Jäger zur Flottenverteidigung, zwei Mann hintereinander
        Mach 1,9, Schwenkflügel, Phoenix-Raketen
        Analoges Cockpit, die Radarschirme des RIO
aircraft-f111 =
    .facts =
        Langstrecken-Tiefflug-Angriffsflugzeug, zwei Mann nebeneinander
        Mach 2, Schwenkflügel, Geländefolgeradar
        Pave-Tack-Behälter, analoges Cockpit mit zwei MFDs
aircraft-f4e =
    .facts =
        Jagdbomber der Vietnam-Ära, Pilot und Waffensystemoffizier
        Mach 2,2, M61-Bordkanone unter der Nase
        Sparrows in vier Mulden unter dem Rumpf, Sidewinder
aircraft-f15e =
    .facts =
        Mehrzweck-Jagdbomber, Pilot und Waffensystemoffizier
        Mach 2,3, M61-Bordkanone, Geländefolgeradar
        Bomben in Reihen an den konformen Tanks, LANTIRN-Behälter
aircraft-f35c =
    .facts =
        Trägergestützter Tarnkappen-Mehrzweckjäger
        Mach 1,6, 7,5 g, Panorama-Touchscreen-Cockpit
        Interne Waffenschächte, Flügelpylone für schwere Lasten
aircraft-rafale =
    .facts =
        Omnirole-Kampfflugzeug mit Canard-Deltaflügel
        Mach 1,8, 9 g, 30-mm-Kanone, Geländefolgeflug
        Touchscreen-Cockpit; MICA-Raketen, Hammer-Bomben
aircraft-typhoon =
    .facts =
        Wendiges Kampfflugzeug mit Canard-Deltaflügel
        Mach 2, 9 g, 27-mm-Kanone, Supercruise
        Tasten mit Punktmatrix-Anzeigen; Meteor- und ASRAAM-Raketen
aircraft-a6 =
    .facts =
        Trägergestütztes Allwetter-Angriffsflugzeug, zwei Mann nebeneinander
        Unterschall, 6,5 g, kein Nachbrenner
        Analoges Cockpit: VDI und Radarschirme
aircraft-tornado =
    .facts =
        Angriffsflugzeug für den Tiefflug
        Schwenkflügel, die sich mit der Geschwindigkeit verstellen
        Modernes Cockpit, drei MFDs
aircraft-a10 =
    .facts =
        Flugzeug zur Luftnahunterstützung
        Langsam und robust, 30-mm-Kanone
        A-10C-Cockpit, zwei MFDs
aircraft-av8b =
    .facts =
        Senkrechtstart-Erdkampfflugzeug
        Schubvektor: Schwebeflug, überall landen
        Düsenhebel: R / F, Umschalt für die Anschläge
aircraft-uh60 =
    .facts =
        Transporthubschrauber
        Setzt Truppen ab: nahe am Ziel landen
        Zyklische und kollektive Steuerung
aircraft-ah1z =
    .facts =
        Kampfhubschrauber
        Turmkanone, Hellfire, AIM-9
        Kanone und Hellfire folgen dem Pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Kampfhubschrauber, zweisitzig
        Turmkanone, Hellfire, Stinger
        Ein zweiter Spieler kann als Schütze mitfliegen
aircraft-mh60r =
    .facts =
        U-Jagd-Hubschrauber, von den Flugzeugträgern
        Sonarbojen, Tauchsonar, MAD, Mk 54
        Ein zweiter Spieler kann Sensoroperator sein

## Abschnitte und Gruppen

section-theater = Schauplatz
section-era = Ära
era-native = Wie der Schauplatz
    .facts =
        Jeder Schauplatz wie gebaut, in seinem eigenen Jahr
        Alle Flugzeuge und Waffen
era-vietnam = Vietnam-Ära (1960-1975)
    .facts =
        MiG-17, MiG-21 und SA-2
        F-4, A-6 und F-111: kein AMRAAM, HARM oder Stealth
era-cold-war = Kalter Krieg (1976-1999)
    .facts =
        MiG-29, Flanker und die SA-10
        Stealth, der Tornado und die F-16
era-modern = Gegenwart (2000-2030)
    .facts =
        Su-35, S-400 und Panzir
        Die F-22, die Super Hornet und NASAMS
era-any-aircraft = Alle Flugzeuge
    .facts =
        Flugzeuge und Waffen jeder Ära fliegen
        Feind und Luftabwehr bleiben in der Ära
section-opponents = Gegner
section-situation = Lage
section-mission = Mission
section-moon = Mond
section-start-time = Startzeit
section-weather = Wetter
section-realism = Realismus
section-tacview = Tacview
section-mission-summary = Missionsübersicht
section-briefing = Briefing
group-mission = Mission
group-conditions = Bedingungen
group-vehicle = Fluggerät
group-simulation = Simulation

## Optionen der Mission

menu-start-random = Zufällig
    .facts =
        Mit jeder neuen Mission gewürfelt, wie im klassischen Modus
        06:00-08:00 bei Tag oder 18:00-20:00 bei Nacht
        Abwählen, um die Uhrzeit zu wählen
menu-start-slider =
    .facts =
        Startzeit
        Nacht von 18:00 bis 06:00
        Bleibt bei NEUE MISSION erhalten
menu-crash-protection = Absturzschutz
    .facts =
        Zieht in Bodennähe automatisch hoch (Fahrwerk eingefahren)
        Bodenberührung und Kollisionen sind nicht tödlich
        Aus: Der Boden kann immer getroffen werden
menu-tacview-real-time = Echtzeit-Telemetrie
    .facts =
        Sendet den Flug während des Fliegens an Tacview
        In Tacview: Record > Real-Time Telemetry
        Adresse 127.0.0.1, Port 42674 (--tacview-address)
switch-game = SPIEL
switch-real = REAL
menu-damage = Schaden
    .facts =
        Waffenschaden
        Spiel: klassischer Schaden; Treffer summieren sich, bringen das Flugzeug aber nie zum Absturz
        Realistisch: ein Raketentreffer kann das Flugzeug zerstören (Aussteigen!), beschädigt mehr Systeme und löst oft einen Brand aus, der erlischt oder das Flugzeug sprengt
        Realistisch: beschädigte Ruder verstimmen die Trimmung oder lassen das Flugzeug schwingen
menu-guidance = Lenkung
    .facts =
        Raketenlenkung
        Klassisch: Raketen fliegen gerade auf ihr Ziel zu
        Realistisch: Proportionalnavigation zum Kollisionspunkt; die Motoren brennen aus und die Raketen gleiten weiter und verlieren bei jeder Kurve Fahrt (Rauch nur bei brennendem Motor)
        Realistisch: SAMs steigen gegen ferne Ziele hoch; die AIM-120 fliegt 3 s geradeaus (hochziehen, um sie zu werfen)
menu-air-defence = Luftabwehr
    .facts =
        Tiefflieger-Luftabwehr
        Klassisch: nur die SAM-Stellungen und Jäger
        Realistisch: radargelenkte ZSU-23-4 (ihr Radar sieht Sie wie das einer SAM) und S-60-Flakbatterien schützen Flugplätze und Ziele; MANPADS-Trupps in den Städten feuern SA-14 auf alles, was sie sehen
        Tiefflug über verteidigten Orten wird gefährlich; Bomben und Bordkanone zerstören die Geschütze

## Hauptbildschirm

menu-title = STEALTH MISSION 89
menu-subtitle = MISSIONSPLANUNGSSYSTEM
menu-single-mission = EINZELMISSION
    .facts =
        Eine Mission auf dem Schauplatz Ihrer Wahl
        Optionen wählen, Route und Bewaffnung planen
menu-career = KARRIERE
    .facts =
        Pilotenakten: Dienstgrad, Auszeichnungen, Einsätze
        Dienstzeit: 12 Einsätze auf einem Schauplatz
        Was Sie zerstören, bleibt zerstört
menu-campaign = DYNAMISCHE KAMPAGNE
    .facts =
        Dynamische Kampagne in Echtzeit
        Erobern Sie die Städte und Flugplätze des Feindes
        Missionen aus der aktuellen Lage
menu-multiplayer = MEHRSPIELER
    .facts = Koop in der dynamischen Kampagne
    .join = Einem Server der öffentlichen Liste beitreten
    .host = Einem Server beitreten oder eine Kampagne hosten und darin fliegen
menu-reference = REFERENZ
    .facts =
        Alle Flugzeuge, Fahrzeuge, Schiffe und Luftabwehr beider Seiten
        Ihre 3D-Modelle drehen und zoomen
ref-helicopters = HUBSCHRAUBER
ref-vehicles = BODENFAHRZEUGE
ref-ships = SCHIFFE
ref-missiles = RAKETEN
ref-hint = Ziehen dreht, Scrollen zoomt
ref-view-external = AUSSENANSICHT
ref-view-front = ANSICHT VOM VORDERSITZ
ref-view-back = ANSICHT VOM HINTERSITZ
ref-view-side = ANSICHT VOM NEBENSITZ
ref-fishing-boat = Bewaffnetes Fischerboot
ref-trawler = Trawler
ref-submarine = U-Boot
menu-options = OPTIONEN
    .facts =
        Spiel: Stil von Cockpit, HUD und Avionik, Auto-Trimmung
        Grafik, Lautstärken, Tasten und Joystick
        Für die nächsten Flüge gespeichert
    .short = Spiel, Grafik, Ton und Steuerung
menu-download = HERUNTERLADEN
    .facts =
        Das Desktop-Spiel für Windows, Linux und macOS
        Mit VR und Mehrspieler
        Steam Deck und Steam Frame: das Linux-AppImage
menu-discord = DISCORD
    .facts =
        Gemeinsam fliegen, Fehler melden und Missionen teilen
        Die Entwicklung verfolgen
menu-quit = BEENDEN
    .facts = Zurück zum Desktop
menu-quit-confirm = SPIEL BEENDEN?
    .text = Zurück zum Desktop.
menu-version = VERSION { $version }
menu-new-version = NEUE VERSION { $version } VERFÜGBAR
    .facts = Öffnet die Download-Seite

## Einzelmissionsbildschirm

menu-career-sortie = KARRIERE-EINSATZ
menu-tour-sortie = { $pilot }  //  EINSATZ { $sortie } VON { $length } DER DIENSTZEIT
menu-msn = MISSIONSPLANUNGSSYSTEM  //  MSN { $seed }
menu-no-targets = Für diese Dienstzeit stehen keine Ziele mehr
menu-plan-route = ROUTE PLANEN
    .facts =
        Die Karte des Schauplatzes mit der Abdeckung feindlicher Radare und SAMs
        Navigationspunkte hinzufügen, verschieben und entfernen
        Ziele und Landebasis bleiben fest
menu-loadout = BEWAFFNUNG
    .facts =
        Die Außenlasten jedes Schachts oder Pylons wählen
        Beginnt mit den Waffen des Briefings
menu-generating = WIRD ERZEUGT...
menu-back-records = Zurück zu den Pilotenakten
menu-back-main = Zurück zum Hauptmenü
menu-new-sortie = NEUER EINSATZ
menu-new-mission = NEUE MISSION
    .facts =
        Würfelt andere Ziele
        Behält alle Optionen und die Startzeit
menu-load = LADEN
    .facts =
        Im Flug gespeicherte Missionen (Menü: MISSION SPEICHERN)
        Dort weiterfliegen, wo gespeichert wurde
menu-fly = FLIEGEN
    .facts = Zur Mission des Briefings starten
menu-lined-up = AUF DER PISTE BEGINNEN
    .facts =
        An: du beginnst auf der Piste, startbereit
        Aus: du beginnst auf dem Vorfeld und rollst zur Piste; deine Rottenflieger rollen hinter dir
menu-cold-start = KALTSTART
    .facts =
        An: auf dem Vorfeld ist alles aus: Triebwerk anlassen, Avionik einschalten und das INS ausrichten
        Aus: alles an und ausgerichtet
menu-fly-vr = IN VR FLIEGEN
    .facts =
        Startet das Spiel im VR-Headset neu
        Fliegt genau diese Mission
    .no-mission = Erzeugen Sie zuerst eine Mission
    .no-runtime = Keine OpenXR-Laufzeit (Monado, WiVRn, SteamVR) aktiv
menu-vr-failed = VR-Start nicht möglich: { $error }

## Missionsübersicht

summary-theater = SCHAUPLATZ
summary-situation = LAGE
summary-mission = MISSION
summary-opponents = GEGNER
summary-time = ZEIT
summary-weather = WETTER
summary-fuel = TREIBSTOFF
summary-night = Nacht
summary-day = Tag
summary-time-value = { $daytime }  Start { $depart }
summary-weather-value = { $sky }  Sicht { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Bewaffnung: { $stores }
summary-intelligence = AUFKLÄRUNG
aircraft-rah66 =
    .facts =
        Getarnter Aufklärungshubschrauber
        Schächte: Hellfire oder Stinger
        Im Radar schwer zu sehen, langsam oder schwebend
menu-ai-flight = KI-Flug
    .facts =
        KI-Flugzeuge
        Klassisch: die Jets der KI fliegen wie auf Schienen mit fester Geschwindigkeit und ignorieren Raketen, die auf sie abgefeuert werden
        Realistisch: ein Flugmodell wie deines (Schub, Widerstand, g-Grenzen): enge Kurven und Steigflüge kosten sie Fahrt
        Realistisch: sie verteidigen sich gegen Raketen, die sie bemerken: Cranken von Seite zu Seite gegen weite Schüsse, Abtauchen mit Flares oder Düppeln gegen nahe
menu-terrain = Gelände
    .facts =
        Geländehöhe
        Klassisch: der flache Boden des Originalspiels (Berge bleiben)
        Realistisch: Hügelland und höhere Hochländer; Bodeneinheiten, SAM-Stellungen und Piloten können sich dahinter verstecken
aircraft-oh58 =
    .facts =
        Bewaffneter Aufklärungshubschrauber, wendig
        Waffenträger: Hellfire, Stinger oder .50-cal-MG-Behälter
        Mastvisier, Helmanzeige
aircraft-ch47 =
    .facts =
        Transporthubschrauber mit Tandemrotoren
        Hängt Nachschub- und Logistiklasten an
        Kein Drehmoment auszugleichen: die Rotoren heben sich auf
aircraft-c5 =
    .facts =
        Vierstrahliger strategischer Transporter
        Fliegt Munition zwischen den Fliegerhorsten
        Schwer: rollt und rotiert langsam
aircraft-ac130 =
    .facts =
        Seitlich feuerndes Kanonenflugzeug
        40-mm- und 105-mm-Geschütze, gerichtet mit dem Zielbehälter
        Im Linkskreis fliegen, damit die Geschütze tragen

menu-wind = Wind
wind-random = Zufällig
    .facts =
        Passend zum Wetter: Gewitter bringen den stärksten Wind
        Ändert sich mit jeder neuen Mission
wind-calm = Windstill
    .facts =
        0-3 kt
        Ruhige Luft, spiegelglatte See
wind-light = Schwach
    .facts =
        5-10 kt
        Kleine Wellen
wind-moderate = Mäßig
    .facts =
        12-18 kt, Böen bis 25 kt
        Schaumkronen, Schiffe rollen leicht
wind-strong = Stark
    .facts =
        20-30 kt, Böen bis 45 kt
        Turbulenz in Bodennähe, raue See
wind-gale = Sturm
    .facts =
        32-45 kt, Böen bis 65 kt
        Schwere Turbulenz, hohe See, bewegte Trägerdecks
