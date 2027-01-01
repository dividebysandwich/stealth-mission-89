# Der Bewaffnungseditor (src/loadout.rs). Die Waffennamen sind die echten, nicht übersetzt.

loadout-none = Keine
loadout-briefed = BRIEFING
    .facts = Die Außenlasten aus dem Missionsbriefing
loadout-own = Deine eigene Bewaffnung: Sie kommt bei den nächsten Missionen dieser Art mit diesem Flugzeug wieder. { loadout-briefed } stellt die der Mission wieder her.
loadout-clear = LEEREN
    .facts = Alle Aufhängepunkte leer
loadout-sync = ROTTE ABGLEICHEN
    .facts = Die anderen dieser Mission, die noch im Briefing sind, bekommen dieses Flugzeug und diese Bewaffnung
loadout-synced = Flugzeug und Bewaffnung von { $name }, dem Planer der Mission
loadout-done = FERTIG
loadout-no-hardpoints = Keine Aufhängepunkte
loadout-no-stores = Dieses Fluggerät trägt keine Außenlasten
loadout-fantasy = Nicht am echten Flugzeug
loadout-empty = Leer
loadout-out-of-stock = Für diese Mission nicht vorrätig
loadout-mirror = Gleich auf beiden Seiten
    .facts = Belädt auch { $station }
loadout-stores = Außenlasten
loadout-stations = Stationen
loadout-click-drawing = Oder eine Station auf der Zeichnung anklicken
loadout-needs-equipment = Die Mission braucht ihre Kamera oder Sonderausrüstung

## Wofür jede Waffe dient (Waffentypen 0 bis 20)

# AIM-9M Sidewinder
weapon-role-0 = Luft-Luft, Infrarotsuchkopf, kurze Reichweite
# AIM-120A AMRAAM
weapon-role-1 = Luft-Luft, Radarsuchkopf, mittlere Reichweite
# AGM-88A HARM
weapon-role-2 = Radarbekämpfungsrakete: Radare und SAM-Stellungen
# Penguin 3 ASM
weapon-role-3 = Seezielflugkörper
# AGM-84A Harpoon
weapon-role-4 = Seezielflugkörper großer Reichweite
# AGM-65 Maverick
weapon-role-5 = TV-gelenkte Rakete: Fahrzeuge, Bunker, Gebäude
# GBU-12 Paveway
weapon-role-6 = Lasergelenkte Bombe: harte Ziele
# Mk 20 Rockeye
weapon-role-7 = Streubombe: weiche Ziele und Flächenziele
# Durandal
weapon-role-8 = Bombe gegen Start- und Landebahnen
# Mk 82 LDGP
weapon-role-9 = 500-lb-Freifallbombe
# Mk 82 Snakeye
weapon-role-10 = 500-lb-Verzögerungsbombe für Abwürfe aus geringer Höhe
# Mk 20 Rockeye II
weapon-role-11 = Streubombe: Panzer und Flächenziele
# Mk 122 Fireye
weapon-role-12 = Brandbombe
# CBU-72 FAE
weapon-role-13 = Aerosolbombe: Flächenziele
# Mk 35 incendiary
weapon-role-14 = Brand-Streubombe
# ISCB-1 mines
weapon-role-15 = Minen zur Gebietssperrung
# IR/optical camera
weapon-role-16 = Aufklärungsfotos des Ziels
# 1900 lb fuel tank
weapon-role-17 = Zusatztreibstoff, beim Abwurf übernommen
# Special cargo
weapon-role-18 = Nachschub oder Fracht für die Mission
# 20 mm cannon
weapon-role-19 = Die Bordkanone (keine Außenlast)
# AGM-114 Hellfire
weapon-role-20 = Lasergelenkte Panzerabwehrrakete: fliegt dorthin, wohin der Zielbehälter blickt

## Wie jede Waffe eingesetzt wird (Entfernungen in den km des HUD, Höhen in Fuß)

employment-0 = Reichweite: 1-12 km, frontal weiter
employment-1 = Reichweite: 1-38 km, frontal weiter
employment-2 =
    Reichweite: 9-50 km
    Abschuss: 5.000-20.000 ft
