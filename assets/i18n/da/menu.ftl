# Hovedmenuen og skærmen for enkeltmission (src/menu.rs).

## Operationsområder

theater-libya = Libyen (1986)
    .facts =
        Det Store Syrte og den libyske kyst
        Tiden for Operation El Dorado Canyon
        Klar ørkenhimmel det meste af tiden
theater-persian_gulf = Den Persiske Golf (1984)
    .facts =
        Tiden for tankerkrigen mellem Iran og Irak
        Over vand og kystnær ørken
        Det klareste vejr af alle operationsområder
theater-north_cape = Nordkap
    .facts =
        Arktisk Norge og Kola-halvøen
        Den sovjetiske Nordflådes hjemsted
        Hyppigt lavt skydække
theater-central_europe = Centraleuropa
    .facts =
        NATO mod Warszawapagten over Tyskland
        Klar himmel kun 15 % af tiden
theater-vietnam = Vietnam
    .facts =
        Området omkring Hanoi og Haiphong
        Jungle og bjergrigt terræn
        Tordenvejr i 30 % af missionerne
theater-middle_east = Mellemøsten
    .facts =
        Det østlige Middelhav og Levanten
        For det meste klar himmel
theater-desert_storm = Desert Storm
    .facts =
        Kuwait og Irak, 1991
        F-117A's virkelige kampdebut
        For det meste klar ørkenhimmel
theater-cuba = Cuba
    .facts =
        Ø-operationsområde i Caribien
        Mål til havs og på land
        Tropisk: tordenvejr i 15 % af missionerne
theater-korea = Korea
    .facts =
        Den koreanske halvø nord for DMZ
        Bjergrigt terræn
        Skiftende vejr, enhver himmel er mulig
theater-ukraine = Ukraine (2026)
    .facts =
        Østukraine, Krim og det sydlige Rusland
        Frontlinjen brænder fra Kharkiv til Kherson
        Åbne marker, ødelagte byer ved fronten
theater-gulf_of_finland = Den Finske Bugt (2027)
    .facts =
        Sydfinland, Estland og området omkring Sankt Petersborg
        Krigen bryder ud ved den finske og estiske grænse
        Nåleskov, søer og et gråt nordligt hav
theater-suwalki = Suwałki-korridoren (2027)
    .facts =
        Kaliningrad, det nordøstlige Polen, Litauen og det vestlige Hviderusland
        Russiske knibtangsangreb lukker sig om Suwałki-korridoren
        Søer, skove og landbrugsland

## Situationer (engagementsregler)

roe-0 = Den kolde krig
    .facts =
        Hemmelig operation i fredstid
        At forblive uopdaget er det vigtigste
        Færre fjendtlige fly på patrulje
        De præcise engagementsregler står i briefingen
roe-1 = Begrænset krig
    .facts =
        Regional væbnet konflikt
        Fjendens luftforsvar er i alarmberedskab
        Flere fjendtlige fly end under den kolde krig
roe-2 = Konventionel krig
    .facts =
        Fuldskala krig
        Alle fjendtlige styrker er aktive
        Flere fjendtlige fly end under den kolde krig

## Missionstyper

kind-strike = Angreb
    .facts =
        Ødelæg, fotografer eller nå et mål på jorden
        Primært og sekundært mål
        Bevæbning til luft-til-jord
kind-air = Luft-til-luft
    .facts =
        Opfang et fjendtligt fly
        Transportfly, bombefly eller jagerpatruljer
        Bevæbning med luft-til-luft-missiler
kind-strike-training = Angrebstræning
    .facts =
        Øvelsesmission med angreb
        Lær våben og navigation
kind-air-training = Lufttræning
    .facts =
        Øvelsesmission luft-til-luft
        Lær opfangning og missiler
kind-drone-defense = Droneforsvar
    .facts =
        Kun Ukraine, Den Finske Bugt og Suwałki-korridoren
        Stop en bølge af Geran-angrebsdroner, før den rammer en by eller et atomkraftværk
        Bombér derefter deres affyringsplads
kind-cap = Kamppatrulje
    .facts =
        Forsvar en flyveplads eller et sted i nogle minutter mod angrebsfly
        Intet jordmål; luft til luft-missiler
kind-intercept = Afskæring
    .facts =
        Skyd angrebsflyene ned på vej ind, før de når deres mål
        Intet jordmål; luft til luft-missiler
