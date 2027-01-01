# Meniul principal și ecranul misiunii simple (src/menu.rs).

## Teatre de operații (stealth_host::theater::THEATERS)

theater-libya = Libia (1986)
    .facts =
        Golful Sirtei și coasta libiană
        Epoca Operațiunii El Dorado Canyon
        Cer senin de deșert în majoritatea zilelor
theater-persian_gulf = Golful Persic (1984)
    .facts =
        Epoca Războiului Petrolierelor dintre Iran și Irak
        Deasupra apei și a deșertului de coastă
        Cel mai senin timp dintre toate teatrele
theater-north_cape = Capul Nord
    .facts =
        Norvegia arctică și Peninsula Kola
        Baza Flotei Nordului sovietice
        Nori joși frecvenți
theater-central_europe = Europa Centrală
    .facts =
        NATO contra Pactului de la Varșovia deasupra Germaniei
        Cer senin doar 15% din timp
theater-vietnam = Vietnam
    .facts =
        Regiunea Hanoi și Haiphong
        Junglă și relief muntos
        Furtuni în 30% din misiuni
theater-middle_east = Orientul Mijlociu
    .facts =
        Estul Mediteranei și Levantul
        Cer senin în cea mai mare parte
theater-desert_storm = Desert Storm
    .facts =
        Kuweit și Irak, 1991
        Adevăratul debut de luptă al lui F-117A
        Cer de deșert senin în cea mai mare parte
theater-cuba = Cuba
    .facts =
        Teatru insular în Caraibe
        Ținte maritime și terestre
        Tropical: furtuni în 15% din misiuni
theater-korea = Coreea
    .facts =
        Peninsula Coreeană la nord de DMZ
        Relief muntos
        Vreme schimbătoare, orice cer este posibil
theater-ukraine = Ucraina (2026)
    .facts =
        Estul Ucrainei, Crimeea și sudul Rusiei
        Linia frontului arde de la Harkov la Herson
        Câmpuri deschise, orașe în ruine pe front
theater-gulf_of_finland = Golful Finic (2027)
    .facts =
        Sudul Finlandei, Estonia și regiunea Sankt Petersburg
        Războiul izbucnește la granițele Finlandei și Estoniei
        Taiga, lacuri și o mare nordică cenușie
theater-suwalki = Coridorul Suwałki (2027)
    .facts =
        Kaliningrad, nord-estul Poloniei, Lituania și vestul Belarusului
        Clești rusești se închid asupra coridorului Suwałki
        Lacuri, păduri și terenuri agricole

## Situații (reguli de angajare)

roe-0 = Războiul Rece
    .facts =
        Operațiune secretă în timp de pace
        Contează mai ales să rămâneți nedetectat
        Mai puține aeronave inamice în patrulare
        Regulile de angajare exacte sunt în briefing
roe-1 = Război limitat
    .facts =
        Conflict regional cu schimb de focuri
        Apărarea antiaeriană inamică este în alertă
        Mai multe aeronave inamice decât în Războiul Rece
roe-2 = Război convențional
    .facts =
        Război la scară largă
        Toate forțele inamice sunt active
        Mai multe aeronave inamice decât în Războiul Rece

## Tipuri de misiune

kind-strike = Lovitură
    .facts =
        Distrugeți, fotografiați sau atingeți o țintă terestră
        Obiectiv principal și secundar
        Armament aer-sol
kind-air = Aer-aer
    .facts =
        Interceptați o aeronavă inamică
        Avioane de transport, bombardiere sau patrule de vânătoare
        Armament cu rachete aer-aer
kind-strike-training = Antrenament de lovitură
    .facts =
        Misiune de lovitură de antrenament
        Învățați armele și navigația
kind-air-training = Antrenament aer-aer
    .facts =
        Misiune aer-aer de antrenament
        Învățați interceptările și rachetele
