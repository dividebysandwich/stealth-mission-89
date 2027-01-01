# Het hoofdmenu en het scherm voor een enkele missie (src/menu.rs).

## Operatiegebieden (stealth_host::theater::THEATERS)

theater-libya = Libië (1986)
    .facts =
        De Golf van Sidra en de Libische kust
        Tijdperk van Operation El Dorado Canyon
        De meeste dagen heldere woestijnluchten
theater-persian_gulf = Perzische Golf (1984)
    .facts =
        Tijdperk van de tankeroorlog tussen Iran en Irak
        Boven water en kustwoestijn
        Het helderste weer van alle operatiegebieden
theater-north_cape = Noordkaap
    .facts =
        Arctisch Noorwegen en het schiereiland Kola
        Thuishaven van de Sovjet-Noordelijke Vloot
        Vaak lage bewolking
theater-central_europe = Centraal-Europa
    .facts =
        NAVO tegen Warschaupact boven Duitsland
        Slechts 15% van de tijd een heldere lucht
theater-vietnam = Vietnam
    .facts =
        De regio Hanoi en Haiphong
        Jungle en bergachtig terrein
        Onweer in 30% van de missies
theater-middle_east = Midden-Oosten
    .facts =
        Het oostelijke Middellandse Zeegebied en de Levant
        Meestal heldere luchten
theater-desert_storm = Desert Storm
    .facts =
        Koeweit en Irak, 1991
        Het echte gevechtsdebuut van de F-117A
        Meestal heldere woestijnluchten
theater-cuba = Cuba
    .facts =
        Operatiegebied op een Caribisch eiland
        Doelen op zee en op land
        Tropisch: onweer in 15% van de missies
theater-korea = Korea
    .facts =
        Het Koreaanse schiereiland ten noorden van de DMZ
        Bergachtig terrein
        Wisselvallig weer, elke lucht is mogelijk
theater-ukraine = Oekraïne (2026)
    .facts =
        Oost-Oekraïne, de Krim en Zuid-Rusland
        Het front van Charkiv tot Cherson staat in brand
        Open akkerland, verwoeste steden aan het front
theater-gulf_of_finland = Finse Golf (2027)
    .facts =
        Zuid-Finland, Estland en de regio Sint-Petersburg
        Oorlog breekt uit aan de Finse en Estse grens
        Naaldbos, meren en een grijze noordelijke zee
theater-suwalki = Suwałki-corridor (2027)
    .facts =
        Kaliningrad, Noordoost-Polen, Litouwen en West-Wit-Rusland
        Russische tangen sluiten zich om de Suwałki-corridor
        Meren, bossen en akkerland

## Situaties (rules of engagement)

roe-0 = Koude Oorlog
    .facts =
        Geheime operatie in vredestijd
        Onopgemerkt blijven is het belangrijkst
        Minder vijandelijke vliegtuigen op patrouille
        De exacte rules of engagement staan in de briefing
roe-1 = Beperkte oorlog
    .facts =
        Regionaal gewapend conflict
        Vijandelijke luchtverdediging in staat van paraatheid
        Meer vijandelijke vliegtuigen dan in de Koude Oorlog
roe-2 = Conventionele oorlog
    .facts =
        Oorlog op volle schaal
        Alle vijandelijke strijdkrachten actief
        Meer vijandelijke vliegtuigen dan in de Koude Oorlog

## Soorten missies

kind-strike = Aanval
    .facts =
        Een doel op de grond vernietigen, fotograferen of bereiken
        Primair en secundair doel
        Lucht-grondbewapening
kind-air = Lucht-lucht
    .facts =
        Een vijandelijk vliegtuig onderscheppen
        Transportvliegtuigen, bommenwerpers of jagerpatrouilles
        Bewapening met lucht-luchtraketten
kind-strike-training = Aanvalstraining
    .facts =
        Oefenmissie voor een aanval
        Leer de wapens en de navigatie