kind-cas = Nær luftstøtte
    .facts =
        Ødelæg en gruppe kampvogne omkring et sted eller en kolonne i bevægelse
        Til A-10, helikopterne og ethvert angrebsfly
quick-patriot = Patriot-batteri
    .facts =
        Bemand konsollen i et Patriot-batteri
        Fjendtlige angrebsfly går efter den flyveplads, det beskytter
quick-gepard = Gepard
    .facts =
        Bemand en Gepard-luftværnskanon
        Helikoptere, fly og angrebsdroner går efter den flyveplads, den beskytter
quick-drones = Dronekommandocentral
    .facts =
        Flyv rekognoscerings-, angrebs- og interceptordroner fra fronten
        Find og ødelæg fjendens kanoner og SAM'er i nærheden

## Modstandere

opponents-0 = Grøn
    .facts =
        Uerfarne fjendtlige besætninger
        Letteste indstilling
opponents-1 = Almindelig
    .facts =
        Gennemsnitlige fjendtlige besætninger
        Standardindstilling
opponents-2 = Veteran
    .facts =
        Dygtige fjendtlige besætninger
        Flere skibe og patruljer
opponents-3 = Elite
    .facts =
        Fjendens bedste piloter og SAM-besætninger
        Sværeste indstilling
opponents-free = Fri flyvning
    .facts =
        Ingen fjendtlige styrker, kun venlige fly
        Flyv en rute over tilfældige steder, eller hvorhen du vil
section-air-defences = Luftforsvar
air-defences-none = Intet
    .facts =
        Ingen SAM-stillinger eller kanoner
        Kun fjendtlige jagere er en trussel
air-defences-low = Let
    .facts =
        Omkring halvdelen af SAM-stillingerne, ældre typer
        Halvt så mange kanoner
air-defences-normal = Normalt
    .facts =
        Som situationen og modstanderne giver
        Standardindstilling
air-defences-high = Tungt
    .facts =
        Alle SAM-stillinger bemandet, nyere typer
        Dobbelt så mange kanoner
section-enemy-aircraft = Fjendtlige fly
enemy-aircraft-none = Intet
    .facts =
        Ingen fjendtlige jagere
        Målet for en luftmission flyver stadig
enemy-aircraft-low = Få
    .facts =
        Halvt så mange patruljer
        Højst to alarmstarter
enemy-aircraft-normal = Normalt
    .facts =
        Som situationen og modstanderne giver
        Standardindstilling
enemy-aircraft-high = Mange
    .facts =
        En ekstra patrulje ved siden af hver
        Dobbelt så hyppige alarmstarter
section-length = Missionslængde
length-short = Kort
    .facts =
        Mål tæt på baserne
        Korte ben, omkring halvdelen af den sædvanlige rute
length-medium = Mellem
    .facts =
        De sædvanlige afstande
        Standardindstilling
length-long = Lang
    .facts =
        Fjerne baser og mål
        Lange ben, omkring halvanden gang den sædvanlige rute
section-support = Støtte
support-none = Intet
    .facts =
        Du flyver alene
support-wingman = Wingmen
    .facts =
        1 til 3 AI-wingmen i din flytype
        Følger dine radioordrer
support-sead = SEAD-pakke
    .facts =
        F-16'er letter før dig
        HARM mod SAM-stillingerne på din rute
support-both = Wingmen + SEAD
    .facts =
        AI-wingmen, og F-16'er foran dig
        HARM mod SAM-stillingerne på din rute
ff-title = Fri flyvning
ff-summary = Ingen fjendtlige styrker nogen steder: kun venlige fly og enheder. Flyv hvorhen du vil.
ff-objective = Foreslået rute: { $route }, derefter tilbage til { $base }.

## Vejr

sky-random = Tilfældig
    .facts =
        Trukket ud fra operationsområdets klima
        Ændres med hver ny mission
        Skyer blokerer sigtelinjen for begge sider
sky-clear = Klar
    .facts =
        Ingen skyer
        Sigtbarhed 40 km
        Den klassiske himmel fra DOS-tiden
sky-scattered = Spredte skyer
    .facts =
        Cumulus 20-45 %, base 2500-6000 ft
        Nogle gange en tynd altostratus højt oppe
        Sigtbarhed 30 km