kind-drone-defense = Apărare antidronă
    .facts =
        Doar Ucraina, Golful Finic și coridorul Suwałki
        Opriți un val de drone de atac Geran înainte să lovească un oraș sau o centrală nucleară
        Apoi bombardați baza lor de lansare
kind-cap = Patrulă aeriană de luptă
    .facts =
        Apărați câteva minute un aerodrom sau un loc de avioanele de atac
        Fără țintă la sol; rachete aer-aer
kind-intercept = Interceptare
    .facts =
        Doborâți avioanele de atac înainte să ajungă la țintă
        Fără țintă la sol; rachete aer-aer
kind-cas = Sprijin aerian apropiat
    .facts =
        Distrugeți un grup de tancuri din jurul unui loc sau o coloană în mișcare
        Pentru A-10, elicoptere și orice avion de atac
quick-patriot = Baterie Patriot
    .facts =
        Preia consola unei baterii Patriot
        Avioane de atac inamice vin asupra aerodromului pe care îl apără
quick-gepard = Gepard
    .facts =
        Preia un tun antiaerian Gepard
        Elicoptere, avioane și drone de atac vin asupra aerodromului pe care îl apără
quick-drones = Centru de comandă drone
    .facts =
        Pilotează drone de recunoaștere, atac și interceptare de pe front
        Găsește și distruge tunurile și rachetele sol-aer inamice din apropiere

## Adversari

opponents-0 = Novici
    .facts =
        Echipaje inamice fără experiență
        Cea mai ușoară setare
opponents-1 = Obișnuiți
    .facts =
        Echipaje inamice medii
        Setarea implicită
opponents-2 = Veterani
    .facts =
        Echipaje inamice pricepute
        Mai multe nave și patrule
opponents-3 = Elită
    .facts =
        Cei mai buni piloți inamici și echipaje SAM
        Cea mai grea setare
opponents-free = Zbor liber
    .facts =
        Fără forțe inamice, doar avioane prietene
        Zburați un traseu peste locuri aleatorii sau oriunde doriți
section-air-defences = Apărare antiaeriană
air-defences-none = Deloc
    .facts =
        Fără situri SAM sau tunuri
        Doar avioanele de vânătoare inamice sunt o amenințare
air-defences-low = Slabă
    .facts =
        Cam jumătate din siturile SAM, tipuri mai vechi
        Jumătate din tunuri
air-defences-normal = Normală
    .facts =
        După situație și adversari
        Setarea implicită
air-defences-high = Puternică
    .facts =
        Toate siturile SAM active, tipuri mai noi
        De două ori mai multe tunuri
section-enemy-aircraft = Avioane inamice
enemy-aircraft-none = Deloc
    .facts =
        Fără avioane de vânătoare inamice
        Ținta unei misiuni aeriene zboară totuși
enemy-aircraft-low = Puține
    .facts =
        Jumătate din patrule
        Cel mult două decolări de alarmă
enemy-aircraft-normal = Normală
    .facts =
        După situație și adversari
        Setarea implicită
enemy-aircraft-high = Multe
    .facts =
        O a doua patrulă lângă fiecare
        Decolări de alarmă de două ori mai dese
section-length = Durata misiunii
length-short = Scurtă
    .facts =
        Ținte aproape de baze
        Segmente scurte, cam jumătate din ruta obișnuită
length-medium = Medie
    .facts =
        Distanțele obișnuite
        Setare standard
length-long = Lungă
    .facts =
        Baze și ținte îndepărtate
        Segmente lungi, cam o dată și jumătate ruta obișnuită
section-support = Sprijin
support-none = Deloc
    .facts =
        Zbori singur
support-wingman = Coechipieri
    .facts =
        1 până la 3 coechipieri IA pe tipul tău de avion
        Execută ordinele tale radio
support-sead = Pachet SEAD
    .facts =
        F-16 decolează înaintea ta
        HARM asupra siturilor SAM de pe ruta ta
