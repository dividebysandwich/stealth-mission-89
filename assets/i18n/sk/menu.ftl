# Hlavná ponuka a obrazovka jednotlivej misie (src/menu.rs).

## Operačné priestory (stealth_host::theater::THEATERS)

theater-libya = Líbya (1986)
    .facts =
        Sirtský záliv a líbyjské pobrežie
        Čas operácie El Dorado Canyon
        Väčšinu dní jasná púštna obloha
theater-persian_gulf = Perzský záliv (1984)
    .facts =
        Čas tankerovej vojny medzi Iránom a Irakom
        Nad morom a pobrežnou púšťou
        Najjasnejšie počasie zo všetkých operačných priestorov
theater-north_cape = Nordkapp
    .facts =
        Arktické Nórsko a polostrov Kola
        Domov sovietskej Severnej flotily
        Často nízka oblačnosť
theater-central_europe = Stredná Európa
    .facts =
        NATO proti Varšavskej zmluve nad Nemeckom
        Jasná obloha iba v 15 % prípadov
theater-vietnam = Vietnam
    .facts =
        Oblasť Hanoja a Haiphongu
        Džungľa a horský terén
        Búrky v 30 % misií
theater-middle_east = Blízky východ
    .facts =
        Východné Stredozemie a Levanta
        Väčšinou jasná obloha
theater-desert_storm = Púštna búrka
    .facts =
        Kuvajt a Irak, 1991
        Skutočný bojový debut F-117A
        Väčšinou jasná púštna obloha
theater-cuba = Kuba
    .facts =
        Operačný priestor na karibskom ostrove
        Morské a pozemné ciele
        Tropický: búrky v 15 % misií
theater-korea = Kórea
    .facts =
        Kórejský polostrov severne od DMZ
        Hornatý terén
        Premenlivé počasie, možná je akákoľvek obloha
theater-ukraine = Ukrajina (2026)
    .facts =
        Východná Ukrajina, Krym a juh Ruska
        Frontová línia od Charkova po Cherson horí
        Otvorená poľnohospodárska krajina, zničené mestá pri fronte
theater-gulf_of_finland = Fínsky záliv (2027)
    .facts =
        Južné Fínsko, Estónsko a okolie Petrohradu
        Na fínskej a estónskej hranici vypuká vojna
        Tajga, jazerá a sivé severné more
theater-suwalki = Suwalský koridor (2027)
    .facts =
        Kaliningrad, severovýchodné Poľsko, Litva a západné Bielorusko
        Ruské kliešte sa zatvárajú okolo Suwalského koridoru
        Jazerá, lesy a polia

## Situácie (pravidlá nasadenia)

roe-0 = Studená vojna
    .facts =
        Skrytá operácia v čase mieru
        Najdôležitejšie je zostať nezistený
        Menej nepriateľských lietadiel na hliadke
        Presné pravidlá nasadenia sú v briefingu
roe-1 = Obmedzená vojna
    .facts =
        Regionálny ozbrojený konflikt
        Nepriateľská protivzdušná obrana v pohotovosti
        Viac nepriateľských lietadiel ako v studenej vojne
roe-2 = Konvenčná vojna
    .facts =
        Vojna v plnom rozsahu
        Všetky nepriateľské sily sú aktívne
        Viac nepriateľských lietadiel ako v studenej vojne

## Druhy misií

kind-strike = Úder
    .facts =
        Zničiť, vyfotografovať alebo dosiahnuť pozemný cieľ
        Primárny a sekundárny cieľ
        Výzbroj vzduch-zem
kind-air = Vzduch-vzduch
    .facts =
        Zachytiť nepriateľské lietadlo
        Transportéry, bombardéry alebo stíhacie hliadky
        Výzbroj s raketami vzduch-vzduch
kind-strike-training = Výcvik úderov
    .facts =
        Cvičná úderná misia
        Naučte sa zbrane a navigáciu
kind-air-training = Vzdušný výcvik
    .facts =
        Cvičná misia vzduch-vzduch
        Naučte sa zachytávanie a rakety
