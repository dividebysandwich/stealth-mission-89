# Zaslon Ops kampanje (src/campaign/ops.rs).

ops-thunderstorms = GRMLJAVINSKE OLUJE
ops-wx-short = VRIJEME { $now }, { $next } U { $at }
ops-wx-line = { $weather } Promjena u: { $next }, u { $at }.
ops-clock = DAN { $day }  { $time }
ops-landed-at = SLETIO U BAZU { $base }
ops-ground-crew = Zemaljska posada je spremna
ops-rearm = NAORUŽAJ I NATOČI GORIVO
ops-end-sortie = ZAVRŠI BORBENI LET
ops-on-server = NA { $server }
ops-serving = POSLUŽUJE
ops-tab-missions = MISIJE
ops-tab-map = RATNA KARTA
ops-tab-flights = LETOVI
ops-tab-air-defence = PROTUZRAČNA OBRANA
ops-tab-forces = SNAGE
ops-tab-players = IGRAČI
ops-tab-debrief = DEBRIEFING
ops-tab-log = DNEVNIK
ops-tab-chat = CHAT
ops-top-campaign = KAMPANJA
ops-view-war = RAT
ops-view-ground = KOPNO
ops-view-weather = VRIJEME
ops-bar-missions = Misije na ploči: { $count }
ops-bar-hint = Kliknite oznaku cilja ili MISIJE za odabir, jedinicu za gledanje uživo
ops-filter-all = SVE
ops-filter-attack = NAPAD
ops-filter-support = POTPORA
ops-watch = GLEDAJ
ops-blue = PLAVI { $count }
ops-red = CRVENI { $count }
ops-war-over = Rat je gotov
ops-running = Simulacija rata je u tijeku
ops-save-exit = SPREMI I IZAĐI
ops-disconnect = PREKINI VEZU
ops-leave-local = SPREMITI I NAPUSTITI KAMPANJU?
    .text = Rat staje dok ga ne nastavite. Zrakoplovi u zraku su izgubljeni; desanti u tijeku počinju ponovno iz svoje baze.
ops-leave-host = SPREMITI I PRESTATI POSLUŽIVATI KAMPANJU?
    .text = Igrači koji su se pridružili bit će odspojeni i rat staje dok ga ne nastavite. Zrakoplovi u zraku su izgubljeni; desanti u tijeku počinju ponovno iz svoje baze.
ops-leave-client = PREKINUTI VEZU S POSLUŽITELJEM?
    .text = Kampanja se nastavlja na poslužitelju; ovdje se ništa ne sprema. Vaš borbeni let završava.
ops-leave-stay = Za ostanak odaberite drugi gumb lijevo.
ops-unit-destroyed = Jedinica uništena ({ $unit }): povratak u operacije

## Misije

ops-section-missions = Misije
ops-threat = PRIJETNJA { $threat }
ops-no-missions = Nema misija: fronta je mirna
ops-ai-helicopter = AI helikopter ga preuzima za { $time } osim ako ne preuzme pilot UH-60
ops-defences = Obrana: SAM položaja { $sams }, prijetnja { $threat }
ops-recon-intel = IZVIĐAČKI PODACI
ops-order-insertion = NAREDI DESANT
    .facts = Letite pratnju da ih pokrijete ili ih vodite u UH-60
ops-from = Iz baze
ops-planned-by-group = Planira skupina
ops-stores = { $aircraft } - naoružanje: { $stores }
ops-fly-uh60 = LETI UH-60
ops-accept = PRIHVATI MISIJU
ops-fly-with-ai = POLIJEĆI
ops-take-control = PREUZMI UPRAVLJANJE
    .facts = Nastavi letjeti jednim zrakoplovom UI odande gdje jest
ops-join-gunner = PRIDRUŽI SE KAO TOPNIK
    .facts = Sjedni za topnikovu konzolu ovog zrakoplova: usmjeravaj ciljnički kontejner i pucaj iz bočnih topova dok njegov pilot leti
    .ai = Sjedni za topnikovu konzolu ovog zrakoplova: UI kruži oko točke koju držiš ciljničkim kontejnerom