support-both = Coechipieri + SEAD
    .facts =
        Coechipieri IA, și F-16 înaintea ta
        HARM asupra siturilor SAM de pe ruta ta
ff-title = Zbor liber
ff-summary = Nicăieri forțe inamice: doar avioane și unități prietene. Zburați oriunde doriți.
ff-objective = Traseu sugerat: { $route }, apoi înapoi la { $base }.

## Vremea

sky-random = Aleatoriu
    .facts =
        Stabilită după clima teatrului de operații
        Se schimbă la fiecare misiune nouă
        Norii blochează linia de vedere pentru ambele părți
sky-clear = Senin
    .facts =
        Fără nori
        Vizibilitate 40 km
        Cerul clasic din epoca DOS
sky-scattered = Nori răzleți
    .facts =
        Cumulus 20-45%, baza la 2500-6000 ft
        Uneori un altostratus subțire sus
        Vizibilitate 30 km
sky-broken = Nori fragmentați
    .facts =
        Cumulus 45-70%, baza la 2000-5000 ft
        Adesea un strat de stratocumulus deasupra
        Vizibilitate 25 km
sky-overcast = Înnorat complet
    .facts =
        Stratus 80-100%, baza la 1500-5000 ft
        Câteva fragmente de cumulus dedesubt
        Vizibilitate 20 km
sky-storm = Furtună
    .facts =
        Turnuri de cumulonimbus până la 40000 ft
        Stratus jos și cumulus de la 1000 ft
        Vizibilitate 8 km
menu-random-cover = Acoperire aleatorie
    .facts =
        Acoperirea stratului principal de nori este stabilită odată cu vremea
        Debifați pentru a o alege singur
        Stratul principal: stratus pentru cer înnorat și furtună, altfel cumulus
menu-cover-slider =
    .facts =
        Partea de cer acoperită de stratul principal
        Fără efect pe cer senin

## Luna

moon-date = Data misiunii
    .facts =
        Luna reală din data briefing-ului
        Necesită comutatorul ora zilei (modern)
moon-0 = Lună nouă
    .facts =
        Fără lumina lunii: noapte neagră, doar lumini și stele
        Piloții inamici vă văd de la 2 km
moon-1 = Semilună crescătoare
    .facts = O lună subțire pe cerul serii, apune înainte de miezul nopții
moon-2 = Primul pătrar
    .facts = Pe jumătate luminată, sus seara, apune în jurul miezului nopții
moon-3 = Lună giboasă crescătoare
    .facts = Strălucitoare, sus din după-amiază până după miezul nopții
moon-4 = Lună plină
    .facts =
        Sus toată noaptea, la zenit la miezul nopții
        Piloții inamici vă văd de la 4 km
moon-5 = Lună giboasă descrescătoare
    .facts = Strălucitoare, răsare seara, sus până dimineața
moon-6 = Ultimul pătrar
    .facts = Pe jumătate luminată, răsare în jurul miezului nopții
moon-7 = Semilună descrescătoare
    .facts = O lună subțire care răsare înainte de zori

## Aeronave

aircraft-f117 =
    .facts =
        Aeronavă de atac stealth
        Subsonică, 7 g
        Ca cel real: 2 compartimente, fără tun
aircraft-f117retro =
    .facts =
        F-117A din jocul clasic
        Cockpit clasic, 4 compartimente, tun
        Rachete aer-aer, amprentă radar mai mare
aircraft-f16 =
    .facts =
        Avion de vânătoare multirol
        Clasa Mach 2, 9 g, ruliu rapid
        Cockpit F-16 cu RWR
aircraft-f22 =
    .facts =
        Avion de vânătoare stealth de superioritate aeriană
        Clasa Mach 2, supercroazieră, 9 g
        Compartimente interne de armament, vectorizarea tracțiunii
