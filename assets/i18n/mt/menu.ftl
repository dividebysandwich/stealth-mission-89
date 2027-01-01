# Il-menu prinċipali u l-iskrin tal-missjoni waħda (src/menu.rs).

## Teatri (stealth_host::theater::THEATERS)

theater-libya = Libja (1986)
    .facts =
        Il-Golf tas-Sidra u x-xatt Libjan
        L-era tal-Operation El Dorado Canyon
        Smewwiet safja tad-deżert il-biċċa l-kbira tal-jiem
theater-persian_gulf = Golf Persjan (1984)
    .facts =
        L-era tal-Gwerra tat-Tankers bejn l-Iran u l-Iraq
        Fuq il-baħar u d-deżert kostali
        L-aktar temp ċar mit-teatri kollha
theater-north_cape = Kap tat-Tramuntana
    .facts =
        In-Norveġja Artika u l-Peniżola ta' Kola
        Id-dar tal-Flotta tat-Tramuntana Sovjetika
        Sħab baxx spiss
theater-central_europe = Ewropa Ċentrali
    .facts =
        In-NATO vs il-Patt ta' Varsavja fuq il-Ġermanja
        Sema safi biss 15% tal-ħin
theater-vietnam = Vjetnam
    .facts =
        Ir-reġjun ta' Hanoi u Haiphong
        Art ta' ġungla u muntanji
        Maltempati f'30% tal-missjonijiet
theater-middle_east = Lvant Nofsani
    .facts =
        Il-Mediterran tal-Lvant u l-Levant
        Is-sema l-biċċa l-kbira ċar
theater-desert_storm = Tempesta tad-Deżert
    .facts =
        Il-Kuwajt u l-Iraq, 1991
        L-ewwel dehra tal-F-117A fil-ġlied veru
        Smewwiet tad-deżert il-biċċa l-kbira ċari
theater-cuba = Kuba
    .facts =
        Teatru fuq gżira tal-Karibew
        Miri fuq il-baħar u fuq l-art
        Tropikali: maltempati f'15% tal-missjonijiet
theater-korea = Korea
    .facts =
        Il-peniżola Koreana fit-tramuntana tad-DMZ
        Art muntanjuża
        Temp li jinbidel, kull sema huwa possibbli
theater-ukraine = Ukrajna (2026)
    .facts =
        L-Ukrajna tal-Lvant, il-Krimea u n-nofsinhar tar-Russja
        Il-linja tal-quddiem minn Kharkiv sa Kherson qed taħraq
        Għelieqi miftuħa, bliet imħarbta fuq il-front
theater-gulf_of_finland = Il-Golf tal-Finlandja (2027)
    .facts =
        In-Nofsinhar tal-Finlandja, l-Estonja u r-reġjun ta' San Pietruburgu
        Il-gwerra tfaqqa' fuq il-fruntieri tal-Finlandja u l-Estonja
        Foresta boreali, lagi u baħar griż tat-tramuntana
theater-suwalki = Il-Passaġġ ta' Suwałki (2027)
    .facts =
        Kaliningrad, il-grigal tal-Polonja, il-Litwanja u l-punent tal-Belarussja
        It-tnalji Russi jingħalqu fuq il-Passaġġ ta' Suwałki
        Lagi, foresti u art agrikola

## Sitwazzjonijiet (regoli tal-ingaġġ)

roe-0 = Gwerra Bierda
    .facts =
        Operazzjoni moħbija fi żmien il-paċi
        Li ma tinqabadx huwa l-aktar importanti
        Inqas ajruplani tal-għadu fuq il-patrol
        Ir-regoli eżatti tal-ingaġġ jinsabu fil-briefing
roe-1 = Gwerra Limitata
    .facts =
        Kunflitt reġjonali bi sparar
        Id-difiżi tal-ajru tal-għadu f'alert
        Aktar ajruplani tal-għadu milli fil-Gwerra Bierda
