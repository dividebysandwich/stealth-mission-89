# Misiones personalizadas: MISIÓN PERSONALIZADA del menú principal, la lista de misiones del jugador y
# el editor de misiones (src/custom_mission/), y el briefing de una misión personalizada
# (crates/stealth-mission/src/custom.rs).

## Menú principal

menu-custom-mission = MISIÓN PERSONALIZADA
    .facts =
        Misiones creadas por usted en el editor de misiones
        Colocar unidades, fijar sus rutas, elegir los objetivos
        Guardarlas, exportarlas e importarlas como archivos

## La lista

cust-list-note = SUS MISIONES
cust-none = Aún no hay misiones personalizadas. Pulse NUEVA para crear una.
cust-unnamed = (sin nombre)
cust-row = { $theater } · { $date } { $time } · { $units } unidades
cust-row-issues = { $count ->
    [one] { $count } cosa que corregir antes de poder volarla
   *[other] { $count } cosas que corregir antes de poder volarla
}
cust-unreadable = No se pudo leer: { $error }
cust-new = NUEVA
    .facts =
        Una misión nueva en el editor
cust-edit = EDITAR
    .facts =
        Abre la misión en el editor
cust-copy = COPIAR
    .facts =
        Guarda una copia de la misión con un nombre nuevo
cust-delete = ELIMINAR
    .facts =
        Elimina la misión (pregunta antes)
cust-delete-confirm = ELIMINAR DE VERDAD
cust-export = EXPORTAR
    .facts =
        Escribe la misión en un archivo JSON para compartirla
cust-import = IMPORTAR
    .facts =
        Lee una misión de un archivo JSON
        En el escritorio: de la carpeta de exportaciones, o soltando un archivo en la ventana
cust-fly = VOLAR
    .facts =
        Vuela la misión
    .issues = Corregir primero lo que indica el editor
cust-exported = Exportada a { $path }
cust-downloaded = Exportada: el navegador guarda el archivo
cust-copied = Copiada al portapapeles
cust-import-none = No hay archivos JSON que importar en { $path }
cust-import-pick = Elegir un archivo para importar:
cust-paste = Pegar el JSON de la misión:
cust-imported = «{ $name }» importada
cust-import-failed = No se pudo importar: { $error }

## El editor

cust-editor = EDITOR DE MISIONES
cust-unsaved = SIN GUARDAR
cust-name = Nombre
    .hint = Nombre de la misión
cust-save = GUARDAR
    .facts =
        Guarda la misión entre sus misiones
    .unnamed = Primero hay que darle un nombre a la misión
cust-saved = Guardada
cust-leave-unsaved = La misión tiene cambios sin guardar.
cust-leave = SALIR SIN GUARDAR
cust-theater-clears = Otro teatro u otra época quita las unidades, los bandos de los aeródromos y los objetivos.
cust-change-theater = CAMBIAR
cust-page-mission = MISIÓN
cust-page-units = UNIDADES
cust-date = Fecha
cust-year = A
cust-month = M
cust-day = D
cust-defences = Defensas del teatro
    .switch = DEFENSAS DEL TEATRO
    .facts =
        Los sitios SAM propios del teatro y los cañones alrededor de los lugares del enemigo
        Cada sitio en el bando de su aeródromo más cercano
cust-briefing = Briefing
    .hint = Lo que se le dice al piloto antes del vuelo
cust-help-mission = Fijar aquí el teatro, la fecha y la meteorología; luego colocar las unidades en la página UNIDADES. Hacer clic en un aeródromo del mapa para fijar su bando.
cust-blue = AZUL
cust-red = ROJO
cust-cat-player = Su avión
cust-cat-aircraft = Aviones
cust-cat-helicopters = Helicópteros
cust-cat-air-defence = Defensa aérea
cust-cat-armour = Blindados
cust-cat-ships = Barcos
cust-cat-structures = Edificios
cust-player-placed = Su avión ya está colocado: hay que quitar el segundo.
cust-other-side-types = Los tipos del otro bando:
cust-battery = Batería { $system }
cust-red-sam-sites = Una batería de esta lista puede estar en cualquier lugar, con sus lanzadores alrededor del radar. También se pueden activar las posiciones SAM propias del teatro: haz clic en una en el mapa.
cust-help-place = Hacer clic en el mapa para colocarlo.
cust-help-units = Elegir una unidad y hacer clic en el mapa para colocarla.
cust-in-water = Esto está en el agua: su lugar es en tierra.
cust-ship-aground = Este barco o parte de su ruta está en tierra: los barcos necesitan agua.
cust-help-route = Hacer clic en el mapa para añadir waypoints. ESC para terminar.
cust-help-pick = Hacer clic en el objetivo en el mapa.
cust-help-select = Hacer clic en una unidad, un aeródromo, un sitio SAM o un lugar del mapa. Arrastrar unidades y waypoints para moverlos.
cust-nothing-selected = Nada seleccionado
cust-primary = PRINCIPAL
cust-secondary-optional = SECUNDARIO (OPCIONAL)
cust-defend = DEFENDER
    .facts =
        Debe sobrevivir en vez de ser destruido
        Cumplido tras estos minutos o cuando no queden atacantes
