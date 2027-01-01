# Pagrindinis meniu ir pavienės misijos ekranas (src/menu.rs).

## Operacijų teatrai (stealth_host::theater::THEATERS)

theater-libya = Libija (1986)
    .facts =
        Sidros įlanka ir Libijos pakrantė
        Operacijos El Dorado Canyon laikai
        Dažniausiai giedras dykumos dangus
theater-persian_gulf = Persijos įlanka (1984)
    .facts =
        Irano ir Irako tanklaivių karo laikai
        Virš vandens ir pakrantės dykumos
        Giedriausias oras iš visų operacijų teatrų
theater-north_cape = Šiaurės kyšulys
    .facts =
        Arktinė Norvegija ir Kolos pusiasalis
        Sovietų Šiaurės laivyno namai
        Dažnas žemas debesuotumas
theater-central_europe = Vidurio Europa
    .facts =
        NATO prieš Varšuvos paktą virš Vokietijos
        Giedras dangus tik 15 % laiko
theater-vietnam = Vietnamas
    .facts =
        Hanojaus ir Haifongo sritis
        Džiunglių ir kalnų vietovė
        Perkūnijos 30 % misijų
theater-middle_east = Artieji Rytai
    .facts =
        Rytų Viduržemio jūra ir Levantas
        Dažniausiai giedras dangus
theater-desert_storm = Dykumos audra
    .facts =
        Kuveitas ir Irakas, 1991 m.
        Tikrasis F-117A kovinis debiutas
        Dažniausiai giedras dykumos dangus
theater-cuba = Kuba
    .facts =
        Karibų salos operacijų teatras
        Jūros ir sausumos taikiniai
        Tropikai: audros 15 % misijų
theater-korea = Korėja
    .facts =
        Korėjos pusiasalis į šiaurę nuo DMZ
        Kalnuota vietovė
        Kintantis oras, galimas bet kokis dangus
theater-ukraine = Ukraina (2026)
    .facts =
        Rytų Ukraina, Krymas ir pietų Rusija
        Fronto linija nuo Charkivo iki Chersono liepsnoja
        Atviri laukai, subombarduoti miestai prie fronto
theater-gulf_of_finland = Suomijos įlanka (2027)
    .facts =
        Pietų Suomija, Estija ir Sankt Peterburgo regionas
        Prie Suomijos ir Estijos sienų prasideda karas
        Spygliuočių miškai, ežerai ir pilka šiaurės jūra
theater-suwalki = Suvalkų koridorius (2027)
    .facts =
        Karaliaučius, šiaurės rytų Lenkija, Lietuva ir vakarų Baltarusija
        Rusijos replės užsiveria aplink Suvalkų koridorių
        Ežerai, miškai ir dirbami laukai

## Situacijos (kovos veiksmų taisyklės)

roe-0 = Šaltasis karas
    .facts =
        Slapta taikos meto operacija
        Svarbiausia likti nepastebėtam
        Mažiau priešo orlaivių patruliuoja
        Tikslios kovos veiksmų taisyklės pateiktos instruktaže
roe-1 = Ribotas karas
    .facts =
        Regioninis ginkluotas konfliktas
        Priešo priešlėktuvinė gynyba budi
        Daugiau priešo orlaivių nei per Šaltąjį karą
roe-2 = Įprastinis karas
    .facts =
        Visaverčio masto karas
        Visos priešo pajėgos aktyvios
        Daugiau priešo orlaivių nei per Šaltąjį karą

## Misijų rūšys

kind-strike = Smūgis
    .facts =
        Sunaikinti, nufotografuoti arba pasiekti antžeminį taikinį
        Pagrindinis ir antrinis tikslas
        Oras-žemė ginkluotė
kind-air = Oras-oras
    .facts =
        Perimti priešo orlaivį
        Transportiniai lėktuvai, bombonešiai arba naikintuvų patruliai
        Oras-oras raketų ginkluotė
kind-strike-training = Smūgio treniruotė
    .facts =
        Treniruočių smūgio misija
        Išmokite ginklų ir navigacijos
kind-air-training = Oro kovos treniruotė
    .facts =
        Treniruočių oras-oras misija
        Išmokite perėmimų ir raketų
kind-drone-defense = Dronų gynyba
    .facts =
        Tik Ukraina, Suomijos įlanka ir Suvalkų koridorius
        Sustabdykite Geran atakos dronų bangą, kol ji nepasiekė miesto ar atominės elektrinės
        Paskui subombarduokite jų paleidimo vietą