roe-2 = Gwerra Konvenzjonali
    .facts =
        Gwerra fuq skala sħiħa
        Il-forzi kollha tal-għadu attivi
        Aktar ajruplani tal-għadu milli fil-Gwerra Bierda

## Tipi ta' missjoni

kind-strike = Attakk
    .facts =
        Qered, ritratta jew wasal fil-mira fuq l-art
        Għan primarju u sekondarju
        Armamenti ajru-art
kind-air = Ajru-ajru
    .facts =
        Intercept ta' ajruplan tal-għadu
        Trasport, bombers jew patrols tal-ġellieda
        Armamenti ta' missili ajru-ajru
kind-strike-training = Taħriġ ta' strike
    .facts =
        Missjoni ta' strike għall-prattika
        Tgħallem l-armi u n-navigazzjoni
kind-air-training = Taħriġ ajru-ajru
    .facts =
        Missjoni ajru-ajru għall-prattika
        Tgħallem l-intercepts u l-missili
kind-drone-defense = Difiża mid-drones
    .facts =
        L-Ukrajna, il-Golf tal-Finlandja u l-Passaġġ ta' Suwałki biss
        Waqqaf mewġa ta' drones tal-attakk Geran qabel ma jolqtu belt jew impjant nukleari
        Imbagħad ibbombarda s-sit tat-tnedija tagħhom
kind-cap = Rondi tal-ġlied fl-ajru
    .facts =
        Iddefendi mitjar jew post għal ftit minuti kontra ajruplani tal-attakk
        L-ebda mira fuq l-art; missili ajru għal ajru
kind-intercept = Interċettazzjoni
    .facts =
        Waqqa' l-ajruplani tal-attakk qabel ma jaslu fil-mira tagħhom
        L-ebda mira fuq l-art; missili ajru għal ajru
kind-cas = Appoġġ mill-ajru mill-qrib
    .facts =
        Eqred grupp ta' tankijiet madwar post, jew kolonna miexja
        Għall-A-10, il-ħelikopters u kull ajruplan tal-attakk
quick-patriot = Batterija Patriot
    .facts =
        Ħu l-konsla ta' batterija Patriot
        Ajruplani tal-attakk tal-għadu jattakkaw l-ajruport li tipproteġi
quick-gepard = Gepard
    .facts =
        Ħu kanun kontra l-ajruplani Gepard
        Ħelikopters, ajruplani u drones tal-attakk jattakkaw l-ajruport li jipproteġi
quick-drones = Ċentru tal-kmand tad-drones
    .facts =
        Ittajjar drones ta' rikonoxximent, attakk u interċettazzjoni mill-front
        Sib u eqred il-kanuni u l-missili tal-għadu fil-qrib

## Avversarji

opponents-0 = Novizzi
    .facts =
        Ekwipaġġi tal-għadu bla esperjenza
        L-aktar issettjar faċli
opponents-1 = Regolari
    .facts =
        Ekwipaġġi medji tal-għadu
        Issettjar predefinit
opponents-2 = Veterani
    .facts =
        Ekwipaġġi tal-għadu b'ħila
        Aktar vapuri u patrols
opponents-3 = Elite
    .facts =
        L-aqwa piloti u ekwipaġġi SAM tal-għadu
        L-aktar issettjar diffiċli
opponents-free = Titjira ħielsa
    .facts =
        L-ebda forza għadwa, ajruplani ħbieb biss
        Ittajjar rotta fuq postijiet każwali, jew kull fejn trid
section-air-defences = Difiża tal-ajru
air-defences-none = Xejn
    .facts =
        L-ebda sit SAM jew kanuni
        Il-ġellieda tal-għadu biss huma theddida
air-defences-low = Ħafifa
    .facts =
        Madwar nofs is-siti SAM, tipi eqdem
        Nofs il-kanuni
air-defences-normal = Normali
    .facts =
        Skont is-sitwazzjoni u l-avversarji
        Issettjar predefinit
air-defences-high = Tqila
    .facts =
        Is-siti SAM kollha attivi, tipi ġodda
        Id-doppju tal-kanuni
