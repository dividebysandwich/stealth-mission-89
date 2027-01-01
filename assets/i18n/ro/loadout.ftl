# Editorul de armament (src/loadout.rs). Numele armelor sunt cele reale, netraduse.

loadout-none = Niciuna
loadout-briefed = BRIEFING
    .facts = Încărcăturile cu care a fost planificată misiunea
loadout-own = Armamentul tău: revine la următoarele misiuni de acest fel cu acest avion. { loadout-briefed } readuce armamentul misiunii.
loadout-clear = GOLEȘTE
    .facts = Toate punctele de armare goale
loadout-sync = SINCRONIZEAZĂ ZBORUL
    .facts = Ceilalți din această misiune aflați încă la briefing primesc această aeronavă și acest armament
loadout-synced = Aeronavă și armament de la { $name }, planificatorul misiunii
loadout-done = GATA
loadout-no-hardpoints = Niciun punct de armare
loadout-no-stores = Această aeronavă nu poartă încărcături
loadout-fantasy = Nu există pe aeronava reală
loadout-empty = Gol
loadout-out-of-stock = Niciuna în stoc pentru această misiune
loadout-mirror = La fel pe ambele părți
    .facts = Încarcă și { $station }
loadout-stores = Încărcături
loadout-stations = Puncte de acroșare
loadout-click-drawing = Sau faceți clic pe un punct pe desen
loadout-needs-equipment = Misiunea are nevoie de camera sau de echipamentul ei special

## La ce folosește fiecare armă (tipurile de armă 0 până la 20)

# AIM-9M Sidewinder
weapon-role-0 = Aer-aer, ghidare în infraroșu, rază scurtă
# AIM-120A AMRAAM
weapon-role-1 = Aer-aer, ghidare radar, rază medie
# AGM-88A HARM
weapon-role-2 = Rachetă antiradiație: radare și situri SAM
# Penguin 3 ASM
weapon-role-3 = Rachetă antinavă
# AGM-84A Harpoon
weapon-role-4 = Rachetă antinavă cu rază lungă
# AGM-65 Maverick
weapon-role-5 = Rachetă ghidată TV: vehicule, buncăre, clădiri
# GBU-12 Paveway
weapon-role-6 = Bombă ghidată cu laser: ținte întărite
# Mk 20 Rockeye
weapon-role-7 = Bombă cu dispersie: ținte ușoare și de suprafață
# Durandal
weapon-role-8 = Bombă pentru craterizarea pistei
# Mk 82 LDGP
weapon-role-9 = Bombă cu cădere liberă de 500 lb
# Mk 82 Snakeye
weapon-role-10 = Bombă frânată de 500 lb pentru lansări la joasă înălțime
# Mk 20 Rockeye II
weapon-role-11 = Bombă cu dispersie: blindate și ținte de suprafață
# Mk 122 Fireye
weapon-role-12 = Bombă incendiară
# CBU-72 FAE
weapon-role-13 = Explozibil combustibil-aer: ținte de suprafață
# Mk 35 incendiary
weapon-role-14 = Bombă incendiară cu dispersie
# ISCB-1 mines
weapon-role-15 = Mine pentru interzicerea zonei
# IR/optical camera
weapon-role-16 = Fotografii de recunoaștere ale țintei
# 1900 lb fuel tank
weapon-role-17 = Combustibil suplimentar, transferat la lansare
# Special cargo
weapon-role-18 = Provizii sau încărcătură pentru misiune
# 20 mm cannon
weapon-role-19 = Tunul (nu este o încărcătură)
# AGM-114 Hellfire
weapon-role-20 = Rachetă antitanc ghidată cu laser: zboară acolo unde privește nacela de desemnare

## Cum se folosește fiecare armă (distanțe în km pe HUD, înălțimi în picioare)

employment-0 = Distanță: 1-12 km, mai mare din față
employment-1 = Distanță: 1-38 km, mai mare din față
employment-2 =
    Distanță: 9-50 km
    Lansare: 5 000-20 000 ft
