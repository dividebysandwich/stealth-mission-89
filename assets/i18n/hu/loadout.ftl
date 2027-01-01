# A fegyverzet-szerkesztő (src/loadout.rs). A fegyverek nevei az eredetiek, fordítatlanok.

loadout-none = Nincs
loadout-briefed = BRIEFING
    .facts = A küldetés briefingje szerinti felszerelés
loadout-own = A saját fegyverzeted: ezzel a géppel az ilyen típusú következő küldetéseken újra ez lesz. A { loadout-briefed } visszaadja a küldetésé.
loadout-clear = ÜRÍTÉS
    .facts = Minden fegyverfüggesztő üres
loadout-sync = KÖTELÉK SZINKRON
    .facts = A küldetés többi tagja, aki még az eligazításon van, ezt a gépet és ezt a fegyverzetet kapja
loadout-synced = Gép és fegyverzet { $name } küldetéstervezőtől
loadout-done = KÉSZ
loadout-no-hardpoints = Nincs fegyverfüggesztő
loadout-no-stores = Ez a gép nem visz felszerelést
loadout-fantasy = A valódi repülőgépen nincs ilyen
loadout-empty = Üres
loadout-out-of-stock = Nincs készleten ehhez a küldetéshez
loadout-mirror = Mindkét oldalon ugyanaz
    .facts = Ide is tölt: { $station }
loadout-stores = Felszerelés
loadout-stations = Felfüggesztési pontok
loadout-click-drawing = Vagy kattintson egy pontra a rajzon
loadout-needs-equipment = A küldetéshez kamera vagy különleges felszerelés kell

## Mire való az egyes fegyver (0-20. fegyvertípus)

# AIM-9M Sidewinder
weapon-role-0 = Levegő-levegő, infravörös önirányítás, kis hatótávolság
# AIM-120A AMRAAM
weapon-role-1 = Levegő-levegő, radaros önirányítás, közepes hatótávolság
# AGM-88A HARM
weapon-role-2 = Radarelhárító rakéta: radarok és SAM-állások
# Penguin 3 ASM
weapon-role-3 = Hajók elleni rakéta
# AGM-84A Harpoon
weapon-role-4 = Nagy hatótávolságú hajók elleni rakéta
# AGM-65 Maverick
weapon-role-5 = TV-vezérlésű rakéta: járművek, bunkerek, épületek
# GBU-12 Paveway
weapon-role-6 = Lézervezérlésű bomba: megerősített célpontok
# Mk 20 Rockeye
weapon-role-7 = Kazettás bomba: puha és kiterjedt célpontok
# Durandal
weapon-role-8 = Kifutópálya-romboló bomba
# Mk 82 LDGP
weapon-role-9 = 500 lb-s szabadon eső bomba
# Mk 82 Snakeye
weapon-role-10 = 500 lb-s fékezett bomba alacsony kioldáshoz
# Mk 20 Rockeye II
weapon-role-11 = Kazettás bomba: páncélosok és kiterjedt célpontok
# Mk 122 Fireye
weapon-role-12 = Gyújtóbomba
# CBU-72 FAE
weapon-role-13 = Üzemanyag-levegő robbanószer: kiterjedt célpontok
# Mk 35 incendiary
weapon-role-14 = Gyújtó kazettás bomba
# ISCB-1 mines
weapon-role-15 = Területlezáró aknák
# IR/optical camera
weapon-role-16 = Felderítő fotók a célpontról
# 1900 lb fuel tank
weapon-role-17 = Pótüzemanyag, ledobáskor átfejtve
# Special cargo
weapon-role-18 = Utánpótlás vagy rakomány a küldetéshez
# 20 mm cannon
weapon-role-19 = A gépágyú (nem felszerelés)
# AGM-114 Hellfire
weapon-role-20 = Lézervezérlésű páncélelhárító rakéta: oda repül, ahová a célzópod néz

## Az egyes fegyverek alkalmazása (hatótávolság a HUD km-eiben, magasság lábban)

employment-0 = Hatótávolság: 1-12 km, szemből nagyobb
employment-1 = Hatótávolság: 1-38 km, szemből nagyobb
employment-2 =
    Hatótávolság: 9-50 km
    Kilövés: 5 000-20 000 ft