kind-cap = Kovinis oro patruliavimas
    .facts =
        Kelias minutes ginkite aerodromą ar vietovę nuo smogiamųjų lėktuvų
        Be antžeminio taikinio; raketos „oras–oras“
kind-intercept = Perėmimas
    .facts =
        Numuškite smogiamuosius lėktuvus, kol jie nepasiekė taikinio
        Be antžeminio taikinio; raketos „oras–oras“
kind-cas = Artimoji oro parama
    .facts =
        Sunaikinkite tankų grupę aplink vietovę arba judančią koloną
        A-10, sraigtasparniams ir visiems smogiamiesiems lėktuvams
quick-patriot = Patriot baterija
    .facts =
        Užimk Patriot baterijos pultą
        Priešo atakos lėktuvai puola aerodromą, kurį ji saugo
quick-gepard = Gepard
    .facts =
        Užimk Gepard priešlėktuvinį pabūklą
        Sraigtasparniai, lėktuvai ir atakos dronai puola aerodromą, kurį jis saugo
quick-drones = Dronų vadavietė
    .facts =
        Valdyk žvalgybos, atakos ir perėmimo dronus iš fronto
        Surask ir sunaikink netoliese priešo pabūklus ir ZRK

## Priešininkai

opponents-0 = Naujokai
    .facts =
        Nepatyrusios priešo įgulos
        Lengviausias nustatymas
opponents-1 = Įprasti
    .facts =
        Vidutinės priešo įgulos
        Numatytasis nustatymas
opponents-2 = Veteranai
    .facts =
        Patyrusios priešo įgulos
        Daugiau laivų ir patruliavimų
opponents-3 = Elitas
    .facts =
        Geriausi priešo lakūnai ir SAM įgulos
        Sunkiausias nustatymas
opponents-free = Laisvas skrydis
    .facts =
        Jokių priešo pajėgų, tik savi lėktuvai
        Skriskite maršrutu virš atsitiktinių vietų arba kur norite
section-air-defences = Priešlėktuvinė gynyba
air-defences-none = Nėra
    .facts =
        Jokių SAM pozicijų ir pabūklų
        Pavojingi tik priešo naikintuvai
air-defences-low = Silpna
    .facts =
        Maždaug pusė SAM pozicijų, senesni tipai
        Perpus mažiau pabūklų
air-defences-normal = Įprasta
    .facts =
        Pagal padėtį ir priešininkus
        Numatytasis nustatymas
air-defences-high = Stipri
    .facts =
        Visos SAM pozicijos veikia, naujesni tipai
        Dvigubai daugiau pabūklų
section-enemy-aircraft = Priešo lėktuvai
enemy-aircraft-none = Nėra
    .facts =
        Jokių priešo naikintuvų
        Oro užduoties taikinys vis tiek skrenda
enemy-aircraft-low = Mažai
    .facts =
        Perpus mažiau patrulių
        Ne daugiau kaip du kilimai pagal aliarmą
enemy-aircraft-normal = Įprasta
    .facts =
        Pagal padėtį ir priešininkus
        Numatytasis nustatymas
enemy-aircraft-high = Daug
    .facts =
        Antras patrulis šalia kiekvieno
        Kilimai pagal aliarmą dvigubai dažniau
section-length = Misijos trukmė
length-short = Trumpa
    .facts =
        Taikiniai arti bazių
        Trumpi etapai, maždaug pusė įprasto maršruto
length-medium = Vidutinė
    .facts =
        Įprasti atstumai
        Standartinis nustatymas
length-long = Ilga
    .facts =
        Tolimos bazės ir taikiniai
        Ilgi etapai, maždaug pusantro karto ilgesnis maršrutas
section-support = Parama
support-none = Nėra
    .facts =
        Skrendate vieni
support-wingman = Sparnininkai
    .facts =
        1–3 DI sparnininkai jūsų lėktuvo tipu
        Vykdo jūsų radijo komandas
support-sead = SEAD grupė
    .facts =
        F-16 pakyla prieš jus
        HARM į SAM pozicijas jūsų maršrute
support-both = Sparnininkai + SEAD
    .facts =
        DI sparnininkai ir F-16 priekyje
        HARM į SAM pozicijas jūsų maršrute
