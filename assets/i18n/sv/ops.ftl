# Kampanjens Ops-skärm (src/campaign/ops.rs).

ops-thunderstorms = ÅSKVÄDER
ops-wx-short = VÄDER { $now }, { $next } KL { $at }
ops-wx-line = { $weather } Övergår till { $next } kl { $at }.
ops-clock = DAG { $day }  { $time }
ops-landed-at = LANDAD VID { $base }
ops-ground-crew = Marktjänsten är redo
ops-rearm = BEVÄPNA OM & TANKA
ops-end-sortie = AVSLUTA FLYGNING
ops-on-server = PÅ { $server }
ops-serving = VÄRD
ops-tab-missions = UPPDRAG
ops-tab-map = KRIGSKARTA
ops-tab-flights = FLYGNINGAR
ops-tab-air-defence = LUFTVÄRN
ops-tab-forces = STYRKOR
ops-tab-players = SPELARE
ops-tab-debrief = DEBRIEF
ops-tab-log = LOGG
ops-tab-chat = CHATT
ops-top-campaign = KAMPANJ
ops-view-war = KRIG
ops-view-ground = MARK
ops-view-weather = VÄDER
ops-bar-missions = Uppdrag på tavlan: { $count }
ops-bar-hint = Klicka på en målmarkering eller UPPDRAG för att välja, på en enhet för att se den live
ops-filter-all = ALLA
ops-filter-attack = ANFALL
ops-filter-support = STÖD
ops-watch = TITTA
ops-blue = BLÅ { $count }
ops-red = RÖD { $count }
ops-war-over = Kriget är över
ops-running = Krigssimuleringen pågår
ops-save-exit = SPARA & AVSLUTA
ops-disconnect = KOPPLA FRÅN
ops-leave-local = SPARA OCH LÄMNA KAMPANJEN?
    .text = Kriget står stilla tills du fortsätter det. Flygplan i luften går förlorade; insättningar som pågår börjar om från sin bas.
ops-leave-host = SPARA OCH SLUTA VARA VÄRD FÖR KAMPANJEN?
    .text = Spelarna som gått med kopplas från och kriget står stilla tills du fortsätter det. Flygplan i luften går förlorade; insättningar som pågår börjar om från sin bas.
ops-leave-client = KOPPLA FRÅN SERVERN?
    .text = Kampanjen fortsätter på servern; ingenting sparas här. Din flygning avslutas.
ops-leave-stay = Välj en annan knapp till vänster för att stanna.
ops-unit-destroyed = { $unit } förstörd: tillbaka till operationerna

## Uppdrag

ops-section-missions = Uppdrag
ops-threat = HOT { $threat }
ops-no-missions = Inga uppdrag: fronten är lugn
ops-ai-helicopter = En AI-helikopter tar uppdraget om { $time } om inte en UH-60-pilot gör det
ops-defences = Försvar: { $sams } SAM-ställningar, hot { $threat }
ops-recon-intel = SPANINGSINFO
ops-order-insertion = BEORDRA INSÄTTNING
    .facts = Flyg eskorten för att skydda dem, eller led in dem med UH-60
ops-from = Från
ops-planned-by-group = Planerad av gruppen
ops-stores = { $aircraft } - last: { $stores }
ops-fly-uh60 = FLYG UH-60
ops-accept = ANTA UPPDRAG
ops-fly-with-ai = STARTA
ops-take-control = TA ÖVER
    .facts = Flyg ett av AI-rotens flygplan vidare där det är
ops-join-gunner = GÅ MED SOM SKYTT
    .facts = Sätt dig vid skyttens konsol i detta flygplan: rikta målkapseln och skjut med sidokanonerna medan piloten flyger
    .ai = Sätt dig vid skyttens konsol i detta flygplan: AI:n flyger i en bana runt punkten du håller med målkapseln
