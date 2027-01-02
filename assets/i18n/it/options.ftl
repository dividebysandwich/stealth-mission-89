# La finestra OPZIONI (src/options.rs) e le sue pagine nel menu in volo.

options-title = OPZIONI
options-tab-game = GIOCO
options-tab-graphics = GRAFICA
options-tab-sound = AUDIO
options-tab-controls = COMANDI
options-footer = Salvate per i voli successivi; le impostazioni di realismo si scelgono a ogni partita

## GIOCO

options-section-language = Lingua
options-section-classic-modern = Classico / Moderno
options-hud = HUD
    .facts =
        Moderno: HUD verde ad alta risoluzione in stile F-16, con i modi NAV, AA e AG
        Classico: l'HUD dell'era DOS
options-avionics = Avionica
    .facts =
        Moderno: pagine MFD in stile F-16 su ciascun MFD (situazione, HARM, pod di puntamento, mappa, carichi) con un cursore mobile
        Classico: mappa e TAC a sinistra, telecamera, WAY, WPN e ORD a destra
options-flight-model = Modello di volo
    .facts =
        Moderno: modello di volo aerodinamico con fly-by-wire: la cloche comanda le velocità di beccheggio e di rollio; rilasciata, il muso resta fermo e la traiettoria viene mantenuta
        Classico: un modello di volo dell'era DOS
options-section-flying = Pilotaggio
options-auto-trim = Trim automatico
    .facts =
        Con la cloche rilasciata, il trim mantiene l'assetto in cui è stato lasciato
        Elicotteri: il muso non si alza più con la velocità; jet: compensa le superfici di comando danneggiate
        Trim manuale: Alt + frecce, Alt + Home lo centra
options-keep-time-accel = Mantieni l'accelerazione del tempo
    .facts =
        L'accelerazione non si interrompe più quando vieni individuato, sganci un'arma o vieni abbattuto
        Solo il pulsante TIME e { KEY("TimeAccel") } / { KEY("TimeNormal") } la cambiano
options-tooltips = Tooltip del cockpit
    .facts = Che cos'è un comando o un display del cockpit, sotto il mouse o un dito in VR
options-kill-cam = Telecamera abbattimento
    .facts = Qualche secondo di ciò che la tua arma ha distrutto (non a bassa quota, con un missile in arrivo né in VR)
options-hit-feedback = Riscontro dei colpi
    .facts = Quando la tua arma distrugge qualcosa: un tono di conferma, un elenco degli abbattimenti e un sussulto della cloche, dei controller VR o del gamepad
options-player-labels = Nomi dei giocatori
    .facts = Multigiocatore: i nomi degli altri piloti sopra i loro aerei, a qualsiasi distanza
options-unit-icons = Icone delle unità
    .facts = Segni sopra aerei, veicoli e navi in vista: cosa è, tipo, distanza (km), blu i nostri, rosso il nemico. La dimensione dei nomi regola la loro
options-label-size =
    .facts =
        Dimensione dei nomi dei giocatori
        50%: predefinita
options-seat-height = Altezza del sedile
    .facts =
        Quanto in alto siedi nell'abitacolo, sullo schermo e in VR
        0 cm: l'altezza degli occhi normale del velivolo
options-section-vr-size = Dimensione del cockpit in VR
options-vr-size =
    .facts =
        Dimensione del cockpit (e del mondo) nel visore
        100%: grandezza reale
options-section-updates = Aggiornamenti
options-update-check = Cerca nuove versioni
    .facts =
        Chiede a stealth-mission.com a ogni avvio se esiste una versione più recente
        Il menu principale la mostra. Non viene scaricato nulla
options-section-gif = Registrazione GIF
options-gif-size = DIMENSIONE
options-gif-rate = FPS
options-gif-scale-100 =
    .facts = La piena risoluzione della finestra: file grandi
options-gif-scale-25 =
    .facts = File piccoli
options-gif-rate-50 =
    .facts = Solo se il gioco gira a 100 fps o più (viene catturato un fotogramma su due)
