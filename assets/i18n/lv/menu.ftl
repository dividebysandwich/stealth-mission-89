# Galvenā izvēlne un vienas misijas ekrāns (src/menu.rs).

## Teātri (stealth_host::theater::THEATERS)

theater-libya = Lībija (1986)
    .facts =
        Sidras līcis un Lībijas krasts
        Operācijas El Dorado Canyon laiks
        Lielāko daļu dienu skaidras tuksneša debesis
theater-persian_gulf = Persijas līcis (1984)
    .facts =
        Irānas un Irākas tankkuģu kara laiks
        Virs jūras un piekrastes tuksneša
        Visskaidrākie laikapstākļi no visiem teātriem
theater-north_cape = Ziemeļkaps
    .facts =
        Arktiskā Norvēģija un Kolas pussala
        Padomju Ziemeļu flotes mājvieta
        Bieži zema mākoņu kārta
theater-central_europe = Centrāleiropa
    .facts =
        NATO pret Varšavas paktu virs Vācijas
        Skaidras debesis tikai 15% laika
theater-vietnam = Vjetnama
    .facts =
        Hanojas un Haifonas apgabals
        Džungļi un kalnains reljefs
        Pērkona negaiss 30% misiju
theater-middle_east = Tuvie Austrumi
    .facts =
        Austrumu Vidusjūra un Levants
        Pārsvarā skaidras debesis
theater-desert_storm = Tuksneša vētra
    .facts =
        Kuveita un Irāka, 1991
        F-117A īstais kaujas debijas brīdis
        Pārsvarā skaidras tuksneša debesis
theater-cuba = Kuba
    .facts =
        Karību jūras salas teātris
        Jūras un sauszemes mērķi
        Tropi: negaiss 15% misiju
theater-korea = Koreja
    .facts =
        Korejas pussala uz ziemeļiem no DMZ
        Kalnains reljefs
        Mainīgi laikapstākļi, iespējamas jebkuras debesis
theater-ukraine = Ukraina (2026)
    .facts =
        Ukrainas austrumi, Krima un Krievijas dienvidi
        Frontes līnija deg no Harkivas līdz Hersonai
        Atklāti lauki, frontē sagrautas pilsētas
theater-gulf_of_finland = Somu līcis (2027)
    .facts =
        Dienvidsomija, Igaunija un Sanktpēterburgas apgabals
        Pie Somijas un Igaunijas robežas izceļas karš
        Skuju meži, ezeri un pelēka ziemeļu jūra
theater-suwalki = Suvalku koridors (2027)
    .facts =
        Kaļiņingrada, Polijas ziemeļaustrumi, Lietuva un Baltkrievijas rietumi
        Krievijas knaibles noslēdzas ap Suvalku koridoru
        Ezeri, meži un aramzeme

## Situācijas (iesaistīšanās noteikumi)

roe-0 = Aukstais karš
    .facts =
        Slepena operācija miera laikā
        Svarīgākais ir palikt nepamanītam
        Mazāk ienaidnieka lidmašīnu patruļā
        Precīzi iesaistīšanās noteikumi ir brīfingā
roe-1 = Ierobežots karš
    .facts =
        Reģionāls bruņots konflikts
        Ienaidnieka pretgaisa aizsardzība ir modrībā
        Vairāk ienaidnieka lidmašīnu nekā aukstajā karā
roe-2 = Konvencionāls karš
    .facts =
        Pilna mēroga karš
        Visi ienaidnieka spēki ir aktīvi
        Vairāk ienaidnieka lidmašīnu nekā aukstajā karā

## Misiju veidi

kind-strike = Trieciens
    .facts =
        Iznīcināt, nofotografēt vai sasniegt zemes mērķi
        Galvenais un sekundārais mērķis
        Gaiss-zeme bruņojums
kind-air = Gaiss-gaiss
    .facts =
        Pārtvert ienaidnieka lidmašīnu
        Transporta lidmašīnas, bumbvedēji vai iznīcinātāju patruļas
        Gaiss-gaiss raķešu bruņojums
kind-strike-training = Trieciena treniņš
    .facts =
        Treniņa trieciena misija
        Apgūt ieroču lietošanu un navigāciju
kind-air-training = Gaisa treniņš
    .facts =
        Treniņa gaiss-gaiss misija
        Apgūt pārtveršanu un raķetes