ff-title = Laisvas skrydis
ff-summary = Niekur nėra priešo pajėgų: tik savi lėktuvai ir daliniai. Skriskite kur norite.
ff-objective = Siūlomas maršrutas: { $route }, tada atgal į { $base }.

## Oras

sky-random = Atsitiktinis
    .facts =
        Parenkamas pagal operacijų teatro klimatą
        Keičiasi su kiekviena nauja misija
        Debesys užstoja matomumą abiem pusėms
sky-clear = Giedras
    .facts =
        Be debesų
        Matomumas 40 km
        Klasikinis DOS eros dangus
sky-scattered = Išsklaidyti debesys
    .facts =
        Kamuoliniai debesys 20-45 %, pagrindas 2 500-6 000 ft
        Kartais aukštai plonas aukštutinis sluoksninis debesuotumas
        Matomumas 30 km
sky-broken = Plyšiuojantis debesuotumas
    .facts =
        Kamuoliniai debesys 45-70 %, pagrindas 2 000-5 000 ft
        Dažnai viršuje sluoksninių kamuolinių debesų sluoksnis
        Matomumas 25 km
sky-overcast = Apniukęs
    .facts =
        Sluoksniniai debesys 80-100 %, pagrindas 1 500-5 000 ft
        Žemiau keli kamuolinių debesų gabalai
        Matomumas 20 km
sky-storm = Audra
    .facts =
        Kupolinių lietaus debesų bokštai iki 40 000 ft
        Žemi sluoksniniai ir kamuoliniai debesys nuo 1 000 ft
        Matomumas 8 km
menu-random-cover = Atsitiktinis debesuotumas
    .facts =
        Pagrindinio debesų sluoksnio padengimas parenkamas kartu su oru
        Išjunkite, kad nustatytumėte patys
        Pagrindinis sluoksnis: sluoksniniai debesys apniukusiam dangui ir audrai, kitu atveju kamuoliniai
menu-cover-slider =
    .facts =
        Dangaus dalis, kurią dengia pagrindinis sluoksnis
        Giedram dangui įtakos neturi

## Mėnulis

moon-date = Misijos data
    .facts =
        Tikras Mėnulis instruktažo dieną
        Reikia paros laiko jungiklio (moderni)
moon-0 = Jaunatis
    .facts =
        Nėra mėnesienos: juoda naktis, tik šviesos ir žvaigždės
        Priešo lakūnai jus mato iš 2 km
moon-1 = Jaunas pjautuvas
    .facts = Plonas Mėnulis vakaro danguje, nusileidžia prieš vidurnaktį
moon-2 = Pirmasis ketvirtis
    .facts = Pusė apšviesta, vakare virš horizonto, nusileidžia apie vidurnaktį
moon-3 = Priaugantis Mėnulis
    .facts = Ryškus, virš horizonto nuo popietės iki po vidurnakčio
moon-4 = Pilnatis
    .facts =
        Visą naktį virš horizonto, vidurnaktį aukštai
        Priešo lakūnai jus mato iš 4 km
moon-5 = Slenkantis Mėnulis
    .facts = Ryškus, teka vakare, matomas iki ryto
moon-6 = Paskutinis ketvirtis
    .facts = Pusė apšviesta, teka apie vidurnaktį
moon-7 = Senas pjautuvas
    .facts = Plonas Mėnulis, tekantis prieš aušrą

## Orlaiviai

aircraft-f117 =
    .facts =
        Slaptas atakos orlaivis
        Požeminis greitis, 7 g
        Kaip tikras: 2 ginklų skyriai, be patrankos
aircraft-f117retro =
    .facts =
        Klasikinio žaidimo F-117A
        Klasikinė kabina, 4 ginklų skyriai, patranka
        Oras-oras raketos, didesnis radaro atspindys
aircraft-f16 =
    .facts =
        Daugiafunkcis naikintuvas
        Mach 2 klasės, 9 g, greitas posvyris
        F-16 kabina su RWR
aircraft-f22 =
    .facts =
        Nematomas oro pranašumo naikintuvas
        Mach 2 klasės, viršgarsinis kreiseris, 9 g
        Vidiniai ginklų skyriai, traukos vektoriaus valdymas
aircraft-fa18e =
    .facts =
        Daugiafunkcis naikintuvas, iš lėktuvnešių
        Mach 1,6 – 7,5 g
        Stiklinė kabina, jutiklinis UFC
