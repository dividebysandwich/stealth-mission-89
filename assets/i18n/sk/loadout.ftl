# Editor výzbroje (src/loadout.rs). Názvy zbraní sú skutočné, nepreložené.

loadout-none = Žiadne
loadout-briefed = BRIEFING
    .facts = Výzbroj, s ktorou bola misia zadaná v briefingu
loadout-own = Vaša vlastná výzbroj: objaví sa znova v ďalších misiách tohto druhu s týmto lietadlom. { loadout-briefed } vráti výzbroj misie.
loadout-clear = VYPRÁZDNIŤ
    .facts = Všetky závesníky prázdne
loadout-sync = ZLADIŤ ROJ
    .facts = Ostatní na tejto misii, ktorí sú ešte na brífingu, dostanú toto lietadlo a túto výzbroj
loadout-synced = Lietadlo a výzbroj od { $name }, plánovača misie
loadout-done = HOTOVO
loadout-no-hardpoints = Žiadne závesníky
loadout-no-stores = Toto lietadlo nenesie žiadny náklad
loadout-fantasy = Na skutočnom lietadle neexistuje
loadout-empty = Prázdne
loadout-out-of-stock = Pre túto misiu nič nie je na sklade
loadout-mirror = Rovnako na oboch stranách
    .facts = Naloží aj { $station }
loadout-stores = Náklad
loadout-stations = Závesníky
loadout-click-drawing = Alebo kliknite na závesník na nákrese
loadout-needs-equipment = Misia potrebuje svoju kameru alebo špeciálne vybavenie

## Na čo slúži každá zbraň (typy zbraní 0 až 20)

# AIM-9M Sidewinder
weapon-role-0 = Vzduch-vzduch, infračervené navádzanie, krátky dosah
# AIM-120A AMRAAM
weapon-role-1 = Vzduch-vzduch, radarové navádzanie, stredný dosah
# AGM-88A HARM
weapon-role-2 = Protiradarová raketa: radary a pozície SAM
# Penguin 3 ASM
weapon-role-3 = Protilodná raketa
# AGM-84A Harpoon
weapon-role-4 = Protilodná raketa dlhého dosahu
# AGM-65 Maverick
weapon-role-5 = Raketa navádzaná televíznym obrazom: vozidlá, bunkre, budovy
# GBU-12 Paveway
weapon-role-6 = Laserom navádzaná bomba: spevnené ciele
# Mk 20 Rockeye
weapon-role-7 = Kazetová bomba: nechránené a plošné ciele
# Durandal
weapon-role-8 = Bomba na vytváranie kráterov v dráhe
# Mk 82 LDGP
weapon-role-9 = 500 lb bomba vo voľnom páde
# Mk 82 Snakeye
weapon-role-10 = 500 lb brzdená bomba pre zhadzovanie z malej výšky
# Mk 20 Rockeye II
weapon-role-11 = Kazetová bomba: obrnené a plošné ciele
# Mk 122 Fireye
weapon-role-12 = Zápalná bomba
# CBU-72 FAE
weapon-role-13 = Termobarická nálož: plošné ciele
# Mk 35 incendiary
weapon-role-14 = Zápalná kazetová bomba
# ISCB-1 mines
weapon-role-15 = Míny na zablokovanie priestoru
# IR/optical camera
weapon-role-16 = Prieskumné snímky cieľa
# 1900 lb fuel tank
weapon-role-17 = Prídavné palivo, po odhodení sa prečerpá
# Special cargo
weapon-role-18 = Zásoby alebo náklad pre misiu
# 20 mm cannon
weapon-role-19 = Kanón (nie je to náklad)
# AGM-114 Hellfire
weapon-role-20 = Laserom navádzaná protitanková raketa: letí tam, kam sa pozerá zameriavacia gondola

## Ako sa každá zbraň používa (dosahy v km na HUD, výšky v stopách)

employment-0 = Dosah: 1-12 km, vo vzájomnom čelnom kurze väčší
employment-1 = Dosah: 1-38 km, vo vzájomnom čelnom kurze väčší
employment-2 =
    Dosah: 9-50 km
    Odpálenie: 5 000-20 000 ft