kind-drone-defense = Aizsardzība pret droniem
    .facts =
        Tikai Ukraina, Somu līcis un Suvalku koridors
        Apturēt Geran triecienu dronu vilni, pirms tas trāpa pilsētai vai atomelektrostacijai
        Pēc tam sabombardēt to palaišanas vietu
kind-cap = Kaujas gaisa patruļa
    .facts =
        Dažas minūtes aizsargājiet lidlauku vai vietu pret triecienlidmašīnām
        Bez zemes mērķa; raķetes gaiss-gaiss
kind-intercept = Pārtveršana
    .facts =
        Notrieciet triecienlidmašīnas, pirms tās sasniedz mērķi
        Bez zemes mērķa; raķetes gaiss-gaiss
kind-cas = Tiešais gaisa atbalsts
    .facts =
        Iznīciniet tanku grupu ap kādu vietu vai kolonnu kustībā
        A-10, helikopteriem un jebkurai triecienlidmašīnai
quick-patriot = Patriot baterija
    .facts =
        Ieņem Patriot baterijas pulti
        Ienaidnieka uzbrukuma lidmašīnas uzbrūk lidlaukam, ko tā sargā
quick-gepard = Gepard
    .facts =
        Ieņem Gepard pretgaisa lielgabalu
        Helikopteri, lidmašīnas un uzbrukuma droni uzbrūk lidlaukam, ko tas sargā
quick-drones = Dronu komandcentrs
    .facts =
        Vadi izlūkošanas, uzbrukuma un pārtvērēju dronus no frontes
        Atrodi un iznīcini tuvumā esošos ienaidnieka lielgabalus un ZRK

## Pretinieki

opponents-0 = Zaļie
    .facts =
        Nepieredzējušas ienaidnieka apkalpes
        Vieglākais līmenis
opponents-1 = Parastie
    .facts =
        Vidējas ienaidnieka apkalpes
        Noklusējuma līmenis
opponents-2 = Veterāni
    .facts =
        Pieredzējušas ienaidnieka apkalpes
        Vairāk kuģu un patruļu
opponents-3 = Elite
    .facts =
        Labākie ienaidnieka piloti un SAM apkalpes
        Grūtākais līmenis
opponents-free = Brīvais lidojums
    .facts =
        Nav ienaidnieka spēku, tikai savējo lidmašīnas
        Lidojiet maršrutu pāri nejaušām vietām vai kur vēlaties
section-air-defences = Pretgaisa aizsardzība
air-defences-none = Nav
    .facts =
        Nav ne SAM pozīciju, ne lielgabalu
        Bīstami ir tikai ienaidnieka iznīcinātāji
air-defences-low = Vāja
    .facts =
        Apmēram puse SAM pozīciju, vecāki tipi
        Uz pusi mazāk lielgabalu
air-defences-normal = Parasta
    .facts =
        Atbilstoši situācijai un pretiniekiem
        Noklusējuma līmenis
air-defences-high = Spēcīga
    .facts =
        Visas SAM pozīcijas darbojas, jaunāki tipi
        Divreiz vairāk lielgabalu
section-enemy-aircraft = Ienaidnieka lidmašīnas
enemy-aircraft-none = Nav
    .facts =
        Nav ienaidnieka iznīcinātāju
        Gaisa uzdevuma mērķis tik un tā lido
enemy-aircraft-low = Maz
    .facts =
        Uz pusi mazāk patruļu
        Ne vairāk kā divas trauksmes pacelšanās
enemy-aircraft-normal = Parasta
    .facts =
        Atbilstoši situācijai un pretiniekiem
        Noklusējuma līmenis
enemy-aircraft-high = Daudz
    .facts =
        Otra patruļa blakus katrai
        Trauksmes pacelšanās divreiz biežāk
section-length = Misijas garums
length-short = Īsa
    .facts =
        Mērķi tuvu bāzēm
        Īsi posmi, apmēram puse no parastā maršruta
length-medium = Vidēja
    .facts =
        Parastie attālumi
        Standarta iestatījums
length-long = Gara
    .facts =
        Tālas bāzes un mērķi
        Gari posmi, apmēram pusotru reizi garāks maršruts
section-support = Atbalsts
support-none = Nav
    .facts =
        Jūs lidojat vieni
support-wingman = Pārinieki
    .facts =
        1 līdz 3 MI pārinieki jūsu lidmašīnas tipā
        Izpilda jūsu radio pavēles
