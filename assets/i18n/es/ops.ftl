# La pantalla de operaciones de la campaña (src/campaign/ops.rs).

ops-thunderstorms = TORMENTAS
ops-wx-short = METEO { $now }, { $next } A LAS { $at }
ops-wx-line = { $weather } Cambio a { $next } a las { $at }.
ops-clock = DÍA { $day }  { $time }
ops-landed-at = ATERRIZADO EN { $base }
ops-ground-crew = El personal de tierra está listo
ops-rearm = REARMAR Y REPOSTAR
ops-end-sortie = TERMINAR LA SALIDA
ops-on-server = EN { $server }
ops-serving = SERVIDOR
ops-tab-missions = MISIONES
ops-tab-map = MAPA DE GUERRA
ops-tab-flights = VUELOS
ops-tab-air-defence = DEFENSA AÉREA
ops-tab-forces = FUERZAS
ops-tab-players = JUGADORES
ops-tab-debrief = DEBRIEFING
ops-tab-log = REGISTRO
ops-tab-chat = CHAT
ops-top-campaign = CAMPAÑA
ops-view-war = GUERRA
ops-view-ground = TIERRA
ops-view-weather = TIEMPO
ops-bar-missions = Misiones en el tablón: { $count }
ops-bar-hint = Pulse un marcador de objetivo o MISIONES para elegir una, una unidad para verla en directo
ops-filter-all = TODAS
ops-filter-attack = ATAQUE
ops-filter-support = APOYO
ops-watch = VER
ops-blue = AZUL { $count }
ops-red = ROJO { $count }
ops-war-over = La guerra ha terminado
ops-running = Simulación de la guerra en curso
ops-save-exit = GUARDAR Y SALIR
ops-disconnect = DESCONECTAR
ops-leave-local = ¿GUARDAR Y ABANDONAR LA CAMPAÑA?
    .text = La guerra se detiene hasta que la reanude. Los aviones en vuelo se pierden; las inserciones en curso vuelven a empezar desde su base.
ops-leave-host = ¿GUARDAR Y DEJAR DE SERVIR LA CAMPAÑA?
    .text = Los jugadores conectados se desconectan y la guerra se detiene hasta que la reanude. Los aviones en vuelo se pierden; las inserciones en curso vuelven a empezar desde su base.
ops-leave-client = ¿DESCONECTARSE DEL SERVIDOR?
    .text = La campaña continúa en el servidor; aquí no se guarda nada. Su salida termina.
ops-leave-stay = Para quedarse, elija otro botón a la izquierda.
ops-unit-destroyed = Destruido: { $unit }. Vuelta a operaciones

## Misiones

ops-section-missions = Misiones
ops-threat = AMENAZA { $threat }
ops-no-missions = No hay misiones: el frente está en calma
ops-ai-helicopter = Un helicóptero de la IA se encarga en { $time } si ningún piloto de UH-60 lo hace
ops-defences = Defensas: { $sams } emplazamientos SAM, amenaza { $threat }
ops-recon-intel = INTELIGENCIA DE RECO
ops-order-insertion = ORDENAR LA INSERCIÓN
    .facts = Vuele la escolta para cubrirlos, o diríjalos en el UH-60
ops-from = Desde
ops-planned-by-group = Planificada por el grupo
ops-stores = { $aircraft } - cargas: { $stores }
ops-fly-uh60 = VOLAR EL UH-60
ops-accept = ACEPTAR LA MISIÓN
ops-fly-with-ai = DESPEGAR
ops-take-control = TOMAR EL MANDO
    .facts = Sigue volando una aeronave del vuelo de la IA desde donde está
ops-join-gunner = UNIRSE COMO ARTILLERO
    .facts = Siéntate en la consola del artillero de esta aeronave: mueve el pod de designación y dispara los cañones laterales mientras su piloto vuela
    .ai = Siéntate en la consola del artillero de esta aeronave: la IA orbita alrededor del punto que mantienes con el pod de designación
