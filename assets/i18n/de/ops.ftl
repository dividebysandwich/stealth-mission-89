# Der Einsatzbildschirm der Kampagne (src/campaign/ops.rs).

ops-thunderstorms = GEWITTER
ops-wx-short = WETTER { $now }, { $next } UM { $at }
ops-wx-line = { $weather } Wechsel zu { $next } um { $at }.
ops-clock = TAG { $day }  { $time }
ops-landed-at = GELANDET IN { $base }
ops-ground-crew = Die Bodenmannschaft ist bereit
ops-rearm = AUFMUNITIONIEREN UND TANKEN
ops-end-sortie = EINSATZ BEENDEN
ops-on-server = AUF { $server }
ops-serving = SERVER
ops-tab-missions = MISSIONEN
ops-tab-map = KRIEGSKARTE
ops-tab-flights = FLÜGE
ops-tab-air-defence = LUFTABWEHR
ops-tab-forces = KRÄFTE
ops-tab-players = SPIELER
ops-tab-debrief = NACHBESPRECHUNG
ops-tab-log = LOGBUCH
ops-tab-chat = CHAT
ops-top-campaign = KAMPAGNE
ops-view-war = KRIEG
ops-view-ground = BODEN
ops-view-weather = WETTER
ops-bar-missions = Missionen auf der Tafel: { $count }
ops-bar-hint = Zielmarkierung oder MISSIONEN anklicken, um eine zu wählen, eine Einheit, um ihr live zuzusehen
ops-filter-all = ALLE
ops-filter-attack = ANGRIFF
ops-filter-support = UNTERSTÜTZUNG
ops-watch = ZUSEHEN
ops-blue = BLAU { $count }
ops-red = ROT { $count }
ops-war-over = Der Krieg ist vorbei
ops-running = Kriegssimulation läuft
ops-save-exit = SPEICHERN UND BEENDEN
ops-disconnect = TRENNEN
ops-leave-local = SPEICHERN UND DIE KAMPAGNE VERLASSEN?
    .text = Der Krieg hält an, bis Sie ihn fortsetzen. Flugzeuge in der Luft gehen verloren; laufende Luftlandungen beginnen wieder an ihrer Basis.
ops-leave-host = SPEICHERN UND DAS HOSTEN DER KAMPAGNE BEENDEN?
    .text = Die beigetretenen Spieler werden getrennt und der Krieg hält an, bis Sie ihn fortsetzen. Flugzeuge in der Luft gehen verloren; laufende Luftlandungen beginnen wieder an ihrer Basis.
ops-leave-client = VOM SERVER TRENNEN?
    .text = Die Kampagne geht auf dem Server weiter; hier wird nichts gespeichert. Ihr Einsatz endet.
ops-leave-stay = Zum Bleiben links einen anderen Knopf wählen.
ops-unit-destroyed = { $unit } zerstört: zurück zum Einsatzbildschirm

## Missionen

ops-section-missions = Missionen
ops-threat = BEDROHUNG { $threat }
ops-no-missions = Keine Missionen: An der Front ist es ruhig
ops-ai-helicopter = Ein KI-Hubschrauber übernimmt in { $time }, wenn es kein UH-60-Pilot tut
ops-defences = Abwehr: { $sams } SAM-Stellungen, Bedrohung { $threat }
ops-recon-intel = AUFKLÄRUNGSERGEBNISSE
ops-order-insertion = LUFTLANDUNG BEFEHLEN
    .facts = Fliegen Sie Begleitschutz, um sie zu decken, oder führen Sie sie im UH-60
ops-from = Von
ops-planned-by-group = Von der Gruppe geplant
ops-stores = { $aircraft } - Außenlasten: { $stores }
ops-fly-uh60 = UH-60 FLIEGEN
ops-accept = MISSION ANNEHMEN
ops-fly-with-ai = STARTEN
ops-take-control = STEUER ÜBERNEHMEN
    .facts = Ein Flugzeug der KI-Rotte von dort aus weiterfliegen, wo es ist
ops-join-gunner = ALS SCHÜTZE EINSTEIGEN
    .facts = An die Schützenkonsole dieses Flugzeugs: den Zielbehälter schwenken und die Seitenkanonen abfeuern, während sein Pilot fliegt
    .ai = An die Schützenkonsole dieses Flugzeugs: die KI kreist um den Punkt, den du mit dem Zielbehälter hältst