ops-planning = PLANERAR: { $pilots }
ops-flying = FLYGER: { $pilots }
ops-package = PACKAGE med { $kinds }: uppnå två typer här inom { $mins } min, +{ $bonus } poäng var
ops-sead-on-way = AI-SEAD är på väg
ops-request-sead = BEGÄR AI-SEAD ({ $cost } materiel, { $aircraft } flygplan)
    .facts = Egna attackflygplan går mot en SAM-ställning på platsen före dig
    .disabled = Inte tillräckligt med materiel eller flygplan på marken (se STYRKOR)

## Regler, materiel, styrkor

ops-rule-damage = realistiska skador
ops-rule-guidance = realistisk målsökning
ops-rule-no-crashes = inga haverier
ops-rule-time = kontinuerlig tid
ops-rule-friendly-fire = vådabeskjutning
ops-rule-airframe-losses = förluster kostar resurser
ops-rule-no-ai-missions = inga egna AI-uppdrag
ops-rule-classic = klassiskt
ops-materiel = MATERIEL
ops-materiel-blue = BLÅ { $materiel } (+{ $income }/h)
ops-materiel-red = RÖD { $materiel } (+{ $income }/h)
ops-crew-tempo = FIENDENS TEMPO ×{ $pace }
ops-due = T-{ $mins } min
ops-due-now = NU
ops-front-blue = FRONT: BLÅ VINNER MARK
ops-front-red = FRONT: RÖD VINNER MARK
ops-front-even = FRONT: HÅLLER
ops-operation = Intagande av { $place }:
ops-friendly = EGNA
ops-enemy = FIENDE
ops-section-forces = Styrkor
ops-places-held = Hållna platser
ops-materiel-row = Materiel
ops-income = Inkomst per timme
ops-income-from = från
ops-income-sources = { $base } + { $places } platser x { $per_place } + { $cities } städer x { $per_city }
ops-fighters-ground = Jaktplan på marken
ops-helicopters-ground = Helikoptrar på marken
ops-in-air = I luften
ops-in-air-value = { $fighters } jaktplan, { $strike } attackplan, { $helicopters } helikoptrar
ops-since-start = Sedan starten
ops-earned = intjänat
ops-repairs = reparationer
ops-operations = flygningar, anfall, insättningar
ops-new-aircraft = nya flygplan
ops-lost = förlorat (städer, piloter)
ops-section-how = Så fungerar det
ops-how =
    Varje sida tjänar materiel varje timme: ett grundbelopp, mer för varje plats den håller och för varje obruten stad bland dem. Bomba fiendens städer (INTERDIKTION) för att minska dess inkomst.
    AI:n betalar för allt den gör: reparationer, varje jaktflygning, anfall och egna insättningar. Har den ont om materiel förblir skadorna oreparerade och flygplanen stannar hemma.
    AI:n flyger bara de flygplan den har; nedskjutna är de borta, landade flyger de igen. Varje timme köper varje sida nya så länge materielen räcker.
    Du får aldrig ont om något: dina flygplan, dina baser (bombade eller inte) och helikoptrarna i dina egna insättningsordrar finns alltid.
ops-how-repairs = Varje sida reparerar bara några få ställningar åt gången (fler med fler intakta städer), närmast fronten först, och en ställning som förstörs igen strax efter reparationen tar längre tid varje gång.
ops-how-airframes = Förluster kostar resurser: varje flygplan en pilot förlorar är ett jaktplan eller en helikopter mindre för den egna AI:n.
ops-section-prices = Priser
ops-price-airfield = Reparation av flygfält
ops-price-sam = Reparation av SAM-ställning
ops-price-city = Stad återuppbyggd
ops-price-ship = Reparation av fartyg
ops-price-gun = Kanon eller MANPADS-grupp
ops-price-sortie = Jaktflygning
ops-price-raid = Anfall
ops-price-insertion = AI-insättning
ops-price-fighter = Nytt jaktplan
ops-price-helicopter = Ny helikopter
ops-price-city-lost = Stad förstörd (förlust)
ops-price-captured = Pilot tillfångatagen (förlust)