kind-air-training = Luchttraining
    .facts =
        Lucht-luchtoefenmissie
        Leer onderscheppen en raketten
kind-drone-defense = Droneverdediging
    .facts =
        Alleen Oekraïne, Finse Golf en Suwałki-corridor
        Stop een golf Geran-aanvalsdrones voor ze een stad of een kerncentrale treffen
        Bombardeer daarna hun lanceerlocatie
kind-cap = Luchtpatrouille
    .facts =
        Verdedig een vliegveld of plaats enkele minuten tegen aanvalsvliegtuigen
        Geen gronddoel; lucht-luchtraketten
kind-intercept = Onderschepping
    .facts =
        Schiet aanvalsvliegtuigen neer voordat ze hun doel bereiken
        Geen gronddoel; lucht-luchtraketten
kind-cas = Directe luchtsteun
    .facts =
        Vernietig een groep tanks rond een plaats of een rijdende colonne
        Voor de A-10, de helikopters en elk aanvalsvliegtuig
quick-patriot = Patriot-batterij
    .facts =
        Bemand de console van een Patriot-batterij
        Vijandelijke aanvalsvliegtuigen komen op het vliegveld af dat zij beschermt
quick-gepard = Gepard
    .facts =
        Bemand een Gepard-luchtafweertank
        Helikopters, vliegtuigen en aanvalsdrones komen op het vliegveld af dat hij beschermt
quick-drones = Dronecommandocentrum
    .facts =
        Vlieg verkennings-, aanvals- en onderscheppingsdrones vanaf het front
        Vind en vernietig vijandelijk luchtafweergeschut en SAM's in de buurt

## Tegenstanders

opponents-0 = Groen
    .facts =
        Onervaren vijandelijke bemanningen
        Makkelijkste instelling
opponents-1 = Regulier
    .facts =
        Gemiddelde vijandelijke bemanningen
        Standaardinstelling
opponents-2 = Veteraan
    .facts =
        Bekwame vijandelijke bemanningen
        Meer schepen en patrouilles
opponents-3 = Elite
    .facts =
        De beste vijandelijke piloten en SAM-bemanningen
        Moeilijkste instelling
opponents-free = Vrije vlucht
    .facts =
        Geen vijandelijke troepen, alleen eigen vliegtuigen
        Vlieg een route over willekeurige plaatsen, of waarheen je wilt
section-air-defences = Luchtverdediging
air-defences-none = Geen
    .facts =
        Geen SAM-stellingen of kanonnen
        Alleen vijandelijke jagers vormen een gevaar
air-defences-low = Licht
    .facts =
        Ongeveer de helft van de SAM-stellingen, oudere types
        Half zoveel kanonnen
air-defences-normal = Normaal
    .facts =
        Zoals situatie en tegenstanders het bepalen
        Standaardinstelling
air-defences-high = Zwaar
    .facts =
        Elke SAM-stelling bemand, nieuwere types
        Twee keer zoveel kanonnen
section-enemy-aircraft = Vijandelijke toestellen
enemy-aircraft-none = Geen
    .facts =
        Geen vijandelijke jagers
        Het doel van een luchtmissie vliegt toch
enemy-aircraft-low = Weinig
    .facts =
        Half zoveel patrouilles
        Hoogstens twee alarmstarts
enemy-aircraft-normal = Normaal
    .facts =
        Zoals situatie en tegenstanders het bepalen
        Standaardinstelling
enemy-aircraft-high = Veel
    .facts =
        Een tweede patrouille naast elke
        Twee keer zo vaak alarmstarts
section-length = Missieduur
length-short = Kort
    .facts =
        Doelen dicht bij de bases
        Korte trajecten, ongeveer de helft van de gebruikelijke route
length-medium = Gemiddeld
    .facts =
        De gebruikelijke afstanden
        Standaardinstelling
length-long = Lang
    .facts =
        Verre bases en doelen
        Lange trajecten, ongeveer anderhalf keer de gebruikelijke route
