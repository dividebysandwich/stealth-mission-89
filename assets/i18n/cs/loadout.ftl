# Editor výzbroje (src/loadout.rs). Názvy zbraní jsou skutečné, nepřekládají se.

loadout-none = Žádná
loadout-briefed = BRIEFING
    .facts = Výzbroj, se kterou byla mise zadána v briefingu
loadout-own = Vaše vlastní výzbroj: objeví se znovu v dalších misích tohoto druhu s tímto letounem. { loadout-briefed } vrátí výzbroj mise.
loadout-clear = VYPRÁZDNIT
    .facts = Všechny závěsníky prázdné
loadout-sync = SLADIT ROJ
    .facts = Ostatní na této misi, kteří jsou ještě na briefingu, dostanou tento letoun a tuto výzbroj
loadout-synced = Letoun a výzbroj od { $name }, plánovače mise
loadout-done = HOTOVO
loadout-no-hardpoints = Žádné závěsníky
loadout-no-stores = Tento letoun nenese žádnou výzbroj
loadout-fantasy = Na skutečném letounu neexistuje
loadout-empty = Prázdné
loadout-out-of-stock = Pro tuto misi nejsou na skladě
loadout-mirror = Stejně na obou stranách
    .facts = Naloží také: { $station }
loadout-stores = Výzbroj
loadout-stations = Závěsníky
loadout-click-drawing = Nebo klikněte na závěsník na nákresu
loadout-needs-equipment = Mise vyžaduje kameru nebo zvláštní vybavení

## K čemu která zbraň slouží (typy zbraní 0 až 20)

# AIM-9M Sidewinder
weapon-role-0 = Vzduch-vzduch, infračervené navádění, krátký dosah
# AIM-120A AMRAAM
weapon-role-1 = Vzduch-vzduch, radarové navádění, střední dosah
# AGM-88A HARM
weapon-role-2 = Protiradiolokační střela: radary a stanoviště SAM
# Penguin 3 ASM
weapon-role-3 = Protilodní střela
# AGM-84A Harpoon
weapon-role-4 = Protilodní střela dlouhého dosahu
# AGM-65 Maverick
weapon-role-5 = Střela naváděná televizí: vozidla, bunkry, budovy
# GBU-12 Paveway
weapon-role-6 = Laserem naváděná puma: odolné cíle
# Mk 20 Rockeye
weapon-role-7 = Kazetová puma: měkké a plošné cíle
# Durandal
weapon-role-8 = Puma k ničení přistávacích drah
# Mk 82 LDGP
weapon-role-9 = Volně padající puma 500 lb
# Mk 82 Snakeye
weapon-role-10 = Brzděná puma 500 lb pro nízké odhozy
# Mk 20 Rockeye II
weapon-role-11 = Kazetová puma: obrněné a plošné cíle
# Mk 122 Fireye
weapon-role-12 = Zápalná puma
# CBU-72 FAE
weapon-role-13 = Termobarická puma: plošné cíle
# Mk 35 incendiary
weapon-role-14 = Zápalná kazetová puma
# ISCB-1 mines
weapon-role-15 = Miny k blokování prostoru
# IR/optical camera
weapon-role-16 = Průzkumné snímky cíle
# 1900 lb fuel tank
weapon-role-17 = Další palivo, po odhození se přečerpá
# Special cargo
weapon-role-18 = Zásoby nebo náklad pro misi
# 20 mm cannon
weapon-role-19 = Kanón (není součástí výzbroje)
# AGM-114 Hellfire
weapon-role-20 = Laserem naváděná protitanková střela: letí tam, kam se dívá zaměřovací kontejner

## Jak se která zbraň používá (dosahy v km podle HUD, výšky ve stopách)

employment-0 = Dosah: 1-12 km, při čelním útoku dále
employment-1 = Dosah: 1-38 km, při čelním útoku dále
employment-2 =
    Dosah: 9-50 km
    Odpal: 5 000-20 000 ft
employment-3 =
    Dosah: 6-14 km (klasické navádění: 13-14 km)
    Odpal: 100-500 ft