## Krigskartan

ops-click-to-watch = { $unit } - klicka för att titta
ops-section-legend = Teckenförklaring
ops-legend-friendly-airfield = Eget flygfält
ops-legend-enemy-airfield = Fientligt flygfält
ops-legend-city = Egen / fientlig stad
ops-legend-airfield = Eget / fientligt flygfält
ops-legend-insertion = Insättningsrutt
ops-legend-missions = Uppdrag på tavlan
ops-legend-defence-reach = Luftvärnsplatser och räckvidd
ops-watch-hint = Klicka på en enhet för att följa den live
ops-map-hint = Hjul: zoom, dra: panorera
ops-patriot = Patriot-batteri
ops-nasams = NASAMS-batteri
ops-manned-by = Bemannad av { $pilot }
ops-manned-by-other = Bemannad av en annan spelare
ops-control = STYR
    .facts = Ta över dess konsol

## Debrief, slut, logg, chatt

ops-no-sortie = Ingen flygning ännu
ops-section-sortie = Flygning
ops-achieved = MÅLET UPPNÅTT
ops-not-achieved = MÅLET EJ UPPNÅTT
ops-waiting-raid = VÄNTAR PÅ ANFALLET
ops-waiting-insertion = VÄNTAR PÅ INSÄTTNINGEN
ops-flight-time = Flygtid { $mins } min
ops-kills = Nedskjutningar: { $air } flygplan, { $ground } på marken
ops-kill-near = { $what } - { $place }
ops-kill-weapon = { $what } - { $place } ({ $weapon }, { $km } km)
ops-crew = Besättning: { $names }
ops-points = { $points } poäng
ops-points-bonus = { $points } poäng (package-bonus +{ $bonus })
ops-campaign-points = { $rank } - { $points } kampanjpoäng
ops-campaign-record = Kampanj: { $sorties } flygningar, { $won } mål uppnådda
ops-section-meanwhile = Under tiden
ops-section-effects = Din inverkan på kriget
ops-victory = SEGER
    .text = Fienden håller inte längre något flygfält: operationsområdet är vårt.
ops-defeat = NEDERLAG
    .text = Inget eget flygfält finns kvar: operationsområdet är förlorat.
ops-end-day = Dag { $day }. Egna platser { $friendly }, fientliga platser { $enemy }.
ops-next-campaign = NÄSTA KAMPANJ STARTAR OM { $time }
ops-next-campaign-now = NÄSTA KAMPANJ STARTAR
ops-next-from-menu = Starta nästa kampanj från huvudmenyn.
ops-section-log = Kampanjlogg
ops-section-chat = Chatt
ops-no-messages = Inga meddelanden ännu
ops-message = Meddelande
    .hint = Skriv ett meddelande, Enter skickar
ops-send = SKICKA

## Briefing

ops-briefing = UPPDRAGSBRIEFING
ops-briefing-line = Från { $base } - { $km } km till målet - { $aircraft } - last: { $stores }
brief-choose-aircraft = VÄLJ FLYGPLAN
brief-aircraft-for = Flygplan på { $base } för { $kind }
brief-next = NÄSTA: { $step }
brief-from = { $aircraft } från { $base }, { $km } km till målet
ops-route-locked = Rutten låst: { $pilots } flyger den
ops-route-threats = RUTT & HOT
ops-take-off = STARTA
ops-radars-shown = Visade radarstationer: upptäckta av egna flygplan och fortfarande intakta

## Spelare

