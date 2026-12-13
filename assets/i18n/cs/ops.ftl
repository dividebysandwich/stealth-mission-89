# Obrazovka operací kampaně (src/campaign/ops.rs).

ops-thunderstorms = BOUŘKY
ops-wx-short = WX { $now }, { $next } V { $at }
ops-wx-line = { $weather } Změna na { $next } v { $at }.
ops-clock = DEN { $day }  { $time }
ops-landed-at = PŘISTÁNO: { $base }
ops-ground-crew = Pozemní personál je připraven
ops-rearm = PŘEZBROJIT A DOTANKOVAT
ops-end-sortie = UKONČIT BOJOVÝ LET
ops-on-server = NA { $server }
ops-serving = HOSTUJE
ops-tab-missions = MISE
ops-tab-map = VÁLEČNÁ MAPA
ops-tab-flights = LETY
ops-tab-air-defence = PROTIVZDUŠNÁ OBRANA
ops-tab-forces = SÍLY
ops-tab-players = HRÁČI
ops-tab-debrief = DEBRIEFING
ops-tab-log = DENÍK
ops-tab-chat = CHAT
ops-top-campaign = KAMPAŇ
ops-view-war = VÁLKA
ops-view-ground = POZEMNÍ
ops-view-weather = POČASÍ
ops-bar-missions = Mise na tabuli: { $count }
ops-bar-hint = Klikněte na značku cíle nebo MISE pro výběr, na jednotku pro živý pohled
ops-filter-all = VŠE
ops-filter-attack = ÚTOK
ops-filter-support = PODPORA
ops-watch = SLEDOVAT
ops-blue = MODŘÍ { $count }
ops-red = ČERVENÍ { $count }
ops-war-over = Válka skončila
ops-running = Válečná simulace běží
ops-save-exit = ULOŽIT A ODEJÍT
ops-disconnect = ODPOJIT
ops-leave-local = ULOŽIT A OPUSTIT KAMPAŇ?
    .text = Válka se zastaví, dokud v ní nepokračujete. Letadla ve vzduchu jsou ztracena; probíhající výsadky začnou znovu ze své základny.
ops-leave-host = ULOŽIT A PŘESTAT HOSTOVAT KAMPAŇ?
    .text = Připojení hráči budou odpojeni a válka se zastaví, dokud v ní nepokračujete. Letadla ve vzduchu jsou ztracena; probíhající výsadky začnou znovu ze své základny.
ops-leave-client = ODPOJIT SE OD SERVERU?
    .text = Kampaň běží dál na serveru; zde se nic neukládá. Váš bojový let končí.
ops-leave-stay = Chcete-li zůstat, vyberte jiné tlačítko vlevo.
ops-unit-destroyed = { $unit } zničen: zpět k operacím

## Mise

ops-section-missions = Mise
ops-threat = HROZBA { $threat }
ops-no-missions = Žádné mise: fronta je klidná
ops-ai-helicopter = Vrtulník řízený AI to provede za { $time }, ledaže to udělá pilot UH-60
ops-defences = Obrana: stanovišť SAM { $sams }, hrozba { $threat }
ops-recon-intel = PRŮZKUMNÉ INFORMACE
ops-order-insertion = NAŘÍDIT VÝSADEK
    .facts = Veďte eskortu, která je kryje, nebo je veďte na UH-60
ops-from = Z
ops-planned-by-group = Plánuje skupina
ops-stores = { $aircraft } - výzbroj: { $stores }
ops-fly-uh60 = LÉTAT NA UH-60
ops-accept = PŘIJMOUT MISI
ops-fly-with-ai = VZLÉTNOUT
ops-take-control = PŘEVZÍT ŘÍZENÍ
    .facts = Leť dál jedním z letounů UI z místa, kde je
ops-join-gunner = PŘIDAT SE JAKO STŘELEC
    .facts = Usedni ke konzoli střelce tohoto letounu: naváděj zaměřovací kontejner a pal z bočních kanónů, zatímco jeho pilot letí
    .ai = Usedni ke konzoli střelce tohoto letounu: UI krouží kolem bodu, který držíš zaměřovacím kontejnerem