ops-planning = PLANT: { $pilots }
ops-flying = FLIEGT: { $pilots }
ops-package = PACKAGE mit { $kinds }: Erfüllen Sie hier zwei Arten innerhalb von { $mins } min, je +{ $bonus } Punkte
ops-sead-on-way = KI-SEAD ist unterwegs
ops-request-sead = KI-SEAD ANFORDERN ({ $cost } Material, { $aircraft } Flugzeuge)
    .facts = Eigene Angriffsflugzeuge greifen vor Ihnen eine SAM-Stellung dieses Ortes an
    .disabled = Nicht genug Material oder Flugzeuge am Boden (siehe KRÄFTE)

## Regeln, Material, Kräfte

ops-rule-damage = realistischer Schaden
ops-rule-guidance = realistische Lenkung
ops-rule-no-crashes = Absturzschutz
ops-rule-time = durchgehende Zeit
ops-rule-friendly-fire = Eigenbeschuss
ops-rule-airframe-losses = Verluste kosten Ressourcen
ops-rule-no-ai-missions = keine eigenen KI-Einsätze
ops-rule-classic = klassisch
ops-materiel = MATERIAL
ops-materiel-blue = BLAU { $materiel } (+{ $income }/h)
ops-materiel-red = ROT { $materiel } (+{ $income }/h)
ops-crew-tempo = FEINDTEMPO ×{ $pace }
ops-due = T-{ $mins } min
ops-due-now = JETZT
ops-front-blue = FRONT: BLAU GEWINNT
ops-front-red = FRONT: ROT GEWINNT
ops-front-even = FRONT: HÄLT
ops-operation = Einnahme von { $place }:
ops-friendly = EIGENE
ops-enemy = FEIND
ops-section-forces = Kräfte
ops-places-held = Gehaltene Orte
ops-materiel-row = Material
ops-income = Einnahmen pro Stunde
ops-income-from = aus
ops-income-sources = { $base } + { $places } Orte x { $per_place } + { $cities } Städte x { $per_city }
ops-fighters-ground = Jäger am Boden
ops-helicopters-ground = Hubschrauber am Boden
ops-in-air = In der Luft
ops-in-air-value = { $fighters } Jäger, { $strike } Angriffsflugzeuge, { $helicopters } Hubschrauber
ops-since-start = Seit Beginn
ops-earned = verdient
ops-repairs = Reparaturen
ops-operations = Einsätze, Angriffe, Luftlandungen
ops-new-aircraft = neue Flugzeuge
ops-lost = verloren (Städte, Piloten)
ops-section-how = So funktioniert es
ops-how =
    Jede Seite erhält jede Stunde Material: einen Grundbetrag, mehr für jeden gehaltenen Ort und für jede unzerstörte Stadt darunter. Bombardieren Sie die Städte des Feindes (ABRIEGELUNG), um seine Einnahmen zu kürzen.
    Die KI bezahlt alles, was sie tut: Reparaturen, jeden Jägereinsatz, Angriffe und ihre eigenen Luftlandungen. Fehlt ihr Material, bleiben ihre Schäden unrepariert und ihre Flugzeuge am Boden.
    Die KI fliegt nur die Flugzeuge, die sie hat; abgeschossen sind sie weg, gelandet fliegen sie wieder. Jede Stunde kauft jede Seite neue, solange ihr Material reicht.
    Ihnen fehlt nie etwas: Ihre Flugzeuge, Ihre Basen (bombardiert oder nicht) und die Hubschrauber Ihrer eigenen Luftlandebefehle sind immer da.
ops-how-repairs = Jede Seite repariert nur wenige Stellungen gleichzeitig (mehr mit mehr intakten Städten), frontnahe zuerst, und eine kurz nach der Reparatur erneut zerstörte Stellung braucht jedes Mal länger.
ops-how-airframes = Verluste kosten Ressourcen: jedes Flugzeug, das ein Pilot verliert, ist ein Jäger oder Hubschrauber weniger für die eigene KI.
ops-section-prices = Preise
ops-price-airfield = Reparatur Flugplatz
ops-price-sam = Reparatur SAM-Stellung
ops-price-city = Stadt wiederaufgebaut
ops-price-ship = Reparatur Schiff
ops-price-gun = Geschütz oder MANPADS-Trupp
ops-price-sortie = Jägereinsatz
ops-price-raid = Angriff
ops-price-insertion = KI-Luftlandung
ops-price-fighter = Neuer Jäger
ops-price-helicopter = Neuer Hubschrauber
ops-price-city-lost = Stadt zerstört (verloren)
ops-price-captured = Pilot gefangen (verloren)

