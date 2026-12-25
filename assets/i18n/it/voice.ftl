vd-title = VOCI
vd-back = Torna alle opzioni
vd-radio-voices = Voci radio
vd-none-yet = Ancora nessuna voce: scaricane una qui sotto. Fino ad allora le chiamate sono testo.
vd-pilot = PILOTA
vd-controllers = CONTROLLORI
vd-none = Nessuna (solo testo)
vd-speaker = parlante
    .one = Uno dei parlanti della voce (trascina, oppure clicca e digita)
    .corpus = { $corpus } nelle registrazioni
    .preview = Anteprima per ascoltarlo
vd-preview = ANTEPRIMA
    .facts = Ascoltalo in radio
vd-vary = Un controllore diverso a ogni stazione
    .facts =
        Torre, avvicinamento, partenza e GCA parlano ciascuno con un altro parlante della voce
        Quello della torre è quello scelto sopra
vd-installed = Installate
vd-licence-unknown = Licenza sconosciuta: vedi il MODEL_CARD della voce
vd-speakers = Parlanti: { $count }
vd-beside-game = accanto al gioco
    .facts = Trovata in una cartella di voci accanto al gioco: rimuovila lì
vd-keep = TIENI
vd-delete =
    .facts = Rimuove i suoi file (chiede di nuovo)
vd-deleted = { $name } eliminata
vd-download = Scarica
vd-no-folder = Nessuna cartella dove tenere le voci (nessuna cartella utente)
vd-download-button = SCARICARE
    .facts =
        Da huggingface.co/rhasspy/piper-voices
        Verificata prima dell'uso
vd-open = APRI
    .facts =
        Apre la cartella delle voci
        Anche le voci Piper (.onnx con il suo .onnx.json) messe qui vengono trovate
vd-folder = Cartella delle voci: { $path }
vd-downloading = Scaricamento di { $name }
vd-installed-ok = { $name } installata
vd-cancelled = { $name }: scaricamento annullato
vd-failed = { $name }: scaricamento non riuscito: { $error }
vr-pilot = Pilota { $id }
vr-on-radio = { $name } in radio
vr-transmitting = In trasmissione
vr-microphone = Microfono: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = In ascolto...
vo-not-an-order = Voce: non è un ordine
vo-heard = Voce: "{ $words }" non è un ordine
vo-nothing-heard = Voce: non si è sentito nulla
vo-unavailable = Voce: "{ $order }" non è possibile adesso
vo-no-model = Ordini vocali: scarica il modello vocale in Opzioni > Audio
vo-error = Ordini vocali: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Torre
# OPTIONS > SOUND.
vo-section = Ordini vocali
vo-privacy = Riconoscimento sul tuo computer: la tua voce non viene inviata da nessuna parte
vo-installed = Modello vocale: Whisper tiny
vo-download = SCARICARE IL MODELLO VOCALE ({ $size } MB)
    .facts =
        Whisper tiny di OpenAI, da huggingface.co/onnx-community
        Verificato prima dell'uso
vo-downloading = Scaricamento del modello vocale
vo-failed = Scaricamento non riuscito: { $error }
vo-delete =
    .facts = Rimuove i file del modello vocale (chiede di nuovo)
vo-mode-off = Disattivato
    .facts = Senza voce: solo il menu radio e i tasti
vo-mode-key = Premi per parlare
    .facts =
        Tieni premuto il tasto dell'ordine vocale ({ $key }, o un pulsante di joystick o VR assegnato a esso), di' l'ordine, rilascia
        Di' la riga del menu radio, da sola o dopo chi chiami: "Due, coprimi"
        Si dicono anche i comandi dell'abitacolo: "Carrello"
vo-mode-auto = Automatico
    .facts =
        Di' un ordine in qualsiasi momento: viene preso quando fai una pausa
        Meglio usare cuffie con microfono; non si ascolta nulla mentre parla la radio
        Funziona anche il tasto dell'ordine vocale
vo-english = Ordini vocali in inglese
    .facts = Dire gli ordini in inglese qualunque sia la lingua del gioco
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = ELENCO DEI COMANDI
    .facts = Tutte le frasi che si possono dire, nella lingua ascoltata
vo-list-intro = Dite una frase da sola, o dopo il nome di chi chiamate. Gli ordini disponibili dipendono dall'aereo e dalla situazione.
vo-list-language = Lingua degli ordini: { $language }
vo-list-callers = Si può iniziare con: { $names }
vo-list-to-pilot = Equipaggio: il vostro pilota
vo-list-to-seat = Equipaggio: l'altro posto