aircraft-ea18g =
    .facts =
        Elektroninė ataka, iš lėktuvnešių
        Trukdo priešo radarams prieš smūgį
        Dvi vietos: pilotas ir elektroninės kovos karininkas
aircraft-f14 =
    .facts =
        Lėktuvnešio laivyno gynybos naikintuvas, dviejų narių įgula vienas už kito
        Mach 1,9, kintamo strėliškumo sparnai, Phoenix raketos
        Analoginė kabina, RIO radaro ekranai
aircraft-f111 =
    .facts =
        Tolimojo nuotolio žemo skrydžio smogiamasis lėktuvas, du įgulos nariai greta
        2 Machai, keičiamos strėlės sparnai, reljefo sekimo radaras
        „Pave Tack“ konteineris, analoginė kabina su dviem MFD
aircraft-f4e =
    .facts =
        Vietnamo epochos naikintuvas-bombonešis, pilotas ir ginklų sistemų karininkas
        Machas 2,2, M61 patranka po nosimi
        Sparrow keturiuose lizduose po fiuzeliažu, Sidewinder
aircraft-f15e =
    .facts =
        Dvejopos paskirties smogiamasis naikintuvas, pilotas ir ginklų sistemų karininkas
        Machas 2,3, M61 patranka, reljefo sekimo radaras
        Bombos eilėmis ant konforminių bakų, „LANTIRN“ konteineriai
aircraft-f35c =
    .facts =
        Lėktuvnešio nematomas daugiafunkcis naikintuvas
        Machas 1,6, 7,5 g, panoraminė jutiklinė kabina
        Vidiniai ginklų skyriai, sparnų pilonai sunkiems kroviniams
aircraft-rafale =
    .facts =
        Daugiafunkcis naikintuvas su delta sparnu ir priekiniais vairais
        Mach 1,8, 9 g, 30 mm patranka, skrydis vietovės reljefu
        Kabina su jutikliniais ekranais; MICA raketos, Hammer bombos
aircraft-typhoon =
    .facts =
        Manevringas naikintuvas su priekiniais stabilizatoriais ir delta sparnu
        2 Machai, 9 g, 27 mm patranka, viršgarsinis skrydis be forsažo
        Mygtukai su taškinės matricos ekranais; Meteor ir ASRAAM raketos
aircraft-a6 =
    .facts =
        Lėktuvnešių visų oro sąlygų atakos orlaivis, du įgulos nariai greta
        Ikigarsinis, 6,5 g, be forsažo
        Analoginė kabina: VDI ir radaro ekranai
aircraft-tornado =
    .facts =
        Žemo aukščio smūgio orlaivis
        Kintamos geometrijos sparnai keičia kampą su greičiu
        Moderni kabina, trys MFD
aircraft-a10 =
    .facts =
        Artimosios oro paramos orlaivis
        Lėtas ir patvarus, 30 mm patranka
        A-10C kabina, du MFD
aircraft-av8b =
    .facts =
        V/STOL atakos lėktuvas
        Vektorinė trauka: kabojimas, nusileidžia bet kur
        Antgalių svirtis: R / F, Shift ribotuvams
aircraft-uh60 =
    .facts =
        Universalus sraigtasparnis
        Išlaipina kareivius: nusileiskite šalia taikinio
        Cyclic ir collective
aircraft-ah1z =
    .facts =
        Atakos sraigtasparnis
        Bokšteliu valdoma patranka, Hellfire, AIM-9
        Patranka ir Hellfire seka nacelę
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Dvivietis atakos sraigtasparnis
        Bokšteliu valdoma patranka, Hellfire, Stinger
        Antras žaidėjas gali skristi kaip šaulys
aircraft-mh60r =
    .facts =
        Priešpovandeninis sraigtasparnis, iš lėktuvnešių
        Sonariniai plūdurai, nuleidžiamas sonaras, MAD, Mk 54
        Antras žaidėjas gali būti jutiklių operatorius

## Skyriai ir grupės

section-theater = Operacijų teatras
section-era = Epocha
era-native = Teatro paties
    .facts =
        Kiekvienas teatras toks, koks pastatytas, savais metais
        Visi orlaiviai ir ginkluotė
