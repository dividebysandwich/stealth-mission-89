vd-title = VOCI
vd-back = Înapoi la opțiuni
vd-radio-voices = Voci radio
vd-none-yet = Nicio voce încă: descărcați una mai jos. Până atunci apelurile sunt text.
vd-pilot = PILOT
vd-controllers = CONTROLORI
vd-none = Niciuna (doar text)
vd-speaker = vorbitor
    .one = Unul dintre vorbitorii vocii (trageți sau faceți clic și tastați)
    .corpus = { $corpus } în înregistrări
    .preview = Previzualizare pentru a o auzi
vd-preview = PREVIZUALIZARE
    .facts = Ascultați-o la radio
vd-vary = Un alt controlor la fiecare stație
    .facts =
        Turnul, apropierea, plecarea și GCA vorbesc fiecare cu alt vorbitor al vocii
        Cel al turnului este cel ales mai sus
vd-installed = Instalate
vd-licence-unknown = Licență necunoscută: vedeți MODEL_CARD al vocii
vd-speakers = Vorbitori: { $count }
vd-beside-game = lângă joc
    .facts = Găsită într-un dosar de voci de lângă joc: eliminați-o acolo
vd-keep = PĂSTREAZĂ
vd-delete =
    .facts = Elimină fișierele ei (întreabă din nou)
vd-deleted = { $name } ștearsă
vd-download = Descarcă
vd-no-folder = Niciun dosar pentru păstrarea vocilor (fără director personal)
vd-download-button = DESCARCĂ
    .facts =
        De la huggingface.co/rhasspy/piper-voices
        Verificată înainte de folosire
vd-open = DESCHIDE
    .facts =
        Deschide dosarul vocilor
        Vocile Piper (.onnx cu .onnx.json-ul lor) puse aici sunt găsite și ele
vd-folder = Dosarul vocilor: { $path }
vd-downloading = Se descarcă { $name }
vd-installed-ok = { $name } instalată
vd-cancelled = { $name }: descărcare anulată
vd-failed = { $name }: descărcare eșuată: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } la radio
vr-transmitting = Transmite
vr-microphone = Microfon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Ascult...
vo-not-an-order = Voce: nu este o comandă
vo-heard = Voce: „{ $words }” nu este o comandă
vo-nothing-heard = Voce: nu s-a auzit nimic
vo-unavailable = Voce: apelul „{ $order }” nu se poate face acum
vo-no-model = Comenzi vocale: descărcați modelul vocal din Opțiuni > Sunet
vo-error = Comenzi vocale: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Turn
# OPTIONS > SOUND.
vo-section = Comenzi vocale
vo-privacy = Recunoaștere pe calculatorul dumneavoastră: vocea nu este trimisă nicăieri
vo-installed = Model vocal: Whisper tiny
vo-download = DESCARCĂ MODELUL VOCAL ({ $size } MB)
    .facts =
        Whisper tiny de la OpenAI, de pe huggingface.co/onnx-community
        Verificat înainte de folosire
vo-downloading = Se descarcă modelul vocal
vo-failed = Descărcare eșuată: { $error }
vo-delete =
    .facts = Elimină fișierele modelului vocal (întreabă din nou)
vo-mode-off = Oprit
    .facts = Fără voce: doar meniul radio și tastele
vo-mode-key = Apasă și vorbește
    .facts =
        Țineți apăsată tasta de comandă vocală ({ $key } sau un buton de joystick ori VR atribuit ei), spuneți comanda, eliberați
        Spuneți rândul din meniul radio, singur sau după numele celui apelat: "Doi, acoperă-mă"
        Se pot rosti și comenzile din cabină: "Trenul de aterizare"
vo-mode-auto = Automat
    .facts =
        Spuneți o comandă oricând: este preluată când faceți o pauză
        Ideal cu căști cu microfon; nu se aude nimic cât vorbește radioul
        Funcționează și tasta de comandă vocală
vo-english = Comenzi vocale în engleză
    .facts = Spuneți comenzile în engleză indiferent de limba jocului
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LISTA COMENZILOR
    .facts = Toate frazele pe care le puteți spune, în limba ascultată
vo-list-intro = Spuneți o frază singură sau după numele celui pe care îl apelați. Comenzile oferite depind de avion și de situație.
vo-list-language = Limba comenzilor: { $language }
vo-list-callers = Puteți începe cu: { $names }
vo-list-to-pilot = Echipaj: pilotul dumneavoastră
vo-list-to-seat = Echipaj: celălalt loc
