## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Įgula
crew-name-pilot = Pilotas
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Šaulys

## The menu's lines: what the player says

radio-crew-route = Maršrutas...
radio-crew-altitude = Aukštis...
radio-crew-pattern = Atakos būdas...
radio-crew-next-waypoint = Kitas waypoint
radio-crew-prev-waypoint = Ankstesnis waypoint
radio-crew-direct-primary = Tiesiai į pagrindinį taikinį
radio-crew-direct-secondary = Tiesiai į antrinį taikinį
radio-crew-home = Skrisk namo
radio-crew-orbit = Suk ratus čia
radio-crew-noe = Leiskis į NOE
radio-crew-low = Skrisk žemai
radio-crew-medium = Kilk į vidutinį aukštį
radio-crew-high = Skrisk aukštai
radio-crew-level = Ataka horizontaliai
radio-crew-dive = Ataka pikiruojant
radio-crew-popup = Pop-up ataka
radio-crew-laydown = Laydown ataka
radio-crew-loft = Loft ataka
radio-crew-abort = Nutrauk ataką
radio-crew-attack-primary = Pulk pagrindinį taikinį
radio-crew-attack-secondary = Pulk antrinį taikinį
radio-crew-engage-air = Pulk artimiausią oro grėsmę
radio-crew-engage-ground = Pulk artimiausią žemės grėsmę
radio-crew-hold-fire = Nešaudyk
radio-crew-resume = Tęsk

## The AI pilot's answers and calls

crew-ack-waypoint = Supratau, kursas į waypoint { $waypoint }
crew-ack-direct-primary = Supratau, tiesiai į pagrindinį taikinį
crew-ack-direct-secondary = Supratau, tiesiai į antrinį taikinį
crew-ack-home = Supratau, skrendam namo
crew-ack-orbit = Supratau, suku ratus čia
crew-ack-noe = Supratau, leidžiuosi prie pat žemės
crew-ack-low = Supratau, skrendu žemai
crew-ack-medium = Supratau, kylu į vidutinį aukštį
crew-ack-high = Supratau, kylu aukštai
crew-ack-level = Supratau, ataka horizontaliai
crew-ack-dive = Supratau, pikiruosim į jį
crew-ack-popup = Supratau, pop-up ataka
crew-ack-laydown = Supratau, žemas laydown
crew-ack-loft = Supratau, mesim loft būdu
crew-ack-abort = Supratau, nuo taikinio, grįžtu į maršrutą
crew-ack-resume = Supratau, tęsiu
crew-unable-no-point = Negaliu, tokio taško maršrute nėra
crew-unable-no-attack = Jokia ataka nevyksta
crew-say-reached = Waypoint { $waypoint }, toliau maršrutu
crew-say-taking-off = Kylu
crew-say-landing = Artėju tūpti
crew-say-run-in = Užeinu į taikinį
crew-say-bombs-away = Bombos numestos
crew-say-shrike-away = Shrike paleista
crew-say-again = Nenumesta, užeinu iš naujo
crew-say-off-target = Nuo taikinio, grįžtu į maršrutą
crew-say-target-destroyed = Taikinys sunaikintas, grįžtu į maršrutą
crew-say-engaging = Puolu banditą
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Raketa, staigiai kairėn
crew-say-break-right = Raketa, staigiai dešinėn
crew-say-rolling-in = Pikiruoju
crew-say-popping-up = Šoku aukštyn
crew-say-pulling-up = Traukiu aukštyn

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Supratau, dirbu su pagrindiniu taikiniu
crew-ack-attack-secondary = Supratau, dirbu su antriniu taikiniu
crew-ack-engage-air = Supratau, banditas { $clock } valandos kryptimi, mylių: { $miles }
crew-ack-engage-ground = Supratau, grėsmė { $clock } valandos kryptimi, mylių: { $miles }
crew-ack-hold-fire = Nešaudau
crew-unable-primary-done = Pagrindinis taikinys jau sutvarkytas
crew-unable-secondary-done = Antrinis taikinys jau sutvarkytas
crew-unable-no-bandit = Ekrane banditų nėra
crew-unable-no-threat = Žemės grėsmių nematyti
crew-say-designated = Taikinys pažymėtas, { $clock } valandos kryptimi, mylių: { $miles }
crew-say-locked = Užfiksuota, { $clock } valandos kryptimi, mylių: { $miles }
crew-say-primary-destroyed = Pagrindinis taikinys sunaikintas
crew-say-secondary-destroyed = Antrinis taikinys sunaikintas
crew-say-splash = Splash one
crew-say-threat-destroyed = Taikinys sunaikintas
crew-say-good-kill = Geras numušimas
crew-say-good-hits = Geri pataikymai
wing-say-splash = Splash one, geras šūvis, vade
wing-say-good-hits = Geri pataikymai, vade
crew-say-resuming = Tęsiu
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Už gimbalo ribų, suk kairėn
crew-say-bandit = Banditas, { $clock } valandos kryptimi, mylių: { $miles }
crew-say-spike = Spike, { $label }, { $clock } valandos kryptimi
crew-say-launch = Paleidimas, { $clock } valandos kryptimi
crew-say-contact = Kontaktas, { $clock } valandos kryptimi, mylių: { $miles }, užklausiu
crew-say-friendly = IFF rodo savą, palik jį