kind-drone-defense = Obrana proti dronom
    .facts =
        Iba Ukrajina, Fínsky záliv a Suwalský koridor
        Zastavte vlnu útočných dronov Geran skôr, než zasiahne mesto alebo jadrovú elektráreň
        Potom zbombardujte ich štartovacie miesto
kind-cap = Bojová hliadka
    .facts =
        Niekoľko minút bráňte letisko alebo miesto pred náletmi bitevných lietadiel
        Bez pozemného cieľa; strely vzduch-vzduch
kind-intercept = Prepad
    .facts =
        Zostreľte útočiace lietadlá skôr, než dosiahnu cieľ
        Bez pozemného cieľa; strely vzduch-vzduch
kind-cas = Priama letecká podpora
    .facts =
        Zničte skupinu tankov okolo miesta alebo kolónu na pochode
        Pre A-10, vrtuľníky a každé bitevné lietadlo
quick-patriot = Batéria Patriot
    .facts =
        Obsaď konzolu batérie Patriot
        Nepriateľské bitevné lietadlá útočia na letisko, ktoré chráni
quick-gepard = Gepard
    .facts =
        Obsaď protilietadlový kanón Gepard
        Vrtuľníky, lietadlá a útočné drony útočia na letisko, ktoré chráni
quick-drones = Veliteľské centrum dronov
    .facts =
        Riaď prieskumné, útočné a záchytné drony z frontu
        Nájdi a znič nepriateľské kanóny a protilietadlové rakety nablízku

## Protivníci

opponents-0 = Nováčikovia
    .facts =
        Neskúsené nepriateľské posádky
        Najľahšie nastavenie
opponents-1 = Štandardní
    .facts =
        Priemerné nepriateľské posádky
        Predvolené nastavenie
opponents-2 = Veteráni
    .facts =
        Skúsené nepriateľské posádky
        Viac lodí a hliadok
opponents-3 = Elita
    .facts =
        Najlepší nepriateľskí piloti a obsluhy SAM
        Najťažšie nastavenie
opponents-free = Voľný let
    .facts =
        Žiadne nepriateľské sily, len spojenecké lietadlá
        Trasa ponad náhodné miesta, alebo kamkoľvek chcete
section-air-defences = Protivzdušná obrana
air-defences-none = Žiadna
    .facts =
        Žiadne stanovištia SAM ani kanóny
        Hrozbou sú len nepriateľské stíhačky
air-defences-low = Slabá
    .facts =
        Asi polovica stanovíšť SAM, staršie typy
        Polovičný počet kanónov
air-defences-normal = Normálna
    .facts =
        Podľa situácie a protivníkov
        Predvolené nastavenie
air-defences-high = Silná
    .facts =
        Všetky stanovištia SAM obsadené, novšie typy
        Dvojnásobok kanónov
section-enemy-aircraft = Nepriateľské lietadlá
enemy-aircraft-none = Žiadna
    .facts =
        Žiadne nepriateľské stíhačky
        Cieľ vzdušnej misie aj tak letí
enemy-aircraft-low = Málo
    .facts =
        Polovičný počet hliadok
        Najviac dva poplachové štarty
enemy-aircraft-normal = Normálna
    .facts =
        Podľa situácie a protivníkov
        Predvolené nastavenie
enemy-aircraft-high = Veľa
    .facts =
        Druhá hliadka vedľa každej
        Poplachové štarty dvakrát častejšie
section-length = Dĺžka misie
length-short = Krátka
    .facts =
        Ciele blízko základní
        Krátke úseky, asi polovica zvyčajnej trasy
length-medium = Stredná
    .facts =
        Zvyčajné vzdialenosti
        Predvolené nastavenie
length-long = Dlhá
    .facts =
        Vzdialené základne a ciele
        Dlhé úseky, asi jedenapolnásobok zvyčajnej trasy
section-support = Podpora
support-none = Žiadna
    .facts =
        Letíte sami
support-wingman = Wingmani
    .facts =
        1 až 3 AI wingmani vo vašom type lietadla
        Plnia vaše rádiové rozkazy
