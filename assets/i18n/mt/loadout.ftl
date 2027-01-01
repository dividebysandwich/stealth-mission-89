# L-editur tal-armamenti (src/loadout.rs). L-ismijiet tal-armi huma dawk veri, mhux tradotti.

loadout-none = L-ebda
loadout-briefed = BRIEFING
    .facts = L-istores li bihom ġiet immirata l-missjoni
loadout-own = L-armi tiegħek: jerġgħu jiġu fil-missjonijiet li jmiss ta' dan it-tip b'dan l-ajruplan. { loadout-briefed } iġib lura dawk tal-missjoni.
loadout-clear = SPAĊĊA
    .facts = Kull hardpoint vojt
loadout-sync = SINKRONIZZA T-TITJIRA
    .facts = Il-oħrajn f'din il-missjoni li għadhom fil-briefing jieħdu dan l-ajruplan u dan l-armament
loadout-synced = Ajruplan u armament minn { $name }, il-pjanifikatur tal-missjoni
loadout-done = OK
loadout-no-hardpoints = L-ebda hardpoints
loadout-no-stores = Dan l-ajruplan ma jġorr ebda stores
loadout-fantasy = Mhux fuq l-ajruplan veru
loadout-empty = Vojt
loadout-out-of-stock = L-ebda stokk għal din il-missjoni
loadout-mirror = L-istess fuq iż-żewġ naħat
    .facts = Jgħabbi { $station } ukoll
loadout-stores = Armi u tagħbija
loadout-stations = Stazzjonijiet
loadout-click-drawing = Jew ikklikkja fuq stazzjon fid-disinn
loadout-needs-equipment = Il-missjoni teħtieġ il-kamera jew tagħmir speċjali tagħha

## Għal xiex hi kull arma (tipi ta' armi 0 sa 20)

# AIM-9M Sidewinder
weapon-role-0 = Ajru-ajru, homing infrared, firxa qasira
# AIM-120A AMRAAM
weapon-role-1 = Ajru-ajru, homing bir-radar, firxa medja
# AGM-88A HARM
weapon-role-2 = Missila kontra r-radar: radars u siti SAM
# Penguin 3 ASM
weapon-role-3 = Missila kontra vapuri
# AGM-84A Harpoon
weapon-role-4 = Missila kontra vapuri b'firxa twila
# AGM-65 Maverick
weapon-role-5 = Missila gwidata bit-TV: vetturi, bunkers, bini
# GBU-12 Paveway
weapon-role-6 = Bomba gwidata bil-laser: miri iebsin
# Mk 20 Rockeye
weapon-role-7 = Bomba cluster: miri artab u miri f'żona
# Durandal
weapon-role-8 = Bomba li tħaffer il-pista
# Mk 82 LDGP
weapon-role-9 = Bomba ta' waqgħa ħielsa ta' 500 lb
# Mk 82 Snakeye
weapon-role-10 = Bomba ta' 500 lb bil-brejk għal ħruġ baxx
# Mk 20 Rockeye II
weapon-role-11 = Bomba cluster: korazzati u miri f'żona
# Mk 122 Fireye
weapon-role-12 = Bomba inċendjarja
# CBU-72 FAE
weapon-role-13 = Splussiv fuel-air: miri f'żona
# Mk 35 incendiary
weapon-role-14 = Bomba cluster inċendjarja
# ISCB-1 mines
weapon-role-15 = Mini biex tinħeles żona
# IR/optical camera
weapon-role-16 = Ritratti ta' rikonoxximent tal-mira
# 1900 lb fuel tank
weapon-role-17 = Fuel żejjed, jiġi ttrasferit meta jinħeles
# Special cargo
weapon-role-18 = Provvisti jew merkanzija għall-missjoni
# 20 mm cannon
weapon-role-19 = Il-kanun (mhux store)
# AGM-114 Hellfire
weapon-role-20 = Missila kontra korazzati gwidata bil-laser: tittajjar lejn fejn tħares it-targeting pod