employment-3 =
    Distanță: 6-14 km (ghidare clasică: 13-14 km)
    Lansare: 100-500 ft
employment-4 =
    Distanță: 6-41 km
    Lansare: 2 000-5 000 ft
employment-5 =
    Distanță: 5-10 km
    Lansare: 2 000-5 000 ft
employment-6 =
    Distanță: de la 1,5 km la de 2,5 ori înălțimea, LOCK stabil (14 km de la 15 000 ft, 18 km de la 25 000 ft)
    Lansare: 15 000-25 000 ft
employment-8 =
    Distanță: 0,9-1,3 km înaintea pistei
    Lansare: 200-500 ft
employment-9 =
    Distanță: 5-11 km înaintea țintei
    Lansare: 3 000-20 000 ft
employment-12 =
    Distanță: 0,9-2,2 km înaintea țintei
    Lansare: 100-500 ft
employment-16 = Distanță: fotografii de la 2-8 km (cu cât mai aproape, cu atât mai mulți adversari), botul spre țintă
employment-18 = Distanță: lansați la "Drop supplies now", la mai puțin de 4 km de zona de lansare
employment-20 =
    Distanță: 4-8 km
    Lansare: 2 000-3 000 ft
employment-guided-cluster =
    Distanță: de la 1,5 km la de 2,5 ori înălțimea, LOCK stabil (3,7 km de la 3 000 ft, 6 km de la 5 000 ft)
    Lansare: 3 000-5 000 ft
employment-medium-retarded =
    Distanță: 1,1-1,6 km înaintea țintei
    Lansare: 300-1 000 ft
employment-low-retarded =
    Distanță: 0,9-1,3 km înaintea țintei
    Lansare: 200-500 ft

## Puncte de armare