support-sead = Balík SEAD
    .facts =
        F-16 štartujú pred vami
        HARMy na stanovištia SAM na vašej trase
support-both = Wingmani + SEAD
    .facts =
        AI wingmani a F-16 pred vami
        HARMy na stanovištia SAM na vašej trase
ff-title = Voľný let
ff-summary = Nikde žiadne nepriateľské sily: len spojenecké lietadlá a jednotky. Leťte, kam chcete.
ff-objective = Navrhovaná trasa: { $route }, potom späť na { $base }.

## Počasie

sky-random = Náhodné
    .facts =
        Vyžrebované podľa podnebia operačného priestoru
        Mení sa s každou novou misiou
        Oblaky bránia priamej viditeľnosti pre obe strany
sky-clear = Jasno
    .facts =
        Bez oblakov
        Viditeľnosť 40 km
        Klasická obloha z čias DOSu
sky-scattered = Malá oblačnosť
    .facts =
        Kupovité oblaky 20-45 %, základňa 2500-6000 ft
        Občas tenká vysoká vrstva altostratov
        Viditeľnosť 30 km
sky-broken = Polojasno
    .facts =
        Kupovité oblaky 45-70 %, základňa 2000-5000 ft
        Často vrstva stratocumulov nad nimi
        Viditeľnosť 25 km
sky-overcast = Zamračené
    .facts =
        Stratusy 80-100 %, základňa 1500-5000 ft
        Pod nimi niekoľko kúskov kupovitých oblakov
        Viditeľnosť 20 km
sky-storm = Búrka
    .facts =
        Veže cumulonimbov do 40000 ft
        Nízke stratusy a kupovité oblaky od 1000 ft
        Viditeľnosť 8 km
menu-random-cover = Náhodná oblačnosť
    .facts =
        Pokrytie hlavnej vrstvy oblakov sa vyžrebuje spolu s počasím
        Zrušte začiarknutie a nastavte si ho sami
        Hlavná vrstva: stratusy pri zamračenej oblohe a búrke, inak kupovité oblaky
menu-cover-slider =
    .facts =
        Podiel oblohy, ktorý hlavná vrstva pokrýva
        Pri jasnej oblohe bez účinku

## Mesiac

moon-date = Dátum misie
    .facts =
        Skutočný mesiac v deň briefingu
        Vyžaduje prepínač dennej doby (moderný)
moon-0 = Nov
    .facts =
        Bez mesačného svetla: čierna noc, iba svetlá a hviezdy
        Nepriateľskí piloti vás vidia na 2 km
moon-1 = Dorastajúci kosáčik
    .facts = Tenký mesiac na večernej oblohe, zapadá pred polnocou
moon-2 = Prvá štvrť
    .facts = Z polovice osvetlený, večer na oblohe, zapadá okolo polnoci
moon-3 = Dorastajúci mesiac
    .facts = Jasný, na oblohe od popoludnia až po polnoc
moon-4 = Spln
    .facts =
        Na oblohe celú noc, o polnoci vysoko
        Nepriateľskí piloti vás vidia na 4 km
moon-5 = Ubúdajúci mesiac
    .facts = Jasný, vychádza večer, na oblohe až do rána
moon-6 = Posledná štvrť
    .facts = Z polovice osvetlený, vychádza okolo polnoci
moon-7 = Ubúdajúci kosáčik
    .facts = Tenký mesiac vychádzajúci pred svitaním

## Lietadlá

aircraft-f117 =
    .facts =
        Neviditeľné útočné lietadlo
        Podzvukové, 7 g
        Ako skutočné: 2 priestory, bez kanóna
aircraft-f117retro =
    .facts =
        F-117A z klasickej hry
        Klasický kokpit, 4 priestory, kanón
        Strely vzduch-vzduch, väčší radarový odraz
aircraft-f16 =
    .facts =
        Viacúčelová stíhačka
        Trieda Mach 2, 9 g, rýchle klonenie
        Kokpit F-16 s RWR
aircraft-f22 =
    .facts =
        Stealth stíhačka pre vzdušnú prevahu
        Trieda Mach 2, supercruise, 9 g
        Vnútorné pumovnice, vektorovanie ťahu