## Kriegskarte

ops-click-to-watch = { $unit } - klicken zum Beobachten
ops-section-legend = Legende
ops-legend-friendly-airfield = Eigener Flugplatz
ops-legend-enemy-airfield = Feindlicher Flugplatz
ops-legend-city = Eigene / feindliche Stadt
ops-legend-airfield = Eigener / feindlicher Flugplatz
ops-legend-insertion = Luftlanderoute
ops-legend-missions = Missionen auf der Tafel
ops-legend-defence-reach = Luftabwehrstellungen und Reichweite
ops-watch-hint = Eine Einheit anklicken, um sie live zu beobachten
ops-map-hint = Mausrad: Zoom, Ziehen: verschieben
ops-patriot = Patriot-Batterie
ops-nasams = NASAMS-Batterie
ops-manned-by = Bemannt von { $pilot }
ops-manned-by-other = Von einem anderen Spieler bemannt
ops-control = ÜBERNEHMEN
    .facts = Ihre Konsole übernehmen

## Nachbesprechung, Ende, Logbuch, Chat

ops-no-sortie = Noch kein Einsatz geflogen
ops-section-sortie = Einsatz
ops-achieved = ZIEL ERREICHT
ops-not-achieved = ZIEL NICHT ERREICHT
ops-waiting-raid = WARTEN AUF DEN ANGRIFF
ops-waiting-insertion = WARTEN AUF DIE LUFTLANDUNG
ops-flight-time = Flugzeit { $mins } min
ops-kills = Abschüsse: { $air } Flugzeuge, { $ground } am Boden
ops-kill-near = { $what } - { $place }
ops-kill-weapon = { $what } - { $place } ({ $weapon }, { $km } km)
ops-crew = Besatzung: { $names }
ops-points = { $points } Punkte
ops-points-bonus = { $points } Punkte (Package-Bonus +{ $bonus })
ops-campaign-points = { $rank } - { $points } Kampagnenpunkte
ops-campaign-record = Kampagne: { $sorties } Einsätze, { $won } Ziele erreicht
ops-section-meanwhile = Inzwischen
ops-section-effects = Deine Wirkung auf den Krieg
ops-victory = SIEG
    .text = Der Feind hält keinen Flugplatz mehr: Der Schauplatz gehört uns.
ops-defeat = NIEDERLAGE
    .text = Kein eigener Flugplatz ist mehr übrig: Der Schauplatz ist verloren.
ops-end-day = Tag { $day }. Eigene Orte { $friendly }, feindliche Orte { $enemy }.
ops-next-campaign = DIE NÄCHSTE KAMPAGNE BEGINNT IN { $time }
ops-next-campaign-now = DIE NÄCHSTE KAMPAGNE BEGINNT
ops-next-from-menu = Starten Sie die nächste Kampagne im Hauptmenü.
ops-section-log = Kampagnenlogbuch
ops-section-chat = Chat
ops-no-messages = Noch keine Nachrichten
ops-message = Nachricht
    .hint = Nachricht eingeben, Enter sendet
ops-send = SENDEN

## Briefing

ops-briefing = MISSIONSBRIEFING
ops-briefing-line = Von { $base } - { $km } km zum Ziel - { $aircraft } - Außenlasten: { $stores }
brief-choose-aircraft = FLUGZEUG WÄHLEN
brief-aircraft-for = Maschinen in { $base } für { $kind }
brief-next = WEITER: { $step }
brief-from = { $aircraft } ab { $base }, { $km } km zum Ziel
ops-route-locked = Route gesperrt: { $pilots } fliegt sie
ops-route-threats = ROUTE UND BEDROHUNGEN
ops-take-off = STARTEN
ops-radars-shown = Gezeigte Radare: von eigenen Flugzeugen entdeckt, noch intakt

## Spieler

