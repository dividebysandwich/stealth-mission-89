# La ventana OPCIONES (src/options.rs) y sus páginas del menú en vuelo.

options-title = OPCIONES
options-tab-game = JUEGO
options-tab-graphics = GRÁFICOS
options-tab-sound = SONIDO
options-tab-controls = CONTROLES
options-footer = Se guarda para los próximos vuelos; los ajustes de realismo se eligen en cada partida

## JUEGO

options-section-language = Idioma
options-section-classic-modern = Clásico / Moderno
options-hud = HUD
    .facts =
        Moderno: HUD de alta resolución en verde estilo F-16, con los modos NAV, AA y AG
        Clásico: el HUD de la era DOS
options-avionics = Aviónica
    .facts =
        Moderna: páginas MFD estilo F-16 en cada MFD (situación, HARM, pod de designación, mapa, cargas) con un cursor desplazable
        Clásica: mapa y TAC a la izquierda, cámara, WAY, WPN y ORD a la derecha
options-flight-model = Modelo de vuelo
    .facts =
        Moderno: modelo de vuelo aerodinámico con mandos fly-by-wire: la palanca manda la velocidad de cabeceo y de alabeo; al soltarla, el morro se queda donde está y se mantiene la trayectoria
        Clásico: un modelo de vuelo de la era DOS
options-section-flying = Pilotaje
options-auto-trim = Trim automático
    .facts =
        Con la palanca suelta, el trim mantiene la actitud en la que se dejó
        Helicópteros: el morro ya no sube con la velocidad; reactores: compensa las superficies de mando dañadas
        Trim manual: Alt + flechas, Alt + Inicio lo centra
options-keep-time-accel = Mantener la aceleración del tiempo
    .facts =
        La aceleración ya no se corta al ser detectado, lanzar un arma o ser derribado
        Solo el botón TIME y { KEY("TimeAccel") } / { KEY("TimeNormal") } la cambian
options-tooltips = Tooltips de la cabina
    .facts = Qué es un mando o una pantalla de la cabina, bajo el ratón o un dedo en VR
options-kill-cam = Cámara de derribo
    .facts = Unos segundos de lo que destruyó tu arma (no a baja altura, con un misil hacia ti ni en RV)
options-hit-feedback = Respuesta al impacto
    .facts = Cuando tu arma destruye algo: un tono de confirmación, una lista de derribos y una sacudida de la palanca, los mandos VR o el gamepad
options-player-labels = Nombres de los jugadores
    .facts = Multijugador: los nombres de los demás pilotos sobre sus aviones, a cualquier distancia
options-unit-icons = Iconos de unidades
    .facts = Señales sobre los aviones, vehículos y barcos a la vista: qué es, tipo, distancia (km), azul los nuestros, rojo los enemigos. El tamaño de los nombres fija el suyo
options-label-size =
    .facts =
        Tamaño de los nombres de los jugadores
        50 %: por defecto
options-seat-height = Altura del asiento
    .facts =
        A qué altura te sientas en la cabina, en pantalla y en RV
        0 cm: la altura normal de los ojos en el avión
options-section-vr-size = Tamaño de la cabina en VR
options-vr-size =
    .facts =
        Tamaño de la cabina (y del mundo) en el visor
        100 %: tamaño real
options-section-updates = Actualizaciones
options-update-check = Buscar nuevas versiones
    .facts =
        Pregunta a stealth-mission.com en cada inicio si hay una versión más reciente
        El menú principal la muestra. No se descarga nada
options-section-gif = Grabación GIF
options-gif-size = TAMAÑO
options-gif-rate = FPS
options-gif-scale-100 =
    .facts = La resolución completa de la ventana: archivos grandes
options-gif-scale-25 =
    .facts = Archivos pequeños
options-gif-rate-50 =
    .facts = Solo si el juego va a 100 fps o más (se captura una imagen de cada dos)