section-support = Steun
support-none = Geen
    .facts =
        Je vliegt alleen
support-wingman = Wingmen
    .facts =
        1 tot 3 AI-wingmen in jouw type toestel
        Volgen je radio-opdrachten
support-sead = SEAD-pakket
    .facts =
        F-16's stijgen voor je op
        HARMs op de SAM-stellingen langs je route
support-both = Wingmen + SEAD
    .facts =
        AI-wingmen, en F-16's voor je uit
        HARMs op de SAM-stellingen langs je route
ff-title = Vrije vlucht
ff-summary = Nergens vijandelijke troepen: alleen eigen vliegtuigen en eenheden. Vlieg waarheen je wilt.
ff-objective = Voorgestelde route: { $route }, daarna terug naar { $base }.

## Weer

sky-random = Willekeurig
    .facts =
        Bepaald door het klimaat van het operatiegebied
        Verandert bij elke nieuwe missie
        Wolken blokkeren het zicht voor beide partijen
sky-clear = Helder
    .facts =
        Geen wolken
        Zicht 40 km
        De klassieke lucht uit het DOS-tijdperk
sky-scattered = Verspreid
    .facts =
        Cumulus 20-45%, basis 2500-6000 ft
        Soms een dunne altostratus hoog erboven
        Zicht 30 km
sky-broken = Gebroken
    .facts =
        Cumulus 45-70%, basis 2000-5000 ft
        Vaak een laag stratocumulus erboven
        Zicht 25 km
sky-overcast = Bewolkt
    .facts =
        Stratus 80-100%, basis 1500-5000 ft
        Enkele cumulusflarden eronder
        Zicht 20 km
sky-storm = Onweer
    .facts =
        Cumulonimbustorens tot 40000 ft
        Lage stratus en cumulus vanaf 1000 ft
        Zicht 8 km
menu-random-cover = Willekeurige bedekking
    .facts =
        Bedekking van de hoofdwolkenlaag bepaald met het weer
        Uitvinken om zelf in te stellen
        Hoofdlaag: stratus bij bewolkt en onweer, anders cumulus
menu-cover-slider =
    .facts =
        Aandeel van de lucht dat de hoofdlaag bedekt
        Geen effect bij een heldere lucht

## Maan

moon-date = Missiedatum
    .facts =
        De echte maan van de briefingdatum
        Vereist de schakelaar voor het tijdstip van de dag (modern)
moon-0 = Nieuwe maan
    .facts =
        Geen maanlicht: een pikzwarte nacht, alleen lichten en sterren
        Vijandelijke piloten zien je op 2 km
moon-1 = Wassende sikkel
    .facts = Een dunne maan aan de avondhemel, onder voor middernacht
moon-2 = Eerste kwartier
    .facts = Half verlicht, 's avonds aan de hemel, onder rond middernacht
moon-3 = Wassende maan
    .facts = Helder, aan de hemel vanaf de middag tot na middernacht
moon-4 = Volle maan
    .facts =
        De hele nacht aan de hemel, hoog om middernacht
        Vijandelijke piloten zien je op 4 km
moon-5 = Afnemende maan
    .facts = Helder, komt 's avonds op, aan de hemel tot de ochtend
moon-6 = Laatste kwartier
    .facts = Half verlicht, komt rond middernacht op
moon-7 = Afnemende sikkel
    .facts = Een dunne maan die voor het ochtendgloren opkomt

## Vliegtuigen

aircraft-f117 =
    .facts =
        Stealth-aanvalsvliegtuig
        Subsonisch, 7 g
        Zoals het echte: 2 schachten, geen kanon
aircraft-f117retro =
    .facts =
        De F-117A van het klassieke spel
        Klassieke cockpit, 4 schachten, kanon
        Lucht-luchtraketten, grotere radarsignatuur
aircraft-f16 =
    .facts =
        Multirole-jager
        Klasse Mach 2, 9 g, snelle rol
        F-16-cockpit met RWR
