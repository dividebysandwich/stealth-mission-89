# Il menu principale e la schermata di missione singola (src/menu.rs).

## Teatri (stealth_host::theater::THEATERS)

theater-libya = Libia (1986)
    .facts =
        Golfo della Sirte e costa libica
        Epoca dell'operazione El Dorado Canyon
        Cielo desertico sereno quasi sempre
theater-persian_gulf = Golfo Persico (1984)
    .facts =
        Epoca della guerra delle petroliere Iran-Iraq
        Sopra il mare e il deserto costiero
        Il meteo più sereno di tutti i teatri
theater-north_cape = Capo Nord
    .facts =
        Norvegia artica e penisola di Kola
        Base della Flotta del Nord sovietica
        Copertura bassa frequente
theater-central_europe = Europa centrale
    .facts =
        NATO contro Patto di Varsavia sopra la Germania
        Cielo sereno solo il 15% del tempo
theater-vietnam = Vietnam
    .facts =
        Regione di Hanoi e Haiphong
        Giungla e terreno montuoso
        Temporali nel 30% delle missioni
theater-middle_east = Medio Oriente
    .facts =
        Mediterraneo orientale e Levante
        Cielo per lo più sereno
theater-desert_storm = Desert Storm
    .facts =
        Kuwait e Iraq, 1991
        Il vero debutto in combattimento dell'F-117A
        Cielo desertico per lo più sereno
theater-cuba = Cuba
    .facts =
        Teatro insulare dei Caraibi
        Obiettivi in mare e a terra
        Tropicale: temporali nel 15% delle missioni
theater-korea = Corea
    .facts =
        Penisola coreana a nord della DMZ
        Terreno montuoso
        Meteo variabile, ogni cielo è possibile
theater-ukraine = Ucraina (2026)
    .facts =
        Ucraina orientale, Crimea e Russia meridionale
        La linea del fronte brucia da Kharkiv a Kherson
        Campagne aperte, città in rovina sul fronte
theater-gulf_of_finland = Golfo di Finlandia (2027)
    .facts =
        Finlandia meridionale, Estonia e regione di San Pietroburgo
        La guerra scoppia ai confini finlandese ed estone
        Foresta boreale, laghi e un grigio mare del nord
theater-suwalki = Corridoio di Suwałki (2027)
    .facts =
        Kaliningrad, Polonia nord-orientale, Lituania e Bielorussia occidentale
        Le tenaglie russe si chiudono sul corridoio di Suwałki
        Laghi, foreste e terreni agricoli

## Situazioni (regole d'ingaggio)

roe-0 = Guerra fredda
    .facts =
        Operazione clandestina in tempo di pace
        Restare non rilevati conta più di tutto
        Meno aerei nemici in pattuglia
        Le regole d'ingaggio esatte sono nel briefing
roe-1 = Guerra limitata
    .facts =
        Conflitto armato regionale
        Difese aeree nemiche in allerta
        Più aerei nemici che in guerra fredda
roe-2 = Guerra convenzionale
    .facts =
        Guerra totale
        Tutte le forze nemiche attive
        Più aerei nemici che in guerra fredda

## Tipi di missione

kind-strike = Attacco al suolo
    .facts =
        Distruggere, fotografare o raggiungere un obiettivo a terra
        Obiettivo primario e secondario
        Armamento aria-suolo
kind-air = Aria-aria
    .facts =
        Intercettare un aereo nemico
        Trasporti, bombardieri o pattuglie di caccia
        Armamento di missili aria-aria
kind-strike-training = Addestramento attacco
    .facts =
        Missione di attacco al suolo di addestramento
        Imparare le armi e la navigazione
kind-air-training = Addestramento aria-aria
    .facts =
        Missione aria-aria di addestramento
        Imparare le intercettazioni e i missili
kind-drone-defense = Difesa anti-drone
    .facts =
        Solo Ucraina, Golfo di Finlandia e corridoio di Suwałki
        Fermare un'ondata di droni d'attacco Geran prima che colpisca una città o una centrale nucleare
        Poi bombardare il loro sito di lancio
kind-cap = Pattugliamento aereo
    .facts =
        Difendi per alcuni minuti un aeroporto o un luogo dagli aerei d'attacco
        Nessun bersaglio a terra; missili aria-aria
kind-intercept = Intercettazione
    .facts =
        Abbatti gli aerei d'attacco in arrivo prima che raggiungano l'obiettivo
        Nessun bersaglio a terra; missili aria-aria
