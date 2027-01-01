# Huvudmenyn och skärmen för enstaka uppdrag (src/menu.rs).

## Operationsområden

theater-libya = Libyen (1986)
    .facts =
        Stora Syrten och den libyska kusten
        Tiden för Operation El Dorado Canyon
        Klar ökenhimmel de flesta dagar
theater-persian_gulf = Persiska viken (1984)
    .facts =
        Tiden för tankerkriget mellan Iran och Irak
        Över hav och kustöken
        Klaraste vädret av alla operationsområden
theater-north_cape = Nordkap
    .facts =
        Arktiska Norge och Kolahalvön
        Sovjetiska Nordflottans hemmahamn
        Ofta lågt molntäcke
theater-central_europe = Centraleuropa
    .facts =
        Nato mot Warszawapakten över Tyskland
        Klar himmel bara 15 % av tiden
theater-vietnam = Vietnam
    .facts =
        Området kring Hanoi och Haiphong
        Djungel och bergig terräng
        Åskväder i 30 % av uppdragen
theater-middle_east = Mellanöstern
    .facts =
        Östra Medelhavet och Levanten
        Oftast klar himmel
theater-desert_storm = Desert Storm
    .facts =
        Kuwait och Irak, 1991
        F-117A:s verkliga stridsdebut
        Oftast klar ökenhimmel
theater-cuba = Kuba
    .facts =
        Operationsområde på en karibisk ö
        Mål till havs och på land
        Tropiskt: oväder i 15 % av uppdragen
theater-korea = Korea
    .facts =
        Koreahalvön norr om DMZ
        Bergig terräng
        Växlande väder, alla himlar är möjliga
theater-ukraine = Ukraina (2026)
    .facts =
        Östra Ukraina, Krim och södra Ryssland
        Frontlinjen brinner från Charkiv till Cherson
        Öppen jordbruksmark, förstörda städer vid fronten
theater-gulf_of_finland = Finska viken (2027)
    .facts =
        Södra Finland, Estland och Sankt Petersburg-regionen
        Kriget bryter ut vid den finska och estniska gränsen
        Barrskog, sjöar och ett grått nordligt hav
theater-suwalki = Suwałkikorridoren (2027)
    .facts =
        Kaliningrad, nordöstra Polen, Litauen och västra Belarus
        Ryska tångrörelser sluts kring Suwałkikorridoren
        Sjöar, skogar och åkermark

## Lägen (insatsregler)

roe-0 = Kalla kriget
    .facts =
        Dold operation i fredstid
        Att förbli oupptäckt är viktigast
        Färre fientliga flygplan på patrull
        De exakta insatsreglerna står i briefingen
roe-1 = Begränsat krig
    .facts =
        Regional väpnad konflikt
        Fiendens luftvärn i beredskap
        Fler fientliga flygplan än under kalla kriget
roe-2 = Konventionellt krig
    .facts =
        Fullskaligt krig
        Alla fientliga styrkor är aktiva
        Fler fientliga flygplan än under kalla kriget

## Uppdragstyper

kind-strike = Anfall
    .facts =
        Förstöra, fotografera eller nå ett markmål
        Primärt och sekundärt mål
        Beväpning för luft-mark
kind-air = Luft-luft
    .facts =
        Avfånga ett fientligt flygplan
        Transportflygplan, bombplan eller jaktpatruller
        Beväpning med luft-luft-robotar
kind-strike-training = Anfallsövning
    .facts =
        Övningsuppdrag för anfall
        Lär dig vapen och navigering
kind-air-training = Luftstridsövning
    .facts =
        Övningsuppdrag för luft-luft
        Lär dig avfångning och robotar
kind-drone-defense = Drönarförsvar
    .facts =
        Endast Ukraina, Finska viken och Suwałkikorridoren
        Stoppa en våg av Geran-attackdrönare innan den når en stad eller ett kärnkraftverk
        Bomba sedan deras utskjutningsplats
kind-cap = Stridspatrull
    .facts =
        Försvara en flygplats eller plats några minuter mot attackflyg
        Inget markmål; jaktrobotar
kind-intercept = Avvärjning
    .facts =
        Skjut ner attackflygplan på väg in innan de når sitt mål
        Inget markmål; jaktrobotar
kind-cas = Närunderstöd
    .facts =
        Förstör en grupp stridsvagnar runt en plats eller en kolonn i rörelse
        För A-10, helikoptrarna och alla attackplan