support-sead = SEAD grupa
    .facts =
        F-16 paceļas pirms jums
        HARM pret SAM pozīcijām jūsu maršrutā
support-both = Pārinieki + SEAD
    .facts =
        MI pārinieki un F-16 jums priekšā
        HARM pret SAM pozīcijām jūsu maršrutā
ff-title = Brīvais lidojums
ff-summary = Nekur nav ienaidnieka spēku: tikai savējo lidmašīnas un vienības. Lidojiet, kur vēlaties.
ff-objective = Ieteiktais maršruts: { $route }, tad atpakaļ uz { $base }.

## Laikapstākļi

sky-random = Nejauši
    .facts =
        Izvēlēti pēc teātra klimata
        Mainās ar katru jaunu misiju
        Mākoņi aizsedz redzamību abām pusēm
sky-clear = Skaidrs
    .facts =
        Bez mākoņiem
        Redzamība 40 km
        Klasiskās DOS laikmeta debesis
sky-scattered = Izklaidēti mākoņi
    .facts =
        Cumulus 20-45%, pamatne 2500-6000 ft
        Dažkārt plāns altostratus augstu virs galvas
        Redzamība 30 km
sky-broken = Pārrauti mākoņi
    .facts =
        Cumulus 45-70%, pamatne 2000-5000 ft
        Bieži virs tiem stratocumulus slānis
        Redzamība 25 km
sky-overcast = Apmācies
    .facts =
        Stratus 80-100%, pamatne 1500-5000 ft
        Zem tiem daži cumulus fragmenti
        Redzamība 20 km
sky-storm = Vētra
    .facts =
        Cumulonimbus torņi līdz 40000 ft
        Zems stratus un cumulus no 1000 ft
        Redzamība 8 km
menu-random-cover = Nejaušs mākoņainums
    .facts =
        Galvenā mākoņu slāņa segums tiek izvēlēts kopā ar laikapstākļiem
        Noņemiet atzīmi, lai iestatītu pats
        Galvenais slānis: stratus apmācies un vētras laikā, citādi cumulus
menu-cover-slider =
    .facts =
        Debesu daļa, ko aizsedz galvenais slānis
        Neietekmē skaidras debesis

## Mēness

moon-date = Misijas datums
    .facts =
        Īstais Mēness brīfinga datumā
        Nepieciešams diennakts laika slēdzis (moderns)
moon-0 = Jauns Mēness
    .facts =
        Nav mēness gaismas: melna nakts, tikai gaismas un zvaigznes
        Ienaidnieka piloti jūs redz no 2 km
moon-1 = Augošs sirpis
    .facts = Plāns Mēness vakara debesīs, norietējis pirms pusnakts
moon-2 = Pirmais ceturksnis
    .facts = Pa pusei apgaismots, redzams vakarā, riet ap pusnakti
moon-3 = Augošs Mēness
    .facts = Spilgts, redzams no pēcpusdienas līdz pēc pusnakts
moon-4 = Pilnmēness
    .facts =
        Redzams visu nakti, pusnaktī augstu
        Ienaidnieka piloti jūs redz no 4 km
moon-5 = Dilstošs Mēness
    .facts = Spilgts, lec vakarā, redzams līdz rītam
moon-6 = Pēdējais ceturksnis
    .facts = Pa pusei apgaismots, lec ap pusnakti
moon-7 = Dilstošs sirpis
    .facts = Plāns Mēness, kas lec pirms rītausmas

## Lidmašīnas

aircraft-f117 =
    .facts =
        Slepenā triecienlidmašīna
        Zemskaņas, 7 g
        Kā īstā: 2 nodalījumi, bez lielgabala
aircraft-f117retro =
    .facts =
        Klasiskās spēles F-117A
        Klasiska kabīne, 4 nodalījumi, lielgabals
        Gaiss-gaiss raķetes, lielāks radara atstarojums
aircraft-f16 =
    .facts =
        Daudzfunkcionāls iznīcinātājs
        Mach 2 klase, 9 g, ātra ruļļošanās
        F-16 kabīne ar RWR
aircraft-f22 =
    .facts =
        Neredzamais gaisa pārākuma iznīcinātājs
        Mach 2 klase, virsskaņas kreisēšana, 9 g
        Iekšējie ieroču nodalījumi, vilces vektora vadība
