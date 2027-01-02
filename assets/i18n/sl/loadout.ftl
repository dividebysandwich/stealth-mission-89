# Urejevalnik oborožitve (src/loadout.rs). Imena orožij so prava, neprevedena.

loadout-none = Nič
loadout-briefed = BRIEFING
    .facts = Oborožitev, s katero je bila misija začrtana v briefingu
loadout-own = Vaša lastna oborožitev: vrne se v naslednjih misijah te vrste s tem letalom. { loadout-briefed } povrne oborožitev misije.
loadout-clear = POČISTI
    .facts = Vsi nosilci prazni
loadout-sync = USKLADI LET
    .facts = Ostali na tej misiji, ki so še na brifingu, dobijo to letalo in to oborožitev
loadout-synced = Letalo in oborožitev od { $name }, načrtovalca misije
loadout-done = KONEC
loadout-no-hardpoints = Ni nosilcev
loadout-no-stores = To letalo ne nosi oborožitve
loadout-fantasy = Ni na pravem letalu
loadout-empty = Prazno
loadout-out-of-stock = Za to misijo ni nič na zalogi
loadout-mirror = Enako na obeh straneh
    .facts = Naloži tudi: { $station }
loadout-stores = Oborožitev
loadout-stations = Nosilci
loadout-click-drawing = Ali kliknite nosilec na risbi
loadout-needs-equipment = Misija potrebuje kamero ali posebno opremo

## Čemu služi posamezno orožje (vrste orožja od 0 do 20)

# AIM-9M Sidewinder
weapon-role-0 = Zrak-zrak, infrardeče samonavajanje, kratek doseg
# AIM-120A AMRAAM
weapon-role-1 = Zrak-zrak, radarsko samonavajanje, srednji doseg
# AGM-88A HARM
weapon-role-2 = Protiradarski izstrelek: radarji in položaji SAM
# Penguin 3 ASM
weapon-role-3 = Protiladijski izstrelek
# AGM-84A Harpoon
weapon-role-4 = Protiladijski izstrelek dolgega dosega
# AGM-65 Maverick
weapon-role-5 = TV-vodeni izstrelek: vozila, bunkerji, zgradbe
# GBU-12 Paveway
weapon-role-6 = Lasersko vodena bomba: utrjeni cilji
# Mk 20 Rockeye
weapon-role-7 = Kasetna bomba: mehki in površinski cilji
# Durandal
weapon-role-8 = Bomba za uničenje vzletne steze
# Mk 82 LDGP
weapon-role-9 = 500-funtna bomba prostega pada
# Mk 82 Snakeye
weapon-role-10 = 500-funtna zavirana bomba za nizke spuste
# Mk 20 Rockeye II
weapon-role-11 = Kasetna bomba: oklepniki in površinski cilji
# Mk 122 Fireye
weapon-role-12 = Zažigalna bomba
# CBU-72 FAE
weapon-role-13 = Termobarična bomba: površinski cilji
# Mk 35 incendiary
weapon-role-14 = Zažigalna kasetna bomba
# ISCB-1 mines
weapon-role-15 = Mine za zapiranje območja
# IR/optical camera
weapon-role-16 = Izvidniške fotografije cilja
# 1900 lb fuel tank
weapon-role-17 = Dodatno gorivo, ob spustu se prečrpa
# Special cargo
weapon-role-18 = Zaloge ali tovor za misijo
# 20 mm cannon
weapon-role-19 = Top (ni oborožitev)
# AGM-114 Hellfire
weapon-role-20 = Lasersko voden protioklepni izstrelek: leti tja, kamor gleda ciljniški pod

## Kako se posamezno orožje uporablja (dosegi v km na HUD, višine v čevljih)

employment-0 = Doseg: 1-12 km, dlje čelno
employment-1 = Doseg: 1-38 km, dlje čelno
employment-2 =
    Doseg: 9-50 km
    Izstrelitev: 5 000-20 000 ft
