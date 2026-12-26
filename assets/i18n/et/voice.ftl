vd-title = HÄÄLED
vd-back = Tagasi seadete juurde
vd-radio-voices = Raadiohääled
vd-none-yet = Häält veel pole: laadi allpool üks alla. Seni on kutsed tekst.
vd-pilot = PILOOT
vd-controllers = JUHID
vd-none = Puudub (ainult tekst)
vd-speaker = kõneleja
    .one = Üks hääle kõnelejatest (lohista või klõpsa ja kirjuta)
    .corpus = { $corpus } salvestustel
    .preview = Eelkuula, et seda kuulda
vd-preview = EELKUULAMINE
    .facts = Kuula seda raadios
vd-vary = Iga jaama juures erinev juht
    .facts =
        Torn, lähenemine, väljumine ja GCA räägivad igaüks hääle erineva kõnelejaga
        Torni oma on ülal valitud
vd-installed = Paigaldatud
vd-licence-unknown = Litsents teadmata: vaata hääle MODEL_CARD-i
vd-speakers = Kõnelejad: { $count }
vd-beside-game = mängu kõrval
    .facts = Leitud mängu kõrval olevast häälekaustast: eemalda see sealt
vd-keep = JÄTA
vd-delete =
    .facts = Eemaldab selle failid (küsib uuesti)
vd-deleted = { $name } kustutatud
vd-download = Laadi alla
vd-no-folder = Pole kausta häälte hoidmiseks (pole kodukataloogi)
vd-download-button = LAADI ALLA
    .facts =
        Aadressilt huggingface.co/rhasspy/piper-voices
        Kontrollitakse enne kasutamist
vd-open = AVA
    .facts =
        Avab häälekausta
        Siia pandud Piper-hääled (.onnx koos oma .onnx.json-iga) leitakse samuti
vd-folder = Häälekaust: { $path }
vd-downloading = Laaditakse alla { $name }
vd-installed-ok = { $name } paigaldatud
vd-cancelled = { $name }: allalaadimine tühistatud
vd-failed = { $name }: allalaadimine ebaõnnestus: { $error }
vr-pilot = Piloot { $id }
vr-on-radio = { $name } raadios
vr-transmitting = Edastab
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Kuulan...
vo-not-an-order = Hääl: see pole käsklus
vo-heard = Hääl: „{ $words }“ pole käsklus
vo-nothing-heard = Hääl: midagi ei kuuldud
vo-unavailable = Hääl: kutset „{ $order }“ ei saa praegu teha
vo-no-model = Häälkäsklused: laadi kõnemudel alla: Seaded > Heli
vo-error = Häälkäsklused: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Torn
# OPTIONS > SOUND.
vo-section = Häälkäsklused
vo-privacy = Tuvastatakse sinu arvutis: sinu häält ei saadeta kuhugi
vo-installed = Kõnemudel: Whisper tiny
vo-download = LAADI ALLA KÕNEMUDEL ({ $size } MB)
    .facts =
        OpenAI Whisper tiny, aadressilt huggingface.co/onnx-community
        Kontrollitakse enne kasutamist
vo-downloading = Kõnemudeli allalaadimine
vo-failed = Allalaadimine ebaõnnestus: { $error }
vo-delete =
    .facts = Eemaldab kõnemudeli failid (küsib uuesti)
vo-mode-off = Väljas
    .facts = Hääleta: ainult raadiomenüü ja klahvid
vo-mode-key = Vajuta ja räägi
    .facts =
        Hoia all häälkäskluse klahvi ({ $key } või sellele määratud joysticki või VR-i nupp), ütle käsklus, lase lahti
        Ütle raadiomenüü rida, üksi või pärast seda, keda kutsud: "Kaks, kata mind"
        Öelda saab ka kabiini käske: "Telik"
vo-mode-auto = Automaatne
    .facts =
        Ütle käsklus mis tahes ajal: see võetakse vastu, kui teed pausi
        Parim on peakomplekt; raadio rääkimise ajal midagi ei kuulata
        Töötab ka häälkäskluse klahv
vo-english = Häälkäsklused inglise keeles
    .facts = Ütle käsklused inglise keeles, olenemata mängu keelest
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = KÄSKLUSTE LOEND
    .facts = Kõik laused, mida saab öelda, tuvastatavas keeles
vo-list-intro = Öelge lause üksi või kutsutava nime järel. Pakutavad käsklused sõltuvad lennukist ja olukorrast.
vo-list-language = Käskluste keel: { $language }
vo-list-callers = Võite alustada nii: { $names }
vo-list-to-pilot = Meeskond: teie piloot
vo-list-to-seat = Meeskond: teine koht