ops-section-players = Spelare
ops-col-name = NAMN
ops-col-status = STATUS
ops-col-sorties = FLYGNINGAR
ops-col-points = POÄNG
ops-col-pilot = PILOT
ops-col-objectives = MÅL
ops-col-kills = NEDSKJ. LUFT/MARK
ops-col-medal = BÄSTA MEDALJ
ops-you = (du)
ops-host = VÄRD
ops-status-planning = Planerar { $title }
ops-status-board = Vid uppdragstavlan
ops-status-flying = Flyger { $title } - { $aircraft }
ops-status-reconnecting = Anslutningen bruten - flygplanet hålls { $seconds } s
ops-status-gunner = Skytt hos { $pilot }: { $title } - { $aircraft }
ops-flown = { $flown } ({ $won } uppnådda)
ops-section-leaderboard = Resultattavla
ops-alone = Du flyger ensam. För att flyga tillsammans, bli värd för kampanjen via FLERSPELARE i huvudmenyn.
ops-rules = Den här kampanjens regler (behålls från starten): { $rules }
ops-no-sorties = Inga flygningar ännu
ops-ai-load = En AI-helikopter tar en last om { $time } om ingen UH-60-pilot gör det
ops-ai-takes-off = Start om { $time }
ops-ai-aircraft = AI { $aircraft }
ops-cargo-in = Last { $delivered } av { $loads } framme - helikopterplattan väntar { $time } h till
ops-rule-classic-terrain = klassisk terräng
ops-rule-classic-ai-flight = klassisk AI-flygning
ops-layers-hint = LAGER (uppe till höger): vad kartan visar
ops-map-tab = KARTA
ops-on-radio = I RADION
ops-mute = TYSTA
    .facts = Höra (eller inte) den här spelaren i radion
ops-unmute = HÖR

## Flights

ops-section-flights = Egna flygningar
ops-no-flights = Inga egna flygplan i luften eller som väntar på att lyfta
ops-flight-pilot = Pilot:
ops-flight-gunner = Skytt:
ops-seat-ai = AI
ops-seat-free = ledig
ops-flight-airborne = I luften
ops-flight-on-ground = På marken
ops-flight-starting = Startar
ops-wind-rising = Tilltagande vind till omkring { $kt } kt.
ops-filter-frags = FRAG
ops-fragged-by = FRAG av { $pilot }
fr-frag-mission = FRAG-UPPDRAG
    .facts = Skapa ett eget uppdrag: välj typ av uppdrag och målet på kartan
fr-title = FRAG-UPPDRAG
fr-banner = FRAG { $kind }: klicka på målet på kartan
fr-hint-sead = Klicka på 1 till { $max } kända fientliga SAM-platser eller radarer på kartan, alla inom 30 km från den första
fr-hint-strike = Klicka på ett fientligt flygfält på kartan
fr-hint-interdiction = Klicka på en fientlig stad, ett flygfält eller en strategisk anläggning på kartan
fr-hint-cas = Klicka på en ort med fientligt luftvärn, ett batteri, en Iskander-TEL eller -avfyrningsplats eller en pansarkolonn på kartan (en fientlig kolonn att stoppa, en egen att bana väg för)
fr-hint-recon = Klicka på en fientlig ort på kartan
fr-hint-anti-ship = Klicka på ett fientligt fartyg på kartan
fr-hint-cap = Klicka på punkten att hålla på kartan
fr-none-picked = Inget mål valt
fr-remove = Ta bort
tk-strike = TOMAHAWK-ANFALL
    .facts = Beställ kryssningsrobotar från hangarfartygsgruppens eskortfartyg mot ett mål på kartan, mot materiel
tk-banner = TOMAHAWK-ANFALL: klicka på målet på kartan
tk-hint = Klicka på en känd fientlig luftvärnsställning, ett flygfält, ett fartyg, en anläggning eller ett batteri på kartan
tk-missiles = Robotar
tk-cost = { $cost } materiel · nedslag cirka { $mins } min efter ordern
tk-order = BESTÄLL
fr-open = Dina öppna FRAG: { $count } av { $max }
fr-targets = Mål: { $count }
fr-frag = FRAG
    .facts = Sätt uppdraget på tavlan. Du, andra spelare eller AI:n kan flyga det
fr-cancel-frag = AVBRYT FRAG