era-vietnam = Vietnamo epocha (1960-1975)
    .facts =
        MiG-17, MiG-21 ir SA-2
        F-4, A-6 ir F-111: be AMRAAM, HARM ir slaptumo
era-cold-war = Šaltasis karas (1976-1999)
    .facts =
        MiG-29, Flanker ir SA-10
        Slaptumas, Tornado ir F-16
era-modern = Dabartis (2000-2030)
    .facts =
        Su-35, S-400 ir Pancir
        F-22, Super Hornet ir NASAMS
era-any-aircraft = Bet koks orlaivis
    .facts =
        Skraidykite bet kurios epochos orlaiviais ir ginkluote
        Priešas ir jo oro gynyba lieka epochoje
section-opponents = Priešininkai
section-situation = Situacija
section-mission = Misija
section-moon = Mėnulis
section-start-time = Pradžios laikas
section-weather = Oras
section-realism = Realizmas
section-tacview = Tacview
section-mission-summary = Misijos santrauka
section-briefing = Instruktažas
group-mission = Misija
group-conditions = Sąlygos
group-vehicle = Transporto priemonė
group-simulation = Simuliacija

## Misijos nustatymai

menu-start-random = Atsitiktinis
    .facts =
        Parenkamas su kiekviena nauja misija, kaip klasikiniame režime
        06:00-08:00 dieną arba 18:00-20:00 naktį
        Išjunkite, kad pasirinktumėte valandą
menu-start-slider =
    .facts =
        Pakilimo laikas
        Naktis nuo 18:00 iki 06:00
        Išlaikomas paspaudus NAUJA MISIJA
menu-crash-protection = Apsauga nuo sudužimo
    .facts =
        Prie žemės automatiškai pakyla (važiuoklė įtraukta)
        Susidūrimas su žeme ir kitais objektais nėra mirtinas
        Išjungta: į žemę visada galima rėžtis
menu-tacview-real-time = Telemetrija realiuoju laiku
    .facts =
        Siunčia skrydį į Tacview, kol skrendate
        Tacview: Record > Real-Time Telemetry
        Adresas 127.0.0.1, prievadas 42674 (--tacview-address)
switch-game = ŽAIDIMAS
switch-real = REALUS
menu-damage = Pažeidimai
    .facts =
        Ginklų daroma žala
        Žaidimas: klasikinė žala; pataikymai kaupiasi, bet orlaivio nenumuša
        Realistiška: raketos pataikymas gali sunaikinti orlaivį (katapultuokitės!), pažeidžia daugiau sistemų ir dažnai sukelia gaisrą, kuris išdega arba susprogdina orlaivį
        Realistiška: pažeisti valdymo paviršiai išveda orlaivį iš trim arba priverčia jį svyruoti
menu-guidance = Pavedimas
    .facts =
        Raketų pavedimas
        Klasikinis: raketos skrenda tiesiai į taikinį
        Realistiškas: proporcinė navigacija į susidūrimo tašką; varikliai išdega, o raketos sklendžia toliau, su kiekvienu posūkiu prarasdamos greitį (dūmai tik kol dega variklis)
        Realistiškas: SAM raketos kyla aukštyn prieš tolimus taikinius; AIM-120 skrenda tiesiai 3 s (patraukite aukštyn, kad ją užmestumėte)
menu-air-defence = Priešlėktuvinė gynyba
    .facts =
        Žemo aukščio priešlėktuvinė gynyba
        Klasikinė: tik SAM objektai ir naikintuvai
        Realistiška: radaru vedamos ZSU-23-4 patrankos (jų radaras jus mato kaip SAM radaras) ir S-60 zenitinės baterijos saugo aerodromus ir taikinius; MANPADS komandos miestuose šaudo SA-14 į tai, ką mato
        Skraidyti žemai virš ginamų vietų tampa pavojinga; bombos ir patrankos sunaikina šias patrankas

## Pagrindinis ekranas

menu-title = STEALTH MISSION 89
menu-subtitle = MISIJŲ PLANAVIMO SISTEMA
menu-single-mission = PAVIENĖ MISIJA
    .facts =
        Viena misija jūsų pasirinktame operacijų teatre
        Pasirinkite nustatymus, suplanuokite maršrutą ir ginkluotę
menu-career = KARJERA
    .facts =
        Lakūno įrašai: laipsnis, apdovanojimai, skrydžiai
        Tarnybos laikotarpis: 12 skrydžių viename operacijų teatre
        Tai, ką sunaikinate, lieka sunaikinta