employment-3 =
    Reichweite: 6-14 km (klassische Lenkung: 13-14 km)
    Abschuss: 100-500 ft
employment-4 =
    Reichweite: 6-41 km
    Abschuss: 2.000-5.000 ft
employment-5 =
    Reichweite: 5-10 km
    Abschuss: 2.000-5.000 ft
employment-6 =
    Reichweite: 1,5 km bis 2,5-mal die Höhe, LOCK stetig (14 km aus 15.000 ft, 18 km aus 25.000 ft)
    Abwurf: 15.000-25.000 ft
employment-8 =
    Reichweite: 0,9-1,3 km vor der Startbahn
    Abwurf: 200-500 ft
employment-9 =
    Reichweite: 5-11 km vor dem Ziel
    Abwurf: 3.000-20.000 ft
employment-12 =
    Reichweite: 0,9-2,2 km vor dem Ziel
    Abwurf: 100-500 ft
employment-16 = Reichweite: Fotos aus 2-8 km (je mehr Gegner, desto näher), Nase auf das Ziel
employment-18 = Reichweite: bei „Drop supplies now“ abwerfen, höchstens 4 km von der Absetzzone
employment-20 =
    Reichweite: 4-8 km
    Abschuss: 2.000-3.000 ft
employment-guided-cluster =
    Reichweite: 1,5 km bis 2,5-mal die Höhe, LOCK stetig (3,7 km aus 3.000 ft, 6 km aus 5.000 ft)
    Abwurf: 3.000-5.000 ft
employment-medium-retarded =
    Reichweite: 1,1-1,6 km vor dem Ziel
    Abwurf: 300-1.000 ft
employment-low-retarded =
    Reichweite: 0,9-1,3 km vor dem Ziel
    Abwurf: 200-500 ft

## Aufhängepunkte