ops-planning = PLÁNUJE: { $pilots }
ops-flying = LETÍ: { $pilots }
ops-package = PACKAGE s { $kinds }: splňte zde dva druhy do { $mins } min, +{ $bonus } bodů za každý
ops-sead-on-way = SEAD řízený AI je na cestě
ops-request-sead = VYŽÁDAT SEAD ŘÍZENÝ AI ({ $cost } materiálu, letadel: { $aircraft })
    .facts = Přátelské úderné letouny zaútočí před vámi na stanoviště SAM tohoto místa
    .disabled = Nedostatek materiálu nebo letadel na zemi (viz SÍLY)

## Pravidla, materiál, síly

ops-rule-damage = realistické poškození
ops-rule-guidance = realistické navádění
ops-rule-no-crashes = bez havárií
ops-rule-time = nepřetržitý čas
ops-rule-friendly-fire = palba do vlastních
ops-rule-airframe-losses = ztráty stojí zdroje
ops-rule-no-ai-missions = bez spojeneckých misí UI
ops-rule-classic = klasické
ops-materiel = MATERIÁL
ops-materiel-blue = MODŘÍ { $materiel } (+{ $income }/h)
ops-materiel-red = ČERVENÍ { $materiel } (+{ $income }/h)
ops-crew-tempo = TEMPO NEPŘÍTELE ×{ $pace }
ops-due = T-{ $mins } min
ops-due-now = NYNÍ
ops-front-blue = FRONTA: MODŘÍ POSTUPUJÍ
ops-front-red = FRONTA: ČERVENÍ POSTUPUJÍ
ops-front-even = FRONTA: DRŽÍ
ops-operation = Dobytí { $place }:
ops-friendly = PŘÁTELÉ
ops-enemy = NEPŘÍTEL
ops-section-forces = Síly
ops-places-held = Držená místa
ops-materiel-row = Materiál
ops-income = Příjem za hodinu
ops-income-from = z
ops-income-sources = { $base } + { $places } míst x { $per_place } + { $cities } měst x { $per_city }
ops-fighters-ground = Stíhačky na zemi
ops-helicopters-ground = Vrtulníky na zemi
ops-in-air = Ve vzduchu
ops-in-air-value = stíhaček { $fighters }, úderných { $strike }, vrtulníků { $helicopters }
ops-since-start = Od začátku
ops-earned = získáno
ops-repairs = opravy
ops-operations = bojové lety, nálety, výsadky
ops-new-aircraft = nová letadla
ops-lost = ztraceno (města, piloti)
ops-section-how = Jak to funguje
ops-how =
    Každá strana získává každou hodinu materiál: základní částku, víc za každé držené místo a za každé neporušené město mezi nimi. Bombardujte nepřátelská města (IZOLACE), abyste snížili jeho příjem.
    AI platí za vše, co dělá: opravy, každý stíhací let, nálety i vlastní výsadky. Při nedostatku materiálu zůstanou jeho škody neopravené a letadla na zemi.
    AI létá jen na letadlech, která má; sestřelená jsou pryč, přistálá zase létají. Každou hodinu každá strana nakupuje nová, dokud vydrží materiál.
    Vám nikdy nic nechybí: vaše letadla, vaše základny (bombardované či ne) a vrtulníky vašich vlastních rozkazů k výsadku jsou vždy k dispozici.
ops-how-repairs = Každá strana opravuje najednou jen několik stanovišť (víc s více nepoškozenými městy), nejdřív ta nejblíž frontě, a stanoviště zničené znovu brzy po opravě trvá pokaždé déle.
ops-how-airframes = Ztráty stojí zdroje: každý letoun, který pilot ztratí, je o jednu stíhačku nebo vrtulník méně pro spřátelenou AI.
ops-section-prices = Ceny
ops-price-airfield = Oprava letiště
ops-price-sam = Oprava stanoviště SAM
ops-price-city = Obnova města
ops-price-ship = Oprava lodi
ops-price-gun = Kanón nebo četa MANPADS
ops-price-sortie = Stíhací let
ops-price-raid = Nálet
ops-price-insertion = Výsadek řízený AI
ops-price-fighter = Nová stíhačka
ops-price-helicopter = Nový vrtulník
ops-price-city-lost = Město zničeno (ztráta)
ops-price-captured = Pilot zajat (ztráta)

