# Uređivač naoružanja (src/loadout.rs). Nazivi oružja su pravi, neprevedeni.

loadout-none = Nema
loadout-briefed = BRIEFING
    .facts = Teret predviđen briefingom misije
loadout-own = Vaše vlastito naoružanje: vraća se u sljedećim misijama ove vrste s ovim zrakoplovom. { loadout-briefed } vraća naoružanje misije.
loadout-clear = ISPRAZNI
    .facts = Svi nosači prazni
loadout-sync = USKLADI LET
    .facts = Ostali na ovoj misiji koji su još na brifingu dobivaju ovaj zrakoplov i ovo naoružanje
loadout-synced = Zrakoplov i naoružanje od { $name }, planera misije
loadout-done = GOTOVO
loadout-no-hardpoints = Nema nosača
loadout-no-stores = Ovaj zrakoplov ne nosi teret
loadout-fantasy = Ne postoji na stvarnom zrakoplovu
loadout-empty = Prazno
loadout-out-of-stock = Nema zaliha za ovu misiju
loadout-mirror = Isto na obje strane
    .facts = Puni i { $station }
loadout-stores = Teret
loadout-stations = Nosači
loadout-click-drawing = Ili kliknite nosač na crtežu
loadout-needs-equipment = Misija treba svoju kameru ili posebnu opremu

## Čemu služi koje oružje (vrste oružja 0 do 20)

# AIM-9M Sidewinder
weapon-role-0 = Zrak-zrak, infracrveno samonavođenje, kratki domet
# AIM-120A AMRAAM
weapon-role-1 = Zrak-zrak, radarsko samonavođenje, srednji domet
# AGM-88A HARM
weapon-role-2 = Proturadarski projektil: radari i SAM položaji
# Penguin 3 ASM
weapon-role-3 = Protubrodski projektil
# AGM-84A Harpoon
weapon-role-4 = Protubrodski projektil dugog dometa
# AGM-65 Maverick
weapon-role-5 = TV navođeni projektil: vozila, bunkeri, zgrade
# GBU-12 Paveway
weapon-role-6 = Laserski navođena bomba: ojačani ciljevi
# Mk 20 Rockeye
weapon-role-7 = Kasetna bomba: meki i površinski ciljevi
# Durandal
weapon-role-8 = Bomba za probijanje piste
# Mk 82 LDGP
weapon-role-9 = Bomba slobodnog pada od 500 lb
# Mk 82 Snakeye
weapon-role-10 = Kočena bomba od 500 lb za otpuštanje s niske visine
# Mk 20 Rockeye II
weapon-role-11 = Kasetna bomba: oklopna vozila i površinski ciljevi
# Mk 122 Fireye
weapon-role-12 = Zapaljiva bomba
# CBU-72 FAE
weapon-role-13 = Eksploziv gorivo-zrak: površinski ciljevi
# Mk 35 incendiary
weapon-role-14 = Zapaljiva kasetna bomba
# ISCB-1 mines
weapon-role-15 = Mine za zabranu prolaza
# IR/optical camera
weapon-role-16 = Izviđačke fotografije cilja
# 1900 lb fuel tank
weapon-role-17 = Dodatno gorivo, prebacuje se pri otpuštanju
# Special cargo
weapon-role-18 = Zalihe ili teret za misiju
# 20 mm cannon
weapon-role-19 = Top (nije teret)
# AGM-114 Hellfire
weapon-role-20 = Laserski navođen protuoklopni projektil: leti tamo kamo gleda ciljnički pod

## Kako se koje oružje koristi (dometi u km HUD-a, visine u stopama)

employment-0 = Domet: 1-12 km, dalje čeono
employment-1 = Domet: 1-38 km, dalje čeono
employment-2 =
    Domet: 9-50 km
    Lansiranje: 5.000-20.000 ft
employment-3 =
    Domet: 6-14 km (klasično navođenje: 13-14 km)
    Lansiranje: 100-500 ft