employment-3 =
    Hatótávolság: 6-14 km (klasszikus rávezetéssel: 13-14 km)
    Kilövés: 100-500 ft
employment-4 =
    Hatótávolság: 6-41 km
    Kilövés: 2 000-5 000 ft
employment-5 =
    Hatótávolság: 5-10 km
    Kilövés: 2 000-5 000 ft
employment-6 =
    Hatótávolság: 1,5 km-től a magasság 2,5-szereséig, LOCK stabil (14 km 15 000 ft-ról, 18 km 25 000 ft-ról)
    Ledobás: 15 000-25 000 ft
employment-8 =
    Hatótávolság: 0,9-1,3 km a kifutópálya előtt
    Ledobás: 200-500 ft
employment-9 =
    Hatótávolság: 5-11 km a célpont előtt
    Ledobás: 3 000-20 000 ft
employment-12 =
    Hatótávolság: 0,9-2,2 km a célpont előtt
    Ledobás: 100-500 ft
employment-16 = Hatótávolság: fotók 2-8 km-ről (minél több az ellenfél, annál közelebbről), orral a célpont felé
employment-18 = Hatótávolság: ledobás a "Drop supplies now" üzenetnél, a ledobási zónától 4 km-en belül
employment-20 =
    Hatótávolság: 4-8 km
    Kilövés: 2 000-3 000 ft
employment-guided-cluster =
    Hatótávolság: 1,5 km-től a magasság 2,5-szereséig, LOCK stabil (3,7 km 3 000 ft-ról, 6 km 5 000 ft-ról)
    Ledobás: 3 000-5 000 ft
employment-medium-retarded =
    Hatótávolság: 1,1-1,6 km a célpont előtt
    Ledobás: 300-1 000 ft
employment-low-retarded =
    Hatótávolság: 0,9-1,3 km a célpont előtt
    Ledobás: 200-500 ft

## Fegyverfüggesztők