quick-patriot = Patriot-batteri
    .facts =
        Bemanna konsolen i ett Patriot-batteri
        Fientliga attackflyg anfaller flygfältet det skyddar
quick-gepard = Gepard
    .facts =
        Bemanna en Gepard-luftvärnskanon
        Helikoptrar, flygplan och attackdrönare anfaller flygfältet den skyddar
quick-drones = Drönarledningscentral
    .facts =
        Flyg spanings-, attack- och jaktdrönare från fronten
        Hitta och förstör fiendens kanoner och luftvärnsrobotar i närheten

## Motståndare

opponents-0 = Nybörjare
    .facts =
        Oerfarna fientliga besättningar
        Lättaste nivån
opponents-1 = Normal
    .facts =
        Genomsnittliga fientliga besättningar
        Standardnivå
opponents-2 = Veteran
    .facts =
        Skickliga fientliga besättningar
        Fler fartyg och patruller
opponents-3 = Elit
    .facts =
        Fiendens bästa piloter och SAM-besättningar
        Svåraste nivån
opponents-free = Fri flygning
    .facts =
        Inga fientliga styrkor, bara egna flygplan
        Flyg en rutt över slumpvisa platser, eller vart du vill
section-air-defences = Luftvärn
air-defences-none = Inget
    .facts =
        Inga SAM-platser eller kanoner
        Bara fientliga jaktplan är ett hot
air-defences-low = Lätt
    .facts =
        Ungefär hälften av SAM-platserna, äldre typer
        Hälften av kanonerna
air-defences-normal = Normalt
    .facts =
        Som läget och motståndarna ger
        Standardnivå
air-defences-high = Tungt
    .facts =
        Varje SAM-plats bemannad, nyare typer
        Dubbelt så många kanoner
section-enemy-aircraft = Fientliga flygplan
enemy-aircraft-none = Inget
    .facts =
        Inga fientliga jaktplan
        Målet för ett luftuppdrag flyger ändå
enemy-aircraft-low = Få
    .facts =
        Hälften av patrullerna
        Högst två larmstarter
enemy-aircraft-normal = Normalt
    .facts =
        Som läget och motståndarna ger
        Standardnivå
enemy-aircraft-high = Många
    .facts =
        En andra patrull bredvid varje
        Dubbelt så täta larmstarter
section-length = Uppdragslängd
length-short = Kort
    .facts =
        Mål nära baserna
        Korta sträckor, ungefär halva den vanliga rutten
length-medium = Medel
    .facts =
        De vanliga avstånden
        Standardinställning
length-long = Lång
    .facts =
        Avlägsna baser och mål
        Långa sträckor, ungefär en och en halv gång den vanliga rutten
section-support = Understöd
support-none = Inget
    .facts =
        Du flyger ensam
support-wingman = Rotekamrater
    .facts =
        1 till 3 AI-rotekamrater i din flygplanstyp
        Lyder dina radioorder
support-sead = SEAD-paket
    .facts =
        F-16 startar före dig
        HARM mot SAM-platserna längs din rutt
support-both = Rotekamrater + SEAD
    .facts =
        AI-rotekamrater, och F-16 före dig
        HARM mot SAM-platserna längs din rutt
ff-title = Fri flygning
ff-summary = Inga fientliga styrkor någonstans: bara egna flygplan och förband. Flyg vart du vill.
ff-objective = Föreslagen rutt: { $route }, sedan tillbaka till { $base }.

## Väder

sky-random = Slumpmässigt
    .facts =
        Dras ur operationsområdets klimat
        Ändras för varje nytt uppdrag
        Moln skymmer sikten för båda sidor
sky-clear = Klart
    .facts =
        Inga moln
        Sikt 40 km
        Den klassiska himlen från DOS-eran
sky-scattered = Lätt molnighet
    .facts =
        Cumulus 20-45 %, bas 2500-6000 ft
        Ibland en tunn altostratus högt upp
        Sikt 30 km
sky-broken = Molnigt
    .facts =
        Cumulus 45-70 %, bas 2000-5000 ft
        Ofta ett lager stratocumulus ovanför
        Sikt 25 km
sky-overcast = Mulet
    .facts =
        Stratus 80-100 %, bas 1500-5000 ft
        Några cumulusfragment under
        Sikt 20 km
