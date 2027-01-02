# Relvastuse redaktor (src/loadout.rs). Relvade nimed on päris nimed, tõlkimata.

loadout-none = Puudub
loadout-briefed = BRIIFING
    .facts = Varustus, millega missioon briifiti
loadout-own = Sinu enda relvastus: see tuleb tagasi selle lennukiga järgmistel seda tüüpi missioonidel. { loadout-briefed } taastab missiooni oma.
loadout-clear = TÜHJENDA
    .facts = Kõik relvapunktid tühjad
loadout-sync = SÜNKR. LENDUR
    .facts = Teised selle missiooni liikmed, kes on veel brifingul, saavad selle lennuki ja selle relvastuse
loadout-synced = Lennuk ja relvastus missiooni planeerijalt { $name }
loadout-done = VALMIS
loadout-no-hardpoints = Relvapunkte pole
loadout-no-stores = See õhusõiduk ei kanna lasti
loadout-fantasy = Päris lennukil puudub
loadout-empty = Tühi
loadout-out-of-stock = Selle missiooni jaoks pole varusid
loadout-mirror = Sama mõlemal küljel
    .facts = Laadib ka: { $station }
loadout-stores = Stores
loadout-stations = Riputuspunktid
loadout-click-drawing = Või klõpsake riputuspunktil joonisel
loadout-needs-equipment = Missioon vajab oma kaamerat või erivarustust

## Mille jaoks iga relv on (relvatüübid 0 kuni 20)

# AIM-9M Sidewinder
weapon-role-0 = Õhk-õhk, infrapunajuhtimisega, lühike laskekaugus
# AIM-120A AMRAAM
weapon-role-1 = Õhk-õhk, radarjuhtimisega, keskmine laskekaugus
# AGM-88A HARM
weapon-role-2 = Radarivastane rakett: radarid ja SAM-kohad
# Penguin 3 ASM
weapon-role-3 = Laevatõrjerakett
# AGM-84A Harpoon
weapon-role-4 = Kaugmaa laevatõrjerakett
# AGM-65 Maverick
weapon-role-5 = TV-juhitav rakett: sõidukid, punkrid, hooned
# GBU-12 Paveway
weapon-role-6 = Laserjuhitav pomm: kõvad sihtmärgid
# Mk 20 Rockeye
weapon-role-7 = Kassettpomm: pehmed ja pindsihtmärgid
# Durandal
weapon-role-8 = Maandumisraja kraatripomm
# Mk 82 LDGP
weapon-role-9 = 500 naelane vabalt kukkuv pomm
# Mk 82 Snakeye
weapon-role-10 = 500 naelane pidurdatud pomm madalaks heitmiseks
# Mk 20 Rockeye II
weapon-role-11 = Kassettpomm: soomusmasinad ja pindsihtmärgid
# Mk 122 Fireye
weapon-role-12 = Süütepomm
# CBU-72 FAE
weapon-role-13 = Aerosoolpomm: pindsihtmärgid
# Mk 35 incendiary
weapon-role-14 = Süüte-kassettpomm
# ISCB-1 mines
weapon-role-15 = Ala sulgevad miinid
# IR/optical camera
weapon-role-16 = Sihtmärgi luurefotod
# 1900 lb fuel tank
weapon-role-17 = Lisakütus, pumbatakse üle mahaviskamisel
# Special cargo
weapon-role-18 = Missiooni varustus või last
# 20 mm cannon
weapon-role-19 = Kahur (pole lasti)
# AGM-114 Hellfire
weapon-role-20 = Laserjuhitav tankitõrjerakett: lendab sinna, kuhu targeting pod vaatab

## Kuidas iga relva kasutada (kaugused HUD-i km-des, kõrgused jalgades)

employment-0 = Kaugus: 1-12 km, kaugemale otse vastu
employment-1 = Kaugus: 1-38 km, kaugemale otse vastu
employment-2 =
    Kaugus: 9-50 km
    Laskmine: 5 000-20 000 ft