hardpoint-left-bay = Bal fegyverterem
hardpoint-right-bay = Jobb fegyverterem
hardpoint-left-wing-bay = Bal szárnyi fegyverterem
hardpoint-right-wing-bay = Jobb szárnyi fegyverterem
hardpoint-station-1-left-wingtip = 1. állomás, bal szárnyvég
hardpoint-station-2-left-outer-wing = 2. állomás, bal külső szárny
hardpoint-station-3-left-wing = 3. állomás, bal szárny
hardpoint-station-4-left-inner-wing = 4. állomás, bal belső szárny
hardpoint-station-5-centreline = 5. állomás, középvonal
hardpoint-station-6-right-inner-wing = 6. állomás, jobb belső szárny
hardpoint-station-7-right-wing = 7. állomás, jobb szárny
hardpoint-station-8-right-outer-wing = 8. állomás, jobb külső szárny
hardpoint-station-9-right-wingtip = 9. állomás, jobb szárnyvég
hardpoint-station-1-left-wingtip-rail = 1. állomás, bal szárnyvég-sín
hardpoint-station-2-left-outer-pylon = 2. állomás, bal külső pilon
hardpoint-station-3-left-inner-pylon = 3. állomás, bal belső pilon
hardpoint-station-4-right-inner-pylon = 4. állomás, jobb belső pilon
hardpoint-station-5-right-outer-pylon = 5. állomás, jobb külső pilon
hardpoint-station-6-right-wingtip-rail = 6. állomás, jobb szárnyvég-sín
hardpoint-tornado-left-wing-rail = Bal szárny, Sidewinder-sín
hardpoint-tornado-left-wing-pylon = Bal szárnypilon
hardpoint-tornado-left-shoulder-forward = Bal váll, elöl
hardpoint-tornado-left-shoulder-aft = Bal váll, hátul
hardpoint-tornado-right-shoulder-aft = Jobb váll, hátul
hardpoint-tornado-right-shoulder-forward = Jobb váll, elöl
hardpoint-tornado-right-wing-pylon = Jobb szárnypilon
hardpoint-tornado-right-wing-rail = Jobb szárny, Sidewinder-sín
hardpoint-a10-1-left-outer-wing = 1. állomás, bal külső szárny
hardpoint-a10-2-left-wing = 2. állomás, bal szárny
hardpoint-a10-3-left-wing = 3. állomás, bal szárny
hardpoint-a10-4-left-centre-wing = 4. állomás, bal középső szárny
hardpoint-a10-5-left-fuselage = 5. állomás, bal törzs
hardpoint-a10-6-centreline = 6. állomás, középvonal
hardpoint-a10-7-right-fuselage = 7. állomás, jobb törzs
hardpoint-a10-8-right-centre-wing = 8. állomás, jobb középső szárny
hardpoint-a10-9-right-wing = 9. állomás, jobb szárny
hardpoint-a10-10-right-wing = 10. állomás, jobb szárny
hardpoint-a10-11-right-outer-wing = 11. állomás, jobb külső szárny
hardpoint-av8b-1-left-rail = 1. állomás, bal Sidewinder-sín
hardpoint-av8b-3-left-middle-wing = 3. állomás, bal szárny, középen
hardpoint-av8b-4-left-inboard-wing = 4. állomás, bal szárny, belül
hardpoint-av8b-6-right-inboard-wing = 6. állomás, jobb szárny, belül
hardpoint-av8b-7-right-middle-wing = 7. állomás, jobb szárny, középen
hardpoint-av8b-9-right-rail = 9. állomás, jobb Sidewinder-sín
hardpoint-f22-left-side-bay = Bal oldalsó fegyverterem (Sidewinder)
hardpoint-f22-left-main-bay = Fő fegyverterem, bal fele
hardpoint-f22-right-main-bay = Fő fegyverterem, jobb fele
hardpoint-f22-right-side-bay = Jobb oldalsó fegyverterem (Sidewinder)
hardpoint-f35c-4-left-outer-bay = 4. állomás, bal fegyverterem, külső
hardpoint-f35c-5-left-inner-bay = 5. állomás, bal fegyverterem, belső (AMRAAM)
hardpoint-f35c-7-right-inner-bay = 7. állomás, jobb fegyverterem, belső (AMRAAM)
hardpoint-f35c-8-right-outer-bay = 8. állomás, jobb fegyverterem, külső
hardpoint-fa18e-8-right-inner-wing = 8. állomás, jobb belső szárny
hardpoint-fa18e-10-right-outer-wing = 10. állomás, jobb külső szárny
hardpoint-fa18e-11-right-wingtip = 11. állomás, jobb szárnyvég
hardpoint-a6-1-left-outer-wing = 1. állomás, bal külső szárny
hardpoint-a6-2-left-inner-wing = 2. állomás, bal belső szárny
hardpoint-a6-4-right-inner-wing = 4. állomás, jobb belső szárny
hardpoint-a6-5-right-outer-wing = 5. állomás, jobb külső szárny
hardpoint-f14-1a-left-shoulder = 1A. állomás, bal vállsín
hardpoint-f14-1b-left-glove = 1B. állomás, bal szárnytőpilon
hardpoint-f14-2-left-nacelle = 2. állomás, bal hajtóműgondola
hardpoint-f14-3-left-front-tunnel = 3. állomás, elülső alagút, bal
hardpoint-f14-4-left-rear-tunnel = 4. állomás, hátsó alagút, bal
hardpoint-f14-5-right-rear-tunnel = 5. állomás, hátsó alagút, jobb
hardpoint-f14-6-right-front-tunnel = 6. állomás, elülső alagút, jobb
hardpoint-f14-7-right-nacelle = 7. állomás, jobb hajtóműgondola
hardpoint-f14-8b-right-glove = 8B. állomás, jobb szárnytőpilon
hardpoint-f14-8a-right-shoulder = 8A. állomás, jobb vállsín
hardpoint-f111-3a-left-rail = 3A. állomás, bal Sidewinder-sín
hardpoint-f111-3-left-outer-wing = 3. állomás, bal külső szárny
hardpoint-f111-4-left-inner-wing = 4. állomás, bal belső szárny
hardpoint-f111-5-right-inner-wing = 5. állomás, jobb belső szárny
hardpoint-f111-6-right-outer-wing = 6. állomás, jobb külső szárny
hardpoint-f111-6a-right-rail = 6A. állomás, jobb Sidewinder-sín
hardpoint-f4-1-left-outboard = 1. állomás, bal külső pilon
hardpoint-f4-2a-left-outer-rail = 2A. állomás, bal külső Sidewinder-sín
hardpoint-f4-2-left-inboard = 2. állomás, bal belső pilon
hardpoint-f4-2b-left-inner-rail = 2B. állomás, bal belső Sidewinder-sín
hardpoint-f4-3-left-forward-well = 3. állomás, bal elülső Sparrow-fészek
hardpoint-f4-4-left-aft-well = 4. állomás, bal hátsó Sparrow-fészek
hardpoint-f4-5-centreline = 5. állomás, középvonal
hardpoint-f4-6-right-aft-well = 6. állomás, jobb hátsó Sparrow-fészek
hardpoint-f4-7-right-forward-well = 7. állomás, jobb elülső Sparrow-fészek
hardpoint-f4-8b-right-inner-rail = 8B. állomás, jobb belső Sidewinder-sín
hardpoint-f4-8-right-inboard = 8. állomás, jobb belső pilon
hardpoint-f4-8a-right-outer-rail = 8A. állomás, jobb külső Sidewinder-sín
hardpoint-f4-9-right-outboard = 9. állomás, jobb külső pilon
hardpoint-f15e-2a-left-outer-rail = 2A. állomás, bal külső rakétasín
hardpoint-f15e-2-left-wing = 2. állomás, bal szárnypilon
hardpoint-f15e-2b-left-inner-rail = 2B. állomás, bal belső rakétasín
hardpoint-f15e-lcft-outer = Bal konform tartály, külső sor
hardpoint-f15e-lcft-inner = Bal konform tartály, belső sor
hardpoint-f15e-3c-left-forward-cft = 3C. állomás, bal konform tartály, elülső rakéta
hardpoint-f15e-4c-left-aft-cft = 4C. állomás, bal konform tartály, hátsó rakéta
hardpoint-f15e-7c-right-aft-cft = 7C. állomás, jobb konform tartály, hátsó rakéta
hardpoint-f15e-6c-right-forward-cft = 6C. állomás, jobb konform tartály, elülső rakéta
hardpoint-f15e-rcft-inner = Jobb konform tartály, belső sor
hardpoint-f15e-rcft-outer = Jobb konform tartály, külső sor
hardpoint-f15e-8b-right-inner-rail = 8B. állomás, jobb belső rakétasín
hardpoint-f15e-8-right-wing = 8. állomás, jobb szárnypilon
hardpoint-f15e-8a-right-outer-rail = 8A. állomás, jobb külső rakétasín
hardpoint-c5-hold = Raktér (ledobható raklapok)
hardpoint-ch47-cabin = Utastér (ejtőernyősök)
weapon-role-21 = Levegő-levegő, infravörös önirányítás, nagyon rövid hatótáv
employment-21 = Hatótáv: 1-6 km, szemből nagyobb
loadout-none-in-stock = (nincs készleten)
loadout-empties = Kiüríti a(z) { $stations }. állomást töltéskor
loadout-empties-two = Kiüríti a(z) { $first }. és { $second }. állomást töltéskor
hardpoint-oh58-left-pylon = Bal fegyvertartó
hardpoint-oh58-right-pylon = Jobb fegyvertartó
hardpoint-mh60r-left-outer = Bal külső felfüggesztési pont (Hellfire-indító)
hardpoint-mh60r-left-inner = Bal belső felfüggesztési pont
hardpoint-mh60r-right-inner = Jobb belső felfüggesztési pont
hardpoint-typhoon-5-left-front-fuselage = 5. állomás, bal törzs, elöl
hardpoint-typhoon-6-left-rear-fuselage = 6. állomás, bal törzs, hátul
hardpoint-typhoon-7-centreline = 7. állomás, középvonal
hardpoint-typhoon-8-right-rear-fuselage = 8. állomás, jobb törzs, hátul
hardpoint-typhoon-9-right-front-fuselage = 9. állomás, jobb törzs, elöl
hardpoint-typhoon-10-right-inner-wing = 10. állomás, jobb belső szárny
hardpoint-typhoon-11-right-wing = 11. állomás, jobb szárny
hardpoint-typhoon-12-right-wing = 12. állomás, jobb szárny
hardpoint-typhoon-13-right-outer-wing = 13. állomás, jobb külső szárny
weapon-role-22 = Géppuskatároló: úgy tüzel, mint az ágyú, az orr irányában
employment-22 = Hatótáv: legfeljebb 1,5 km, 500 lőszer tárolónként
weapon-role-23 = Szenzoros gyújtású fegyver: negyven skeet lő le az alatta lévő járművekre
employment-23 =
    A kioldáskor a célzókonténerrel megjelölt pontra vezérelt
    Kioldás: az SMS-oldalon beállított nyitási magasság felett (500-3000 ft)
