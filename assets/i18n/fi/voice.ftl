vd-title = ÄÄNET
vd-back = Takaisin asetuksiin
vd-radio-voices = Radioäänet
vd-none-yet = Ei vielä ääntä: lataa yksi alta. Siihen asti kutsut ovat tekstiä.
vd-pilot = LENTÄJÄ
vd-controllers = LENNONJOHTAJAT
vd-none = Ei mitään (vain teksti)
vd-speaker = puhuja
    .one = Yksi äänen puhujista (vedä tai napsauta ja kirjoita)
    .corpus = { $corpus } äänitteissä
    .preview = Esikuuntele kuullaksesi
vd-preview = ESIKUUNTELU
    .facts = Kuuntele radiossa
vd-vary = Eri lennonjohtaja jokaisella asemalla
    .facts =
        Torni, lähestyminen, lähtö ja GCA puhuvat kukin äänen eri puhujalla
        Tornin on yllä valittu
vd-installed = Asennetut
vd-licence-unknown = Lisenssi tuntematon: katso äänen MODEL_CARD
vd-speakers = Puhujat: { $count }
vd-beside-game = pelin vieressä
    .facts = Löytyi pelin vieressä olevasta äänikansiosta: poista se sieltä
vd-keep = SÄILYTÄ
vd-delete =
    .facts = Poistaa sen tiedostot (kysyy uudelleen)
vd-deleted = { $name } poistettu
vd-download = Lataa
vd-no-folder = Ei kansiota äänien säilytykseen (ei kotihakemistoa)
vd-download-button = LATAA
    .facts =
        Osoitteesta huggingface.co/rhasspy/piper-voices
        Tarkistetaan ennen käyttöä
vd-open = AVAA
    .facts =
        Avaa äänikansion
        Tänne laitetut Piper-äänet (.onnx ja sen .onnx.json) löytyvät myös
vd-folder = Äänikansio: { $path }
vd-downloading = Ladataan { $name }
vd-installed-ok = { $name } asennettu
vd-cancelled = { $name }: lataus peruttu
vd-failed = { $name }: lataus epäonnistui: { $error }
vr-pilot = Lentäjä { $id }
vr-on-radio = { $name } radiossa
vr-transmitting = Lähettää
vr-microphone = Mikrofoni: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Kuunnellaan...
vo-not-an-order = Ääni: ei ole käsky
vo-heard = Ääni: ”{ $words }” ei ole käsky
vo-nothing-heard = Ääni: mitään ei kuulunut
vo-unavailable = Ääni: ”{ $order }” ei onnistu juuri nyt
vo-no-model = Äänikäskyt: lataa puhemalli kohdassa ASETUKSET > ÄÄNI
vo-error = Äänikäskyt: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Torni
# OPTIONS > SOUND.
vo-section = Äänikäskyt
vo-privacy = Tunnistetaan omalla tietokoneellasi: ääntäsi ei lähetetä minnekään
vo-installed = Puhemalli: Whisper tiny
vo-download = LATAA PUHEMALLI ({ $size } MB)
    .facts =
        OpenAI:n Whisper tiny osoitteesta huggingface.co/onnx-community
        Tarkistetaan ennen käyttöä
vo-downloading = Ladataan puhemallia
vo-failed = Lataus epäonnistui: { $error }
vo-delete =
    .facts = Poistaa puhemallin tiedostot (kysyy uudelleen)
vo-mode-off = Pois
    .facts = Ei ääntä: vain radiovalikko ja näppäimet
vo-mode-key = Paina ja puhu
    .facts =
        Pidä äänikäskynäppäintä painettuna ({ $key } tai siihen liitetty joystick- tai VR-painike), sano käsky ja päästä irti
        Sano radiovalikon rivi sellaisenaan tai kutsuttavan jälkeen: ”Kakkonen, suojaa minua”
        Myös ohjaamon komennot voi sanoa: "Laskutelineet"
vo-mode-auto = Automaattinen
    .facts =
        Sano käsky milloin tahansa: se otetaan vastaan, kun pidät tauon
        Kuulokemikrofoni on paras; mitään ei kuunnella radion puhuessa
        Myös äänikäskynäppäin toimii
vo-english = Äänikäskyt englanniksi
    .facts = Sano käskyt englanniksi pelin kielestä riippumatta
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = KOMENTOLUETTELO
    .facts = Kaikki sanottavat lauseet tunnistettavalla kielellä
vo-list-intro = Sano lause yksinään tai kutsuttavan nimen jälkeen. Tarjolla olevat käskyt riippuvat koneesta ja tilanteesta.
vo-list-language = Käskyjen kieli: { $language }
vo-list-callers = Voit aloittaa näin: { $names }
vo-list-to-pilot = Miehistö: lentäjäsi
vo-list-to-seat = Miehistö: toinen istuin