options-gif-hint = F12 (salvo riassegnazione) avvia e ferma; salvato nella cartella Immagini

## GRAFICA

options-section-rendering = Rendering
options-shaders = Shader
    .facts =
        Moderno: ombreggiatura direzionale discreta, foschia in lontananza sfumata
        Classico: ombreggiatura piatta
options-shadows = Ombre
    .facts =
        Moderno: ombre del sole nel cockpit e nel mondo (costa tempo GPU)
        Classico: niente ombre
options-point-lights = Luci puntiformi
    .facts =
        Moderno: illuminazione del cockpit e dei display; esplosioni, scie e luci di pista illuminano la scena
        Classico: solo la luce del sole e del cielo
options-time-of-day = Ora del giorno
    .facts =
        Moderno: il sole e la luna seguono l'orologio della missione, il cielo si scurisce e si schiarisce con il sole; stelle e fase lunare di notte
        Moderno: il chiaro di luna stabilisce a che distanza i piloti nemici avvistano l'aereo di notte (2 km senza luna, 4 km con la luna piena)
        Classico: un lento cambio di colori e un sole fisso
options-msaa = Antialiasing (MSAA)
    .facts =
        Bordi smussati: MSAA 4x, 2x in VR (costa tempo GPU)
        Disattivo: bordi dei pixel netti
options-section-display = Schermo
options-fullscreen = Schermo intero
    .facts = La finestra riempie lo schermo (anche Alt Invio o F11)
options-window-size = Dimensione finestra
    .facts =
        La dimensione della finestra in pixel fuori dallo schermo intero, conservata per il prossimo avvio. L'elenco riporta le dimensioni che entrano in questo schermo
        Massimo: tutto il desktop, senza coprire la barra delle applicazioni
options-window-size-maximum = Massimo
options-window-size-forced = Disattivata finché lo schermo intero è attivo
options-vsync = Sincronizzazione verticale
    .facts = I fotogrammi attendono l'aggiornamento dello schermo: niente tearing. Disattivata: tutti i fotogrammi che il computer disegna
options-fps-cap = Limite fotogrammi
    .facts = Al massimo tanti fotogrammi al secondo: meno consumi, calore e rumore (portatili)
options-fps-cap-off = Disattivato
options-fps-cap-vr = In VR il visore decide i fotogrammi
options-ui-scale = Dimensione dei menu
    .facts = La dimensione di menu e finestre, finché lo schermo ha spazio. 100%: la loro dimensione
options-preset = Preimpostazione
options-preset-low = Basso
    .facts = Ombreggiatura classica, nuvole semplici, nessun effetto costoso: per computer lenti
options-preset-medium = Medio
    .facts = Ombreggiatura moderna, nuvole medie, senza antialiasing, foschia né ombre delle nuvole
options-preset-high = Alto
    .facts = Le impostazioni di un nuovo giocatore: ombreggiatura moderna, antialiasing, effetti attivi
options-preset-ultra = Ultra
    .facts = Tutto attivo: ombre, luci puntiformi, le nuvole migliori e tutti gli effetti, 15 km di paesaggio
options-preset-custom = (personalizzato)
options-detect = RILEVA
    .facts = Misura i fotogrammi di questo computer da Alto e abbassa il dettaglio finché il menu non è fluido (qualche secondo)
options-reset = RIPRISTINA SCHEDA
    .facts = Le impostazioni di questa scheda tornano ai valori predefiniti (chiede prima)
options-reset-confirm = RIPRISTINARE { $tab }?
    .text = Queste impostazioni tornano a quelle di un nuovo giocatore. Lingua, voci e tasti restano.
options-auto-detail = Dettaglio automatico dello scenario (VR)
    .facts =
        Nel visore, la distanza di città, boschi e campi si riduce quando i fotogrammi sono in ritardo e torna a crescere quando avanza tempo
        Le impostazioni grafiche restano quelle scelte
options-sun-moon = Sole e luna
    .facts =
        Il sole nel cielo di giorno, la luna e le stelle di notte
        La luna mostra la fase della missione