hardpoint-left-bay = Compartiment stânga
hardpoint-right-bay = Compartiment dreapta
hardpoint-left-wing-bay = Compartiment aripă stânga
hardpoint-right-wing-bay = Compartiment aripă dreapta
hardpoint-station-1-left-wingtip = Stația 1, vârf de aripă stânga
hardpoint-station-2-left-outer-wing = Stația 2, aripa stângă exterioară
hardpoint-station-3-left-wing = Stația 3, aripa stângă
hardpoint-station-4-left-inner-wing = Stația 4, aripa stângă interioară
hardpoint-station-5-centreline = Stația 5, axul median
hardpoint-station-6-right-inner-wing = Stația 6, aripa dreaptă interioară
hardpoint-station-7-right-wing = Stația 7, aripa dreaptă
hardpoint-station-8-right-outer-wing = Stația 8, aripa dreaptă exterioară
hardpoint-station-9-right-wingtip = Stația 9, vârf de aripă dreapta
hardpoint-station-1-left-wingtip-rail = Stația 1, șină de vârf de aripă stânga
hardpoint-station-2-left-outer-pylon = Stația 2, pilon exterior stânga
hardpoint-station-3-left-inner-pylon = Stația 3, pilon interior stânga
hardpoint-station-4-right-inner-pylon = Stația 4, pilon interior dreapta
hardpoint-station-5-right-outer-pylon = Stația 5, pilon exterior dreapta
hardpoint-station-6-right-wingtip-rail = Stația 6, șină de vârf de aripă dreapta
hardpoint-tornado-left-wing-rail = Aripa stângă, șină Sidewinder
hardpoint-tornado-left-wing-pylon = Pilon aripă stânga
hardpoint-tornado-left-shoulder-forward = Umăr stânga, față
hardpoint-tornado-left-shoulder-aft = Umăr stânga, spate
hardpoint-tornado-right-shoulder-aft = Umăr dreapta, spate
hardpoint-tornado-right-shoulder-forward = Umăr dreapta, față
hardpoint-tornado-right-wing-pylon = Pilon aripă dreapta
hardpoint-tornado-right-wing-rail = Aripa dreaptă, șină Sidewinder
hardpoint-a10-1-left-outer-wing = Stația 1, aripa stângă exterioară
hardpoint-a10-2-left-wing = Stația 2, aripa stângă
hardpoint-a10-3-left-wing = Stația 3, aripa stângă
hardpoint-a10-4-left-centre-wing = Stația 4, aripa stângă centrală
hardpoint-a10-5-left-fuselage = Stația 5, fuzelaj stânga
hardpoint-a10-6-centreline = Stația 6, axul median
hardpoint-a10-7-right-fuselage = Stația 7, fuzelaj dreapta
hardpoint-a10-8-right-centre-wing = Stația 8, aripa dreaptă centrală
hardpoint-a10-9-right-wing = Stația 9, aripa dreaptă
hardpoint-a10-10-right-wing = Stația 10, aripa dreaptă
hardpoint-a10-11-right-outer-wing = Stația 11, aripa dreaptă exterioară
hardpoint-av8b-1-left-rail = Stația 1, șină Sidewinder stânga
hardpoint-av8b-3-left-middle-wing = Stația 3, aripa stângă, mijloc
hardpoint-av8b-4-left-inboard-wing = Stația 4, aripa stângă, interior
hardpoint-av8b-6-right-inboard-wing = Stația 6, aripa dreaptă, interior
hardpoint-av8b-7-right-middle-wing = Stația 7, aripa dreaptă, mijloc
hardpoint-av8b-9-right-rail = Stația 9, șină Sidewinder dreapta
hardpoint-f22-left-side-bay = Compartiment lateral stânga (Sidewinder)
hardpoint-f22-left-main-bay = Compartiment principal, jumătatea stângă
hardpoint-f22-right-main-bay = Compartiment principal, jumătatea dreaptă
hardpoint-f22-right-side-bay = Compartiment lateral dreapta (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Stația 4, compartiment stânga, exterioară
hardpoint-f35c-5-left-inner-bay = Stația 5, compartiment stânga, interioară (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Stația 7, compartiment dreapta, interioară (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Stația 8, compartiment dreapta, exterioară
hardpoint-fa18e-8-right-inner-wing = Stația 8, aripa dreaptă interioară
hardpoint-fa18e-10-right-outer-wing = Stația 10, aripa dreaptă exterioară
hardpoint-fa18e-11-right-wingtip = Stația 11, vârf de aripă dreapta
hardpoint-a6-1-left-outer-wing = Stația 1, aripa stângă exterioară
hardpoint-a6-2-left-inner-wing = Stația 2, aripa stângă interioară
hardpoint-a6-4-right-inner-wing = Stația 4, aripa dreaptă interioară
hardpoint-a6-5-right-outer-wing = Stația 5, aripa dreaptă exterioară
hardpoint-f14-1a-left-shoulder = Stația 1A, șina de umăr stângă
hardpoint-f14-1b-left-glove = Stația 1B, pilonul stâng al rădăcinii aripii
hardpoint-f14-2-left-nacelle = Stația 2, nacela stângă
hardpoint-f14-3-left-front-tunnel = Stația 3, tunelul din față, stânga
hardpoint-f14-4-left-rear-tunnel = Stația 4, tunelul din spate, stânga
hardpoint-f14-5-right-rear-tunnel = Stația 5, tunelul din spate, dreapta
hardpoint-f14-6-right-front-tunnel = Stația 6, tunelul din față, dreapta
hardpoint-f14-7-right-nacelle = Stația 7, nacela dreaptă
hardpoint-f14-8b-right-glove = Stația 8B, pilonul drept al rădăcinii aripii
hardpoint-f14-8a-right-shoulder = Stația 8A, șina de umăr dreaptă
hardpoint-f111-3a-left-rail = Stația 3A, șină Sidewinder stânga
hardpoint-f111-3-left-outer-wing = Stația 3, aripa stângă exterioară
hardpoint-f111-4-left-inner-wing = Stația 4, aripa stângă interioară
hardpoint-f111-5-right-inner-wing = Stația 5, aripa dreaptă interioară
hardpoint-f111-6-right-outer-wing = Stația 6, aripa dreaptă exterioară
hardpoint-f111-6a-right-rail = Stația 6A, șină Sidewinder dreapta
hardpoint-f4-1-left-outboard = Stația 1, pilonul exterior stâng
hardpoint-f4-2a-left-outer-rail = Stația 2A, șina Sidewinder exterioară stângă
hardpoint-f4-2-left-inboard = Stația 2, pilonul interior stâng
hardpoint-f4-2b-left-inner-rail = Stația 2B, șina Sidewinder interioară stângă
hardpoint-f4-3-left-forward-well = Stația 3, locașul Sparrow anterior stâng
hardpoint-f4-4-left-aft-well = Stația 4, locașul Sparrow posterior stâng
hardpoint-f4-5-centreline = Stația 5, axul median
hardpoint-f4-6-right-aft-well = Stația 6, locașul Sparrow posterior drept
hardpoint-f4-7-right-forward-well = Stația 7, locașul Sparrow anterior drept
hardpoint-f4-8b-right-inner-rail = Stația 8B, șina Sidewinder interioară dreaptă
hardpoint-f4-8-right-inboard = Stația 8, pilonul interior drept
hardpoint-f4-8a-right-outer-rail = Stația 8A, șina Sidewinder exterioară dreaptă
hardpoint-f4-9-right-outboard = Stația 9, pilonul exterior drept
hardpoint-f15e-2a-left-outer-rail = Stația 2A, șina de rachetă exterioară stângă
hardpoint-f15e-2-left-wing = Stația 2, pilonul aripii stângi
hardpoint-f15e-2b-left-inner-rail = Stația 2B, șina de rachetă interioară stângă
hardpoint-f15e-lcft-outer = Rezervorul conformal stâng, rândul exterior
hardpoint-f15e-lcft-inner = Rezervorul conformal stâng, rândul interior
hardpoint-f15e-3c-left-forward-cft = Stația 3C, rezervorul conformal stâng, racheta anterioară
hardpoint-f15e-4c-left-aft-cft = Stația 4C, rezervorul conformal stâng, racheta posterioară
hardpoint-f15e-7c-right-aft-cft = Stația 7C, rezervorul conformal drept, racheta posterioară
hardpoint-f15e-6c-right-forward-cft = Stația 6C, rezervorul conformal drept, racheta anterioară
hardpoint-f15e-rcft-inner = Rezervorul conformal drept, rândul interior
hardpoint-f15e-rcft-outer = Rezervorul conformal drept, rândul exterior
hardpoint-f15e-8b-right-inner-rail = Stația 8B, șina de rachetă interioară dreaptă
hardpoint-f15e-8-right-wing = Stația 8, pilonul aripii drepte
hardpoint-f15e-8a-right-outer-rail = Stația 8A, șina de rachetă exterioară dreaptă
hardpoint-c5-hold = Cală de marfă (paleți pentru parașutare)
hardpoint-ch47-cabin = Cabină (parașutiști)
weapon-role-21 = Aer-aer, ghidare în infraroșu, rază foarte scurtă
employment-21 = Rază: 1-6 km, mai mare frontal
loadout-none-in-stock = (fără stoc)
loadout-empties = Golește stația { $stations } la încărcare
loadout-empties-two = Golește stațiile { $first } și { $second } la încărcare
hardpoint-oh58-left-pylon = Pilon de armament stâng
hardpoint-oh58-right-pylon = Pilon de armament drept
hardpoint-mh60r-left-outer = Stația exterioară stângă (lansator Hellfire)
hardpoint-mh60r-left-inner = Stația interioară stângă
hardpoint-mh60r-right-inner = Stația interioară dreaptă
hardpoint-typhoon-5-left-front-fuselage = Stația 5, fuzelaj stânga, în față
hardpoint-typhoon-6-left-rear-fuselage = Stația 6, fuzelaj stânga, în spate
hardpoint-typhoon-7-centreline = Stația 7, axul median
hardpoint-typhoon-8-right-rear-fuselage = Stația 8, fuzelaj dreapta, în spate
hardpoint-typhoon-9-right-front-fuselage = Stația 9, fuzelaj dreapta, în față
hardpoint-typhoon-10-right-inner-wing = Stația 10, aripa dreaptă interioară
hardpoint-typhoon-11-right-wing = Stația 11, aripa dreaptă
hardpoint-typhoon-12-right-wing = Stația 12, aripa dreaptă
hardpoint-typhoon-13-right-outer-wing = Stația 13, aripa dreaptă exterioară
weapon-role-22 = Container cu mitralieră: trage ca tunul, de-a lungul nasului
employment-22 = Rază: până la 1,5 km, 500 de cartușe pe container
weapon-role-23 = Armă cu focos senzorial: patruzeci de skeet trag în jos asupra vehiculelor
employment-23 =
    Ghidată spre punctul marcat cu containerul de ochire la lansare
    Lansare: deasupra altitudinii de deschidere setate pe pagina SMS (500-3.000 ft)
weapon-role-24 = Torpilă ușoară: coboară cu parașuta, caută sub apă și se ghidează spre un submarin
employment-24 =
    Programată pe pagina WPN a operatorului de senzori: direcție, întârziere de activare, model de căutare
    Lansare: deasupra apei, sub 300 ft și 100 kt
weapon-role-25 = Rachetă de atac la sol de la distanță: zboară până la țintă, apoi pilotul o ghidează după imaginea capului de căutare
employment-25 =
    Programată pe pagina SLAM: altitudinea de croazieră, distanța capului de căutare, ținta principală sau secundară
    Bătaie: până la 250 km, patru în zbor în același timp
weapon-role-26 = Bombă planantă: planează până la punctul desemnat; raza crește cu înălțimea și viteza de lansare
employment-26 =
    Țintește punctul containerului sau fixarea la sol, altfel ținta principală
    Rază: circa 20 km la joasă înălțime, până la 130 km de sus; apărarea antiaeriană o poate doborî
weapon-role-27 = Momeală lansată din aer: zboară cu semnătura unui avion în apărarea antiaeriană și îi atrage rachetele
employment-27 =
    Zboară până la punctul desemnat, apoi drept înainte până la 10 minute
    Inofensivă pentru ținte
weapon-role-28 = Parașutiști: o grupă de soldați lansați deasupra unui loc pe care îl cuceresc
employment-28 =
    Prin ușile C-5 (două grupe) sau pe rampa CH-47 (o grupă) deasupra zonei de lansare
    Salt între 500 și 1500 ft deasupra solului, sub 150 kt; majoritatea grupei trebuie să aterizeze în zonă
weapon-role-29 = Container de bruiaj tactic: reduce radarele bruiate la raza lor de străpungere
employment-29 =
    Setat pe pagina JAM: un radar sau un sector pentru fiecare container, pornit sau oprit
    Bruiajul te face vizibil de mai departe
weapon-role-30 = Dispenser de atac al aerodromurilor: împrăștie bombițe de craterizare și mine antitanc cu parașute pe o fâșie de 500 m
employment-30 =
    Rămâne pe pilon și lansează timp de două secunde; zboară orizontal și jos deasupra țintei
    De la cel mult 1000 ft deasupra solului; trei cratere închid o pistă, minele așteaptă vehiculele
weapon-role-31 = Rachete nedirijate de 70 mm în container: în perechi sau în salve contra vehiculelor și trupelor la vedere
employment-31 =
    Țintiți cu reticulul pentru rachete (CCIP): arată unde cade o rachetă lansată acum
    Apăsați pentru o pereche, țineți pentru o salvă; cel mai bine dintr-un picaj ușor sub 4 km
weapon-role-32 = Rachete de 70 mm dirijate laser: fiecare se îndreaptă spre punctul laser al containerului de desemnare
employment-32 =
    Îndreptați containerul de desemnare spre țintă și trageți în axa botului; virează spre punct
    Până la 6 km; țineți containerul pe țintă până la impact
weapon-role-33 = Bombă cu cădere liberă de 1000 lb
weapon-role-34 = Bombă cu cădere liberă de 2000 lb
weapon-role-35 = Rachetă antiradiație: radare și situri SAM, la distanță mică
employment-35 =
    Distanță: 9-20 km
    Lansare: 3 000-10 000 ft
weapon-role-36 = Rachete nedirijate de 127 mm în container: în perechi sau în salve contra vehiculelor și trupelor la vedere
employment-36 =
    Țintiți cu reticulul pentru rachete (CCIP): arată unde cade o rachetă lansată acum
    Apăsați pentru o pereche, țineți pentru o salvă; cel mai bine dintr-un picaj ușor sub 6 km
weapon-role-37 = Rachetă antiradiație din Sidewinder: radare și situri SAM, din elicopter sau de la joasă înălțime
employment-37 =
    Distanță: 1-10 km
    Sub 1 000 ft urcă și plonjează pe radar de sus
# AIM-54C Phoenix
weapon-role-38 = Aer-aer, ghidat radar, rază lungă: până la șase ținte deodată
employment-38 =
    Distanță: 2-76 km, mai mare din față
    Radarul îl ghidează pe urma sa; propriul cap de căutare de la 10 nmi (PH ACT: de pe șină)
# AIM-7M Sparrow
weapon-role-39 = Aer-aer, ghidare radar semiactivă, rază medie
employment-39 =
    Distanță: 1-31 km, mai mare din față
    Păstrați urmărirea radar a unei singure ținte până la impact
# AIM-174B
weapon-role-40 = Aer-aer, ghidat radar, rază lungă
employment-40 = Distanță: 3-112 km, mai mare din față
# ALARM
weapon-role-41 = Rachetă antiradiație cu mod de așteptare: radare și situri SAM
employment-41 =
    Bătaie: 9-32 km spre un radar înțintit
    Altfel urcă deasupra punctului, atârnă 30 s la parașută și plonjează asupra unui radar care pornește dedesubt
# MICA IR
weapon-role-42 = Aer-aer, ghidare în infraroșu, rază medie
employment-42 = Distanță: 1-22 km, mai mare din față
# MICA EM
weapon-role-43 = Aer-aer, ghidare radar, rază medie
employment-43 = Distanță: 1-36 km, mai mare din față
# AASM Hammer
weapon-role-44 = Bombă planantă: planează până la punctul desemnat; raza crește cu înălțimea și viteza de lansare
employment-44 =
    Țintește punctul containerului sau fixarea la sol, altfel ținta principală
    Rază: circa 14 km la joasă înălțime, până la 55 km de sus; apărarea antiaeriană o poate doborî
# Meteor
weapon-role-45 = Aer-aer, ghidat radar, rază lungă
employment-45 = Distanță: 1-72 km, mai mare din față
# ASRAAM
weapon-role-46 = Aer-aer, ghidare în infraroșu, rază scurtă
employment-46 = Distanță: 1-27 km, mai mare din față
loadout-wingmen = COECHIPIERI
    .facts = 1 până la 3 coechipieri IA în același avion și cu același armament decolează eșalonat cu tine (sau ți se alătură în aer) și zboară în formație V; meniul radio ({ KEY("RadioMenu") }) le dă ordine

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Colectează informații despre o țintă urmărită în DLIR
employment-sigint =
    Selectați SIGINT POD; Enter pornește și oprește colectarea.
    Deschideți compartimentul și țineți ținta de recunoaștere blocată în DLIR, în raza de colectare.
    Mascarea, memoria, urmărirea pierdută, vremea și ușile închise opresc colectarea; progresul se păstrează pentru fiecare țintă.
    Raza și timpul necesare depind de dificultate; progresul apare pe MFD-ul din mijloc.