ops-planning = PLANIRA: { $pilots }
ops-flying = LETI: { $pilots }
ops-package = PAKET s vrstama { $kinds }: postignite dvije vrste ovdje u roku od { $mins } min, +{ $bonus } bodova svaka
ops-sead-on-way = AI SEAD je na putu
ops-request-sead = ZATRAŽI AI SEAD (materijal: { $cost }, zrakoplova: { $aircraft })
    .facts = Saveznički jurišni zrakoplovi gađaju SAM položaj ovog mjesta prije vas
    .disabled = Nema dovoljno materijala ili zrakoplova na tlu (vidi SNAGE)

## Pravila, materijal, snage

ops-rule-damage = realistična oštećenja
ops-rule-guidance = realistično navođenje
ops-rule-no-crashes = bez padova
ops-rule-time = neprekinuto vrijeme
ops-rule-friendly-fire = prijateljska paljba
ops-rule-airframe-losses = gubici koštaju resurse
ops-rule-no-ai-missions = bez prijateljskih misija UI
ops-rule-classic = klasično
ops-materiel = MATERIJAL
ops-materiel-blue = PLAVI { $materiel } (+{ $income }/h)
ops-materiel-red = CRVENI { $materiel } (+{ $income }/h)
ops-crew-tempo = TEMPO NEPRIJATELJA ×{ $pace }
ops-due = T-{ $mins } min
ops-due-now = SADA
ops-front-blue = BOJIŠNICA: PLAVI NAPREDUJU
ops-front-red = BOJIŠNICA: CRVENI NAPREDUJU
ops-front-even = BOJIŠNICA: DRŽI SE
ops-operation = Zauzimanje { $place }:
ops-friendly = SAVEZNIČKO
ops-enemy = NEPRIJATELJSKO
ops-section-forces = Snage
ops-places-held = Držana mjesta
ops-materiel-row = Materijal
ops-income = Prihod po satu
ops-income-from = iz
ops-income-sources = { $base } + { $places } mjesta x { $per_place } + { $cities } gradova x { $per_city }
ops-fighters-ground = Lovci na tlu
ops-helicopters-ground = Helikopteri na tlu
ops-in-air = U zraku
ops-in-air-value = lovaca { $fighters }, jurišnih { $strike }, helikoptera { $helicopters }
ops-since-start = Od početka
ops-earned = zarađeno
ops-repairs = popravci
ops-operations = borbeni letovi, napadi, desanti
ops-new-aircraft = novi zrakoplovi
ops-lost = izgubljeno (gradovi, piloti)
ops-section-how = Kako to radi
ops-how =
    Svaka strana zarađuje materijal svakog sata: osnovni iznos, više za svako držano mjesto i za svaki neoštećeni grad među njima. Bombardirajte neprijateljske gradove (INTERDIKCIJA) da mu smanjite prihod.
    AI plaća sve što radi: popravke, svaki borbeni let lovaca, napade i vlastite desante. Bez materijala njegova oštećenja ostaju nepopravljena, a zrakoplovi ostaju kod kuće.
    AI leti samo zrakoplovima koje ima; oboreni su izgubljeni, sletjeli opet lete. Svakog sata svaka strana kupuje nove dok joj materijala ima.
    Vama nikad ne ponestaje: vaši zrakoplovi, vaše baze (bombardirane ili ne) i helikopteri vaših naredbi za desant uvijek su tu.
ops-how-repairs = Svaka strana istodobno popravlja samo nekoliko položaja (više s više netaknutih gradova), najprije one najbliže bojišnici, a položaj ponovno uništen ubrzo nakon popravka svaki put traje dulje.
ops-how-airframes = Gubici koštaju resurse: svaki zrakoplov koji pilot izgubi jedan je lovac ili helikopter manje za vlastitu UI.
ops-section-prices = Cijene
ops-price-airfield = Popravak aerodroma
ops-price-sam = Popravak SAM položaja
ops-price-city = Obnova grada
ops-price-ship = Popravak broda
ops-price-gun = Top ili MANPADS tim
ops-price-sortie = Borbeni let lovaca
ops-price-raid = Napad
ops-price-insertion = AI desant
ops-price-fighter = Novi lovac
ops-price-helicopter = Novi helikopter
ops-price-city-lost = Grad uništen (izgubljeno)
ops-price-captured = Pilot zarobljen (izgubljeno)