sky-broken = Opbrudt
    .facts =
        Cumulus 45-70 %, base 2000-5000 ft
        Ofte et lag stratocumulus ovenover
        Sigtbarhed 25 km
sky-overcast = Overskyet
    .facts =
        Stratus 80-100 %, base 1500-5000 ft
        Et par cumulusfragmenter nedenunder
        Sigtbarhed 20 km
sky-storm = Storm
    .facts =
        Cumulonimbustårne op til 40000 ft
        Lav stratus og cumulus fra 1000 ft
        Sigtbarhed 8 km
menu-random-cover = Tilfældigt skydække
    .facts =
        Hovedlagets dækningsgrad trækkes sammen med vejret
        Fjern markeringen for selv at indstille den
        Hovedlag: stratus ved overskyet og storm, ellers cumulus
menu-cover-slider =
    .facts =
        Den del af himlen, hovedlaget dækker
        Ingen virkning ved klar himmel

## Måne

moon-date = Missionsdato
    .facts =
        Den virkelige måne på briefingens dato
        Kræver tidspunkt på dagen (moderne)
moon-0 = Nymåne
    .facts =
        Intet måneskin: sort nat, kun lys og stjerner
        Fjendtlige piloter ser dig på 2 km
moon-1 = Tiltagende segl
    .facts = En tynd måne på aftenhimlen, nede før midnat
moon-2 = Første kvarter
    .facts = Halvt oplyst, oppe om aftenen, går ned omkring midnat
moon-3 = Tiltagende måne
    .facts = Lys, oppe fra eftermiddagen til efter midnat
moon-4 = Fuldmåne
    .facts =
        Oppe hele natten, højt på himlen ved midnat
        Fjendtlige piloter ser dig på 4 km
moon-5 = Aftagende måne
    .facts = Lys, står op om aftenen, oppe til morgen
moon-6 = Sidste kvarter
    .facts = Halvt oplyst, står op omkring midnat
moon-7 = Aftagende segl
    .facts = En tynd måne, der står op før daggry

## Fly

aircraft-f117 =
    .facts =
        Stealth-angrebsfly
        Subsonisk, 7 g
        Som det rigtige: 2 skakte, ingen kanon
aircraft-f117retro =
    .facts =
        Det klassiske spils F-117A
        Klassisk cockpit, 4 skakte, kanon
        Luft-til-luft-missiler, større radarsignatur
aircraft-f16 =
    .facts =
        Multirolle-jager
        Mach 2-klassen, 9 g, hurtig rulning
        F-16-cockpit med RWR
aircraft-f22 =
    .facts =
        Stealth-luftoverlegenhedsjager
        Mach 2-klassen, supercruise, 9 g
        Indvendige våbenrum, vektoriseret tryk
aircraft-fa18e =
    .facts =
        Multirolle-jager, fra hangarskibene
        Mach 1,6 – 7,5 g
        Glascockpit, berøringsskærm-UFC
aircraft-ea18g =
    .facts =
        Elektronisk angreb, fra hangarskibene
        Forstyrrer fjendens radarer for angrebet
        To sæder: pilot og officer for elektronisk krigsførelse
aircraft-f14 =
    .facts =
        Hangarskibsjager til flådeforsvar, to besætningsmedlemmer i tandem
        Mach 1,9, svingvinger, Phoenix-missiler
        Analogt cockpit, RIO'ens radarskærme
aircraft-f111 =
    .facts =
        Langtrækkende angrebsfly til lav højde, to mand side om side
        Mach 2, svingvinger, terrænfølgeradar
        Pave Tack-pod, analogt cockpit med to MFD'er
aircraft-f4e =
    .facts =
        Jagerbomber fra Vietnamkrigens tid, pilot og våbensystemofficer
        Mach 2,2, M61-kanon under næsen
        Sparrow i fire fordybninger under bugen, Sidewinder
aircraft-f15e =
    .facts =
        Jagerbomber med dobbeltrolle, pilot og våbensystemofficer
        Mach 2,3, M61-kanon, terrænfølgeradar
        Bomber i rækker på konformtankene, LANTIRN-pods
aircraft-f35c =
    .facts =
        Hangarskibsbaseret stealth-multirolle-jager
        Mach 1,6, 7,5 g, panoramisk berøringsskærm-cockpit
        Indvendige våbenrum, vingepyloner til tunge laster
