# Ginkluotės redaktorius (src/loadout.rs). Ginklų pavadinimai tikrieji, neversti.

loadout-none = Nėra
loadout-briefed = INSTRUKTAŽAS
    .facts = Krovinys, su kuriuo misija buvo suplanuota instruktaže
loadout-own = Jūsų pačių ginkluotė: ji vėl bus kituose tokio tipo misijose su šiuo orlaiviu. { loadout-briefed } grąžina misijos ginkluotę.
loadout-clear = IŠVALYTI
    .facts = Visi pakabos taškai tušti
loadout-sync = SINCHR. GRANDĮ
    .facts = Kiti šios misijos dalyviai, dar esantys instruktaže, gauna šį orlaivį ir šią ginkluotę
loadout-synced = Orlaivis ir ginkluotė iš { $name }, misijos planuotojo
loadout-done = GERAI
loadout-no-hardpoints = Nėra pakabos taškų
loadout-no-stores = Šis orlaivis nenešioja krovinio
loadout-fantasy = Tikrame orlaivyje jo nėra
loadout-empty = Tuščia
loadout-out-of-stock = Šiai misijai atsargų nėra
loadout-mirror = Vienodai abiejose pusėse
    .facts = Pakrauna ir { $station }
loadout-stores = Krovinys
loadout-stations = Pakabinimo taškai
loadout-click-drawing = Arba spustelėkite tašką brėžinyje
loadout-needs-equipment = Misijai reikia jos kameros arba specialios įrangos

## Kam skirtas kiekvienas ginklas (ginklų tipai nuo 0 iki 20)

# AIM-9M Sidewinder
weapon-role-0 = Oras-oras, infraraudonųjų spindulių vedimas, mažas nuotolis
# AIM-120A AMRAAM
weapon-role-1 = Oras-oras, radaro vedimas, vidutinis nuotolis
# AGM-88A HARM
weapon-role-2 = Priešradarinė raketa: radarai ir SAM objektai
# Penguin 3 ASM
weapon-role-3 = Priešlaivinė raketa
# AGM-84A Harpoon
weapon-role-4 = Tolimojo nuotolio priešlaivinė raketa
# AGM-65 Maverick
weapon-role-5 = TV vedama raketa: transporto priemonės, bunkeriai, pastatai
# GBU-12 Paveway
weapon-role-6 = Lazeriu vedama bomba: sutvirtinti taikiniai
# Mk 20 Rockeye
weapon-role-7 = Kasetinė bomba: minkšti ir ploto taikiniai
# Durandal
weapon-role-8 = Pakilimo tako kraterius darančioji bomba
# Mk 82 LDGP
weapon-role-9 = 500 lb laisvai krintanti bomba
# Mk 82 Snakeye
weapon-role-10 = 500 lb stabdoma bomba žemam numetimui
# Mk 20 Rockeye II
weapon-role-11 = Kasetinė bomba: šarvuotiems ir ploto taikiniams
# Mk 122 Fireye
weapon-role-12 = Padegamoji bomba
# CBU-72 FAE
weapon-role-13 = Kuro ir oro mišinio sprogmuo: ploto taikiniai
# Mk 35 incendiary
weapon-role-14 = Padegamoji kasetinė bomba
# ISCB-1 mines
weapon-role-15 = Ploto uždraudimo minos
# IR/optical camera
weapon-role-16 = Taikinio žvalgybinės nuotraukos
# 1900 lb fuel tank
weapon-role-17 = Papildomas kuras, perpumpuojamas numetus
# Special cargo
weapon-role-18 = Misijos reikmenys ar krovinys
# 20 mm cannon
weapon-role-19 = Patranka (ne krovinys)
# AGM-114 Hellfire
weapon-role-20 = Lazeriu vedama prieššarvinė raketa: skrenda ten, kur žiūri žymėjimo konteineris

## Kaip naudojamas kiekvienas ginklas (nuotoliai HUD km, aukščiai pėdomis)

employment-0 = Nuotolis: 1-12 km, toliau iš priekio
employment-1 = Nuotolis: 1-38 km, toliau iš priekio
employment-2 =
    Nuotolis: 9-50 km
    Paleidimas: 5 000-20 000 ft
employment-3 =
    Nuotolis: 6-14 km (klasikinis vedimas: 13-14 km)
    Paleidimas: 100-500 ft