aircraft-fa18e =
    .facts =
        Viacúčelová stíhačka, z lietadlových lodí
        Mach 1,6 – 7,5 g
        Sklenený kokpit, dotykový UFC
aircraft-ea18g =
    .facts =
        Elektronický útok, z lietadlových lodí
        Ruší nepriateľské rádiolokátory pre úder
        Dve sedadlá: pilot a dôstojník elektronického boja
aircraft-f14 =
    .facts =
        Palubný stíhač na obranu flotily, dvaja členovia posádky za sebou
        Mach 1,9, krídla s premennou geometriou, strely Phoenix
        Analógový kokpit, radarové obrazovky RIO
aircraft-f111 =
    .facts =
        Diaľkové úderné lietadlo pre malé výšky, dvojčlenná posádka vedľa seba
        Mach 2, meniteľná geometria krídel, radar na sledovanie terénu
        Kontajner Pave Tack, analógový kokpit s dvoma MFD
aircraft-f4e =
    .facts =
        Stíhací bombardér z éry Vietnamu, pilot a operátor zbraňových systémov
        Mach 2,2, kanón M61 pod prídou
        Sparrow v štyroch lôžkach pod trupom, Sidewinder
aircraft-f15e =
    .facts =
        Dvojúčelové úderné stíhacie lietadlo, pilot a operátor zbraňových systémov
        Mach 2,3, kanón M61, radar na sledovanie terénu
        Bomby v radoch na konformných nádržiach, kontajnery LANTIRN
aircraft-f35c =
    .facts =
        Palubná viacúčelová stealth stíhačka
        Mach 1,6, 7,5 g, panoramatický dotykový kokpit
        Vnútorné pumovnice, krídlové pylóny pre ťažké náklady
aircraft-rafale =
    .facts =
        Viacúčelová stíhačka s delta krídlom a kačicovými plochami
        Mach 1,8, 9 g, kanón 30 mm, sledovanie terénu
        Kokpit s dotykovými displejmi; strely MICA, bomby Hammer
aircraft-typhoon =
    .facts =
        Obratné stíhacie lietadlo s kačicovými plochami a delta krídlom
        Mach 2, 9 g, 27 mm kanón, nadzvukový let bez prídavného spaľovania
        Tlačidlá s maticovými displejmi; rakety Meteor a ASRAAM
aircraft-a6 =
    .facts =
        Palubné útočné lietadlo do každého počasia, dvaja členovia posádky vedľa seba
        Podzvukové, 6,5 g, bez prídavného spaľovania
        Analógový kokpit: VDI a radarové obrazovky
aircraft-tornado =
    .facts =
        Útočné lietadlo pre lety v malej výške
        Premenná geometria krídel sa mení s rýchlosťou
        Moderný kokpit, tri MFD
aircraft-a10 =
    .facts =
        Lietadlo na priamu leteckú podporu
        Pomalé a odolné, kanón 30 mm
        Kokpit A-10C, dve MFD
aircraft-av8b =
    .facts =
        Bitevné lietadlo V/STOL
        Vektorovanie ťahu: visenie, pristátie kdekoľvek
        Páka dýz: R / F, Shift pre dorazy
aircraft-uh60 =
    .facts =
        Univerzálny vrtuľník
        Vysadzuje vojakov: pristaňte pri cieli
        Cyklické riadenie a kolektív
aircraft-ah1z =
    .facts =
        Bojový vrtuľník
        Kanón vo veži, Hellfire, AIM-9
        Kanón a Hellfire sledujú gondolu
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Dvojmiestny bojový vrtuľník
        Kanón vo veži, Hellfire, Stinger
        Druhý hráč môže letieť ako strelec
aircraft-mh60r =
    .facts =
        Protiponorkový vrtuľník, z lietadlových lodí
        Sonarové bóje, ponorný sonar, MAD, Mk 54
        Druhý hráč môže byť operátorom senzorov

## Sekcie a skupiny

section-theater = Operačný priestor
section-era = Éra
era-native = Vlastná priestoru
    .facts =
        Každý operačný priestor tak, ako bol postavený, vo svojom roku
        Všetky lietadlá a výzbroj