kind-cas = Supporto aereo ravvicinato
    .facts =
        Distruggi un gruppo di carri attorno a un luogo o una colonna in marcia
        Per l'A-10, gli elicotteri e ogni aereo d'attacco
quick-patriot = Batteria Patriot
    .facts =
        Prendi la console di una batteria Patriot
        Aerei d'attacco nemici puntano sull'aeroporto che protegge
quick-gepard = Gepard
    .facts =
        Prendi un semovente contraereo Gepard
        Elicotteri, aerei e droni d'attacco puntano sull'aeroporto che protegge
quick-drones = Centro di comando droni
    .facts =
        Pilota droni da ricognizione, attacco e intercettazione dal fronte
        Trova e distruggi cannoni e SAM nemici vicini

## Avversari

opponents-0 = Recluta
    .facts =
        Equipaggi nemici inesperti
        Livello più facile
opponents-1 = Regolare
    .facts =
        Equipaggi nemici nella media
        Livello predefinito
opponents-2 = Veterano
    .facts =
        Equipaggi nemici esperti
        Più navi e pattuglie
opponents-3 = Élite
    .facts =
        I migliori piloti e serventi SAM nemici
        Livello più difficile
opponents-free = Volo libero
    .facts =
        Nessuna forza nemica, solo aerei amici
        Segui una rotta su luoghi a caso, o vola dove vuoi
section-air-defences = Difesa aerea
air-defences-none = Nessuna
    .facts =
        Nessun sito SAM né cannoni
        Solo i caccia nemici sono una minaccia
air-defences-low = Leggera
    .facts =
        Circa metà dei siti SAM, tipi più vecchi
        Metà dei cannoni
air-defences-normal = Normale
    .facts =
        Secondo la situazione e gli avversari
        Livello predefinito
air-defences-high = Pesante
    .facts =
        Tutti i siti SAM attivi, tipi più recenti
        Il doppio dei cannoni
section-enemy-aircraft = Aerei nemici
enemy-aircraft-none = Nessuna
    .facts =
        Nessun caccia nemico
        Il bersaglio di una missione aerea vola comunque
enemy-aircraft-low = Pochi
    .facts =
        Metà delle pattuglie
        Al massimo due decolli su allarme
enemy-aircraft-normal = Normale
    .facts =
        Secondo la situazione e gli avversari
        Livello predefinito
enemy-aircraft-high = Molti
    .facts =
        Una seconda pattuglia accanto a ciascuna
        Decolli su allarme due volte più frequenti
section-length = Durata della missione
length-short = Breve
    .facts =
        Obiettivi vicini alle basi
        Tratte brevi, circa metà della rotta abituale
length-medium = Media
    .facts =
        Le distanze abituali
        Impostazione standard
length-long = Lunga
    .facts =
        Basi e obiettivi lontani
        Tratte lunghe, circa una volta e mezza la rotta abituale
section-support = Supporto
support-none = Nessuna
    .facts =
        Voli da solo
support-wingman = Gregari
    .facts =
        Da 1 a 3 gregari IA sul tuo tipo di aereo
        Eseguono i tuoi ordini radio
support-sead = Pacchetto SEAD
    .facts =
        Gli F-16 decollano prima di te
        HARM contro i siti SAM sulla tua rotta
support-both = Gregari + SEAD
    .facts =
        Gregari IA, e F-16 davanti a te
        HARM contro i siti SAM sulla tua rotta
ff-title = Volo libero
ff-summary = Nessuna forza nemica da nessuna parte: solo aerei e unità amici. Vola dove vuoi.
ff-objective = Rotta suggerita: { $route }, poi ritorno a { $base }.

## Meteo

sky-random = Casuale
    .facts =
        Estratto dal clima del teatro
        Cambia a ogni nuova missione
        Le nubi bloccano la visuale a entrambe le parti
sky-clear = Sereno
    .facts =
        Nessuna nube
        Visibilità 40 km
        Il cielo classico dell'era DOS
sky-scattered = Sparse
    .facts =
        Cumuli 20-45%, base 2500-6000 ft
        A volte un sottile altostrato in alto
        Visibilità 30 km
sky-broken = Frammentato
    .facts =
        Cumuli 45-70%, base 2000-5000 ft
        Spesso uno strato di stratocumuli sopra
        Visibilità 25 km