aircraft-fa18e =
    .facts =
        Daudzfunkcionāls iznīcinātājs, no aviācijas bāzeskuģiem
        Mach 1,6 – 7,5 g
        Stikla kabīne, skārienjutīgs UFC
aircraft-ea18g =
    .facts =
        Elektroniskais uzbrukums, no aviobāzes kuģiem
        Traucē ienaidnieka radarus triecienam
        Divas sēdekļi: pilots un elektroniskās karadarbības virsnieks
aircraft-f14 =
    .facts =
        Bāzeskuģa flotes aizsardzības iznīcinātājs, divi apkalpes locekļi viens aiz otra
        Mach 1,9, mainīgas bultveidības spārni, Phoenix raķetes
        Analoga kabīne, RIO radara ekrāni
aircraft-f111 =
    .facts =
        Tāla darbības rādiusa zemlidojuma trieciena lidmašīna, divi apkalpes locekļi blakus
        2 Mahi, maināmas ģeometrijas spārni, reljefa sekošanas radars
        Pave Tack konteiners, analogā kabīne ar diviem MFD
aircraft-f4e =
    .facts =
        Vjetnamas laikmeta iznīcinātājs-bumbvedējs, pilots un ieroču sistēmu virsnieks
        Mahs 2,2, M61 lielgabals zem deguna
        Sparrow četrās nišās zem fizelāžas, Sidewinder
aircraft-f15e =
    .facts =
        Divu lomu trieciena iznīcinātājs, pilots un ieroču sistēmu virsnieks
        Mahs 2,3, M61 lielgabals, reljefa sekošanas radars
        Bumbas rindās uz konformajām tvertnēm, LANTIRN konteineri
aircraft-f35c =
    .facts =
        Bāzeskuģa neredzamais daudzfunkcionālais iznīcinātājs
        Mahs 1,6, 7,5 g, panorāmas skārienjutīga kabīne
        Iekšējie ieroču nodalījumi, spārnu piloni smagām kravām
aircraft-rafale =
    .facts =
        Daudzfunkciju iznīcinātājs ar delta spārnu un priekšspārniem
        Mach 1,8, 9 g, 30 mm lielgabals, reljefa sekošana
        Kabīne ar skārienekrāniem; MICA raķetes, Hammer bumbas
aircraft-typhoon =
    .facts =
        Manevrētspējīgs iznīcinātājs ar priekšējiem stabilizatoriem un delta spārnu
        Mach 2, 9 g, 27 mm lielgabals, virsskaņas lidojums bez forsāžas
        Taustiņi ar punktu matricas displejiem; Meteor un ASRAAM raķetes
aircraft-a6 =
    .facts =
        Bāzeskuģu visu laikapstākļu triecienlidmašīna, divi apkalpes locekļi blakus
        Zemskaņas, 6,5 g, bez forsāžas
        Analogā kabīne: VDI un radara ekrāni
aircraft-tornado =
    .facts =
        Zemlidojuma triecienlidmašīna
        Maināmās ģeometrijas spārni mainās līdz ar ātrumu
        Moderna kabīne, trīs MFD
aircraft-a10 =
    .facts =
        Tuvā gaisa atbalsta lidmašīna
        Lēna un izturīga, 30 mm lielgabals
        A-10C kabīne, divi MFD
aircraft-av8b =
    .facts =
        V/STOL uzbrukuma lidmašīna
        Vektorizēta vilkme: karāšanās, nolaižas jebkur
        Sprauslu svira: R / F, Shift atdurēm
aircraft-uh60 =
    .facts =
        Daudzfunkcionāls helikopters
        Izsēdina karaspēku: nosēdieties tuvu mērķim
        Cikliskā un kolektīvā vadība
aircraft-ah1z =
    .facts =
        Uzbrukuma helikopters
        Torņa lielgabals, Hellfire, AIM-9
        Lielgabals un Hellfire seko pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Divvietīgs uzbrukuma helikopters
        Torņa lielgabals, Hellfire, Stinger
        Otrs spēlētājs var lidot kā šāvējs
aircraft-mh60r =
    .facts =
        Pretzemūdeņu helikopters, no aviācijas bāzeskuģiem
        Sonoboijas, iegremdējams sonārs, MAD, Mk 54
        Otrs spēlētājs var būt sensoru operators

## Sadaļas un grupas

section-theater = Operāciju teātris
section-era = Laikmets
era-native = Teātra paša
    .facts =
        Katrs operāciju teātris, kā būvēts, savā gadā
        Visas lidmašīnas un ieroči