aircraft-rafale =
    .facts =
        Multirolle-kampfly med deltavinge og canards
        Mach 1,8, 9 g, 30 mm-kanon, terrænfølgning
        Cockpit med berøringsskærme; MICA-missiler, Hammer-bomber
aircraft-typhoon =
    .facts =
        Manøvredygtigt kampfly med canards og deltavinge
        Mach 2, 9 g, 27 mm kanon, supercruise
        Knapper med prikmatrixdisplay; Meteor- og ASRAAM-missiler
aircraft-a6 =
    .facts =
        Hangarskibsbaseret altvejrs-angrebsfly, to mand side om side
        Subsonisk, 6,5 g, ingen efterbrænder
        Analogt cockpit: VDI og radarskærme
aircraft-tornado =
    .facts =
        Angrebsfly til lav højde
        Svingvinger, der skifter vinkel med farten
        Moderne cockpit, tre MFD'er
aircraft-a10 =
    .facts =
        Fly til tæt luftstøtte
        Langsomt og robust, 30 mm kanon
        A-10C-cockpit, to MFD'er
aircraft-av8b =
    .facts =
        V/STOL-angrebsfly
        Vektoriseret tryk: svæv, lander hvor som helst
        Dysehåndtag: R / F, Skift for stoppene
aircraft-uh60 =
    .facts =
        Transporthelikopter
        Sætter tropper af: land nær målet
        Cyklisk og kollektiv
aircraft-ah1z =
    .facts =
        Angrebshelikopter
        Tårnkanon, Hellfire, AIM-9
        Kanon og Hellfire følger pod'en
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Angrebshelikopter, tosædet
        Tårnkanon, Hellfire, Stinger
        En anden spiller kan flyve som skytte
aircraft-mh60r =
    .facts =
        Antiubådshelikopter, fra hangarskibene
        Sonarbøjer, dyppesonar, MAD, Mk 54
        En anden spiller kan være sensoroperatør

## Sektioner og grupper

section-theater = Operationsområde
section-era = Æra
era-native = Områdets egen
    .facts =
        Hvert operationsområde som bygget, i sit eget år
        Alle fly og våben
era-vietnam = Vietnamkrigens æra (1960-1975)
    .facts =
        MiG-17, MiG-21 og SA-2
        F-4, A-6 og F-111: ingen AMRAAM, HARM eller stealth
era-cold-war = Den kolde krig (1976-1999)
    .facts =
        MiG-29, Flanker og SA-10
        Stealth, Tornado og F-16
era-modern = Nutid (2000-2030)
    .facts =
        Su-35, S-400 og Pantsir
        F-22, Super Hornet og NASAMS
era-any-aircraft = Alle fly
    .facts =
        Flyv fly og våben fra enhver æra
        Fjenden og dens luftforsvar bliver i æraen
section-opponents = Modstandere
section-situation = Situation
section-mission = Mission
section-moon = Måne
section-start-time = Starttidspunkt
section-weather = Vejr
section-realism = Realisme
section-tacview = Tacview
section-mission-summary = Missionsoversigt
section-briefing = Briefing
group-mission = Mission
group-conditions = Forhold
group-vehicle = Fartøj
group-simulation = Simulation

## Missionens indstillinger

menu-start-random = Tilfældig
    .facts =
        Trækkes ved hver ny mission, som i klassisk tilstand
        06:00-08:00 om dagen eller 18:00-20:00 om natten
        Fjern markeringen for selv at vælge tidspunktet
menu-start-slider =
    .facts =
        Starttidspunkt
        Nat fra 18:00 til 06:00
        Bevares af NY MISSION
menu-crash-protection = Havariværn
    .facts =
        Trækker automatisk op nær jorden (understel oppe)
        Jordkontakt og kollisioner er ikke dødelige
        Fra: jorden kan altid ramles
menu-tacview-real-time = Telemetri i realtid
    .facts =
        Sender flyvningen til Tacview, mens du flyver
        I Tacview: Record > Real-Time Telemetry
        Adresse 127.0.0.1, port 42674 (--tacview-address)
switch-game = SPIL
switch-real = VIRKELIG
menu-damage = Skade
    .facts =
        Våbenskade
        Spil: klassisk skade; træffere lægges sammen, men fælder aldrig flyet
        Realistisk: et missiltræf kan ødelægge flyet (skyd dig ud!), beskadiger flere systemer og starter ofte en brand, som brænder ud eller får flyet til at eksplodere
        Realistisk: beskadigede ror tager flyet ud af trim eller får det til at svinge