section-enemy-aircraft = Ajruplani tal-għadu
enemy-aircraft-none = Xejn
    .facts =
        L-ebda ġellied tal-għadu
        Il-mira ta' missjoni tal-ajru xorta ttir
enemy-aircraft-low = Ftit
    .facts =
        Nofs il-pattulji
        L-iktar żewġ tluq ta' allarm
enemy-aircraft-normal = Normali
    .facts =
        Skont is-sitwazzjoni u l-avversarji
        Issettjar predefinit
enemy-aircraft-high = Ħafna
    .facts =
        It-tieni pattulja ħdejn kull waħda
        Tluq ta' allarm darbtejn aktar spiss
section-length = Tul tal-missjoni
length-short = Qasira
    .facts =
        Miri qrib il-bażijiet
        Partijiet qosra, madwar nofs ir-rotta tas-soltu
length-medium = Medja
    .facts =
        Id-distanzi tas-soltu
        Issettjar standard
length-long = Twila
    .facts =
        Bażijiet u miri mbiegħda
        Partijiet twal, madwar darba u nofs ir-rotta tas-soltu
section-support = Appoġġ
support-none = Xejn
    .facts =
        Ittir waħdek
support-wingman = Wingmen
    .facts =
        Minn 1 sa 3 wingmen IA fit-tip tal-ajruplan tiegħek
        Jobdu l-ordnijiet tar-radju tiegħek
support-sead = Pakkett SEAD
    .facts =
        F-16 jitilqu qablek
        HARM fuq is-siti SAM fir-rotta tiegħek
support-both = Wingmen + SEAD
    .facts =
        Wingmen IA, u F-16 quddiemek
        HARM fuq is-siti SAM fir-rotta tiegħek
ff-title = Titjira Ħielsa
ff-summary = L-ebda forza għadwa mkien: ajruplani u unitajiet ħbieb biss. Ittajjar fejn trid.
ff-objective = Rotta proposta: { $route }, imbagħad lura lejn { $base }.

## Temp

sky-random = Każwali
    .facts =
        Magħżul mill-klima tat-teatru
        Jinbidel ma' kull missjoni ġdida
        Is-sħab jimblokka l-linja tal-vista taż-żewġ naħat
sky-clear = Ċar
    .facts =
        L-ebda sħab
        Viżibilità ta' 40 km
        Is-sema klassiku tal-era tad-DOS
sky-scattered = Mxerred
    .facts =
        Cumulus 20-45%, bażi 2500-6000 ft
        Kultant altostratus irqiq 'il fuq
        Viżibilità ta' 30 km
sky-broken = Maqsum
    .facts =
        Cumulus 45-70%, bażi 2000-5000 ft
        Spiss saff ta' stratocumulus fuq
        Viżibilità ta' 25 km
sky-overcast = Mgħobbi
    .facts =
        Stratus 80-100%, bażi 1500-5000 ft
        Ftit biċċiet ta' cumulus taħt
        Viżibilità ta' 20 km
sky-storm = Maltempata
    .facts =
        Torrijiet ta' cumulonimbus sa 40000 ft
        Stratus u cumulus baxx minn 1000 ft
        Viżibilità ta' 8 km
menu-random-cover = Kopertura każwali
    .facts =
        Il-kopertura tas-saff ewlieni tas-sħab magħżula mat-temp
        Neħħi s-sinjal biex taġġustaha int
        Saff ewlieni: stratus għal sema mgħobbi u maltempata, cumulus mod ieħor
menu-cover-slider =
    .facts =
        Sehem tas-sema li s-saff ewlieni jkopri
        Ebda effett fuq sema ċar

## Qamar

moon-date = Data tal-missjoni
    .facts =
        Il-qamar veru tad-data tal-briefing
        Jeħtieġ l-iswiċċ tal-ħin tal-jum (modern)
moon-0 = Qamar ġdid
    .facts =
        L-ebda dawl tal-qamar: lejl iswed, dwal u stilel biss
        Il-piloti tal-għadu jarawk minn 2 km
