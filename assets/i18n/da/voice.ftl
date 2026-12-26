vd-title = STEMMER
vd-back = Tilbage til indstillingerne
vd-radio-voices = Radiostemmer
vd-none-yet = Ingen stemme endnu: hent en nedenfor. Indtil da er opkaldene tekst.
vd-pilot = PILOT
vd-controllers = FLYVELEDERE
vd-none = Ingen (kun tekst)
vd-speaker = taler
    .one = En af stemmens talere (træk, eller klik og skriv)
    .corpus = { $corpus } i optagelserne
    .preview = Forhåndsvis for at høre den
vd-preview = FORHÅNDSVIS
    .facts = Hør den i radioen
vd-vary = En anden flyveleder ved hver station
    .facts =
        Tårn, indflyvning, afgang og GCA taler hver med en anden taler af stemmen
        Tårnets er den, der er valgt ovenfor
vd-installed = Installerede
vd-licence-unknown = Licens ukendt: se stemmens MODEL_CARD
vd-speakers = Talere: { $count }
vd-beside-game = ved siden af spillet
    .facts = Fundet i en stemmemappe ved siden af spillet: fjern den dér
vd-keep = BEHOLD
vd-delete =
    .facts = Fjerner dens filer (spørger igen)
vd-deleted = { $name } slettet
vd-download = Hent
vd-no-folder = Ingen mappe at gemme stemmer i (ingen hjemmemappe)
vd-download-button = DOWNLOAD
    .facts =
        Fra huggingface.co/rhasspy/piper-voices
        Kontrolleres, før den bruges
vd-open = ÅBN
    .facts =
        Åbner stemmemappen
        Piper-stemmer (.onnx med sin .onnx.json) lagt her bliver også fundet
vd-folder = Stemmemappe: { $path }
vd-downloading = Henter { $name }
vd-installed-ok = { $name } installeret
vd-cancelled = { $name }: download annulleret
vd-failed = { $name }: download mislykkedes: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } i radioen
vr-transmitting = Sender
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Lytter...
vo-not-an-order = Stemme: ikke en ordre
vo-heard = Stemme: "{ $words }" er ikke en ordre
vo-nothing-heard = Stemme: intet hørt
vo-unavailable = Stemme: "{ $order }" kan ikke lade sig gøre nu
vo-no-model = Stemmeordrer: hent talemodellen i Indstillinger > Lyd
vo-error = Stemmeordrer: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Tårn
# OPTIONS > SOUND.
vo-section = Stemmeordrer
vo-privacy = Genkendes på din computer: din stemme sendes ingen steder
vo-installed = Talemodel: Whisper tiny
vo-download = DOWNLOAD TALEMODELLEN ({ $size } MB)
    .facts =
        OpenAI's Whisper tiny, fra huggingface.co/onnx-community
        Kontrolleres, før den bruges
vo-downloading = Henter talemodellen
vo-failed = Download mislykkedes: { $error }
vo-delete =
    .facts = Fjerner talemodellens filer (spørger igen)
vo-mode-off = Fra
    .facts = Ingen stemme: kun radiomenuen og tasterne
vo-mode-key = Tryk og tal
    .facts =
        Hold stemmeordretasten nede ({ $key } eller en joystick- eller VR-knap tildelt den), sig ordren, slip
        Sig linjen fra radiomenuen, alene eller efter den, du kalder: "To, dæk mig"
        Cockpittets kommandoer kan også siges: "Understel"
vo-mode-auto = Automatisk
    .facts =
        Sig en ordre når som helst: den tages, når du holder en pause
        Et headset er bedst; der lyttes ikke, mens radioen taler
        Stemmeordretasten virker også
vo-english = Stemmeordrer på engelsk
    .facts = Sig ordrerne på engelsk uanset spillets sprog
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LISTE OVER KOMMANDOER
    .facts = Alle de sætninger, du kan sige, på det sprog der lyttes efter
vo-list-intro = Sig en sætning alene eller efter navnet på den, du kalder. Hvilke ordrer der tilbydes, afhænger af flyet og situationen.
vo-list-language = Ordrernes sprog: { $language }
vo-list-callers = Du kan begynde med: { $names }
vo-list-to-pilot = Besætning: din pilot
vo-list-to-seat = Besætning: det andet sæde