sky-overcast = Coperto
    .facts =
        Strati 80-100%, base 1500-5000 ft
        Qualche frammento di cumulo sotto
        Visibilità 20 km
sky-storm = Temporale
    .facts =
        Torri di cumulonembi fino a 40000 ft
        Strati e cumuli bassi da 1000 ft
        Visibilità 8 km
menu-random-cover = Copertura casuale
    .facts =
        Copertura dello strato principale estratta con il meteo
        Deselezionare per impostarla a mano
        Strato principale: strati con cielo coperto e temporale, cumuli negli altri casi
menu-cover-slider =
    .facts =
        Parte del cielo coperta dallo strato principale
        Nessun effetto con cielo sereno

## Luna

moon-date = Data della missione
    .facts =
        La luna reale alla data del briefing
        Richiede l'ora del giorno in modalità moderna
moon-0 = Luna nuova
    .facts =
        Nessun chiaro di luna: notte nera, solo luci e stelle
        I piloti nemici avvistano l'aereo a 2 km
moon-1 = Falce crescente
    .facts = Una luna sottile nel cielo serale, tramonta prima di mezzanotte
moon-2 = Primo quarto
    .facts = Illuminata a metà, alta la sera, tramonta verso mezzanotte
moon-3 = Gibbosa crescente
    .facts = Luminosa, alta dal pomeriggio fino a dopo mezzanotte
moon-4 = Luna piena
    .facts =
        Alta tutta la notte, al culmine a mezzanotte
        I piloti nemici avvistano l'aereo a 4 km
moon-5 = Gibbosa calante
    .facts = Luminosa, sorge la sera, alta fino al mattino
moon-6 = Ultimo quarto
    .facts = Illuminata a metà, sorge verso mezzanotte
moon-7 = Falce calante
    .facts = Una luna sottile che sorge prima dell'alba

## Velivoli

aircraft-f117 =
    .facts =
        Aereo d'attacco stealth
        Subsonico, 7 g
        Come quello reale: 2 vani, niente cannone
aircraft-f117retro =
    .facts =
        L'F-117A del gioco classico
        Cockpit classico, 4 vani, cannone
        Missili aria-aria, traccia radar più grande
aircraft-f16 =
    .facts =
        Caccia multiruolo
        Classe Mach 2, 9 g, rollio rapido
        Cockpit dell'F-16 con RWR
aircraft-f22 =
    .facts =
        Caccia stealth da superiorità aerea
        Classe Mach 2, supercrociera, 9 g
        Stive armi interne, spinta vettoriale
aircraft-fa18e =
    .facts =
        Caccia multiruolo, dalle portaerei
        Mach 1,6 – 7,5 g
        Cabina glass cockpit, UFC touchscreen
aircraft-ea18g =
    .facts =
        Attacco elettronico, dalle portaerei
        Disturba i radar nemici per l'attacco
        Due posti: pilota e ufficiale di guerra elettronica
aircraft-f14 =
    .facts =
        Caccia imbarcato per la difesa della flotta, due membri d'equipaggio in tandem
        Mach 1,9, ali a geometria variabile, missili Phoenix
        Cabina analogica, gli schermi radar del RIO
aircraft-f111 =
    .facts =
        Aereo d'attacco a lungo raggio a bassa quota, due uomini affiancati
        Mach 2, ali a geometria variabile, radar per il volo radente
        Pod Pave Tack, cabina analogica con due MFD
aircraft-f4e =
    .facts =
        Cacciabombardiere dell'epoca del Vietnam, pilota e ufficiale sistemi d'arma
        Mach 2,2, cannone M61 sotto il muso
        Sparrow in quattro alloggiamenti sotto la fusoliera, Sidewinder
aircraft-f15e =
    .facts =
        Caccia d'attacco a doppio ruolo, pilota e ufficiale sistemi d'arma
        Mach 2,3, cannone M61, radar per il volo radente
        Bombe in file sui serbatoi conformi, pod LANTIRN
aircraft-f35c =
    .facts =
        Caccia multiruolo stealth imbarcato
        Mach 1,6, 7,5 g, cabina panoramica touchscreen
        Stive armi interne, piloni alari per carichi pesanti
aircraft-rafale =
    .facts =
        Caccia omniruolo con ala a delta e canard
        Mach 1,8, 9 g, cannone da 30 mm, inseguimento del terreno
        Cockpit con schermi tattili; missili MICA, bombe Hammer