aircraft-f22 =
    .facts =
        Stealth-luchtoverwichtsjager
        Klasse Mach 2, supercruise, 9 g
        Interne wapenruimen, stuwkrachtvectoring
aircraft-fa18e =
    .facts =
        Multirole-jager, vanaf de vliegdekschepen
        Mach 1,6 – 7,5 g
        Glazen cockpit, touchscreen-UFC
aircraft-ea18g =
    .facts =
        Elektronische aanval, vanaf de vliegdekschepen
        Stoort de vijandelijke radars voor de aanval
        Twee zitplaatsen: piloot en officier elektronische oorlogvoering
aircraft-f14 =
    .facts =
        Vlootverdedigingsjager van de vliegdekschepen, twee bemanningsleden achter elkaar
        Mach 1,9, zwenkvleugels, Phoenix-raketten
        Analoge cockpit, de radarschermen van de RIO
aircraft-f111 =
    .facts =
        Langeafstands-aanvalsvliegtuig voor laagvliegen, twee man naast elkaar
        Mach 2, zwenkvleugels, terreinvolgradar
        Pave Tack-pod, analoge cockpit met twee MFD's
aircraft-f4e =
    .facts =
        Jachtbommenwerper uit het Vietnamtijdperk, piloot en wapensysteemofficier
        Mach 2,2, M61-kanon onder de neus
        Sparrows in vier nissen onder de romp, Sidewinders
aircraft-f15e =
    .facts =
        Jachtbommenwerper met dubbele rol, piloot en wapensysteemofficier
        Mach 2,3, M61-kanon, terreinvolgradar
        Bommen in rijen op de conformale tanks, LANTIRN-pods
aircraft-f35c =
    .facts =
        Stealth-multirole-jager voor vliegdekschepen
        Mach 1,6, 7,5 g, panoramische touchscreen-cockpit
        Interne wapenruimen, vleugelpylons voor zware lasten
aircraft-rafale =
    .facts =
        Multirole-gevechtsvliegtuig met deltavleugel en canards
        Mach 1,8, 9 g, 30 mm-kanon, terreinvolgend vliegen
        Cockpit met aanraakschermen; MICA-raketten, Hammer-bommen
aircraft-typhoon =
    .facts =
        Wendbaar jachtvliegtuig met canards en deltavleugel
        Mach 2, 9 g, 27mm-kanon, supercruise
        Toetsen met puntmatrixschermen; Meteor- en ASRAAM-raketten
aircraft-a6 =
    .facts =
        Alweer-aanvalsvliegtuig van de vliegdekschepen, twee man naast elkaar
        Subsonisch, 6,5 g, geen naverbrander
        Analoge cockpit: VDI en radarschermen
aircraft-tornado =
    .facts =
        Aanvalsvliegtuig voor lage hoogte
        Zwenkvleugels draaien mee met de snelheid
        Moderne cockpit, drie MFD's
aircraft-a10 =
    .facts =
        Vliegtuig voor close air support
        Traag en robuust, 30 mm-kanon
        A-10C-cockpit, twee MFD's
aircraft-av8b =
    .facts =
        V/STOL-aanvalsvliegtuig
        Stuwkrachtvectoring: zweven, landt overal
        Straalpijphendel: R / F, Shift voor de aanslagen
aircraft-uh60 =
    .facts =
        Transporthelikopter
        Zet troepen af: land bij het doel
        Cyclic en collective
aircraft-ah1z =
    .facts =
        Gevechtshelikopter
        Kanon in een koepel, Hellfires, AIM-9
        Kanon en Hellfires volgen de pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Tweezits gevechtshelikopter
        Kanon in een koepel, Hellfires, Stingers
        Een tweede speler kan meevliegen als schutter
aircraft-mh60r =
    .facts =
        Onderzeebootbestrijdingshelikopter, vanaf de vliegdekschepen
        Sonarboeien, dompelsonar, MAD, Mk 54
        Een tweede speler kan sensoroperator zijn

## Secties en groepen