## Válečná mapa

ops-click-to-watch = { $unit } - kliknutím sledujte
ops-section-legend = Legenda
ops-legend-friendly-airfield = Přátelské letiště
ops-legend-enemy-airfield = Nepřátelské letiště
ops-legend-city = Přátelské / nepřátelské město
ops-legend-airfield = Vlastní / nepřátelské letiště
ops-legend-insertion = Trasa výsadku
ops-legend-missions = Mise na tabuli
ops-legend-defence-reach = Stanoviště PVO a dosah
ops-watch-hint = Kliknutím na jednotku ji sledujte živě
ops-map-hint = Kolečko: zoom, tažení: posun
ops-patriot = Baterie Patriot
ops-nasams = Baterie NASAMS
ops-manned-by = Obsluhuje { $pilot }
ops-manned-by-other = Obsluhuje jiný hráč
ops-control = OVLÁDAT
    .facts = Převzít její konzoli

## Debriefing, konec, deník, chat

ops-no-sortie = Zatím žádný bojový let
ops-section-sortie = Bojový let
ops-achieved = CÍL SPLNĚN
ops-not-achieved = CÍL NESPLNĚN
ops-waiting-raid = ČEKÁ SE NA NÁLET
ops-waiting-insertion = ČEKÁ SE NA VÝSADEK
ops-flight-time = Doba letu { $mins } min
ops-kills = Sestřely: { $air } letadel, { $ground } na zemi
ops-kill-near = { $what } - { $place }
ops-kill-weapon = { $what } - { $place } ({ $weapon }, { $km } km)
ops-crew = Posádka: { $names }
ops-points = Bodů: { $points }
ops-points-bonus = Bodů: { $points } (bonus za package +{ $bonus })
ops-campaign-points = { $rank } - bodů kampaně: { $points }
ops-campaign-record = Kampaň: bojových letů { $sorties }, splněných cílů { $won }
ops-section-meanwhile = Mezitím
ops-section-effects = Tvůj vliv na válku
ops-victory = VÍTĚZSTVÍ
    .text = Nepřítel už nedrží žádné letiště: operační prostor je náš.
ops-defeat = PORÁŽKA
    .text = Nezbylo žádné přátelské letiště: operační prostor je ztracen.
ops-end-day = Den { $day }. Přátelská místa { $friendly }, nepřátelská místa { $enemy }.
ops-next-campaign = DALŠÍ KAMPAŇ ZAČNE ZA { $time }
ops-next-campaign-now = DALŠÍ KAMPAŇ ZAČÍNÁ
ops-next-from-menu = Další kampaň spusťte z hlavní nabídky.
ops-section-log = Deník kampaně
ops-section-chat = Chat
ops-no-messages = Zatím žádné zprávy
ops-message = Zpráva
    .hint = Napište zprávu, Enter odešle
ops-send = ODESLAT

## Briefing

ops-briefing = BRIEFING MISE
ops-briefing-line = Z { $base } - { $km } km k cíli - { $aircraft } - výzbroj: { $stores }
brief-choose-aircraft = VYBERTE LETOUN
brief-aircraft-for = Letouny v { $base } pro { $kind }
brief-next = DALŠÍ: { $step }
brief-from = { $aircraft } z { $base }, { $km } km k cíli
ops-route-locked = Trasa zamčena: letí { $pilots }
ops-route-threats = TRASA A HROZBY
ops-take-off = VZLETNOUT
ops-radars-shown = Zobrazené radary: odhalené přátelskými letadly, dosud stojící

## Hráči