sky-storm = Oväder
    .facts =
        Cumulonimbustorn upp till 40000 ft
        Låg stratus och cumulus från 1000 ft
        Sikt 8 km
menu-random-cover = Slumpad molnighet
    .facts =
        Huvudlagrets molntäcke dras med vädret
        Avmarkera för att ställa in det själv
        Huvudlager: stratus vid mulet och oväder, annars cumulus
menu-cover-slider =
    .facts =
        Andel av himlen som huvudlagret täcker
        Ingen verkan vid klar himmel

## Månen

moon-date = Uppdragets datum
    .facts =
        Den verkliga månen på briefingens datum
        Kräver omkopplaren för tid på dygnet (modern)
moon-0 = Nymåne
    .facts =
        Inget månljus: kolsvart natt, bara ljus och stjärnor
        Fientliga piloter ser dig på 2 km
moon-1 = Tilltagande skära
    .facts = En tunn måne på kvällshimlen, går ned före midnatt
moon-2 = Första kvarteret
    .facts = Halvt belyst, uppe på kvällen, går ned runt midnatt
moon-3 = Tilltagande måne
    .facts = Klar, uppe från eftermiddagen till efter midnatt
moon-4 = Fullmåne
    .facts =
        Uppe hela natten, högt vid midnatt
        Fientliga piloter ser dig på 4 km
moon-5 = Avtagande måne
    .facts = Klar, går upp på kvällen, uppe till morgonen
moon-6 = Sista kvarteret
    .facts = Halvt belyst, går upp runt midnatt
moon-7 = Avtagande skära
    .facts = En tunn måne som går upp före gryningen

## Flygplan

aircraft-f117 =
    .facts =
        Attackflygplan med smygteknik
        Underljud, 7 g
        Som det riktiga: 2 vapenutrymmen, ingen kanon
aircraft-f117retro =
    .facts =
        Det klassiska spelets F-117A
        Klassisk cockpit, 4 vapenutrymmen, kanon
        Jaktrobotar, större radarsignatur
aircraft-f16 =
    .facts =
        Mångsidigt jaktflygplan
        Mach 2-klass, 9 g, snabb rullning
        F-16-cockpit med RWR
aircraft-f22 =
    .facts =
        Smygande luftöverlägsenhetsjaktplan
        Mach 2-klass, supercruise, 9 g
        Interna vapenrum, styrbar dragkraft
aircraft-fa18e =
    .facts =
        Mångsidigt jaktflygplan, från hangarfartygen
        Mach 1,6 – 7,5 g
        Glascockpit, pekskärms-UFC
aircraft-ea18g =
    .facts =
        Elektronisk attack, från hangarfartygen
        Stör fiendens radar inför anfallet
        Två säten: pilot och telekrigsofficer
aircraft-f14 =
    .facts =
        Hangarfartygsbaserat flottförsvarsjaktplan, två besättningsmän i tandem
        Mach 1,9, svängvingar, Phoenix-robotar
        Analog cockpit, RIO:ns radarskärmar
aircraft-f111 =
    .facts =
        Långräckviddigt attackflygplan för låg höjd, två man sida vid sida
        Mach 2, svängbara vingar, terrängföljningsradar
        Pave Tack-kapsel, analog cockpit med två MFD:er
aircraft-f4e =
    .facts =
        Jaktbombplan från Vietnamkrigets tid, pilot och vapensystemofficer
        Mach 2,2, M61-kanon under nosen
        Sparrow i fyra urtag under buken, Sidewinder
aircraft-f15e =
    .facts =
        Attackjaktplan med dubbla roller, pilot och vapensystemofficer
        Mach 2,3, M61-kanon, terrängföljningsradar
        Bomber i rader på konformtankarna, LANTIRN-kapslar
aircraft-f35c =
    .facts =
        Hangarfartygsbaserat smygande mångsidigt jaktflygplan
        Mach 1,6, 7,5 g, panoramisk pekskärmscockpit
        Interna vapenrum, vingpyloner för tunga laster
aircraft-rafale =
    .facts =
        Flerrollsjaktplan med deltavinge och nosvingar
        Mach 1,8, 9 g, 30 mm automatkanon, terrängföljning
        Cockpit med pekskärmar; MICA-robotar, Hammer-bomber