section-theater = Operatiegebied
section-era = Tijdperk
era-native = Van het gebied
    .facts =
        Elk operatiegebied zoals gebouwd, in zijn eigen jaar
        Alle vliegtuigen en wapens
era-vietnam = Vietnamtijdperk (1960-1975)
    .facts =
        MiG-17's, MiG-21's en SA-2's
        F-4, A-6 en F-111: geen AMRAAM, HARM of stealth
era-cold-war = Koude Oorlog (1976-1999)
    .facts =
        MiG-29's, Flankers en de SA-10
        Stealth, de Tornado en de F-16
era-modern = Modern (2000-2030)
    .facts =
        Su-35's, S-400's en Pantsirs
        De F-22, de Super Hornet en NASAMS
era-any-aircraft = Elk vliegtuig
    .facts =
        Vlieg vliegtuigen en wapens van elk tijdperk
        De vijand en zijn luchtverdediging blijven in het tijdperk
section-opponents = Tegenstanders
section-situation = Situatie
section-mission = Missie
section-moon = Maan
section-start-time = Starttijd
section-weather = Weer
section-realism = Realisme
section-tacview = Tacview
section-mission-summary = Missieoverzicht
section-briefing = Briefing
group-mission = Missie
group-conditions = Omstandigheden
group-vehicle = Voertuig
group-simulation = Simulatie

## Opties van de missie

menu-start-random = Willekeurig
    .facts =
        Bepaald bij elke nieuwe missie, zoals in de klassieke modus
        06:00-08:00 overdag of 18:00-20:00 's nachts
        Uitvinken om het uur te kiezen
menu-start-slider =
    .facts =
        Tijdstip van de start
        Nacht van 18:00 tot 06:00
        Behouden door NIEUWE MISSIE
menu-crash-protection = Crashbeveiliging
    .facts =
        Trekt automatisch op vlak bij de grond (landingsgestel ingetrokken)
        Contact met de grond en botsingen zijn niet dodelijk
        Uit: de grond kan altijd worden geraakt
menu-tacview-real-time = Realtime telemetrie
    .facts =
        Stuurt de vlucht naar Tacview terwijl je vliegt
        In Tacview: Record > Real-Time Telemetry
        Adres 127.0.0.1, poort 42674 (--tacview-address)
switch-game = SPEL
switch-real = ECHT
menu-damage = Schade
    .facts =
        Wapenschade
        Spel: klassieke schade; treffers tellen op maar halen het vliegtuig nooit neer
        Realistisch: een raketinslag kan het vliegtuig vernietigen (uitschieten!), beschadigt meer systemen en veroorzaakt vaak brand, die uitbrandt of het vliegtuig doet ontploffen
        Realistisch: beschadigde stuurvlakken brengen het vliegtuig uit trim of laten het oscilleren
menu-guidance = Geleiding
    .facts =
        Raketgeleiding
        Klassiek: raketten die recht op hun doel afvliegen
        Realistisch: proportionele navigatie naar het botsingspunt; motoren branden uit en de raketten glijden door en verliezen snelheid bij elke bocht (rook alleen terwijl de motor brandt)
        Realistisch: SAM's vliegen een boog naar verre doelen; de AIM-120 vliegt 3 s rechtdoor (trek op om hem te lobben)
menu-air-defence = Luchtverdediging
    .facts =
        Luchtverdediging op lage hoogte
        Klassiek: alleen de SAM-stellingen en jagers
        Realistisch: radargeleide ZSU-23-4-kanonnen (hun radar ziet je zoals die van een SAM) en S-60-flakbatterijen bewaken de vliegvelden en de doelen; MANPADS-teams in de steden vuren SA-14's af op wat ze zien
        Laag vliegen boven verdedigde plaatsen wordt gevaarlijk; bommen en kanonnen vernietigen de kanonnen

## Hoofdscherm