hardpoint-left-bay = Linker Schacht
hardpoint-right-bay = Rechter Schacht
hardpoint-left-wing-bay = Linker Flügelschacht
hardpoint-right-wing-bay = Rechter Flügelschacht
hardpoint-station-1-left-wingtip = Station 1, linke Flügelspitze
hardpoint-station-2-left-outer-wing = Station 2, linker Außenflügel
hardpoint-station-3-left-wing = Station 3, linker Flügel
hardpoint-station-4-left-inner-wing = Station 4, linker Innenflügel
hardpoint-station-5-centreline = Station 5, Rumpfmitte
hardpoint-station-6-right-inner-wing = Station 6, rechter Innenflügel
hardpoint-station-7-right-wing = Station 7, rechter Flügel
hardpoint-station-8-right-outer-wing = Station 8, rechter Außenflügel
hardpoint-station-9-right-wingtip = Station 9, rechte Flügelspitze
hardpoint-station-1-left-wingtip-rail = Station 1, Startschiene linke Flügelspitze
hardpoint-station-2-left-outer-pylon = Station 2, linker Außenpylon
hardpoint-station-3-left-inner-pylon = Station 3, linker Innenpylon
hardpoint-station-4-right-inner-pylon = Station 4, rechter Innenpylon
hardpoint-station-5-right-outer-pylon = Station 5, rechter Außenpylon
hardpoint-station-6-right-wingtip-rail = Station 6, Startschiene rechte Flügelspitze
hardpoint-tornado-left-wing-rail = Linker Flügel, Sidewinder-Schiene
hardpoint-tornado-left-wing-pylon = Pylon am linken Flügel
hardpoint-tornado-left-shoulder-forward = Linke Rumpfschulter, vorn
hardpoint-tornado-left-shoulder-aft = Linke Rumpfschulter, hinten
hardpoint-tornado-right-shoulder-aft = Rechte Rumpfschulter, hinten
hardpoint-tornado-right-shoulder-forward = Rechte Rumpfschulter, vorn
hardpoint-tornado-right-wing-pylon = Pylon am rechten Flügel
hardpoint-tornado-right-wing-rail = Rechter Flügel, Sidewinder-Schiene
hardpoint-a10-1-left-outer-wing = Station 1, linker Außenflügel
hardpoint-a10-2-left-wing = Station 2, linker Flügel
hardpoint-a10-3-left-wing = Station 3, linker Flügel
hardpoint-a10-4-left-centre-wing = Station 4, linker mittlerer Flügel
hardpoint-a10-5-left-fuselage = Station 5, linker Rumpf
hardpoint-a10-6-centreline = Station 6, Rumpfmitte
hardpoint-a10-7-right-fuselage = Station 7, rechter Rumpf
hardpoint-a10-8-right-centre-wing = Station 8, rechter mittlerer Flügel
hardpoint-a10-9-right-wing = Station 9, rechter Flügel
hardpoint-a10-10-right-wing = Station 10, rechter Flügel
hardpoint-a10-11-right-outer-wing = Station 11, rechter Außenflügel
hardpoint-av8b-1-left-rail = Station 1, linke Sidewinder-Schiene
hardpoint-av8b-3-left-middle-wing = Station 3, linker Flügel Mitte
hardpoint-av8b-4-left-inboard-wing = Station 4, linker Flügel innen
hardpoint-av8b-6-right-inboard-wing = Station 6, rechter Flügel innen
hardpoint-av8b-7-right-middle-wing = Station 7, rechter Flügel Mitte
hardpoint-av8b-9-right-rail = Station 9, rechte Sidewinder-Schiene
hardpoint-f22-left-side-bay = Linker Seitenschacht (Sidewinder)
hardpoint-f22-left-main-bay = Hauptschacht, linke Hälfte
hardpoint-f22-right-main-bay = Hauptschacht, rechte Hälfte
hardpoint-f22-right-side-bay = Rechter Seitenschacht (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Station 4, linker Schacht, außen
hardpoint-f35c-5-left-inner-bay = Station 5, linker Schacht, innen (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Station 7, rechter Schacht, innen (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Station 8, rechter Schacht, außen
hardpoint-fa18e-8-right-inner-wing = Station 8, rechter Innenflügel
hardpoint-fa18e-10-right-outer-wing = Station 10, rechter Außenflügel
hardpoint-fa18e-11-right-wingtip = Station 11, rechte Flügelspitze
hardpoint-a6-1-left-outer-wing = Station 1, linker Außenflügel
hardpoint-a6-2-left-inner-wing = Station 2, linker Innenflügel
hardpoint-a6-4-right-inner-wing = Station 4, rechter Innenflügel
hardpoint-a6-5-right-outer-wing = Station 5, rechter Außenflügel
hardpoint-f14-1a-left-shoulder = Station 1A, linke Schulterschiene
hardpoint-f14-1b-left-glove = Station 1B, linker Flügelhandschuh-Pylon
hardpoint-f14-2-left-nacelle = Station 2, linke Triebwerksgondel
hardpoint-f14-3-left-front-tunnel = Station 3, vorderer Tunnel, links
hardpoint-f14-4-left-rear-tunnel = Station 4, hinterer Tunnel, links
hardpoint-f14-5-right-rear-tunnel = Station 5, hinterer Tunnel, rechts
hardpoint-f14-6-right-front-tunnel = Station 6, vorderer Tunnel, rechts
hardpoint-f14-7-right-nacelle = Station 7, rechte Triebwerksgondel
hardpoint-f14-8b-right-glove = Station 8B, rechter Flügelhandschuh-Pylon
hardpoint-f14-8a-right-shoulder = Station 8A, rechte Schulterschiene
hardpoint-f111-3a-left-rail = Station 3A, linke Sidewinder-Schiene
hardpoint-f111-3-left-outer-wing = Station 3, linker Außenflügel
hardpoint-f111-4-left-inner-wing = Station 4, linker Innenflügel
hardpoint-f111-5-right-inner-wing = Station 5, rechter Innenflügel
hardpoint-f111-6-right-outer-wing = Station 6, rechter Außenflügel
hardpoint-f111-6a-right-rail = Station 6A, rechte Sidewinder-Schiene
hardpoint-f4-1-left-outboard = Station 1, linker Außenpylon
hardpoint-f4-2a-left-outer-rail = Station 2A, linke äußere Sidewinder-Schiene
hardpoint-f4-2-left-inboard = Station 2, linker Innenpylon
hardpoint-f4-2b-left-inner-rail = Station 2B, linke innere Sidewinder-Schiene
hardpoint-f4-3-left-forward-well = Station 3, linke vordere Sparrow-Mulde
hardpoint-f4-4-left-aft-well = Station 4, linke hintere Sparrow-Mulde
hardpoint-f4-5-centreline = Station 5, Rumpfmitte
hardpoint-f4-6-right-aft-well = Station 6, rechte hintere Sparrow-Mulde
hardpoint-f4-7-right-forward-well = Station 7, rechte vordere Sparrow-Mulde
hardpoint-f4-8b-right-inner-rail = Station 8B, rechte innere Sidewinder-Schiene
hardpoint-f4-8-right-inboard = Station 8, rechter Innenpylon
hardpoint-f4-8a-right-outer-rail = Station 8A, rechte äußere Sidewinder-Schiene
hardpoint-f4-9-right-outboard = Station 9, rechter Außenpylon
hardpoint-f15e-2a-left-outer-rail = Station 2A, linke äußere Raketenschiene
hardpoint-f15e-2-left-wing = Station 2, linker Flügelpylon
hardpoint-f15e-2b-left-inner-rail = Station 2B, linke innere Raketenschiene
hardpoint-f15e-lcft-outer = Linker konformer Tank, äußere Reihe
hardpoint-f15e-lcft-inner = Linker konformer Tank, innere Reihe
hardpoint-f15e-3c-left-forward-cft = Station 3C, linker konformer Tank, vordere Rakete
hardpoint-f15e-4c-left-aft-cft = Station 4C, linker konformer Tank, hintere Rakete
hardpoint-f15e-7c-right-aft-cft = Station 7C, rechter konformer Tank, hintere Rakete
hardpoint-f15e-6c-right-forward-cft = Station 6C, rechter konformer Tank, vordere Rakete
hardpoint-f15e-rcft-inner = Rechter konformer Tank, innere Reihe
hardpoint-f15e-rcft-outer = Rechter konformer Tank, äußere Reihe
hardpoint-f15e-8b-right-inner-rail = Station 8B, rechte innere Raketenschiene
hardpoint-f15e-8-right-wing = Station 8, rechter Flügelpylon
hardpoint-f15e-8a-right-outer-rail = Station 8A, rechte äußere Raketenschiene
hardpoint-c5-hold = Frachtraum (Abwurfpaletten)
hardpoint-ch47-cabin = Kabine (Fallschirmjäger)
weapon-role-21 = Luft-Luft, Infrarot-Suchkopf, sehr kurze Reichweite
employment-21 = Reichweite: 1-6 km, bei frontalem Anflug mehr
loadout-none-in-stock = (nicht auf Lager)
loadout-empties = Leert Station { $stations } beim Beladen
loadout-empties-two = Leert die Stationen { $first } und { $second } beim Beladen
hardpoint-oh58-left-pylon = Linker Waffenträger
hardpoint-oh58-right-pylon = Rechter Waffenträger
hardpoint-mh60r-left-outer = Linke Außenstation (Hellfire-Werfer)
hardpoint-mh60r-left-inner = Linke Innenstation
hardpoint-mh60r-right-inner = Rechte Innenstation
hardpoint-typhoon-5-left-front-fuselage = Station 5, linker Rumpf, vorn
hardpoint-typhoon-6-left-rear-fuselage = Station 6, linker Rumpf, hinten
hardpoint-typhoon-7-centreline = Station 7, Rumpfmitte
hardpoint-typhoon-8-right-rear-fuselage = Station 8, rechter Rumpf, hinten
hardpoint-typhoon-9-right-front-fuselage = Station 9, rechter Rumpf, vorn
hardpoint-typhoon-10-right-inner-wing = Station 10, rechter Innenflügel
hardpoint-typhoon-11-right-wing = Station 11, rechter Flügel
hardpoint-typhoon-12-right-wing = Station 12, rechter Flügel
hardpoint-typhoon-13-right-outer-wing = Station 13, rechter Außenflügel
weapon-role-22 = MG-Behälter: wird wie die Bordkanone geschossen, entlang der Nase
employment-22 = Reichweite: bis 1,5 km, 500 Schuss pro Behälter
weapon-role-23 = Sensorgezündete Waffe: vierzig Skeets feuern auf die Fahrzeuge unter ihrem Muster
employment-23 =
    Gelenkt zu dem beim Auslösen mit dem Zielbehälter markierten Punkt
    Auslösen: über der auf der SMS-Seite eingestellten Öffnungshöhe (500-3.000 ft)
weapon-role-24 = Leichttorpedo: sinkt am Fallschirm, sucht unter Wasser und steuert ein U-Boot an
employment-24 =
    Programmiert auf der WPN-Seite des Sensoroperators: Kurs, Aktivierungsverzögerung, Suchmuster
    Auslösen: über Wasser, unter 300 ft und 100 kt
weapon-role-25 = Abstandsflugkörper gegen Landziele: fliegt zum Ziel, dann lenkt ihn der Pilot über das Suchkopfbild
employment-25 =
    Programmiert auf der SLAM-Seite: Reiseflughöhe, Suchkopfentfernung, primäres oder sekundäres Ziel
    Reichweite: bis 250 km, vier gleichzeitig in der Luft
weapon-role-26 = Gleitbombe: gleitet zum bezeichneten Punkt, Reichweite wächst mit Abwurfhöhe und Geschwindigkeit
employment-26 =
    Ziel: Punkt des Pods oder Bodenaufschaltung, sonst das Primärziel
    Reichweite: etwa 20 km tief, bis 130 km aus großer Höhe; die Luftabwehr kann sie abschießen
weapon-role-27 = Luftgestützter Täuschkörper: fliegt mit der Signatur eines Flugzeugs in die Luftabwehr und zieht ihre Flugkörper auf sich
employment-27 =
    Fliegt zum bezeichneten Punkt, dann geradeaus weiter, bis zu 10 Minuten
    Für Ziele harmlos
weapon-role-28 = Fallschirmjäger: ein Trupp Soldaten zum Absetzen über einem Ort, den sie einnehmen
employment-28 =
    Aus den Türen der C-5 (zwei Trupps) oder über die Rampe der CH-47 (ein Trupp) über der Absetzzone
    Absprung zwischen 500 und 1500 ft über Grund, unter 150 kt; der Großteil eines Trupps muss in der Zone landen
weapon-role-29 = Taktischer Störbehälter: drückt die gestörten Radare auf ihre Durchbrennreichweite herunter
employment-29 =
    Eingestellt auf der JAM-Seite: je Behälter ein Radar oder ein Sektor, ein oder aus
    Stören macht dich aus größerer Entfernung sichtbar
weapon-role-30 = Flugplatz-Angriffsbehälter: legt Krater-Bomblets und Panzerabwehrminen an Fallschirmen auf einen 500 m langen Streifen
employment-30 =
    Bleibt am Pylon und wirft zwei Sekunden lang ab; tief und im Horizontalflug über das Ziel fliegen
    Aus höchstens 1000 ft über Grund; drei Krater sperren eine Piste, die Minen warten auf Fahrzeuge
weapon-role-31 = Ungelenkte 70-mm-Raketen im Behälter: Paare oder Salven gegen Fahrzeuge und Truppen im Freien
employment-31 =
    Mit dem Raketenvisier (CCIP) zielen: es zeigt, wo eine jetzt abgefeuerte Rakete einschlägt
    Drücken für ein Paar, halten für eine Salve; am besten aus flachem Sturzflug unter 4 km
weapon-role-32 = Lasergelenkte 70-mm-Raketen: jede steuert auf den Laserpunkt des Zielbehälters
employment-32 =
    Den Zielbehälter auf das Ziel richten und in Flugrichtung feuern; sie drehen auf den Punkt ein
    Bis 6 km; den Behälter bis zum Einschlag auf dem Ziel halten
weapon-role-33 = 1000-lb-Freifallbombe
weapon-role-34 = 2000-lb-Freifallbombe
weapon-role-35 = Radarbekämpfungsrakete: Radare und SAM-Stellungen, auf kurze Entfernung
employment-35 =
    Reichweite: 9-20 km
    Abschuss: 3.000-10.000 ft
weapon-role-36 = Ungelenkte 127-mm-Raketen im Behälter: Paare oder Salven gegen Fahrzeuge und Truppen im Freien
employment-36 =
    Mit dem Raketenvisier (CCIP) zielen: es zeigt, wo eine jetzt abgefeuerte Rakete einschlägt
    Drücken für ein Paar, halten für eine Salve; am besten aus flachem Sturzflug unter 6 km
weapon-role-37 = Radarbekämpfungsrakete auf Sidewinder-Basis: Radare und SAM-Stellungen, vom Hubschrauber oder aus dem Tiefflug
employment-37 =
    Reichweite: 1-10 km
    Unter 1.000 ft steigt sie hoch und stürzt sich von oben auf das Radar
# AIM-54C Phoenix
weapon-role-38 = Luft-Luft, radargelenkt, große Reichweite: bis zu sechs Ziele zugleich
employment-38 =
    Reichweite: 2-76 km, frontal weiter
    Das Radar führt sie auf ihrer Spur; ihr eigener Suchkopf ab 10 nmi (PH ACT: ab der Schiene)
# AIM-7M Sparrow
weapon-role-39 = Luft-Luft, halbaktiver Radarsuchkopf, mittlere Reichweite
employment-39 =
    Reichweite: 1-31 km, frontal weiter
    Die Einzelzielverfolgung des Radars bis zum Treffer halten
# AIM-174B
weapon-role-40 = Luft-Luft, radargelenkt, große Reichweite
employment-40 = Reichweite: 3-112 km, frontal weiter
# ALARM
weapon-role-41 = Radarbekämpfungsrakete mit Lauermodus: Radare und SAM-Stellungen
employment-41 =
    Reichweite: 9-32 km gegen ein aufgeschaltetes Radar
    Sonst steigt sie über den Punkt, hängt 30 s am Fallschirm und stürzt sich auf ein Radar, das darunter einschaltet
# MICA IR
weapon-role-42 = Luft-Luft, Infrarotsuchkopf, mittlere Reichweite
employment-42 = Reichweite: 1-22 km, frontal weiter
# MICA EM
weapon-role-43 = Luft-Luft, Radarsuchkopf, mittlere Reichweite
employment-43 = Reichweite: 1-36 km, frontal weiter
# AASM Hammer
weapon-role-44 = Gleitbombe mit Raketenmotor: gleitet zum bezeichneten Punkt, Reichweite wächst mit Abwurfhöhe und Geschwindigkeit
employment-44 =
    Ziel: Punkt des Pods oder Bodenaufschaltung, sonst das Primärziel
    Reichweite: etwa 14 km tief, bis 55 km aus großer Höhe; die Luftabwehr kann sie abschießen
# Meteor
weapon-role-45 = Luft-Luft, radargelenkt, große Reichweite
employment-45 = Reichweite: 1-72 km, frontal weiter
# ASRAAM
weapon-role-46 = Luft-Luft, Infrarotsuchkopf, kurze Reichweite
employment-46 = Reichweite: 1-27 km, frontal weiter
loadout-wingmen = ROTTENFLIEGER
    .facts = 1 bis 3 KI-Rottenflieger im selben Flugzeug mit denselben Waffen starten gestaffelt nach dir (oder schließen in der Luft auf) und fliegen eine V-Formation; das Funkmenü ({ KEY("RadioMenu") }) gibt ihnen Befehle

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Aufklärungsdaten über ein im DLIR verfolgtes Ziel sammeln
employment-sigint =
    SIGINT POD wählen; Enter schaltet die Erfassung ein und aus.
    Schacht öffnen und das Aufklärungsziel im DLIR aufgeschaltet halten, in Erfassungsreichweite.
    Maskierung, Speicher, verlorene Verfolgung, Wetter und geschlossene Klappen unterbrechen die Erfassung; der Fortschritt bleibt je Ziel erhalten.
    Nötige Reichweite und Erfassungszeit hängen vom Schwierigkeitsgrad ab; den Fortschritt zeigt das mittlere MFD.