aircraft-typhoon =
    .facts =
        Smidigt jaktflygplan med nosvingar och deltavinge
        Mach 2, 9 g, 27 mm automatkanon, supercruise
        Knappar med punktmatrisdisplayer; Meteor- och ASRAAM-robotar
aircraft-a6 =
    .facts =
        Hangarfartygsbaserat allvädersattackflygplan, två mans besättning sida vid sida
        Underljud, 6,5 g, ingen efterbrännkammare
        Analog cockpit: VDI och radarskärmar
aircraft-tornado =
    .facts =
        Attackflygplan för låg höjd
        Svepvingar som ändrar pilform med farten
        Modern cockpit, tre MFD
aircraft-a10 =
    .facts =
        Flygplan för nära understöd
        Långsamt och robust, 30 mm kanon
        A-10C-cockpit, två MFD
aircraft-av8b =
    .facts =
        V/STOL-attackflygplan
        Vektoriserad dragkraft: hovring, landar var som helst
        Munstycksreglage: R / F, Skift för stoppen
aircraft-uh60 =
    .facts =
        Transporthelikopter
        Sätter av trupp: landa nära målet
        Cyklisk och kollektiv
aircraft-ah1z =
    .facts =
        Attackhelikopter
        Kanon i torn, Hellfire, AIM-9
        Kanonen och Hellfire följer pod:en
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Tvåsitsig attackhelikopter
        Kanon i torn, Hellfire, Stinger
        En andra spelare kan flyga som skytt
aircraft-mh60r =
    .facts =
        Ubåtsjakthelikopter, från hangarfartygen
        Sonarbojar, doppsonar, MAD, Mk 54
        En andra spelare kan vara sensoroperatör

## Sektioner och grupper

section-theater = Operationsområde
section-era = Era
era-native = Områdets egen
    .facts =
        Varje operationsområde som det byggdes, i sitt eget år
        Alla flygplan och vapen
era-vietnam = Vietnamkrigets era (1960-1975)
    .facts =
        MiG-17, MiG-21 och SA-2
        F-4, A-6 och F-111: ingen AMRAAM, HARM eller smygteknik
era-cold-war = Kalla kriget (1976-1999)
    .facts =
        MiG-29, Flanker och SA-10
        Smygteknik, Tornado och F-16
era-modern = Nutid (2000-2030)
    .facts =
        Su-35, S-400 och Pantsir
        F-22, Super Hornet och NASAMS
era-any-aircraft = Alla flygplan
    .facts =
        Flyg flygplan och vapen från alla eror
        Fienden och dess luftvärn stannar i eran
section-opponents = Motståndare
section-situation = Läge
section-mission = Uppdrag
section-moon = Månen
section-start-time = Starttid
section-weather = Väder
section-realism = Realism
section-tacview = Tacview
section-mission-summary = Uppdragssammanfattning
section-briefing = Briefing
group-mission = Uppdrag
group-conditions = Förhållanden
group-vehicle = Farkost
group-simulation = Simulering

## Uppdragets alternativ

menu-start-random = Slumpmässig
    .facts =
        Dras för varje nytt uppdrag, som i klassiskt läge
        06:00-08:00 på dagen eller 18:00-20:00 på natten
        Avmarkera för att välja timme
menu-start-slider =
    .facts =
        Starttid
        Natt från 18:00 till 06:00
        Behålls av NYTT UPPDRAG
menu-crash-protection = Kraschskydd
    .facts =
        Rättar upp automatiskt nära marken (med infällt landningsställ)
        Markkontakt och kollisioner är inte dödliga
        Av: marken kan alltid träffas
menu-tacview-real-time = Telemetri i realtid
    .facts =
        Skickar flygningen till Tacview medan du flyger
        I Tacview: Record > Real-Time Telemetry
        Adress 127.0.0.1, port 42674 (--tacview-address)
switch-game = SPEL
switch-real = VERKLIGT
menu-damage = Skador
    .facts =
        Vapnens skadeverkan
        Spel: klassiska skador; träffar läggs ihop men fäller aldrig flygplanet
        Realistiskt: en robotträff kan förstöra flygplanet (katapultera!), skadar fler system och orsakar ofta brand, som slocknar eller får flygplanet att explodera
        Realistiskt: skadade roder gör att flygplanet kommer ur trim eller börjar svänga