menu-title = STEALTH MISSION 89
menu-subtitle = MISSIEPLANNINGSSYSTEEM
menu-single-mission = ENKELE MISSIE
    .facts =
        Eén missie in het operatiegebied van je keuze
        Kies de opties, plan de route en de bewapening
menu-career = LOOPBAAN
    .facts =
        Pilotendossiers: rang, onderscheidingen, vluchten
        Diensttijd: 12 vluchten in één operatiegebied
        Wat je vernietigt, blijft vernietigd
menu-campaign = DYNAMISCHE CAMPAGNE
    .facts =
        Dynamische campagne in real time
        Neem de steden en vliegvelden van de vijand in
        Missies op basis van de actuele situatie
menu-multiplayer = MULTIPLAYER
    .facts = Coöp in de dynamische campagne
    .join = Verbind met een server van de openbare lijst
    .host = Verbind met een server, of host een campagne en vlieg erin
menu-reference = NASLAG
    .facts =
        Alle vliegtuigen, voertuigen, schepen en luchtverdediging van beide zijden
        Draai en zoom hun 3D-modellen
ref-helicopters = HELIKOPTERS
ref-vehicles = GRONDVOERTUIGEN
ref-ships = SCHEPEN
ref-missiles = RAKETTEN
ref-hint = Sleep om te draaien, scrol om te zoomen
ref-view-external = BUITENAANZICHT
ref-view-front = ZICHT VANAF DE VOORSTE STOEL
ref-view-back = ZICHT VANAF DE ACHTERSTE STOEL
ref-view-side = ZICHT VANAF DE STOEL ERNAAST
ref-fishing-boat = Bewapende vissersboot
ref-trawler = Trawler
ref-submarine = Onderzeeër
menu-options = OPTIES
    .facts =
        Spel: stijl van cockpit, HUD en avionica, automatische trim
        Grafisch, geluidsvolumes, toetsen- en joystickinstellingen
        Bewaard voor de volgende vluchten
    .short = Spel, grafisch, geluid en besturing
menu-download = DOWNLOADEN
    .facts =
        Het desktopspel voor Windows, Linux en macOS
        Met VR en multiplayer
        Steam Deck en Steam Frame: de Linux-AppImage
menu-discord = DISCORD
    .facts =
        Vlieg samen, meld bugs en deel missies
        Volg de ontwikkeling
menu-quit = AFSLUITEN
    .facts = Terug naar het bureaublad
menu-quit-confirm = SPEL AFSLUITEN?
    .text = Terug naar het bureaublad.

menu-version = VERSIE { $version }
menu-new-version = NIEUWE VERSIE { $version } BESCHIKBAAR
    .facts = Opent de downloadpagina

## Scherm voor een enkele missie

menu-career-sortie = LOOPBAANVLUCHT
menu-tour-sortie = { $pilot }  //  DIENSTTIJD VLUCHT { $sortie } VAN { $length }
menu-msn = MISSIEPLANNINGSSYSTEEM  //  MSN { $seed }
menu-no-targets = Geen doelen meer over voor deze diensttijd
menu-plan-route = ROUTE PLANNEN
    .facts =
        De kaart van het operatiegebied met de vijandelijke radar- en SAM-dekking
        Navigatiepunten toevoegen, verplaatsen en verwijderen
        Doelen en de landingsbasis liggen vast
menu-loadout = BEWAPENING
    .facts =
        Kies de stores op elke schacht of pylon
        Begint met de gebriefde wapens
menu-generating = GENEREREN...
menu-back-records = Terug naar de pilotendossiers
menu-back-main = Terug naar het hoofdmenu
menu-new-sortie = NIEUWE VLUCHT
menu-new-mission = NIEUWE MISSIE
    .facts =
        Bepaalt andere doelen
        Behoudt alle opties en de starttijd
menu-load = LADEN
    .facts =
        In de vlucht opgeslagen missies (menu: MISSIE OPSLAAN)
        Vlieg verder vanaf waar ze zijn opgeslagen
menu-fly = VLIEGEN
    .facts = Opstijgen voor de gebriefde missie
