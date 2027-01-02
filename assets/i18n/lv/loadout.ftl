# Bruņojuma redaktors (src/loadout.rs). Ieroču nosaukumi ir īstie, netulkoti.

loadout-none = Nav
loadout-briefed = BRĪFINGS
    .facts = Iekārtas, ar kurām misija tika izstrādāta brīfingā
loadout-own = Jūsu pašu bruņojums: tas atgriezīsies nākamajās šāda veida misijās ar šo lidaparātu. { loadout-briefed } atjauno misijas bruņojumu.
loadout-clear = NOTĪRĪT
    .facts = Visi piekares punkti tukši
loadout-sync = SINHR. GRUPU
    .facts = Pārējie šajā misijā, kas vēl ir instruktāžā, saņem šo lidaparātu un šo bruņojumu
loadout-synced = Lidaparāts un bruņojums no { $name }, misijas plānotāja
loadout-done = GATAVS
loadout-no-hardpoints = Nav piekares punktu
loadout-no-stores = Šī lidmašīna nenes iekārtas
loadout-fantasy = Nav uz īstās lidmašīnas
loadout-empty = Tukšs
loadout-out-of-stock = Šai misijai krājumā nav
loadout-mirror = Vienādi abās pusēs
    .facts = Piekar arī { $station }
loadout-stores = Iekārtas
loadout-stations = Piekares punkti
loadout-click-drawing = Vai noklikšķiniet uz punkta zīmējumā
loadout-needs-equipment = Misijai vajadzīga sava kamera vai īpašais aprīkojums

## Kam kalpo katrs ierocis (ieroču veidi no 0 līdz 20)

# AIM-9M Sidewinder
weapon-role-0 = Gaiss-gaiss, infrasarkanā vadība, mazs rādiuss
# AIM-120A AMRAAM
weapon-role-1 = Gaiss-gaiss, radara vadība, vidējs rādiuss
# AGM-88A HARM
weapon-role-2 = Pretradara raķete: radari un SAM pozīcijas
# Penguin 3 ASM
weapon-role-3 = Prettkuģu raķete
# AGM-84A Harpoon
weapon-role-4 = Tāla darbības rādiusa prettkuģu raķete
# AGM-65 Maverick
weapon-role-5 = TV vadāma raķete: transportlīdzekļi, bunkuri, ēkas
# GBU-12 Paveway
weapon-role-6 = Ar lāzeru vadāma bumba: nocietināti mērķi
# Mk 20 Rockeye
weapon-role-7 = Kasešu bumba: vāji aizsargāti un platības mērķi
# Durandal
weapon-role-8 = Skrejceļa bojāšanas bumba
# Mk 82 LDGP
weapon-role-9 = 500 lb brīvās krišanas bumba
# Mk 82 Snakeye
weapon-role-10 = 500 lb bremzējama bumba zemiem nomešanas augstumiem
# Mk 20 Rockeye II
weapon-role-11 = Kasešu bumba: bruņumašīnas un platības mērķi
# Mk 122 Fireye
weapon-role-12 = Aizdedzinošā bumba
# CBU-72 FAE
weapon-role-13 = Gaisa-degvielas sprāgstviela: platības mērķi
# Mk 35 incendiary
weapon-role-14 = Aizdedzinošā kasešu bumba
# ISCB-1 mines
weapon-role-15 = Teritorijas aizlieguma mīnas
# IR/optical camera
weapon-role-16 = Mērķa izlūkfotogrāfijas
# 1900 lb fuel tank
weapon-role-17 = Papildu degviela, pārlej nometot
# Special cargo
weapon-role-18 = Krājumi vai krava misijai
# 20 mm cannon
weapon-role-19 = Lielgabals (nav iekārta)
# AGM-114 Hellfire
weapon-role-20 = Ar lāzeru vadāma prettanku raķete: lido uz vietu, kurai pod skatās

## Kā lieto katru ieroci (rādiusi HUD km, augstumi pēdās)

employment-0 = Rādiuss: 1-12 km, tālāk pret pretinieku
employment-1 = Rādiuss: 1-38 km, tālāk pret pretinieku
employment-2 =
    Rādiuss: 9-50 km
    Palaišana: 5 000-20 000 ft
employment-3 =
    Rādiuss: 6-14 km (klasiskā vadība: 13-14 km)
    Palaišana: 100-500 ft