menu-guidance = Målsökning
    .facts =
        Robotarnas målsökning
        Klassisk: robotar som flyger rakt mot sitt mål
        Realistiskt: proportionell navigering mot kollisionspunkten; motorerna brinner ut och robotarna glider vidare och tappar fart i varje sväng (rök bara medan motorn brinner)
        Realistiskt: SAM-robotar går upp i en båge mot avlägsna mål; AIM-120 flyger rakt i 3 s (dra upp för att lobba den)
menu-air-defence = Luftvärn
    .facts =
        Luftvärn på låg höjd
        Klassiskt: bara SAM-ställningarna och jaktflygplanen
        Realistiskt: radarstyrda ZSU-23-4-kanoner (deras radar ser dig som en SAM:s) och S-60-luftvärnsbatterier bevakar flygfälten och målen; MANPADS-grupper i städerna avfyrar SA-14 mot det de ser
        Att flyga lågt över försvarade platser blir farligt; bomber och kanon förstör pjäserna

## Huvudskärm

menu-title = STEALTH MISSION 89
menu-subtitle = UPPDRAGSPLANERINGSSYSTEM
menu-single-mission = ENSTAKA UPPDRAG
    .facts =
        Ett uppdrag i valfritt operationsområde
        Välj alternativ, planera rutten och beväpningen
menu-career = KARRIÄR
    .facts =
        Pilotjournaler: grad, dekorationer, flygningar
        Tjänstgöringstid: 12 flygningar i ett operationsområde
        Det du förstör förblir förstört
menu-campaign = DYNAMISK KAMPANJ
    .facts =
        Dynamisk kampanj i realtid
        Ta fiendens städer och flygfält
        Uppdrag utifrån det aktuella läget
menu-multiplayer = FLERSPELARE
    .facts = Samarbete i den dynamiska kampanjen
    .join = Anslut till en server på den publika listan
    .host = Anslut till en server, eller värd en kampanj och flyg i den
menu-reference = REFERENS
    .facts =
        Alla flygplan, fordon, fartyg och luftvärn på båda sidor
        Vrid och zooma deras 3D-modeller
ref-helicopters = HELIKOPTRAR
ref-vehicles = MARKFORDON
ref-ships = FARTYG
ref-missiles = ROBOTAR
ref-hint = Dra för att vrida, rulla för att zooma
ref-view-external = UTVÄNDIG VY
ref-view-front = VY FRÅN FRAMSÄTET
ref-view-back = VY FRÅN BAKSÄTET
ref-view-side = VY FRÅN SÄTET BREDVID
ref-fishing-boat = Beväpnad fiskebåt
ref-trawler = Trålare
ref-submarine = Ubåt
menu-options = ALTERNATIV
    .facts =
        Spel: stil för cockpit, HUD och avionik, automatisk trim
        Grafik, ljudvolymer, tangent- och joystickinställningar
        Sparas till nästa flygningar
    .short = Spel, grafik, ljud och styrning
menu-download = LADDA NER
    .facts =
        Skrivbordsspelet för Windows, Linux och macOS
        Med VR och flerspelare
        Steam Deck och Steam Frame: Linux-AppImage
menu-discord = DISCORD
    .facts =
        Flyg tillsammans, rapportera buggar och dela uppdrag
        Följ utvecklingen
menu-quit = AVSLUTA
    .facts = Tillbaka till skrivbordet
menu-quit-confirm = AVSLUTA SPELET?
    .text = Tillbaka till skrivbordet.
menu-version = VERSION { $version }
menu-new-version = NY VERSION { $version } TILLGÄNGLIG
    .facts = Öppnar nedladdningssidan

## Skärmen för enstaka uppdrag

menu-career-sortie = KARRIÄRFLYGNING
menu-tour-sortie = { $pilot }  //  TJÄNSTGÖRINGSFLYGNING { $sortie } AV { $length }
menu-msn = UPPDRAGSPLANERINGSSYSTEM  //  MSN { $seed }
menu-no-targets = Inga mål står kvar för denna tjänstgöringstid
menu-plan-route = PLANERA RUTT
    .facts =
        Operationsområdets karta med fiendens radar- och SAM-täckning
        Lägg till, flytta och ta bort navigeringspunkter
        Målen och landningsbasen ligger fast
menu-loadout = BEVÄPNING
    .facts =
        Välj last på varje utrymme eller pylon
        Börjar med briefingens vapen