ops-planning = PLANIFICANDO: { $pilots }
ops-flying = EN VUELO: { $pilots }
ops-package = PAQUETE con { $kinds }: cumpla dos tipos aquí en { $mins } min, +{ $bonus } puntos cada uno
ops-sead-on-way = La SEAD de la IA está en camino
ops-request-sead = SOLICITAR SEAD DE LA IA ({ $cost } de material, { $aircraft } aviones)
    .facts = Aviones de ataque amigos atacan un emplazamiento SAM de este lugar antes que usted
    .disabled = No hay suficiente material o aviones en tierra (ver FUERZAS)

## Reglas, material, fuerzas

ops-rule-damage = daños realistas
ops-rule-guidance = guiado realista
ops-rule-no-crashes = protección contra colisiones
ops-rule-time = tiempo continuo
ops-rule-friendly-fire = fuego amigo
ops-rule-airframe-losses = las pérdidas cuestan recursos
ops-rule-no-ai-missions = sin misiones de IA aliada
ops-rule-classic = clásicas
ops-materiel = MATERIAL
ops-materiel-blue = AZUL { $materiel } (+{ $income }/h)
ops-materiel-red = ROJO { $materiel } (+{ $income }/h)
ops-crew-tempo = RITMO ENEMIGO ×{ $pace }
ops-due = T-{ $mins } min
ops-due-now = AHORA
ops-front-blue = FRENTE: AZUL AVANZA
ops-front-red = FRENTE: ROJO AVANZA
ops-front-even = FRENTE: ESTABLE
ops-operation = Toma de { $place }:
ops-friendly = AMIGOS
ops-enemy = ENEMIGOS
ops-section-forces = Fuerzas
ops-places-held = Lugares controlados
ops-materiel-row = Material
ops-income = Ingresos por hora
ops-income-from = de ellos
ops-income-sources = { $base } + { $places } lugares x { $per_place } + { $cities } ciudades x { $per_city }
ops-fighters-ground = Cazas en tierra
ops-helicopters-ground = Helicópteros en tierra
ops-in-air = En vuelo
ops-in-air-value = { $fighters } cazas, { $strike } de ataque, { $helicopters } helicópteros
ops-since-start = Desde el inicio
ops-earned = ganado
ops-repairs = reparaciones
ops-operations = salidas, incursiones, inserciones
ops-new-aircraft = nuevos aviones
ops-lost = pérdidas (ciudades, pilotos)
ops-section-how = Funcionamiento
ops-how =
    Cada bando gana material cada hora: una cantidad fija, más por cada lugar que controla y por cada ciudad intacta entre ellos. Bombardee las ciudades enemigas (INTERDICCIÓN) para reducir sus ingresos.
    La IA paga todo lo que hace: reparaciones, cada salida de caza, incursiones y sus propias inserciones. Sin material, sus daños quedan sin reparar y sus aviones se quedan en tierra.
    La IA solo vuela los aviones que tiene; derribados, se pierden; aterrizados, vuelven a volar. Cada hora, cada bando compra otros nuevos mientras le dure el material.
    A usted nunca le falta nada: sus aviones, sus bases (bombardeadas o no) y los helicópteros de sus propias órdenes de inserción siempre están ahí.
ops-how-repairs = Cada bando repara solo unos pocos sitios a la vez (más con más ciudades intactas), primero los más cercanos al frente, y un sitio destruido de nuevo poco después de repararse tarda más cada vez.
ops-how-airframes = Las pérdidas cuestan recursos: cada aeronave que pierde un piloto es un caza o helicóptero menos para la IA aliada.
ops-section-prices = Precios
ops-price-airfield = Reparación de aeródromo
ops-price-sam = Reparación de emplazamiento SAM
ops-price-city = Ciudad reconstruida
ops-price-ship = Reparación de buque
ops-price-gun = Cañón o equipo MANPADS
ops-price-sortie = Salida de caza
ops-price-raid = Incursión
ops-price-insertion = Inserción de la IA
ops-price-fighter = Nuevo caza
ops-price-helicopter = Nuevo helicóptero
ops-price-city-lost = Ciudad destruida (pérdida)
ops-price-captured = Piloto capturado (pérdida)