employment-4 =
    Nuotolis: 6-41 km
    Paleidimas: 2 000-5 000 ft
employment-5 =
    Nuotolis: 5-10 km
    Paleidimas: 2 000-5 000 ft
employment-6 =
    Nuotolis: nuo 1,5 km iki 2,5 aukščio, LOCK pastovus (14 km iš 15 000 ft, 18 km iš 25 000 ft)
    Numetimas: 15 000-25 000 ft
employment-8 =
    Nuotolis: 0,9-1,3 km prieš pakilimo taką
    Numetimas: 200-500 ft
employment-9 =
    Nuotolis: 5-11 km prieš taikinį
    Numetimas: 3 000-20 000 ft
employment-12 =
    Nuotolis: 0,9-2,2 km prieš taikinį
    Numetimas: 100-500 ft
employment-16 = Nuotolis: nuotraukos iš 2-8 km (kuo arčiau, tuo daugiau priešininkų), nosis į taikinį
employment-18 = Nuotolis: numeskite paskelbus "Drop supplies now", ne toliau kaip 4 km nuo numetimo zonos
employment-20 =
    Nuotolis: 4-8 km
    Paleidimas: 2 000-3 000 ft
employment-guided-cluster =
    Nuotolis: nuo 1,5 km iki 2,5 aukščio, LOCK pastovus (3,7 km iš 3 000 ft, 6 km iš 5 000 ft)
    Numetimas: 3 000-5 000 ft
employment-medium-retarded =
    Nuotolis: 1,1-1,6 km prieš taikinį
    Numetimas: 300-1 000 ft
employment-low-retarded =
    Nuotolis: 0,9-1,3 km prieš taikinį
    Numetimas: 200-500 ft

## Pakabos taškai