## Kif tintuża kull arma (firxiet f'km tal-HUD, għoljiet f'piedi)

employment-0 = Firxa: 1-12 km, aktar bogħod head-on
employment-1 = Firxa: 1-38 km, aktar bogħod head-on
employment-2 =
    Firxa: 9-50 km
    Tnedija: 5,000-20,000 ft
employment-3 =
    Firxa: 6-14 km (gwida klassika: 13-14 km)
    Tnedija: 100-500 ft
employment-4 =
    Firxa: 6-41 km
    Tnedija: 2,000-5,000 ft
employment-5 =
    Firxa: 5-10 km
    Tnedija: 2,000-5,000 ft
employment-6 =
    Firxa: 1.5 km sa 2.5 darbiet l-għoli, LOCK fiss (14 km minn 15,000 ft, 18 km minn 25,000 ft)
    Ħelsien: 15,000-25,000 ft
employment-8 =
    Firxa: 0.9-1.3 km qabel il-pista
    Ħelsien: 200-500 ft
employment-9 =
    Firxa: 5-11 km qabel il-mira
    Ħelsien: 3,000-20,000 ft
employment-12 =
    Firxa: 0.9-2.2 km qabel il-mira
    Ħelsien: 100-500 ft
employment-16 = Firxa: ritratti minn 2-8 km (iqsar = aktar avversarji), għonq fuq il-mira
employment-18 = Firxa: ħelles fuq "Drop supplies now", fi 4 km miż-żona tat-tpoġġija
employment-20 =
    Firxa: 4-8 km
    Tnedija: 2,000-3,000 ft
employment-guided-cluster =
    Firxa: 1.5 km sa 2.5 darbiet l-għoli, LOCK fiss (3.7 km minn 3,000 ft, 6 km minn 5,000 ft)
    Ħelsien: 3,000-5,000 ft
employment-medium-retarded =
    Firxa: 1.1-1.6 km qabel il-mira
    Ħelsien: 300-1,000 ft
employment-low-retarded =
    Firxa: 0.9-1.3 km qabel il-mira
    Ħelsien: 200-500 ft

## Hardpoints