aircraft-fa18e =
    .facts =
        Avion de vânătoare multirol, de pe portavioane
        Mach 1,6 – 7,5 g
        Cockpit digital, UFC cu ecran tactil
aircraft-ea18g =
    .facts =
        Atac electronic, de pe portavioane
        Bruiază radarele inamice pentru lovitură
        Două locuri: pilot și ofițer de război electronic
aircraft-f14 =
    .facts =
        Avion de vânătoare îmbarcat pentru apărarea flotei, doi membri ai echipajului în tandem
        Mach 1,9, aripi cu geometrie variabilă, rachete Phoenix
        Carlingă analogică, ecranele radar ale RIO
aircraft-f111 =
    .facts =
        Avion de atac cu rază lungă la joasă înălțime, doi oameni alături
        Mach 2, aripi cu geometrie variabilă, radar de urmărire a terenului
        Container Pave Tack, carlingă analogică cu două MFD-uri
aircraft-f4e =
    .facts =
        Avion de vânătoare-bombardament din epoca Vietnamului, pilot și ofițer de sisteme de armament
        Mach 2,2, tun M61 sub bot
        Sparrow în patru locașuri sub fuzelaj, Sidewinder
aircraft-f15e =
    .facts =
        Avion de vânătoare-bombardament cu rol dublu, pilot și ofițer de sisteme de armament
        Mach 2,3, tun M61, radar de urmărire a terenului
        Bombe în rânduri pe rezervoarele conformale, containere LANTIRN
aircraft-f35c =
    .facts =
        Avion de vânătoare multirol stealth îmbarcat
        Mach 1,6, 7,5 g, cockpit panoramic cu ecran tactil
        Compartimente interne de armament, piloni sub aripi pentru încărcături grele
aircraft-rafale =
    .facts =
        Avion de luptă multirol cu aripă delta și canarduri
        Mach 1,8, 9 g, tun de 30 mm, urmărirea terenului
        Cabină cu ecrane tactile; rachete MICA, bombe Hammer
aircraft-typhoon =
    .facts =
        Avion de vânătoare agil cu aripă delta și canarduri
        Mach 2, 9 g, tun de 27 mm, zbor supersonic fără postcombustie
        Taste cu afișaje matriceale; rachete Meteor și ASRAAM
aircraft-a6 =
    .facts =
        Aeronavă de atac ambarcată pentru orice vreme, doi membri de echipaj alături
        Subsonică, 6,5 g, fără postcombustie
        Cockpit analogic: VDI și ecrane radar
aircraft-tornado =
    .facts =
        Aeronavă de lovitură la joasă înălțime
        Aripile cu geometrie variabilă se deschid odată cu viteza
        Cockpit modern, trei MFD-uri
aircraft-a10 =
    .facts =
        Aeronavă de sprijin aerian apropiat
        Lentă și robustă, tun de 30 mm
        Cockpit A-10C, două MFD-uri
aircraft-av8b =
    .facts =
        Avion de atac V/STOL
        Tracțiune vectorială: zbor staționar, aterizează oriunde
        Maneta ajutajelor: R / F, Shift pentru opritoare
aircraft-uh60 =
    .facts =
        Elicopter utilitar
        Debarcă trupe: aterizați lângă țintă
        Ciclic și colectiv
aircraft-ah1z =
    .facts =
        Elicopter de atac
        Tun în turelă, Hellfire, AIM-9
        Tunul și Hellfire urmăresc nacela
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Elicopter de atac biloc
        Tun în turelă, Hellfire, Stinger
        Un al doilea jucător poate zbura ca trăgător
aircraft-mh60r =
    .facts =
        Elicopter antisubmarin, de pe portavioane
        Balize sonar, sonar coborât, MAD, Mk 54
        Un al doilea jucător poate fi operatorul de senzori

## Secțiuni și grupuri

section-theater = Teatru de operații
section-era = Epocă
era-native = A teatrului
    .facts =
        Fiecare teatru așa cum a fost construit, în anul său
        Toate avioanele și armamentul