moon-1 = Qamar li qed jikber (nieqes)
    .facts = Qamar irqiq fis-sema tal-għaxija, jinżel qabel nofs il-lejl
moon-2 = L-ewwel kwart
    .facts = Nofsu imdawwal, għoli filgħaxija, jinżel xi ħabta ta' nofs il-lejl
moon-3 = Qamar li qed jikber (gibbous)
    .facts = Qawwi, għoli mill-wara nofsinhar sa wara nofs il-lejl
moon-4 = Qamar mimli
    .facts =
        Għoli l-lejl kollu, fil-quċċata f'nofs il-lejl
        Il-piloti tal-għadu jarawk minn 4 km
moon-5 = Qamar li qed jonqos (gibbous)
    .facts = Qawwi, jitla' filgħaxija, għoli sas-sebħ
moon-6 = L-aħħar kwart
    .facts = Nofsu imdawwal, jitla' xi ħabta ta' nofs il-lejl
moon-7 = Qamar li qed jonqos (nieqes)
    .facts = Qamar irqiq li jitla' qabel is-sebħ

## Ajruplani

aircraft-f117 =
    .facts =
        Ajruplan stealth tal-attakk
        Subsoniku, 7 g
        Bħal dak veru: 2 weapon bays, bla kanun
aircraft-f117retro =
    .facts =
        L-F-117A tal-logħba klassika
        Kokpit klassiku, 4 weapon bays, kanun
        Missili ajru-ajru, firma tar-radar akbar
aircraft-f16 =
    .facts =
        Ġellied multirole
        Klassi Mach 2, 9 g, roll veloċi
        Kokpit F-16 bl-RWR
aircraft-f22 =
    .facts =
        Ġellied stealth għas-superjorità tal-ajru
        Klassi Mach 2, supercruise, 9 g
        Kompartimenti interni tal-armi, thrust vectoring
aircraft-fa18e =
    .facts =
        Ġellied multirole, mill-ġarrieri tal-ajruplani
        Mach 1.6, 7.5 g
        Cockpit tal-ħġieġ, UFC bil-mess
aircraft-ea18g =
    .facts =
        Attakk elettroniku, mill-ġarriera
        Jxekkel ir-radars tal-għadu għall-attakk
        Żewġ sedili: pilota u uffiċjal tal-gwerra elettronika
aircraft-f14 =
    .facts =
        Ġlied tal-ġarrier għad-difiża tal-flotta, żewġ membri tal-ekwipaġġ wieħed wara l-ieħor
        Mach 1.9, ġwienaħ li jitbandlu, missili Phoenix
        Cockpit analogu, l-iskrins tar-radar tar-RIO
aircraft-f111 =
    .facts =
        Ajruplan tal-attakk fuq distanzi twal f'livell baxx, żewġ ekwipaġġ ħdejn xulxin
        Mach 2, ġwienaħ li jitbandlu, radar li jsegwi t-terren
        Pod Pave Tack, kabina analoga b'żewġ MFDs
aircraft-f4e =
    .facts =
        Ajruplan tal-ġlied u bumbardament tal-era tal-Vjetnam, pilota u uffiċjal tas-sistemi tal-armi
        Mach 2.2, kanun M61 taħt il-geddum
        Sparrow f'erba' niċeċ taħt iż-żaqq, Sidewinder
aircraft-f15e =
    .facts =
        Ajruplan tal-ġlied u attakk b'rwol doppju, pilota u uffiċjal tas-sistemi tal-armi
        Mach 2.3, kanun M61, radar li jsegwi t-terren
        Bombi f'ringieli fuq it-tankijiet konformi, pods LANTIRN
aircraft-f35c =
    .facts =
        Ġellied multirole stealth tal-ġarrieri tal-ajruplani
        Mach 1.6, 7.5 g, cockpit panoramiku bl-iskrin tal-mess
        Kompartimenti interni tal-armi, pylons tal-ġwienaħ għal tagħbijiet tqal