menu-guidance = Målsøgning
    .facts =
        Missilernes målsøgning
        Klassisk: missiler flyver lige mod deres mål
        Realistisk: proportional navigation mod kollisionspunktet; motorerne brænder ud, og missilerne glider videre og mister fart ved hver drejning (røg kun mens motoren brænder)
        Realistisk: SAM'er går i højden mod fjerne mål; AIM-120 flyver lige i 3 s (træk op for at lobbe den)
menu-air-defence = Luftforsvar
    .facts =
        Luftforsvar i lav højde
        Klassisk: kun SAM-stillinger og jagere
        Realistisk: radarstyrede ZSU-23-4-kanoner (deres radar ser dig som en SAM's) og S-60-flakbatterier vogter flyvepladser og mål; MANPADS-hold i byerne affyrer SA-14 mod det, de ser
        Det bliver farligt at flyve lavt over forsvarede steder; bomber og kanon ødelægger kanonerne

## Hovedskærm

menu-title = STEALTH MISSION 89
menu-subtitle = MISSIONSPLANLÆGNINGSSYSTEM
menu-single-mission = ENKELTMISSION
    .facts =
        Én mission i det operationsområde, du vælger
        Vælg indstillinger, planlæg ruten og bevæbningen
menu-career = KARRIERE
    .facts =
        Pilotjournaler: grad, dekorationer, flyvninger
        Tjenesteperiode: 12 flyvninger i ét operationsområde
        Det, du ødelægger, forbliver ødelagt
menu-campaign = DYNAMISK KAMPAGNE
    .facts =
        Dynamisk kampagne i realtid
        Indtag fjendens byer og flyvepladser
        Missioner ud fra den aktuelle situation
menu-multiplayer = MULTIPLAYER
    .facts = Coop i den dynamiske kampagne
    .join = Deltag på en server fra den offentlige liste
    .host = Deltag på en server, eller vær vært for en kampagne og flyv i den
menu-reference = OPSLAGSVÆRK
    .facts =
        Alle fly, køretøjer, skibe og luftforsvar på begge sider
        Drej og zoom deres 3D-modeller
ref-helicopters = HELIKOPTERE
ref-vehicles = KØRETØJER
ref-ships = SKIBE
ref-missiles = MISSILER
ref-hint = Træk for at dreje, rul for at zoome
ref-view-external = UDVENDIG VISNING
ref-view-front = VISNING FRA FORSÆDET
ref-view-back = VISNING FRA BAGSÆDET
ref-view-side = VISNING FRA SIDESÆDET
ref-fishing-boat = Bevæbnet fiskerbåd
ref-trawler = Trawler
ref-submarine = Ubåd
menu-options = INDSTILLINGER
    .facts =
        Spil: cockpit, HUD og avionikstil, automatisk trim
        Grafik, lydstyrker, taste- og joystickbindinger
        Gemmes til de næste flyvninger
    .short = Spil, grafik, lyd og styring
menu-download = DOWNLOAD
    .facts =
        Computerspillet til Windows, Linux og macOS
        Med VR og multiplayer
        Steam Deck og Steam Frame: Linux-AppImage
menu-discord = DISCORD
    .facts =
        Flyv sammen, rapportér fejl og del missioner
        Følg udviklingen
menu-quit = AFSLUT
    .facts = Tilbage til skrivebordet
menu-quit-confirm = AFSLUT SPILLET?
    .text = Tilbage til skrivebordet.
menu-version = VERSION { $version }
menu-new-version = NY VERSION { $version } TILGÆNGELIG
    .facts = Åbner downloadsiden

## Skærm for enkeltmission

menu-career-sortie = KARRIEREFLYVNING
menu-tour-sortie = { $pilot }  //  TOGTFLYVNING { $sortie } AF { $length }
menu-msn = MISSIONSPLANLÆGNINGSSYSTEM  //  MSN { $seed }
menu-no-targets = Ingen mål står tilbage i denne tjenesteperiode
menu-plan-route = PLANLÆG RUTE
    .facts =
        Kortet over operationsområdet med fjendens radar- og SAM-dækning
        Tilføj, flyt og fjern navigationspunkter
        Mål og landingsbasen ligger fast
menu-loadout = BEVÆBNING
    .facts =
        Vælg last på hver skakt eller pylon
        Starter med de briefede våben
menu-generating = GENERERER...
menu-back-records = Tilbage til pilotjournalerne
menu-back-main = Tilbage til hovedmenuen
menu-new-sortie = NY FLYVNING
menu-new-mission = NY MISSION
    .facts =
        Trækker andre mål
        Bevarer alle indstillinger og starttidspunktet
menu-load = INDLÆS
    .facts =
        Missioner gemt under flyvning (menu: GEM MISSION)
        Flyv videre fra der, hvor de blev gemt
menu-fly = FLYV
    .facts = Start på den briefede mission
menu-lined-up = START PÅ BANEN
    .facts =
        Til: du starter på banen, klar til afgang
        Fra: du starter på forpladsen og taxier ud til banen; dine wingmen taxier efter dig
menu-cold-start = KOLDSTART
    .facts =
        Til: på forpladsen er alt slukket: start motoren, tænd avionikken og opret INS
        Fra: alt tændt og opretet
menu-fly-vr = FLYV I VR
    .facts =
        Genstarter spillet i VR-headsettet
        Flyver præcis denne mission
    .no-mission = Generér først en mission
    .no-runtime = Ingen OpenXR-runtime (Monado, WiVRn, SteamVR) er aktiv
menu-vr-failed = kunne ikke starte i VR: { $error }

## Missionsoversigt

summary-theater = OPERATIONSOMRÅDE
summary-situation = SITUATION
summary-mission = MISSION
summary-opponents = MODSTANDERE
summary-time = TID
summary-weather = VEJR
summary-fuel = BRÆNDSTOF
summary-night = Nat
summary-day = Dag
summary-time-value = { $daytime }  afg. { $depart }
summary-weather-value = { $sky }  sigt { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Bevæbning: { $stores }
summary-intelligence = EFTERRETNING
aircraft-rah66 =
    .facts =
        Stealth-rekognosceringshelikopter
        Rum: Hellfire eller Stinger
        Svær at se på radar, langsom eller svævende
menu-ai-flight = AI-flyvning
    .facts =
        AI-fly
        Klassisk: AI'ens jetfly flyver som på skinner med fast fart og ignorerer missiler affyret mod dem
        Realistisk: en flymodel som din (træk, modstand, g-grænser): skarpe sving og stigninger koster dem fart
        Realistisk: de forsvarer sig mod missiler, de opdager: cranker fra side til side mod fjerne skud, dykker væk med flares eller chaff fra nære
menu-terrain = Terræn
    .facts =
        Terrænhøjde
        Klassisk: den flade jord i det oprindelige spil (bjergene bliver)
        Realistisk: bølgende bakker og højere højland; jordenheder, SAM-steder og piloter kan gemme sig bag dem
aircraft-oh58 =
    .facts =
        Bevæbnet rekognosceringshelikopter, adræt
        Pyloner: Hellfire, Stinger eller 12,7 mm-beholdere
        Mastemonteret sigte, hjelmdisplay
aircraft-ch47 =
    .facts =
        Lasthelikopter med tandemrotorer
        Hænger forsynings- og logistiklaster op
        Intet moment at holde imod: rotorerne ophæver hinanden
aircraft-c5 =
    .facts =
        Firemotoret strategisk transportfly
        Flyver ammunition mellem flybaserne
        Tung: langsom til at krænge og rotere
aircraft-ac130 =
    .facts =
        Sidefyrende gunship
        40 mm- og 105 mm-kanoner rettet med poden
        Kreds til venstre for at få kanonerne på målet

menu-wind = Vind
wind-random = Tilfældig
    .facts =
        Passer til vejret: tordenvejr blæser hårdest
        Skifter med hver ny mission
wind-calm = Stille
    .facts =
        0-3 kt
        Rolig luft, blikstille hav
wind-light = Svag
    .facts =
        5-10 kt
        Små bølger
wind-moderate = Jævn
    .facts =
        12-18 kt, vindstød til 25 kt
        Skumtoppe, skibe ruller lidt
wind-strong = Kraftig
    .facts =
        20-30 kt, vindstød til 45 kt
        Turbulens lavt nede, uroligt hav
wind-gale = Storm
    .facts =
        32-45 kt, vindstød til 65 kt
        Kraftig turbulens, høj sø, hangarskibsdæk i bevægelse