employment-3 =
    Kaugus: 6-14 km (klassikaline juhtimine: 13-14 km)
    Laskmine: 100-500 ft
employment-4 =
    Kaugus: 6-41 km
    Laskmine: 2 000-5 000 ft
employment-5 =
    Kaugus: 5-10 km
    Laskmine: 2 000-5 000 ft
employment-6 =
    Kaugus: 1,5 km kuni 2,5 korda kõrgus, LOCK stabiilne (14 km 15 000 ft pealt, 18 km 25 000 ft pealt)
    Heide: 15 000-25 000 ft
employment-8 =
    Kaugus: 0,9-1,3 km enne rada
    Heide: 200-500 ft
employment-9 =
    Kaugus: 5-11 km enne sihtmärki
    Heide: 3 000-20 000 ft
employment-12 =
    Kaugus: 0,9-2,2 km enne sihtmärki
    Heide: 100-500 ft
employment-16 = Kaugus: fotod 2-8 km pealt (mida lähemalt, seda rohkem vastaseid), nina sihtmärgil
employment-18 = Kaugus: heida "Drop supplies now" peale, 4 km piires heitealast
employment-20 =
    Kaugus: 4-8 km
    Laskmine: 2 000-3 000 ft
employment-guided-cluster =
    Kaugus: 1,5 km kuni 2,5 korda kõrgus, LOCK stabiilne (3,7 km 3 000 ft pealt, 6 km 5 000 ft pealt)
    Heide: 3 000-5 000 ft
employment-medium-retarded =
    Kaugus: 1,1-1,6 km enne sihtmärki
    Heide: 300-1 000 ft
employment-low-retarded =
    Kaugus: 0,9-1,3 km enne sihtmärki
    Heide: 200-500 ft

## Relvapunktid