## Ratna karta

ops-click-to-watch = { $unit } - kliknite za praćenje
ops-section-legend = Legenda
ops-legend-friendly-airfield = Saveznički aerodrom
ops-legend-enemy-airfield = Neprijateljski aerodrom
ops-legend-city = Saveznički / neprijateljski grad
ops-legend-airfield = Vlastiti / neprijateljski aerodrom
ops-legend-insertion = Ruta ubacivanja
ops-legend-missions = Misije na ploči
ops-legend-defence-reach = Položaji PZO i domet
ops-watch-hint = Kliknite jedinicu da je pratite uživo
ops-map-hint = Kotačić: zumiranje, povlačenje: pomicanje
ops-patriot = Patriot baterija
ops-nasams = NASAMS baterija
ops-manned-by = Posada: { $pilot }
ops-manned-by-other = Posada: drugi igrač
ops-control = UPRAVLJAJ
    .facts = Preuzmi njezinu konzolu

## Debriefing, kraj, dnevnik, chat

ops-no-sortie = Borbeni let još nije odletan
ops-section-sortie = Borbeni let
ops-achieved = CILJ POSTIGNUT
ops-not-achieved = CILJ NIJE POSTIGNUT
ops-waiting-raid = ČEKA SE NAPAD
ops-waiting-insertion = ČEKA SE DESANT
ops-flight-time = Vrijeme leta { $mins } min
ops-kills = Uništeno: zrakoplova { $air }, na tlu { $ground }
ops-kill-near = { $what } - { $place }
ops-kill-weapon = { $what } - { $place } ({ $weapon }, { $km } km)
ops-crew = Posada: { $names }
ops-points = Bodova: { $points }
ops-points-bonus = Bodova: { $points } (bonus paketa +{ $bonus })
ops-campaign-points = { $rank } - bodova kampanje: { $points }
ops-campaign-record = Kampanja: borbenih letova { $sorties }, postignutih ciljeva { $won }
ops-section-meanwhile = U međuvremenu
ops-section-effects = Tvoj utjecaj na rat
ops-victory = POBJEDA
    .text = Neprijatelj više ne drži nijedan aerodrom: ratište je naše.
ops-defeat = PORAZ
    .text = Nijedan saveznički aerodrom nije ostao: ratište je izgubljeno.
ops-end-day = Dan { $day }. Savezničkih mjesta { $friendly }, neprijateljskih mjesta { $enemy }.
ops-next-campaign = SLJEDEĆA KAMPANJA POČINJE ZA { $time }
ops-next-campaign-now = SLJEDEĆA KAMPANJA POČINJE
ops-next-from-menu = Pokrenite sljedeću kampanju iz glavnog izbornika.
ops-section-log = Dnevnik kampanje
ops-section-chat = Chat
ops-no-messages = Još nema poruka
ops-message = Poruka
    .hint = Upišite poruku, Enter šalje
ops-send = POŠALJI

## Briefing

ops-briefing = BRIEFING MISIJE
ops-briefing-line = Iz baze { $base } - { $km } km do cilja - { $aircraft } - naoružanje: { $stores }
brief-choose-aircraft = ODABERITE ZRAKOPLOV
brief-aircraft-for = Zrakoplovi u { $base } za { $kind }
brief-next = DALJE: { $step }
brief-from = { $aircraft } iz { $base }, { $km } km do cilja
ops-route-locked = Ruta zaključana: leti { $pilots }
ops-route-threats = RUTA I PRIJETNJE
ops-take-off = POLIJETANJE
ops-radars-shown = Prikazani radari: otkriveni savezničkim zrakoplovima, još uvijek aktivni

## Igrači