ops-section-players = Hráči
ops-col-name = JMÉNO
ops-col-status = STAV
ops-col-sorties = BOJ. LETY
ops-col-points = BODY
ops-col-pilot = PILOT
ops-col-objectives = CÍLE
ops-col-kills = SESTŘELY VZD./ZEM
ops-col-medal = NEJLEPŠÍ MEDAILE
ops-you = (vy)
ops-host = HOSTITEL
ops-status-planning = Plánuje: { $title }
ops-status-board = U nástěnky misí
ops-status-flying = Letí: { $title } - { $aircraft }
ops-status-reconnecting = Spojení ztraceno - letadlo drženo { $seconds } s
ops-status-gunner = Střelec u pilota { $pilot }: { $title } - { $aircraft }
ops-flown = { $flown } (splněno: { $won })
ops-section-leaderboard = Žebříček
ops-alone = Létáte sami. Chcete-li létat společně, hostujte tuto kampaň z MULTIPLAYER v hlavní nabídce.
ops-rules = Pravidla této kampaně (zachovaná od jejího začátku): { $rules }
ops-no-sorties = Zatím žádné bojové lety
ops-ai-load = Vrtulník s AI převezme náklad za { $time }, pokud to neudělá pilot UH-60
ops-ai-takes-off = Start za { $time }
ops-ai-aircraft = UI { $aircraft }
ops-cargo-in = Náklad { $delivered } z { $loads } doručen - heliport čeká ještě { $time } h
ops-rule-classic-terrain = klasický terén
ops-rule-classic-ai-flight = klasický let AI
ops-layers-hint = VRSTVY (vpravo nahoře): co mapa zobrazuje
ops-map-tab = MAPA
ops-on-radio = V RÁDIU
ops-mute = ZTLUMIT
    .facts = Slyšet (nebo ne) tohoto hráče v rádiu
ops-unmute = SLYŠET

## Flights

ops-section-flights = Vlastní lety
ops-no-flights = Žádné vlastní letouny ve vzduchu ani čekající na vzlet
ops-flight-pilot = Pilot:
ops-flight-gunner = Střelec:
ops-seat-ai = UI
ops-seat-free = volné
ops-flight-airborne = Ve vzduchu
ops-flight-on-ground = Na zemi
ops-flight-starting = Spouštění
ops-wind-rising = Vítr zesiluje na zhruba { $kt } kt.
ops-filter-frags = FRAGY
ops-fragged-by = FRAG: { $pilot }
fr-frag-mission = MISE FRAG
    .facts = Vytvořte vlastní misi: zvolte druh mise a cíl na mapě
fr-title = MISE FRAG
fr-banner = FRAG { $kind }: klikněte na cíl na mapě
fr-hint-sead = Klikněte na mapě na 1 až { $max } známých nepřátelských stanovišť SAM nebo radarů, všechna do 30 km od prvního
fr-hint-strike = Klikněte na nepřátelské letiště na mapě
fr-hint-interdiction = Klikněte na mapě na nepřátelské město, letiště nebo strategické zařízení
fr-hint-cas = Klikněte na mapě na místo s nepřátelskými děly, baterii, odpalovací zařízení TEL nebo stanoviště Iskander, nebo na obrněnou kolonu (nepřátelskou kolonu zastavit, vlastní uvolnit cestu)
fr-hint-recon = Klikněte na nepřátelské místo na mapě
fr-hint-anti-ship = Klikněte na nepřátelskou loď na mapě
fr-hint-cap = Klikněte na mapě na bod, který se má držet
fr-none-picked = Žádný cíl nezvolen
fr-remove = Odebrat
tk-strike = ÚDER TOMAHAWK
    .facts = Objednat střely s plochou dráhou letu z doprovodných lodí svazu letadlové lodi na cíl na mapě, za materiál
tk-banner = ÚDER TOMAHAWK: klikněte na cíl na mapě
tk-hint = Klikněte na mapě na známé nepřátelské postavení SAM, letiště, loď, zařízení nebo baterii
tk-missiles = Střely
tk-cost = { $cost } materiálu · dopad asi { $mins } min po rozkazu
tk-order = OBJEDNAT
fr-open = Vaše otevřené FRAGy: { $count } z { $max }
fr-targets = Cíle: { $count }
fr-frag = FRAG
    .facts = Dát misi na tabuli. Vy, další hráči nebo AI ji mohou letět
fr-cancel-frag = ZRUŠIT FRAG