aircraft-rafale =
    .facts =
        Ġlied multirwol b'ġewnaħ delta u canards
        Mach 1.8, 9 g, kanun ta' 30 mm, segwitu tat-terren
        Kabina bi skrins tal-mess; missili MICA, bombi Hammer
aircraft-typhoon =
    .facts =
        Ġlied aġli bil-ġwienaħ delta u canards
        Mach 2, 9 g, kanun ta' 27 mm, supercruise
        Buttuni b'wirjiet dot-matrix; missili Meteor u ASRAAM
aircraft-a6 =
    .facts =
        Ajruplan tal-attakk għal kull temp mill-ġarrieri tal-ajruplani, żewġ ekwipaġġ ħdejn xulxin
        Subsoniku, 6.5 g, mingħajr afterburner
        Kokpit analogu: VDI u skrins tar-radar
aircraft-tornado =
    .facts =
        Ajruplan ta' strike f'altitudni baxxa
        Il-ġwienaħ jiċċaqalqu mal-veloċità
        Kokpit modern, tliet MFDs
aircraft-a10 =
    .facts =
        Ajruplan ta' appoġġ ajru qrib
        Bil-mod u robust, kanun ta' 30 mm
        Kokpit A-10C, żewġ MFDs
aircraft-av8b =
    .facts =
        Ajruplan tal-attakk V/STOL
        Spinta vettorjali: hover, jinżel kullimkien
        Lieva tan-nozzles: R / F, Shift għall-waqfiet
aircraft-uh60 =
    .facts =
        Ħelikopter utilitarju
        Iniżżel it-truppi: artab qrib il-mira
        Cyclic u collective
aircraft-ah1z =
    .facts =
        Ħelikopter tal-attakk
        Kanun fuq turret, Hellfires, AIM-9
        Il-kanun u l-Hellfires isegwu l-pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Ħelikopter tal-attakk b'żewġ siġġijiet
        Kanun fuq turret, Hellfires, Stingers
        Plejer ieħor jista' jtir bħala gunner
aircraft-mh60r =
    .facts =
        Ħelikopter kontra s-sottomarini, mill-ġarrieri tal-ajruplani
        Sonobuoys, sonar mgħaddas, MAD, Mk 54
        It-tieni plejer jista' jkun l-operatur tas-sensuri

## Sezzjonijiet u gruppi

section-theater = Teatru
section-era = Era
era-native = Tat-teatru
    .facts =
        Kull teatru kif inbena, fis-sena tiegħu
        L-ajruplani u l-armi kollha
era-vietnam = L-era tal-Vjetnam (1960-1975)
    .facts =
        MiG-17, MiG-21 u SA-2
        F-4, A-6 u F-111: l-ebda AMRAAM, HARM jew stealth
era-cold-war = Il-Gwerra Bierda (1976-1999)
    .facts =
        MiG-29, Flanker u s-SA-10
        Stealth, it-Tornado u l-F-16
era-modern = L-era moderna (2000-2030)
    .facts =
        Su-35, S-400 u Pantsir
        L-F-22, is-Super Hornet u n-NASAMS
era-any-aircraft = Kwalunkwe ajruplan
    .facts =
        Tir b'ajruplani u armi ta' kwalunkwe era
        L-għadu u d-difiża tal-ajru tiegħu jibqgħu fl-era
section-opponents = Avversarji
section-situation = Sitwazzjoni
section-mission = Missjoni
section-moon = Qamar
section-start-time = Ħin tal-bidu
section-weather = Temp
section-realism = Realiżmu
section-tacview = Tacview
section-mission-summary = Sommarju tal-missjoni
section-briefing = Briefing
group-mission = Missjoni
group-conditions = Kundizzjonijiet
group-vehicle = Vettura
group-simulation = Simulazzjoni

## Opzjonijiet tal-missjoni