## Mapa de guerra

ops-click-to-watch = { $unit } - clic para seguir
ops-section-legend = Leyenda
ops-legend-friendly-airfield = Aeródromo amigo
ops-legend-enemy-airfield = Aeródromo enemigo
ops-legend-city = Ciudad amiga / enemiga
ops-legend-airfield = Aeródromo propio / enemigo
ops-legend-insertion = Ruta de inserción
ops-legend-missions = Misiones del tablón
ops-legend-defence-reach = Emplazamientos antiaéreos y alcance
ops-watch-hint = Haga clic en una unidad para seguirla en directo
ops-map-hint = Rueda: zoom, arrastrar: desplazar
ops-patriot = Batería Patriot
ops-nasams = Batería NASAMS
ops-manned-by = Operada por { $pilot }
ops-manned-by-other = Operada por otro jugador
ops-control = TOMAR EL CONTROL
    .facts = Ocupar su consola

## Debriefing, final, registro, chat

ops-no-sortie = Todavía no se ha volado ninguna salida
ops-section-sortie = Salida
ops-achieved = OBJETIVO CUMPLIDO
ops-not-achieved = OBJETIVO NO CUMPLIDO
ops-waiting-raid = A LA ESPERA DE LA INCURSIÓN
ops-waiting-insertion = A LA ESPERA DE LA INSERCIÓN
ops-flight-time = Tiempo de vuelo { $mins } min
ops-kills = Derribos: { $air } aviones, { $ground } en tierra
ops-kill-near = { $what } - { $place }
ops-kill-weapon = { $what } - { $place } ({ $weapon }, { $km } km)
ops-crew = Tripulación: { $names }
ops-points = { $points } puntos
ops-points-bonus = { $points } puntos (bonificación de paquete +{ $bonus })
ops-campaign-points = { $rank } - { $points } puntos de campaña
ops-campaign-record = Campaña: { $sorties } salidas, { $won } objetivos cumplidos
ops-section-meanwhile = Mientras tanto
ops-section-effects = Tu efecto en la guerra
ops-victory = VICTORIA
    .text = El enemigo ya no controla ningún aeródromo: el teatro es nuestro.
ops-defeat = DERROTA
    .text = No queda ningún aeródromo amigo: el teatro está perdido.
ops-end-day = Día { $day }. Lugares amigos { $friendly }, lugares enemigos { $enemy }.
ops-next-campaign = LA PRÓXIMA CAMPAÑA EMPIEZA EN { $time }
ops-next-campaign-now = LA PRÓXIMA CAMPAÑA ESTÁ EMPEZANDO
ops-next-from-menu = Inicie la próxima campaña desde el menú principal.
ops-section-log = Registro de campaña
ops-section-chat = Chat
ops-no-messages = Todavía no hay mensajes
ops-message = Mensaje
    .hint = Escriba un mensaje; Intro lo envía
ops-send = ENVIAR

## Briefing

ops-briefing = BRIEFING DE MISIÓN
ops-briefing-line = Desde { $base } - { $km } km hasta el objetivo - { $aircraft } - cargas: { $stores }
brief-choose-aircraft = ELIJA SU AERONAVE
brief-aircraft-for = Aeronaves en { $base } para { $kind }
brief-next = SIGUIENTE: { $step }
brief-from = { $aircraft } desde { $base }, { $km } km al objetivo
ops-route-locked = Ruta bloqueada: { $pilots } la está volando
ops-route-threats = RUTA Y AMENAZAS
ops-take-off = DESPEGAR
ops-radars-shown = Radares mostrados: detectados por aviones amigos, aún en pie

## Jugadores

