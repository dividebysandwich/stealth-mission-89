vd-title = BALSIS
vd-back = Atpakaļ uz iestatījumiem
vd-radio-voices = Radio balsis
vd-none-yet = Balss vēl nav: lejupielādējiet vienu zemāk. Līdz tam izsaukumi ir teksts.
vd-pilot = PILOTS
vd-controllers = DISPEČERI
vd-none = Nav (tikai teksts)
vd-speaker = runātājs
    .one = Viens no balss runātājiem (velciet vai noklikšķiniet un ievadiet)
    .corpus = { $corpus } ierakstos
    .preview = Priekšklausīties, lai to dzirdētu
vd-preview = PRIEKŠKLAUSĪŠANĀS
    .facts = Noklausīties radio
vd-vary = Atšķirīgs dispečers katrā stacijā
    .facts =
        Tornis, tuvošanās, izlidošana un GCA runā katrs ar citu balss runātāju
        Torņa runātājs ir iepriekš izvēlētais
vd-installed = Instalētās
vd-licence-unknown = Licence nezināma: skatiet balss MODEL_CARD
vd-speakers = Runātāji: { $count }
vd-beside-game = blakus spēlei
    .facts = Atrasta balsu mapē blakus spēlei: noņemiet to tur
vd-keep = SAGLABĀT
vd-delete =
    .facts = Noņem tās failus (jautās vēlreiz)
vd-deleted = { $name } izdzēsta
vd-download = Lejupielādēt
vd-no-folder = Nav mapes balsu glabāšanai (nav mājas direktorijas)
vd-download-button = LEJUPIELĀDĒT
    .facts =
        No huggingface.co/rhasspy/piper-voices
        Pārbaudīta pirms lietošanas
vd-open = ATVĒRT
    .facts =
        Atver balsu mapi
        Šeit ievietotās Piper balsis (.onnx ar savu .onnx.json) tiek atrastas arī
vd-folder = Balsu mape: { $path }
vd-downloading = Lejupielādē { $name }
vd-installed-ok = { $name } instalēta
vd-cancelled = { $name }: lejupielāde atcelta
vd-failed = { $name }: lejupielāde neizdevās: { $error }
vr-pilot = Pilots { $id }
vr-on-radio = { $name } radio
vr-transmitting = Raida
vr-microphone = Mikrofons: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Klausos...
vo-not-an-order = Balss: tā nav komanda
vo-heard = Balss: "{ $words }" nav komanda
vo-nothing-heard = Balss: nekas netika sadzirdēts
vo-unavailable = Balss: "{ $order }" pašlaik nevar izsaukt
vo-no-model = Balss komandas: lejupielādējiet runas modeli: Opcijas > Skaņa
vo-error = Balss komandas: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Torni
# OPTIONS > SOUND.
vo-section = Balss komandas
vo-privacy = Atpazīšana notiek jūsu datorā: jūsu balss nekur netiek sūtīta
vo-installed = Runas modelis: Whisper tiny
vo-download = LEJUPIELĀDĒT RUNAS MODELI ({ $size } MB)
    .facts =
        OpenAI Whisper tiny no huggingface.co/onnx-community
        Pārbaudīts pirms lietošanas
vo-downloading = Lejupielādē runas modeli
vo-failed = Lejupielāde neizdevās: { $error }
vo-delete =
    .facts = Noņem runas modeļa failus (jautās vēlreiz)
vo-mode-off = Izslēgts
    .facts = Bez balss: tikai radio izvēlne un taustiņi
vo-mode-key = Nospied un runā
    .facts =
        Turiet nospiestu balss komandas taustiņu ({ $key } vai tam piešķirtu joysticka vai VR pogu), pasakiet komandu, atlaidiet
        Pasakiet radio izvēlnes rindu, vienu pašu vai pēc uzrunas izsauktajam: "Otrais, sedz mani"
        Var teikt arī kabīnes komandas: "Šasija"
vo-mode-auto = Automātiski
    .facts =
        Pasakiet komandu jebkurā brīdī: tā tiek pieņemta, kad ieturat pauzi
        Vislabāk lietot austiņas ar mikrofonu; kamēr runā radio, nekas netiek klausīts
        Darbojas arī balss komandas taustiņš
vo-english = Balss komandas angļu valodā
    .facts = Sakiet komandas angliski neatkarīgi no spēles valodas
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = KOMANDU SARAKSTS
    .facts = Visas frāzes, ko varat pateikt, atpazīstamajā valodā
vo-list-intro = Sakiet frāzi vienu pašu vai pēc tā vārda, kuru saucat. Piedāvātās komandas ir atkarīgas no lidmašīnas un situācijas.
vo-list-language = Komandu valoda: { $language }
vo-list-callers = Varat sākt ar: { $names }
vo-list-to-pilot = Apkalpe: jūsu pilots
vo-list-to-seat = Apkalpe: otra vieta