options-gif-hint = F12 (salvo reasignación) inicia y detiene; se guarda en su carpeta Imágenes

## GRÁFICOS

options-section-rendering = Renderizado
options-shaders = Shaders
    .facts =
        Moderno: sombreado direccional sutil, bruma suave con la distancia
        Clásico: sombreado plano
options-shadows = Sombras
    .facts =
        Moderno: sombras del sol en la cabina y en el mundo (consume tiempo de GPU)
        Clásico: sin sombras
options-point-lights = Luces puntuales
    .facts =
        Moderno: iluminación de la cabina y de las pantallas; explosiones, estelas y luces de pista iluminan la escena
        Clásico: solo luz del sol y del cielo
options-time-of-day = Hora del día
    .facts =
        Moderno: el sol y la luna siguen el reloj de la misión, el cielo se oscurece y se aclara con el sol; estrellas y fase lunar de noche
        Moderno: la luz de la luna fija a qué distancia le ven de noche los pilotos enemigos (2 km sin luna, 4 km con luna llena)
        Clásico: un lento cambio de colores y un sol fijo
options-msaa = Antialiasing (MSAA)
    .facts =
        Bordes suavizados: MSAA 4x, 2x en VR (consume tiempo de GPU)
        Desactivado: bordes de píxel duros
options-section-display = Pantalla
options-fullscreen = Pantalla completa
    .facts = La ventana ocupa toda la pantalla (también Alt Enter o F11)
options-window-size = Tamaño de ventana
    .facts =
        El tamaño de la ventana en píxeles fuera de la pantalla completa, guardado para el próximo inicio. La lista muestra los tamaños que caben en esta pantalla
        Máximo: todo el escritorio, sin tapar la barra de tareas
options-window-size-maximum = Máximo
options-window-size-forced = Desactivado mientras la pantalla completa esté activa
options-vsync = Sincronización vertical
    .facts = Los fotogramas esperan al refresco de la pantalla: sin cortes. Desactivada: tantos fotogramas como dibuje el ordenador
options-fps-cap = Límite de fotogramas
    .facts = Como mucho tantos fotogramas por segundo: menos consumo, calor y ruido (portátiles)
options-fps-cap-off = Desactivado
options-fps-cap-vr = En RV el visor marca los fotogramas
options-ui-scale = Tamaño de los menús
    .facts = El tamaño de menús y ventanas, hasta donde quepa en la pantalla. 100 %: su tamaño propio
options-preset = Ajuste
options-preset-low = Bajo
    .facts = Sombreado clásico, nubes simples, sin efectos costosos: para ordenadores lentos
options-preset-medium = Medio
    .facts = Sombreado moderno, nubes medias, sin suavizado, bruma ni sombras de nubes
options-preset-high = Alto
    .facts = Los ajustes de un jugador nuevo: sombreado moderno, suavizado, efectos activos
options-preset-ultra = Ultra
    .facts = Todo activado: sombras, luces puntuales, las mejores nubes y todos los efectos, 15 km de paisaje
options-preset-custom = (personalizado)
options-detect = DETECTAR
    .facts = Mide los fotogramas de este ordenador desde Alto y baja el detalle hasta que el menú vaya fluido (unos segundos)
options-reset = RESTABLECER PESTAÑA
    .facts = Los ajustes de esta pestaña vuelven a sus valores predeterminados (pregunta antes)
options-reset-confirm = ¿RESTABLECER { $tab }?
    .text = Estos ajustes vuelven a los de un jugador nuevo. El idioma, las voces y las teclas se mantienen.
options-auto-detail = Detalle automático del paisaje (VR)
    .facts =
        En el visor, el alcance de pueblos, bosques y campos se reduce cuando los fotogramas van con retraso y vuelve a crecer cuando sobra tiempo
        Los ajustes gráficos se quedan como se eligieron
options-sun-moon = Sol y luna
    .facts =
        El sol en el cielo de día, la luna y las estrellas de noche
        La luna muestra la fase de la misión