weapon-role-24 = Könnyű torpedó: ejtőernyővel ereszkedik, a víz alatt keres, és tengeralattjáróra rávezérel
employment-24 =
    A szenzorkezelő WPN oldalán programozható: irány, élesítési késleltetés, keresési minta
    Oldás: víz felett, 300 ft és 100 kt alatt
weapon-role-25 = Távolról indítható földi célok elleni rakéta: a célig repül, majd a pilóta a keresőfej képe alapján irányítja
employment-25 =
    A SLAM oldalon programozható: utazómagasság, a keresőfej bekapcsolási távolsága, elsődleges vagy másodlagos cél
    Hatótáv: legfeljebb 250 km, egyszerre négy lehet a levegőben
weapon-role-26 = Siklóbomba: a kijelölt pontig siklik; hatótávja a kioldási magassággal és sebességgel nő
employment-26 =
    A konténer pontjára vagy a földi rávezetésre céloz, különben az elsődleges célra
    Hatótáv: alacsonyan kb. 20 km, magasról akár 130 km; a légvédelem lelőheti
weapon-role-27 = Levegőből indított csali: repülőgép jelével repül a légvédelembe, és magára vonja a rakétáit
employment-27 =
    A kijelölt pontig repül, majd egyenesen tovább legfeljebb 10 percig
    A célokra ártalmatlan