era-vietnam = Epoca Vietnamului (1960-1975)
    .facts =
        MiG-17, MiG-21 și SA-2
        F-4, A-6 și F-111: fără AMRAAM, HARM sau stealth
era-cold-war = Războiul Rece (1976-1999)
    .facts =
        MiG-29, Flanker și SA-10
        Stealth, Tornado și F-16
era-modern = Epoca modernă (2000-2030)
    .facts =
        Su-35, S-400 și Panțir
        F-22, Super Hornet și NASAMS
era-any-aircraft = Orice avion
    .facts =
        Zburați avioane și armament din orice epocă
        Inamicul și apărarea sa antiaeriană rămân în epocă
section-opponents = Adversari
section-situation = Situație
section-mission = Misiune
section-moon = Luna
section-start-time = Ora de start
section-weather = Vremea
section-realism = Realism
section-tacview = Tacview
section-mission-summary = Rezumatul misiunii
section-briefing = Briefing
group-mission = Misiune
group-conditions = Condiții
group-vehicle = Aeronavă
group-simulation = Simulare

## Opțiunile misiunii

menu-start-random = Aleatorie
    .facts =
        Stabilită la fiecare misiune nouă, ca în modul clasic
        06:00-08:00 ziua sau 18:00-20:00 noaptea
        Debifați pentru a alege ora
menu-start-slider =
    .facts =
        Ora decolării
        Noapte de la 18:00 la 06:00
        Păstrată de MISIUNE NOUĂ
menu-crash-protection = Protecție la impact
    .facts =
        Redresează automat aproape de sol (tren retras)
        Contactul cu solul și coliziunile nu sunt fatale
        Oprită: solul poate fi mereu lovit
menu-tacview-real-time = Telemetrie în timp real
    .facts =
        Trimite zborul către Tacview cât timp zburați
        În Tacview: Record > Real-Time Telemetry
        Adresa 127.0.0.1, portul 42674 (--tacview-address)
switch-game = JOC
switch-real = REAL
menu-damage = Avarii
    .facts =
        Avariile provocate de arme
        Joc: avarii clasice; loviturile se adună, dar nu doboară niciodată aeronava
        Realist: o lovitură de rachetă poate distruge aeronava (catapultați!), avariază mai multe sisteme și deseori provoacă un incendiu, care se stinge sau face aeronava să explodeze
        Realist: suprafețele de comandă avariate dereglează trimul sau fac aeronava să oscileze
menu-guidance = Ghidare
    .facts =
        Ghidarea rachetelor
        Clasic: rachetele zboară drept spre țintă
        Realist: navigație proporțională spre punctul de coliziune; motoarele se sting, iar rachetele planează mai departe, pierzând viteză la fiecare viraj (fum doar cât arde motorul)
        Realist: SAM-urile urcă în arc împotriva țintelor îndepărtate; AIM-120 zboară drept 3 s (trageți de manșă pentru a o lansa în arc)
menu-air-defence = Apărare antiaeriană
    .facts =
        Apărarea antiaeriană la joasă înălțime
        Clasic: doar siturile SAM și avioanele de vânătoare
        Realist: tunuri ZSU-23-4 conduse prin radar (radarul lor vă vede ca pe cel al unui SAM) și baterii de artilerie antiaeriană S-60 păzesc aerodromurile și obiectivele; echipe MANPADS din orașe trag cu SA-14 în ce văd
        Zborul la joasă înălțime deasupra locurilor apărate devine periculos; bombele și tunul distrug piesele

## Ecranul principal

menu-title = STEALTH MISSION 89
menu-subtitle = SISTEM DE PLANIFICARE A MISIUNII
menu-single-mission = MISIUNE SIMPLĂ
    .facts =
        O misiune în teatrul de operații ales
        Alegeți opțiunile, planificați ruta și armamentul