employment-4 =
    Rādiuss: 6-41 km
    Palaišana: 2 000-5 000 ft
employment-5 =
    Rādiuss: 5-10 km
    Palaišana: 2 000-5 000 ft
employment-6 =
    Rādiuss: no 1,5 km līdz 2,5 reizēm augstumam, LOCK stabils (14 km no 15 000 ft, 18 km no 25 000 ft)
    Nomešana: 15 000-25 000 ft
employment-8 =
    Rādiuss: 0,9-1,3 km pirms skrejceļa
    Nomešana: 200-500 ft
employment-9 =
    Rādiuss: 5-11 km pirms mērķa
    Nomešana: 3 000-20 000 ft
employment-12 =
    Rādiuss: 0,9-2,2 km pirms mērķa
    Nomešana: 100-500 ft
employment-16 = Rādiuss: foto no 2-8 km (jo vairāk pretinieku, jo tuvāk), deguns uz mērķi
employment-18 = Rādiuss: nomest pie "Drop supplies now", tuvāk par 4 km no nomešanas zonas
employment-20 =
    Rādiuss: 4-8 km
    Palaišana: 2 000-3 000 ft
employment-guided-cluster =
    Rādiuss: no 1,5 km līdz 2,5 reizēm augstumam, LOCK stabils (3,7 km no 3 000 ft, 6 km no 5 000 ft)
    Nomešana: 3 000-5 000 ft
employment-medium-retarded =
    Rādiuss: 1,1-1,6 km pirms mērķa
    Nomešana: 300-1 000 ft
employment-low-retarded =
    Rādiuss: 0,9-1,3 km pirms mērķa
    Nomešana: 200-500 ft

## Piekares punkti