menu-start-random = Każwali
    .facts =
        Magħżul ma' kull missjoni ġdida, bħal fil-mod klassiku
        06:00-08:00 bin-nhar jew 18:00-20:00 bil-lejl
        Neħħi s-sinjal biex tagħżel is-siegħa
menu-start-slider =
    .facts =
        Ħin tat-tluq
        Lejl minn 18:00 sa 06:00
        Jinżamm minn NEW MISSION
menu-crash-protection = Protezzjoni mill-ħabtiet
    .facts =
        Titla' awtomatikament qrib l-art (gear mgħolli)
        Il-kuntatt mal-art u l-kolliżjonijiet mhumiex fatali
        Off: l-art dejjem tista' tintlaqat
menu-tacview-real-time = Telemetrija fil-ħin reali
    .facts =
        Jibgħat it-titjira lil Tacview waqt li int tittajjar
        F'Tacview: Record > Real-Time Telemetry
        Indirizz 127.0.0.1, port 42674 (--tacview-address)
switch-game = LOGĦBA
switch-real = VERU
menu-damage = Ħsara
    .facts =
        Ħsara tal-armi
        Logħba: ħsara klassika; il-ħbit jinġabar iżda qatt ma jwaqqa' l-ajruplan
        Realistiku: ħabta ta' missila tista' teqred l-ajruplan (eject!), tagħmel ħsara lil aktar sistemi u spiss tqabbad in-nar, li jintefa jew jisplodi l-ajruplan
        Realistiku: superfiċi tal-kontroll bil-ħsara jwaqqgħu l-ajruplan barra mit-trim jew jagħmluh joxxilla
menu-guidance = Gwida
    .facts =
        Gwida tal-missili
        Klassika: missili li jtiru dritt lejn il-mira
        Realistika: navigazzjoni proporzjonali lejn il-punt tal-kolliżjoni; il-muturi jispiċċaw u l-missili jiżżerżqu, jitilfu veloċità ma' kull dawra (duħħan biss waqt li jaħdem il-mutur)
        Realistika: is-SAMs jitilgħu 'l fuq kontra miri bogħod; l-AIM-120 jtir dritt għal 3 s (itla' biex tarmih 'il fuq)