menu-career = CARIERĂ
    .facts =
        Dosarele piloților: grad, decorații, zboruri
        Perioadă de serviciu: 12 zboruri într-un teatru de operații
        Ce distrugeți rămâne distrus
menu-campaign = CAMPANIE DINAMICĂ
    .facts =
        Campanie dinamică în timp real
        Cuceriți orașele și aerodromurile inamicului
        Misiuni generate din situația curentă
menu-multiplayer = MULTIPLAYER
    .facts = Cooperare în campania dinamică
    .join = Alăturați-vă unui server din lista publică
    .host = Alăturați-vă unui server sau găzduiți o campanie și zburați în ea
menu-reference = REFERINȚĂ
    .facts =
        Toate aeronavele, vehiculele, navele și apărarea antiaeriană ale ambelor tabere
        Rotește și mărește modelele lor 3D
ref-helicopters = ELICOPTERE
ref-vehicles = VEHICULE TERESTRE
ref-ships = NAVE
ref-missiles = RACHETE
ref-hint = Trage pentru a roti, derulează pentru a mări
ref-view-external = VEDERE EXTERIOARĂ
ref-view-front = VEDERE DIN SCAUNUL DIN FAȚĂ
ref-view-back = VEDERE DIN SCAUNUL DIN SPATE
ref-view-side = VEDERE DIN SCAUNUL ALĂTURAT
ref-fishing-boat = Barcă de pescuit înarmată
ref-trawler = Trauler
ref-submarine = Submarin
menu-options = OPȚIUNI
    .facts =
        Joc: stilul cockpitului, al HUD-ului și al avionicii, trim automat
        Grafică, volume sonore, taste și joystick
        Salvate pentru zborurile următoare
    .short = Joc, grafică, sunet și comenzi
menu-download = DESCARCĂ
    .facts =
        Jocul pentru desktop, pentru Windows, Linux și macOS
        Cu VR și multiplayer
        Steam Deck și Steam Frame: AppImage pentru Linux
menu-discord = DISCORD
    .facts =
        Zburați împreună, raportați erori și împărtășiți misiuni
        Urmăriți dezvoltarea
menu-quit = IEȘIRE
    .facts = Ieșire pe desktop
menu-quit-confirm = IEȘI DIN JOC?
    .text = Înapoi la desktop.
menu-version = VERSIUNEA { $version }
menu-new-version = VERSIUNE NOUĂ { $version } DISPONIBILĂ
    .facts = Deschide pagina de descărcare

## Ecranul misiunii simple

menu-career-sortie = ZBOR DE CARIERĂ
menu-tour-sortie = { $pilot }  //  ZBORUL { $sortie } DIN { $length }
menu-msn = SISTEM DE PLANIFICARE A MISIUNII  //  MSN { $seed }
menu-no-targets = Nu a mai rămas nicio țintă în picioare pentru această perioadă de serviciu
menu-plan-route = PLANIFICĂ RUTA
    .facts =
        Harta teatrului de operații cu acoperirea radarelor și a SAM-urilor inamice
        Adăugați, mutați și ștergeți puncte de navigație
        Țintele și baza de aterizare rămân fixe
menu-loadout = ARMAMENT
    .facts =
        Alegeți încărcăturile de pe fiecare compartiment sau pilon
        Pornește cu armele din briefing
menu-generating = SE GENEREAZĂ...
menu-back-records = Înapoi la dosarele piloților
menu-back-main = Înapoi la meniul principal
menu-new-sortie = ZBOR NOU
menu-new-mission = MISIUNE NOUĂ
    .facts =
        Generează alte obiective
        Păstrează toate opțiunile și ora de start
menu-load = ÎNCARCĂ
    .facts =
        Misiuni salvate în zbor (meniu: SALVEAZĂ MISIUNEA)
        Continuați zborul de unde au fost salvate
menu-fly = ZBOARĂ
    .facts = Decolați în misiunea din briefing