hardpoint-left-bay = Kreisais nodalījums
hardpoint-right-bay = Labais nodalījums
hardpoint-left-wing-bay = Kreisā spārna nodalījums
hardpoint-right-wing-bay = Labā spārna nodalījums
hardpoint-station-1-left-wingtip = Stacija 1, kreisais spārna gals
hardpoint-station-2-left-outer-wing = Stacija 2, kreisais ārējais spārns
hardpoint-station-3-left-wing = Stacija 3, kreisais spārns
hardpoint-station-4-left-inner-wing = Stacija 4, kreisais iekšējais spārns
hardpoint-station-5-centreline = Stacija 5, centrālā ass
hardpoint-station-6-right-inner-wing = Stacija 6, labais iekšējais spārns
hardpoint-station-7-right-wing = Stacija 7, labais spārns
hardpoint-station-8-right-outer-wing = Stacija 8, labais ārējais spārns
hardpoint-station-9-right-wingtip = Stacija 9, labais spārna gals
hardpoint-station-1-left-wingtip-rail = Stacija 1, kreisā spārna gala šķērsis
hardpoint-station-2-left-outer-pylon = Stacija 2, kreisais ārējais pilons
hardpoint-station-3-left-inner-pylon = Stacija 3, kreisais iekšējais pilons
hardpoint-station-4-right-inner-pylon = Stacija 4, labais iekšējais pilons
hardpoint-station-5-right-outer-pylon = Stacija 5, labais ārējais pilons
hardpoint-station-6-right-wingtip-rail = Stacija 6, labā spārna gala šķērsis
hardpoint-tornado-left-wing-rail = Kreisais spārns, Sidewinder šķērsis
hardpoint-tornado-left-wing-pylon = Kreisā spārna pilons
hardpoint-tornado-left-shoulder-forward = Kreisais plecs, priekšā
hardpoint-tornado-left-shoulder-aft = Kreisais plecs, aizmugurē
hardpoint-tornado-right-shoulder-aft = Labais plecs, aizmugurē
hardpoint-tornado-right-shoulder-forward = Labais plecs, priekšā
hardpoint-tornado-right-wing-pylon = Labā spārna pilons
hardpoint-tornado-right-wing-rail = Labais spārns, Sidewinder šķērsis
hardpoint-a10-1-left-outer-wing = Stacija 1, kreisais ārējais spārns
hardpoint-a10-2-left-wing = Stacija 2, kreisais spārns
hardpoint-a10-3-left-wing = Stacija 3, kreisais spārns
hardpoint-a10-4-left-centre-wing = Stacija 4, kreisais vidējais spārns
hardpoint-a10-5-left-fuselage = Stacija 5, kreisais fizelāžas sāns
hardpoint-a10-6-centreline = Stacija 6, centrālā ass
hardpoint-a10-7-right-fuselage = Stacija 7, labais fizelāžas sāns
hardpoint-a10-8-right-centre-wing = Stacija 8, labais vidējais spārns
hardpoint-a10-9-right-wing = Stacija 9, labais spārns
hardpoint-a10-10-right-wing = Stacija 10, labais spārns
hardpoint-a10-11-right-outer-wing = Stacija 11, labais ārējais spārns
hardpoint-av8b-1-left-rail = Stacija 1, kreisais Sidewinder šķērsis
hardpoint-av8b-3-left-middle-wing = Stacija 3, kreisais spārns, vidus
hardpoint-av8b-4-left-inboard-wing = Stacija 4, kreisais spārns, pie fizelāžas
hardpoint-av8b-6-right-inboard-wing = Stacija 6, labais spārns, pie fizelāžas
hardpoint-av8b-7-right-middle-wing = Stacija 7, labais spārns, vidus
hardpoint-av8b-9-right-rail = Stacija 9, labais Sidewinder šķērsis
hardpoint-f22-left-side-bay = Kreisais sānu nodalījums (Sidewinder)
hardpoint-f22-left-main-bay = Galvenais nodalījums, kreisā puse
hardpoint-f22-right-main-bay = Galvenais nodalījums, labā puse
hardpoint-f22-right-side-bay = Labais sānu nodalījums (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Stacija 4, kreisais nodalījums, ārējā
hardpoint-f35c-5-left-inner-bay = Stacija 5, kreisais nodalījums, iekšējā (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Stacija 7, labais nodalījums, iekšējā (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Stacija 8, labais nodalījums, ārējā
hardpoint-fa18e-8-right-inner-wing = Stacija 8, labais iekšējais spārns
hardpoint-fa18e-10-right-outer-wing = Stacija 10, labais ārējais spārns
hardpoint-fa18e-11-right-wingtip = Stacija 11, labais spārna gals
hardpoint-a6-1-left-outer-wing = Stacija 1, kreisais ārējais spārns
hardpoint-a6-2-left-inner-wing = Stacija 2, kreisais iekšējais spārns
hardpoint-a6-4-right-inner-wing = Stacija 4, labais iekšējais spārns
hardpoint-a6-5-right-outer-wing = Stacija 5, labais ārējais spārns
hardpoint-f14-1a-left-shoulder = Stacija 1A, kreisā pleca sliede
hardpoint-f14-1b-left-glove = Stacija 1B, kreisais spārna saknes pilons
hardpoint-f14-2-left-nacelle = Stacija 2, kreisā dzinēja gondola
hardpoint-f14-3-left-front-tunnel = Stacija 3, priekšējais tunelis, kreisais
hardpoint-f14-4-left-rear-tunnel = Stacija 4, aizmugurējais tunelis, kreisais
hardpoint-f14-5-right-rear-tunnel = Stacija 5, aizmugurējais tunelis, labais
hardpoint-f14-6-right-front-tunnel = Stacija 6, priekšējais tunelis, labais
hardpoint-f14-7-right-nacelle = Stacija 7, labā dzinēja gondola
hardpoint-f14-8b-right-glove = Stacija 8B, labais spārna saknes pilons
hardpoint-f14-8a-right-shoulder = Stacija 8A, labā pleca sliede
hardpoint-f111-3a-left-rail = Stacija 3A, kreisais Sidewinder šķērsis
hardpoint-f111-3-left-outer-wing = Stacija 3, kreisais ārējais spārns
hardpoint-f111-4-left-inner-wing = Stacija 4, kreisais iekšējais spārns
hardpoint-f111-5-right-inner-wing = Stacija 5, labais iekšējais spārns
hardpoint-f111-6-right-outer-wing = Stacija 6, labais ārējais spārns
hardpoint-f111-6a-right-rail = Stacija 6A, labais Sidewinder šķērsis
hardpoint-f4-1-left-outboard = Stacija 1, kreisais ārējais pilons
hardpoint-f4-2a-left-outer-rail = Stacija 2A, kreisais ārējais Sidewinder šķērsis
hardpoint-f4-2-left-inboard = Stacija 2, kreisais iekšējais pilons
hardpoint-f4-2b-left-inner-rail = Stacija 2B, kreisais iekšējais Sidewinder šķērsis
hardpoint-f4-3-left-forward-well = Stacija 3, kreisā priekšējā Sparrow niša
hardpoint-f4-4-left-aft-well = Stacija 4, kreisā aizmugurējā Sparrow niša
hardpoint-f4-5-centreline = Stacija 5, centrālā ass
hardpoint-f4-6-right-aft-well = Stacija 6, labā aizmugurējā Sparrow niša
hardpoint-f4-7-right-forward-well = Stacija 7, labā priekšējā Sparrow niša
hardpoint-f4-8b-right-inner-rail = Stacija 8B, labais iekšējais Sidewinder šķērsis
hardpoint-f4-8-right-inboard = Stacija 8, labais iekšējais pilons
hardpoint-f4-8a-right-outer-rail = Stacija 8A, labais ārējais Sidewinder šķērsis
hardpoint-f4-9-right-outboard = Stacija 9, labais ārējais pilons
hardpoint-f15e-2a-left-outer-rail = Stacija 2A, kreisais ārējais raķešu šķērsis
hardpoint-f15e-2-left-wing = Stacija 2, kreisā spārna pilons
hardpoint-f15e-2b-left-inner-rail = Stacija 2B, kreisais iekšējais raķešu šķērsis
hardpoint-f15e-lcft-outer = Kreisā konformā tvertne, ārējā rinda
hardpoint-f15e-lcft-inner = Kreisā konformā tvertne, iekšējā rinda
hardpoint-f15e-3c-left-forward-cft = Stacija 3C, kreisā konformā tvertne, priekšējā raķete
hardpoint-f15e-4c-left-aft-cft = Stacija 4C, kreisā konformā tvertne, aizmugurējā raķete
hardpoint-f15e-7c-right-aft-cft = Stacija 7C, labā konformā tvertne, aizmugurējā raķete
hardpoint-f15e-6c-right-forward-cft = Stacija 6C, labā konformā tvertne, priekšējā raķete
hardpoint-f15e-rcft-inner = Labā konformā tvertne, iekšējā rinda
hardpoint-f15e-rcft-outer = Labā konformā tvertne, ārējā rinda
hardpoint-f15e-8b-right-inner-rail = Stacija 8B, labais iekšējais raķešu šķērsis
hardpoint-f15e-8-right-wing = Stacija 8, labā spārna pilons
hardpoint-f15e-8a-right-outer-rail = Stacija 8A, labais ārējais raķešu šķērsis
hardpoint-c5-hold = Kravas nodalījums (nometamās paletes)
hardpoint-ch47-cabin = Salons (desantnieki)
weapon-role-21 = Gaiss-gaiss, infrasarkanā vadība, ļoti mazs darbības rādiuss
employment-21 = Darbības rādiuss: 1-6 km, lielāks no priekšas
loadout-none-in-stock = (nav noliktavā)
loadout-empties = Iztukšo staciju { $stations } iekraujot
loadout-empties-two = Iztukšo stacijas { $first } un { $second } iekraujot
hardpoint-oh58-left-pylon = Kreisais bruņojuma pilons
hardpoint-oh58-right-pylon = Labais bruņojuma pilons
hardpoint-mh60r-left-outer = Kreisais ārējais piekares punkts (Hellfire palaišanas iekārta)
hardpoint-mh60r-left-inner = Kreisais iekšējais piekares punkts
hardpoint-mh60r-right-inner = Labais iekšējais piekares punkts
hardpoint-typhoon-5-left-front-fuselage = Stacija 5, kreisais fizelāžas sāns, priekšā
hardpoint-typhoon-6-left-rear-fuselage = Stacija 6, kreisais fizelāžas sāns, aizmugurē
hardpoint-typhoon-7-centreline = Stacija 7, centrālā ass
hardpoint-typhoon-8-right-rear-fuselage = Stacija 8, labais fizelāžas sāns, aizmugurē
hardpoint-typhoon-9-right-front-fuselage = Stacija 9, labais fizelāžas sāns, priekšā
hardpoint-typhoon-10-right-inner-wing = Stacija 10, labais iekšējais spārns
hardpoint-typhoon-11-right-wing = Stacija 11, labais spārns
hardpoint-typhoon-12-right-wing = Stacija 12, labais spārns
hardpoint-typhoon-13-right-outer-wing = Stacija 13, labais ārējais spārns
weapon-role-22 = Ložmetēja konteiners: šauj kā lielgabals, gar degunu
employment-22 = Darbības rādiuss: līdz 1,5 km, 500 patronas konteinerā
weapon-role-23 = Ierocis ar sensora degli: četrdesmit skeet šauj lejup uz transportlīdzekļiem
employment-23 =
    Vadāms uz punktu, kas atzīmēts ar mērķēšanas konteineru nomešanas brīdī
    Nomešana: virs SMS lapā iestatītā atvēršanās augstuma (500-3000 ft)
weapon-role-24 = Vieglā torpēda: nolaižas ar izpletni, meklē zem ūdens un tēmē uz zemūdeni
employment-24 =
    Programmē sensoru operatora WPN lapā: kurss, aktivizēšanas aizture, meklēšanas shēma
    Nomešana: virs ūdens, zem 300 ft un 100 kt
weapon-role-25 = Tālas darbības raķete pret sauszemes mērķiem: lido līdz mērķim, pēc tam pilots to vada pēc meklētāja attēla
employment-25 =
    Programmē SLAM lapā: lidojuma augstums, meklētāja ieslēgšanas attālums, galvenais vai rezerves mērķis
    Darbības attālums: līdz 250 km, četras gaisā vienlaikus
weapon-role-26 = Planējošā bumba: planē uz norādīto punktu; tāluma pieaug ar nomešanas augstumu un ātrumu
employment-26 =
    Tēmēta uz konteinera punktu vai zemes fiksāciju, citādi uz galveno mērķi
    Tālums: ap 20 km zemu, līdz 130 km no liela augstuma; pretgaisa aizsardzība var to notriekt
weapon-role-27 = No gaisa palaižams mānekļis: ielido pretgaisa aizsardzībā ar lidmašīnas signatūru un pievilina tās raķetes
employment-27 =
    Lido uz norādīto punktu, tad taisni līdz 10 minūtēm
    Mērķiem nekaitīgs
weapon-role-28 = Desantnieki: karavīru grupa, ko izmet virs vietas, kuru tie ieņem
employment-28 =
    Pa C-5 durvīm (divas grupas) vai CH-47 rampu (viena grupa) virs izsēdināšanas zonas
    Lēciens 500–1500 ft virs zemes, lēnāk par 150 kt; lielākajai daļai grupas jānolaižas zonā
weapon-role-29 = Taktiskais traucēšanas konteiners: samazina traucēto radaru tālumu līdz to caursišanas attālumam
employment-29 =
    Iestata JAM lapā: katram konteineram radars vai sektors, ieslēgts vai izslēgts
    Traucēšana padara tevi redzamu no tālākas distances
weapon-role-30 = Lidlauku uzbrukuma konteiners: ar izpletņiem izkaisa krāterus veidojošas bumbiņas un prettanku mīnas 500 m joslā
employment-30 =
    Paliek uz pilona un kaisa divas sekundes; lidojiet horizontāli un zemu virs mērķa
    No ne vairāk kā 1000 ft virs zemes; trīs krāteri slēdz skrejceļu, mīnas gaida transportlīdzekļus
weapon-role-31 = Nevadāmas 70 mm raķetes konteinerā: pa pāriem vai sērijās pret transportlīdzekļiem un karaspēku klajā vietā
employment-31 =
    Tēmējiet ar raķešu tēmēkli (CCIP): tas rāda, kur nokritīs tagad izšauta raķete
    Nospiediet pārim, turiet sērijai; vislabāk no lēzena pikējuma līdz 4 km
weapon-role-32 = Ar lāzeru vadāmas 70 mm raķetes: katra tēmē uz mērķēšanas konteinera lāzera punktu
employment-32 =
    Novirziet konteineru uz mērķi un šaujiet deguna virzienā; tās pagriežas uz punktu
    Līdz 6 km; turiet konteineru uz mērķa līdz trāpījumam
weapon-role-33 = 1000 lb brīvās krišanas bumba
weapon-role-34 = 2000 lb brīvās krišanas bumba
weapon-role-35 = Pretradara raķete: radari un SAM pozīcijas, nelielā attālumā
employment-35 =
    Rādiuss: 9-20 km
    Palaišana: 3 000-10 000 ft
weapon-role-36 = Nevadāmas 127 mm raķetes konteinerā: pa pāriem vai sērijās pret transportlīdzekļiem un karaspēku klajā vietā
employment-36 =
    Tēmējiet ar raķešu tēmēkli (CCIP): tas rāda, kur nokritīs tagad izšauta raķete
    Nospiediet pārim, turiet sērijai; vislabāk no lēzena pikējuma līdz 6 km
weapon-role-37 = No Sidewinder veidota pretradara raķete: radari un SAM pozīcijas, no helikoptera vai zemu
employment-37 =
    Rādiuss: 1-10 km
    Zem 1 000 ft tā paceļas un uzbrūk radaram no augšas
# AIM-54C Phoenix
weapon-role-38 = Gaiss-gaiss, radara vadīta, liels rādiuss: līdz sešiem mērķiem vienlaikus
employment-38 =
    Rādiuss: 2-76 km, tālāk pret pretinieku
    Radars to vada pa tās trasi; pašas meklētājgalva no 10 jūras jūdzēm (PH ACT: no sliedes)
# AIM-7M Sparrow
weapon-role-39 = Gaiss-gaiss, pusaktīva radara vadība, vidējs rādiuss
employment-39 =
    Rādiuss: 1-31 km, tālāk pret pretinieku
    Turiet radara viena mērķa sekošanu līdz trāpījumam
# AIM-174B
weapon-role-40 = Gaiss-gaiss, radara vadīta, liels rādiuss
employment-40 = Rādiuss: 3-112 km, tālāk pret pretinieku
# ALARM
weapon-role-41 = Pretradara raķete ar gaidīšanas režīmu: radari un SAM pozīcijas
employment-41 =
    Darbības tālums: 9-32 km uz noķertu radaru
    Citādi tā paceļas virs punkta, 30 s karājas izpletnī un niršo uz radaru, kas ieslēdzas zemāk
# MICA IR
weapon-role-42 = Gaiss-gaiss, infrasarkanā vadība, vidējs rādiuss
employment-42 = Rādiuss: 1-22 km, tālāk pret pretinieku
# MICA EM
weapon-role-43 = Gaiss-gaiss, radara vadība, vidējs rādiuss
employment-43 = Rādiuss: 1-36 km, tālāk pret pretinieku
# AASM Hammer
weapon-role-44 = Planējošā bumba: planē uz norādīto punktu; tāluma pieaug ar nomešanas augstumu un ātrumu
employment-44 =
    Tēmēta uz konteinera punktu vai zemes fiksāciju, citādi uz galveno mērķi
    Tālums: ap 14 km zemu, līdz 55 km no liela augstuma; pretgaisa aizsardzība var to notriekt
# Meteor
weapon-role-45 = Gaiss-gaiss, radara vadīta, liels rādiuss
employment-45 = Rādiuss: 1-72 km, tālāk pret pretinieku
# ASRAAM
weapon-role-46 = Gaiss-gaiss, infrasarkanā vadība, mazs rādiuss
employment-46 = Rādiuss: 1-27 km, tālāk pret pretinieku
loadout-wingmen = PĀRINIEKI
    .facts = 1 līdz 3 MI pārinieki tajā pašā lidmašīnā ar tādu pašu bruņojumu paceļas kopā ar jums pakāpeniski (vai pievienojas gaisā) un lido V formācijā; radio izvēlne ({ KEY("RadioMenu") }) dod tiem pavēles

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Vākt izlūkdatus par mērķi, ko seko DLIR
employment-sigint =
    Izvēlieties SIGINT POD; Enter ieslēdz un izslēdz vākšanu.
    Atveriet nodalījumu un turiet izlūkošanas mērķi fiksētu DLIR, vākšanas attālumā.
    Maskēšana, atmiņa, zaudēta sekošana, laikapstākļi un aizvērtas durvis aptur vākšanu; progress tiek saglabāts katram mērķim.
    Vajadzīgais attālums un laiks atkarīgs no grūtības; progresu rāda vidējais MFD.