era-vietnam = Éra Vietnamu (1960-1975)
    .facts =
        MiG-17, MiG-21 a SA-2
        F-4, A-6 a F-111: žiadne AMRAAM, HARM ani stealth
era-cold-war = Studená vojna (1976-1999)
    .facts =
        MiG-29, Flankery a SA-10
        Stealth, Tornado a F-16
era-modern = Súčasnosť (2000-2030)
    .facts =
        Su-35, S-400 a Pancire
        F-22, Super Hornet a NASAMS
era-any-aircraft = Akékoľvek lietadlo
    .facts =
        Lietať s lietadlami a výzbrojou akejkoľvek éry
        Nepriateľ a jeho protivzdušná obrana zostávajú v ére
section-opponents = Protivníci
section-situation = Situácia
section-mission = Misia
section-moon = Mesiac
section-start-time = Čas štartu
section-weather = Počasie
section-realism = Realizmus
section-tacview = Tacview
section-mission-summary = Súhrn misie
section-briefing = Briefing
group-mission = Misia
group-conditions = Podmienky
group-vehicle = Stroj
group-simulation = Simulácia

## Možnosti misie

menu-start-random = Náhodne
    .facts =
        Vyžrebuje sa pri každej novej misii ako v klasickom režime
        06:00-08:00 cez deň alebo 18:00-20:00 v noci
        Zrušte začiarknutie a zvoľte hodinu
menu-start-slider =
    .facts =
        Čas vzletu
        Noc od 18:00 do 06:00
        Zachová sa pri NOVEJ MISII
menu-crash-protection = Ochrana pred nárazom
    .facts =
        Pri zemi automaticky vyberie (podvozok zasunutý)
        Dotyk so zemou a zrážky nie sú smrteľné
        Vyp: do zeme sa dá vždy naraziť
menu-tacview-real-time = Telemetria v reálnom čase
    .facts =
        Posiela let do Tacview počas pilotovania
        V Tacview: Record > Real-Time Telemetry
        Adresa 127.0.0.1, port 42674 (--tacview-address)
switch-game = HRA
switch-real = REÁL
menu-damage = Poškodenie
    .facts =
        Poškodenie zbraňami
        Hra: klasické poškodenie; zásahy sa sčítavajú, ale lietadlo nikdy nezostrelia
        Realistické: zásah raketou môže lietadlo zničiť (katapultujte sa!), poškodí viac systémov a často spôsobí požiar, ktorý dohorí alebo lietadlo roztrhne
        Realistické: poškodené kormidlá vychýlia lietadlo z trimu alebo ho rozkmitajú
menu-guidance = Navádzanie
    .facts =
        Navádzanie rakiet
        Klasické: rakety letia priamo na cieľ
        Realistické: proporcionálna navigácia do bodu zrážky; motory dohoria a rakety sa kĺžu ďalej, s každou zákrutou strácajú rýchlosť (dym iba kým motor horí)
        Realistické: rakety SAM stúpajú oblúkom na vzdialené ciele; AIM-120 letí 3 s rovno (potiahnutím vyšplhajte pre oblúk)
menu-air-defence = Protivzdušná obrana
    .facts =
        Protivzdušná obrana v malej výške
        Klasické: iba pozície SAM a stíhačky
        Realistické: radarom naviedané kanóny ZSU-23-4 (ich radar vás vidí ako radar SAM) a batérie flaku S-60 strážia letiská a ciele; skupiny MANPADS v mestách strieľajú SA-14 na to, čo vidia
        Let v malej výške nad bránenými miestami je nebezpečný; bomby a kanóny ničia kanóny

## Hlavná obrazovka

menu-title = STEALTH MISSION 89
menu-subtitle = SYSTÉM PLÁNOVANIA MISIÍ
menu-single-mission = JEDNA MISIA
    .facts =
        Jedna misia v operačnom priestore podľa vášho výberu
        Zvoľte možnosti, naplánujte trasu a výzbroj