menu-lined-up = START PE PISTĂ
    .facts =
        Pornit: începi pe pistă, gata de decolare
        Oprit: începi pe platformă și rulezi până la pistă; coechipierii rulează în urma ta
menu-cold-start = PORNIRE LA RECE
    .facts =
        Pornit: pe platformă totul este oprit: porniți motorul, alimentați avionica și aliniați INS-ul
        Inactiv: totul pornit și aliniat
menu-fly-vr = ZBOARĂ ÎN VR
    .facts =
        Repornește jocul în casca VR
        Zboară exact această misiune
    .no-mission = Generați mai întâi o misiune
    .no-runtime = Niciun runtime OpenXR (Monado, WiVRn, SteamVR) nu este activ
menu-vr-failed = pornirea în VR a eșuat: { $error }

## Rezumatul misiunii

summary-theater = TEATRU DE OPERAȚII
summary-situation = SITUAȚIE
summary-mission = MISIUNE
summary-opponents = ADVERSARI
summary-time = ORA
summary-weather = VREMEA
summary-fuel = COMBUSTIBIL
summary-night = Noapte
summary-day = Zi
summary-time-value = { $daytime }  decolare { $depart }
summary-weather-value = { $sky }  vizib. { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Armament: { $stores }
summary-intelligence = INFORMAȚII
aircraft-rah66 =
    .facts =
        Elicopter de recunoaștere stealth
        Compartimente: Hellfire sau Stinger
        Greu de văzut pe radar, lent sau în staționare
menu-ai-flight = Zborul IA
    .facts =
        Avioanele IA
        Clasic: avioanele IA zboară ca pe șine cu viteză fixă și ignoră rachetele trase asupra lor
        Realist: un model de zbor ca al tău (tracțiune, rezistență, limite g): virajele strânse și urcările le costă viteză
        Realist: se apără de rachetele pe care le observă: crank dintr-o parte în alta împotriva tirurilor de departe, picaj cu ținte false termice sau chaff împotriva celor apropiate
menu-terrain = Teren
    .facts =
        Relieful terenului
        Clasic: solul plat al jocului original (munții rămân)
        Realist: dealuri ondulate și podișuri mai înalte; unitățile terestre, amplasamentele SAM și piloții se pot ascunde în spatele lor
aircraft-oh58 =
    .facts =
        Elicopter de recunoaștere înarmat, agil
        Piloni: Hellfire, Stinger sau containere de 12,7 mm
        Vizor pe catarg, afișaj pe cască
aircraft-ch47 =
    .facts =
        Elicopter de marfă cu rotoare tandem
        Atârnă încărcături de aprovizionare și logistică
        Fără cuplu de compensat: rotoarele se anulează
aircraft-c5 =
    .facts =
        Avion de transport strategic cvadrimotor
        Transportă muniție între bazele aeriene
        Greu: lent la ruliu și la rotire
aircraft-ac130 =
    .facts =
        Avion de foc cu tragere laterală
        Tunuri de 40 mm și 105 mm ochite cu containerul
        Orbitați spre stânga ca tunurile să bată ținta

menu-wind = Vânt
wind-random = Aleator
    .facts =
        După vreme: furtunile bat cel mai tare
        Se schimbă la fiecare misiune nouă
wind-calm = Calm
    .facts =
        0-3 kt
        Aer liniștit, mare ca oglinda
wind-light = Slab
    .facts =
        5-10 kt
        Valuri mici
wind-moderate = Moderat
    .facts =
        12-18 kt, rafale până la 25 kt
        Creste albe, navele se clatină puțin
wind-strong = Puternic
    .facts =
        20-30 kt, rafale până la 45 kt
        Turbulență la joasă altitudine, mare agitată
wind-gale = Furtună
    .facts =
        32-45 kt, rafale până la 65 kt
        Turbulență severă, mare montată, punți de portavion în mișcare