era-vietnam = Vjetnamas laikmets (1960-1975)
    .facts =
        MiG-17, MiG-21 un SA-2
        F-4, A-6 un F-111: bez AMRAAM, HARM un slēptās tehnoloģijas
era-cold-war = Aukstais karš (1976-1999)
    .facts =
        MiG-29, Flanker un SA-10
        Slēptā tehnoloģija, Tornado un F-16
era-modern = Mūsdienas (2000-2030)
    .facts =
        Su-35, S-400 un Pancir
        F-22, Super Hornet un NASAMS
era-any-aircraft = Jebkura lidmašīna
    .facts =
        Lidojiet ar jebkura laikmeta lidmašīnām un ieročiem
        Ienaidnieks un tā pretgaisa aizsardzība paliek laikmetā
section-opponents = Pretinieki
section-situation = Situācija
section-mission = Misija
section-moon = Mēness
section-start-time = Starta laiks
section-weather = Laikapstākļi
section-realism = Reālisms
section-tacview = Tacview
section-mission-summary = Misijas kopsavilkums
section-briefing = Brīfings
group-mission = Misija
group-conditions = Apstākļi
group-vehicle = Lidaparāts
group-simulation = Simulācija

## Misijas opcijas

menu-start-random = Nejauši
    .facts =
        Izvēlēts ar katru jaunu misiju, kā klasiskajā režīmā
        06:00-08:00 dienā vai 18:00-20:00 naktī
        Noņemiet atzīmi, lai izvēlētos stundu
menu-start-slider =
    .facts =
        Pacelšanās laiks
        Nakts no 18:00 līdz 06:00
        Saglabā JAUNA MISIJA
menu-crash-protection = Aizsardzība pret avārijām
    .facts =
        Automātiski paceļas tuvu zemei (šasija ievilkta)
        Saskare ar zemi un sadursmes nav letālas
        Izslēgta: zemei vienmēr var trāpīt
menu-tacview-real-time = Telemetrija reāllaikā
    .facts =
        Sūta lidojumu uz Tacview, kamēr lidojat
        Tacview: Record > Real-Time Telemetry
        Adrese 127.0.0.1, ports 42674 (--tacview-address)
switch-game = SPĒLE
switch-real = REĀLI
menu-damage = Bojājumi
    .facts =
        Ieroču bojājumi
        Spēle: klasiski bojājumi; trāpījumi summējas, bet nekad nenovērš lidmašīnu
        Reālistiski: raķetes trāpījums var iznīcināt lidmašīnu (katapultējieties!), bojā vairāk sistēmu un bieži izraisa ugunsgrēku, kas izdziest vai uzspridzina lidmašīnu
        Reālistiski: bojātas vadības virsmas izsit lidmašīnu no trim vai liek tai svārstīties
menu-guidance = Vadība
    .facts =
        Raķešu vadība
        Klasiski: raķetes lido taisni uz mērķi
        Reālistiski: proporcionālā navigācija uz sadursmes punktu; dzinēji izdeg un raķetes plānē tālāk, zaudējot ātrumu katrā pagriezienā (dūmi tikai, kamēr dzinējs darbojas)
        Reālistiski: SAM paceļas augstāk pret tāliem mērķiem; AIM-120 lido taisni 3 s (velciet augšup, lai to paceltu)
menu-air-defence = Pretgaisa aizsardzība
    .facts =
        Zemlidojuma pretgaisa aizsardzība
        Klasiski: tikai SAM pozīcijas un iznīcinātāji
        Reālistiski: ar radaru vadīti ZSU-23-4 lielgabali (to radars jūs redz kā SAM radars) un S-60 zenītartilērijas baterijas sargā lidlaukus un mērķus; pilsētās MANPADS komandas šauj ar SA-14 uz to, ko redz
        Zems lidojums virs aizsargātām vietām kļūst bīstams; bumbas un lielgabals iznīcina ieročus

## Galvenais ekrāns

menu-title = STEALTH MISSION 89
menu-subtitle = MISIJU PLĀNOŠANAS SISTĒMA
menu-single-mission = VIENA MISIJA
    .facts =
        Viena misija jūsu izvēlētajā teātrī
        Izvēlieties opcijas, plānojiet maršrutu un bruņojumu