hardpoint-left-bay = Bay tax-xellug
hardpoint-right-bay = Bay tal-lemin
hardpoint-left-wing-bay = Bay tal-ġwienaħ tax-xellug
hardpoint-right-wing-bay = Bay tal-ġwienaħ tal-lemin
hardpoint-station-1-left-wingtip = Stazzjon 1, ras il-ġwienaħ tax-xellug
hardpoint-station-2-left-outer-wing = Stazzjon 2, ġewnaħ ta' barra tax-xellug
hardpoint-station-3-left-wing = Stazzjon 3, ġewnaħ tax-xellug
hardpoint-station-4-left-inner-wing = Stazzjon 4, ġewnaħ ta' ġewwa tax-xellug
hardpoint-station-5-centreline = Stazzjon 5, centreline
hardpoint-station-6-right-inner-wing = Stazzjon 6, ġewnaħ ta' ġewwa tal-lemin
hardpoint-station-7-right-wing = Stazzjon 7, ġewnaħ tal-lemin
hardpoint-station-8-right-outer-wing = Stazzjon 8, ġewnaħ ta' barra tal-lemin
hardpoint-station-9-right-wingtip = Stazzjon 9, ras il-ġewnaħ tal-lemin
hardpoint-station-1-left-wingtip-rail = Stazzjon 1, rail ta' ras il-ġewnaħ tax-xellug
hardpoint-station-2-left-outer-pylon = Stazzjon 2, pylon ta' barra tax-xellug
hardpoint-station-3-left-inner-pylon = Stazzjon 3, pylon ta' ġewwa tax-xellug
hardpoint-station-4-right-inner-pylon = Stazzjon 4, pylon ta' ġewwa tal-lemin
hardpoint-station-5-right-outer-pylon = Stazzjon 5, pylon ta' barra tal-lemin
hardpoint-station-6-right-wingtip-rail = Stazzjon 6, rail ta' ras il-ġewnaħ tal-lemin
hardpoint-tornado-left-wing-rail = Ġewnaħ tax-xellug, rail tas-Sidewinder
hardpoint-tornado-left-wing-pylon = Pylon tal-ġewnaħ tax-xellug
hardpoint-tornado-left-shoulder-forward = Spalla tax-xellug, quddiem
hardpoint-tornado-left-shoulder-aft = Spalla tax-xellug, wara
hardpoint-tornado-right-shoulder-aft = Spalla tal-lemin, wara
hardpoint-tornado-right-shoulder-forward = Spalla tal-lemin, quddiem
hardpoint-tornado-right-wing-pylon = Pylon tal-ġewnaħ tal-lemin
hardpoint-tornado-right-wing-rail = Ġewnaħ tal-lemin, rail tas-Sidewinder
hardpoint-a10-1-left-outer-wing = Stazzjon 1, ġewnaħ ta' barra tax-xellug
hardpoint-a10-2-left-wing = Stazzjon 2, ġewnaħ tax-xellug
hardpoint-a10-3-left-wing = Stazzjon 3, ġewnaħ tax-xellug
hardpoint-a10-4-left-centre-wing = Stazzjon 4, ġewnaħ ċentrali tax-xellug
hardpoint-a10-5-left-fuselage = Stazzjon 5, fusolaġ tax-xellug
hardpoint-a10-6-centreline = Stazzjon 6, centreline
hardpoint-a10-7-right-fuselage = Stazzjon 7, fusolaġ tal-lemin
hardpoint-a10-8-right-centre-wing = Stazzjon 8, ġewnaħ ċentrali tal-lemin
hardpoint-a10-9-right-wing = Stazzjon 9, ġewnaħ tal-lemin
hardpoint-a10-10-right-wing = Stazzjon 10, ġewnaħ tal-lemin
hardpoint-a10-11-right-outer-wing = Stazzjon 11, ġewnaħ ta' barra tal-lemin
hardpoint-av8b-1-left-rail = Stazzjon 1, rail Sidewinder tax-xellug
hardpoint-av8b-3-left-middle-wing = Stazzjon 3, ġewnaħ tax-xellug, nofs
hardpoint-av8b-4-left-inboard-wing = Stazzjon 4, ġewnaħ tax-xellug, ġewwa
hardpoint-av8b-6-right-inboard-wing = Stazzjon 6, ġewnaħ tal-lemin, ġewwa
hardpoint-av8b-7-right-middle-wing = Stazzjon 7, ġewnaħ tal-lemin, nofs
hardpoint-av8b-9-right-rail = Stazzjon 9, rail Sidewinder tal-lemin
hardpoint-f22-left-side-bay = Bay tal-ġenb tax-xellug (Sidewinder)
hardpoint-f22-left-main-bay = Bay ewlieni, nofs tax-xellug
hardpoint-f22-right-main-bay = Bay ewlieni, nofs tal-lemin
hardpoint-f22-right-side-bay = Bay tal-ġenb tal-lemin (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Stazzjon 4, bay tax-xellug, ta' barra
hardpoint-f35c-5-left-inner-bay = Stazzjon 5, bay tax-xellug, ta' ġewwa (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Stazzjon 7, bay tal-lemin, ta' ġewwa (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Stazzjon 8, bay tal-lemin, ta' barra
hardpoint-fa18e-8-right-inner-wing = Stazzjon 8, ġewnaħ ta' ġewwa tal-lemin
hardpoint-fa18e-10-right-outer-wing = Stazzjon 10, ġewnaħ ta' barra tal-lemin
hardpoint-fa18e-11-right-wingtip = Stazzjon 11, ras il-ġewnaħ tal-lemin
hardpoint-a6-1-left-outer-wing = Stazzjon 1, ġewnaħ ta' barra tax-xellug
hardpoint-a6-2-left-inner-wing = Stazzjon 2, ġewnaħ ta' ġewwa tax-xellug
hardpoint-a6-4-right-inner-wing = Stazzjon 4, ġewnaħ ta' ġewwa tal-lemin
hardpoint-a6-5-right-outer-wing = Stazzjon 5, ġewnaħ ta' barra tal-lemin
hardpoint-f14-1a-left-shoulder = Stazzjon 1A, linja tal-ispalla tax-xellug
hardpoint-f14-1b-left-glove = Stazzjon 1B, pilun tal-għerq tal-ġewnaħ tax-xellug
hardpoint-f14-2-left-nacelle = Stazzjon 2, nacelle tax-xellug
hardpoint-f14-3-left-front-tunnel = Stazzjon 3, mina ta' quddiem, xellug
hardpoint-f14-4-left-rear-tunnel = Stazzjon 4, mina ta' wara, xellug
hardpoint-f14-5-right-rear-tunnel = Stazzjon 5, mina ta' wara, lemin
hardpoint-f14-6-right-front-tunnel = Stazzjon 6, mina ta' quddiem, lemin
hardpoint-f14-7-right-nacelle = Stazzjon 7, nacelle tal-lemin
hardpoint-f14-8b-right-glove = Stazzjon 8B, pilun tal-għerq tal-ġewnaħ tal-lemin
hardpoint-f14-8a-right-shoulder = Stazzjon 8A, linja tal-ispalla tal-lemin
hardpoint-f111-3a-left-rail = Stazzjon 3A, rail Sidewinder tax-xellug
hardpoint-f111-3-left-outer-wing = Stazzjon 3, ġewnaħ ta' barra tax-xellug
hardpoint-f111-4-left-inner-wing = Stazzjon 4, ġewnaħ ta' ġewwa tax-xellug
hardpoint-f111-5-right-inner-wing = Stazzjon 5, ġewnaħ ta' ġewwa tal-lemin
hardpoint-f111-6-right-outer-wing = Stazzjon 6, ġewnaħ ta' barra tal-lemin
hardpoint-f111-6a-right-rail = Stazzjon 6A, rail Sidewinder tal-lemin
hardpoint-f4-1-left-outboard = Stazzjon 1, pilun ta' barra tax-xellug
hardpoint-f4-2a-left-outer-rail = Stazzjon 2A, rail Sidewinder ta' barra tax-xellug
hardpoint-f4-2-left-inboard = Stazzjon 2, pilun ta' ġewwa tax-xellug
hardpoint-f4-2b-left-inner-rail = Stazzjon 2B, rail Sidewinder ta' ġewwa tax-xellug
hardpoint-f4-3-left-forward-well = Stazzjon 3, niċċa Sparrow ta' quddiem tax-xellug
hardpoint-f4-4-left-aft-well = Stazzjon 4, niċċa Sparrow ta' wara tax-xellug
hardpoint-f4-5-centreline = Stazzjon 5, centreline
hardpoint-f4-6-right-aft-well = Stazzjon 6, niċċa Sparrow ta' wara tal-lemin
hardpoint-f4-7-right-forward-well = Stazzjon 7, niċċa Sparrow ta' quddiem tal-lemin
hardpoint-f4-8b-right-inner-rail = Stazzjon 8B, rail Sidewinder ta' ġewwa tal-lemin
hardpoint-f4-8-right-inboard = Stazzjon 8, pilun ta' ġewwa tal-lemin
hardpoint-f4-8a-right-outer-rail = Stazzjon 8A, rail Sidewinder ta' barra tal-lemin
hardpoint-f4-9-right-outboard = Stazzjon 9, pilun ta' barra tal-lemin
hardpoint-f15e-2a-left-outer-rail = Stazzjon 2A, rail tal-missila ta' barra tax-xellug
hardpoint-f15e-2-left-wing = Stazzjon 2, pilun tal-ġewnaħ tax-xellug
hardpoint-f15e-2b-left-inner-rail = Stazzjon 2B, rail tal-missila ta' ġewwa tax-xellug
hardpoint-f15e-lcft-outer = Tank konformi tax-xellug, ringiela ta' barra
hardpoint-f15e-lcft-inner = Tank konformi tax-xellug, ringiela ta' ġewwa
hardpoint-f15e-3c-left-forward-cft = Stazzjon 3C, tank konformi tax-xellug, missila ta' quddiem
hardpoint-f15e-4c-left-aft-cft = Stazzjon 4C, tank konformi tax-xellug, missila ta' wara
hardpoint-f15e-7c-right-aft-cft = Stazzjon 7C, tank konformi tal-lemin, missila ta' wara
hardpoint-f15e-6c-right-forward-cft = Stazzjon 6C, tank konformi tal-lemin, missila ta' quddiem
hardpoint-f15e-rcft-inner = Tank konformi tal-lemin, ringiela ta' ġewwa
hardpoint-f15e-rcft-outer = Tank konformi tal-lemin, ringiela ta' barra
hardpoint-f15e-8b-right-inner-rail = Stazzjon 8B, rail tal-missila ta' ġewwa tal-lemin
hardpoint-f15e-8-right-wing = Stazzjon 8, pilun tal-ġewnaħ tal-lemin
hardpoint-f15e-8a-right-outer-rail = Stazzjon 8A, rail tal-missila ta' barra tal-lemin
hardpoint-c5-hold = Stiva tal-merkanzija (pallets għall-waqgħa mill-ajru)
hardpoint-ch47-cabin = Kabina (paraxutisti)
weapon-role-21 = Arja-arja, gwida infraħamra, firxa qasira ħafna
employment-21 = Firxa: 1-6 km, akbar minn quddiem
loadout-none-in-stock = (m'hemmx stokk)
loadout-empties = Jiżvojta l-istazzjon { $stations } meta jitgħabba
loadout-empties-two = Jiżvojta l-istazzjonijiet { $first } u { $second } meta jitgħabba
hardpoint-oh58-left-pylon = Pylon tal-armi tax-xellug
hardpoint-oh58-right-pylon = Pylon tal-armi tal-lemin
hardpoint-mh60r-left-outer = Stazzjon ta' barra tax-xellug (lanċjatur Hellfire)
hardpoint-mh60r-left-inner = Stazzjon ta' ġewwa tax-xellug
hardpoint-mh60r-right-inner = Stazzjon ta' ġewwa tal-lemin
hardpoint-typhoon-5-left-front-fuselage = Stazzjon 5, fusolaġ tax-xellug, quddiem
hardpoint-typhoon-6-left-rear-fuselage = Stazzjon 6, fusolaġ tax-xellug, wara
hardpoint-typhoon-7-centreline = Stazzjon 7, centreline
hardpoint-typhoon-8-right-rear-fuselage = Stazzjon 8, fusolaġ tal-lemin, wara
hardpoint-typhoon-9-right-front-fuselage = Stazzjon 9, fusolaġ tal-lemin, quddiem
hardpoint-typhoon-10-right-inner-wing = Stazzjon 10, ġewnaħ ta' ġewwa tal-lemin
hardpoint-typhoon-11-right-wing = Stazzjon 11, ġewnaħ tal-lemin
hardpoint-typhoon-12-right-wing = Stazzjon 12, ġewnaħ tal-lemin
hardpoint-typhoon-13-right-outer-wing = Stazzjon 13, ġewnaħ ta' barra tal-lemin
weapon-role-22 = Kontenitur tal-magna gun: jispara bħall-kannun, tul il-mnieħer
employment-22 = Firxa: sa 1.5 km, 500 rawnd għal kull kontenitur
weapon-role-23 = Arma b'sensur tal-isplużjoni: erbgħin skeet jisparaw 'l isfel fuq il-vetturi
employment-23 =
    Iggwidata lejn il-punt immarkat bil-pod tal-immirar meta tinħeles
    Ħelsien: 'il fuq mill-altitudni tal-ftuħ fuq il-paġna SMS (500-3,000 ft)
weapon-role-24 = Torpidow ħafif: jinżel bil-paraxut, ifittex taħt l-ilma u jimmira lejn sottomarin
employment-24 =
    Ipprogrammat fil-paġna WPN tal-operatur tas-sensuri: direzzjoni, dewmien tal-attivazzjoni, mudell tat-tfittxija
    Rilaxx: fuq l-ilma, taħt 300 ft u 100 kt
weapon-role-25 = Missila ta' attakk fuq l-art mill-bogħod: ittir sal-mira, imbagħad il-pilota jidderiġiha bl-istampa tas-sensor tagħha
employment-25 =
    Ipprogrammata fil-paġna SLAM: altitudni tal-kruċiera, distanza tas-sensor, mira primarja jew sekondarja
    Firxa: sa 250 km, erbgħa fl-ajru f'daqqa
weapon-role-26 = Bomba li tiżżerżaq: tiżżerżaq sal-punt magħżul; il-firxa tikber mal-għoli u l-veloċità tar-rilaxx
employment-26 =
    Immirata lejn il-punt tal-pod jew is-sakkatura fl-art, inkella l-mira primarja
    Firxa: madwar 20 km baxx, sa 130 km minn għoli; id-difiża tal-ajru tista' twaqqagħha
weapon-role-27 = Lixka mniedja mill-ajru: ittir bil-firma ta' ajruplan fid-difiża tal-ajru u tiġbed il-missili tagħha
employment-27 =
    Ittir sal-punt magħżul, imbagħad dritt sa 10 minuti
    Ma tagħmel l-ebda ħsara lill-miri
weapon-role-28 = Paraxutisti: grupp ta' suldati li jinżlu fuq post li jieħdu
employment-28 =
    Mill-bibien tas-C-5 (żewġ gruppi) jew mir-rampa tas-CH-47 (grupp wieħed) fuq iż-żona tal-qabża
    Aqbeż bejn 500 u 1500 ft fuq l-art, taħt 150 kt; il-biċċa l-kbira tal-grupp trid tinżel fiż-żona
weapon-role-29 = Pod tattiku tal-ixkil: inaqqas ir-radars ixxekklin sal-firxa tal-ħruq tagħhom
employment-29 =
    Issettjat fil-paġna JAM: radar jew settur għal kull pod, mixgħul jew mitfi
    L-ixkil jagħmlek viżibbli minn aktar 'il bogħod
weapon-role-30 = Dispenser għall-attakk fuq ajruporti: iqiegħed bombi żgħar tal-krater u mini kontra l-armatura b'paraxut tul strixxa ta' 500 m
employment-30 =
    Jibqa' fuq il-pilun u jitfa' għal żewġ sekondi; tir livell u baxx fuq il-mira
    Minn mhux aktar minn 1000 ft 'il fuq mill-art; tliet krateri jagħlqu runway, il-mini jistennew il-vetturi
weapon-role-31 = Rokits mhux iggwidati ta' 70 mm f'pod: f'pari jew f'raffiki kontra vetturi u truppi fil-miftuħ
employment-31 =
    Immira bir-retikolu tar-rokits (CCIP): juri fejn jaqa' rokit sparat issa
    Agħfas għal par, żomm għal raffika; l-aħjar minn għadsa baxxa fi ħdan 4 km
weapon-role-32 = Rokits ta' 70 mm iggwidati bil-lejżer: kull wieħed imur għat-tikka tal-lejżer tal-pod tal-immirar
employment-32 =
    Poġġi l-pod tal-immirar fuq il-mira u spara mal-imnieħer; idawru lejn it-tikka
    Sa 6 km; żomm il-pod fuq il-mira sakemm jolqtu
weapon-role-33 = Bomba ta' waqgħa ħielsa ta' 1000 lb
weapon-role-34 = Bomba ta' waqgħa ħielsa ta' 2000 lb
weapon-role-35 = Missila kontra r-radar: radars u siti SAM, f'firxa qasira
employment-35 =
    Firxa: 9-20 km
    Tnedija: 3,000-10,000 ft
weapon-role-36 = Rokits mhux iggwidati ta' 127 mm f'pod: f'pari jew f'raffiki kontra vetturi u truppi fil-miftuħ
employment-36 =
    Immira bir-retikolu tar-rokits (CCIP): juri fejn jaqa' rokit sparat issa
    Agħfas għal par, żomm għal raffika; l-aħjar minn għadsa baxxa fi ħdan 6 km
weapon-role-37 = Missila kontra r-radar mibnija minn Sidewinder: radars u siti SAM, minn ħelikopter jew baxx
employment-37 =
    Firxa: 1-10 km
    Taħt 1,000 ft titla' 'l fuq u tiġi fuq ir-radar minn fuq
# AIM-54C Phoenix
weapon-role-38 = Ajru-ajru, iggwidat bir-radar, firxa twila: sa sitt miri f'daqqa
employment-38 =
    Firxa: 2-76 km, aktar bogħod head-on
    Ir-radar jiggwidah fuq it-traċċa tiegħu; is-seeker tiegħu stess minn 10 nmi (PH ACT: mill-linja)
# AIM-7M Sparrow
weapon-role-39 = Ajru-ajru, homing bir-radar semi-attiv, firxa medja
employment-39 =
    Firxa: 1-31 km, aktar bogħod head-on
    Żomm it-traċċar ta' mira waħda tar-radar sakemm jolqot
# AIM-174B
weapon-role-40 = Ajru-ajru, iggwidat bir-radar, firxa twila
employment-40 = Firxa: 3-112 km, aktar bogħod head-on
# ALARM
weapon-role-41 = Missila kontra r-radar b'mod ta' stennija: radars u siti SAM
employment-41 =
    Firxa: 9-32 km fuq radar imqabbad
    Inkella titla' fuq il-punt, iddendel 30 s taħt il-paraxut tagħha u tiġġerra fuq radar li jinxtegħel taħtha
# MICA IR
weapon-role-42 = Ajru-ajru, homing infrared, firxa medja
employment-42 = Firxa: 1-22 km, aktar bogħod head-on
# MICA EM
weapon-role-43 = Ajru-ajru, homing bir-radar, firxa medja
employment-43 = Firxa: 1-36 km, aktar bogħod head-on
# AASM Hammer
weapon-role-44 = Bomba li tiżżerżaq: tiżżerżaq sal-punt magħżul; il-firxa tikber mal-għoli u l-veloċità tar-rilaxx
employment-44 =
    Immirata lejn il-punt tal-pod jew is-sakkatura fl-art, inkella l-mira primarja
    Firxa: madwar 14 km baxx, sa 55 km minn għoli; id-difiża tal-ajru tista' twaqqagħha
# Meteor
weapon-role-45 = Ajru-ajru, iggwidat bir-radar, firxa twila
employment-45 = Firxa: 1-72 km, aktar bogħod head-on
# ASRAAM
weapon-role-46 = Ajru-ajru, homing infrared, firxa qasira
employment-46 = Firxa: 1-27 km, aktar bogħod head-on
loadout-wingmen = WINGMEN
    .facts = Minn 1 sa 3 wingmen tal-IA fl-istess ajruplan bl-istess armi jitilqu miegħek wieħed wara l-ieħor (jew jingħaqdu miegħek fl-ajru) u jtiru f'formazzjoni V; il-menu tar-radju ({ KEY("RadioMenu") }) jagħtihom l-ordnijiet

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Iġbor intelliġenza fuq mira segwita bid-DLIR
employment-sigint =
    Agħżel SIGINT POD; Enter ixgħel u jitfi l-ġbir.
    Iftaħ il-bajja u żomm il-mira tar-rikonixximent imsakkra fid-DLIR, fil-medda tal-ġbir.
    Ħabi, memorja, traċċar mitluf, temp u bibien magħluqa jwaqqfu l-ġbir; il-progress jinżamm għal kull mira.
    Il-medda u l-ħin meħtieġa jiddependu mid-diffikultà; il-progress jidher fuq l-MFD tan-nofs.