ops-section-players = Jugadores
ops-col-name = NOMBRE
ops-col-status = ESTADO
ops-col-sorties = SALIDAS
ops-col-points = PUNTOS
ops-col-pilot = PILOTO
ops-col-objectives = OBJETIVOS
ops-col-kills = DERRIBOS AIRE/TIERRA
ops-col-medal = MEJOR MEDALLA
ops-you = (usted)
ops-host = ANFITRIÓN
ops-status-planning = Planificando: { $title }
ops-status-board = En el tablón de misiones
ops-status-flying = En vuelo: { $title } - { $aircraft }
ops-status-reconnecting = Conexión perdida - avión mantenido { $seconds } s
ops-status-gunner = Artillero con { $pilot }: { $title } - { $aircraft }
ops-flown = { $flown } ({ $won } cumplidas)
ops-section-leaderboard = Clasificación
ops-alone = En solitario. Para volar juntos, aloje esta campaña desde MULTIJUGADOR en el menú principal.
ops-rules = Reglas de esta campaña (fijadas al inicio): { $rules }
ops-no-sorties = Todavía no se ha volado ninguna salida
ops-ai-load = Un helicóptero IA toma una carga en { $time } si un piloto de UH-60 no lo hace
ops-ai-takes-off = Despegue en { $time }
ops-ai-aircraft = IA { $aircraft }
ops-cargo-in = Carga { $delivered } de { $loads } entregada - el helipuerto espera { $time } h más
ops-rule-classic-terrain = terreno clásico
ops-rule-classic-ai-flight = vuelo de la IA clásico
ops-layers-hint = CAPAS (arriba a la derecha): lo que muestra el mapa
ops-map-tab = MAPA
ops-on-radio = EN LA RADIO
ops-mute = SILENCIAR
    .facts = Oír (o no) a este jugador en la radio
ops-unmute = ACTIVAR

## Flights

ops-section-flights = Vuelos aliados
ops-no-flights = Ninguna aeronave aliada en el aire ni esperando para despegar
ops-flight-pilot = Piloto:
ops-flight-gunner = Artillero:
ops-seat-ai = IA
ops-seat-free = libre
ops-flight-airborne = En el aire
ops-flight-on-ground = En tierra
ops-flight-starting = Arrancando
ops-wind-rising = Viento en aumento hasta unos { $kt } kt.
ops-filter-frags = FRAGS
ops-fragged-by = FRAG de { $pilot }
fr-frag-mission = MISIÓN FRAG
    .facts = Cree una misión propia: elija el tipo de misión y el objetivo en el mapa
fr-title = MISIÓN FRAG
fr-banner = FRAG { $kind }: haga clic en el objetivo en el mapa
fr-hint-sead = Haga clic en 1 a { $max } sitios SAM o radares enemigos conocidos en el mapa, todos a menos de 30 km del primero
fr-hint-strike = Haga clic en un aeródromo enemigo en el mapa
fr-hint-interdiction = Haga clic en una ciudad, un aeródromo o una instalación estratégica enemigos en el mapa
fr-hint-cas = Haga clic en una localidad con cañones enemigos, una batería, un TEL o un sitio de lanzamiento Iskander, o una columna blindada en el mapa (una columna enemiga a detener, una propia a la que abrir paso)
fr-hint-recon = Haga clic en una localidad enemiga en el mapa
fr-hint-anti-ship = Haga clic en un buque enemigo en el mapa
fr-hint-cap = Haga clic en el punto a mantener en el mapa
fr-none-picked = Ningún objetivo elegido
fr-remove = Quitar
tk-strike = ATAQUE TOMAHAWK
    .facts = Ordenar misiles de crucero de los escoltas del grupo de portaaviones contra un blanco del mapa, a cambio de material
tk-banner = ATAQUE TOMAHAWK: haz clic en el blanco en el mapa
tk-hint = Haz clic en el mapa en un emplazamiento SAM enemigo conocido, un aeródromo, un buque, una instalación o una batería
tk-missiles = Misiles
tk-cost = { $cost } de material · impacto unos { $mins } min después de la orden
tk-order = ORDENAR
fr-open = Sus FRAG abiertos: { $count } de { $max }
fr-targets = Objetivos: { $count }
fr-frag = FRAG
    .facts = Poner la misión en el tablero. Usted, otros jugadores o la IA pueden volarla
fr-cancel-frag = CANCELAR FRAG