menu-career = KARJERA
    .facts =
        Pilotu dati: dienesta pakāpe, apbalvojumi, lidojumi
        Dienesta laiks: 12 lidojumi vienā teātrī
        Tas, ko iznīcināt, paliek iznīcināts
menu-campaign = DINAMISKĀ KAMPAŅA
    .facts =
        Dinamiska kampaņa reāllaikā
        Ieņemiet ienaidnieka pilsētas un lidlaukus
        Misijas no pašreizējās situācijas
menu-multiplayer = DAUDZSPĒLĒTĀJU REŽĪMS
    .facts = Kopīga spēle dinamiskajā kampaņā
    .join = Pievienoties serverim no publiskā saraksta
    .host = Pievienoties serverim vai izveidot kampaņu un lidot tajā
menu-reference = UZZIŅAS
    .facts =
        Visi abu pušu gaisa kuģi, transportlīdzekļi, kuģi un pretgaisa aizsardzība
        Grieziet un tuviniet to 3D modeļus
ref-helicopters = HELIKOPTERI
ref-vehicles = SAUSZEMES TEHNIKA
ref-ships = KUĢI
ref-missiles = RAĶETES
ref-hint = Velciet, lai grieztu, ritiniet, lai tuvinātu
ref-view-external = ĀRĒJAIS SKATS
ref-view-front = SKATS NO PRIEKŠĒJĀ SĒDEKĻA
ref-view-back = SKATS NO AIZMUGURĒJĀ SĒDEKĻA
ref-view-side = SKATS NO BLAKUS SĒDEKĻA
ref-fishing-boat = Bruņota zvejas laiva
ref-trawler = Traleris
ref-submarine = Zemūdene
menu-options = OPCIJAS
    .facts =
        Spēle: kabīnes, HUD un avionikas stils, automātiskais trim
        Grafika, skaņas līmeņi, taustiņu un joystick piesaistes
        Saglabātas nākamajiem lidojumiem
    .short = Spēle, grafika, skaņa un vadība
menu-download = LEJUPIELĀDĒT
    .facts =
        Galddatora spēle operētājsistēmām Windows, Linux un macOS
        Ar VR un daudzspēlētāju režīmu
        Steam Deck un Steam Frame: Linux AppImage
menu-discord = DISCORD
    .facts =
        Lidojiet kopā, ziņojiet par kļūdām un dalieties ar misijām
        Sekojiet izstrādei
menu-quit = IZIET
    .facts = Iziet uz darbvirsmu
menu-quit-confirm = IZIET NO SPĒLES?
    .text = Atpakaļ uz darbvirsmu.
menu-version = VERSIJA { $version }
menu-new-version = PIEEJAMA JAUNA VERSIJA { $version }
    .facts = Atver lejupielādes lapu

## Vienas misijas ekrāns

menu-career-sortie = KARJERAS LIDOJUMS
menu-tour-sortie = { $pilot }  //  DIENESTA LAIKA LIDOJUMS { $sortie } NO { $length }
menu-msn = MISIJU PLĀNOŠANAS SISTĒMA  //  MSN { $seed }
menu-no-targets = Šim dienesta laikam vairs nav neviena nesagrauta mērķa
menu-plan-route = PLĀNOT MARŠRUTU
    .facts =
        Teātra karte ar ienaidnieka radaru un SAM pārklājumu
        Pievienojiet, pārvietojiet un dzēsiet navigācijas punktus
        Mērķi un nosēšanās bāze paliek nemainīgi
menu-loadout = BRUŅOJUMS
    .facts =
        Izvēlieties iekārtas katrā nodalījumā vai pilonā
        Sākas ar brīfinga ieročiem
menu-generating = ĢENERĒ...
menu-back-records = Atpakaļ uz pilotu datiem
menu-back-main = Atpakaļ uz galveno izvēlni
menu-new-sortie = JAUNS LIDOJUMS
menu-new-mission = JAUNA MISIJA
    .facts =
        Izvēlas citus mērķus
        Saglabā visas opcijas un starta laiku
menu-load = IELĀDĒT
    .facts =
        Lidojumā saglabātās misijas (izvēlne: SAGLABĀT MISIJU)
        Turpiniet lidojumu no saglabāšanas vietas
menu-fly = LIDOT
    .facts = Pacelties brīfingā noteiktajai misijai
menu-lined-up = SĀKT UZ SKREJCEĻA
    .facts =
        Ieslēgts: sākat uz skrejceļa, gatavi pacelties
        Izslēgts: sākat uz perona un rulējat uz skrejceļu; pārinieki rulē jums aiz muguras