employment-3 =
    Doseg: 6-14 km (klasično vodenje: 13-14 km)
    Izstrelitev: 100-500 ft
employment-4 =
    Doseg: 6-41 km
    Izstrelitev: 2 000-5 000 ft
employment-5 =
    Doseg: 5-10 km
    Izstrelitev: 2 000-5 000 ft
employment-6 =
    Doseg: od 1,5 km do 2,5-kratne višine, LOCK neprekinjen (14 km z 15 000 ft, 18 km z 25 000 ft)
    Spust: 15 000-25 000 ft
employment-8 =
    Doseg: 0,9-1,3 km pred stezo
    Spust: 200-500 ft
employment-9 =
    Doseg: 5-11 km pred ciljem
    Spust: 3 000-20 000 ft
employment-12 =
    Doseg: 0,9-2,2 km pred ciljem
    Spust: 100-500 ft
employment-16 = Doseg: fotografije z 2-8 km (krajše, več nasprotnikov), nos proti cilju
employment-18 = Doseg: spust ob "Drop supplies now", znotraj 4 km od cone spusta
employment-20 =
    Doseg: 4-8 km
    Izstrelitev: 2 000-3 000 ft
employment-guided-cluster =
    Doseg: od 1,5 km do 2,5-kratne višine, LOCK neprekinjen (3,7 km s 3 000 ft, 6 km s 5 000 ft)
    Spust: 3 000-5 000 ft
employment-medium-retarded =
    Doseg: 1,1-1,6 km pred ciljem
    Spust: 300-1 000 ft
employment-low-retarded =
    Doseg: 0,9-1,3 km pred ciljem
    Spust: 200-500 ft

## Nosilci