menu-campaign = DINAMINĖ KAMPANIJA
    .facts =
        Dinaminė kampanija realiuoju laiku
        Užimkite priešo miestus ir aerodromus
        Misijos pagal esamą situaciją
menu-multiplayer = DAUGIAVIETIS ŽAIDIMAS
    .facts = Coop dinaminėje kampanijoje
    .join = Prisijunkite prie serverio viešame sąraše
    .host = Prisijunkite prie serverio arba sukurkite kampaniją ir skraidykite joje
menu-reference = ŽINYNAS
    .facts =
        Visi abiejų pusių orlaiviai, transporto priemonės, laivai ir oro gynyba
        Sukite ir artinkite jų 3D modelius
ref-helicopters = SRAIGTASPARNIAI
ref-vehicles = SAUSUMOS TECHNIKA
ref-ships = LAIVAI
ref-missiles = RAKETOS
ref-hint = Vilkite, kad suktumėte, slinkite, kad artintumėte
ref-view-external = IŠORINIS VAIZDAS
ref-view-front = VAIZDAS IŠ PRIEKINĖS SĖDYNĖS
ref-view-back = VAIZDAS IŠ GALINĖS SĖDYNĖS
ref-view-side = VAIZDAS IŠ GRETIMOS SĖDYNĖS
ref-fishing-boat = Ginkluotas žvejybos laivas
ref-trawler = Traleris
ref-submarine = Povandeninis laivas
menu-options = NUSTATYMAI
    .facts =
        Žaidimas: kabinos, HUD ir avionikos stilius, autom. trim
        Grafika, garso lygiai, klavišų ir joystick priskyrimai
        Išsaugoma kitiems skrydžiams
    .short = Žaidimas, grafika, garsas ir valdymas
menu-download = ATSISIŲSTI
    .facts =
        Kompiuterinis žaidimas Windows, Linux ir macOS
        Su VR ir daugiavičiu žaidimu
        Steam Deck ir Steam Frame: Linux AppImage
menu-discord = DISCORD
    .facts =
        Skraidykite kartu, praneškite apie klaidas ir dalinkitės misijomis
        Sekite kūrimo eigą
menu-quit = IŠEITI
    .facts = Išeiti į darbalaukį
menu-quit-confirm = IŠEITI IŠ ŽAIDIMO?
    .text = Grįžti į darbalaukį.
menu-version = VERSIJA { $version }
menu-new-version = YRA NAUJA VERSIJA { $version }
    .facts = Atidaro atsisiuntimo puslapį

## Pavienės misijos ekranas

menu-career-sortie = KARJEROS SKRYDIS
menu-tour-sortie = { $pilot }  //  TARNYBOS LAIKOTARPIO SKRYDIS { $sortie } IŠ { $length }
menu-msn = MISIJŲ PLANAVIMO SISTEMA  //  MSN { $seed }
menu-no-targets = Šiam tarnybos laikotarpiui neliko nesunaikintų taikinių
menu-plan-route = PLANUOTI MARŠRUTĄ
    .facts =
        Operacijų teatro žemėlapis su priešo radarų ir SAM aprėptimi
        Pridėkite, perkelkite ir pašalinkite navigacijos taškus
        Taikiniai ir nusileidimo bazė lieka vietoje
menu-loadout = GINKLUOTĖ
    .facts =
        Pasirinkite krovinį kiekviename skyriuje ar pylone
        Pradedama nuo instruktaže numatytų ginklų
menu-generating = KURIAMA...
menu-back-records = Atgal į lakūnų įrašus
menu-back-main = Atgal į pagrindinį meniu
menu-new-sortie = NAUJAS SKRYDIS
menu-new-mission = NAUJA MISIJA
    .facts =
        Sugeneruoja kitus tikslus
        Išlaiko visus nustatymus ir pradžios laiką
menu-load = ĮKELTI
    .facts =
        Skrydžio metu išsaugotos misijos (meniu: IŠSAUGOTI MISIJĄ)
        Skriskite toliau iš ten, kur išsaugojote
menu-fly = SKRISTI
    .facts = Pakilti vykdyti instruktaže numatytą misiją
menu-lined-up = PRADĖTI KILIMO TAKE
    .facts =
        Įjungta: pradedate kilimo take, pasiruošę kilti
        Išjungta: pradedate perone ir riedate į kilimo taką; sparnininkai rieda paskui jus