ops-section-players = Spieler
ops-col-name = NAME
ops-col-status = STATUS
ops-col-sorties = EINSÄTZE
ops-col-points = PUNKTE
ops-col-pilot = PILOT
ops-col-objectives = ZIELE
ops-col-kills = ABSCH. LUFT/BODEN
ops-col-medal = BESTE AUSZEICHNUNG
ops-you = (Sie)
ops-host = HOST
ops-status-planning = Plant { $title }
ops-status-board = An der Missionstafel
ops-status-flying = Fliegt { $title } - { $aircraft }
ops-status-reconnecting = Verbindung verloren - Flugzeug { $seconds } s gehalten
ops-status-gunner = Schütze bei { $pilot }: { $title } - { $aircraft }
ops-flown = { $flown } ({ $won } erreicht)
ops-section-leaderboard = Bestenliste
ops-alone = Sie fliegen allein. Um gemeinsam zu fliegen, hosten Sie diese Kampagne über MEHRSPIELER im Hauptmenü.
ops-rules = Regeln dieser Kampagne (seit ihrem Beginn): { $rules }
ops-no-sorties = Noch keine Einsätze geflogen
ops-ai-load = Ein KI-Hubschrauber übernimmt eine Ladung in { $time }, wenn kein UH-60-Pilot es tut
ops-ai-takes-off = Start in { $time }
ops-ai-aircraft = KI { $aircraft }
ops-cargo-in = Fracht { $delivered } von { $loads } angekommen - der Hubschrauberlandeplatz wartet noch { $time } h
ops-rule-classic-terrain = klassisches Gelände
ops-rule-classic-ai-flight = klassischer KI-Flug
ops-layers-hint = EBENEN (oben rechts): was die Karte zeigt
ops-map-tab = KARTE
ops-on-radio = IM FUNK
ops-mute = STUMM
    .facts = Diesen Spieler im Funk hören (oder nicht)
ops-unmute = HÖREN

## Flights

ops-section-flights = Eigene Flüge
ops-no-flights = Keine eigenen Flugzeuge in der Luft oder startbereit
ops-flight-pilot = Pilot:
ops-flight-gunner = Schütze:
ops-seat-ai = KI
ops-seat-free = frei
ops-flight-airborne = In der Luft
ops-flight-on-ground = Am Boden
ops-flight-starting = Anlassen
ops-wind-rising = Wind zunehmend auf etwa { $kt } kt.
ops-filter-frags = FRAGS
ops-fragged-by = FRAG von { $pilot }
fr-frag-mission = FRAG-MISSION
    .facts = Eine eigene Mission erstellen: Art der Mission und Ziel auf der Karte wählen
fr-title = FRAG-MISSION
fr-banner = FRAG { $kind }: Ziel auf der Karte anklicken
fr-hint-sead = 1 bis { $max } bekannte feindliche SAM-Stellungen oder Radare auf der Karte anklicken, alle höchstens 30 km von der ersten entfernt
fr-hint-strike = Einen feindlichen Flugplatz auf der Karte anklicken
fr-hint-interdiction = Eine feindliche Stadt, einen Flugplatz oder eine strategische Einrichtung auf der Karte anklicken
fr-hint-cas = Einen Ort mit feindlicher Flak, eine Batterie, einen Iskander-TEL oder -Startplatz oder eine Panzerkolonne auf der Karte anklicken (eine feindliche Kolonne stoppen, einer eigenen den Weg freimachen)
fr-hint-recon = Einen feindlichen Ort auf der Karte anklicken
fr-hint-anti-ship = Ein feindliches Schiff auf der Karte anklicken
fr-hint-cap = Den zu haltenden Punkt auf der Karte anklicken
fr-none-picked = Kein Ziel gewählt
fr-remove = Entfernen
tk-strike = TOMAHAWK-SCHLAG
    .facts = Marschflugkörper der Begleitschiffe des Trägerverbands auf ein Ziel auf der Karte anfordern, gegen Material
tk-banner = TOMAHAWK-SCHLAG: Ziel auf der Karte anklicken
tk-hint = Eine bekannte feindliche SAM-Stellung, einen Flugplatz, ein Schiff, eine Anlage oder eine Batterie auf der Karte anklicken
tk-missiles = Flugkörper
tk-cost = { $cost } Material · Einschlag etwa { $mins } min nach dem Auftrag
tk-order = ANFORDERN
fr-open = Ihre offenen FRAGs: { $count } von { $max }
fr-targets = Ziele: { $count }
fr-frag = FRAG
    .facts = Die Mission auf die Tafel setzen. Sie, andere Spieler oder die KI können sie fliegen
fr-cancel-frag = FRAG STORNIEREN