menu-cold-start = AUKSTĀ IEDARBINĀŠANA
    .facts =
        Ieslēgts: uz perona viss ir izslēgts: iedarbiniet dzinēju, ieslēdziet avioniku un izlīdziniet INS
        Izslēgts: viss ieslēgts un izlīdzināts
menu-fly-vr = LIDOT VR
    .facts =
        Restartē spēli VR austiņās
        Lido tieši šo misiju
    .no-mission = Vispirms izveidojiet misiju
    .no-runtime = Nav aktīva OpenXR runtime (Monado, WiVRn, SteamVR)
menu-vr-failed = neizdevās startēt VR: { $error }

## Misijas kopsavilkums

summary-theater = TEĀTRIS
summary-situation = SITUĀCIJA
summary-mission = MISIJA
summary-opponents = PRETINIEKI
summary-time = LAIKS
summary-weather = LAIKAPSTĀKĻI
summary-fuel = DEGVIELA
summary-night = Nakts
summary-day = Diena
summary-time-value = { $daytime }  izlidošana { $depart }
summary-weather-value = { $sky }  redz. { $vis } km
summary-fuel-value = { $fuel } lb
summary-armament = Bruņojums: { $stores }
summary-intelligence = IZLŪKDATI
aircraft-rah66 =
    .facts =
        Slepenais izlūkošanas helikopters
        Nodalījumi: Hellfire vai Stinger
        Grūti saskatāms uz radara, lēns vai paraugošanā
menu-ai-flight = MI lidojums
    .facts =
        MI lidmašīnas
        Klasiski: MI reaktīvās lidmašīnas lido kā pa sliedēm ar nemainīgu ātrumu un nepievērš uzmanību uz tām raidītajām raķetēm
        Reālistiski: lidojuma modelis kā tavējais (vilce, pretestība, g robežas): asi pagriezieni un kāpumi tām maksā ātrumu
        Reālistiski: tās aizsargājas pret pamanītajām raķetēm: lokās no vienas puses uz otru pret tāliem šāvieniem, nirst ar siltuma mānekļiem vai dipoliem pret tuviem
menu-terrain = Reljefs
    .facts =
        Reljefa augstums
        Klasisks: oriģinālās spēles līdzenā zeme (kalni paliek)
        Reālistisks: viļņoti pakalni un augstāki augstieni; zemes vienības, SAM vietas un piloti var tajos paslēpties
aircraft-oh58 =
    .facts =
        Bruņots izlūkošanas helikopters, veikls
        Pilonu bruņojums: Hellfire, Stinger vai 12,7 mm konteineri
        Mastā uzstādīts tēmēklis, ķiveres displejs
aircraft-ch47 =
    .facts =
        Kravas helikopters ar tandēma rotoriem
        Pakar apgādes un loģistikas kravas
        Nav griezes momenta, ko kompensēt: rotori viens otru izslēdz
aircraft-c5 =
    .facts =
        Četrdzinēju stratēģiskā transporta lidmašīna
        Pārved munīciju starp aviobāzēm
        Smags: lēni sasveras un ceļ degunu
aircraft-ac130 =
    .facts =
        Uz sāniem šaujoša uguns atbalsta lidmašīna
        40 mm un 105 mm lielgabali, tēmēti ar konteineru
        Riņķojiet pa kreisi, lai lielgabali tēmētu

menu-wind = Vējš
wind-random = Nejaušs
    .facts =
        Atbilst laikapstākļiem: negaiss pūš visstiprāk
        Mainās ar katru jaunu misiju
wind-calm = Bezvējš
    .facts =
        0-3 kt
        Mierīgs gaiss, spoguļgluda jūra
wind-light = Vājš
    .facts =
        5-10 kt
        Nelieli viļņi
wind-moderate = Mērens
    .facts =
        12-18 kt, brāzmās līdz 25 kt
        Baltas putu cekules, kuģi nedaudz šūpojas
wind-strong = Stiprs
    .facts =
        20-30 kt, brāzmās līdz 45 kt
        Turbulence zemā augstumā, viļņota jūra
wind-gale = Vētra
    .facts =
        32-45 kt, brāzmās līdz 65 kt
        Spēcīga turbulence, augsti viļņi, kustīgi aviobāzes kuģu klāji
