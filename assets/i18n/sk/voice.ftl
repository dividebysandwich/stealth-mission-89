vd-title = HLASY
vd-back = Späť na možnosti
vd-radio-voices = Rádiové hlasy
vd-none-yet = Zatiaľ žiadny hlas: stiahnite si jeden nižšie. Dovtedy sú výzvy text.
vd-pilot = PILOT
vd-controllers = DISPEČERI
vd-none = Žiadny (iba text)
vd-speaker = hovorca
    .one = Jeden z hovorcov hlasu (potiahnite, alebo kliknite a napíšte)
    .corpus = { $corpus } v nahrávkach
    .preview = Prehrať ukážku
vd-preview = UKÁŽKA
    .facts = Vypočuť v rádiu
vd-vary = Iný dispečer na každom stanovišti
    .facts =
        Veža, priblíženie, odlet a GCA hovoria každý s iným hovorcom hlasu
        Veža hovorí hlasom zvoleným vyššie
vd-installed = Nainštalované
vd-licence-unknown = Licencia neznáma: pozri MODEL_CARD hlasu
vd-speakers = Hovorcovia: { $count }
vd-beside-game = vedľa hry
    .facts = Nájdené v priečinku hlasov vedľa hry: odstráňte ho tam
vd-keep = ZACHOVAŤ
vd-delete =
    .facts = Odstráni jeho súbory (opýta sa znova)
vd-deleted = { $name } vymazaný
vd-download = Stiahnuť
vd-no-folder = Žiadny priečinok na uloženie hlasov (žiadny domovský adresár)
vd-download-button = STIAHNUŤ
    .facts =
        Z huggingface.co/rhasspy/piper-voices
        Pred použitím skontrolované
vd-open = OTVORIŤ
    .facts =
        Otvorí priečinok hlasov
        Hlasy Piper (.onnx s jeho .onnx.json) sem vložené sa tiež nájdu
vd-folder = Priečinok hlasov: { $path }
vd-downloading = Sťahuje sa { $name }
vd-installed-ok = { $name } nainštalovaný
vd-cancelled = { $name }: sťahovanie zrušené
vd-failed = { $name }: sťahovanie zlyhalo: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } v rádiu
vr-transmitting = Vysiela
vr-microphone = Mikrofón: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Počúvam...
vo-not-an-order = Hlas: to nie je povel
vo-heard = Hlas: „{ $words }“ nie je povel
vo-nothing-heard = Hlas: nič nebolo počuť
vo-unavailable = Hlas: výzvu „{ $order }“ teraz nemožno vyslať
vo-no-model = Hlasové povely: stiahnite rečový model v Možnosti > Zvuk
vo-error = Hlasové povely: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Veža
# OPTIONS > SOUND.
vo-section = Hlasové povely
vo-privacy = Rozpoznáva sa vo vašom počítači: váš hlas sa nikam neposiela
vo-installed = Rečový model: Whisper tiny
vo-download = STIAHNUŤ REČOVÝ MODEL ({ $size } MB)
    .facts =
        Whisper tiny od OpenAI, z huggingface.co/onnx-community
        Pred použitím skontrolovaný
vo-downloading = Sťahuje sa rečový model
vo-failed = Sťahovanie zlyhalo: { $error }
vo-delete =
    .facts = Odstráni súbory rečového modelu (opýta sa znova)
vo-mode-off = Vypnuté
    .facts = Bez hlasu: len rádiové menu a klávesy
vo-mode-key = Stlač a hovor
    .facts =
        Podržte kláves hlasového povelu ({ $key } alebo k nemu priradené tlačidlo joysticku či VR), vyslovte povel, pustite
        Vyslovte riadok rádiového menu, samotný alebo po oslovení volaného: "Dvojka, kry ma"
        Povedať sa dajú aj príkazy v kokpite: "Podvozok"
vo-mode-auto = Automaticky
    .facts =
        Povel vyslovte kedykoľvek: prijme sa, keď urobíte pauzu
        Najlepšie so slúchadlami s mikrofónom; kým hovorí rádio, nič sa nepočúva
        Funguje aj kláves hlasového povelu
vo-english = Hlasové povely v angličtine
    .facts = Povely hovorte po anglicky, nech je jazyk hry akýkoľvek
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = ZOZNAM POVELOV
    .facts = Všetky vety, ktoré môžete povedať, v rozpoznávanom jazyku
vo-list-intro = Povedzte vetu samotnú alebo po mene toho, koho voláte. Ponúkané povely závisia od lietadla a situácie.
vo-list-language = Jazyk povelov: { $language }
vo-list-callers = Môžete začať slovom: { $names }
vo-list-to-pilot = Posádka: váš pilot
vo-list-to-seat = Posádka: druhé sedadlo
