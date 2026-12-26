vd-title = BALSAI
vd-back = Atgal į parinktis
vd-radio-voices = Radijo balsai
vd-none-yet = Balso dar nėra: atsisiųskite vieną žemiau. Iki tol iškvietimai yra tekstas.
vd-pilot = PILOTAS
vd-controllers = SKRYDŽIŲ VADOVAI
vd-none = Nėra (tik tekstas)
vd-speaker = kalbėtojas
    .one = Vienas iš balso kalbėtojų (vilkite arba spustelėkite ir įveskite)
    .corpus = { $corpus } įrašuose
    .preview = Peržiūrėti, kad išgirstumėte
vd-preview = PERŽIŪRA
    .facts = Paklausyti radijuje
vd-vary = Skirtingas skrydžių vadovas kiekvienoje stotyje
    .facts =
        Bokštas, artėjimas, išvykimas ir GCA kalba kiekvienas su kitu balso kalbėtoju
        Bokšto balsas yra pasirinktasis aukščiau
vd-installed = Įdiegti
vd-licence-unknown = Licencija nežinoma: žr. balso MODEL_CARD
vd-speakers = Kalbėtojai: { $count }
vd-beside-game = šalia žaidimo
    .facts = Rasta balsų aplanke šalia žaidimo: pašalinkite ją ten
vd-keep = PALIKTI
vd-delete =
    .facts = Pašalina jo failus (paklaus dar kartą)
vd-deleted = { $name } ištrintas
vd-download = Atsisiųsti
vd-no-folder = Nėra aplanko balsams saugoti (nėra namų katalogo)
vd-download-button = ATSISIŲSTI
    .facts =
        Iš huggingface.co/rhasspy/piper-voices
        Patikrinama prieš naudojant
vd-open = ATIDARYTI
    .facts =
        Atidaro balsų aplanką
        Čia įdėti Piper balsai (.onnx su savo .onnx.json) taip pat randami
vd-folder = Balsų aplankas: { $path }
vd-downloading = Atsisiunčiama { $name }
vd-installed-ok = { $name } įdiegtas
vd-cancelled = { $name }: atsisiuntimas atšauktas
vd-failed = { $name }: atsisiuntimas nepavyko: { $error }
vr-pilot = Pilotas { $id }
vr-on-radio = { $name } radijuje
vr-transmitting = Transliuoja
vr-microphone = Mikrofonas: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Klausoma...
vo-not-an-order = Balsas: tai ne komanda
vo-heard = Balsas: „{ $words }“ nėra komanda
vo-nothing-heard = Balsas: nieko neišgirsta
vo-unavailable = Balsas: „{ $order }“ dabar iškviesti negalima
vo-no-model = Balso komandos: atsisiųskite šnekos modelį: Nustatymai > Garsas
vo-error = Balso komandos: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Bokšte
# OPTIONS > SOUND.
vo-section = Balso komandos
vo-privacy = Atpažįstama jūsų kompiuteryje: jūsų balsas niekur nesiunčiamas
vo-installed = Šnekos modelis: Whisper tiny
vo-download = ATSISIŲSTI ŠNEKOS MODELĮ ({ $size } MB)
    .facts =
        OpenAI Whisper tiny iš huggingface.co/onnx-community
        Patikrinama prieš naudojant
vo-downloading = Atsisiunčiamas šnekos modelis
vo-failed = Atsisiuntimas nepavyko: { $error }
vo-delete =
    .facts = Pašalina šnekos modelio failus (paklaus dar kartą)
vo-mode-off = Išjungta
    .facts = Be balso: tik radijo meniu ir klavišai
vo-mode-key = Spausk ir kalbėk
    .facts =
        Laikykite nuspaudę balso komandos klavišą ({ $key } arba jam priskirtą joysticko ar VR mygtuką), ištarkite komandą, atleiskite
        Ištarkite radijo meniu eilutę, vieną arba po kreipinio į kviečiamąjį: "Antrasis, pridenk mane"
        Galima ištarti ir kabinos komandas: "Važiuoklė"
vo-mode-auto = Automatinis
    .facts =
        Ištarkite komandą bet kada: ji priimama, kai padarote pauzę
        Geriausia naudoti ausines su mikrofonu; kol kalba radijas, nieko neklausoma
        Balso komandos klavišas taip pat veikia
vo-english = Balso komandos anglų kalba
    .facts = Sakykite komandas angliškai, kad ir kokia būtų žaidimo kalba
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = KOMANDŲ SĄRAŠAS
    .facts = Visos frazės, kurias galite pasakyti, atpažįstama kalba
vo-list-intro = Pasakykite frazę atskirai arba po to, kurį kviečiate, vardo. Siūlomos komandos priklauso nuo orlaivio ir padėties.
vo-list-language = Komandų kalba: { $language }
vo-list-callers = Galite pradėti taip: { $names }
vo-list-to-pilot = Įgula: jūsų pilotas
vo-list-to-seat = Įgula: kita vieta