hardpoint-left-bay = Vasak relvaruum
hardpoint-right-bay = Parem relvaruum
hardpoint-left-wing-bay = Vasaku tiiva relvaruum
hardpoint-right-wing-bay = Parema tiiva relvaruum
hardpoint-station-1-left-wingtip = Station 1, vasak tiivaots
hardpoint-station-2-left-outer-wing = Station 2, vasak välistiib
hardpoint-station-3-left-wing = Station 3, vasak tiib
hardpoint-station-4-left-inner-wing = Station 4, vasak siseosa tiib
hardpoint-station-5-centreline = Station 5, keskjoon
hardpoint-station-6-right-inner-wing = Station 6, parem siseosa tiib
hardpoint-station-7-right-wing = Station 7, parem tiib
hardpoint-station-8-right-outer-wing = Station 8, parem välistiib
hardpoint-station-9-right-wingtip = Station 9, parem tiivaots
hardpoint-station-1-left-wingtip-rail = Station 1, vasak tiivaotsa rööbas
hardpoint-station-2-left-outer-pylon = Station 2, vasak välispüloon
hardpoint-station-3-left-inner-pylon = Station 3, vasak sisepüloon
hardpoint-station-4-right-inner-pylon = Station 4, parem sisepüloon
hardpoint-station-5-right-outer-pylon = Station 5, parem välispüloon
hardpoint-station-6-right-wingtip-rail = Station 6, parem tiivaotsa rööbas
hardpoint-tornado-left-wing-rail = Vasak tiib, Sidewinderi rööbas
hardpoint-tornado-left-wing-pylon = Vasaku tiiva püloon
hardpoint-tornado-left-shoulder-forward = Vasak õlg, ees
hardpoint-tornado-left-shoulder-aft = Vasak õlg, taga
hardpoint-tornado-right-shoulder-aft = Parem õlg, taga
hardpoint-tornado-right-shoulder-forward = Parem õlg, ees
hardpoint-tornado-right-wing-pylon = Parema tiiva püloon
hardpoint-tornado-right-wing-rail = Parem tiib, Sidewinderi rööbas
hardpoint-a10-1-left-outer-wing = Station 1, vasak välistiib
hardpoint-a10-2-left-wing = Station 2, vasak tiib
hardpoint-a10-3-left-wing = Station 3, vasak tiib
hardpoint-a10-4-left-centre-wing = Station 4, vasak keskosa tiib
hardpoint-a10-5-left-fuselage = Station 5, vasak kere
hardpoint-a10-6-centreline = Station 6, keskjoon
hardpoint-a10-7-right-fuselage = Station 7, parem kere
hardpoint-a10-8-right-centre-wing = Station 8, parem keskosa tiib
hardpoint-a10-9-right-wing = Station 9, parem tiib
hardpoint-a10-10-right-wing = Station 10, parem tiib
hardpoint-a10-11-right-outer-wing = Station 11, parem välistiib
hardpoint-av8b-1-left-rail = Station 1, vasak Sidewinderi rööbas
hardpoint-av8b-3-left-middle-wing = Station 3, vasak tiib, keskel
hardpoint-av8b-4-left-inboard-wing = Station 4, vasak tiib, sees
hardpoint-av8b-6-right-inboard-wing = Station 6, parem tiib, sees
hardpoint-av8b-7-right-middle-wing = Station 7, parem tiib, keskel
hardpoint-av8b-9-right-rail = Station 9, parem Sidewinderi rööbas
hardpoint-f22-left-side-bay = Vasak külgmine relvaruum (Sidewinder)
hardpoint-f22-left-main-bay = Peamine relvaruum, vasak pool
hardpoint-f22-right-main-bay = Peamine relvaruum, parem pool
hardpoint-f22-right-side-bay = Parem külgmine relvaruum (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Station 4, vasak relvaruum, välimine
hardpoint-f35c-5-left-inner-bay = Station 5, vasak relvaruum, sisemine (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Station 7, parem relvaruum, sisemine (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Station 8, parem relvaruum, välimine
hardpoint-fa18e-8-right-inner-wing = Station 8, parem siseosa tiib
hardpoint-fa18e-10-right-outer-wing = Station 10, parem välistiib
hardpoint-fa18e-11-right-wingtip = Station 11, parem tiivaots
hardpoint-a6-1-left-outer-wing = Station 1, vasak välistiib
hardpoint-a6-2-left-inner-wing = Station 2, vasak siseosa tiib
hardpoint-a6-4-right-inner-wing = Station 4, parem siseosa tiib
hardpoint-a6-5-right-outer-wing = Station 5, parem välistiib
hardpoint-f14-1a-left-shoulder = Station 1A, vasak õlarööbas
hardpoint-f14-1b-left-glove = Station 1B, vasak tiivajuure pülon
hardpoint-f14-2-left-nacelle = Station 2, vasak mootorigondel
hardpoint-f14-3-left-front-tunnel = Station 3, eesmine tunnel, vasak
hardpoint-f14-4-left-rear-tunnel = Station 4, tagumine tunnel, vasak
hardpoint-f14-5-right-rear-tunnel = Station 5, tagumine tunnel, parem
hardpoint-f14-6-right-front-tunnel = Station 6, eesmine tunnel, parem
hardpoint-f14-7-right-nacelle = Station 7, parem mootorigondel
hardpoint-f14-8b-right-glove = Station 8B, parem tiivajuure pülon
hardpoint-f14-8a-right-shoulder = Station 8A, parem õlarööbas
hardpoint-f111-3a-left-rail = Station 3A, vasak Sidewinderi rööbas
hardpoint-f111-3-left-outer-wing = Station 3, vasak välistiib
hardpoint-f111-4-left-inner-wing = Station 4, vasak siseosa tiib
hardpoint-f111-5-right-inner-wing = Station 5, parem siseosa tiib
hardpoint-f111-6-right-outer-wing = Station 6, parem välistiib
hardpoint-f111-6a-right-rail = Station 6A, parem Sidewinderi rööbas
hardpoint-f4-1-left-outboard = Station 1, vasak välimine pülon
hardpoint-f4-2a-left-outer-rail = Station 2A, vasak välimine Sidewinderi rööbas
hardpoint-f4-2-left-inboard = Station 2, vasak sisemine pülon
hardpoint-f4-2b-left-inner-rail = Station 2B, vasak sisemine Sidewinderi rööbas
hardpoint-f4-3-left-forward-well = Station 3, vasak eesmine Sparrow' süvend
hardpoint-f4-4-left-aft-well = Station 4, vasak tagumine Sparrow' süvend
hardpoint-f4-5-centreline = Station 5, keskjoon
hardpoint-f4-6-right-aft-well = Station 6, parem tagumine Sparrow' süvend
hardpoint-f4-7-right-forward-well = Station 7, parem eesmine Sparrow' süvend
hardpoint-f4-8b-right-inner-rail = Station 8B, parem sisemine Sidewinderi rööbas
hardpoint-f4-8-right-inboard = Station 8, parem sisemine pülon
hardpoint-f4-8a-right-outer-rail = Station 8A, parem välimine Sidewinderi rööbas
hardpoint-f4-9-right-outboard = Station 9, parem välimine pülon
hardpoint-f15e-2a-left-outer-rail = Station 2A, vasak välimine raketirööbas
hardpoint-f15e-2-left-wing = Station 2, vasaku tiiva pülon
hardpoint-f15e-2b-left-inner-rail = Station 2B, vasak sisemine raketirööbas
hardpoint-f15e-lcft-outer = Vasak konformpaak, välimine rida
hardpoint-f15e-lcft-inner = Vasak konformpaak, sisemine rida
hardpoint-f15e-3c-left-forward-cft = Station 3C, vasak konformpaak, eesmine rakett
hardpoint-f15e-4c-left-aft-cft = Station 4C, vasak konformpaak, tagumine rakett
hardpoint-f15e-7c-right-aft-cft = Station 7C, parem konformpaak, tagumine rakett
hardpoint-f15e-6c-right-forward-cft = Station 6C, parem konformpaak, eesmine rakett
hardpoint-f15e-rcft-inner = Parem konformpaak, sisemine rida
hardpoint-f15e-rcft-outer = Parem konformpaak, välimine rida
hardpoint-f15e-8b-right-inner-rail = Station 8B, parem sisemine raketirööbas
hardpoint-f15e-8-right-wing = Station 8, parema tiiva pülon
hardpoint-f15e-8a-right-outer-rail = Station 8A, parem välimine raketirööbas
hardpoint-c5-hold = Lastiruum (heiteaalused)
hardpoint-ch47-cabin = Kabiin (langevarjurid)
weapon-role-21 = Õhk-õhk, infrapunajuhtimine, väga lühike ulatus
employment-21 = Ulatus: 1-6 km, eestpoolt suurem
loadout-none-in-stock = (laos puudub)
loadout-empties = Tühjendab jaama { $stations } laadimisel
loadout-empties-two = Tühjendab jaamad { $first } ja { $second } laadimisel
hardpoint-oh58-left-pylon = Vasak relvakandur
hardpoint-oh58-right-pylon = Parem relvakandur
hardpoint-mh60r-left-outer = Vasak välimine riputuspunkt (Hellfire'i kanderakett)
hardpoint-mh60r-left-inner = Vasak sisemine riputuspunkt
hardpoint-mh60r-right-inner = Parem sisemine riputuspunkt
hardpoint-typhoon-5-left-front-fuselage = Station 5, vasak kere, ees
hardpoint-typhoon-6-left-rear-fuselage = Station 6, vasak kere, taga
hardpoint-typhoon-7-centreline = Station 7, keskjoon
hardpoint-typhoon-8-right-rear-fuselage = Station 8, parem kere, taga
hardpoint-typhoon-9-right-front-fuselage = Station 9, parem kere, ees
hardpoint-typhoon-10-right-inner-wing = Station 10, parem siseosa tiib
hardpoint-typhoon-11-right-wing = Station 11, parem tiib
hardpoint-typhoon-12-right-wing = Station 12, parem tiib
hardpoint-typhoon-13-right-outer-wing = Station 13, parem välistiib
weapon-role-22 = Kuulipildujakonteiner: tulistab nagu kahur, nina suunas
employment-22 = Ulatus: kuni 1,5 km, 500 padrunit konteineris
weapon-role-23 = Sensorsüütega relv: nelikümmend skeet’i tulistavad all olevaid sõidukeid
employment-23 =
    Juhitakse vabastamisel sihtimiskonteineriga märgitud punkti
    Vabastamine: üle SMS-lehel seatud avanemiskõrguse (500-3000 ft)
weapon-role-24 = Kerge torpeedo: laskub langevarjuga, otsib vee all ja sihib allveelaeva
employment-24 =
    Programmeeritakse sensorioperaatori WPN-lehel: kurss, aktiveerimise viivitus, otsingumuster
    Vabastamine: vee kohal, alla 300 ft ja 100 kt
weapon-role-25 = Kaugrünnaku rakett maapealsete sihtmärkide vastu: lendab sihtmärgini, seejärel juhib piloot seda otsija pildi järgi
employment-25 =
    Programmeeritakse SLAM-lehel: lennukõrgus, otsija sisselülitamise kaugus, esmane või teisene sihtmärk
    Laskekaugus: kuni 250 km, neli korraga õhus
weapon-role-26 = Liugpomm: liugleb määratud punkti; ulatus kasvab heitekõrguse ja kiirusega
employment-26 =
    Sihitakse kaabi punktile või maalukustusele, muidu põhisihtmärgile
    Ulatus: umbes 20 km madalalt, kuni 130 km kõrgelt; õhutõrje võib selle alla tulistada
weapon-role-27 = Õhust lastav peibutis: lendab lennuki signatuuriga õhutõrjesse ja tõmbab endale selle raketid
employment-27 =
    Lendab määratud punkti ja siis otse edasi kuni 10 minutit
    Sihtmärkidele kahjutu
weapon-role-28 = Langevarjurid: rühm sõdureid, kes hüppavad paiga kohale ja vallutavad selle
employment-28 =
    C-5 ustest (kaks rühma) või CH-47 rambilt (üks rühm) hüppeala kohal
    Hüpe 500–1500 ft maapinnast, alla 150 kt; suurem osa rühmast peab maanduma alale
weapon-role-29 = Taktikaline segajakonteiner: lühendab segatud radarite ulatuse läbipõlemiskauguseni
employment-29 =
    Seatakse JAM-lehel: iga konteineri jaoks radar või sektor, sees või väljas
    Segamine teeb sind kaugemalt nähtavaks
weapon-role-30 = Lennuvälja ründekonteiner: külvab langevarjudel kraatripommikesi ja tankitõrjemiine 500 m ribale
employment-30 =
    Jääb pülooni külge ja heidab kaks sekundit; lenda horisontaalselt ja madalalt üle sihtmärgi
    Kõige rohkem 1000 ft kõrguselt maapinnast; kolm kraatrit sulgevad raja, miinid ootavad sõidukeid
weapon-role-31 = Juhitamata 70 mm raketid konteineris: paaride või seeriatena sõidukite ja lagedal olevate vägede vastu
employment-31 =
    Sihi raketisihikuga (CCIP): see näitab, kuhu praegu tulistatud rakett langeb
    Vajuta paari jaoks, hoia seeria jaoks; parim laugest sööstust alla 4 km
weapon-role-32 = Laserjuhitavad 70 mm raketid: igaüks suundub sihtimiskonteineri laserpunktile
employment-32 =
    Suuna sihtimiskonteiner sihtmärgile ja tulista nina suunas; need pööravad punktile
    Kuni 6 km; hoia konteinerit sihtmärgil tabamuseni
weapon-role-33 = 1000 naelane vabalt kukkuv pomm
weapon-role-34 = 2000 naelane vabalt kukkuv pomm
weapon-role-35 = Radarivastane rakett: radarid ja SAM-kohad, lühikeselt kauguselt
employment-35 =
    Kaugus: 9-20 km
    Laskmine: 3 000-10 000 ft
weapon-role-36 = Juhitamata 127 mm raketid konteineris: paaride või seeriatena sõidukite ja lagedal olevate vägede vastu
employment-36 =
    Sihi raketisihikuga (CCIP): see näitab, kuhu praegu tulistatud rakett langeb
    Vajuta paari jaoks, hoia seeria jaoks; parim laugest sööstust alla 6 km
weapon-role-37 = Sidewinderist tehtud radarivastane rakett: radarid ja SAM-kohad, kopterilt või madalalt
employment-37 =
    Kaugus: 1-10 km
    Alla 1 000 ft tõuseb üles ja sukeldub radarile ülalt
# AIM-54C Phoenix
weapon-role-38 = Õhk-õhk, radarjuhitav, suur laskekaugus: kuni kuus sihtmärki korraga
employment-38 =
    Kaugus: 2-76 km, kaugemale otse vastu
    Radar juhib seda tema jäljel; oma otsija alates 10 meremiilist (PH ACT: kohe rööpalt)
# AIM-7M Sparrow
weapon-role-39 = Õhk-õhk, poolaktiivne radarjuhtimine, keskmine laskekaugus
employment-39 =
    Kaugus: 1-31 km, kaugemale otse vastu
    Hoidke radari ühe sihtmärgi jälgimist tabamuseni
# AIM-174B
weapon-role-40 = Õhk-õhk, radarjuhitav, suur laskekaugus
employment-40 = Kaugus: 3-112 km, kaugemale otse vastu
# ALARM
weapon-role-41 = Radarivastane rakett ootusrežiimiga: radarid ja SAM-kohad
employment-41 =
    Ulatus: 9-32 km lukustatud radari vastu
    Muidu tõuseb punkti kohale, ripub 30 s langevarju all ja sööstab radarile, mis all sisse lülitub
# MICA IR
weapon-role-42 = Õhk-õhk, infrapunajuhtimisega, keskmine laskekaugus
employment-42 = Kaugus: 1-22 km, kaugemale otse vastu
# MICA EM
weapon-role-43 = Õhk-õhk, radarjuhtimisega, keskmine laskekaugus
employment-43 = Kaugus: 1-36 km, kaugemale otse vastu
# AASM Hammer
weapon-role-44 = Liugpomm: liugleb määratud punkti; ulatus kasvab heitekõrguse ja kiirusega
employment-44 =
    Sihitakse kaabi punktile või maalukustusele, muidu põhisihtmärgile
    Ulatus: umbes 14 km madalalt, kuni 55 km kõrgelt; õhutõrje võib selle alla tulistada
# Meteor
weapon-role-45 = Õhk-õhk, radarjuhitav, suur laskekaugus
employment-45 = Kaugus: 1-72 km, kaugemale otse vastu
# ASRAAM
weapon-role-46 = Õhk-õhk, infrapunajuhtimisega, lühike laskekaugus
employment-46 = Kaugus: 1-27 km, kaugemale otse vastu
loadout-wingmen = TIIVAMEHED
    .facts = 1 kuni 3 sama lennuki ja relvastusega TI-tiivameest tõusevad sinuga astmeliselt õhku (või liituvad õhus) ja lendavad V-rivis; raadiomenüü ({ KEY("RadioMenu") }) annab neile käske

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Luureandmete kogumine DLIR-iga jälgitava sihtmärgi kohta
employment-sigint =
    Vali SIGINT POD; Enter lülitab kogumise sisse ja välja.
    Ava pommiruum ja hoia luuresihtmärk DLIR-is lukustatuna, kogumisulatuses.
    Varjamine, mälu, kaotatud jälgimine, ilm ja suletud luugid peatavad kogumise; edenemine säilib iga sihtmärgi kohta.
    Vajalik kaugus ja aeg sõltuvad raskusastmest; edenemist näitab keskmine MFD.