employment-4 =
    Dosah: 6-41 km
    Odpal: 2 000-5 000 ft
employment-5 =
    Dosah: 5-10 km
    Odpal: 2 000-5 000 ft
employment-6 =
    Dosah: od 1,5 km do 2,5násobku výšky, LOCK stálý (14 km z 15 000 ft, 18 km z 25 000 ft)
    Odhoz: 15 000-25 000 ft
employment-8 =
    Dosah: 0,9-1,3 km před dráhou
    Odhoz: 200-500 ft
employment-9 =
    Dosah: 5-11 km před cílem
    Odhoz: 3 000-20 000 ft
employment-12 =
    Dosah: 0,9-2,2 km před cílem
    Odhoz: 100-500 ft
employment-16 = Dosah: snímky z 2-8 km (čím více protivníků, tím blíže), příď na cíl
employment-18 = Dosah: odhoďte na pokyn "Drop supplies now", do 4 km od zóny odhozu
employment-20 =
    Dosah: 4-8 km
    Odpal: 2 000-3 000 ft
employment-guided-cluster =
    Dosah: od 1,5 km do 2,5násobku výšky, LOCK stálý (3,7 km z 3 000 ft, 6 km z 5 000 ft)
    Odhoz: 3 000-5 000 ft
employment-medium-retarded =
    Dosah: 1,1-1,6 km před cílem
    Odhoz: 300-1 000 ft
employment-low-retarded =
    Dosah: 0,9-1,3 km před cílem
    Odhoz: 200-500 ft

## Závěsníky

