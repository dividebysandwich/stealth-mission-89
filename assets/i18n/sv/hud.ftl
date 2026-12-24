# Spelets meddelanden på HUD:en och flygningens 2D-överlägg. HUD:en ritar dem i versaler utan
# accenter; avionikens egna ord (CCIP, THR, KM, MAX...) förblir engelska.

hud-no-ejection-seat = INGEN KATAPULTSTOL
hud-catapult-power = FULL KRAFT FÖR START
hud-catapult-wait = VÄNTAR PÅ KATAPULT
hud-waypoint-reached = Waypoint { $waypoint } nådd
hud-crew-landing = Pilot: inflygning för landning
hud-crew-takeoff = Pilot: startar
hud-select-camera = VÄLJ KAMERA
hud-open-bay = ÖPPNA UTRYMMET
hud-camera-page = SIDA { $page }
hud-target-in-view-shoot = MÅL I SIKTE - FOTOGRAFERA
hud-target-in-view = MÅL I SIKTE
hud-aim-at-target = RIKTA MOT MÅL
hud-photo = FOTO { $state }
hud-rearmed = Ombeväpnad och tankad
hud-jett-select = Välj en station att fälla
hud-jettisoned = Station { $station } fälld
hud-jett-off = Selektiv fällning av
hud-jett-station = Fällning: station { $station } { $store }
hud-iff = IFF-förfrågan
hud-observing = Observerar - avsluta uppdraget från menyn
hud-landed-rearm = Landad - beväpna om eller avsluta flygningen
hud-divert-accept = Omdirigering: { $title } - { $key } för att acceptera
hud-objective-achieved = Målet uppnått

## Skärmen vid uppdragets slut

end-accomplished = genomfört
end-not-accomplished = ej genomfört
end-primary = Primärt mål { $result }
end-secondary = Sekundärt mål { $result }
end-kills = Nedskjutningar: { $air } flygplan, { $ground } markmål
end-time = Uppdragstid { $time }
end-damage = Skador: { $hits } träffar
end-training = Övningsuppdrag

## Panelen för nedskjuten pilot

csar-flare = SIGNALRAKET
csar-faster = SNABBARE
csar-normal = NORMAL TID
csar-skip = HOPPA ÖVER UPPHÄMTNING
csar-parachute = FALLSKÄRM UTLÖST
csar-on-ground = PÅ MARKEN
csar-down = NEDSKJUTEN PÅ FIENTLIGT OMRÅDE
csar-pickup = RÄDDNING   UH-60 STRAX OVANFÖR - UPPHÄMTNING
csar-inbound = RÄDDNING   UH-60 { $km } KM { $direction } - PÅ ANFLYGNING
csar-fire-flare = RÄDDNING   UH-60 { $km } KM { $direction } - SKJUT EN SIGNALRAKET NÄR DEN ÄR NÄRA
csar-enemy = FIENDE    { $count } HIND, NÄRMASTE { $km } KM
csar-flares = SIGNALRAKETER   { $count }      PÅ MARKEN { $time }

## Samarbetsmeddelanden på panelen (src/player_notices.rs), luftvärnskonsolens notering

notice-joined = { $pilot } gick med
notice-left = { $pilot } lämnade
notice-lost-connection = { $pilot } tappade anslutningen
st-select-track = Välj ett spår först
hud-auto-hover = AUTOSVÄVNING
hud-auto-start-on = AUTOMATISK START
hud-auto-start-off = AUTOMATISK START AV
hud-auto-start-done = MOTORERNA GÅR
hud-hover-too-fast = FÖR SNABBT FÖR SVÄVNING (ÖVER { $knots } KT)
csar-abort = AVBRYT
radio-wing-title = ROTEKAMRAT
radio-wing-engage = Anfall mitt mål
radio-wing-sams = Anfall SAM
radio-wing-cover = Skydda mig
radio-wing-rejoin = Anslut
radio-wing-rtb = Återvänd till basen
radio-wing-trail = I rad
radio-wing-spread = Bredvid
radio-wing-ground = Anfall markmål
radio-wing-air = Anfall luftmål
radio-wing-type = Anfall denna måltyp
radio-wing-callsign = Två
radio-menu-title = RADIO
radio-station-wingman = Rotekamrat
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Begär luftläge
radio-awacs-bogey-dope = Närmaste fiende
radio-awacs-reinforce = Begär förstärkning
radio-awacs-nearest-base = Närmaste egna bas
radio-atc-title = ATC
radio-atc-approach = Begär inflygning
radio-atc-weather = Begär väder
radio-station-ground = Markpersonal
radio-ground-power = Anslut markström
radio-ground-air = Anslut startluft
radio-ground-disconnect = Koppla bort
hud-ground-power = MARK: STRÖM PÅ
hud-ground-air = MARK: LUFT PÅ
hud-ground-disconnected = MARK: BORTKOPPLAD
radio-panel-hint = RÖR + AVTRYCKARE, ELLER SPAK: UPP/NER, HÖGER = ANROP, VÄNSTER = TILLBAKA
