# Missioni personalizzate: MISSIONE PERSONALIZZATA del menu principale, l'elenco delle missioni del giocatore e
# l'editor di missioni (src/custom_mission/), e il briefing di una missione personalizzata
# (crates/stealth-mission/src/custom.rs).

## Menu principale

menu-custom-mission = MISSIONE PERSONALIZZATA
    .facts =
        Missioni create in proprio nell'editor di missioni
        Piazzare le unità, tracciarne le rotte, scegliere gli obiettivi
        Salvarle, esportarle e importarle come file

## L'elenco

cust-list-note = LE SUE MISSIONI
cust-none = Ancora nessuna missione personalizzata. Premere NUOVA per costruirne una.
cust-unnamed = (senza nome)
cust-row = { $theater } · { $date } { $time } · { $units } unità
cust-row-issues = { $count ->
    [one] { $count } cosa da correggere prima di poterla volare
   *[other] { $count } cose da correggere prima di poterla volare
}
cust-unreadable = Impossibile leggerla: { $error }
cust-new = NUOVA
    .facts =
        Una nuova missione nell'editor
cust-edit = MODIFICARE
    .facts =
        Apre la missione nell'editor
cust-copy = COPIARE
    .facts =
        Salva una copia della missione con un nuovo nome
cust-delete = ELIMINARE
    .facts =
        Elimina la missione (chiede prima conferma)
cust-delete-confirm = ELIMINARE DAVVERO
cust-export = ESPORTARE
    .facts =
        Scrive la missione in un file JSON da condividere
cust-import = IMPORTARE
    .facts =
        Legge una missione da un file JSON
        Sul desktop: dalla cartella delle esportazioni, o trascinando un file sulla finestra
cust-fly = VOLARE
    .facts =
        Parte per la missione
    .issues = Correggere prima ciò che l'editor elenca
cust-exported = Esportata in { $path }
cust-downloaded = Esportata: il browser salva il file
cust-copied = Copiata negli appunti
cust-import-none = Nessun file JSON da importare in { $path }
cust-import-pick = Scegliere un file da importare:
cust-paste = Incollare il JSON della missione:
cust-imported = "{ $name }" importata
cust-import-failed = Impossibile importare: { $error }

## L'editor

cust-editor = EDITOR DI MISSIONI
cust-unsaved = NON SALVATA
cust-name = Nome
    .hint = Nome della missione
cust-save = SALVARE
    .facts =
        Salva la missione tra le Sue missioni
    .unnamed = Dare prima un nome alla missione
cust-saved = Salvata
cust-leave-unsaved = La missione ha modifiche non salvate.
cust-leave = USCIRE SENZA SALVARE
cust-theater-clears = Un altro teatro o un'altra epoca toglie le unità, gli schieramenti degli aeroporti e gli obiettivi.
cust-change-theater = CAMBIARE
cust-page-mission = MISSIONE
cust-page-units = UNITÀ
cust-date = Data
cust-year = A
cust-month = M
cust-day = G
cust-defences = Difese del teatro
    .switch = DIFESE DEL TEATRO
    .facts =
        I siti SAM propri del teatro e i cannoni attorno alle località del nemico
        Ogni sito nello schieramento del suo aeroporto più vicino
cust-briefing = Briefing
    .hint = Ciò che viene detto al pilota prima del volo
cust-help-mission = Impostare qui il teatro, la data e il meteo, poi piazzare le unità nella pagina UNITÀ. Cliccare su un aeroporto della mappa per sceglierne lo schieramento.
cust-blue = BLU
cust-red = ROSSO
cust-cat-player = Il Suo velivolo
cust-cat-aircraft = Aerei
cust-cat-helicopters = Elicotteri
cust-cat-air-defence = Difesa aerea
cust-cat-armour = Corazzati
cust-cat-ships = Navi
cust-cat-structures = Edifici
cust-player-placed = Il Suo velivolo è già piazzato: il secondo va tolto.
cust-other-side-types = I tipi dell'altro schieramento:
cust-battery = Batteria { $system }
cust-red-sam-sites = Una batteria di questo elenco può stare ovunque, con i lanciatori attorno al radar. Si possono attivare anche i siti SAM propri del teatro: fai clic su uno sulla mappa.
cust-help-place = Cliccare sulla mappa per piazzarlo.
cust-help-units = Scegliere un'unità, poi cliccare sulla mappa per piazzarla.
cust-in-water = Questo si trova in acqua: il suo posto è sulla terraferma.
cust-ship-aground = Questa nave o parte della sua rotta è sulla terraferma: le navi hanno bisogno di acqua.
cust-help-route = Cliccare sulla mappa per aggiungere waypoint. ESC per finire.
cust-help-pick = Cliccare sull'obiettivo sulla mappa.
cust-help-select = Cliccare su un'unità, un aeroporto, un sito SAM o una località della mappa. Trascinare unità e waypoint per spostarli.
cust-nothing-selected = Nessuna selezione
cust-primary = PRIMARIO
cust-secondary-optional = SECONDARIO (FACOLTATIVO)
cust-defend = DIFENDERE
    .facts =
        Deve sopravvivere invece di essere distrutto
        Compiuto dopo questi minuti o quando non ci sono più attaccanti