hardpoint-left-bay = Levá šachta
hardpoint-right-bay = Pravá šachta
hardpoint-left-wing-bay = Levá křídlová šachta
hardpoint-right-wing-bay = Pravá křídlová šachta
hardpoint-station-1-left-wingtip = Stanice 1, levý konec křídla
hardpoint-station-2-left-outer-wing = Stanice 2, levé vnější křídlo
hardpoint-station-3-left-wing = Stanice 3, levé křídlo
hardpoint-station-4-left-inner-wing = Stanice 4, levé vnitřní křídlo
hardpoint-station-5-centreline = Stanice 5, osa trupu
hardpoint-station-6-right-inner-wing = Stanice 6, pravé vnitřní křídlo
hardpoint-station-7-right-wing = Stanice 7, pravé křídlo
hardpoint-station-8-right-outer-wing = Stanice 8, pravé vnější křídlo
hardpoint-station-9-right-wingtip = Stanice 9, pravý konec křídla
hardpoint-station-1-left-wingtip-rail = Stanice 1, kolejnice na levém konci křídla
hardpoint-station-2-left-outer-pylon = Stanice 2, levý vnější pylon
hardpoint-station-3-left-inner-pylon = Stanice 3, levý vnitřní pylon
hardpoint-station-4-right-inner-pylon = Stanice 4, pravý vnitřní pylon
hardpoint-station-5-right-outer-pylon = Stanice 5, pravý vnější pylon
hardpoint-station-6-right-wingtip-rail = Stanice 6, kolejnice na pravém konci křídla
hardpoint-tornado-left-wing-rail = Levé křídlo, kolejnice Sidewinder
hardpoint-tornado-left-wing-pylon = Pylon levého křídla
hardpoint-tornado-left-shoulder-forward = Levé rameno, vpředu
hardpoint-tornado-left-shoulder-aft = Levé rameno, vzadu
hardpoint-tornado-right-shoulder-aft = Pravé rameno, vzadu
hardpoint-tornado-right-shoulder-forward = Pravé rameno, vpředu
hardpoint-tornado-right-wing-pylon = Pylon pravého křídla
hardpoint-tornado-right-wing-rail = Pravé křídlo, kolejnice Sidewinder
hardpoint-a10-1-left-outer-wing = Stanice 1, levé vnější křídlo
hardpoint-a10-2-left-wing = Stanice 2, levé křídlo
hardpoint-a10-3-left-wing = Stanice 3, levé křídlo
hardpoint-a10-4-left-centre-wing = Stanice 4, levé střední křídlo
hardpoint-a10-5-left-fuselage = Stanice 5, levá strana trupu
hardpoint-a10-6-centreline = Stanice 6, osa trupu
hardpoint-a10-7-right-fuselage = Stanice 7, pravá strana trupu
hardpoint-a10-8-right-centre-wing = Stanice 8, pravé střední křídlo
hardpoint-a10-9-right-wing = Stanice 9, pravé křídlo
hardpoint-a10-10-right-wing = Stanice 10, pravé křídlo
hardpoint-a10-11-right-outer-wing = Stanice 11, pravé vnější křídlo
hardpoint-av8b-1-left-rail = Stanice 1, levá kolejnice Sidewinder
hardpoint-av8b-3-left-middle-wing = Stanice 3, levé křídlo, střed
hardpoint-av8b-4-left-inboard-wing = Stanice 4, levé křídlo, u trupu
hardpoint-av8b-6-right-inboard-wing = Stanice 6, pravé křídlo, u trupu
hardpoint-av8b-7-right-middle-wing = Stanice 7, pravé křídlo, střed
hardpoint-av8b-9-right-rail = Stanice 9, pravá kolejnice Sidewinder
hardpoint-f22-left-side-bay = Levá boční šachta (Sidewinder)
hardpoint-f22-left-main-bay = Hlavní šachta, levá polovina
hardpoint-f22-right-main-bay = Hlavní šachta, pravá polovina
hardpoint-f22-right-side-bay = Pravá boční šachta (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Stanice 4, levá šachta, vnější
hardpoint-f35c-5-left-inner-bay = Stanice 5, levá šachta, vnitřní (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Stanice 7, pravá šachta, vnitřní (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Stanice 8, pravá šachta, vnější
hardpoint-fa18e-8-right-inner-wing = Stanice 8, pravé vnitřní křídlo
hardpoint-fa18e-10-right-outer-wing = Stanice 10, pravé vnější křídlo
hardpoint-fa18e-11-right-wingtip = Stanice 11, pravý konec křídla
hardpoint-a6-1-left-outer-wing = Stanice 1, levé vnější křídlo
hardpoint-a6-2-left-inner-wing = Stanice 2, levé vnitřní křídlo
hardpoint-a6-4-right-inner-wing = Stanice 4, pravé vnitřní křídlo
hardpoint-a6-5-right-outer-wing = Stanice 5, pravé vnější křídlo
hardpoint-f14-1a-left-shoulder = Stanice 1A, levá ramenní kolejnice
hardpoint-f14-1b-left-glove = Stanice 1B, levý pylon kořene křídla
hardpoint-f14-2-left-nacelle = Stanice 2, levá gondola motoru
hardpoint-f14-3-left-front-tunnel = Stanice 3, přední tunel, levý
hardpoint-f14-4-left-rear-tunnel = Stanice 4, zadní tunel, levý
hardpoint-f14-5-right-rear-tunnel = Stanice 5, zadní tunel, pravý
hardpoint-f14-6-right-front-tunnel = Stanice 6, přední tunel, pravý
hardpoint-f14-7-right-nacelle = Stanice 7, pravá gondola motoru
hardpoint-f14-8b-right-glove = Stanice 8B, pravý pylon kořene křídla
hardpoint-f14-8a-right-shoulder = Stanice 8A, pravá ramenní kolejnice
hardpoint-f111-3a-left-rail = Stanice 3A, levá kolejnice Sidewinder
hardpoint-f111-3-left-outer-wing = Stanice 3, levé vnější křídlo
hardpoint-f111-4-left-inner-wing = Stanice 4, levé vnitřní křídlo
hardpoint-f111-5-right-inner-wing = Stanice 5, pravé vnitřní křídlo
hardpoint-f111-6-right-outer-wing = Stanice 6, pravé vnější křídlo
hardpoint-f111-6a-right-rail = Stanice 6A, pravá kolejnice Sidewinder
hardpoint-f4-1-left-outboard = Stanice 1, levý vnější pylon
hardpoint-f4-2a-left-outer-rail = Stanice 2A, levá vnější kolejnice Sidewinder
hardpoint-f4-2-left-inboard = Stanice 2, levý vnitřní pylon
hardpoint-f4-2b-left-inner-rail = Stanice 2B, levá vnitřní kolejnice Sidewinder
hardpoint-f4-3-left-forward-well = Stanice 3, levé přední lůžko Sparrow
hardpoint-f4-4-left-aft-well = Stanice 4, levé zadní lůžko Sparrow
hardpoint-f4-5-centreline = Stanice 5, osa trupu
hardpoint-f4-6-right-aft-well = Stanice 6, pravé zadní lůžko Sparrow
hardpoint-f4-7-right-forward-well = Stanice 7, pravé přední lůžko Sparrow
hardpoint-f4-8b-right-inner-rail = Stanice 8B, pravá vnitřní kolejnice Sidewinder
hardpoint-f4-8-right-inboard = Stanice 8, pravý vnitřní pylon
hardpoint-f4-8a-right-outer-rail = Stanice 8A, pravá vnější kolejnice Sidewinder
hardpoint-f4-9-right-outboard = Stanice 9, pravý vnější pylon
hardpoint-f15e-2a-left-outer-rail = Stanice 2A, levá vnější raketová kolejnice
hardpoint-f15e-2-left-wing = Stanice 2, levý křídelní pylon
hardpoint-f15e-2b-left-inner-rail = Stanice 2B, levá vnitřní raketová kolejnice
hardpoint-f15e-lcft-outer = Levá konformní nádrž, vnější řada
hardpoint-f15e-lcft-inner = Levá konformní nádrž, vnitřní řada
hardpoint-f15e-3c-left-forward-cft = Stanice 3C, levá konformní nádrž, přední raketa
hardpoint-f15e-4c-left-aft-cft = Stanice 4C, levá konformní nádrž, zadní raketa
hardpoint-f15e-7c-right-aft-cft = Stanice 7C, pravá konformní nádrž, zadní raketa
hardpoint-f15e-6c-right-forward-cft = Stanice 6C, pravá konformní nádrž, přední raketa
hardpoint-f15e-rcft-inner = Pravá konformní nádrž, vnitřní řada
hardpoint-f15e-rcft-outer = Pravá konformní nádrž, vnější řada
hardpoint-f15e-8b-right-inner-rail = Stanice 8B, pravá vnitřní raketová kolejnice
hardpoint-f15e-8-right-wing = Stanice 8, pravý křídelní pylon
hardpoint-f15e-8a-right-outer-rail = Stanice 8A, pravá vnější raketová kolejnice
hardpoint-c5-hold = Nákladový prostor (palety k shozu)
hardpoint-ch47-cabin = Kabina (výsadkáři)
weapon-role-21 = Vzduch-vzduch, infračervené navádění, velmi krátký dosah
employment-21 = Dosah: 1-6 km, větší zepředu
loadout-none-in-stock = (není na skladě)
loadout-empties = Vyprázdní stanici { $stations } po naložení
loadout-empties-two = Vyprázdní stanice { $first } a { $second } po naložení
hardpoint-oh58-left-pylon = Levý závěsník zbraní
hardpoint-oh58-right-pylon = Pravý závěsník zbraní
hardpoint-mh60r-left-outer = Levý vnější závěsník (odpalovací zařízení Hellfire)
hardpoint-mh60r-left-inner = Levý vnitřní závěsník
hardpoint-mh60r-right-inner = Pravý vnitřní závěsník
hardpoint-typhoon-5-left-front-fuselage = Stanice 5, levá strana trupu, vpředu
hardpoint-typhoon-6-left-rear-fuselage = Stanice 6, levá strana trupu, vzadu
hardpoint-typhoon-7-centreline = Stanice 7, osa trupu
hardpoint-typhoon-8-right-rear-fuselage = Stanice 8, pravá strana trupu, vzadu
hardpoint-typhoon-9-right-front-fuselage = Stanice 9, pravá strana trupu, vpředu
hardpoint-typhoon-10-right-inner-wing = Stanice 10, pravé vnitřní křídlo
hardpoint-typhoon-11-right-wing = Stanice 11, pravé křídlo
hardpoint-typhoon-12-right-wing = Stanice 12, pravé křídlo
hardpoint-typhoon-13-right-outer-wing = Stanice 13, pravé vnější křídlo
weapon-role-22 = Kontejner s kulometem: střílí jako kanón, podél přídě
employment-22 = Dosah: do 1,5 km, 500 nábojů v kontejneru
weapon-role-23 = Zbraň se senzorovým zapalovačem: čtyřicet skeetů střílí dolů na vozidla pod ní
employment-23 =
    Naváděná na bod označený zaměřovacím kontejnerem při odhozu
    Odhoz: nad výškou otevření nastavenou na stránce SMS (500-3 000 ft)
weapon-role-24 = Lehké torpédo: padá na padáku, hledá pod vodou a navádí se na ponorku
employment-24 =
    Programuje se na stránce WPN operátora senzorů: kurz, zpoždění aktivace, vzor hledání
    Odhoz: nad vodou, pod 300 ft a 100 kt
weapon-role-25 = Střela proti pozemním cílům z odstupu: doletí k cíli a pilot ji pak navádí podle obrazu z hledače
employment-25 =
    Programuje se na stránce SLAM: cestovní výška, vzdálenost zapnutí hledače, hlavní nebo vedlejší cíl
    Dosah: až 250 km, čtyři ve vzduchu najednou
weapon-role-26 = Klouzavá puma: klouže k určenému bodu; dolet roste s výškou a rychlostí odhozu
employment-26 =
    Míří na bod kontejneru nebo pozemní zaměření, jinak na hlavní cíl
    Dolet: asi 20 km nízko, až 130 km z výšky; protivzdušná obrana ji může sestřelit
weapon-role-27 = Klamný cíl vypouštěný ze vzduchu: vletí do protivzdušné obrany se signaturou letadla a odláká její střely
employment-27 =
    Letí k určenému bodu, pak rovně až 10 minut
    Pro cíle neškodný
weapon-role-28 = Výsadkáři: skupina vojáků k výsadku nad místem, které obsadí
employment-28 =
    Dveřmi C-5 (dvě skupiny) nebo po rampě CH-47 (jedna skupina) nad výsadkovou zónou
    Seskok mezi 500 a 1500 ft nad zemí, pod 150 kt; většina skupiny musí přistát v zóně
weapon-role-29 = Taktický rušicí kontejner: zkrátí rušené radiolokátory na jejich vzdálenost proražení
employment-29 =
    Nastavuje se na stránce JAM: pro každý kontejner radar nebo sektor, zapnuto či vypnuto
    Rušení tě dělá viditelným z větší dálky
weapon-role-30 = Kontejner k napadení letišť: klade kráterové pumičky a protitankové miny na padáčcích v pásu 500 m
employment-30 =
    Zůstává na závěsníku a vyhazuje dvě sekundy; leťte vodorovně a nízko nad cílem
    Z výšky nejvýše 1000 ft nad zemí; tři krátery uzavřou dráhu, miny čekají na vozidla
weapon-role-31 = Neřízené 70mm rakety v kontejneru: po párech nebo v dávkách proti vozidlům a vojákům v otevřeném terénu
employment-31 =
    Miřte raketovým zaměřovačem (CCIP): ukazuje, kam dopadne raketa odpálená teď
    Stiskněte pro pár, podržte pro dávku; nejlépe z mělkého střemhlavého letu do 4 km
weapon-role-32 = Laserem naváděné 70mm rakety: každá míří na laserový bod zaměřovacího kontejneru
employment-32 =
    Namiřte zaměřovací kontejner na cíl a palte ve směru přídě; stočí se k bodu
    Do 6 km; držte kontejner na cíli až do zásahu
weapon-role-33 = Volně padající puma 1000 lb
weapon-role-34 = Volně padající puma 2000 lb
weapon-role-35 = Protiradiolokační střela: radary a stanoviště SAM, na krátkou vzdálenost
employment-35 =
    Dosah: 9-20 km
    Odpal: 3 000-10 000 ft
weapon-role-36 = Neřízené 127mm rakety v kontejneru: po párech nebo v dávkách proti vozidlům a vojákům v otevřeném terénu
employment-36 =
    Miřte raketovým zaměřovačem (CCIP): ukazuje, kam dopadne raketa odpálená teď
    Stiskněte pro pár, podržte pro dávku; nejlépe z mělkého střemhlavého letu do 6 km
weapon-role-37 = Protiradiolokační střela z Sidewinderu: radary a stanoviště SAM, z vrtulníku nebo z malé výšky
employment-37 =
    Dosah: 1-10 km
    Pod 1 000 ft vystoupá a střemhlav zaútočí na radar shora
# AIM-54C Phoenix
weapon-role-38 = Vzduch-vzduch, radarové navádění, dlouhý dosah: až šest cílů najednou
employment-38 =
    Dosah: 2-76 km, při čelním útoku dále
    Radar ji navádí po její stopě; vlastní hlavice od 10 nmi (PH ACT: hned z kolejnice)
# AIM-7M Sparrow
weapon-role-39 = Vzduch-vzduch, poloaktivní radarové navádění, střední dosah
employment-39 =
    Dosah: 1-31 km, při čelním útoku dále
    Držte radarové sledování jediného cíle až do zásahu
# AIM-174B
weapon-role-40 = Vzduch-vzduch, radarové navádění, dlouhý dosah
employment-40 = Dosah: 3-112 km, při čelním útoku dále
# ALARM
weapon-role-41 = Protiradiolokační střela s režimem vyčkávání: radary a stanoviště SAM
employment-41 =
    Dosah: 9-32 km na zaměřený radar
    Jinak vystoupá nad bod, 30 s visí na padáku a střemhlav zaútočí na radar, který se pod ní zapne
# MICA IR
weapon-role-42 = Vzduch-vzduch, infračervené navádění, střední dosah
employment-42 = Dosah: 1-22 km, při čelním útoku dále
# MICA EM
weapon-role-43 = Vzduch-vzduch, radarové navádění, střední dosah
employment-43 = Dosah: 1-36 km, při čelním útoku dále
# AASM Hammer
weapon-role-44 = Klouzavá puma: klouže k určenému bodu; dolet roste s výškou a rychlostí odhozu
employment-44 =
    Míří na bod kontejneru nebo pozemní zaměření, jinak na hlavní cíl
    Dolet: asi 14 km nízko, až 55 km z výšky; protivzdušná obrana ji může sestřelit
# Meteor
weapon-role-45 = Vzduch-vzduch, radarové navádění, dlouhý dosah
employment-45 = Dosah: 1-72 km, při čelním útoku dále
# ASRAAM
weapon-role-46 = Vzduch-vzduch, infračervené navádění, krátký dosah
employment-46 = Dosah: 1-27 km, při čelním útoku dále
loadout-wingmen = WINGMANI
    .facts = 1 až 3 AI wingmani ve stejném letounu se stejnou výzbrojí vzlétnou s vámi v odstupech (nebo se připojí ve vzduchu) a letí ve formaci V; rádiové menu ({ KEY("RadioMenu") }) jim dává rozkazy

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Sběr zpravodajských dat o cíli sledovaném v DLIR
employment-sigint =
    Zvolte SIGINT POD; Enter zapíná a vypíná sběr.
    Otevřete pumovnici a držte průzkumný cíl zachycený v DLIR, v dosahu sběru.
    Maskování, paměť, ztráta sledování, počasí a zavřená dvířka sběr přeruší; postup se u každého cíle uchová.
    Potřebný dosah a doba sběru závisí na obtížnosti; postup ukazuje prostřední MFD.