menu-cold-start = ŠALTAS PALEIDIMAS
    .facts =
        Įjungta: perone viskas išjungta: paleiskite variklį, įjunkite avioniką ir suderinkite INS
        Išj.: viskas įjungta ir išlyginta
menu-fly-vr = SKRISTI VR
    .facts =
        Iš naujo paleidžia žaidimą VR ausinėje
        Skrendama būtent ši misija
    .no-mission = Pirmiausia sugeneruokite misiją
    .no-runtime = Neaktyvi jokia OpenXR vykdymo aplinka (Monado, WiVRn, SteamVR)
menu-vr-failed = nepavyko paleisti VR: { $error }

## Misijos santrauka

summary-theater = OPERACIJŲ TEATRAS
summary-situation = SITUACIJA
summary-mission = MISIJA
summary-opponents = PRIEŠININKAI
summary-time = LAIKAS
summary-weather = ORAS
summary-fuel = KURAS
summary-night = Naktis
summary-day = Diena
summary-time-value = { $daytime }  pakilimas { $depart }
summary-weather-value = { $sky }  matom. { $vis } km
summary-fuel-value = { $fuel } lb
summary-armament = Ginkluotė: { $stores }
summary-intelligence = žvalgyba
aircraft-rah66 =
    .facts =
        Slaptas žvalgybos sraigtasparnis
        Skyriai: Hellfire arba Stinger
        Sunkiai matomas radare, lėtas arba sklandantis
menu-ai-flight = DI skrydis
    .facts =
        DI orlaiviai
        Klasikinis: DI reaktyviniai lėktuvai skrenda lyg bėgiais pastoviu greičiu ir nekreipia dėmesio į į juos paleistas raketas
        Realistiškas: skrydžio modelis kaip tavo (trauka, pasipriešinimas, g ribos): staigūs posūkiai ir kilimas kainuoja jiems greitį
        Realistiškas: ginasi nuo pastebėtų raketų: krypsta iš šono į šoną prieš tolimus šūvius, nardo su šiluminiais taikiniais ar dipoliais prieš artimus
menu-terrain = Reljefas
    .facts =
        Vietovės reljefas
        Klasikinis: pradinio žaidimo plokščia žemė (kalnai lieka)
        Realistinis: banguotos kalvos ir aukštesnės aukštumos; antžeminiai daliniai, SAM vietos ir pilotai gali už jų pasislėpti
aircraft-oh58 =
    .facts =
        Ginkluotas žvalgybos sraigtasparnis, vikrus
        Pilonai: Hellfire, Stinger arba 12,7 mm konteineriai
        Ant stiebo įtaisytas taikiklis, šalmo ekranas
aircraft-ch47 =
    .facts =
        Krovininis sraigtasparnis su tandeminiais rotoriais
        Kabina aprūpinimo ir logistikos krovinius
        Nėra sukimo momento, kurį reikėtų kompensuoti: rotoriai vienas kitą panaikina
aircraft-c5 =
    .facts =
        Keturių variklių strateginis transporto lėktuvas
        Skraidina šaudmenis tarp aviacijos bazių
        Sunkus: lėtai krypsta ir kelia nosį
aircraft-ac130 =
    .facts =
        Į šoną šaudantis ugnies paramos lėktuvas
        40 mm ir 105 mm pabūklai, taikomi konteineriu
        Skriskite ratu į kairę, kad pabūklai pasiektų

menu-wind = Vėjas
wind-random = Atsitiktinis
    .facts =
        Pagal orą: perkūnija pučia stipriausiai
        Keičiasi su kiekviena nauja misija
wind-calm = Štilis
    .facts =
        0-3 kt
        Rami oro masė, lygi kaip veidrodis jūra
wind-light = Silpnas
    .facts =
        5-10 kt
        Nedidelės bangos
wind-moderate = Vidutinis
    .facts =
        12-18 kt, gūsiai iki 25 kt
        Baltos keteros, laivai šiek tiek supasi
wind-strong = Stiprus
    .facts =
        20-30 kt, gūsiai iki 45 kt
        Turbulencija žemai, banguota jūra
wind-gale = Audra
    .facts =
        32-45 kt, gūsiai iki 65 kt
        Stipri turbulencija, aukštos bangos, judantys lėktuvnešių deniai