weapon-role-28 = Ejtőernyősök: katonák egy csoportja, akiket egy elfoglalandó hely fölé dobnak le
employment-28 =
    A C-5 ajtain (két csoport) vagy a CH-47 rámpáján (egy csoport) az ugrózóna fölött
    Ugrás 500 és 1500 ft között a föld fölött, 150 kt alatt; a csoport nagyobb részének a zónában kell földet érnie
weapon-role-29 = Taktikai zavarókonténer: a zavart radarokat az átégési távolságukra szűkíti
employment-29 =
    A JAM oldalon állítható: konténerenként egy radar vagy szektor, be vagy ki
    A zavarás messzebbről láthatóvá tesz
weapon-role-30 = Repülőtér-támadó konténer: ejtőernyős kráterező bombácskákat és páncéltörő aknákat szór egy 500 m-es sávba
employment-30 =
    A függesztőn marad és két másodpercig szór; repülj vízszintesen és alacsonyan a cél fölött
    Legfeljebb 1000 ft-ről a talaj fölött; három kráter lezár egy kifutót, az aknák járművekre várnak
weapon-role-31 = Irányítatlan 70 mm-es rakéták konténerben: párban vagy sorozatban járművek és nyílt terepen lévő csapatok ellen
employment-31 =
    Célozzon a rakétairányzékkal (CCIP): megmutatja, hová csapódik a most indított rakéta
    Nyomja meg egy párért, tartsa lenyomva sorozatért; legjobb enyhe zuhanásból 4 km-en belül
weapon-role-32 = Lézerirányítású 70 mm-es rakéták: mindegyik a célzókonténer lézerfoltjára tart
employment-32 =
    Állítsa a célzókonténert a célra, és lőjön az orr irányába; a folt felé fordulnak
    Legfeljebb 6 km; tartsa a konténert a célon a becsapódásig
