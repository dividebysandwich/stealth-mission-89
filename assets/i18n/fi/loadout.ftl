# Aseistuseditori (src/loadout.rs). Aseiden nimet ovat oikeita, käännöksettömiä.

loadout-none = Ei mitään
loadout-briefed = TEHTÄVÄNANTO
    .facts = Aseistus, jolla tehtävä on suunniteltu
loadout-own = Oma aseistuksesi: se palaa seuraavissa tämänlaisissa tehtävissä tällä koneella. { loadout-briefed } palauttaa tehtävän omat.
loadout-clear = TYHJENNÄ
    .facts = Kaikki kannattimet tyhjiksi
loadout-sync = SYNKRONOI PARVI
    .facts = Tämän tehtävän muut, jotka ovat vielä käskynannossa, saavat tämän koneen ja tämän aseistuksen
loadout-synced = Kone ja aseistus tehtävän suunnittelijalta { $name }
loadout-done = VALMIS
loadout-no-hardpoints = Ei kannattimia
loadout-no-stores = Tämä kone ei kanna asekuormaa
loadout-fantasy = Ei oikeassa koneessa
loadout-empty = Tyhjä
loadout-out-of-stock = Ei varastossa tälle tehtävälle
loadout-mirror = Sama molemmin puolin
    .facts = Lataa myös { $station }
loadout-stores = Asekuorma
loadout-stations = Ripustimet
loadout-click-drawing = Tai napsauta ripustinta piirroksessa
loadout-needs-equipment = Tehtävä tarvitsee kameransa tai erikoisvarusteensa

## Mihin kutakin asetta käytetään (asetyypit 0-20)

# AIM-9M Sidewinder
weapon-role-0 = Ilma-ilma, infrapunahakeutuva, lyhyt kantama
# AIM-120A AMRAAM
weapon-role-1 = Ilma-ilma, tutkahakeutuva, keskipitkä kantama
# AGM-88A HARM
weapon-role-2 = Tutkantorjuntaohjus: tutkat ja SAM-asemat
# Penguin 3 ASM
weapon-role-3 = Laivantorjuntaohjus
# AGM-84A Harpoon
weapon-role-4 = Pitkän kantaman laivantorjuntaohjus
# AGM-65 Maverick
weapon-role-5 = TV-ohjattu ohjus: ajoneuvot, bunkkerit, rakennukset
# GBU-12 Paveway
weapon-role-6 = Laserohjattu pommi: koviin maaleihin
# Mk 20 Rockeye
weapon-role-7 = Rypälepommi: pehmeät maalit ja aluemaalit
# Durandal
weapon-role-8 = Kiitotien rikkova pommi
# Mk 82 LDGP
weapon-role-9 = 500 lb:n vapaasti putoava pommi
# Mk 82 Snakeye
weapon-role-10 = 500 lb:n jarrutettu pommi matalalta pudotukseen
# Mk 20 Rockeye II
weapon-role-11 = Rypälepommi: panssarit ja aluemaalit
# Mk 122 Fireye
weapon-role-12 = Sytytyspommi
# CBU-72 FAE
weapon-role-13 = Polttoaine-ilmaräjähde: aluemaalit
# Mk 35 incendiary
weapon-role-14 = Sytyttävä rypälepommi
# ISCB-1 mines
weapon-role-15 = Alueen eston miinat
# IR/optical camera
weapon-role-16 = Valokuvatiedustelu maalista
# 1900 lb fuel tank
weapon-role-17 = Lisäpolttoainetta, siirretään pudotettaessa
# Special cargo
weapon-role-18 = Tehtävän tarvikkeet tai rahti
# 20 mm cannon
weapon-role-19 = Tykki (ei asekuormaa)
# AGM-114 Hellfire
weapon-role-20 = Laserohjattu panssarintorjuntaohjus: lentää sinne, minne tähtäinpodi katsoo

## Kuinka kutakin asetta käytetään (kantamat HUD:n km:nä, korkeudet jalkoina)

employment-0 = Kantama: 1-12 km, kauempana vastakkain
employment-1 = Kantama: 1-38 km, kauempana vastakkain
employment-2 =
    Kantama: 9-50 km
    Laukaisu: 5 000-20 000 ft