options-scenery-distance = Distancia del escenario
    .facts = Poblaciones lejanas: 7–30 km; campos: 24–30 km. Las distancias de los árboles no cambian. El detalle automático en RV puede reducir las distancias del escenario.
options-city-light-distance = Distancia de luces urbanas
    .facts = Farolas, ventanas y balizas de edificios, independientes de la distancia del escenario. El tiempo puede limitar la visibilidad.
options-render-scale = Escala de renderizado
    .facts = Dibuja la vista 3D a menor resolución y la estira a la ventana: más rápido en tarjetas gráficas lentas y pantallas de alta resolución, algo más borroso. Los menús siguen nítidos. No en RV.
options-render-scale-forced = Resolución completa mientras Pixelize (Retro) está activado
options-cloud-quality = Nubes
cloud-quality-auto = Auto
    .facts = Baja en RV, alta en pantalla; también fija el detalle de las explosiones
cloud-quality-billboard = Billboard
    .facts = Copos planos orientados al ojo en lugar de nubes volumétricas (lo más rápido)
cloud-quality-polygon = Polígonos
    .facts = Polígonos de sombreado plano, también el cielo cubierto, y sin cirros: como en los viejos simuladores de vuelo de DOS
cloud-quality-low = Baja
    .facts = Nubes toscas a un tercio de la resolución (lo más rápido)
cloud-quality-medium = Media
    .facts = Mitad de la resolución, más detalle
cloud-quality-high = Alta
    .facts = Resolución completa, máximo detalle y sombra propia (cuesta tiempo de GPU)
cloud-quality-ultra = Ultra
    .facts = Capa nubosa, cúmulos y tormentas como volúmenes que se atraviesan (lo más costoso para la GPU)

## SONIDO

options-section-volume = Volumen
options-volume-master = General
    .facts = Todos los sonidos
options-volume-engine = Motor
    .facts = Su motor o rotor, y las aeronaves que se oyen alrededor
options-volume-effects = Efectos
    .facts = Armas, explosiones, tren, radio y lo demás
options-volume-warnings = Alarmas
    .facts = Bocina de pérdida, avisos de radar y de misil, sirena de incendio, tonos del Sidewinder
options-volume-rwr = RWR
    .facts = Los tonos de aviso radar, como parte del volumen de las alarmas
options-section-rwr-tones = Tonos de aviso radar
rwr-tones-all = TODOS
    .facts = Un radar que le ilumina, cada barrido que le detecta, los lanzamientos de misiles
rwr-tones-detect = SOLO DETECCIÓN
    .facts =
        Un tono cuando un radar le detecta (de nuevo tras un rato sin radares)
        Y los lanzamientos de misiles
rwr-tones-launch = SOLO LANZAMIENTOS
    .facts = Solo los misiles lanzados contra usted
rwr-tones-off = NINGUNO
    .facts = Ningún tono de aviso radar (las luces y pantallas siguen avisando)
options-section-cockpit = Cabina
options-low-pass = Filtro paso bajo del motor
    .facts =
        Dentro de la aeronave el motor suena amortiguado (la cubierta y el casco cortan los agudos)
        Desactivado: igual que fuera

## CONTROLES

options-section-bindings = Asignaciones
options-keys-joystick = TECLAS Y JOYSTICK
    .facts =
        Asignar teclas, ejes y botones del joystick y del HOTAS
        Se guarda para los próximos vuelos
options-mfd-panels = PANELES MFD
    .facts =
        Sus propios MFD: monitores que muestran las pantallas de la cabina, y sus botones
options-section-mouse-flight = Vuelo con ratón
mouse-flight-relative = Relativo
    .facts = El ratón mueve un punto de mando en la pantalla: en el centro vuela recto, más lejos gira más rápido
mouse-flight-absolute = Absoluto
    .facts = El avión alabea y cabecea mientras se mueve el ratón, y se detiene con él