menu-generating = GENERERAR...
menu-back-records = Tillbaka till pilotjournalerna
menu-back-main = Tillbaka till huvudmenyn
menu-new-sortie = NY FLYGNING
menu-new-mission = NYTT UPPDRAG
    .facts =
        Drar andra mål
        Behåller alla alternativ och starttiden
menu-load = LADDA
    .facts =
        Uppdrag som sparats under flygning (meny: SPARA UPPDRAG)
        Flyg vidare från där de sparades
menu-fly = FLYG
    .facts = Starta på det briefade uppdraget
menu-lined-up = BÖRJA PÅ BANAN
    .facts =
        På: du börjar på banan, redo för start
        Av: du börjar på plattan och taxar ut till banan; dina rotekamrater taxar efter dig
menu-cold-start = KALLSTART
    .facts =
        På: på plattan är allt avstängt: starta motorn, slå på avioniken och rikta in INS
        Av: allt på och upprättat
menu-fly-vr = FLYG I VR
    .facts =
        Startar om spelet i VR-headsetet
        Flyger exakt detta uppdrag
    .no-mission = Generera ett uppdrag först
    .no-runtime = Ingen OpenXR-runtime (Monado, WiVRn, SteamVR) är aktiv
menu-vr-failed = kunde inte starta i VR: { $error }

## Uppdragssammanfattning

summary-theater = OPERATIONSOMRÅDE
summary-situation = LÄGE
summary-mission = UPPDRAG
summary-opponents = MOTSTÅNDARE
summary-time = TID
summary-weather = VÄDER
summary-fuel = BRÄNSLE
summary-night = Natt
summary-day = Dag
summary-time-value = { $daytime }  avgång { $depart }
summary-weather-value = { $sky }  sikt { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Beväpning: { $stores }
summary-intelligence = UNDERRÄTTELSER
aircraft-rah66 =
    .facts =
        Stealth-spaningshelikopter
        Fack: Hellfire eller Stinger
        Svår att se på radar, långsam eller svävande
menu-ai-flight = AI-flygning
    .facts =
        AI-flygplan
        Klassisk: AI:ns jetplan flyger som på räls med fast fart och struntar i robotar som skjuts mot dem
        Realistiskt: en flygmodell som din (dragkraft, luftmotstånd, g-gränser): snäva svängar och stigningar kostar dem fart
        Realistiskt: de försvarar sig mot robotar de upptäcker: crankar från sida till sida mot avlägsna skott, dyker undan med facklor eller remsor från nära
menu-terrain = Terräng
    .facts =
        Terränghöjd
        Klassisk: den platta marken i originalspelet (bergen finns kvar)
        Realistisk: böljande kullar och högre högland; markenheter, SAM-platser och piloter kan gömma sig bakom dem
aircraft-oh58 =
    .facts =
        Beväpnad spaningshelikopter, kvick
        Pyloner: Hellfire, Stinger eller 12,7 mm-behållare
        Mastmonterat sikte, hjälmdisplay
aircraft-ch47 =
    .facts =
        Lasthelikopter med tandemrotorer
        Hänger upp underhålls- och logistiklaster
        Inget moment att hålla emot: rotorerna tar ut varandra
aircraft-c5 =
    .facts =
        Fyrmotorigt strategiskt transportflygplan
        Flyger ammunition mellan flygbaserna
        Tungt: långsamt att rolla och rotera
aircraft-ac130 =
    .facts =
        Sidoskjutande attackflygplan
        40 mm- och 105 mm-kanoner riktade med kapseln
        Cirkla vänster för att få kanonerna på målet

menu-wind = Vind
wind-random = Slumpmässig
    .facts =
        Passar vädret: åskväder blåser hårdast
        Ändras med varje nytt uppdrag
wind-calm = Stiltje
    .facts =
        0-3 kt
        Lugn luft, spegelblank sjö
wind-light = Svag
    .facts =
        5-10 kt
        Små vågor
wind-moderate = Måttlig
    .facts =
        12-18 kt, byar upp till 25 kt
        Vita gäss, fartygen rullar lite
wind-strong = Hård
    .facts =
        20-30 kt, byar upp till 45 kt
        Turbulens på låg höjd, grov sjö
wind-gale = Storm
    .facts =
        32-45 kt, byar upp till 65 kt
        Svår turbulens, hög sjö, rörliga hangarfartygsdäck