employment-3 =
    Kantama: 6-14 km (klassinen ohjaus: 13-14 km)
    Laukaisu: 100-500 ft
employment-4 =
    Kantama: 6-41 km
    Laukaisu: 2 000-5 000 ft
employment-5 =
    Kantama: 5-10 km
    Laukaisu: 2 000-5 000 ft
employment-6 =
    Kantama: 1,5 km - 2,5 kertaa korkeus, LOCK tasainen (14 km 15 000 ft:stä, 18 km 25 000 ft:stä)
    Pudotus: 15 000-25 000 ft
employment-8 =
    Kantama: 0,9-1,3 km ennen kiitotietä
    Pudotus: 200-500 ft
employment-9 =
    Kantama: 5-11 km ennen maalia
    Pudotus: 3 000-20 000 ft
employment-12 =
    Kantama: 0,9-2,2 km ennen maalia
    Pudotus: 100-500 ft
employment-16 = Kantama: kuvat 2-8 km:n päästä (mitä lyhyempi, sitä enemmän vastustajia), nokka maaliin
employment-18 = Kantama: pudota kehotteella "Drop supplies now", 4 km:n sisällä pudotusalueesta
employment-20 =
    Kantama: 4-8 km
    Laukaisu: 2 000-3 000 ft
employment-guided-cluster =
    Kantama: 1,5 km - 2,5 kertaa korkeus, LOCK tasainen (3,7 km 3 000 ft:stä, 6 km 5 000 ft:stä)
    Pudotus: 3 000-5 000 ft
employment-medium-retarded =
    Kantama: 1,1-1,6 km ennen maalia
    Pudotus: 300-1 000 ft
employment-low-retarded =
    Kantama: 0,9-1,3 km ennen maalia
    Pudotus: 200-500 ft

## Kannattimet