menu-lined-up = START OP DE BAAN
    .facts =
        Aan: je begint op de baan, klaar voor de start
        Uit: je begint op het platform en taxiet naar de baan; je wingmen taxiën achter je aan
menu-cold-start = KOUDE START
    .facts =
        Aan: op het platform staat alles uit: start de motor, schakel de avionica in en lijn het INS uit
        Uit: alles aan en uitgelijnd
menu-fly-vr = VLIEGEN IN VR
    .facts =
        Start het spel opnieuw in de VR-headset
        Vliegt exact deze missie
    .no-mission = Genereer eerst een missie
    .no-runtime = Er is geen OpenXR-runtime (Monado, WiVRn, SteamVR) actief
menu-vr-failed = kon niet in VR starten: { $error }

## Missieoverzicht

summary-theater = OPERATIEGEBIED
summary-situation = SITUATIE
summary-mission = MISSIE
summary-opponents = TEGENSTANDERS
summary-time = TIJD
summary-weather = WEER
summary-fuel = BRANDSTOF
summary-night = Nacht
summary-day = Dag
summary-time-value = { $daytime }  vertrek { $depart }
summary-weather-value = { $sky }  zicht { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Bewapening: { $stores }
summary-intelligence = INLICHTINGEN
aircraft-rah66 =
    .facts =
        Stealth-verkenningshelikopter
        Ruimten: Hellfires of Stingers
        Moeilijk te zien op radar, langzaam of hoverend
menu-ai-flight = AI-vliegen
    .facts =
        AI-vliegtuigen
        Klassiek: de jets van de AI vliegen als op rails met vaste snelheid en negeren raketten die op hen worden afgevuurd
        Realistisch: een vliegmodel zoals het jouwe (stuwkracht, weerstand, g-limieten): krappe bochten en klimmen kosten ze snelheid
        Realistisch: ze verdedigen zich tegen raketten die ze opmerken: cranken van links naar rechts tegen schoten van ver, wegduiken met flares of chaff tegen schoten van dichtbij
menu-terrain = Terrein
    .facts =
        Terreinhoogte
        Klassiek: de vlakke grond van het oorspronkelijke spel (bergen blijven)
        Realistisch: glooiende heuvels en hoger hoogland; grondeenheden, SAM-sites en piloten kunnen zich erachter verschuilen
aircraft-oh58 =
    .facts =
        Bewapende verkenningshelikopter, wendbaar
        Pylons: Hellfires, Stingers of .50-cal-pods
        Mastvizier, helmdisplay
aircraft-ch47 =
    .facts =
        Vrachthelikopter met tandemrotors
        Hangt bevoorradings- en logistieke lasten aan
        Geen koppel om op te vangen: de rotors heffen elkaar op
aircraft-c5 =
    .facts =
        Viermotorig strategisch transportvliegtuig
        Vliegt munitie tussen de vliegbases
        Zwaar: traag rollen en roteren
aircraft-ac130 =
    .facts =
        Zijwaarts vurende gunship
        40mm- en 105mm-kanonnen gericht met de pod
        Vlieg linksom om de kanonnen te laten richten

menu-wind = Wind
wind-random = Willekeurig
    .facts =
        Past bij het weer: onweer waait het hardst
        Verandert bij elke nieuwe missie
wind-calm = Windstil
    .facts =
        0-3 kt
        Rustige lucht, spiegelgladde zee
wind-light = Zwak
    .facts =
        5-10 kt
        Kleine golven
wind-moderate = Matig
    .facts =
        12-18 kt, vlagen tot 25 kt
        Schuimkoppen, schepen rollen wat
wind-strong = Krachtig
    .facts =
        20-30 kt, vlagen tot 45 kt
        Turbulentie laag bij de grond, ruwe zee
wind-gale = Storm
    .facts =
        32-45 kt, vlagen tot 65 kt
        Zware turbulentie, hoge zee, bewegende vliegdekken