employment-4 =
    Domet: 6-41 km
    Lansiranje: 2.000-5.000 ft
employment-5 =
    Domet: 5-10 km
    Lansiranje: 2.000-5.000 ft
employment-6 =
    Domet: od 1,5 km do 2,5 puta visine, LOCK stabilan (14 km s 15.000 ft, 18 km s 25.000 ft)
    Otpuštanje: 15.000-25.000 ft
employment-8 =
    Domet: 0,9-1,3 km prije piste
    Otpuštanje: 200-500 ft
employment-9 =
    Domet: 5-11 km prije cilja
    Otpuštanje: 3.000-20.000 ft
employment-12 =
    Domet: 0,9-2,2 km prije cilja
    Otpuštanje: 100-500 ft
employment-16 = Domet: fotografije s 2-8 km (što više protivnika, to bliže), nos na cilj
employment-18 = Domet: otpustite na "Drop supplies now", unutar 4 km od zone otpuštanja
employment-20 =
    Domet: 4-8 km
    Lansiranje: 2.000-3.000 ft
employment-guided-cluster =
    Domet: od 1,5 km do 2,5 puta visine, LOCK stabilan (3,7 km s 3.000 ft, 6 km s 5.000 ft)
    Otpuštanje: 3.000-5.000 ft
employment-medium-retarded =
    Domet: 1,1-1,6 km prije cilja
    Otpuštanje: 300-1.000 ft
employment-low-retarded =
    Domet: 0,9-1,3 km prije cilja
    Otpuštanje: 200-500 ft

## Nosači