aircraft-typhoon =
    .facts =
        Caccia agile ad ala a delta con canard
        Mach 2, 9 g, cannone da 27 mm, supercrociera
        Tasti con display a matrice di punti; missili Meteor e ASRAAM
aircraft-a6 =
    .facts =
        Aereo d'attacco imbarcato ogni tempo, due membri d'equipaggio affiancati
        Subsonico, 6,5 g, senza postbruciatore
        Cockpit analogico: VDI e schermi radar
aircraft-tornado =
    .facts =
        Aereo d'attacco a bassa quota
        Le ali a geometria variabile si aprono e chiudono con la velocità
        Cockpit moderno, tre MFD
aircraft-a10 =
    .facts =
        Aereo d'appoggio aereo ravvicinato
        Lento e robusto, cannone da 30 mm
        Cockpit dell'A-10C, due MFD
aircraft-av8b =
    .facts =
        Aereo d'attacco V/STOL
        Spinta vettoriale: hovering, atterra ovunque
        Leva degli ugelli: R / F, Maiusc per i fermi
aircraft-uh60 =
    .facts =
        Elicottero utility
        Inserisce truppe: atterrare vicino all'obiettivo
        Ciclico e collettivo
aircraft-ah1z =
    .facts =
        Elicottero d'attacco
        Cannone in torretta, Hellfire, AIM-9
        Cannone e Hellfire seguono il pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Elicottero d'attacco biposto
        Cannone in torretta, Hellfire, Stinger
        Un secondo giocatore può volare come mitragliere
aircraft-mh60r =
    .facts =
        Elicottero antisommergibile, dalle portaerei
        Sonoboe, sonar a immersione, MAD, Mk 54
        Un secondo giocatore può essere l'operatore sensori

## Sezioni e gruppi

section-theater = Teatro
section-era = Epoca
era-native = Quella del teatro
    .facts =
        Ogni teatro com'è costruito, nel suo anno
        Tutti gli aerei e gli armamenti
era-vietnam = Epoca del Vietnam (1960-1975)
    .facts =
        MiG-17, MiG-21 e SA-2
        F-4, A-6 e F-111: niente AMRAAM, HARM o stealth
era-cold-war = Guerra fredda (1976-1999)
    .facts =
        MiG-29, Flanker e SA-10
        Lo stealth, il Tornado e l'F-16
era-modern = Epoca moderna (2000-2030)
    .facts =
        Su-35, S-400 e Pantsir
        L'F-22, il Super Hornet e il NASAMS
era-any-aircraft = Qualsiasi aereo
    .facts =
        Pilota aerei e armamenti di ogni epoca
        Il nemico e la sua difesa aerea restano dell'epoca
section-opponents = Avversari
section-situation = Situazione
section-mission = Missione
section-moon = Luna
section-start-time = Ora di partenza
section-weather = Meteo
section-realism = Realismo
section-tacview = Tacview
section-mission-summary = Riepilogo della missione
section-briefing = Briefing
group-mission = Missione
group-conditions = Condizioni
group-vehicle = Velivolo
group-simulation = Simulazione

## Opzioni della missione

menu-start-random = Casuale
    .facts =
        Estratta a ogni nuova missione, come in modalità classica
        06:00-08:00 di giorno o 18:00-20:00 di notte
        Deselezionare per scegliere l'ora
menu-start-slider =
    .facts =
        Ora di decollo
        Notte dalle 18:00 alle 06:00
        Mantenuta da NUOVA MISSIONE
menu-crash-protection = Protezione anti-schianto
    .facts =
        Richiamata automatica vicino al suolo (carrello retratto)
        Contatti con il suolo e collisioni non sono fatali
        Disattivata: il suolo si può sempre colpire
menu-tacview-real-time = Telemetria in tempo reale
    .facts =
        Invia il volo a Tacview durante il volo
        In Tacview: Record > Real-Time Telemetry
        Indirizzo 127.0.0.1, porta 42674 (--tacview-address)
switch-game = GIOCO
switch-real = REALE
menu-damage = Danni
    .facts =
        Danni delle armi
        Gioco: danni classici; i colpi si sommano ma non abbattono mai l'aereo
        Realistico: un missile può distruggere l'aereo (eiettarsi!), danneggia più sistemi e spesso provoca un incendio, che si spegne o fa esplodere l'aereo
        Realistico: superfici di comando danneggiate sbilanciano il trim o fanno oscillare l'aereo
