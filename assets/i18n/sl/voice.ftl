vd-title = GLASOVI
vd-back = Nazaj na možnosti
vd-radio-voices = Radijski glasovi
vd-none-yet = Še ni glasu: spodaj prenesite enega. Do takrat so klici besedilo.
vd-pilot = PILOT
vd-controllers = KONTROLORJI
vd-none = Brez (samo besedilo)
vd-speaker = govorec
    .one = Eden od govorcev glasu (povlecite ali kliknite in vtipkajte)
    .corpus = { $corpus } v posnetkih
    .preview = Predogled za poslušanje
vd-preview = PREDOGLED
    .facts = Poslušaj v radiu
vd-vary = Drug kontrolor na vsaki postaji
    .facts =
        Stolp, približevanje, odhod in GCA vsak govorijo z drugim govorcem glasu
        Stolp govori z glasom, izbranim zgoraj
vd-installed = Nameščeni
vd-licence-unknown = Licenca neznana: glejte MODEL_CARD glasu
vd-speakers = Govorci: { $count }
vd-beside-game = poleg igre
    .facts = Najden v mapi glasov poleg igre: odstranite ga tam
vd-keep = OHRANI
vd-delete =
    .facts = Odstrani njegove datoteke (vpraša znova)
vd-deleted = { $name } izbrisan
vd-download = Prenesi
vd-no-folder = Ni mape za shranjevanje glasov (ni domače mape)
vd-download-button = PRENOS
    .facts =
        Z huggingface.co/rhasspy/piper-voices
        Preverjeno pred uporabo
vd-open = ODPRI
    .facts =
        Odpre mapo glasov
        Glasovi Piper (.onnx z njegovim .onnx.json), dani sem, so prav tako najdeni
vd-folder = Mapa glasov: { $path }
vd-downloading = Prenašanje { $name }
vd-installed-ok = { $name } nameščen
vd-cancelled = { $name }: prenos preklican
vd-failed = { $name }: prenos ni uspel: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } v radiu
vr-transmitting = Oddaja
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Poslušam...
vo-not-an-order = Glas: to ni ukaz
vo-heard = Glas: »{ $words }« ni ukaz
vo-nothing-heard = Glas: nič ni bilo slišati
vo-unavailable = Glas: klic »{ $order }« zdaj ni mogoč
vo-no-model = Glasovni ukazi: prenesite govorni model v Možnosti > Zvok
vo-error = Glasovni ukazi: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Stolp
# OPTIONS > SOUND.
vo-section = Glasovni ukazi
vo-privacy = Prepoznavanje poteka na vašem računalniku: vaš glas se nikamor ne pošilja
vo-installed = Govorni model: Whisper tiny
vo-download = PRENESI GOVORNI MODEL ({ $size } MB)
    .facts =
        OpenAI-jev Whisper tiny, z huggingface.co/onnx-community
        Preverjeno pred uporabo
vo-downloading = Prenašanje govornega modela
vo-failed = Prenos ni uspel: { $error }
vo-delete =
    .facts = Odstrani datoteke govornega modela (vpraša znova)
vo-mode-off = Izklopljeno
    .facts = Brez glasu: samo radijski meni in tipke
vo-mode-key = Pritisni in govori
    .facts =
        Držite tipko za glasovni ukaz ({ $key } ali gumb joysticka ali VR, ki mu je dodeljen), izgovorite ukaz, spustite
        Izgovorite vrstico radijskega menija, samo ali za imenom klicanega: "Dvojka, krij me"
        Izgovoriti je mogoče tudi ukaze v kabini: "Podvozje"
vo-mode-auto = Samodejno
    .facts =
        Ukaz izgovorite kadar koli: sprejet je, ko naredite premor
        Najbolje s slušalkami; medtem ko radio govori, se nič ne sliši
        Deluje tudi tipka za glasovni ukaz
vo-english = Glasovni ukazi v angleščini
    .facts = Ukaze izgovarjajte v angleščini ne glede na jezik igre
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = SEZNAM UKAZOV
    .facts = Vsi stavki, ki jih lahko izrečete, v prepoznavanem jeziku
vo-list-intro = Izrecite stavek samostojno ali za imenom tistega, ki ga kličete. Ponujeni ukazi so odvisni od letala in položaja.
vo-list-language = Jezik ukazov: { $language }
vo-list-callers = Začnete lahko z: { $names }
vo-list-to-pilot = Posadka: vaš pilot
vo-list-to-seat = Posadka: drugi sedež