menu-career = KARIÉRA
    .facts =
        Záznamy pilota: hodnosť, vyznamenania, bojové lety
        Doba služby: 12 bojových letov v jednom operačnom priestore
        Čo zničíte, zostane zničené
menu-campaign = DYNAMICKÁ KAMPAŇ
    .facts =
        Dynamická kampaň v reálnom čase
        Dobite nepriateľské mestá a letiská
        Misie podľa aktuálnej situácie
menu-multiplayer = MULTIPLAYER
    .facts = Coop v dynamickej kampani
    .join = Pripojiť sa k serveru z verejného zoznamu
    .host = Pripojiť sa k serveru alebo založiť kampaň a lietať v nej
menu-reference = PREHĽAD
    .facts =
        Všetky lietadlá, vozidlá, lode a protivzdušná obrana oboch strán
        Otáčajte a približujte ich 3D modely
ref-helicopters = VRTUĽNÍKY
ref-vehicles = POZEMNÉ VOZIDLÁ
ref-ships = LODE
ref-missiles = RIADENÉ STRELY
ref-hint = Ťahaním otáčajte, kolieskom približujte
ref-view-external = VONKAJŠÍ POHĽAD
ref-view-front = POHĽAD Z PREDNÉHO SEDADLA
ref-view-back = POHĽAD ZO ZADNÉHO SEDADLA
ref-view-side = POHĽAD Z VEDĽAJŠIEHO SEDADLA
ref-fishing-boat = Ozbrojený rybársky čln
ref-trawler = Trawler
ref-submarine = Ponorka
menu-options = MOŽNOSTI
    .facts =
        Hra: štýl kokpitu, HUD a avioniky, automatický trim
        Grafika, hlasitosti, priradenie klávesov a joysticku
        Uložené pre ďalšie lety
    .short = Hra, grafika, zvuk a ovládanie
menu-download = STIAHNUŤ
    .facts =
        Desktopová hra pre Windows, Linux a macOS
        S VR a multiplayerom
        Steam Deck a Steam Frame: AppImage pre Linux
menu-discord = DISCORD
    .facts =
        Lietajte spolu, hláste chyby a zdieľajte misie
        Sledujte vývoj
menu-quit = UKONČIŤ
    .facts = Odísť na plochu
menu-quit-confirm = UKONČIŤ HRU?
    .text = Späť na plochu.
menu-version = VERZIA { $version }
menu-new-version = K DISPOZÍCII JE NOVÁ VERZIA { $version }
    .facts = Otvorí stránku na stiahnutie

## Obrazovka jednej misie

menu-career-sortie = BOJOVÝ LET KARIÉRY
menu-tour-sortie = { $pilot }  //  BOJOVÝ LET { $sortie } Z { $length }
menu-msn = SYSTÉM PLÁNOVANIA MISIÍ  //  MSN { $seed }
menu-no-targets = Pre túto dobu služby nezostali žiadne ciele
menu-plan-route = PLÁNOVAŤ TRASU
    .facts =
        Mapa operačného priestoru s nepriateľským radarom a dosahom SAM
        Pridávanie, presúvanie a odstraňovanie navigačných bodov
        Ciele a pristávacia základňa zostávajú pevné
menu-loadout = VÝZBROJ
    .facts =
        Zvoľte náklad na každom zbraňovom priestore alebo pylóne
        Začína sa so zbraňami z briefingu
menu-generating = GENERUJEM...
menu-back-records = Späť na záznamy pilotov
menu-back-main = Späť do hlavnej ponuky
menu-new-sortie = NOVÝ BOJOVÝ LET
menu-new-mission = NOVÁ MISIA
    .facts =
        Vyžrebuje iné ciele
        Zachová všetky možnosti a čas štartu
menu-load = NAČÍTAŤ
    .facts =
        Misie uložené za letu (ponuka: ULOŽIŤ MISIU)
        Pokračujte odtiaľ, kde boli uložené
menu-fly = LIETAŤ
    .facts = Vzlietnuť na misiu z briefingu
menu-lined-up = ŠTART NA DRÁHE
    .facts =
        Zapnuté: začnete na dráhe, pripravení na vzlet
        Vypnuté: začnete na odstavnej ploche a rolujete na dráhu; wingmani rolujú za vami