menu-air-defence = Difiża tal-ajru
    .facts =
        Difiżi tal-ajru f'altitudni baxxa
        Klassika: is-siti SAM u l-ġellieda biss
        Realistika: kanuni ZSU-23-4 immexxija bir-radar (ir-radar tagħhom jarak bħal ta' SAM) u batteriji flak S-60 jgħassu l-ajrudromi u l-miri; timijiet MANPADS fil-bliet jisparaw SA-14s fuq dak li jaraw
        It-titjir baxx fuq postijiet difiżi jsir perikoluż; bombi u kanuni jeqirdu l-kanuni

## Skrin prinċipali

menu-title = STEALTH MISSION 89
menu-subtitle = SISTEMA TA' IPPJANAR TAL-MISSJONI
menu-single-mission = MISSJONI WAĦDA
    .facts =
        Missjoni waħda fit-teatru li tagħżel
        Agħżel l-opzjonijiet, ippjana r-rotta u l-armamenti
menu-career = KARRIERA
    .facts =
        Rekords tal-pilota: grad, dekorazzjonijiet, titjiriet
        Perjodu ta' servizz: 12-il titjira f'teatru wieħed
        Dak li teqred jibqa' meqrud
menu-campaign = KAMPANJA DINAMIKA
    .facts =
        Kampanja dinamika fil-ħin reali
        Ħu l-bliet u l-ajrudromi tal-għadu
        Missjonijiet mis-sitwazzjoni ħajja
menu-multiplayer = MULTIPLAYER
    .facts = Coop fil-kampanja dinamika
    .join = Ingħaqad ma' server mil-lista pubblika
    .host = Ingħaqad ma' server, jew oħloq kampanja u ttajjar fiha
menu-reference = REFERENZA
    .facts =
        L-ajruplani, il-vetturi, il-bastimenti u d-difiża tal-ajru kollha taż-żewġ naħat
        Dawwar u kabbar il-mudelli 3D tagħhom
ref-helicopters = ĦELIKOPTERS
ref-vehicles = VETTURI TAL-ART
ref-ships = BASTIMENTI
ref-missiles = MISSILI
ref-hint = Kaxkar biex iddawwar, skrollja biex tkabbar
ref-view-external = VEDUTA ESTERNA
ref-view-front = VEDUTA MIS-SEDIL TA’ QUDDIEM
ref-view-back = VEDUTA MIS-SEDIL TA’ WARA
ref-view-side = VEDUTA MIS-SEDIL TAL-ĠENB
ref-fishing-boat = Dgħajsa tas-sajd armata
ref-trawler = Tartarun
ref-submarine = Sottomarin
menu-options = OPZJONIJIET
    .facts =
        Logħba: stil tal-kokpit, tal-HUD u tal-avjonika, auto trim
        Grafika, volumi tal-ħoss, assenjazzjonijiet tat-tasti u tal-joystick
        Maħżuna għat-titjiriet li jmiss
    .short = Logħba, grafika, ħoss u kontrolli
menu-download = NIŻŻEL
    .facts =
        Il-logħba desktop għal Windows, Linux u macOS
        Bil-VR u l-multiplayer
        Steam Deck u Steam Frame: l-AppImage għal Linux
menu-discord = DISCORD
    .facts =
        Ittajjru flimkien, irrapporta bugs u aqsam missjonijiet
        Segwi l-iżvilupp
menu-quit = OĦROĠ
    .facts = Oħroġ lejn id-desktop
menu-quit-confirm = OĦROĠ MIL-LOGĦBA?
    .text = Lura għad-desktop.
menu-version = VERŻJONI { $version }
menu-new-version = VERŻJONI ĠDIDA { $version } DISPONIBBLI
    .facts = Tiftaħ il-paġna tat-tniżżil

## Skrin tal-missjoni waħda

menu-career-sortie = TITJIRA TAL-KARRIERA
menu-tour-sortie = { $pilot }  //  TITJIRA { $sortie } MINN { $length }
menu-msn = SISTEMA TA' IPPJANAR TAL-MISSJONI  //  MSN { $seed }
menu-no-targets = Ma fadlux miri wieqfa għal dan il-perjodu
menu-plan-route = IPPJANA R-ROTTA
    .facts =
        Il-mappa tat-teatru bil-kopertura tar-radar u tas-SAM tal-għadu
        Żid, ċaqlaq u neħħi punti ta' navigazzjoni
        Il-miri u l-bażi tal-inżul jibqgħu fissi
menu-loadout = ARMAMENTI
    .facts =
        Agħżel l-istores fuq kull bay jew pylon
        Jibda bl-armi tal-briefing
menu-generating = QED JINĦOLOQ...
menu-back-records = Lura għar-rekords tal-piloti
menu-back-main = Lura għall-menu prinċipali
menu-new-sortie = TITJIRA ĠDIDA
menu-new-mission = MISSJONI ĠDIDA
    .facts =
        Jagħżel għanijiet differenti
        Iżomm l-opzjonijiet kollha u l-ħin tal-bidu
menu-load = ILLOADJA
    .facts =
        Missjonijiet maħżuna waqt it-titjira (menu: SAVE MISSION)
        Kompli minn fejn inħażnu
menu-fly = ITIR
    .facts = Itlaq fuq il-missjoni tal-briefing
menu-lined-up = IBDA FUQ IR-RUNWAY
    .facts =
        Mixgħul: tibda fuq ir-runway, lest biex titlaq
        Mitfi: tibda fuq l-apron u tieħu t-taxi sar-runway; il-wingmen tiegħek jiġu warajk
menu-cold-start = BIDU KIESAĦ
    .facts =
        Mixgħul: fuq l-apron kollox mitfi: ibda l-magna, ixgħel l-avjonika u allinja l-INS
        Mitfi: kollox mixgħul u allinjat
menu-fly-vr = ITIR F'VR
    .facts =
        Jerġa' jibda l-logħba fil-headset VR
        Jittajjar eżattament din il-missjoni
    .no-mission = Oħloq missjoni l-ewwel
    .no-runtime = L-ebda runtime OpenXR (Monado, WiVRn, SteamVR) mhu attiv
menu-vr-failed = ma seta' jibda f'VR: { $error }

## Sommarju tal-missjoni

summary-theater = TEATRU
summary-situation = SITWAZZJONI
summary-mission = MISSJONI
summary-opponents = AVVERSARJI
summary-time = ĦIN
summary-weather = TEMP
summary-fuel = FJUWIL
summary-night = Lejl
summary-day = Nhar
summary-time-value = { $daytime }  tluq { $depart }
summary-weather-value = { $sky }  viż. { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Armamenti: { $stores }
summary-intelligence = INTELLIĠENZA
aircraft-rah66 =
    .facts =
        Ħelikopter tal-iskoperta stealth
        Kompartimenti: Hellfire jew Stinger
        Diffiċli biex jidher fuq ir-radar, bil-mod jew jilgħab fl-arja
menu-ai-flight = Titjira tal-IA
    .facts =
        Ajruplani tal-IA
        Klassika: il-jets tal-IA jtiru qishom fuq il-binarji b'veloċità fissa u ma jagħtux kas tal-missili sparati lejhom
        Realistika: mudell tat-titjira bħal tiegħek (spinta, reżistenza, limiti ta' g): dawriet stretti u telgħat jiswewhom il-veloċità
        Realistika: jiddefendu ruħhom mill-missili li jinnutaw: crank minn naħa għal oħra kontra tiri mill-bogħod, jogħdsu b'flares jew chaff kontra dawk qrib
menu-terrain = Art
    .facts =
        Rilief tal-art
        Klassiku: l-art ċatta tal-logħba oriġinali (il-muntanji jibqgħu)
        Realistiku: għoljiet mewġin u plateaux ogħla; l-unitajiet fuq l-art, is-siti SAM u l-piloti jistgħu jistaħbew warajhom
aircraft-oh58 =
    .facts =
        Ħelikopter tal-iskoperta armat, aġli
        Pylons: Hellfire, Stinger jew kontenituri ta' 12.7 mm
        Mira fuq il-pal, display tal-elmu
aircraft-ch47 =
    .facts =
        Ħelikopter tal-merkanzija b'rotors tandem
        Jgħalleq tagħbijiet ta' rifornimenti u loġistika
        L-ebda torque x'tikkumpensa: ir-rotors jikkanċellaw lil xulxin
aircraft-c5 =
    .facts =
        Ajruplan strateġiku tat-trasport b'erba' magni
        Iġorr il-munizzjon bejn il-bażijiet tal-ajru
        Tqil: bil-mod biex idur u jgħolli l-imnieħer
aircraft-ac130 =
    .facts =
        Ajruplan tal-kanuni li jispara mill-ġenb
        Kanuni ta' 40 mm u 105 mm immirati bil-pod
        Dur lejn ix-xellug biex il-kanuni jilħqu

menu-wind = Riħ
wind-random = Każwali
    .facts =
        Skont it-temp: il-maltempati jonfħu l-aktar
        Jinbidel ma' kull missjoni ġdida
wind-calm = Kalma
    .facts =
        0-3 kt
        Arja kalma, baħar żejt
wind-light = Ħafif
    .facts =
        5-10 kt
        Mewġ żgħir
wind-moderate = Moderat
    .facts =
        12-18 kt, buffi sa 25 kt
        Ragħwa bajda, il-bastimenti jitbandlu ftit
wind-strong = Qawwi
    .facts =
        20-30 kt, buffi sa 45 kt
        Turbulenza baxxa, baħar imqalleb
wind-gale = Maltempata
    .facts =
        32-45 kt, buffi sa 65 kt
        Turbulenza qawwija, baħar għoli, gverti ta' trasportaturi tal-ajruplani jiċċaqilqu