cust-defend-row = Difendere: { $target } ({ $minutes } min)
cust-target = Obiettivo
cust-owner = Schieramento
cust-sam-site = Sito SAM
cust-place = Località
cust-sam-radar = Sistema SAM
cust-site-off = Disattivato
cust-site-theater = Quello del teatro
cust-site-help = Un sito nemico di questo sistema si trova qui all'inizio della missione.
cust-player-unit = Il Suo velivolo
cust-side = Schieramento
cust-type = Tipo
cust-waiting-soldier = Animazione del soldato
cust-soldier-lookout = 1. Scruta l'orizzonte
cust-soldier-kneeling = 2. In ginocchio, fa segno
cust-soldier-waving = 3. In piedi, fa segno
cust-cat-rescue = Soccorso
cust-soldier = Soldato in attesa
cust-soldier-placed = Il soldato è già piazzato: una missione ne ha uno solo.
cust-soldier-help = Un soldato amico da recuperare: atterra con un elicottero a meno di 40 m da lui e resta fermo per 10 secondi.
cust-soldier-only-target = Il suo recupero è l'unico obiettivo della missione.
cust-issue-two-soldiers = un solo soldato può attendere il recupero
cust-issue-soldier-target = il soldato deve essere l'unico obiettivo
cust-issue-soldier-settings = elimina il soldato e piazzalo di nuovo
cust-issue-soldier-helicopter = serve un elicottero per recuperare il soldato
cust-aircraft = Velivolo
cust-count = velivoli
cust-wingmen = gregari
cust-vehicles = veicoli
cust-start = Partenza
cust-start-air = IN VOLO
cust-start-ground = AEROPORTO
cust-start-carrier = PORTAEREI
cust-starts-at = Partenza: { $base }
cust-snap-other = Nessuna base del suo schieramento lì: parte da quella dell'altro schieramento.
cust-snap-none = Nessuna base del genere nel teatro: parte in volo.
cust-heading = Prua
cust-delay = Parte dopo
cust-route = Rotta
cust-add-waypoints = AGGIUNGERE WAYPOINT
    .facts =
        Poi cliccare sulla mappa per aggiungere waypoint
        Trascinare i waypoint per spostarli, il clic destro ne toglie uno
cust-adding-waypoints = FINIRE
cust-loop = CICLO
    .facts =
        Dopo l'ultimo waypoint vola (percorre) di nuovo la rotta
cust-action-continue = Proseguire
cust-action-attack = Attaccare
cust-action-cap = CAP
cust-action-armed-recon = Ricognizione armata
cust-action-sead = SEAD
cust-action-hold = Attesa
cust-action-land = Atterrare
cust-remove-waypoint = Togliere il waypoint
cust-no-target = Ancora nessun obiettivo
cust-pick = SCEGLIERE
cust-lands-at = Atterraggio: { $base }
cust-altitude = Quota
cust-delete-unit = ELIMINARE L'UNITÀ
cust-ready = Pronta al volo.
cust-issues = Da correggere:
cust-issue-no-player = piazzare il Suo velivolo (UNITÀ, Il Suo velivolo)
cust-issue-two-players = un solo velivolo può essere il Suo
cust-issue-no-primary = scegliere un obiettivo primario
cust-issue-missing-target = un obiettivo non c'è più
cust-issue-no-base = { $unit } non ha una base da cui partire
cust-issue-enemy-base = { $unit } parte dalla base dell'altro schieramento
cust-issue-player-loop = la Sua rotta non può essere un ciclo
cust-issue-theater = teatro sconosciuto
cust-zoom-in = Ingrandisci
cust-zoom-out = Riduci
cust-zoom-fit = L'intero teatro

## Il briefing

cust-briefing-title = Missione personalizzata
cust-briefing-none = Nessuno
cust-briefing-primary = Distruggere: { $targets }
cust-briefing-secondary = Secondari: { $targets }
cust-briefing-defend = Difendere: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Aerei d'attacco nemici sono attesi su { $place }. Tieni il cielo finché non saranno respinti: anche uno solo che passa può metterlo fuori uso.
scen-intercept = L'allerta precoce segnala { $aircraft } diretti a { $place }. Abbattili prima che arrivino.
scen-escorted = Li scortano dei caccia.
scen-cas-column = Una colonna nemica di { $count } veicoli corazzati è in movimento vicino a { $place }. Trovala e distruggila.
scen-cas-group = { $count } veicoli corazzati nemici si sono radunati attorno a { $place }. Distruggili prima che ripartano.
scen-armour = { $count } veicoli corazzati vicino a { $place }