menu-cold-start = STUDENÝ ŠTART
    .facts =
        Zap.: na stojisku je všetko vypnuté: naštartujte motor, zapnite avioniku a vyrovnajte INS
        Vyp.: všetko zapnuté a zrovnané
menu-fly-vr = LIETAŤ VO VR
    .facts =
        Reštartuje hru v headsete VR
        Poletíte presne túto misiu
    .no-mission = Najprv vygenerujte misiu
    .no-runtime = Nie je aktívny žiadny runtime OpenXR (Monado, WiVRn, SteamVR)
menu-vr-failed = nepodarilo sa spustiť vo VR: { $error }

## Súhrn misie

summary-theater = OPERAČNÝ PRIESTOR
summary-situation = SITUÁCIA
summary-mission = MISIA
summary-opponents = PROTIVNÍCI
summary-time = ČAS
summary-weather = POČASIE
summary-fuel = PALIVO
summary-night = Noc
summary-day = Deň
summary-time-value = { $daytime }  odlet { $depart }
summary-weather-value = { $sky }  viditeľnosť { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Výzbroj: { $stores }
summary-intelligence = ROZPOZNÁVANIE
aircraft-rah66 =
    .facts =
        Stealth prieskumný vrtuľník
        Šachty: Hellfire alebo Stinger
        Ťažko viditeľný na radare, pomalý alebo vo visení
menu-ai-flight = Let AI
    .facts =
        Lietadlá AI
        Klasické: prúdové lietadlá AI lietajú ako po koľajniciach stálou rýchlosťou a ignorujú rakety vystrelené na ne
        Realistické: letový model ako tvoj (ťah, odpor, limity g): ostré zákruty a stúpanie ich stoja rýchlosť
        Realistické: bránia sa raketám, ktoré spozorujú: crank zo strany na stranu proti vzdialeným výstrelom, strmhlavý únik so svetlicami alebo plevami proti blízkym
menu-terrain = Terén
    .facts =
        Reliéf terénu
        Klasický: plochá zem pôvodnej hry (hory zostávajú)
        Realistický: zvlnené pahorkatiny a vyššie vysočiny; pozemné jednotky, stanovištia SAM aj piloti sa za nimi môžu ukryť
aircraft-oh58 =
    .facts =
        Ozbrojený prieskumný vrtuľník, hbitý
        Závesníky: Hellfire, Stinger alebo kontajnery 12,7 mm
        Zameriavač na stožiari, displej v prilbe
aircraft-ch47 =
    .facts =
        Nákladný vrtuľník s tandemovými rotormi
        Zavesuje náklady zásobovania a logistiky
        Žiadny reakčný moment: rotory sa rušia
aircraft-c5 =
    .facts =
        Štvormotorové strategické transportné lietadlo
        Vozí muníciu medzi leteckými základňami
        Ťažké: pomaly sa nakláňa aj dvíha nos
aircraft-ac130 =
    .facts =
        Bočne strieľajúce palebné lietadlo
        Kanóny 40 mm a 105 mm mierené kontajnerom
        Krúžte vľavo, aby kanóny dosiahli

menu-wind = Vietor
wind-random = Náhodný
    .facts =
        Podľa počasia: búrky fúkajú najsilnejšie
        Mení sa s každou novou misiou
wind-calm = Bezvetrie
    .facts =
        0-3 kt
        Pokojný vzduch, hladké more
wind-light = Slabý
    .facts =
        5-10 kt
        Malé vlny
wind-moderate = Mierny
    .facts =
        12-18 kt, v nárazoch až 25 kt
        Biele hrebene vĺn, lode sa mierne kolíšu
wind-strong = Silný
    .facts =
        20-30 kt, v nárazoch až 45 kt
        Turbulencia nízko nad zemou, rozbúrené more
wind-gale = Víchrica
    .facts =
        32-45 kt, v nárazoch až 65 kt
        Silná turbulencia, vysoké vlny, pohyblivé paluby lietadlových lodí