hardpoint-left-bay = Vasen asekuilu
hardpoint-right-bay = Oikea asekuilu
hardpoint-left-wing-bay = Vasen siiven asekuilu
hardpoint-right-wing-bay = Oikea siiven asekuilu
hardpoint-station-1-left-wingtip = Asema 1, vasen siivenkärki
hardpoint-station-2-left-outer-wing = Asema 2, vasen ulkosiipi
hardpoint-station-3-left-wing = Asema 3, vasen siipi
hardpoint-station-4-left-inner-wing = Asema 4, vasen sisäsiipi
hardpoint-station-5-centreline = Asema 5, keskilinja
hardpoint-station-6-right-inner-wing = Asema 6, oikea sisäsiipi
hardpoint-station-7-right-wing = Asema 7, oikea siipi
hardpoint-station-8-right-outer-wing = Asema 8, oikea ulkosiipi
hardpoint-station-9-right-wingtip = Asema 9, oikea siivenkärki
hardpoint-station-1-left-wingtip-rail = Asema 1, vasemman siivenkärjen kisko
hardpoint-station-2-left-outer-pylon = Asema 2, vasen ulompi kannatin
hardpoint-station-3-left-inner-pylon = Asema 3, vasen sisempi kannatin
hardpoint-station-4-right-inner-pylon = Asema 4, oikea sisempi kannatin
hardpoint-station-5-right-outer-pylon = Asema 5, oikea ulompi kannatin
hardpoint-station-6-right-wingtip-rail = Asema 6, oikean siivenkärjen kisko
hardpoint-tornado-left-wing-rail = Vasen siipi, Sidewinder-kisko
hardpoint-tornado-left-wing-pylon = Vasemman siiven kannatin
hardpoint-tornado-left-shoulder-forward = Vasen olka, edessä
hardpoint-tornado-left-shoulder-aft = Vasen olka, takana
hardpoint-tornado-right-shoulder-aft = Oikea olka, takana
hardpoint-tornado-right-shoulder-forward = Oikea olka, edessä
hardpoint-tornado-right-wing-pylon = Oikean siiven kannatin
hardpoint-tornado-right-wing-rail = Oikea siipi, Sidewinder-kisko
hardpoint-a10-1-left-outer-wing = Asema 1, vasen ulkosiipi
hardpoint-a10-2-left-wing = Asema 2, vasen siipi
hardpoint-a10-3-left-wing = Asema 3, vasen siipi
hardpoint-a10-4-left-centre-wing = Asema 4, vasen keskisiipi
hardpoint-a10-5-left-fuselage = Asema 5, vasen runko
hardpoint-a10-6-centreline = Asema 6, keskilinja
hardpoint-a10-7-right-fuselage = Asema 7, oikea runko
hardpoint-a10-8-right-centre-wing = Asema 8, oikea keskisiipi
hardpoint-a10-9-right-wing = Asema 9, oikea siipi
hardpoint-a10-10-right-wing = Asema 10, oikea siipi
hardpoint-a10-11-right-outer-wing = Asema 11, oikea ulkosiipi
hardpoint-av8b-1-left-rail = Asema 1, vasen Sidewinder-kisko
hardpoint-av8b-3-left-middle-wing = Asema 3, vasen siipi, keskellä
hardpoint-av8b-4-left-inboard-wing = Asema 4, vasen siipi, sisällä
hardpoint-av8b-6-right-inboard-wing = Asema 6, oikea siipi, sisällä
hardpoint-av8b-7-right-middle-wing = Asema 7, oikea siipi, keskellä
hardpoint-av8b-9-right-rail = Asema 9, oikea Sidewinder-kisko
hardpoint-f22-left-side-bay = Vasen sivuasekuilu (Sidewinder)
hardpoint-f22-left-main-bay = Pääasekuilu, vasen puolisko
hardpoint-f22-right-main-bay = Pääasekuilu, oikea puolisko
hardpoint-f22-right-side-bay = Oikea sivuasekuilu (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Asema 4, vasen asekuilu, ulompi
hardpoint-f35c-5-left-inner-bay = Asema 5, vasen asekuilu, sisempi (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Asema 7, oikea asekuilu, sisempi (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Asema 8, oikea asekuilu, ulompi
hardpoint-fa18e-8-right-inner-wing = Asema 8, oikea sisäsiipi
hardpoint-fa18e-10-right-outer-wing = Asema 10, oikea ulkosiipi
hardpoint-fa18e-11-right-wingtip = Asema 11, oikea siivenkärki
hardpoint-a6-1-left-outer-wing = Asema 1, vasen ulkosiipi
hardpoint-a6-2-left-inner-wing = Asema 2, vasen sisäsiipi
hardpoint-a6-4-right-inner-wing = Asema 4, oikea sisäsiipi
hardpoint-a6-5-right-outer-wing = Asema 5, oikea ulkosiipi
hardpoint-f14-1a-left-shoulder = Asema 1A, vasen olkakisko
hardpoint-f14-1b-left-glove = Asema 1B, vasen siiventyvipyloni
hardpoint-f14-2-left-nacelle = Asema 2, vasen moottorigondoli
hardpoint-f14-3-left-front-tunnel = Asema 3, etummainen tunneli, vasen
hardpoint-f14-4-left-rear-tunnel = Asema 4, takimmainen tunneli, vasen
hardpoint-f14-5-right-rear-tunnel = Asema 5, takimmainen tunneli, oikea
hardpoint-f14-6-right-front-tunnel = Asema 6, etummainen tunneli, oikea
hardpoint-f14-7-right-nacelle = Asema 7, oikea moottorigondoli
hardpoint-f14-8b-right-glove = Asema 8B, oikea siiventyvipyloni
hardpoint-f14-8a-right-shoulder = Asema 8A, oikea olkakisko
hardpoint-f111-3a-left-rail = Asema 3A, vasen Sidewinder-kisko
hardpoint-f111-3-left-outer-wing = Asema 3, vasen ulkosiipi
hardpoint-f111-4-left-inner-wing = Asema 4, vasen sisäsiipi
hardpoint-f111-5-right-inner-wing = Asema 5, oikea sisäsiipi
hardpoint-f111-6-right-outer-wing = Asema 6, oikea ulkosiipi
hardpoint-f111-6a-right-rail = Asema 6A, oikea Sidewinder-kisko
hardpoint-f4-1-left-outboard = Asema 1, vasen ulompi pyloni
hardpoint-f4-2a-left-outer-rail = Asema 2A, vasen ulompi Sidewinder-kisko
hardpoint-f4-2-left-inboard = Asema 2, vasen sisempi pyloni
hardpoint-f4-2b-left-inner-rail = Asema 2B, vasen sisempi Sidewinder-kisko
hardpoint-f4-3-left-forward-well = Asema 3, vasen etummainen Sparrow-syvennys
hardpoint-f4-4-left-aft-well = Asema 4, vasen takimmainen Sparrow-syvennys
hardpoint-f4-5-centreline = Asema 5, keskilinja
hardpoint-f4-6-right-aft-well = Asema 6, oikea takimmainen Sparrow-syvennys
hardpoint-f4-7-right-forward-well = Asema 7, oikea etummainen Sparrow-syvennys
hardpoint-f4-8b-right-inner-rail = Asema 8B, oikea sisempi Sidewinder-kisko
hardpoint-f4-8-right-inboard = Asema 8, oikea sisempi pyloni
hardpoint-f4-8a-right-outer-rail = Asema 8A, oikea ulompi Sidewinder-kisko
hardpoint-f4-9-right-outboard = Asema 9, oikea ulompi pyloni
hardpoint-f15e-2a-left-outer-rail = Asema 2A, vasen ulompi ohjuskisko
hardpoint-f15e-2-left-wing = Asema 2, vasen siipipyloni
hardpoint-f15e-2b-left-inner-rail = Asema 2B, vasen sisempi ohjuskisko
hardpoint-f15e-lcft-outer = Vasen konformaalitankki, ulompi rivi
hardpoint-f15e-lcft-inner = Vasen konformaalitankki, sisempi rivi
hardpoint-f15e-3c-left-forward-cft = Asema 3C, vasen konformaalitankki, etummainen ohjus
hardpoint-f15e-4c-left-aft-cft = Asema 4C, vasen konformaalitankki, takimmainen ohjus
hardpoint-f15e-7c-right-aft-cft = Asema 7C, oikea konformaalitankki, takimmainen ohjus
hardpoint-f15e-6c-right-forward-cft = Asema 6C, oikea konformaalitankki, etummainen ohjus
hardpoint-f15e-rcft-inner = Oikea konformaalitankki, sisempi rivi
hardpoint-f15e-rcft-outer = Oikea konformaalitankki, ulompi rivi
hardpoint-f15e-8b-right-inner-rail = Asema 8B, oikea sisempi ohjuskisko
hardpoint-f15e-8-right-wing = Asema 8, oikea siipipyloni
hardpoint-f15e-8a-right-outer-rail = Asema 8A, oikea ulompi ohjuskisko
hardpoint-c5-hold = Ruuma (pudotuslavat)
hardpoint-ch47-cabin = Matkustamo (laskuvarjojääkärit)
weapon-role-21 = Ilma-ilma, infrapunaohjaus, hyvin lyhyt kantama
employment-21 = Kantama: 1-6 km, suurempi suoraan edestä
loadout-none-in-stock = (ei varastossa)
loadout-empties = Tyhjentää aseman { $stations } lastattaessa
loadout-empties-two = Tyhjentää asemat { $first } ja { $second } lastattaessa
hardpoint-oh58-left-pylon = Vasen asepylon
hardpoint-oh58-right-pylon = Oikea asepylon
hardpoint-mh60r-left-outer = Vasen ulompi ripustin (Hellfire-laukaisin)
hardpoint-mh60r-left-inner = Vasen sisempi ripustin
hardpoint-mh60r-right-inner = Oikea sisempi ripustin
hardpoint-typhoon-5-left-front-fuselage = Asema 5, vasen runko, edessä
hardpoint-typhoon-6-left-rear-fuselage = Asema 6, vasen runko, takana
hardpoint-typhoon-7-centreline = Asema 7, keskilinja
hardpoint-typhoon-8-right-rear-fuselage = Asema 8, oikea runko, takana
hardpoint-typhoon-9-right-front-fuselage = Asema 9, oikea runko, edessä
hardpoint-typhoon-10-right-inner-wing = Asema 10, oikea sisäsiipi
hardpoint-typhoon-11-right-wing = Asema 11, oikea siipi
hardpoint-typhoon-12-right-wing = Asema 12, oikea siipi
hardpoint-typhoon-13-right-outer-wing = Asema 13, oikea ulkosiipi
weapon-role-22 = Konekiväärikotelo: ammutaan kuin tykki, nenän suuntaan
employment-22 = Kantama: enintään 1,5 km, 500 panosta koteloa kohden
weapon-role-23 = Anturilaukaistu ase: neljäkymmentä skeetiä ampuu alla olevia ajoneuvoja
employment-23 =
    Ohjautuu pisteeseen, joka merkittiin maalinosoituspodilla irrotettaessa
    Irrotus: SMS-sivun avautumiskorkeuden yläpuolella (500-3 000 ft)
weapon-role-24 = Kevyt torpedo: putoaa laskuvarjolla, etsii veden alla ja hakeutuu sukellusveneeseen
employment-24 =
    Ohjelmoidaan sensorioperaattorin WPN-sivulla: suunta, aktivointiviive, etsintäkuvio
    Irrotus: veden yllä, alle 300 ft ja 100 kt
weapon-role-25 = Kaukoase maamaaleja vastaan: lentää maalille, minkä jälkeen lentäjä ohjaa sitä hakupään kuvan avulla
employment-25 =
    Ohjelmoidaan SLAM-sivulla: matkalentokorkeus, hakupään kytkentäetäisyys, ensisijainen tai toissijainen maali
    Kantama: enintään 250 km, neljä ilmassa kerralla
weapon-role-26 = Liitopommi: liitää osoitettuun pisteeseen; kantama kasvaa pudotuskorkeuden ja nopeuden mukaan
employment-26 =
    Suunnataan podin pisteeseen tai maalukitukseen, muuten päämaaliin
    Kantama: noin 20 km matalalta, jopa 130 km korkealta; ilmatorjunta voi ampua sen alas
weapon-role-27 = Ilmasta laukaistava harhamaali: lentää koneen tunnisteella ilmatorjuntaan ja houkuttelee sen ohjukset
employment-27 =
    Lentää osoitettuun pisteeseen ja sitten suoraan jopa 10 minuuttia
    Vaaraton maaleille
weapon-role-28 = Laskuvarjojääkärit: ryhmä sotilaita pudotettavaksi paikkaan, jonka he valtaavat
employment-28 =
    C-5:n ovista (kaksi ryhmää) tai CH-47:n rampilta (yksi ryhmä) pudotusalueen yllä
    Hyppy 500–1500 ft maanpinnasta, alle 150 kt; suurimman osan ryhmästä on laskeuduttava alueelle
weapon-role-29 = Taktinen häirintäpodi: lyhentää häirityt tutkat niiden läpipolttoetäisyyteen
employment-29 =
    Asetetaan JAM-sivulla: jokaiselle podille tutka tai sektori, päälle tai pois
    Häirintä näkyy kauempaa
weapon-role-30 = Lentokentän rynnäkkösäiliö: levittää laskuvarjoilla kraateripommeja ja panssarimiinoja 500 m kaistalle
employment-30 =
    Pysyy ripustimessa ja pudottaa kahden sekunnin ajan; lennä vaakalennossa ja matalalla maalin yli
    Enintään 1000 ft maanpinnasta; kolme kraateria sulkee kiitotien, miinat odottavat ajoneuvoja
weapon-role-31 = Ohjaamattomat 70 mm:n raketit sarjatulikotelossa: pareittain tai sarjoina ajoneuvoja ja avoimessa maastossa olevia joukkoja vastaan
employment-31 =
    Tähtää rakettitähtäimellä (CCIP): se näyttää, mihin nyt ammuttu raketti osuu
    Paina parille, pidä pohjassa sarjalle; parhaiten loivasta syöksystä alle 4 km:stä
weapon-role-32 = Laserohjatut 70 mm:n raketit: kukin hakeutuu maalinosoitussäiliön laserpisteeseen
employment-32 =
    Suuntaa maalinosoitussäiliö maaliin ja ammu nokan suuntaan; ne kääntyvät pisteeseen
    Enintään 6 km; pidä säiliö maalissa osumaan asti
weapon-role-33 = 1000 lb:n vapaasti putoava pommi
weapon-role-34 = 2000 lb:n vapaasti putoava pommi
weapon-role-35 = Tutkantorjuntaohjus: tutkat ja SAM-asemat, lyhyeltä etäisyydeltä
employment-35 =
    Kantama: 9-20 km
    Laukaisu: 3 000-10 000 ft
weapon-role-36 = Ohjaamattomat 127 mm:n raketit sarjatulikotelossa: pareittain tai sarjoina ajoneuvoja ja avoimessa maastossa olevia joukkoja vastaan
employment-36 =
    Tähtää rakettitähtäimellä (CCIP): se näyttää, mihin nyt ammuttu raketti osuu
    Paina parille, pidä pohjassa sarjalle; parhaiten loivasta syöksystä alle 6 km:stä
weapon-role-37 = Sidewinderista tehty tutkantorjuntaohjus: tutkat ja SAM-asemat, helikopterista tai matalalta
employment-37 =
    Kantama: 1-10 km
    Alle 1 000 ft:n korkeudelta se nousee ja syöksyy tutkaan ylhäältä
# AIM-54C Phoenix
weapon-role-38 = Ilma-ilma, tutkaohjattu, pitkä kantama: jopa kuusi maalia kerralla
employment-38 =
    Kantama: 2-76 km, kauempana vastakkain
    Tutka ohjaa sitä sen maalinseurantaan; oma hakupää 10 mpk:sta (PH ACT: heti kiskolta)
# AIM-7M Sparrow
weapon-role-39 = Ilma-ilma, puoliaktiivinen tutkahakeutuva, keskipitkä kantama
employment-39 =
    Kantama: 1-31 km, kauempana vastakkain
    Pidä tutkan yksittäismaalin seuranta osumaan asti
# AIM-174B
weapon-role-40 = Ilma-ilma, tutkaohjattu, pitkä kantama
employment-40 = Kantama: 3-112 km, kauempana vastakkain
# ALARM
weapon-role-41 = Tutkantorjuntaohjus odotustilalla: tutkat ja SAM-asemat
employment-41 =
    Kantama: 9-32 km lukittuun tutkaan
    Muuten se nousee pisteen yläpuolelle, roikkuu 30 s laskuvarjossaan ja syöksyy alla käynnistyvään tutkaan
# MICA IR
weapon-role-42 = Ilma-ilma, infrapunahakeutuva, keskipitkä kantama
employment-42 = Kantama: 1-22 km, kauempana vastakkain
# MICA EM
weapon-role-43 = Ilma-ilma, tutkahakeutuva, keskipitkä kantama
employment-43 = Kantama: 1-36 km, kauempana vastakkain
# AASM Hammer
weapon-role-44 = Liitopommi: liitää osoitettuun pisteeseen; kantama kasvaa pudotuskorkeuden ja nopeuden mukaan
employment-44 =
    Suunnataan podin pisteeseen tai maalukitukseen, muuten päämaaliin
    Kantama: noin 14 km matalalta, jopa 55 km korkealta; ilmatorjunta voi ampua sen alas
# Meteor
weapon-role-45 = Ilma-ilma, tutkaohjattu, pitkä kantama
employment-45 = Kantama: 1-72 km, kauempana vastakkain
# ASRAAM
weapon-role-46 = Ilma-ilma, infrapunahakeutuva, lyhyt kantama
employment-46 = Kantama: 1-27 km, kauempana vastakkain
loadout-wingmen = SIIPIMIEHET
    .facts = 1–3 tekoälysiipimiestä samalla koneella ja samoilla aseilla nousee porrastetusti kanssasi (tai liittyy seuraasi ilmassa) ja lentää V-muodostelmassa; radiovalikko ({ KEY("RadioMenu") }) antaa niille käskyt

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Kerää tiedustelutietoa DLIR:llä seuratusta maalista
employment-sigint =
    Valitse SIGINT POD; Enter kytkee keräyksen päälle ja pois.
    Avaa pommikuilu ja pidä tiedustelumaali lukittuna DLIR:ssä keräysetäisyydellä.
    Peittyminen, muisti, menetetty seuranta, sää ja suljetut luukut keskeyttävät keräyksen; edistyminen säilyy maalikohtaisesti.
    Vaadittu etäisyys ja aika riippuvat vaikeustasosta; edistyminen näkyy keskimmäisessä MFD:ssä.