options-section-head-tracking = Seguimiento de cabeza y ojos
options-head-tracking = Seguimiento de cabeza y ojos
    .facts =
        La cabeza gira y desplaza la vista en la cabina (en escritorio; en VR lo hace el visor)
        Programa de seguimiento (OpenTrack...): salida FreeTrack, o UDP a 127.0.0.1 puerto 4242
        Inicio: la posición actual de la cabeza pasa a ser el centro
options-tracking = Seguimiento activo ({ $source })
options-no-tracker = No se detecta ningún seguimiento: iniciar el programa de seguimiento

## EFFECTS

options-section-effects = Efectos
options-section-retro = Retro
effect-shake = Sacudidas de cámara
    .facts =
        La vista se sacude con el cañón, explosiones cercanas, pérdida de sustentación, aterrizajes y la pista
        VR: la cabina vibra, su cabeza permanece quieta
effect-flashes = Destellos de combate
    .facts = Estallidos de flak, explosiones y lanzamientos de misiles iluminan un instante las nubes, el suelo y la cabina
effect-barrage = Barrera nocturna
    .facts =
        Guerra convencional de noche: los cañones de las ciudades disparan trazadoras a ciegas al cielo, los reflectores barren sobre ellas
        Los drones enemigos sobre una ciudad son atrapados por sus reflectores y atraen el fuego de sus cañones
        Solo por el aspecto: la barrera no alcanza nada
effect-cockpit-night = Iluminación nocturna de cabina
    .facts =
        Una tenue luz roja de cabina al oscurecer (azul verdoso bajo las gafas)
        La master caution parpadea en ámbar sobre el panel mientras hay un aviso activo
effect-cockpit-sky = Luz del cielo en la cabina
    .facts =
        El cielo ilumina la cabina desde arriba y el suelo desde abajo, no de forma uniforme
        Al virar o alabear cambia qué superficies reciben la luz
effect-cockpit-occlusion = Oclusión ambiental en la cabina
    .facts =
        Sombrea la cabina donde sus propias piezas tapan el cielo: el hueco de los pies, bajo la visera
        Se calcula al cargar la cabina
effect-screen-glare = Luz solar en las pantallas
    .facts =
        El sol y el cielo se reflejan en el cristal de las pantallas y desvaen la imagen
        A la sombra de la visera se ven nítidas
effect-dial-glass = Cristal de los instrumentos
    .facts =
        El sol destella y el cielo se refleja en el cristal de los instrumentos
        No a la sombra de la visera
effect-nvg = Gafas de visión nocturna
    .facts =
        Las luces intensas se expanden en halos, la imagen granula más en la oscuridad
        Escritorio: el campo de visión redondo de las gafas
effect-snow = Nieve
    .facts = Por encima del nivel de congelación las tormentas dejan nieve en vez de lluvia: bajo en un invierno nórdico, alto en verano
effect-mist = Niebla a ras de suelo
    .facts =
        Shaders modernos: la niebla cubre el terreno bajo y el mar al amanecer, al anochecer y de noche
        Fina en los desiertos, ninguna en tormentas
effect-cloud-shadows = Sombras de nubes
    .facts = Shaders modernos: las sombras de las nubes sobre el suelo
effect-ground-detail = Detalle del terreno
    .facts =
        Shaders modernos: el suelo llano muestra su superficie de cerca
        Surcos en los campos, matas en la hierba, grano en el hormigón y el asfalto
effect-city-lights = Luces de la ciudad
    .facts =
        Sombreado moderno: de noche las ciudades brillan con luces suaves, más densas en el centro
        Los edificios altos muestran ventanas iluminadas
effect-world-light = Iluminación del mundo
    .facts =
        Sombreado moderno: el sol ilumina el mundo con su propio color, el cielo y el suelo aclaran las sombras
        La pintura de los aviones brilla y refleja el cielo, la bruma resplandece hacia el sol