hardpoint-left-bay = Kairysis skyrius
hardpoint-right-bay = Dešinysis skyrius
hardpoint-left-wing-bay = Kairiojo sparno skyrius
hardpoint-right-wing-bay = Dešiniojo sparno skyrius
hardpoint-station-1-left-wingtip = Stotis 1, kairysis sparno galas
hardpoint-station-2-left-outer-wing = Stotis 2, kairysis išorinis sparnas
hardpoint-station-3-left-wing = Stotis 3, kairysis sparnas
hardpoint-station-4-left-inner-wing = Stotis 4, kairysis vidinis sparnas
hardpoint-station-5-centreline = Stotis 5, centrinė linija
hardpoint-station-6-right-inner-wing = Stotis 6, dešinysis vidinis sparnas
hardpoint-station-7-right-wing = Stotis 7, dešinysis sparnas
hardpoint-station-8-right-outer-wing = Stotis 8, dešinysis išorinis sparnas
hardpoint-station-9-right-wingtip = Stotis 9, dešinysis sparno galas
hardpoint-station-1-left-wingtip-rail = Stotis 1, kairiojo sparno galo bėgelis
hardpoint-station-2-left-outer-pylon = Stotis 2, kairysis išorinis pylonas
hardpoint-station-3-left-inner-pylon = Stotis 3, kairysis vidinis pylonas
hardpoint-station-4-right-inner-pylon = Stotis 4, dešinysis vidinis pylonas
hardpoint-station-5-right-outer-pylon = Stotis 5, dešinysis išorinis pylonas
hardpoint-station-6-right-wingtip-rail = Stotis 6, dešiniojo sparno galo bėgelis
hardpoint-tornado-left-wing-rail = Kairysis sparnas, Sidewinder bėgelis
hardpoint-tornado-left-wing-pylon = Kairiojo sparno pylonas
hardpoint-tornado-left-shoulder-forward = Kairysis petys, priekyje
hardpoint-tornado-left-shoulder-aft = Kairysis petys, gale
hardpoint-tornado-right-shoulder-aft = Dešinysis petys, gale
hardpoint-tornado-right-shoulder-forward = Dešinysis petys, priekyje
hardpoint-tornado-right-wing-pylon = Dešiniojo sparno pylonas
hardpoint-tornado-right-wing-rail = Dešinysis sparnas, Sidewinder bėgelis
hardpoint-a10-1-left-outer-wing = Stotis 1, kairysis išorinis sparnas
hardpoint-a10-2-left-wing = Stotis 2, kairysis sparnas
hardpoint-a10-3-left-wing = Stotis 3, kairysis sparnas
hardpoint-a10-4-left-centre-wing = Stotis 4, kairysis vidurinis sparnas
hardpoint-a10-5-left-fuselage = Stotis 5, kairysis fiuzeliažas
hardpoint-a10-6-centreline = Stotis 6, centrinė linija
hardpoint-a10-7-right-fuselage = Stotis 7, dešinysis fiuzeliažas
hardpoint-a10-8-right-centre-wing = Stotis 8, dešinysis vidurinis sparnas
hardpoint-a10-9-right-wing = Stotis 9, dešinysis sparnas
hardpoint-a10-10-right-wing = Stotis 10, dešinysis sparnas
hardpoint-a10-11-right-outer-wing = Stotis 11, dešinysis išorinis sparnas
hardpoint-av8b-1-left-rail = Stotis 1, kairysis Sidewinder bėgelis
hardpoint-av8b-3-left-middle-wing = Stotis 3, kairysis sparnas, vidurys
hardpoint-av8b-4-left-inboard-wing = Stotis 4, kairysis sparnas, prie fiuzeliažo
hardpoint-av8b-6-right-inboard-wing = Stotis 6, dešinysis sparnas, prie fiuzeliažo
hardpoint-av8b-7-right-middle-wing = Stotis 7, dešinysis sparnas, vidurys
hardpoint-av8b-9-right-rail = Stotis 9, dešinysis Sidewinder bėgelis
hardpoint-f22-left-side-bay = Kairysis šoninis skyrius (Sidewinder)
hardpoint-f22-left-main-bay = Pagrindinis skyrius, kairioji pusė
hardpoint-f22-right-main-bay = Pagrindinis skyrius, dešinioji pusė
hardpoint-f22-right-side-bay = Dešinysis šoninis skyrius (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Stotis 4, kairysis skyrius, išorinė
hardpoint-f35c-5-left-inner-bay = Stotis 5, kairysis skyrius, vidinė (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Stotis 7, dešinysis skyrius, vidinė (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Stotis 8, dešinysis skyrius, išorinė
hardpoint-fa18e-8-right-inner-wing = Stotis 8, dešinysis vidinis sparnas
hardpoint-fa18e-10-right-outer-wing = Stotis 10, dešinysis išorinis sparnas
hardpoint-fa18e-11-right-wingtip = Stotis 11, dešinysis sparno galas
hardpoint-a6-1-left-outer-wing = Stotis 1, kairysis išorinis sparnas
hardpoint-a6-2-left-inner-wing = Stotis 2, kairysis vidinis sparnas
hardpoint-a6-4-right-inner-wing = Stotis 4, dešinysis vidinis sparnas
hardpoint-a6-5-right-outer-wing = Stotis 5, dešinysis išorinis sparnas
hardpoint-f14-1a-left-shoulder = Stotis 1A, kairysis peties bėgis
hardpoint-f14-1b-left-glove = Stotis 1B, kairysis sparno šaknies pilonas
hardpoint-f14-2-left-nacelle = Stotis 2, kairioji variklio gondola
hardpoint-f14-3-left-front-tunnel = Stotis 3, priekinis tunelis, kairė
hardpoint-f14-4-left-rear-tunnel = Stotis 4, galinis tunelis, kairė
hardpoint-f14-5-right-rear-tunnel = Stotis 5, galinis tunelis, dešinė
hardpoint-f14-6-right-front-tunnel = Stotis 6, priekinis tunelis, dešinė
hardpoint-f14-7-right-nacelle = Stotis 7, dešinioji variklio gondola
hardpoint-f14-8b-right-glove = Stotis 8B, dešinysis sparno šaknies pilonas
hardpoint-f14-8a-right-shoulder = Stotis 8A, dešinysis peties bėgis
hardpoint-f111-3a-left-rail = Stotis 3A, kairysis Sidewinder bėgelis
hardpoint-f111-3-left-outer-wing = Stotis 3, kairysis išorinis sparnas
hardpoint-f111-4-left-inner-wing = Stotis 4, kairysis vidinis sparnas
hardpoint-f111-5-right-inner-wing = Stotis 5, dešinysis vidinis sparnas
hardpoint-f111-6-right-outer-wing = Stotis 6, dešinysis išorinis sparnas
hardpoint-f111-6a-right-rail = Stotis 6A, dešinysis Sidewinder bėgelis
hardpoint-f4-1-left-outboard = Stotis 1, kairysis išorinis pilonas
hardpoint-f4-2a-left-outer-rail = Stotis 2A, kairysis išorinis Sidewinder bėgelis
hardpoint-f4-2-left-inboard = Stotis 2, kairysis vidinis pilonas
hardpoint-f4-2b-left-inner-rail = Stotis 2B, kairysis vidinis Sidewinder bėgelis
hardpoint-f4-3-left-forward-well = Stotis 3, kairysis priekinis Sparrow lizdas
hardpoint-f4-4-left-aft-well = Stotis 4, kairysis galinis Sparrow lizdas
hardpoint-f4-5-centreline = Stotis 5, centrinė linija
hardpoint-f4-6-right-aft-well = Stotis 6, dešinysis galinis Sparrow lizdas
hardpoint-f4-7-right-forward-well = Stotis 7, dešinysis priekinis Sparrow lizdas
hardpoint-f4-8b-right-inner-rail = Stotis 8B, dešinysis vidinis Sidewinder bėgelis
hardpoint-f4-8-right-inboard = Stotis 8, dešinysis vidinis pilonas
hardpoint-f4-8a-right-outer-rail = Stotis 8A, dešinysis išorinis Sidewinder bėgelis
hardpoint-f4-9-right-outboard = Stotis 9, dešinysis išorinis pilonas
hardpoint-f15e-2a-left-outer-rail = Stotis 2A, kairysis išorinis raketos bėgelis
hardpoint-f15e-2-left-wing = Stotis 2, kairiojo sparno pilonas
hardpoint-f15e-2b-left-inner-rail = Stotis 2B, kairysis vidinis raketos bėgelis
hardpoint-f15e-lcft-outer = Kairysis konforminis bakas, išorinė eilė
hardpoint-f15e-lcft-inner = Kairysis konforminis bakas, vidinė eilė
hardpoint-f15e-3c-left-forward-cft = Stotis 3C, kairysis konforminis bakas, priekinė raketa
hardpoint-f15e-4c-left-aft-cft = Stotis 4C, kairysis konforminis bakas, galinė raketa
hardpoint-f15e-7c-right-aft-cft = Stotis 7C, dešinysis konforminis bakas, galinė raketa
hardpoint-f15e-6c-right-forward-cft = Stotis 6C, dešinysis konforminis bakas, priekinė raketa
hardpoint-f15e-rcft-inner = Dešinysis konforminis bakas, vidinė eilė
hardpoint-f15e-rcft-outer = Dešinysis konforminis bakas, išorinė eilė
hardpoint-f15e-8b-right-inner-rail = Stotis 8B, dešinysis vidinis raketos bėgelis
hardpoint-f15e-8-right-wing = Stotis 8, dešiniojo sparno pilonas
hardpoint-f15e-8a-right-outer-rail = Stotis 8A, dešinysis išorinis raketos bėgelis
hardpoint-c5-hold = Krovinių skyrius (numetami padėklai)
hardpoint-ch47-cabin = Salonas (parašiutininkai)
weapon-role-21 = Oras-oras, infraraudonųjų spindulių vedimas, labai trumpas nuotolis
employment-21 = Nuotolis: 1-6 km, didesnis iš priekio
loadout-none-in-stock = (nėra sandėlyje)
loadout-empties = Ištuština stotį { $stations } pakraunant
loadout-empties-two = Ištuština stotis { $first } ir { $second } pakraunant
hardpoint-oh58-left-pylon = Kairysis ginkluotės pilonas
hardpoint-oh58-right-pylon = Dešinysis ginkluotės pilonas
hardpoint-mh60r-left-outer = Kairysis išorinis pakabinimo taškas (Hellfire paleidimo įrenginys)
hardpoint-mh60r-left-inner = Kairysis vidinis pakabinimo taškas
hardpoint-mh60r-right-inner = Dešinysis vidinis pakabinimo taškas
hardpoint-typhoon-5-left-front-fuselage = Stotis 5, kairysis fiuzeliažas, priekyje
hardpoint-typhoon-6-left-rear-fuselage = Stotis 6, kairysis fiuzeliažas, gale
hardpoint-typhoon-7-centreline = Stotis 7, centrinė linija
hardpoint-typhoon-8-right-rear-fuselage = Stotis 8, dešinysis fiuzeliažas, gale
hardpoint-typhoon-9-right-front-fuselage = Stotis 9, dešinysis fiuzeliažas, priekyje
hardpoint-typhoon-10-right-inner-wing = Stotis 10, dešinysis vidinis sparnas
hardpoint-typhoon-11-right-wing = Stotis 11, dešinysis sparnas
hardpoint-typhoon-12-right-wing = Stotis 12, dešinysis sparnas
hardpoint-typhoon-13-right-outer-wing = Stotis 13, dešinysis išorinis sparnas
weapon-role-22 = Kulkosvaidžio konteineris: šaudo kaip patranka, išilgai nosies
employment-22 = Nuotolis: iki 1,5 km, 500 šovinių konteineryje
weapon-role-23 = Jutikliniu sprogdikliu valdomas ginklas: keturiasdešimt skeet šauna į apačioje esančias mašinas
employment-23 =
    Nukreipiamas į tašką, pažymėtą taikymo konteineriu numetimo metu
    Numetimas: virš SMS puslapyje nustatyto atsidarymo aukščio (500-3 000 ft)
weapon-role-24 = Lengvoji torpeda: leidžiasi parašiutu, ieško po vandeniu ir nusitaiko į povandeninį laivą
employment-24 =
    Programuojama jutiklių operatoriaus WPN puslapyje: kursas, aktyvinimo delsa, paieškos schema
    Numetimas: virš vandens, žemiau 300 ft ir 100 kt
weapon-role-25 = Tolimo nuotolio raketa prieš antžeminius taikinius: skrenda iki taikinio, o tada pilotas ją valdo pagal ieškiklio vaizdą
employment-25 =
    Programuojama SLAM puslapyje: skrydžio aukštis, ieškiklio įjungimo nuotolis, pagrindinis ar atsarginis taikinys
    Nuotolis: iki 250 km, keturios ore vienu metu
weapon-role-26 = Sklandanti bomba: sklendžia į nurodytą tašką; nuotolis auga su numetimo aukščiu ir greičiu
employment-26 =
    Taikoma į konteinerio tašką arba žemės užrakinimą, kitaip į pagrindinį taikinį
    Nuotolis: apie 20 km žemai, iki 130 km iš aukštai; oro gynyba gali ją numušti
weapon-role-27 = Iš oro paleidžiamas masalas: skrenda su lėktuvo signatūra į oro gynybą ir pritraukia jos raketas
employment-27 =
    Skrenda į nurodytą tašką, tada tiesiai iki 10 minučių
    Taikiniams nepavojingas
weapon-role-28 = Parašiutininkai: karių grupė, išmetama virš vietovės, kurią jie užima
employment-28 =
    Pro C-5 duris (dvi grupės) arba CH-47 rampą (viena grupė) virš išmetimo zonos
    Šuolis 500–1500 ft virš žemės, lėčiau nei 150 kt; dauguma grupės turi nusileisti zonoje
weapon-role-29 = Taktinis trukdžių konteineris: sumažina trukdomų radarų nuotolį iki prasiveržimo nuotolio
employment-29 =
    Nustatomas JAM puslapyje: kiekvienam konteineriui radaras ar sektorius, įjungta ar išjungta
    Trukdymas daro tave matomą iš toliau
weapon-role-30 = Aerodromų atakos konteineris: parašiutais išbarsto kraterius darančias bombeles ir prieštankines minas 500 m juosta
employment-30 =
    Lieka ant pilono ir barsto dvi sekundes; skriskite horizontaliai ir žemai virš taikinio
    Ne aukščiau kaip 1000 ft virš žemės; trys krateriai uždaro taką, minos laukia transporto priemonių
weapon-role-31 = Nevaldomos 70 mm raketos konteineryje: poromis ar serijomis prieš transporto priemones ir atvirus karius
employment-31 =
    Taikykitės raketų taikikliu (CCIP): jis rodo, kur nukris dabar paleista raketa
    Paspauskite porai, laikykite serijai; geriausia iš nuožulnaus pikiravimo iki 4 km
weapon-role-32 = Lazeriu valdomos 70 mm raketos: kiekviena skrenda į taikymo konteinerio lazerio tašką
employment-32 =
    Nukreipkite konteinerį į taikinį ir šaukite pagal nosį; jos pasisuka į tašką
    Iki 6 km; laikykite konteinerį ant taikinio iki pataikymo
weapon-role-33 = 1000 lb laisvai krintanti bomba
weapon-role-34 = 2000 lb laisvai krintanti bomba
weapon-role-35 = Priešradarinė raketa: radarai ir SAM objektai, mažu nuotoliu
employment-35 =
    Nuotolis: 9-20 km
    Paleidimas: 3 000-10 000 ft
weapon-role-36 = Nevaldomos 127 mm raketos konteineryje: poromis ar serijomis prieš transporto priemones ir atvirus karius
employment-36 =
    Taikykitės raketų taikikliu (CCIP): jis rodo, kur nukris dabar paleista raketa
    Paspauskite porai, laikykite serijai; geriausia iš nuožulnaus pikiravimo iki 6 km
weapon-role-37 = Iš Sidewinder padaryta priešradarinė raketa: radarai ir SAM objektai, iš sraigtasparnio ar žemai
employment-37 =
    Nuotolis: 1-10 km
    Žemiau 1 000 ft ji pakyla ir smenga į radarą iš viršaus
# AIM-54C Phoenix
weapon-role-38 = Oras-oras, radaru valdoma, didelis nuotolis: iki šešių taikinių vienu metu
employment-38 =
    Nuotolis: 2-76 km, toliau iš priekio
    Radaras ją veda jos pėdsaku; savo galvutė nuo 10 jūrmylių (PH ACT: nuo bėgio)
# AIM-7M Sparrow
weapon-role-39 = Oras-oras, pusiau aktyvus radaro vedimas, vidutinis nuotolis
employment-39 =
    Nuotolis: 1-31 km, toliau iš priekio
    Laikykite radaro vieno taikinio sekimą iki pataikymo
# AIM-174B
weapon-role-40 = Oras-oras, radaru valdoma, didelis nuotolis
employment-40 = Nuotolis: 3-112 km, toliau iš priekio
# ALARM
weapon-role-41 = Priešradarinė raketa su laukimo režimu: radarai ir SAM objektai
employment-41 =
    Nuotolis: 9-32 km į užfiksuotą radarą
    Kitaip ji pakyla virš taško, 30 s kabo ant parašiuto ir smigia į apačioje įsijungusį radarą
# MICA IR
weapon-role-42 = Oras-oras, infraraudonųjų spindulių vedimas, vidutinis nuotolis
employment-42 = Nuotolis: 1-22 km, toliau iš priekio
# MICA EM
weapon-role-43 = Oras-oras, radaro vedimas, vidutinis nuotolis
employment-43 = Nuotolis: 1-36 km, toliau iš priekio
# AASM Hammer
weapon-role-44 = Sklandanti bomba: sklendžia į nurodytą tašką; nuotolis auga su numetimo aukščiu ir greičiu
employment-44 =
    Taikoma į konteinerio tašką arba žemės užrakinimą, kitaip į pagrindinį taikinį
    Nuotolis: apie 14 km žemai, iki 55 km iš aukštai; oro gynyba gali ją numušti
# Meteor
weapon-role-45 = Oras-oras, radaru valdoma, didelis nuotolis
employment-45 = Nuotolis: 1-72 km, toliau iš priekio
# ASRAAM
weapon-role-46 = Oras-oras, infraraudonųjų spindulių vedimas, mažas nuotolis
employment-46 = Nuotolis: 1-27 km, toliau iš priekio
loadout-wingmen = SPARNININKAI
    .facts = 1–3 DI sparnininkai tuo pačiu orlaiviu su ta pačia ginkluote kyla su jumis pakopomis (arba prisijungia ore) ir skrenda V rikiuote; radijo meniu ({ KEY("RadioMenu") }) duoda jiems įsakymus

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Rinkti žvalgybos duomenis apie DLIR sekamą taikinį
employment-sigint =
    Pasirinkite SIGINT POD; Enter įjungia ir išjungia rinkimą.
    Atidarykite skyrių ir laikykite žvalgybos taikinį užfiksuotą DLIR, rinkimo nuotolyje.
    Maskavimas, atmintis, prarastas sekimas, oras ir uždarytos durys sustabdo rinkimą; pažanga saugoma kiekvienam taikiniui.
    Reikiamas nuotolis ir laikas priklauso nuo sudėtingumo; pažangą rodo vidurinis MFD.