hardpoint-left-bay = Levi prostor
hardpoint-right-bay = Desni prostor
hardpoint-left-wing-bay = Levi prostor v krilu
hardpoint-right-wing-bay = Desni prostor v krilu
hardpoint-station-1-left-wingtip = Postaja 1, leva konica krila
hardpoint-station-2-left-outer-wing = Postaja 2, levo zunanje krilo
hardpoint-station-3-left-wing = Postaja 3, levo krilo
hardpoint-station-4-left-inner-wing = Postaja 4, levo notranje krilo
hardpoint-station-5-centreline = Postaja 5, središčnica
hardpoint-station-6-right-inner-wing = Postaja 6, desno notranje krilo
hardpoint-station-7-right-wing = Postaja 7, desno krilo
hardpoint-station-8-right-outer-wing = Postaja 8, desno zunanje krilo
hardpoint-station-9-right-wingtip = Postaja 9, desna konica krila
hardpoint-station-1-left-wingtip-rail = Postaja 1, tirnica na levi konici krila
hardpoint-station-2-left-outer-pylon = Postaja 2, levi zunanji pilon
hardpoint-station-3-left-inner-pylon = Postaja 3, levi notranji pilon
hardpoint-station-4-right-inner-pylon = Postaja 4, desni notranji pilon
hardpoint-station-5-right-outer-pylon = Postaja 5, desni zunanji pilon
hardpoint-station-6-right-wingtip-rail = Postaja 6, tirnica na desni konici krila
hardpoint-tornado-left-wing-rail = Levo krilo, tirnica za Sidewinder
hardpoint-tornado-left-wing-pylon = Pilon levega krila
hardpoint-tornado-left-shoulder-forward = Leva rama, spredaj
hardpoint-tornado-left-shoulder-aft = Leva rama, zadaj
hardpoint-tornado-right-shoulder-aft = Desna rama, zadaj
hardpoint-tornado-right-shoulder-forward = Desna rama, spredaj
hardpoint-tornado-right-wing-pylon = Pilon desnega krila
hardpoint-tornado-right-wing-rail = Desno krilo, tirnica za Sidewinder
hardpoint-a10-1-left-outer-wing = Postaja 1, levo zunanje krilo
hardpoint-a10-2-left-wing = Postaja 2, levo krilo
hardpoint-a10-3-left-wing = Postaja 3, levo krilo
hardpoint-a10-4-left-centre-wing = Postaja 4, levo srednje krilo
hardpoint-a10-5-left-fuselage = Postaja 5, levi trup
hardpoint-a10-6-centreline = Postaja 6, središčnica
hardpoint-a10-7-right-fuselage = Postaja 7, desni trup
hardpoint-a10-8-right-centre-wing = Postaja 8, desno srednje krilo
hardpoint-a10-9-right-wing = Postaja 9, desno krilo
hardpoint-a10-10-right-wing = Postaja 10, desno krilo
hardpoint-a10-11-right-outer-wing = Postaja 11, desno zunanje krilo
hardpoint-av8b-1-left-rail = Postaja 1, leva tirnica Sidewinder
hardpoint-av8b-3-left-middle-wing = Postaja 3, levo krilo, sredina
hardpoint-av8b-4-left-inboard-wing = Postaja 4, levo krilo, ob trupu
hardpoint-av8b-6-right-inboard-wing = Postaja 6, desno krilo, ob trupu
hardpoint-av8b-7-right-middle-wing = Postaja 7, desno krilo, sredina
hardpoint-av8b-9-right-rail = Postaja 9, desna tirnica Sidewinder
hardpoint-f22-left-side-bay = Levi stranski prostor (Sidewinder)
hardpoint-f22-left-main-bay = Glavni prostor, leva polovica
hardpoint-f22-right-main-bay = Glavni prostor, desna polovica
hardpoint-f22-right-side-bay = Desni stranski prostor (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Postaja 4, levi prostor, zunanja
hardpoint-f35c-5-left-inner-bay = Postaja 5, levi prostor, notranja (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Postaja 7, desni prostor, notranja (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Postaja 8, desni prostor, zunanja
hardpoint-fa18e-8-right-inner-wing = Postaja 8, desno notranje krilo
hardpoint-fa18e-10-right-outer-wing = Postaja 10, desno zunanje krilo
hardpoint-fa18e-11-right-wingtip = Postaja 11, desna konica krila
hardpoint-a6-1-left-outer-wing = Postaja 1, levo zunanje krilo
hardpoint-a6-2-left-inner-wing = Postaja 2, levo notranje krilo
hardpoint-a6-4-right-inner-wing = Postaja 4, desno notranje krilo
hardpoint-a6-5-right-outer-wing = Postaja 5, desno zunanje krilo
hardpoint-f14-1a-left-shoulder = Postaja 1A, levo ramensko vodilo
hardpoint-f14-1b-left-glove = Postaja 1B, levi pilon korena krila
hardpoint-f14-2-left-nacelle = Postaja 2, leva motorna gondola
hardpoint-f14-3-left-front-tunnel = Postaja 3, sprednji tunel, levo
hardpoint-f14-4-left-rear-tunnel = Postaja 4, zadnji tunel, levo
hardpoint-f14-5-right-rear-tunnel = Postaja 5, zadnji tunel, desno
hardpoint-f14-6-right-front-tunnel = Postaja 6, sprednji tunel, desno
hardpoint-f14-7-right-nacelle = Postaja 7, desna motorna gondola
hardpoint-f14-8b-right-glove = Postaja 8B, desni pilon korena krila
hardpoint-f14-8a-right-shoulder = Postaja 8A, desno ramensko vodilo
hardpoint-f111-3a-left-rail = Postaja 3A, leva tirnica Sidewinder
hardpoint-f111-3-left-outer-wing = Postaja 3, levo zunanje krilo
hardpoint-f111-4-left-inner-wing = Postaja 4, levo notranje krilo
hardpoint-f111-5-right-inner-wing = Postaja 5, desno notranje krilo
hardpoint-f111-6-right-outer-wing = Postaja 6, desno zunanje krilo
hardpoint-f111-6a-right-rail = Postaja 6A, desna tirnica Sidewinder
hardpoint-f4-1-left-outboard = Postaja 1, levi zunanji pilon
hardpoint-f4-2a-left-outer-rail = Postaja 2A, leva zunanja tirnica Sidewinder
hardpoint-f4-2-left-inboard = Postaja 2, levi notranji pilon
hardpoint-f4-2b-left-inner-rail = Postaja 2B, leva notranja tirnica Sidewinder
hardpoint-f4-3-left-forward-well = Postaja 3, levo sprednje ležišče Sparrow
hardpoint-f4-4-left-aft-well = Postaja 4, levo zadnje ležišče Sparrow
hardpoint-f4-5-centreline = Postaja 5, središčnica
hardpoint-f4-6-right-aft-well = Postaja 6, desno zadnje ležišče Sparrow
hardpoint-f4-7-right-forward-well = Postaja 7, desno sprednje ležišče Sparrow
hardpoint-f4-8b-right-inner-rail = Postaja 8B, desna notranja tirnica Sidewinder
hardpoint-f4-8-right-inboard = Postaja 8, desni notranji pilon
hardpoint-f4-8a-right-outer-rail = Postaja 8A, desna zunanja tirnica Sidewinder
hardpoint-f4-9-right-outboard = Postaja 9, desni zunanji pilon
hardpoint-f15e-2a-left-outer-rail = Postaja 2A, leva zunanja raketna tirnica
hardpoint-f15e-2-left-wing = Postaja 2, levi krilni pilon
hardpoint-f15e-2b-left-inner-rail = Postaja 2B, leva notranja raketna tirnica
hardpoint-f15e-lcft-outer = Levi konformni rezervoar, zunanja vrsta
hardpoint-f15e-lcft-inner = Levi konformni rezervoar, notranja vrsta
hardpoint-f15e-3c-left-forward-cft = Postaja 3C, levi konformni rezervoar, sprednja raketa
hardpoint-f15e-4c-left-aft-cft = Postaja 4C, levi konformni rezervoar, zadnja raketa
hardpoint-f15e-7c-right-aft-cft = Postaja 7C, desni konformni rezervoar, zadnja raketa
hardpoint-f15e-6c-right-forward-cft = Postaja 6C, desni konformni rezervoar, sprednja raketa
hardpoint-f15e-rcft-inner = Desni konformni rezervoar, notranja vrsta
hardpoint-f15e-rcft-outer = Desni konformni rezervoar, zunanja vrsta
hardpoint-f15e-8b-right-inner-rail = Postaja 8B, desna notranja raketna tirnica
hardpoint-f15e-8-right-wing = Postaja 8, desni krilni pilon
hardpoint-f15e-8a-right-outer-rail = Postaja 8A, desna zunanja raketna tirnica
hardpoint-c5-hold = Tovorni prostor (palete za odmet)
hardpoint-ch47-cabin = Kabina (padalci)
weapon-role-21 = Zrak-zrak, infrardeče navajanje, zelo kratek doseg
employment-21 = Doseg: 1-6 km, večji od spredaj
loadout-none-in-stock = (ni na zalogi)
loadout-empties = Izprazni postajo { $stations } ob nalaganju
loadout-empties-two = Izprazni postaji { $first } in { $second } ob nalaganju
hardpoint-oh58-left-pylon = Levi nosilec orožja
hardpoint-oh58-right-pylon = Desni nosilec orožja
hardpoint-mh60r-left-outer = Levi zunanji nosilec (izstrelišče Hellfire)
hardpoint-mh60r-left-inner = Levi notranji nosilec
hardpoint-mh60r-right-inner = Desni notranji nosilec
hardpoint-typhoon-5-left-front-fuselage = Postaja 5, levi trup, spredaj
hardpoint-typhoon-6-left-rear-fuselage = Postaja 6, levi trup, zadaj
hardpoint-typhoon-7-centreline = Postaja 7, središčnica
hardpoint-typhoon-8-right-rear-fuselage = Postaja 8, desni trup, zadaj
hardpoint-typhoon-9-right-front-fuselage = Postaja 9, desni trup, spredaj
hardpoint-typhoon-10-right-inner-wing = Postaja 10, desno notranje krilo
hardpoint-typhoon-11-right-wing = Postaja 11, desno krilo
hardpoint-typhoon-12-right-wing = Postaja 12, desno krilo
hardpoint-typhoon-13-right-outer-wing = Postaja 13, desno zunanje krilo
weapon-role-22 = Strojnični kontejner: strelja kot top, vzdolž nosu
employment-22 = Doseg: do 1,5 km, 500 nabojev na kontejner
weapon-role-23 = Orožje s senzorskim vžigalnikom: štirideset skeetov strelja navzdol na vozila
employment-23 =
    Vodeno do točke, označene s ciljnim vsebnikom ob odvrženju
    Odvrženje: nad višino odprtja, nastavljeno na strani SMS (500-3.000 ft)
weapon-role-24 = Lahki torpedo: spušča se s padalom, išče pod vodo in se usmeri na podmornico
employment-24 =
    Programira se na strani WPN operaterja senzorjev: smer, zakasnitev aktivacije, vzorec iskanja
    Odvrženje: nad vodo, pod 300 ft in 100 kt
weapon-role-25 = Izstrelek za napad na kopenske cilje z razdalje: poleti do cilja, nato ga pilot vodi po sliki iskalnika
employment-25 =
    Programira se na strani SLAM: potovalna višina, razdalja vklopa iskalnika, glavni ali drugotni cilj
    Doseg: do 250 km, štirje hkrati v zraku
weapon-role-26 = Jadralna bomba: jadra do določene točke; doseg raste z višino in hitrostjo odmeta
employment-26 =
    Meri na točko vsebnika ali zemeljsko zaklepanje, sicer na glavni cilj
    Doseg: okoli 20 km nizko, do 130 km z višine; zračna obramba jo lahko sestreli
weapon-role-27 = Vaba, izstreljena iz zraka: z letalskim podpisom prileti v zračno obrambo in nase pritegne njene rakete
employment-27 =
    Leti do določene točke, nato naravnost do 10 minut
    Za cilje neškodljiva
weapon-role-28 = Padalci: skupina vojakov za odmet nad krajem, ki ga zavzamejo
employment-28 =
    Skozi vrata C-5 (dve skupini) ali po rampi CH-47 (ena skupina) nad območjem odmeta
    Skok med 500 in 1500 ft nad tlemi, pod 150 kt; večina skupine mora pristati v območju
weapon-role-29 = Taktični motilni vsebnik: skrči motene radarje na njihov doseg preboja
employment-29 =
    Nastavi se na strani JAM: za vsak vsebnik radar ali sektor, vklop ali izklop
    Motenje te naredi vidnega z večje razdalje
weapon-role-30 = Vsebnik za napad na letališča: polaga bombice za kraterje in protioklepne mine na padalih vzdolž 500 m pasu
employment-30 =
    Ostane na nosilcu in odmetava dve sekundi; letite vodoravno in nizko nad ciljem
    Z največ 1000 ft nad tlemi; trije kraterji zaprejo stezo, mine čakajo na vozila
weapon-role-31 = Nevodene 70-mm rakete v zabojniku: v parih ali rafalih proti vozilom in vojakom na odprtem
employment-31 =
    Merite z raketnim merilnikom (CCIP): kaže, kam pade raketa, izstreljena zdaj
    Pritisnite za par, držite za rafal; najbolje iz plitvega strmoglavljenja do 4 km
weapon-role-32 = Laserno vodene 70-mm rakete: vsaka leti proti laserski točki ciljnega zabojnika
employment-32 =
    Usmerite ciljni zabojnik na cilj in streljajte v smeri nosu; zavijejo proti točki
    Do 6 km; držite zabojnik na cilju do zadetka
weapon-role-33 = 1000-funtna bomba prostega pada
weapon-role-34 = 2000-funtna bomba prostega pada
weapon-role-35 = Protiradarski izstrelek: radarji in položaji SAM, na kratki razdalji
employment-35 =
    Doseg: 9-20 km
    Izstrelitev: 3 000-10 000 ft
weapon-role-36 = Nevodene 127-mm rakete v zabojniku: v parih ali rafalih proti vozilom in vojakom na odprtem
employment-36 =
    Merite z raketnim merilnikom (CCIP): kaže, kam pade raketa, izstreljena zdaj
    Pritisnite za par, držite za rafal; najbolje iz plitvega strmoglavljenja do 6 km
weapon-role-37 = Protiradarski izstrelek iz Sidewinderja: radarji in položaji SAM, s helikopterja ali z nizke višine
employment-37 =
    Doseg: 1-10 km
    Pod 1 000 ft se dvigne in strmoglavi na radar od zgoraj
# AIM-54C Phoenix
weapon-role-38 = Zrak-zrak, radarsko vodena, velik doseg: do šest ciljev hkrati
employment-38 =
    Doseg: 2-76 km, dlje čelno
    Radar jo vodi po njeni sledi; lastna glava od 10 nmi (PH ACT: že z vodila)
# AIM-7M Sparrow
weapon-role-39 = Zrak-zrak, polaktivno radarsko samonavajanje, srednji doseg
employment-39 =
    Doseg: 1-31 km, dlje čelno
    Držite radarsko sledenje enemu cilju do zadetka
# AIM-174B
weapon-role-40 = Zrak-zrak, radarsko vodena, velik doseg
employment-40 = Doseg: 3-112 km, dlje čelno
# ALARM
weapon-role-41 = Protiradarski izstrelek z načinom čakanja: radarji in položaji SAM
employment-41 =
    Doseg: 9-32 km na zaklenjen radar
    Sicer se dvigne nad točko, 30 s visi na padalu in se strmoglavi na radar, ki se vklopi spodaj
# MICA IR
weapon-role-42 = Zrak-zrak, infrardeče samonavajanje, srednji doseg
employment-42 = Doseg: 1-22 km, dlje čelno
# MICA EM
weapon-role-43 = Zrak-zrak, radarsko samonavajanje, srednji doseg
employment-43 = Doseg: 1-36 km, dlje čelno
# AASM Hammer
weapon-role-44 = Jadralna bomba: jadra do določene točke; doseg raste z višino in hitrostjo odmeta
employment-44 =
    Meri na točko vsebnika ali zemeljsko zaklepanje, sicer na glavni cilj
    Doseg: okoli 14 km nizko, do 55 km z višine; zračna obramba jo lahko sestreli
# Meteor
weapon-role-45 = Zrak-zrak, radarsko vodena, velik doseg
employment-45 = Doseg: 1-72 km, dlje čelno
# ASRAAM
weapon-role-46 = Zrak-zrak, infrardeče samonavajanje, kratek doseg
employment-46 = Doseg: 1-27 km, dlje čelno
loadout-wingmen = KRILNI PILOTI
    .facts = 1 do 3 krilni piloti UI v istem letalu z isto oborožitvijo vzletijo z vami zamaknjeno (ali se vam pridružijo v zraku) in letijo v formaciji V; radijski meni ({ KEY("RadioMenu") }) jim daje ukaze

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Zbiranje obveščevalnih podatkov o cilju, sledenem z DLIR
employment-sigint =
    Izberite SIGINT POD; Enter vklopi in izklopi zbiranje.
    Odprite prostor in držite izvidniški cilj zaklenjen v DLIR, v dosegu zbiranja.
    Zakritje, pomnilnik, izgubljeno sledenje, vreme in zaprta vrata prekinejo zbiranje; napredek se ohrani za vsak cilj.
    Potrebni doseg in čas sta odvisna od težavnosti; napredek kaže srednji MFD.