hardpoint-left-bay = Lijevi odjeljak
hardpoint-right-bay = Desni odjeljak
hardpoint-left-wing-bay = Odjeljak lijevog krila
hardpoint-right-wing-bay = Odjeljak desnog krila
hardpoint-station-1-left-wingtip = Nosač 1, vrh lijevog krila
hardpoint-station-2-left-outer-wing = Nosač 2, lijevo vanjsko krilo
hardpoint-station-3-left-wing = Nosač 3, lijevo krilo
hardpoint-station-4-left-inner-wing = Nosač 4, lijevo unutarnje krilo
hardpoint-station-5-centreline = Nosač 5, središnja os
hardpoint-station-6-right-inner-wing = Nosač 6, desno unutarnje krilo
hardpoint-station-7-right-wing = Nosač 7, desno krilo
hardpoint-station-8-right-outer-wing = Nosač 8, desno vanjsko krilo
hardpoint-station-9-right-wingtip = Nosač 9, vrh desnog krila
hardpoint-station-1-left-wingtip-rail = Nosač 1, tračnica na vrhu lijevog krila
hardpoint-station-2-left-outer-pylon = Nosač 2, lijevi vanjski pilon
hardpoint-station-3-left-inner-pylon = Nosač 3, lijevi unutarnji pilon
hardpoint-station-4-right-inner-pylon = Nosač 4, desni unutarnji pilon
hardpoint-station-5-right-outer-pylon = Nosač 5, desni vanjski pilon
hardpoint-station-6-right-wingtip-rail = Nosač 6, tračnica na vrhu desnog krila
hardpoint-tornado-left-wing-rail = Lijevo krilo, tračnica za Sidewinder
hardpoint-tornado-left-wing-pylon = Pilon lijevog krila
hardpoint-tornado-left-shoulder-forward = Lijevo rame, naprijed
hardpoint-tornado-left-shoulder-aft = Lijevo rame, straga
hardpoint-tornado-right-shoulder-aft = Desno rame, straga
hardpoint-tornado-right-shoulder-forward = Desno rame, naprijed
hardpoint-tornado-right-wing-pylon = Pilon desnog krila
hardpoint-tornado-right-wing-rail = Desno krilo, tračnica za Sidewinder
hardpoint-a10-1-left-outer-wing = Nosač 1, lijevo vanjsko krilo
hardpoint-a10-2-left-wing = Nosač 2, lijevo krilo
hardpoint-a10-3-left-wing = Nosač 3, lijevo krilo
hardpoint-a10-4-left-centre-wing = Nosač 4, lijevo središnje krilo
hardpoint-a10-5-left-fuselage = Nosač 5, lijevi trup
hardpoint-a10-6-centreline = Nosač 6, središnja os
hardpoint-a10-7-right-fuselage = Nosač 7, desni trup
hardpoint-a10-8-right-centre-wing = Nosač 8, desno središnje krilo
hardpoint-a10-9-right-wing = Nosač 9, desno krilo
hardpoint-a10-10-right-wing = Nosač 10, desno krilo
hardpoint-a10-11-right-outer-wing = Nosač 11, desno vanjsko krilo
hardpoint-av8b-1-left-rail = Nosač 1, lijeva Sidewinder tračnica
hardpoint-av8b-3-left-middle-wing = Nosač 3, lijevo krilo, sredina
hardpoint-av8b-4-left-inboard-wing = Nosač 4, lijevo krilo, uz trup
hardpoint-av8b-6-right-inboard-wing = Nosač 6, desno krilo, uz trup
hardpoint-av8b-7-right-middle-wing = Nosač 7, desno krilo, sredina
hardpoint-av8b-9-right-rail = Nosač 9, desna Sidewinder tračnica
hardpoint-f22-left-side-bay = Lijevi bočni odjeljak (Sidewinder)
hardpoint-f22-left-main-bay = Glavni odjeljak, lijeva polovica
hardpoint-f22-right-main-bay = Glavni odjeljak, desna polovica
hardpoint-f22-right-side-bay = Desni bočni odjeljak (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Nosač 4, lijevi odjeljak, vanjski
hardpoint-f35c-5-left-inner-bay = Nosač 5, lijevi odjeljak, unutarnji (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Nosač 7, desni odjeljak, unutarnji (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Nosač 8, desni odjeljak, vanjski
hardpoint-fa18e-8-right-inner-wing = Nosač 8, desno unutarnje krilo
hardpoint-fa18e-10-right-outer-wing = Nosač 10, desno vanjsko krilo
hardpoint-fa18e-11-right-wingtip = Nosač 11, vrh desnog krila
hardpoint-a6-1-left-outer-wing = Nosač 1, lijevo vanjsko krilo
hardpoint-a6-2-left-inner-wing = Nosač 2, lijevo unutarnje krilo
hardpoint-a6-4-right-inner-wing = Nosač 4, desno unutarnje krilo
hardpoint-a6-5-right-outer-wing = Nosač 5, desno vanjsko krilo
hardpoint-f14-1a-left-shoulder = Nosač 1A, lijeva bočna tračnica
hardpoint-f14-1b-left-glove = Nosač 1B, lijevi pilon korijena krila
hardpoint-f14-2-left-nacelle = Nosač 2, lijeva gondola motora
hardpoint-f14-3-left-front-tunnel = Nosač 3, prednji tunel, lijevo
hardpoint-f14-4-left-rear-tunnel = Nosač 4, stražnji tunel, lijevo
hardpoint-f14-5-right-rear-tunnel = Nosač 5, stražnji tunel, desno
hardpoint-f14-6-right-front-tunnel = Nosač 6, prednji tunel, desno
hardpoint-f14-7-right-nacelle = Nosač 7, desna gondola motora
hardpoint-f14-8b-right-glove = Nosač 8B, desni pilon korijena krila
hardpoint-f14-8a-right-shoulder = Nosač 8A, desna bočna tračnica
hardpoint-f111-3a-left-rail = Nosač 3A, lijeva Sidewinder tračnica
hardpoint-f111-3-left-outer-wing = Nosač 3, lijevo vanjsko krilo
hardpoint-f111-4-left-inner-wing = Nosač 4, lijevo unutarnje krilo
hardpoint-f111-5-right-inner-wing = Nosač 5, desno unutarnje krilo
hardpoint-f111-6-right-outer-wing = Nosač 6, desno vanjsko krilo
hardpoint-f111-6a-right-rail = Nosač 6A, desna Sidewinder tračnica
hardpoint-f4-1-left-outboard = Nosač 1, lijevi vanjski pilon
hardpoint-f4-2a-left-outer-rail = Nosač 2A, lijeva vanjska Sidewinder tračnica
hardpoint-f4-2-left-inboard = Nosač 2, lijevi unutarnji pilon
hardpoint-f4-2b-left-inner-rail = Nosač 2B, lijeva unutarnja Sidewinder tračnica
hardpoint-f4-3-left-forward-well = Nosač 3, lijevo prednje ležište Sparrow
hardpoint-f4-4-left-aft-well = Nosač 4, lijevo stražnje ležište Sparrow
hardpoint-f4-5-centreline = Nosač 5, središnja os
hardpoint-f4-6-right-aft-well = Nosač 6, desno stražnje ležište Sparrow
hardpoint-f4-7-right-forward-well = Nosač 7, desno prednje ležište Sparrow
hardpoint-f4-8b-right-inner-rail = Nosač 8B, desna unutarnja Sidewinder tračnica
hardpoint-f4-8-right-inboard = Nosač 8, desni unutarnji pilon
hardpoint-f4-8a-right-outer-rail = Nosač 8A, desna vanjska Sidewinder tračnica
hardpoint-f4-9-right-outboard = Nosač 9, desni vanjski pilon
hardpoint-f15e-2a-left-outer-rail = Nosač 2A, lijeva vanjska raketna tračnica
hardpoint-f15e-2-left-wing = Nosač 2, lijevi krilni pilon
hardpoint-f15e-2b-left-inner-rail = Nosač 2B, lijeva unutarnja raketna tračnica
hardpoint-f15e-lcft-outer = Lijevi konformni spremnik, vanjski red
hardpoint-f15e-lcft-inner = Lijevi konformni spremnik, unutarnji red
hardpoint-f15e-3c-left-forward-cft = Nosač 3C, lijevi konformni spremnik, prednja raketa
hardpoint-f15e-4c-left-aft-cft = Nosač 4C, lijevi konformni spremnik, stražnja raketa
hardpoint-f15e-7c-right-aft-cft = Nosač 7C, desni konformni spremnik, stražnja raketa
hardpoint-f15e-6c-right-forward-cft = Nosač 6C, desni konformni spremnik, prednja raketa
hardpoint-f15e-rcft-inner = Desni konformni spremnik, unutarnji red
hardpoint-f15e-rcft-outer = Desni konformni spremnik, vanjski red
hardpoint-f15e-8b-right-inner-rail = Nosač 8B, desna unutarnja raketna tračnica
hardpoint-f15e-8-right-wing = Nosač 8, desni krilni pilon
hardpoint-f15e-8a-right-outer-rail = Nosač 8A, desna vanjska raketna tračnica
hardpoint-c5-hold = Teretni prostor (palete za izbacivanje)
hardpoint-ch47-cabin = Kabina (padobranci)
weapon-role-21 = Zrak-zrak, infracrveno navođenje, vrlo kratak domet
employment-21 = Domet: 1-6 km, veći sprijeda
loadout-none-in-stock = (nema na zalihi)
loadout-empties = Prazni postaju { $stations } pri utovaru
loadout-empties-two = Prazni postaje { $first } i { $second } pri utovaru
hardpoint-oh58-left-pylon = Lijevi nosač oružja
hardpoint-oh58-right-pylon = Desni nosač oružja
hardpoint-mh60r-left-outer = Lijevi vanjski nosač (lanser Hellfire)
hardpoint-mh60r-left-inner = Lijevi unutarnji nosač
hardpoint-mh60r-right-inner = Desni unutarnji nosač
hardpoint-typhoon-5-left-front-fuselage = Nosač 5, lijevi trup, naprijed
hardpoint-typhoon-6-left-rear-fuselage = Nosač 6, lijevi trup, straga
hardpoint-typhoon-7-centreline = Nosač 7, središnja os
hardpoint-typhoon-8-right-rear-fuselage = Nosač 8, desni trup, straga
hardpoint-typhoon-9-right-front-fuselage = Nosač 9, desni trup, naprijed
hardpoint-typhoon-10-right-inner-wing = Nosač 10, desno unutarnje krilo
hardpoint-typhoon-11-right-wing = Nosač 11, desno krilo
hardpoint-typhoon-12-right-wing = Nosač 12, desno krilo
hardpoint-typhoon-13-right-outer-wing = Nosač 13, desno vanjsko krilo
weapon-role-22 = Kontejner s mitraljezom: puca kao top, uzduž nosa
employment-22 = Domet: do 1,5 km, 500 metaka po kontejneru
weapon-role-23 = Oružje sa senzorskim upaljačem: četrdeset skeetova puca prema vozilima ispod
employment-23 =
    Navodi se na točku označenu ciljničkim kontejnerom pri odbacivanju
    Odbacivanje: iznad visine otvaranja zadane na stranici SMS (500-3.000 ft)
weapon-role-24 = Lako torpedo: spušta se padobranom, traži pod vodom i navodi se na podmornicu
employment-24 =
    Programira se na stranici WPN operatera senzora: kurs, kašnjenje aktivacije, obrazac pretraživanja
    Ispuštanje: iznad vode, ispod 300 ft i 100 kt
weapon-role-25 = Projektil za napad na kopnene ciljeve s udaljenosti: leti do cilja, a zatim ga pilot navodi prema slici tražila
employment-25 =
    Programira se na stranici SLAM: visina krstarenja, udaljenost uključivanja tražila, glavni ili sporedni cilj
    Domet: do 250 km, četiri istodobno u zraku
weapon-role-26 = Klizna bomba: klizi do označene točke; domet raste s visinom i brzinom odbacivanja
employment-26 =
    Cilja točku kontejnera ili zemaljsko zaključavanje, inače primarni cilj
    Domet: oko 20 km nisko, do 130 km s visine; protuzračna obrana može je oboriti
weapon-role-27 = Mamac lansiran iz zraka: s potpisom zrakoplova uleti u protuzračnu obranu i privuče njene projektile
employment-27 =
    Leti do označene točke, zatim ravno do 10 minuta
    Bezopasan za ciljeve
weapon-role-28 = Padobranci: skupina vojnika za desant nad mjestom koje zauzimaju
employment-28 =
    Kroz vrata C-5 (dvije skupine) ili rampu CH-47 (jedna skupina) iznad zone desanta
    Skok između 500 i 1500 ft iznad tla, ispod 150 kt; većina skupine mora sletjeti u zonu
weapon-role-29 = Taktički kontejner za ometanje: svodi ometane radare na njihov domet probijanja
employment-29 =
    Postavlja se na stranici JAM: za svaki kontejner radar ili sektor, uključeno ili isključeno
    Ometanje te čini vidljivim s veće udaljenosti
weapon-role-30 = Spremnik za napad na aerodrome: polaže bombice za kratere i protuoklopne mine na padobranima duž pojasa od 500 m
employment-30 =
    Ostaje na nosaču i izbacuje dvije sekunde; letite vodoravno i nisko iznad cilja
    S najviše 1000 ft iznad tla; tri kratera zatvaraju stazu, mine čekaju vozila
weapon-role-31 = Nevođene rakete od 70 mm u lanseru: u parovima ili salvama protiv vozila i vojnika na otvorenom
employment-31 =
    Ciljajte raketnim ciljnikom (CCIP): pokazuje gdje pada raketa ispaljena sada
    Pritisnite za par, držite za salvu; najbolje iz plitkog obrušavanja unutar 4 km
weapon-role-32 = Laserski vođene rakete od 70 mm: svaka leti prema laserskoj točki ciljničkog kontejnera
employment-32 =
    Usmjerite ciljnički kontejner na cilj i pucajte duž nosa; skreću prema točki
    Do 6 km; držite kontejner na cilju do pogotka
weapon-role-33 = Bomba slobodnog pada od 1000 lb
weapon-role-34 = Bomba slobodnog pada od 2000 lb
weapon-role-35 = Proturadarski projektil: radari i SAM položaji, na kratkoj udaljenosti
employment-35 =
    Domet: 9-20 km
    Lansiranje: 3.000-10.000 ft
weapon-role-36 = Nevođene rakete od 127 mm u lanseru: u parovima ili salvama protiv vozila i vojnika na otvorenom
employment-36 =
    Ciljajte raketnim ciljnikom (CCIP): pokazuje gdje pada raketa ispaljena sada
    Pritisnite za par, držite za salvu; najbolje iz plitkog obrušavanja unutar 6 km
weapon-role-37 = Proturadarski projektil od Sidewindera: radari i SAM položaji, iz helikoptera ili s male visine
employment-37 =
    Domet: 1-10 km
    Ispod 1.000 ft se uspne i obruši na radar odozgo
# AIM-54C Phoenix
weapon-role-38 = Zrak-zrak, radarski vođen, veliki domet: do šest ciljeva odjednom
employment-38 =
    Domet: 2-76 km, dalje čeono
    Radar ga vodi po njegovom tragu; vlastita glava od 10 nmi (PH ACT: odmah s tračnice)
# AIM-7M Sparrow
weapon-role-39 = Zrak-zrak, poluaktivno radarsko samonavođenje, srednji domet
employment-39 =
    Domet: 1-31 km, dalje čeono
    Držite radarsko praćenje jednog cilja do pogotka
# AIM-174B
weapon-role-40 = Zrak-zrak, radarski vođen, veliki domet
employment-40 = Domet: 3-112 km, dalje čeono
# ALARM
weapon-role-41 = Proturadarski projektil s načinom čekanja: radari i SAM položaji
employment-41 =
    Domet: 9-32 km na zaključani radar
    Inače se penje iznad točke, visi 30 s na padobranu i obrušava se na radar koji se uključi ispod
# MICA IR
weapon-role-42 = Zrak-zrak, infracrveno samonavođenje, srednji domet
employment-42 = Domet: 1-22 km, dalje čeono
# MICA EM
weapon-role-43 = Zrak-zrak, radarsko samonavođenje, srednji domet
employment-43 = Domet: 1-36 km, dalje čeono
# AASM Hammer
weapon-role-44 = Klizna bomba: klizi do označene točke; domet raste s visinom i brzinom odbacivanja
employment-44 =
    Cilja točku kontejnera ili zemaljsko zaključavanje, inače primarni cilj
    Domet: oko 14 km nisko, do 55 km s visine; protuzračna obrana može je oboriti
# Meteor
weapon-role-45 = Zrak-zrak, radarski vođen, veliki domet
employment-45 = Domet: 1-72 km, dalje čeono
# ASRAAM
weapon-role-46 = Zrak-zrak, infracrveno samonavođenje, kratki domet
employment-46 = Domet: 1-27 km, dalje čeono
loadout-wingmen = PRATITELJI
    .facts = 1 do 3 UI pratitelja u istom zrakoplovu s istim naoružanjem polijeću s vama stupnjevito (ili vam se pridružuju u zraku) i lete u formaciji V; radijski izbornik ({ KEY("RadioMenu") }) im daje zapovijedi

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Prikupljanje obavještajnih podataka o cilju praćenom DLIR-om
employment-sigint =
    Odaberite SIGINT POD; Enter uključuje i isključuje prikupljanje.
    Otvorite odjeljak i držite izviđački cilj zaključan u DLIR-u, u dometu prikupljanja.
    Maskiranje, memorija, izgubljeno praćenje, vrijeme i zatvorena vrata prekidaju prikupljanje; napredak se čuva za svaki cilj.
    Potrebni domet i vrijeme ovise o težini; napredak prikazuje srednji MFD.