cust-defend-row = Defender: { $target } ({ $minutes } min)
cust-target = Objetivo
cust-owner = Bando
cust-sam-site = Sitio SAM
cust-place = Lugar
cust-sam-radar = Sistema SAM
cust-site-off = Desactivado
cust-site-theater = El del teatro
cust-site-help = Un sitio enemigo de este sistema está aquí cuando empieza la misión.
cust-player-unit = Su avión
cust-side = Bando
cust-type = Tipo
cust-waiting-soldier = Animación del soldado
cust-soldier-lookout = 1. Otea el horizonte
cust-soldier-kneeling = 2. De rodillas, haciendo señas
cust-soldier-waving = 3. De pie, haciendo señas
cust-cat-rescue = Rescate
cust-soldier = Soldado a la espera
cust-soldier-placed = El soldado ya está colocado: una misión tiene uno solo.
cust-soldier-help = Un soldado aliado que recoger: aterriza un helicóptero a menos de 40 m de él y permanece inmóvil 10 segundos.
cust-soldier-only-target = Su recogida es el único objetivo de la misión.
cust-issue-two-soldiers = solo un soldado puede esperar a ser recogido
cust-issue-soldier-target = el soldado debe ser el único objetivo
cust-issue-soldier-settings = borra el soldado y colócalo de nuevo
cust-issue-soldier-helicopter = se necesita un helicóptero para recoger al soldado
cust-aircraft = Avión
cust-count = aviones
cust-wingmen = puntos
cust-vehicles = vehículos
cust-start = Salida
cust-start-air = EN EL AIRE
cust-start-ground = AERÓDROMO
cust-start-carrier = PORTAAVIONES
cust-starts-at = Salida: { $base }
cust-snap-other = No hay base de su bando ahí: sale de la del otro bando.
cust-snap-none = No hay una base así en el teatro: sale en el aire.
cust-heading = Rumbo
cust-delay = Sale tras
cust-route = Ruta
cust-add-waypoints = AÑADIR WAYPOINTS
    .facts =
        Luego hacer clic en el mapa para añadir waypoints
        Arrastrar los waypoints para moverlos; el clic derecho quita uno
cust-adding-waypoints = TERMINAR
cust-loop = BUCLE
    .facts =
        Tras su último waypoint vuelve a volar (recorrer) la ruta
cust-action-continue = Continuar
cust-action-attack = Atacar
cust-action-cap = CAP
cust-action-armed-recon = Reconocimiento armado
cust-action-sead = SEAD
cust-action-hold = Espera
cust-action-land = Aterrizar
cust-remove-waypoint = Quitar el waypoint
cust-no-target = Aún sin objetivo
cust-pick = ELEGIR
cust-lands-at = Aterrizaje: { $base }
cust-altitude = Altitud
cust-delete-unit = ELIMINAR UNIDAD
cust-ready = Lista para volar.
cust-issues = Por corregir:
cust-issue-no-player = colocar su avión (UNIDADES, Su avión)
cust-issue-two-players = solo un avión puede ser el suyo
cust-issue-no-primary = elegir un objetivo principal
cust-issue-missing-target = un objetivo ya no existe
cust-issue-no-base = { $unit } no tiene base de la que salir
cust-issue-enemy-base = { $unit } sale de la base del otro bando
cust-issue-player-loop = su ruta no puede ser un bucle
cust-issue-theater = teatro desconocido
cust-zoom-in = Acercar
cust-zoom-out = Alejar
cust-zoom-fit = Todo el teatro

## El briefing

cust-briefing-title = Misión personalizada
cust-briefing-none = Ninguno
cust-briefing-primary = Destruir: { $targets }
cust-briefing-secondary = Secundarios: { $targets }
cust-briefing-defend = Defender: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Se esperan aviones de ataque enemigos sobre { $place }. Mantén el cielo hasta rechazarlos: uno solo que pase puede dejarlo fuera de servicio.
scen-intercept = La alerta temprana informa de { $aircraft } en camino hacia { $place }. Derríbalos antes de que lleguen.
scen-escorted = Los escoltan cazas.
scen-cas-column = Una columna enemiga de { $count } vehículos blindados avanza cerca de { $place }. Encuéntrala y destrúyela.
scen-cas-group = { $count } vehículos blindados enemigos se han reunido alrededor de { $place }. Destrúyelos antes de que sigan adelante.
scen-armour = { $count } vehículos blindados cerca de { $place }