menu-guidance = Guida
    .facts =
        Guida dei missili
        Classica: i missili volano dritti verso il bersaglio
        Realistica: navigazione proporzionale verso il punto di collisione; i motori si spengono e i missili proseguono planando, perdendo velocità a ogni virata (fumo solo a motore acceso)
        Realistica: i SAM prendono quota contro bersagli lontani; l'AIM-120 vola dritto per 3 s (cabrare per lanciarlo in parabola)
menu-air-defence = Difesa aerea
    .facts =
        Difese aeree a bassa quota
        Classica: solo i siti SAM e i caccia
        Realistica: cannoni ZSU-23-4 guidati dal radar (il loro radar vede l'aereo come quello di un SAM) e batterie contraeree S-60 difendono gli aeroporti e gli obiettivi; squadre MANPADS nelle città lanciano SA-14 su ciò che vedono
        Volare bassi sopra i luoghi difesi diventa pericoloso; bombe e cannone distruggono i pezzi

## Schermata principale

menu-title = STEALTH MISSION 89
menu-subtitle = SISTEMA DI PIANIFICAZIONE MISSIONE
menu-single-mission = MISSIONE SINGOLA
    .facts =
        Una missione nel teatro scelto
        Scegliere le opzioni, pianificare la rotta e l'armamento
menu-career = CARRIERA
    .facts =
        Fascicoli dei piloti: grado, decorazioni, sortite
        Turno di servizio: 12 sortite in un teatro
        Ciò che viene distrutto resta distrutto
menu-campaign = CAMPAGNA DINAMICA
    .facts =
        Campagna dinamica in tempo reale
        Conquistare le città e gli aeroporti del nemico
        Missioni tratte dalla situazione in corso
menu-multiplayer = MULTIGIOCATORE
    .facts = Cooperativa nella campagna dinamica
    .join = Unirsi a un server dell'elenco pubblico
    .host = Unirsi a un server, oppure ospitare una campagna e volarci
menu-reference = RIFERIMENTO
    .facts =
        Tutti gli aerei, i veicoli, le navi e le difese aeree dei due schieramenti
        Ruota e ingrandisci i loro modelli 3D
ref-helicopters = ELICOTTERI
ref-vehicles = VEICOLI TERRESTRI
ref-ships = NAVI
ref-missiles = MISSILI
ref-hint = Trascina per ruotare, scorri per lo zoom
ref-view-external = VISTA ESTERNA
ref-view-front = VISTA DAL SEDILE ANTERIORE
ref-view-back = VISTA DAL SEDILE POSTERIORE
ref-view-side = VISTA DAL SEDILE LATERALE
ref-fishing-boat = Peschereccio armato
ref-trawler = Peschereccio spia
ref-submarine = Sottomarino
menu-options = OPZIONI
    .facts =
        Gioco: stile del cockpit, dell'HUD e dell'avionica, trim automatico
        Grafica, volumi audio, tasti e joystick
        Salvate per i voli successivi
    .short = Gioco, grafica, audio e comandi
menu-download = SCARICARE
    .facts =
        Il gioco desktop per Windows, Linux e macOS
        Con VR e multigiocatore
        Steam Deck e Steam Frame: l'AppImage Linux
menu-discord = DISCORD
    .facts =
        Volare insieme, segnalare bug e condividere missioni
        Seguire lo sviluppo
menu-quit = USCIRE
    .facts = Torna al desktop
menu-quit-confirm = USCIRE DAL GIOCO?
    .text = Torna al desktop.
menu-version = VERSIONE { $version }
menu-new-version = NUOVA VERSIONE { $version } DISPONIBILE
    .facts = Apre la pagina di download

## Schermata di missione singola

menu-career-sortie = SORTITA DI CARRIERA
menu-tour-sortie = { $pilot }  //  SORTITA { $sortie } DI { $length } DEL TURNO
menu-msn = SISTEMA DI PIANIFICAZIONE MISSIONE  //  MSN { $seed }
menu-no-targets = Nessun obiettivo ancora in piedi per questo turno
menu-plan-route = PIANIFICARE LA ROTTA
    .facts =
        La mappa del teatro con la copertura dei radar e dei SAM nemici
        Aggiungere, spostare e rimuovere punti di navigazione
        Gli obiettivi e la base di atterraggio restano fissi
menu-loadout = ARMAMENTO
    .facts =
        Scegliere i carichi di ogni vano o pilone
        Parte con le armi del briefing
menu-generating = GENERAZIONE...
menu-back-records = Torna ai fascicoli dei piloti
menu-back-main = Torna al menu principale
menu-new-sortie = NUOVA SORTITA
menu-new-mission = NUOVA MISSIONE
    .facts =
        Estrae altri obiettivi
        Mantiene tutte le opzioni e l'ora di partenza
menu-load = CARICARE
    .facts =
        Le missioni salvate in volo (menu: SALVARE LA MISSIONE)
        Riprendere il volo da dove è stato salvato
menu-fly = VOLARE
    .facts = Decollare per la missione del briefing
menu-lined-up = PARTENZA IN PISTA
    .facts =
        Sì: inizi in pista, pronto al decollo
        No: inizi sul piazzale e rulli fino alla pista; i tuoi gregari rullano dietro di te
menu-cold-start = AVVIO A FREDDO
    .facts =
        Sì: sul piazzale è tutto spento: avvia il motore, accendi l'avionica e allinea l'INS
        Disattivo: tutto acceso e allineato
menu-fly-vr = VOLARE IN VR
    .facts =
        Riavvia il gioco nel visore VR
        Vola esattamente questa missione
    .no-mission = Generare prima una missione
    .no-runtime = Nessun runtime OpenXR (Monado, WiVRn, SteamVR) è attivo
menu-vr-failed = impossibile avviare in VR: { $error }

## Riepilogo della missione

summary-theater = TEATRO
summary-situation = SITUAZIONE
summary-mission = MISSIONE
summary-opponents = AVVERSARI
summary-time = ORA
summary-weather = METEO
summary-fuel = CARBURANTE
summary-night = Notte
summary-day = Giorno
summary-time-value = { $daytime }  part. { $depart }
summary-weather-value = { $sky }  vis. { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Armamento: { $stores }
summary-intelligence = INTELLIGENCE
aircraft-rah66 =
    .facts =
        Elicottero da ricognizione stealth
        Stive: Hellfire o Stinger
        Difficile da vedere sul radar, lento o in stazionario
menu-ai-flight = Volo dell'IA
    .facts =
        Aerei dell'IA
        Classica: i jet dell'IA volano su binari a velocità fissa e ignorano i missili sparati contro di loro
        Realistica: un modello di volo come il tuo (spinta, resistenza, limiti di g): virate strette e salite costano loro velocità
        Realistica: si difendono dai missili che notano: crank da un lato all'altro contro i tiri lontani, picchiata con flare o chaff contro quelli vicini
menu-terrain = Terreno
    .facts =
        Rilievo del terreno
        Classico: il suolo piatto del gioco originale (le montagne restano)
        Realistico: colline ondulate e altopiani più alti; unità a terra, siti SAM e piloti possono nascondervisi dietro
aircraft-oh58 =
    .facts =
        Elicottero da ricognizione armato, agile
        Piloni: Hellfire, Stinger o contenitori da 12,7 mm
        Mirino sul montante, visore del casco
aircraft-ch47 =
    .facts =
        Elicottero da trasporto a rotori in tandem
        Aggancia carichi di rifornimento e logistica
        Nessuna coppia da compensare: i rotori si annullano
aircraft-c5 =
    .facts =
        Quadrimotore da trasporto strategico
        Trasporta munizioni tra le basi aeree
        Pesante: lento a rollare e a ruotare
aircraft-ac130 =
    .facts =
        Cannoniera a tiro laterale
        Cannoni da 40 mm e 105 mm puntati col pod
        Orbitare a sinistra per puntare i cannoni

menu-wind = Vento
wind-random = Casuale
    .facts =
        Secondo il meteo: i temporali soffiano più forte
        Cambia a ogni nuova missione
wind-calm = Calmo
    .facts =
        0-3 kt
        Aria calma, mare piatto
wind-light = Debole
    .facts =
        5-10 kt
        Onde piccole
wind-moderate = Moderato
    .facts =
        12-18 kt, raffiche fino a 25 kt
        Creste bianche, le navi rollano un poco
wind-strong = Forte
    .facts =
        20-30 kt, raffiche fino a 45 kt
        Turbolenza a bassa quota, mare mosso
wind-gale = Burrasca
    .facts =
        32-45 kt, raffiche fino a 65 kt
        Turbolenza forte, mare grosso, ponti delle portaerei in movimento