employment-3 =
    Dosah: 6-14 km (klasické navádzanie: 13-14 km)
    Odpálenie: 100-500 ft
employment-4 =
    Dosah: 6-41 km
    Odpálenie: 2 000-5 000 ft
employment-5 =
    Dosah: 5-10 km
    Odpálenie: 2 000-5 000 ft
employment-6 =
    Dosah: 1,5 km až 2,5-násobok výšky, LOCK stabilný (14 km z 15 000 ft, 18 km z 25 000 ft)
    Zhodenie: 15 000-25 000 ft
employment-8 =
    Dosah: 0,9-1,3 km pred dráhou
    Zhodenie: 200-500 ft
employment-9 =
    Dosah: 5-11 km pred cieľom
    Zhodenie: 3 000-20 000 ft
employment-12 =
    Dosah: 0,9-2,2 km pred cieľom
    Zhodenie: 100-500 ft
employment-16 = Dosah: snímky z 2-8 km (čím bližšie, tým viac protivníkov), nos na cieľ
employment-18 = Dosah: zhodiť pri hlásení "Drop supplies now", do 4 km od zhadzovacej zóny
employment-20 =
    Dosah: 4-8 km
    Odpálenie: 2 000-3 000 ft
employment-guided-cluster =
    Dosah: 1,5 km až 2,5-násobok výšky, LOCK stabilný (3,7 km z 3 000 ft, 6 km z 5 000 ft)
    Zhodenie: 3 000-5 000 ft
employment-medium-retarded =
    Dosah: 1,1-1,6 km pred cieľom
    Zhodenie: 300-1 000 ft
employment-low-retarded =
    Dosah: 0,9-1,3 km pred cieľom
    Zhodenie: 200-500 ft

## Závesníky

