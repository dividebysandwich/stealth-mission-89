vd-title = STEMMEN
vd-back = Terug naar de opties
vd-radio-voices = Radiostemmen
vd-none-yet = Nog geen stem: download er hieronder een. Tot dan zijn de oproepen tekst.
vd-pilot = PILOOT
vd-controllers = VERKEERSLEIDERS
vd-none = Geen (alleen tekst)
vd-speaker = spreker
    .one = Een van de sprekers van de stem (sleep, of klik en typ)
    .corpus = { $corpus } in de opnames
    .preview = Voorbeluisteren om het te horen
vd-preview = VOORBEELD
    .facts = Hoor het op de radio
vd-vary = Een andere verkeersleider bij elk station
    .facts =
        Toren, nadering, vertrek en GCA praten elk met een andere spreker van de stem
        Die van de toren is de hierboven gekozene
vd-installed = Geïnstalleerd
vd-licence-unknown = Licentie onbekend: zie de MODEL_CARD van de stem
vd-speakers = Sprekers: { $count }
vd-beside-game = naast het spel
    .facts = Gevonden in een stemmenmap naast het spel: verwijder hem daar
vd-keep = BEWAREN
vd-delete =
    .facts = Verwijdert de bestanden (vraagt nogmaals)
vd-deleted = { $name } verwijderd
vd-download = Downloaden
vd-no-folder = Geen map om stemmen in te bewaren (geen thuismap)
vd-download-button = DOWNLOADEN
    .facts =
        Van huggingface.co/rhasspy/piper-voices
        Gecontroleerd voor gebruik
vd-open = OPENEN
    .facts =
        Opent de stemmenmap
        Hier geplaatste Piper-stemmen (.onnx met zijn .onnx.json) worden ook gevonden
vd-folder = Stemmenmap: { $path }
vd-downloading = { $name } wordt gedownload
vd-installed-ok = { $name } geïnstalleerd
vd-cancelled = { $name }: download geannuleerd
vd-failed = { $name }: download mislukt: { $error }
vr-pilot = Piloot { $id }
vr-on-radio = { $name } op de radio
vr-transmitting = Zendt uit
vr-microphone = Microfoon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Luistert...
vo-not-an-order = Stem: geen bevel
vo-heard = Stem: "{ $words }" is geen bevel
vo-nothing-heard = Stem: niets gehoord
vo-unavailable = Stem: "{ $order }" kan nu niet
vo-no-model = Spraakbevelen: download het spraakmodel in Opties > Geluid
vo-error = Spraakbevelen: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Toren
# OPTIONS > SOUND.
vo-section = Spraakbevelen
vo-privacy = Herkend op uw computer: uw stem wordt nergens heen gestuurd
vo-installed = Spraakmodel: Whisper tiny
vo-download = SPRAAKMODEL DOWNLOADEN ({ $size } MB)
    .facts =
        Whisper tiny van OpenAI, van huggingface.co/onnx-community
        Gecontroleerd voor gebruik
vo-downloading = Spraakmodel wordt gedownload
vo-failed = Download mislukt: { $error }
vo-delete =
    .facts = Verwijdert de bestanden van het spraakmodel (vraagt nogmaals)
vo-mode-off = Uit
    .facts = Geen stem: alleen het radiomenu en de toetsen
vo-mode-key = Push-to-talk
    .facts =
        Houd de spraakbeveltoets ingedrukt ({ $key }, of een joystick- of VR-knop die eraan is gekoppeld), zeg het bevel, laat los
        Zeg de regel uit het radiomenu, alleen of na wie u oproept: "Twee, dek me"
        Cockpitcommando's kun je ook zeggen: "Landingsgestel"
vo-mode-auto = Automatisch
    .facts =
        Zeg op elk moment een bevel: dat wordt aangenomen zodra u pauzeert
        Een headset werkt het best; terwijl de radio praat, wordt er niet geluisterd
        De spraakbeveltoets werkt ook
vo-english = Spraakbevelen in het Engels
    .facts = Zeg de bevelen in het Engels, ongeacht de taal van het spel
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LIJST MET OPDRACHTEN
    .facts = Alle zinnen die je kunt zeggen, in de herkende taal
vo-list-intro = Zeg een zin alleen, of na de naam van wie je oproept. Welke bevelen er zijn hangt af van het toestel en de situatie.
vo-list-language = Taal van de bevelen: { $language }
vo-list-callers = Je kunt beginnen met: { $names }
vo-list-to-pilot = Bemanning: je piloot
vo-list-to-seat = Bemanning: de andere stoel
