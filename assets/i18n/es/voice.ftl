vd-title = VOCES
vd-back = Volver a las opciones
vd-radio-voices = Voces de radio
vd-none-yet = Aún no hay voz: descargue una abajo. Hasta entonces las llamadas son texto.
vd-pilot = PILOTO
vd-controllers = CONTROLADORES
vd-none = Ninguna (solo texto)
vd-speaker = locutor
    .one = Uno de los locutores de la voz (arrastre, o haga clic y escriba)
    .corpus = { $corpus } en las grabaciones
    .preview = Previsualizar para oírlo
vd-preview = PREVISUALIZAR
    .facts = Oírlo en la radio
vd-vary = Un controlador distinto en cada estación
    .facts =
        Torre, aproximación, salida y GCA hablan cada uno con otro locutor de la voz
        El de la torre es el elegido arriba
vd-installed = Instaladas
vd-licence-unknown = Licencia desconocida: vea el MODEL_CARD de la voz
vd-speakers = Locutores: { $count }
vd-beside-game = junto al juego
    .facts = Encontrada en una carpeta de voces junto al juego: quítela allí
vd-keep = CONSERVAR
vd-delete =
    .facts = Elimina sus archivos (vuelve a preguntar)
vd-deleted = { $name } borrada
vd-download = Descargar
vd-no-folder = No hay carpeta donde guardar voces (sin carpeta de usuario)
vd-download-button = DESCARGAR
    .facts =
        Desde huggingface.co/rhasspy/piper-voices
        Se comprueba antes de usarla
vd-open = ABRIR
    .facts =
        Abre la carpeta de voces
        Las voces Piper (.onnx con su .onnx.json) puestas aquí también se encuentran
vd-folder = Carpeta de voces: { $path }
vd-downloading = Descargando { $name }
vd-installed-ok = { $name } instalada
vd-cancelled = { $name }: descarga cancelada
vd-failed = { $name }: descarga fallida: { $error }
vr-pilot = Piloto { $id }
vr-on-radio = { $name } en la radio
vr-transmitting = Transmitiendo
vr-microphone = Micrófono: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Escuchando...
vo-not-an-order = Voz: no es una orden
vo-heard = Voz: "{ $words }" no es una orden
vo-nothing-heard = Voz: no se ha oído nada
vo-unavailable = Voz: "{ $order }" no es posible ahora
vo-no-model = Órdenes de voz: descargue el modelo de voz en Opciones > Sonido
vo-error = Órdenes de voz: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Torre
# OPTIONS > SOUND.
vo-section = Órdenes de voz
vo-privacy = Reconocimiento en su ordenador: su voz no se envía a ninguna parte
vo-installed = Modelo de voz: Whisper tiny
vo-download = DESCARGAR EL MODELO DE VOZ ({ $size } MB)
    .facts =
        Whisper tiny de OpenAI, desde huggingface.co/onnx-community
        Se comprueba antes de usarlo
vo-downloading = Descargando el modelo de voz
vo-failed = Descarga fallida: { $error }
vo-delete =
    .facts = Elimina los archivos del modelo de voz (vuelve a preguntar)
vo-mode-off = Desactivado
    .facts = Sin voz: solo el menú de radio y las teclas
vo-mode-key = Pulsar para hablar
    .facts =
        Mantenga la tecla de orden de voz ({ $key }, o un botón de joystick o de VR asignado a ella), diga la orden, suelte
        Diga la línea del menú de radio, sola o precedida de a quién llama: "Dos, cúbreme"
        También se dicen las órdenes de cabina: "Tren"
vo-mode-auto = Automático
    .facts =
        Diga una orden en cualquier momento: se toma cuando hace una pausa
        Lo mejor son unos auriculares con micrófono; no se escucha nada mientras habla la radio
        La tecla de orden de voz también funciona
vo-english = Órdenes de voz en inglés
    .facts = Decir las órdenes en inglés sea cual sea el idioma del juego
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LISTA DE ÓRDENES
    .facts = Todas las frases que puede decir, en el idioma que se escucha
vo-list-intro = Diga una frase sola o precedida del nombre de a quién llama. Las órdenes disponibles dependen del avión y de la situación.
vo-list-language = Idioma de las órdenes: { $language }
vo-list-callers = Puede empezar por: { $names }
vo-list-to-pilot = Tripulación: su piloto
vo-list-to-seat = Tripulación: el otro asiento
