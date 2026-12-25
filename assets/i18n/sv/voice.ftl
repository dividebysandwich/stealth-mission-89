vd-title = RÖSTER
vd-back = Tillbaka till alternativen
vd-radio-voices = Radioröster
vd-none-yet = Ingen röst än: ladda ner en nedan. Tills dess är anropen text.
vd-pilot = PILOT
vd-controllers = FLYGLEDARE
vd-none = Ingen (endast text)
vd-speaker = talare
    .one = En av röstens talare (dra, eller klicka och skriv)
    .corpus = { $corpus } i inspelningarna
    .preview = Förhandsgranska för att höra den
vd-preview = FÖRHANDSGRANSKA
    .facts = Hör den i radion
vd-vary = En annan flygledare vid varje station
    .facts =
        Tornet, inflygningen, avgången och GCA pratar var och en med en annan talare av rösten
        Tornets är den som valts ovan
vd-installed = Installerade
vd-licence-unknown = Licens okänd: se röstens MODEL_CARD
vd-speakers = Talare: { $count }
vd-beside-game = bredvid spelet
    .facts = Hittad i en röstmapp bredvid spelet: ta bort den där
vd-keep = BEHÅLL
vd-delete =
    .facts = Tar bort dess filer (frågar igen)
vd-deleted = { $name } raderad
vd-download = Ladda ner
vd-no-folder = Ingen mapp att ha röster i (ingen hemkatalog)
vd-download-button = LADDA NER
    .facts =
        Från huggingface.co/rhasspy/piper-voices
        Kontrolleras innan den används
vd-open = ÖPPNA
    .facts =
        Öppnar röstmappen
        Piper-röster (.onnx med sin .onnx.json) som läggs här hittas också
vd-folder = Röstmapp: { $path }
vd-downloading = Laddar ner { $name }
vd-installed-ok = { $name } installerad
vd-cancelled = { $name }: nedladdningen avbröts
vd-failed = { $name }: nedladdningen misslyckades: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } i radion
vr-transmitting = Sänder
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Lyssnar...
vo-not-an-order = Röst: ingen order
vo-heard = Röst: "{ $words }" är ingen order
vo-nothing-heard = Röst: inget hördes
vo-unavailable = Röst: "{ $order }" går inte just nu
vo-no-model = Röstorder: ladda ner talmodellen i Alternativ > Ljud
vo-error = Röstorder: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Tornet
# OPTIONS > SOUND.
vo-section = Röstorder
vo-privacy = Tolkas på din dator: din röst skickas ingenstans
vo-installed = Talmodell: Whisper tiny
vo-download = LADDA NER TALMODELLEN ({ $size } MB)
    .facts =
        OpenAI:s Whisper tiny, från huggingface.co/onnx-community
        Kontrolleras innan den används
vo-downloading = Laddar ner talmodellen
vo-failed = Nedladdningen misslyckades: { $error }
vo-delete =
    .facts = Tar bort talmodellens filer (frågar igen)
vo-mode-off = Av
    .facts = Ingen röst: bara radiomenyn och tangenterna
vo-mode-key = Tryck och prata
    .facts =
        Håll nere röstordertangenten ({ $key }, eller en joystick- eller VR-knapp kopplad till den), säg ordern, släpp
        Säg raden i radiomenyn, ensam eller efter den du anropar: "Två, skydda mig"
        Cockpitens kommandon kan också sägas: "Landningsställ"
vo-mode-auto = Automatiskt
    .facts =
        Säg en order när som helst: den tas emot när du gör en paus
        Ett headset är bäst; inget avlyssnas medan radion pratar
        Röstordertangenten fungerar också
vo-english = Röstorder på engelska
    .facts = Säg orderna på engelska oavsett spelets språk
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = KOMMANDOLISTA
    .facts = Alla fraser du kan säga, på det språk som tolkas
vo-list-intro = Säg en fras ensam, eller efter namnet på den du anropar. Vilka order som finns beror på flygplanet och läget.
vo-list-language = Språk för order: { $language }
vo-list-callers = Du kan börja med: { $names }
vo-list-to-pilot = Besättning: din pilot
vo-list-to-seat = Besättning: den andra stolen