options-scenery-distance = Distanza dello scenario
    .facts = Centri abitati lontani: 7–30 km; campi: 24–30 km. Le distanze degli alberi restano invariate. Il dettaglio automatico in VR può ridurre le distanze dello scenario.
options-city-light-distance = Distanza delle luci urbane
    .facts = Lampioni, finestre e luci di segnalazione degli edifici, indipendenti dalla distanza dello scenario. Il meteo può limitare la visibilità.
options-render-scale = Scala di rendering
    .facts = Disegna la vista 3D a una risoluzione più bassa e la allarga alla finestra: più veloce su schede grafiche lente e schermi ad alta risoluzione, un po' più sfocata. I menu restano nitidi. Non in VR.
options-render-scale-forced = Risoluzione piena finché Pixelize (Retrò) è attivo
options-cloud-quality = Nuvole
cloud-quality-auto = Auto
    .facts = Bassa in VR, alta sullo schermo; determina anche il dettaglio delle esplosioni
cloud-quality-billboard = Billboard
    .facts = Sbuffi piatti rivolti all'occhio invece delle nuvole volumetriche (il più veloce)
cloud-quality-polygon = Poligoni
    .facts = Poligoni a ombreggiatura piatta, anche il cielo coperto, e niente cirri: come nei vecchi simulatori di volo DOS
cloud-quality-low = Bassa
    .facts = Nuvole grossolane a un terzo della risoluzione (la più veloce)
cloud-quality-medium = Media
    .facts = Metà della risoluzione, dettagli più fini
cloud-quality-high = Alta
    .facts = Risoluzione piena, massimo dettaglio e ombra propria (costa tempo GPU)
cloud-quality-ultra = Ultra
    .facts = Strato nuvoloso, cumuli e temporali come volumi da attraversare (il più costoso per la GPU)

## AUDIO

options-section-volume = Volume
options-volume-master = Generale
    .facts = Tutti i suoni
options-volume-engine = Motore
    .facts = Il motore o il rotore del proprio velivolo, e gli aerei sentiti intorno
options-volume-effects = Effetti
    .facts = Armi, esplosioni, carrello, radio e il resto
options-volume-warnings = Allarmi
    .facts = Avvisatore di stallo, allarmi radar e missile, sirena antincendio, toni del Sidewinder
options-volume-rwr = RWR
    .facts = I toni d'allarme radar, come parte del volume degli allarmi
options-section-rwr-tones = Toni d'allarme radar
rwr-tones-all = TUTTI
    .facts = Un radar che vi illumina, ogni scansione che vi rileva, i lanci di missili
