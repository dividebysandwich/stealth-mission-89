# Die Meldungen des Spiels im HUD und in den 2D-Einblendungen des Flugs (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). Das HUD zeigt sie in Großbuchstaben ohne Umlaute; die
# Wörter der Avionik (CCIP, THR, KM, MAX...) bleiben englisch.

hud-no-ejection-seat = KEIN SCHLEUDERSITZ
hud-catapult-power = VOLLGAS ZUM START
hud-catapult-wait = WARTEN AUF KATAPULT
hud-waypoint-reached = Wegpunkt { $waypoint } erreicht
hud-crew-landing = Pilot: Anflug zur Landung
hud-crew-takeoff = Pilot: Start
hud-select-camera = KAMERA WÄHLEN
hud-open-bay = SCHACHT ÖFFNEN
hud-camera-page = SEITE { $page }
hud-target-in-view-shoot = ZIEL IM BILD - AUSLÖSEN
hud-target-in-view = ZIEL IM BILD
hud-aim-at-target = ZIEL ANVISIEREN
hud-photo = FOTO { $state }
hud-rearmed = Aufmunitioniert und betankt
hud-jett-select = Station zum Notabwurf wählen
hud-jettisoned = Station { $station } abgeworfen
hud-jett-off = Selektiver Notabwurf aus
hud-jett-station = Abwurf: Station { $station } { $store }
hud-iff = IFF-Abfrage
hud-observing = Beobachter - Mission im Menü beenden
hud-landed-rearm = Gelandet - aufmunitionieren oder Einsatz beenden
hud-divert-accept = Umleitung: { $title } - { $key } zum Annehmen
hud-objective-achieved = Ziel erreicht

## Einblendung am Missionsende

end-accomplished = erfüllt
end-not-accomplished = nicht erfüllt
end-primary = Primärziel { $result }
end-secondary = Sekundärziel { $result }
end-kills = Abschüsse: { $air } Flugzeuge, { $ground } Bodenziele
end-time = Missionszeit { $time }
end-damage = Schaden: { $hits } Treffer
end-training = Übungsmission

## Die Anzeige des abgeschossenen Piloten

csar-flare = SIGNALFACKEL
csar-faster = SCHNELLER
csar-normal = NORMALE ZEIT
csar-skip = BERGUNG ÜBERSPRINGEN
csar-parachute = FALLSCHIRM OFFEN
csar-on-ground = AM BODEN
csar-down = AM BODEN IN FEINDGEBIET
csar-pickup = RETTUNG   UH-60 ÜBER IHNEN - AUFNAHME
csar-inbound = RETTUNG   UH-60 { $km } KM { $direction } - IM ANFLUG
csar-fire-flare = RETTUNG   UH-60 { $km } KM { $direction } - SIGNALFACKEL ZÜNDEN, WENN NAH
csar-enemy = FEIND     { $count } HIND, NÄCHSTER { $km } KM
csar-flares = FACKELN  { $count }      AM BODEN SEIT { $time }

## Koop-Hinweise auf der Anzeige (src/player_notices.rs), der Hinweis der Luftabwehrkonsole

notice-joined = { $pilot } ist beigetreten
notice-left = { $pilot } hat das Spiel verlassen
notice-lost-connection = { $pilot } hat die Verbindung verloren
st-select-track = Zuerst eine Spur wählen
hud-auto-hover = AUTO-SCHWEBEN
hud-auto-start-on = AUTOMATISCHER START
hud-auto-start-off = AUTOMATISCHER START AUS
hud-auto-start-done = TRIEBWERKE LAUFEN
hud-hover-too-fast = ZU SCHNELL ZUM SCHWEBEN (ÜBER { $knots } KT)
csar-abort = ABBRUCH
radio-wing-title = ROTTENFLIEGER
radio-wing-engage = Mein Ziel angreifen
radio-wing-sams = SAMs angreifen
radio-wing-cover = Gib mir Deckung
radio-wing-rejoin = Aufschließen
radio-wing-rtb = Zurück zur Basis
radio-wing-trail = Hintereinander
radio-wing-spread = Nebeneinander
radio-wing-ground = Bodenziele angreifen
radio-wing-air = Luftziele angreifen
radio-wing-type = Diesen Zieltyp angreifen
radio-wing-callsign = Zwei
radio-menu-title = FUNK
radio-station-wingman = Rottenflieger
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Lagebild anfordern
radio-awacs-bogey-dope = Nächster Gegner
radio-awacs-reinforce = Verstärkung anfordern
radio-awacs-nearest-base = Nächste eigene Basis
radio-atc-title = ATC
radio-atc-approach = Anflug anfordern
radio-atc-weather = Wetter anfordern
radio-station-ground = Bodenpersonal
radio-ground-power = Bodenstrom anschließen
radio-ground-air = Anlassluft anschließen
radio-ground-disconnect = Abkoppeln
hud-ground-power = BODEN: STROM AN
hud-ground-air = BODEN: LUFT AN
hud-ground-disconnected = BODEN: ABGEKOPPELT
radio-panel-hint = BERÜHREN + ABZUG, ODER STICK: AUF/AB, RECHTS = RUFEN, LINKS = ZURÜCK