hardpoint-left-bay = Ľavý zbraňový priestor
hardpoint-right-bay = Pravý zbraňový priestor
hardpoint-left-wing-bay = Ľavý zbraňový priestor v krídle
hardpoint-right-wing-bay = Pravý zbraňový priestor v krídle
hardpoint-station-1-left-wingtip = Stanica 1, ľavá koncovka krídla
hardpoint-station-2-left-outer-wing = Stanica 2, ľavé vonkajšie krídlo
hardpoint-station-3-left-wing = Stanica 3, ľavé krídlo
hardpoint-station-4-left-inner-wing = Stanica 4, ľavé vnútorné krídlo
hardpoint-station-5-centreline = Stanica 5, os lietadla
hardpoint-station-6-right-inner-wing = Stanica 6, pravé vnútorné krídlo
hardpoint-station-7-right-wing = Stanica 7, pravé krídlo
hardpoint-station-8-right-outer-wing = Stanica 8, pravé vonkajšie krídlo
hardpoint-station-9-right-wingtip = Stanica 9, pravá koncovka krídla
hardpoint-station-1-left-wingtip-rail = Stanica 1, ľavá koncová lyžina krídla
hardpoint-station-2-left-outer-pylon = Stanica 2, ľavý vonkajší pylón
hardpoint-station-3-left-inner-pylon = Stanica 3, ľavý vnútorný pylón
hardpoint-station-4-right-inner-pylon = Stanica 4, pravý vnútorný pylón
hardpoint-station-5-right-outer-pylon = Stanica 5, pravý vonkajší pylón
hardpoint-station-6-right-wingtip-rail = Stanica 6, pravá koncová lyžina krídla
hardpoint-tornado-left-wing-rail = Ľavé krídlo, lyžina Sidewinder
hardpoint-tornado-left-wing-pylon = Pylón ľavého krídla
hardpoint-tornado-left-shoulder-forward = Ľavé rameno, vpredu
hardpoint-tornado-left-shoulder-aft = Ľavé rameno, vzadu
hardpoint-tornado-right-shoulder-aft = Pravé rameno, vzadu
hardpoint-tornado-right-shoulder-forward = Pravé rameno, vpredu
hardpoint-tornado-right-wing-pylon = Pylón pravého krídla
hardpoint-tornado-right-wing-rail = Pravé krídlo, lyžina Sidewinder
hardpoint-a10-1-left-outer-wing = Stanica 1, ľavé vonkajšie krídlo
hardpoint-a10-2-left-wing = Stanica 2, ľavé krídlo
hardpoint-a10-3-left-wing = Stanica 3, ľavé krídlo
hardpoint-a10-4-left-centre-wing = Stanica 4, stred ľavého krídla
hardpoint-a10-5-left-fuselage = Stanica 5, ľavý trup
hardpoint-a10-6-centreline = Stanica 6, os lietadla
hardpoint-a10-7-right-fuselage = Stanica 7, pravý trup
hardpoint-a10-8-right-centre-wing = Stanica 8, stred pravého krídla
hardpoint-a10-9-right-wing = Stanica 9, pravé krídlo
hardpoint-a10-10-right-wing = Stanica 10, pravé krídlo
hardpoint-a10-11-right-outer-wing = Stanica 11, pravé vonkajšie krídlo
hardpoint-av8b-1-left-rail = Stanica 1, ľavá lyžina Sidewinder
hardpoint-av8b-3-left-middle-wing = Stanica 3, ľavé krídlo, stred
hardpoint-av8b-4-left-inboard-wing = Stanica 4, ľavé krídlo, pri trupe
hardpoint-av8b-6-right-inboard-wing = Stanica 6, pravé krídlo, pri trupe
hardpoint-av8b-7-right-middle-wing = Stanica 7, pravé krídlo, stred
hardpoint-av8b-9-right-rail = Stanica 9, pravá lyžina Sidewinder
hardpoint-f22-left-side-bay = Ľavý bočný zbraňový priestor (Sidewinder)
hardpoint-f22-left-main-bay = Hlavný zbraňový priestor, ľavá polovica
hardpoint-f22-right-main-bay = Hlavný zbraňový priestor, pravá polovica
hardpoint-f22-right-side-bay = Pravý bočný zbraňový priestor (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Stanica 4, ľavý zbraňový priestor, vonkajšia
hardpoint-f35c-5-left-inner-bay = Stanica 5, ľavý zbraňový priestor, vnútorná (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Stanica 7, pravý zbraňový priestor, vnútorná (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Stanica 8, pravý zbraňový priestor, vonkajšia
hardpoint-fa18e-8-right-inner-wing = Stanica 8, pravé vnútorné krídlo
hardpoint-fa18e-10-right-outer-wing = Stanica 10, pravé vonkajšie krídlo
hardpoint-fa18e-11-right-wingtip = Stanica 11, pravá koncovka krídla
hardpoint-a6-1-left-outer-wing = Stanica 1, ľavé vonkajšie krídlo
hardpoint-a6-2-left-inner-wing = Stanica 2, ľavé vnútorné krídlo
hardpoint-a6-4-right-inner-wing = Stanica 4, pravé vnútorné krídlo
hardpoint-a6-5-right-outer-wing = Stanica 5, pravé vonkajšie krídlo
hardpoint-f14-1a-left-shoulder = Stanica 1A, ľavá ramenná koľajnica
hardpoint-f14-1b-left-glove = Stanica 1B, ľavý pylón koreňa krídla
hardpoint-f14-2-left-nacelle = Stanica 2, ľavá gondola motora
hardpoint-f14-3-left-front-tunnel = Stanica 3, predný tunel, vľavo
hardpoint-f14-4-left-rear-tunnel = Stanica 4, zadný tunel, vľavo
hardpoint-f14-5-right-rear-tunnel = Stanica 5, zadný tunel, vpravo
hardpoint-f14-6-right-front-tunnel = Stanica 6, predný tunel, vpravo
hardpoint-f14-7-right-nacelle = Stanica 7, pravá gondola motora
hardpoint-f14-8b-right-glove = Stanica 8B, pravý pylón koreňa krídla
hardpoint-f14-8a-right-shoulder = Stanica 8A, pravá ramenná koľajnica
hardpoint-f111-3a-left-rail = Stanica 3A, ľavá lyžina Sidewinder
hardpoint-f111-3-left-outer-wing = Stanica 3, ľavé vonkajšie krídlo
hardpoint-f111-4-left-inner-wing = Stanica 4, ľavé vnútorné krídlo
hardpoint-f111-5-right-inner-wing = Stanica 5, pravé vnútorné krídlo
hardpoint-f111-6-right-outer-wing = Stanica 6, pravé vonkajšie krídlo
hardpoint-f111-6a-right-rail = Stanica 6A, pravá lyžina Sidewinder
hardpoint-f4-1-left-outboard = Stanica 1, ľavý vonkajší pylón
hardpoint-f4-2a-left-outer-rail = Stanica 2A, ľavá vonkajšia lyžina Sidewinder
hardpoint-f4-2-left-inboard = Stanica 2, ľavý vnútorný pylón
hardpoint-f4-2b-left-inner-rail = Stanica 2B, ľavá vnútorná lyžina Sidewinder
hardpoint-f4-3-left-forward-well = Stanica 3, ľavé predné lôžko Sparrow
hardpoint-f4-4-left-aft-well = Stanica 4, ľavé zadné lôžko Sparrow
hardpoint-f4-5-centreline = Stanica 5, os lietadla
hardpoint-f4-6-right-aft-well = Stanica 6, pravé zadné lôžko Sparrow
hardpoint-f4-7-right-forward-well = Stanica 7, pravé predné lôžko Sparrow
hardpoint-f4-8b-right-inner-rail = Stanica 8B, pravá vnútorná lyžina Sidewinder
hardpoint-f4-8-right-inboard = Stanica 8, pravý vnútorný pylón
hardpoint-f4-8a-right-outer-rail = Stanica 8A, pravá vonkajšia lyžina Sidewinder
hardpoint-f4-9-right-outboard = Stanica 9, pravý vonkajší pylón
hardpoint-f15e-2a-left-outer-rail = Stanica 2A, ľavá vonkajšia raketová lyžina
hardpoint-f15e-2-left-wing = Stanica 2, ľavý krídlový pylón
hardpoint-f15e-2b-left-inner-rail = Stanica 2B, ľavá vnútorná raketová lyžina
hardpoint-f15e-lcft-outer = Ľavá konformná nádrž, vonkajší rad
hardpoint-f15e-lcft-inner = Ľavá konformná nádrž, vnútorný rad
hardpoint-f15e-3c-left-forward-cft = Stanica 3C, ľavá konformná nádrž, predná raketa
hardpoint-f15e-4c-left-aft-cft = Stanica 4C, ľavá konformná nádrž, zadná raketa
hardpoint-f15e-7c-right-aft-cft = Stanica 7C, pravá konformná nádrž, zadná raketa
hardpoint-f15e-6c-right-forward-cft = Stanica 6C, pravá konformná nádrž, predná raketa
hardpoint-f15e-rcft-inner = Pravá konformná nádrž, vnútorný rad
hardpoint-f15e-rcft-outer = Pravá konformná nádrž, vonkajší rad
hardpoint-f15e-8b-right-inner-rail = Stanica 8B, pravá vnútorná raketová lyžina
hardpoint-f15e-8-right-wing = Stanica 8, pravý krídlový pylón
hardpoint-f15e-8a-right-outer-rail = Stanica 8A, pravá vonkajšia raketová lyžina
hardpoint-c5-hold = Nákladový priestor (palety na zhoz)
hardpoint-ch47-cabin = Kabína (výsadkári)
weapon-role-21 = Vzduch-vzduch, infračervené navádzanie, veľmi krátky dosah
employment-21 = Dosah: 1-6 km, väčší spredu
loadout-none-in-stock = (nie je na sklade)
loadout-empties = Vyprázdni stanicu { $stations } po naložení
loadout-empties-two = Vyprázdni stanice { $first } a { $second } po naložení
hardpoint-oh58-left-pylon = Ľavý závesník zbraní
hardpoint-oh58-right-pylon = Pravý závesník zbraní
hardpoint-mh60r-left-outer = Ľavý vonkajší závesník (odpaľovacie zariadenie Hellfire)
hardpoint-mh60r-left-inner = Ľavý vnútorný závesník
hardpoint-mh60r-right-inner = Pravý vnútorný závesník
hardpoint-typhoon-5-left-front-fuselage = Stanica 5, ľavý trup, vpredu
hardpoint-typhoon-6-left-rear-fuselage = Stanica 6, ľavý trup, vzadu
hardpoint-typhoon-7-centreline = Stanica 7, os lietadla
hardpoint-typhoon-8-right-rear-fuselage = Stanica 8, pravý trup, vzadu
hardpoint-typhoon-9-right-front-fuselage = Stanica 9, pravý trup, vpredu
hardpoint-typhoon-10-right-inner-wing = Stanica 10, pravé vnútorné krídlo
hardpoint-typhoon-11-right-wing = Stanica 11, pravé krídlo
hardpoint-typhoon-12-right-wing = Stanica 12, pravé krídlo
hardpoint-typhoon-13-right-outer-wing = Stanica 13, pravé vonkajšie krídlo
weapon-role-22 = Kontajner s guľometom: strieľa ako kanón, pozdĺž prídi
employment-22 = Dosah: do 1,5 km, 500 nábojov v kontajneri
weapon-role-23 = Zbraň so senzorovým zapaľovačom: štyridsať skeetov strieľa nadol na vozidlá
employment-23 =
    Navádzaná na bod označený zameriavacím kontajnerom pri odhode
    Odhod: nad výškou otvorenia nastavenou na stránke SMS (500-3 000 ft)
weapon-role-24 = Ľahké torpédo: padá na padáku, hľadá pod vodou a navádza sa na ponorku
employment-24 =
    Programuje sa na stránke WPN operátora senzorov: kurz, oneskorenie aktivácie, vzor hľadania
    Zhodenie: nad vodou, pod 300 ft a 100 kt
weapon-role-25 = Strela proti pozemným cieľom z odstupu: doletí k cieľu a pilot ju potom navádza podľa obrazu z hľadača
employment-25 =
    Programuje sa na stránke SLAM: cestovná výška, vzdialenosť zapnutia hľadača, hlavný alebo vedľajší cieľ
    Dosah: až 250 km, štyri vo vzduchu naraz
weapon-role-26 = Kĺzavá bomba: kĺže k určenému bodu; dolet rastie s výškou a rýchlosťou zhodenia
employment-26 =
    Mieri na bod kontajnera alebo pozemné zameranie, inak na hlavný cieľ
    Dolet: asi 20 km nízko, až 130 km z výšky; protivzdušná obrana ju môže zostreliť
weapon-role-27 = Klamný cieľ vypúšťaný zo vzduchu: vletí do protivzdušnej obrany so signatúrou lietadla a odláka jej strely
employment-27 =
    Letí k určenému bodu, potom rovno až 10 minút
    Pre ciele neškodný
weapon-role-28 = Výsadkári: skupina vojakov na výsadok nad miestom, ktoré obsadia
employment-28 =
    Dverami C-5 (dve skupiny) alebo po rampe CH-47 (jedna skupina) nad výsadkovou zónou
    Zoskok medzi 500 a 1500 ft nad zemou, pod 150 kt; väčšina skupiny musí pristáť v zóne
weapon-role-29 = Taktický rušiaci kontajner: skráti rušené rádiolokátory na ich vzdialenosť prerazenia
employment-29 =
    Nastavuje sa na stránke JAM: pre každý kontajner rádiolokátor alebo sektor, zapnuté či vypnuté
    Rušenie ťa robí viditeľným z väčšej diaľky
weapon-role-30 = Kontajner na útok na letiská: kladie kráterové bombičky a protitankové míny na padáčikoch v páse 500 m
employment-30 =
    Zostáva na závesníku a vyhadzuje dve sekundy; leťte vodorovne a nízko nad cieľom
    Z výšky najviac 1000 ft nad zemou; tri krátery uzavrú dráhu, míny čakajú na vozidlá
weapon-role-31 = Neriadené 70 mm rakety v kontajneri: po pároch alebo v dávkach proti vozidlám a vojakom v otvorenom teréne
employment-31 =
    Mierte raketovým zameriavačom (CCIP): ukazuje, kam dopadne raketa odpálená teraz
    Stlačte pre pár, podržte pre dávku; najlepšie z plytkého strmhlavého letu do 4 km
weapon-role-32 = Laserom navádzané 70 mm rakety: každá mieri na laserový bod zameriavacieho kontajnera
employment-32 =
    Namierte zameriavací kontajner na cieľ a strieľajte v smere prídy; stočia sa k bodu
    Do 6 km; držte kontajner na cieli až do zásahu
weapon-role-33 = 1000 lb bomba vo voľnom páde
weapon-role-34 = 2000 lb bomba vo voľnom páde
weapon-role-35 = Protiradarová raketa: radary a pozície SAM, na krátku vzdialenosť
employment-35 =
    Dosah: 9-20 km
    Odpálenie: 3 000-10 000 ft
weapon-role-36 = Neriadené 127 mm rakety v kontajneri: po pároch alebo v dávkach proti vozidlám a vojakom v otvorenom teréne
employment-36 =
    Mierte raketovým zameriavačom (CCIP): ukazuje, kam dopadne raketa odpálená teraz
    Stlačte pre pár, podržte pre dávku; najlepšie z plytkého strmhlavého letu do 6 km
weapon-role-37 = Protiradarová raketa zo Sidewinderu: radary a pozície SAM, z vrtuľníka alebo z malej výšky
employment-37 =
    Dosah: 1-10 km
    Pod 1 000 ft vystúpi a strmhlav zaútočí na radar zhora
# AIM-54C Phoenix
weapon-role-38 = Vzduch-vzduch, radarom navádzaná, veľký dosah: až šesť cieľov naraz
employment-38 =
    Dosah: 2-76 km, vo vzájomnom čelnom kurze väčší
    Radar ju navádza po jej stope; vlastná hlavica od 10 nmi (PH ACT: hneď z koľajnice)
# AIM-7M Sparrow
weapon-role-39 = Vzduch-vzduch, poloaktívne radarové navádzanie, stredný dosah
employment-39 =
    Dosah: 1-31 km, vo vzájomnom čelnom kurze väčší
    Držte radarové sledovanie jedného cieľa až do zásahu
# AIM-174B
weapon-role-40 = Vzduch-vzduch, radarom navádzaná, veľký dosah
employment-40 = Dosah: 3-112 km, vo vzájomnom čelnom kurze väčší
# ALARM
weapon-role-41 = Protiradarová raketa s režimom čakania: radary a pozície SAM
employment-41 =
    Dosah: 9-32 km na zameraný radar
    Inak vystúpi nad bod, 30 s visí na padáku a strmhlav zaútočí na radar, ktorý sa pod ňou zapne
# MICA IR
weapon-role-42 = Vzduch-vzduch, infračervené navádzanie, stredný dosah
employment-42 = Dosah: 1-22 km, vo vzájomnom čelnom kurze väčší
# MICA EM
weapon-role-43 = Vzduch-vzduch, radarové navádzanie, stredný dosah
employment-43 = Dosah: 1-36 km, vo vzájomnom čelnom kurze väčší
# AASM Hammer
weapon-role-44 = Kĺzavá bomba: kĺže k určenému bodu; dolet rastie s výškou a rýchlosťou zhodenia
employment-44 =
    Mieri na bod kontajnera alebo pozemné zameranie, inak na hlavný cieľ
    Dolet: asi 14 km nízko, až 55 km z výšky; protivzdušná obrana ju môže zostreliť
# Meteor
weapon-role-45 = Vzduch-vzduch, radarom navádzaná, veľký dosah
employment-45 = Dosah: 1-72 km, vo vzájomnom čelnom kurze väčší
# ASRAAM
weapon-role-46 = Vzduch-vzduch, infračervené navádzanie, krátky dosah
employment-46 = Dosah: 1-27 km, vo vzájomnom čelnom kurze väčší
loadout-wingmen = WINGMANI
    .facts = 1 až 3 AI wingmani v rovnakom lietadle s rovnakou výzbrojou vzlietnu s vami v odstupoch (alebo sa pripoja vo vzduchu) a letia vo formácii V; rádiové menu ({ KEY("RadioMenu") }) im dáva rozkazy

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Zber spravodajských údajov o cieli sledovanom v DLIR
employment-sigint =
    Zvoľte SIGINT POD; Enter zapína a vypína zber.
    Otvorte pumovnicu a držte prieskumný cieľ zachytený v DLIR, v dosahu zberu.
    Maskovanie, pamäť, strata sledovania, počasie a zatvorené dvierka zber prerušia; postup sa pre každý cieľ zachová.
    Potrebný dosah a čas závisia od obťažnosti; postup ukazuje stredný MFD.