effect-glass = Reflejos en el cristal
    .facts =
        Shaders modernos: el cristal refleja el cielo
        Cabinas, ventanas y torres de cristal captan el destello del sol y de la luna
effect-water = Reflejos en el agua
    .facts =
        Shaders modernos: el mar y los lagos reflejan el cielo en sus olas
        La luz del sol y de la luna centellea sobre el agua
        En agua en calma vista con un ángulo rasante también se reflejan los barcos, la costa y los aviones (escritorio)
effect-ocean-waves = Océano simulado
    .facts =
        Con reflejos del agua: las olas del mar abierto simuladas según el espectro del viento
        Mar de fondo real alrededor del avión, barcos y portaaviones lo siguen
        Desactivado: el mar rizado más ligero, para Steam Frame y móviles
effect-vapour = Vapor y corriente descendente
    .facts =
        En virajes cerrados, estelas de vapor en las puntas de ala
        Cerca de la velocidad del sonido, un cono de vapor envuelve el avión
        Un helicóptero en estacionario bajo levanta polvo, o espuma sobre el agua
        Los vehículos en marcha levantan polvo tras ellos
effect-polygon-explosions = Explosiones poligonales
    .facts =
        Grandes explosiones de polígonos planos, como en los primeros simuladores 3D: fuego amarillo y rojo, humo gris
        En lugar de las volumétricas o las nubecillas, sea cual sea la calidad de las nubes
effect-night-sky = Cielo nocturno
    .facts =
        De vez en cuando estrellas fugaces, las estrellas bajas sobre el horizonte titilan
        La aurora boreal sobre el Cabo Norte
effect-vga = Colores VGA
    .facts = El aspecto de 1989 con sombreado moderno: 256 colores a la vez, como en una tarjeta VGA, en tonos planos en lugar de degradados suaves
effect-scanlines = Líneas de barrido
    .facts = Las líneas de barrido de un monitor CRT (no en VR)

## LANGUAGE NAMES

lang-name-en = inglés
lang-name-bg = búlgaro
lang-name-zh-Hans = chino (simplificado)
lang-name-hr = croata
lang-name-cs = checo
lang-name-da = danés
lang-name-nl = neerlandés
lang-name-et = estonio
lang-name-fi = finés
lang-name-fr = francés
lang-name-de = alemán
lang-name-el = griego
lang-name-hu = húngaro
lang-name-id = indonesio
lang-name-ga = irlandés
lang-name-it = italiano
lang-name-ja = japonés
lang-name-ko = coreano
lang-name-lv = letón
lang-name-lt = lituano
lang-name-mt = maltés
lang-name-pl = polaco
lang-name-pt-BR = portugués (Brasil)
lang-name-ro = rumano
lang-name-ru = ruso
lang-name-sk = eslovaco
lang-name-sl = esloveno
lang-name-es = español
lang-name-sv = sueco
lang-name-uk = ucraniano

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Idioma del navegador: { $language }. ¿Jugar en este idioma?
language-offer-yes = Sí
language-offer-no = No
language-offer-never = No volver a preguntar
detail-benchmark-lowered = Se ha reducido el detalle gráfico para adaptarlo a la tasa de fotogramas de este dispositivo. OPCIONES > GRÁFICOS permite volver a subirlo.
effect-sunbeams = Rayos de sol
    .facts = Haces de luz solar entre los claros de un cielo cubierto con huecos
options-msaa-forced = Desactivada mientras el pixelado (retro) esté activo
options-volume-radio = Radio
    .facts = Los demás jugadores hablando en la radio coop, y el ATC hablado
options-volume-atc = Voz ATC
    .facts = Las llamadas ATC habladas, como parte del volumen de la radio
options-volume-music = Música
    .facts = La música del menú principal
options-radio-ducking = Atenuar con la radio
    .facts = Cuánto bajan el motor y los efectos mientras habla una voz por la radio (ATC, punto, otros jugadores). 0 %: nada