ops-section-players = Igrači
ops-col-name = IME
ops-col-status = STATUS
ops-col-sorties = BORBENI LETOVI
ops-col-points = BODOVI
ops-col-pilot = PILOT
ops-col-objectives = CILJEVI
ops-col-kills = ZRAK/TLO
ops-col-medal = NAJBOLJA MEDALJA
ops-you = (vi)
ops-host = DOMAĆIN
ops-status-planning = Planira: { $title }
ops-status-board = Na ploči misija
ops-status-flying = Leti: { $title } - { $aircraft }
ops-status-reconnecting = Veza izgubljena - zrakoplov se drži još { $seconds } s
ops-status-gunner = Topnik kod pilota { $pilot }: { $title } - { $aircraft }
ops-flown = { $flown } (postignuto: { $won })
ops-section-leaderboard = Ljestvica
ops-alone = Letite sami. Za zajednički let pokrenite ovu kampanju iz VIŠE IGRAČA u glavnom izborniku.
ops-rules = Pravila ove kampanje (zadržana od početka): { $rules }
ops-no-sorties = Još nema odletenih borbenih letova
ops-ai-load = Helikopter UI-ja preuzima teret za { $time } ako to ne učini pilot UH-60
ops-ai-takes-off = Polijetanje za { $time }
ops-ai-aircraft = UI { $aircraft }
ops-cargo-in = Teret { $delivered } od { $loads } isporučen - helidrom čeka još { $time } h
ops-rule-classic-terrain = klasični teren
ops-rule-classic-ai-flight = klasični let UI
ops-layers-hint = SLOJEVI (gore desno): što karta prikazuje
ops-map-tab = KARTA
ops-on-radio = U RADIJU
ops-mute = UTIŠAJ
    .facts = Čuti (ili ne) ovog igrača u radiju
ops-unmute = ČUJ

## Flights

ops-section-flights = Vlastiti letovi
ops-no-flights = Nema vlastitih zrakoplova u zraku ni onih koji čekaju polijetanje
ops-flight-pilot = Pilot:
ops-flight-gunner = Topnik:
ops-seat-ai = UI
ops-seat-free = slobodno
ops-flight-airborne = U zraku
ops-flight-on-ground = Na tlu
ops-flight-starting = Pokretanje
ops-wind-rising = Vjetar jača do otprilike { $kt } kt.
ops-filter-frags = FRAG-OVI
ops-fragged-by = FRAG: { $pilot }
fr-frag-mission = FRAG MISIJA
    .facts = Stvorite vlastitu misiju: odaberite vrstu misije i cilj na karti
fr-title = FRAG MISIJA
fr-banner = FRAG { $kind }: kliknite cilj na karti
fr-hint-sead = Kliknite na karti 1 do { $max } poznatih neprijateljskih SAM položaja ili radara, sve unutar 30 km od prvoga
fr-hint-strike = Kliknite neprijateljsko uzletište na karti
fr-hint-interdiction = Kliknite neprijateljski grad, uzletište ili strateški objekt na karti
fr-hint-cas = Kliknite na karti mjesto s neprijateljskim topovima, bitnicu, Iskander TEL ili lansirni položaj, ili oklopnu kolonu (neprijateljsku kolonu zaustaviti, vlastitoj otvoriti put)
fr-hint-recon = Kliknite neprijateljsko mjesto na karti
fr-hint-anti-ship = Kliknite neprijateljski brod na karti
fr-hint-cap = Kliknite točku koju treba držati na karti
fr-none-picked = Nijedan cilj nije odabran
fr-remove = Ukloni
tk-strike = UDAR TOMAHAWK
    .facts = Naruči krstareće projektile s pratećih brodova skupine nosača zrakoplova na cilj na karti, za materijal
tk-banner = UDAR TOMAHAWK: kliknite cilj na karti
tk-hint = Na karti kliknite poznati neprijateljski položaj SAM, zračnu luku, brod, postrojenje ili bitnicu
tk-missiles = Projektili
tk-cost = { $cost } materijala · pogodak oko { $mins } min nakon zapovijedi
tk-order = NARUČI
fr-open = Vaši otvoreni FRAG-ovi: { $count } od { $max }
fr-targets = Ciljevi: { $count }
fr-frag = FRAG
    .facts = Stavite misiju na ploču. Vi, drugi igrači ili UI je mogu letjeti
fr-cancel-frag = OTKAŽI FRAG