rwr-tones-detect = SOLO RILEVAMENTO
    .facts =
        Un tono quando un radar vi rileva (di nuovo dopo che i radar vi hanno perso per un po')
        E i lanci di missili
rwr-tones-launch = SOLO LANCI
    .facts = Solo i missili lanciati contro di voi
rwr-tones-off = NESSUNO
    .facts = Nessun tono d'allarme radar (le spie e i display avvisano comunque)
options-section-cockpit = Cockpit
options-low-pass = Filtro passa-basso del motore
    .facts =
        Dentro l'aereo il motore suona ovattato (il tettuccio e il casco tagliano gli acuti)
        Disattivo: lo stesso suono che all'esterno

## COMANDI

options-section-bindings = Assegnazioni
options-keys-joystick = TASTI E JOYSTICK
    .facts =
        Assegnare tasti, assi e pulsanti del joystick e dell'HOTAS
        Salvate per i voli successivi
options-mfd-panels = PANNELLI MFD
    .facts =
        I propri MFD: monitor che mostrano i display dell'abitacolo, e i loro pulsanti
options-section-mouse-flight = Volo col mouse
mouse-flight-relative = Relativo
    .facts = Il mouse sposta un punto di guida sullo schermo: al centro si vola dritti, più lontano si vira più in fretta
mouse-flight-absolute = Assoluto
    .facts = L'aereo rolla e beccheggia mentre il mouse si muove, e si ferma con esso
options-section-head-tracking = Tracciamento testa/occhi
options-head-tracking = Tracciamento testa/occhi
    .facts =
        La testa ruota e sposta la visuale nel cockpit (su schermo; in VR lo fa il visore)
        Programma di tracciamento (OpenTrack...): uscita FreeTrack, oppure UDP verso 127.0.0.1 porta 4242
        Home: la posizione attuale della testa diventa il centro
options-tracking = Tracciamento ({ $source })
options-no-tracker = Nessun tracker rilevato: avviare il programma di tracciamento

## EFFECTS

options-section-effects = Effetti
options-section-retro = Retro
effect-shake = Scosse della camera
    .facts =
        La vista trema con il cannone, le esplosioni vicine, la perdita di portanza, gli atterraggi e la pista
        VR: la cabina vibra, la testa resta ferma
effect-flashes = Bagliori di combattimento
    .facts = Scoppi di antiaerea, esplosioni e lanci di missili illuminano per un attimo nuvole, terreno e cabina
effect-barrage = Sbarramento notturno
    .facts =
        Guerra convenzionale di notte: i cannoni delle città sparano traccianti alla cieca nel cielo, i proiettori li spazzano
        I droni nemici su una città vengono presi dai suoi proiettori e attirano il fuoco dei suoi cannoni
        Solo per l'aspetto: lo sbarramento non colpisce nulla
effect-cockpit-night = Illuminazione notturna della cabina
    .facts =
        Una fioca luce rossa in cabina dopo il tramonto (verde-azzurra con i visori)
        La master caution pulsa color ambra sul pannello finché c'è un avviso attivo
effect-cockpit-sky = Luce del cielo nell'abitacolo
    .facts =
        Il cielo illumina l'abitacolo dall'alto e il suolo dal basso, non in modo uniforme
        Virate e rollii cambiano le superfici che ricevono la luce
effect-cockpit-occlusion = Occlusione ambientale dell'abitacolo
    .facts =
        Ombreggia l'abitacolo dove le sue parti nascondono il cielo: la pedaliera, sotto la visiera
        Calcolata al caricamento dell'abitacolo
effect-screen-glare = Luce del sole sugli schermi
    .facts =
        Il sole e il cielo si riflettono nel vetro degli schermi e ne sbiadiscono l'immagine
        All'ombra della visiera restano nitidi
effect-dial-glass = Vetro degli strumenti
    .facts =
        Il sole luccica e il cielo si riflette nel vetro degli strumenti
        Non all'ombra della visiera
effect-nvg = Visori notturni
    .facts =
        Le luci intense si espandono in aloni, l'immagine ha più grana al buio
        Desktop: il campo visivo rotondo dei visori
effect-snow = Neve
    .facts = Sopra lo zero termico i temporali portano neve invece di pioggia: bassa in un inverno nordico, alta d'estate
effect-mist = Foschia al suolo
    .facts =
        Shader moderni: la foschia si stende sul terreno basso e sul mare all'alba, al tramonto e di notte
        Rada nei deserti, assente con i temporali
effect-cloud-shadows = Ombre delle nuvole
    .facts = Shader moderni: le ombre delle nuvole sul terreno sottostante
effect-ground-detail = Dettaglio del terreno
    .facts =
        Shader moderni: il terreno piatto mostra da vicino la sua superficie
        File di coltura nei campi, ciuffi nell'erba, grana su cemento e asfalto
effect-city-lights = Luci delle città
    .facts =
        Shader moderni: di notte le città brillano di luci soffuse, più fitte nei centri
        Gli edifici alti mostrano finestre illuminate
effect-world-light = Illuminazione del mondo
    .facts =
        Shader moderni: il sole illumina il mondo con il suo colore, il cielo e il suolo schiariscono le ombre
        La vernice degli aerei brilla e riflette il cielo, la foschia si illumina verso il sole
effect-glass = Riflessi sul vetro
    .facts =
        Shader moderni: il vetro riflette il cielo
        Tettucci, finestre e torri di vetro colgono il bagliore del sole e della luna
effect-water = Riflessi sull'acqua
    .facts =
        Shader moderni: il mare e i laghi riflettono il cielo nelle onde
        La luce del sole e della luna scintilla sull'acqua
        Nell'acqua calma vista con un angolo radente si specchiano anche navi, costa e aerei (desktop)
effect-ocean-waves = Oceano simulato
    .facts =
        Con i riflessi dell'acqua: le onde del mare aperto simulate dallo spettro del vento
        Vero moto ondoso attorno all'aereo, navi e portaerei lo seguono
        Disattivato: il mare increspato più leggero, per Steam Frame e telefoni
effect-vapour = Vapore e flusso del rotore
    .facts =
        Nelle virate strette, scie di vapore dalle estremità alari
        Vicino alla velocità del suono, un cono di vapore avvolge il jet
        Un elicottero in hovering basso solleva polvere, o spruzzi sull'acqua
        I veicoli in movimento sollevano polvere dietro di sé
effect-polygon-explosions = Esplosioni poligonali
    .facts =
        Grandi esplosioni di poligoni piatti, come nei primi simulatori 3D: fuoco giallo e rosso, fumo grigio
        Al posto di quelle volumetriche o degli sbuffi, qualunque sia la qualità delle nuvole
effect-night-sky = Cielo notturno
    .facts =
        Ogni tanto stelle cadenti, le stelle basse sull'orizzonte scintillano
        L'aurora boreale su Capo Nord
effect-vga = Colori VGA
    .facts = L'aspetto del 1989 con ombreggiatura moderna: 256 colori alla volta, come su una scheda VGA, a tinte piatte invece di sfumature morbide
effect-scanlines = Linee di scansione
    .facts = Le linee di scansione di un monitor CRT (non in VR)

## LANGUAGE NAMES

lang-name-en = inglese
lang-name-bg = bulgaro
lang-name-zh-Hans = cinese (semplificato)
lang-name-hr = croato
lang-name-cs = ceco
lang-name-da = danese
lang-name-nl = olandese
lang-name-et = estone
lang-name-fi = finlandese
lang-name-fr = francese
lang-name-de = tedesco
lang-name-el = greco
lang-name-hu = ungherese
lang-name-id = indonesiano
lang-name-ga = irlandese
lang-name-it = italiano
lang-name-ja = giapponese
lang-name-ko = coreano
lang-name-lv = lettone
lang-name-lt = lituano
lang-name-mt = maltese
lang-name-pl = polacco
lang-name-pt-BR = portoghese (Brasile)
lang-name-ro = rumeno
lang-name-ru = russo
lang-name-sk = slovacco
lang-name-sl = sloveno
lang-name-es = spagnolo
lang-name-sv = svedese
lang-name-uk = ucraino

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Lingua del browser: { $language }. Giocare in questa lingua?
language-offer-yes = Sì
language-offer-no = No
language-offer-never = Non chiedere più
detail-benchmark-lowered = Il dettaglio grafico è stato ridotto per adattarsi al frame rate di questo dispositivo. OPZIONI > GRAFICA consente di aumentarlo di nuovo.
effect-sunbeams = Raggi di sole
    .facts = Fasci di luce solare tra i varchi di una copertura nuvolosa frammentata
options-msaa-forced = Disattivata finché la pixelizzazione (retro) è attiva
options-volume-radio = Radio
    .facts = Gli altri giocatori che parlano nella radio coop, e l'ATC parlato
options-volume-atc = Voce ATC
    .facts = Le chiamate ATC parlate, come parte del volume della radio
options-volume-music = Musica
    .facts = La musica del menu principale
options-radio-ducking = Attenuazione radio
    .facts = Quanto si abbassano motore ed effetti mentre una voce parla alla radio (ATC, gregario, altri giocatori). 0%: per niente
options-section-atc = ATC parlato
options-section-radio = Radio coop
options-push-to-talk = Premi per parlare
    .facts =
        Tieni premuto il tasto per parlare (Bloc Maiusc, o un pulsante di joystick o VR assegnato a PTT) e tutti i giocatori ti sentono
        Il microfono si apre la prima volta che lo premi
options-mic-gain = GUADAGNO MIC
    .facts =
        Quanto forte esce il tuo microfono
        100%: così com'è
options-mic-default = Predefinito
options-voice-text-only = solo testo
options-voices-line = Controllori: { $controllers }   Pilota: { $pilot }
options-voices = VOCI
    .facts =
        Scarica le voci per le chiamate radio, eliminale
        Scegli quelle dei controllori e la tua, e ascoltale
options-voices-web = Solo testo nel browser
options-radio-english = Messaggi radio in inglese
    .facts = Il menu radio e le chiamate nel pannello dei messaggi in inglese, come li dicono le voci
options-tracking-mouse = Vista con mouse durante il tracking
    .facts =
        Attivo: il tasto destro del mouse continua a ruotare e ingrandire la vista della cabina
        Disattivo: finché il tracker trasmette, il tasto destro del mouse non fa nulla in cabina
options-tracking-level = Vista orizzontale durante il tracking
    .facts =
        Attivo: finché il tracker trasmette, la vista frontale della cabina guarda in orizzontale
        Disattivo: la vista frontale resta inclinata verso il cruscotto
options-tracking-zoom = Zoom sporgendosi
    .facts =
        Sì: sporgersi verso lo schermo ingrandisce, indietro allarga la vista (sporgersi non sposta più l'occhio)
        No: sporgersi sposta l'occhio nell'abitacolo
options-tracking-fov-default = Campo visivo, al centro
options-tracking-fov-min = Campo visivo, sporto in avanti
options-tracking-fov-max = Campo visivo, all'indietro
options-atc = Controllo del traffico aereo
    .facts =
        Chiamate radio di torre, avvicinamento e GCA negli aeroporti amici
        Autorizzazione al decollo, break in sovrappasso e un talkdown con nuvole basse o scarsa visibilità
        L'ufficiale di appontaggio della portaerei: chiamata della palla, correzioni e wave-off
options-pixel-block = Dimensione dei blocchi della pixelizzazione
    .facts = Il lato di un blocco, in pixel dello schermo (2: fine, 5: grossolano)
effect-pixelize = Pixelizzazione
    .facts =
        Tutta la vista 3D (terreno, velivoli, edifici, cabina) in grandi pixel quadrati, come su un PC MS-DOS; i menu e i tooltip restano nitidi (non in VR)
        Il cursore imposta la dimensione di un blocco, in pixel dello schermo (2: fine, 5: grossolano)
        L'anti-aliasing è disattivato finché è attiva
        I quattro interruttori sotto lasciano nitidi l'HUD, il cockpit, gli MFD, gli strumenti e il Kneeboard, o le nuvole e il cielo
effect-sharp-hud = Senza HUD
    .facts =
        Pixelizzazione: l'HUD (e il visore del casco) è disegnato nitido sopra la vista pixelizzata, così i suoi simboli sottili restano leggibili
effect-sharp-cockpit = Senza cockpit (pulsanti, interruttori...)
    .facts =
        Pixelizzazione: pannello, telaio, sedile, pulsanti, interruttori, cloche e manetta dell'abitacolo sono disegnati nitidi
effect-sharp-gauges = Senza MFD, strumenti e Kneeboard
    .facts =
        Pixelizzazione: gli MFD, la sfera d'assetto, gli strumenti, le spie, le letture, le etichette e il Kneeboard sono disegnati nitidi
effect-sharp-sky = Senza nuvole e cielo
    .facts =
        Pixelizzazione: le nuvole e il cielo restano uniformi
options-needs-pixelize = Richiede la Pixelizzazione
options-needs-cockpit-lighting = Richiede le Ombre o le Luci puntiformi
options-needs-shadows = Richiede le Ombre
