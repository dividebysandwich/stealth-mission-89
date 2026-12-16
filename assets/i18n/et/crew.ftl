## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Meeskond
crew-name-pilot = Piloot
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Laskur

## The menu's lines: what the player says

radio-crew-route = Marsruut...
radio-crew-altitude = Kõrgus...
radio-crew-pattern = Ründeviis...
radio-crew-next-waypoint = Järgmine teekonnapunkt
radio-crew-prev-waypoint = Eelmine teekonnapunkt
radio-crew-direct-primary = Otse põhieesmärgile
radio-crew-direct-secondary = Otse teisesele eesmärgile
radio-crew-home = Vii meid koju
radio-crew-orbit = Tiiruta siin
radio-crew-noe = Vii meid alla NOE-le
radio-crew-low = Mine madalale
radio-crew-medium = Mine keskmisele kõrgusele
radio-crew-high = Mine kõrgele
radio-crew-level = Rünnak horisontaallennult
radio-crew-dive = Rünnak pikeerides
radio-crew-popup = Rünnak hüppega
radio-crew-laydown = Rünnak madallennult
radio-crew-loft = Rünnak kabreerides
radio-crew-abort = Katkesta rünnak
radio-crew-attack-primary = Ründa põhieesmärki
radio-crew-attack-secondary = Ründa teisest eesmärki
radio-crew-engage-air = Ründa lähimat õhuohtu
radio-crew-engage-ground = Ründa lähimat maaohtu
radio-crew-hold-fire = Tuld mitte avada
radio-crew-resume = Jätka

## The AI pilot's answers and calls

crew-ack-waypoint = Selge, suund teekonnapunkti { $waypoint }
crew-ack-direct-primary = Selge, otse põhieesmärgile
crew-ack-direct-secondary = Selge, otse teisesele eesmärgile
crew-ack-home = Selge, suund koju
crew-ack-orbit = Selge, tiirutan siin
crew-ack-noe = Selge, lähme päris maapinna lähedale
crew-ack-low = Selge, lähen madalale
crew-ack-medium = Selge, tõusen keskmisele kõrgusele
crew-ack-high = Selge, lähen kõrgele
crew-ack-level = Selge, rünnak horisontaallennult
crew-ack-dive = Selge, pikeerime peale
crew-ack-popup = Selge, rünnak hüppega
crew-ack-laydown = Selge, madallennult üle
crew-ack-loft = Selge, viskame kabreerides
crew-ack-abort = Selge, sihtmärgilt ära, tagasi marsruudile
crew-ack-resume = Selge, jätkan
crew-unable-no-point = Ei saa, sellist punkti marsruudil pole
crew-unable-no-attack = Rünnakut pole käimas
crew-say-reached = Teekonnapunkt { $waypoint }, edasi mööda marsruuti
crew-say-taking-off = Stardin
crew-say-landing = Tulen maanduma
crew-say-run-in = Lähenen sihtmärgile
crew-say-bombs-away = Pommid läinud
crew-say-shrike-away = Shrike läinud
crew-say-again = Ei visanud, teen uue ringi
crew-say-off-target = Sihtmärgilt ära, tagasi marsruudil
crew-say-target-destroyed = Sihtmärk hävitatud, tagasi marsruudil
crew-say-engaging = Ründan bandiiti
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Rakett, järsk pööre vasakule
crew-say-break-right = Rakett, järsk pööre paremale
crew-say-rolling-in = Lähen peale
crew-say-popping-up = Teen hüppe
crew-say-pulling-up = Tõmban üles

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Selge, tegelen põhieesmärgiga
crew-ack-attack-secondary = Selge, tegelen teisese eesmärgiga
crew-ack-engage-air = Selge, bandiit kella { $clock } suunas, { $miles } miili
crew-ack-engage-ground = Selge, oht kella { $clock } suunas, { $miles } miili
crew-ack-hold-fire = Tuld ei ava
crew-unable-primary-done = Põhieesmärk on täidetud
crew-unable-secondary-done = Teisene eesmärk on täidetud
crew-unable-no-bandit = Ekraanil bandiiti pole
crew-unable-no-threat = Maaohtu pole näha
crew-say-designated = Sihtmärk tähistatud, kella { $clock } suunas, { $miles } miili
crew-say-locked = Lukus, kella { $clock } suunas, { $miles } miili
crew-say-primary-destroyed = Põhieesmärk hävitatud
crew-say-secondary-destroyed = Teisene eesmärk hävitatud
crew-say-splash = Splash one
crew-say-threat-destroyed = Sihtmärk hävitatud
crew-say-good-kill = Hea allatulistamine
crew-say-good-hits = Head tabamused
wing-say-splash = Splash one, hea lask, juht
wing-say-good-hits = Head tabamused, juht
crew-say-resuming = Jätkan
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Kardaani piirist väljas, pööra vasakule
crew-say-bandit = Bandiit, kella { $clock } suunas, { $miles } miili
crew-say-spike = Spike, { $label }, kella { $clock } suunas
crew-say-launch = Raketistart, kella { $clock } suunas
crew-say-contact = Kontakt, kella { $clock } suunas, { $miles } miili, küsitlen
crew-say-friendly = IFF näitab oma, jätan ta rahule