options-section-atc = ATC hablado
options-section-radio = Radio coop
options-push-to-talk = Pulsar para hablar
    .facts =
        Mantenga la tecla de hablar (Bloq Mayús, o un botón de joystick o de VR asignado a PTT) y todos los jugadores le oyen
        El micrófono se abre la primera vez que la pulsa
options-mic-gain = GANANCIA MIC
    .facts =
        Qué tan alto sale su micrófono
        100 %: tal cual
options-mic-default = Predeterminado
options-voice-text-only = solo texto
options-voices-line = Controladores: { $controllers }   Piloto: { $pilot }
options-voices = VOCES
    .facts =
        Descargar voces para las llamadas de radio, borrarlas
        Elegir las de los controladores y la propia, y escucharlas
options-voices-web = Solo texto en el navegador
options-radio-english = Mensajes de radio en inglés
    .facts = El menú de radio y las llamadas del panel de mensajes en inglés, como las dicen las voces
options-tracking-mouse = Mirada con ratón al seguir
    .facts =
        Activado: el botón derecho del ratón sigue girando y haciendo zoom en la vista de cabina
        Desactivado: mientras el tracker envía, el botón derecho del ratón no hace nada en la cabina
options-tracking-level = Vista nivelada al seguir
    .facts =
        Activado: mientras el tracker envía, la vista frontal de cabina mira nivelada con el horizonte
        Desactivado: la vista frontal sigue inclinada hacia el panel de instrumentos
options-tracking-zoom = Zoom al inclinarse
    .facts =
        Sí: inclínese hacia la pantalla para acercar, hacia atrás para ampliar la vista (la inclinación ya no mueve el ojo)
        No: inclinarse mueve el ojo en la cabina
options-tracking-fov-default = Campo de visión, centrado
options-tracking-fov-min = Campo de visión, inclinado hacia delante
options-tracking-fov-max = Campo de visión, inclinado hacia atrás
options-atc = Control de tráfico aéreo
    .facts =
        Llamadas de radio de torre, aproximación y GCA en los aeródromos amigos
        Autorización de despegue, break de llegada y una guía GCA con nubes bajas o poca visibilidad
        El oficial de señales de aterrizaje del portaaviones: llamada de la bola, correcciones y wave-off
options-pixel-block = Tamaño de bloque del pixelado
    .facts = El lado de un bloque, en píxeles de pantalla (2: fino, 5: grueso)
effect-pixelize = Pixelado
    .facts =
        Toda la vista 3D (terreno, aviones, edificios, cabina) en píxeles cuadrados grandes, como en un PC con MS-DOS; los menús y los tooltips siguen nítidos (no en VR)
        El control deslizante fija el tamaño de un bloque, en píxeles de pantalla (2: fino, 5: grueso)
        El antialiasing está desactivado mientras esté activo
        Los cuatro interruptores de debajo dejan nítidos el HUD, la cabina, los MFD, los instrumentos y la tablilla de rodilla, o las nubes y el cielo
effect-sharp-hud = Sin HUD
    .facts =
        Pixelado: el HUD (y la pantalla del casco) se dibuja nítido sobre la vista pixelada, para que sus símbolos finos sigan siendo legibles
effect-sharp-cockpit = Sin cabina (botones, interruptores...)
    .facts =
        Pixelado: el panel, el marco, el asiento, los botones, los interruptores, la palanca de mando y la de gases de la cabina se dibujan nítidos
effect-sharp-gauges = Sin MFD, instrumentos y tablilla de rodilla
    .facts =
        Pixelado: los MFD, la bola de actitud, los instrumentos, las luces, las lecturas, las etiquetas y la tablilla de rodilla se dibujan nítidos
effect-sharp-sky = Sin nubes ni cielo
    .facts =
        Pixelado: las nubes y el cielo se mantienen suaves
options-needs-pixelize = Requiere Pixelado
options-needs-cockpit-lighting = Requiere Sombras o Luces puntuales
options-needs-shadows = Requiere Sombras