weapon-role-33 = 1000 lb-s szabadon eső bomba
weapon-role-34 = 2000 lb-s szabadon eső bomba
weapon-role-35 = Radarelhárító rakéta: radarok és SAM-állások, kis távolságról
employment-35 =
    Hatótávolság: 9-20 km
    Kilövés: 3 000-10 000 ft
weapon-role-36 = Irányítatlan 127 mm-es rakéták konténerben: párban vagy sorozatban járművek és nyílt terepen lévő csapatok ellen
employment-36 =
    Célozzon a rakétairányzékkal (CCIP): megmutatja, hová csapódik a most indított rakéta
    Nyomja meg egy párért, tartsa lenyomva sorozatért; legjobb enyhe zuhanásból 6 km-en belül
weapon-role-37 = Sidewinderből készült radarelhárító rakéta: radarok és SAM-állások, helikopterről vagy alacsonyról
employment-37 =
    Hatótávolság: 1-10 km
    1 000 ft alatt felemelkedik, és felülről zuhan a radarra
# AIM-54C Phoenix
weapon-role-38 = Levegő-levegő, radarirányítású, nagy hatótávolság: egyszerre akár hat célra
employment-38 =
    Hatótávolság: 2-76 km, szemből nagyobb
    A radar a nyomvonalán vezeti; saját keresőfeje 10 tengeri mérföldtől (PH ACT: már a sínről)
# AIM-7M Sparrow
weapon-role-39 = Levegő-levegő, félaktív radaros önirányítás, közepes hatótávolság
employment-39 =
    Hatótávolság: 1-31 km, szemből nagyobb
    Tartsa a radar egycélos követését a találatig
# AIM-174B
weapon-role-40 = Levegő-levegő, radarirányítású, nagy hatótávolság
employment-40 = Hatótávolság: 3-112 km, szemből nagyobb
# ALARM
weapon-role-41 = Radarelhárító rakéta várakozó üzemmóddal: radarok és SAM-állások
employment-41 =
    Hatótáv: 9-32 km rávezetett radarra
    Különben a pont fölé emelkedik, 30 s-ig ejtőernyőn lóg, és rázuhan az alatta bekapcsoló radarra
# MICA IR
weapon-role-42 = Levegő-levegő, infravörös önirányítás, közepes hatótávolság
employment-42 = Hatótávolság: 1-22 km, szemből nagyobb
# MICA EM
weapon-role-43 = Levegő-levegő, radaros önirányítás, közepes hatótávolság
employment-43 = Hatótávolság: 1-36 km, szemből nagyobb
# AASM Hammer
weapon-role-44 = Siklóbomba: a kijelölt pontig siklik; hatótávja a kioldási magassággal és sebességgel nő
employment-44 =
    A konténer pontjára vagy a földi rávezetésre céloz, különben az elsődleges célra
    Hatótáv: alacsonyan kb. 14 km, magasról akár 55 km; a légvédelem lelőheti
# Meteor
weapon-role-45 = Levegő-levegő, radarirányítású, nagy hatótávolság
employment-45 = Hatótávolság: 1-72 km, szemből nagyobb
# ASRAAM
weapon-role-46 = Levegő-levegő, infravörös önirányítás, kis hatótávolság
employment-46 = Hatótávolság: 1-27 km, szemből nagyobb
loadout-wingmen = KÍSÉRŐK
    .facts = 1–3 MI-kísérő ugyanazzal a géppel és fegyverzettel lépcsőzetesen száll fel veled (vagy a levegőben csatlakozik) és V-alakzatban repül; a rádiómenü ({ KEY("RadioMenu") }) adja ki a parancsaikat

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Hírszerzési adatgyűjtés a DLIR-rel követett célról
employment-sigint =
    Válaszd a SIGINT POD-ot; az Enter be- és kikapcsolja a gyűjtést.
    Nyisd ki a bombateret, és tartsd a felderítési célt befogva a DLIR-ben, gyűjtési távolságon belül.
    Takarás, memória, elvesztett követés, időjárás és zárt ajtók szüneteltetik a gyűjtést; a haladás célonként megmarad.
    A szükséges távolság és idő a nehézségtől függ; a haladást a középső MFD mutatja.
