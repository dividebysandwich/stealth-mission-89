## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Tripulación
crew-name-pilot = Piloto
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Artillero

## The menu's lines: what the player says

radio-crew-route = Ruta...
radio-crew-altitude = Altitud...
radio-crew-pattern = Perfil de ataque...
radio-crew-next-waypoint = Siguiente waypoint
radio-crew-prev-waypoint = Waypoint anterior
radio-crew-direct-primary = Directo al objetivo principal
radio-crew-direct-secondary = Directo al objetivo secundario
radio-crew-home = Llévanos a casa
radio-crew-orbit = Orbita aquí
radio-crew-noe = Bájanos a NOE
radio-crew-low = Baja
radio-crew-medium = Ve a altitud media
radio-crew-high = Sube alto
radio-crew-level = Ataque nivelado
radio-crew-dive = Ataque en picado
radio-crew-popup = Ataque pop-up
radio-crew-laydown = Ataque laydown
radio-crew-loft = Ataque loft
radio-crew-abort = Aborta el ataque
radio-crew-attack-primary = Ataca el objetivo principal
radio-crew-attack-secondary = Ataca el objetivo secundario
radio-crew-engage-air = Ataca la amenaza aérea más cercana
radio-crew-engage-ground = Ataca la amenaza terrestre más cercana
radio-crew-hold-fire = Alto el fuego
radio-crew-resume = Continúa

## The AI pilot's answers and calls

crew-ack-waypoint = Recibido, rumbo al waypoint { $waypoint }
crew-ack-direct-primary = Recibido, directo al objetivo principal
crew-ack-direct-secondary = Recibido, directo al objetivo secundario
crew-ack-home = Recibido, rumbo a casa
crew-ack-orbit = Recibido, orbitando aquí
crew-ack-noe = Recibido, bajando a ras de suelo
crew-ack-low = Recibido, bajando
crew-ack-medium = Recibido, subiendo a altitud media
crew-ack-high = Recibido, subiendo alto
crew-ack-level = Recibido, ataque nivelado
crew-ack-dive = Recibido, entraremos en picado
crew-ack-popup = Recibido, ataque pop-up
crew-ack-laydown = Recibido, laydown a baja cota
crew-ack-loft = Recibido, lanzaremos en loft
crew-ack-abort = Recibido, fuera del blanco, de vuelta a la ruta
crew-ack-resume = Recibido, continuando
crew-unable-no-point = Imposible, no hay tal punto en la ruta
crew-unable-no-attack = No hay ningún ataque en curso
crew-say-reached = Waypoint { $waypoint }, seguimos la ruta
crew-say-taking-off = Despegando
crew-say-landing = En aproximación para aterrizar
crew-say-run-in = En carrera hacia el blanco
crew-say-bombs-away = Bombas fuera
crew-say-shrike-away = Shrike fuera
crew-say-again = Sin lanzamiento, damos otra pasada
crew-say-off-target = Fuera del blanco, de vuelta a la ruta
crew-say-target-destroyed = Blanco destruido, de vuelta a la ruta
crew-say-engaging = Atacando al bandido
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Misil, rompiendo a la izquierda
crew-say-break-right = Misil, rompiendo a la derecha
crew-say-rolling-in = Entrando al ataque
crew-say-popping-up = Subiendo para el pop-up
crew-say-pulling-up = Tirando arriba

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Recibido, trabajando el objetivo principal
crew-ack-attack-secondary = Recibido, trabajando el objetivo secundario
crew-ack-engage-air = Recibido, bandido a las { $clock }, { $miles } millas
crew-ack-engage-ground = Recibido, amenaza a las { $clock }, { $miles } millas
crew-ack-hold-fire = Alto el fuego
crew-unable-primary-done = El objetivo principal está hecho
crew-unable-secondary-done = El objetivo secundario está hecho
crew-unable-no-bandit = Ningún bandido en pantalla
crew-unable-no-threat = Ninguna amenaza terrestre a la vista
crew-say-designated = Blanco designado, a las { $clock }, { $miles } millas
crew-say-locked = Blocado, a las { $clock }, { $miles } millas
crew-say-primary-destroyed = Objetivo principal destruido
crew-say-secondary-destroyed = Objetivo secundario destruido
crew-say-splash = Splash one
crew-say-threat-destroyed = Blanco destruido
crew-say-good-kill = Buen derribo
crew-say-good-hits = Buenos impactos
wing-say-splash = Splash one, buen tiro, líder
wing-say-good-hits = Buenos impactos, líder
crew-say-resuming = Continuando
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Fuera del cardán, vírala a la izquierda
crew-say-bandit = Bandido, a las { $clock }, { $miles } millas
crew-say-spike = Spike, { $label }, a las { $clock }
crew-say-launch = Lanzamiento, a las { $clock }
crew-say-contact = Contacto, a las { $clock }, { $miles } millas, interrogando
crew-say-friendly = El IFF dice amigo, lo dejo
