vd-title = GLASOVI
vd-back = Natrag na opcije
vd-radio-voices = Radijski glasovi
vd-none-yet = Još nema glasa: preuzmite jedan ispod. Do tada su pozivi tekst.
vd-pilot = PILOT
vd-controllers = KONTROLORI
vd-none = Nijedan (samo tekst)
vd-speaker = govornik
    .one = Jedan od govornika glasa (povucite ili kliknite i utipkajte)
    .corpus = { $corpus } u snimkama
    .preview = Pregled za slušanje
vd-preview = PREGLED
    .facts = Poslušaj u radiju
vd-vary = Drugi kontrolor na svakoj postaji
    .facts =
        Toranj, prilaz, polazak i GCA govore svaki s drugim govornikom glasa
        Toranj govori glasom odabranim gore
vd-installed = Instalirani
vd-licence-unknown = Licencija nepoznata: vidi MODEL_CARD glasa
vd-speakers = Govornici: { $count }
vd-beside-game = pokraj igre
    .facts = Pronađen u mapi glasova pokraj igre: uklonite ga tamo
vd-keep = ZADRŽI
vd-delete =
    .facts = Uklanja njegove datoteke (pita ponovno)
vd-deleted = { $name } obrisan
vd-download = Preuzmi
vd-no-folder = Nema mape za pohranu glasova (nema početne mape)
vd-download-button = PREUZMI
    .facts =
        S huggingface.co/rhasspy/piper-voices
        Provjereno prije uporabe
vd-open = OTVORI
    .facts =
        Otvara mapu glasova
        Glasovi Piper (.onnx s njegovim .onnx.json) stavljeni ovdje također se pronalaze
vd-folder = Mapa glasova: { $path }
vd-downloading = Preuzimanje { $name }
vd-installed-ok = { $name } instaliran
vd-cancelled = { $name }: preuzimanje otkazano
vd-failed = { $name }: preuzimanje nije uspjelo: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } u radiju
vr-transmitting = Odašilje
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Slušam...
vo-not-an-order = Glas: to nije naredba
vo-heard = Glas: „{ $words }“ nije naredba
vo-nothing-heard = Glas: ništa se nije čulo
vo-unavailable = Glas: „{ $order }“ sada se ne može pozvati
vo-no-model = Glasovne naredbe: preuzmite govorni model u OPCIJE > ZVUK
vo-error = Glasovne naredbe: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Toranj
# OPTIONS > SOUND.
vo-section = Glasovne naredbe
vo-privacy = Prepoznaje se na vašem računalu: vaš se glas nikamo ne šalje
vo-installed = Govorni model: Whisper tiny
vo-download = PREUZMI GOVORNI MODEL ({ $size } MB)
    .facts =
        Whisper tiny tvrtke OpenAI, s huggingface.co/onnx-community
        Provjereno prije uporabe
vo-downloading = Preuzimanje govornog modela
vo-failed = Preuzimanje nije uspjelo: { $error }
vo-delete =
    .facts = Uklanja datoteke govornog modela (pita ponovno)
vo-mode-off = Isključeno
    .facts = Bez glasa: samo radijski izbornik i tipke
vo-mode-key = Pritisni i govori
    .facts =
        Držite tipku za glasovne naredbe ({ $key } ili tipka joysticka ili VR-a dodijeljena njoj), izgovorite naredbu i pustite
        Izgovorite redak radijskog izbornika, sam ili nakon onoga koga zovete: „Dvojka, pokrij me“
        Mogu se izgovoriti i naredbe kokpita: "Stajni trap"
vo-mode-auto = Automatski
    .facts =
        Izgovorite naredbu bilo kada: prihvaća se kad zastanete
        Najbolje sa slušalicama s mikrofonom; dok radio govori, ne sluša se
        Tipka za glasovne naredbe također radi
vo-english = Glasovne naredbe na engleskom
    .facts = Izgovarajte naredbe na engleskom bez obzira na jezik igre
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = POPIS NAREDBI
    .facts = Sve rečenice koje možete izgovoriti, na jeziku koji se prepoznaje
vo-list-intro = Izgovorite rečenicu samu ili nakon imena onoga koga zovete. Ponuđene naredbe ovise o zrakoplovu i situaciji.
vo-list-language = Jezik naredbi: { $language }
vo-list-callers = Možete početi s: { $names }
vo-list-to-pilot = Posada: vaš pilot
vo-list-to-seat = Posada: drugo sjedalo
