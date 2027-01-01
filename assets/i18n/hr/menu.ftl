# Glavni izbornik i zaslon pojedinačne misije (src/menu.rs).

## Ratišta (stealth_host::theater::THEATERS)

theater-libya = Libija (1986)
    .facts =
        Zaljev Sidra i libijska obala
        Doba operacije El Dorado Canyon
        Većinom vedro pustinjsko nebo
theater-persian_gulf = Perzijski zaljev (1984)
    .facts =
        Doba iransko-iračkog tankerskog rata
        Iznad mora i obalne pustinje
        Najvedrije vrijeme od svih ratišta
theater-north_cape = Nordkapp
    .facts =
        Arktička Norveška i poluotok Kola
        Dom sovjetske Sjeverne flote
        Česta niska naoblaka
theater-central_europe = Srednja Europa
    .facts =
        NATO protiv Varšavskog pakta iznad Njemačke
        Vedro nebo samo 15 % vremena
theater-vietnam = Vijetnam
    .facts =
        Područje Hanoja i Haiphonga
        Džungla i planinski teren
        Oluje u 30 % misija
theater-middle_east = Bliski istok
    .facts =
        Istočni Mediteran i Levant
        Većinom vedro nebo
theater-desert_storm = Pustinjska oluja
    .facts =
        Kuvajt i Irak, 1991.
        Pravi borbeni debi F-117A
        Većinom vedro pustinjsko nebo
theater-cuba = Kuba
    .facts =
        Otočno ratište na Karibima
        Ciljevi na moru i kopnu
        Tropsko: oluje u 15 % misija
theater-korea = Koreja
    .facts =
        Korejski poluotok sjeverno od DMZ-a
        Planinski teren
        Promjenjivo vrijeme, moguće je svako nebo
theater-ukraine = Ukrajina (2026)
    .facts =
        Istočna Ukrajina, Krim i južna Rusija
        Bojišnica gori od Harkiva do Hersona
        Otvorena polja, razrušeni gradovi na fronti
theater-gulf_of_finland = Finski zaljev (2027)
    .facts =
        Južna Finska, Estonija i područje Sankt Peterburga
        Rat izbija na finskoj i estonskoj granici
        Crnogorična šuma, jezera i sivo sjeverno more
theater-suwalki = Koridor Suwałki (2027)
    .facts =
        Kalinjingrad, sjeveroistočna Poljska, Litva i zapadna Bjelorusija
        Ruska kliješta zatvaraju se oko koridora Suwałki
        Jezera, šume i oranice

## Situacije (pravila angažiranja)

roe-0 = Hladni rat
    .facts =
        Tajna operacija u doba mira
        Najvažnije je ostati neotkriven
        Manje neprijateljskih zrakoplova u patroli
        Točna pravila angažiranja nalaze se u briefingu
roe-1 = Ograničeni rat
    .facts =
        Regionalni oružani sukob
        Neprijateljska protuzračna obrana u pripravnosti
        Više neprijateljskih zrakoplova nego u hladnom ratu
roe-2 = Konvencionalni rat
    .facts =
        Rat punih razmjera
        Sve neprijateljske snage aktivne
        Više neprijateljskih zrakoplova nego u hladnom ratu

## Vrste misija

kind-strike = Napad
    .facts =
        Uništiti, fotografirati ili doseći cilj na tlu
        Glavni i sporedni cilj
        Naoružanje zrak-zemlja
kind-air = Zrak-zrak
    .facts =
        Presresti neprijateljski zrakoplov
        Transportni zrakoplovi, bombarderi ili lovačke patrole
        Naoružanje projektilima zrak-zrak
kind-strike-training = Napadna obuka
    .facts =
        Vježbovna napadna misija
        Naučite oružje i navigaciju
kind-air-training = Zračna obuka
    .facts =
        Vježbovna misija zrak-zrak
        Naučite presretanje i projektile
kind-drone-defense = Obrana od dronova
    .facts =
        Samo Ukrajina, Finski zaljev i koridor Suwałki
        Zaustavite val napadačkih dronova Geran prije nego pogode grad ili nuklearnu elektranu
        Zatim bombardirajte njihovo lansirno mjesto
kind-cap = Borbena zračna ophodnja
    .facts =
        Brani zračnu luku ili mjesto nekoliko minuta od jurišnih zrakoplova
        Bez zemaljskog cilja; rakete zrak-zrak
kind-intercept = Presretanje
    .facts =
        Obori jurišne zrakoplove prije nego što stignu do cilja
        Bez zemaljskog cilja; rakete zrak-zrak
kind-cas = Bliska zračna potpora
    .facts =
        Uništi skupinu tenkova oko nekog mjesta ili kolonu u pokretu
        Za A-10, helikoptere i svaki jurišni zrakoplov
quick-patriot = Baterija Patriot
    .facts =
        Preuzmi konzolu baterije Patriot
        Neprijateljski jurišni zrakoplovi napadaju zračnu luku koju štiti
quick-gepard = Gepard
    .facts =
        Preuzmi protuzračni top Gepard
        Helikopteri, zrakoplovi i jurišni dronovi napadaju zračnu luku koju štiti
quick-drones = Zapovjedni centar dronova
    .facts =
        Upravljaj izviđačkim, jurišnim i presretačkim dronovima s bojišnice
        Pronađi i uništi obližnje neprijateljske topove i PZO rakete

## Protivnici

opponents-0 = Novak
    .facts =
        Neiskusne neprijateljske posade
        Najlakša razina
opponents-1 = Redovan
    .facts =
        Prosječne neprijateljske posade
        Zadana razina
opponents-2 = Veteran
    .facts =
        Vješte neprijateljske posade
        Više brodova i patrola
opponents-3 = Elita
    .facts =
        Najbolji neprijateljski piloti i posluga SAM-ova
        Najteža razina
opponents-free = Slobodan let
    .facts =
        Bez neprijateljskih snaga, samo prijateljski zrakoplovi
        Letite rutom preko nasumičnih mjesta ili kamo želite
section-air-defences = Protuzračna obrana
air-defences-none = Bez
    .facts =
        Bez SAM položaja i topova
        Prijete samo neprijateljski lovci
air-defences-low = Slaba
    .facts =
        Otprilike pola SAM položaja, stariji tipovi
        Pola topova
air-defences-normal = Uobičajena
    .facts =
        Prema situaciji i protivnicima
        Zadana razina
air-defences-high = Jaka
    .facts =
        Svi SAM položaji popunjeni, noviji tipovi
        Dvostruko više topova
section-enemy-aircraft = Neprijateljski zrakoplovi
enemy-aircraft-none = Bez
    .facts =
        Bez neprijateljskih lovaca
        Cilj zračne misije ipak leti
enemy-aircraft-low = Malo
    .facts =
        Pola ophodnji
        Najviše dva uzbunska polijetanja
enemy-aircraft-normal = Uobičajena
    .facts =
        Prema situaciji i protivnicima
        Zadana razina
enemy-aircraft-high = Mnogo
    .facts =
        Druga ophodnja uz svaku
        Uzbunska polijetanja dvostruko češće
section-length = Duljina misije
length-short = Kratka
    .facts =
        Ciljevi blizu baza
        Kratke dionice, oko polovice uobičajene rute
length-medium = Srednja
    .facts =
        Uobičajene udaljenosti
        Zadana postavka
length-long = Duga
    .facts =
        Udaljene baze i ciljevi
        Duge dionice, oko jedne i pol uobičajene rute
section-support = Potpora
support-none = Bez
    .facts =
        Letite sami
support-wingman = Pratitelji
    .facts =
        1 do 3 UI pratitelja u vašem tipu zrakoplova
        Izvršavaju vaše radijske naredbe
support-sead = SEAD paket
    .facts =
        F-16 polijeću prije vas
        HARM-ovi na SAM položaje na vašoj ruti
support-both = Pratitelji + SEAD
    .facts =
        UI pratitelji i F-16 ispred vas
        HARM-ovi na SAM položaje na vašoj ruti
ff-title = Slobodan let
ff-summary = Nigdje neprijateljskih snaga: samo prijateljski zrakoplovi i postrojbe. Letite kamo želite.
ff-objective = Predložena ruta: { $route }, zatim natrag u { $base }.

## Vrijeme

sky-random = Nasumično
    .facts =
        Izvučeno iz klime ratišta
        Mijenja se sa svakom novom misijom
        Oblaci blokiraju vidljivost objema stranama
sky-clear = Vedro
    .facts =
        Bez oblaka
        Vidljivost 40 km
        Klasično nebo iz DOS-ova doba
sky-scattered = Raštrkano
    .facts =
        Kumulus 20-45 %, baza 2500-6000 ft
        Katkad tanki altostratus visoko iznad
        Vidljivost 30 km
sky-broken = Isprekidano
    .facts =
        Kumulus 45-70 %, baza 2000-5000 ft
        Često sloj stratokumulusa iznad
        Vidljivost 25 km
sky-overcast = Oblačno
    .facts =
        Stratus 80-100 %, baza 1500-5000 ft
        Nekoliko komadića kumulusa ispod
        Vidljivost 20 km
sky-storm = Oluja
    .facts =
        Tornjevi kumulonimbusa do 40000 ft
        Nizak stratus i kumulus od 1000 ft
        Vidljivost 8 km
menu-random-cover = Nasumična naoblaka
    .facts =
        Pokrivenost glavnog sloja oblaka izvlači se s vremenom
        Isključite za ručno podešavanje
        Glavni sloj: stratus za oblačno i oluju, inače kumulus
menu-cover-slider =
    .facts =
        Dio neba koji pokriva glavni sloj
        Bez učinka pri vedrom nebu

## Mjesec

moon-date = Datum misije
    .facts =
        Stvarni Mjesec na datum briefinga
        Zahtijeva prekidač doba dana (moderno)
moon-0 = Mlađak
    .facts =
        Bez mjesečine: crna noć, samo svjetla i zvijezde
        Neprijateljski piloti vide vas na 2 km
moon-1 = Mlada mijena
    .facts = Tanak Mjesec na večernjem nebu, zalazi prije ponoći
moon-2 = Prva četvrt
    .facts = Pola osvijetljen, večer na nebu, zalazi oko ponoći
moon-3 = Rastući Mjesec
    .facts = Svijetao, na nebu od poslijepodneva do nakon ponoći
moon-4 = Uštap
    .facts =
        Na nebu cijelu noć, visoko u ponoć
        Neprijateljski piloti vide vas na 4 km
moon-5 = Padajući Mjesec
    .facts = Svijetao, izlazi navečer, na nebu do jutra
moon-6 = Posljednja četvrt
    .facts = Pola osvijetljen, izlazi oko ponoći
moon-7 = Stara mijena
    .facts = Tanak Mjesec koji izlazi prije zore

## Zrakoplovi

aircraft-f117 =
    .facts =
        Stealth jurišni zrakoplov
        Podzvučni, 7 g
        Kao pravi: 2 odjeljka, bez topa
aircraft-f117retro =
    .facts =
        F-117A iz klasične igre
        Klasični kokpit, 4 odjeljka, top
        Projektili zrak-zrak, veći radarski odraz
aircraft-f16 =
    .facts =
        Višenamjenski lovac
        Klasa Mach 2, 9 g, brzo valjanje
        Kokpit F-16 s RWR-om
aircraft-f22 =
    .facts =
        Nevidljivi lovac za nadmoć u zraku
        Klasa Mach 2, superkrstarenje, 9 g
        Unutarnji odjeljci za oružje, vektoriranje potiska
aircraft-fa18e =
    .facts =
        Višenamjenski lovac, s nosača zrakoplova
        Mach 1,6 – 7,5 g
        Stakleni kokpit, UFC na dodir
aircraft-ea18g =
    .facts =
        Elektronički napad, s nosača
        Ometa neprijateljske radare za napad
        Dva sjedala: pilot i časnik elektroničkog ratovanja
aircraft-f14 =
    .facts =
        Palubni lovac za obranu flote, dva člana posade u tandemu
        Mach 1,9, krila promjenjive geometrije, projektili Phoenix
        Analogni kokpit, radarski zasloni RIO-a
aircraft-f111 =
    .facts =
        Jurišni zrakoplov velikog dometa za niski let, dva člana posade jedan do drugoga
        Mach 2, krila promjenjive strijele, radar za praćenje terena
        Kontejner Pave Tack, analogna kabina s dva MFD-a
aircraft-f4e =
    .facts =
        Lovac-bombarder iz razdoblja Vijetnama, pilot i časnik oružnih sustava
        Mach 2,2, top M61 ispod nosa
        Sparrow u četiri ležišta ispod trupa, Sidewinder
aircraft-f15e =
    .facts =
        Dvonamjenski jurišni lovac, pilot i časnik oružnih sustava
        Mach 2,3, top M61, radar za praćenje terena
        Bombe u redovima na konformnim spremnicima, kontejneri LANTIRN
aircraft-f35c =
    .facts =
        Palubni nevidljivi višenamjenski lovac
        Mach 1,6, 7,5 g, panoramski kokpit sa zaslonom na dodir
        Unutarnji odjeljci za oružje, podkrilni piloni za teške terete
aircraft-rafale =
    .facts =
        Višenamjenski lovac s delta krilom i kanardima
        Mach 1,8, 9 g, top 30 mm, praćenje terena
        Kabina sa zaslonima osjetljivima na dodir; projektili MICA, bombe Hammer
aircraft-typhoon =
    .facts =
        Okretni lovac s kanardima i delta krilom
        Mach 2, 9 g, top 27 mm, nadzvučni let bez naknadnog izgaranja
        Tipke s točkastim matričnim zaslonima; projektili Meteor i ASRAAM
aircraft-a6 =
    .facts =
        Palubni jurišni zrakoplov za sve vremenske uvjete, dva člana posade jedan do drugoga
        Podzvučni, 6,5 g, bez naknadnog izgaranja
        Analogni kokpit: VDI i radarski zasloni
aircraft-tornado =
    .facts =
        Jurišni zrakoplov za niske visine
        Krila promjenjive geometrije prilagođavaju se brzini
        Moderni kokpit, tri MFD-a
aircraft-a10 =
    .facts =
        Zrakoplov za izravnu zračnu potporu
        Spor i otporan, top od 30 mm
        Kokpit A-10C, dva MFD-a
aircraft-av8b =
    .facts =
        Jurišni zrakoplov V/STOL
        Vektorski potisak: lebdenje, slijeće bilo gdje
        Ručica mlaznica: R / F, Shift za graničnike
aircraft-uh60 =
    .facts =
        Višenamjenski helikopter
        Iskrcava vojnike: sletite blizu cilja
        Ciklik i kolektiv
aircraft-ah1z =
    .facts =
        Jurišni helikopter
        Top u kupoli, Hellfire, AIM-9
        Top i Hellfire prate pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Jurišni helikopter, dvosjed
        Top u kupoli, Hellfire, Stinger
        Drugi igrač može letjeti kao strijelac
aircraft-mh60r =
    .facts =
        Protupodmornički helikopter, s nosača zrakoplova
        Sonarne plutače, uronjivi sonar, MAD, Mk 54
        Drugi igrač može biti operater senzora

## Odjeljci i skupine

section-theater = Ratište
section-era = Razdoblje
era-native = Vlastito ratištu
    .facts =
        Svako ratište kako je izgrađeno, u svojoj godini
        Svi zrakoplovi i naoružanje
era-vietnam = Razdoblje Vijetnama (1960-1975)
    .facts =
        MiG-17, MiG-21 i SA-2
        F-4, A-6 i F-111: bez AMRAAM-a, HARM-a i stealtha
era-cold-war = Hladni rat (1976-1999)
    .facts =
        MiG-29, Flankeri i SA-10
        Stealth, Tornado i F-16
era-modern = Suvremeno doba (2000-2030)
    .facts =
        Su-35, S-400 i Pancir
        F-22, Super Hornet i NASAMS
era-any-aircraft = Bilo koji zrakoplov
    .facts =
        Letite zrakoplovima i naoružanjem bilo kojeg razdoblja
        Neprijatelj i njegova PZO ostaju u razdoblju
section-opponents = Protivnici
section-situation = Situacija
section-mission = Misija
section-moon = Mjesec
section-start-time = Vrijeme polaska
section-weather = Vrijeme
section-realism = Realizam
section-tacview = Tacview
section-mission-summary = Sažetak misije
section-briefing = Briefing
group-mission = Misija
group-conditions = Uvjeti
group-vehicle = Letjelica
group-simulation = Simulacija

## Opcije misije

menu-start-random = Nasumično
    .facts =
        Izvlači se sa svakom novom misijom, kao u klasičnom načinu
        06:00-08:00 danju ili 18:00-20:00 noću
        Isključite za odabir sata
menu-start-slider =
    .facts =
        Vrijeme polijetanja
        Noć od 18:00 do 06:00
        Zadržava ga NOVA MISIJA
menu-crash-protection = Zaštita od sudara
    .facts =
        Automatski izvlači blizu tla (podvozje uvučeno)
        Dodir s tlom i sudari nisu smrtonosni
        Isključeno: u tlo se uvijek može udariti
menu-tacview-real-time = Telemetrija u stvarnom vremenu
    .facts =
        Šalje let u Tacview dok letite
        U Tacviewu: Record > Real-Time Telemetry
        Adresa 127.0.0.1, port 42674 (--tacview-address)
switch-game = IGRA
switch-real = STVARNO
menu-damage = Oštećenja
    .facts =
        Oštećenja od oružja
        Igra: klasična oštećenja; pogoci se zbrajaju, ali nikad ne obaraju zrakoplov
        Realistično: pogodak projektila može uništiti zrakoplov (katapultirajte se!), oštećuje više sustava i često izaziva požar koji se ugasi ili raznese zrakoplov
        Realistično: oštećene upravljačke površine odbacuju trim ili izazivaju njihanje zrakoplova
menu-guidance = Navođenje
    .facts =
        Navođenje projektila
        Klasično: projektili lete ravno na cilj
        Realistično: proporcionalna navigacija do točke susreta; motori izgore pa projektili jedre dalje gubeći brzinu u svakom zavoju (dim samo dok motor gori)
        Realistično: SAM-ovi se podižu prema udaljenim ciljevima; AIM-120 leti ravno 3 s (povucite palicu za lob)
menu-air-defence = Protuzračna obrana
    .facts =
        Protuzračna obrana na niskim visinama
        Klasično: samo SAM položaji i lovci
        Realistično: radarski navođeni topovi ZSU-23-4 (njihov radar vidi vas kao radar SAM-a) i flak baterije S-60 čuvaju zračne luke i ciljeve; MANPADS timovi u gradovima ispaljuju SA-14 na ono što vide
        Let nisko iznad branjenih mjesta postaje opasan; bombe i top uništavaju topove

## Glavni zaslon

menu-title = STEALTH MISSION 89
menu-subtitle = SUSTAV PLANIRANJA MISIJE
menu-single-mission = POJEDINAČNA MISIJA
    .facts =
        Jedna misija na ratištu po vašem izboru
        Odaberite opcije, isplanirajte rutu i naoružanje
menu-career = KARIJERA
    .facts =
        Dosjei pilota: čin, odličja, borbeni letovi
        Razdoblje službe: 12 borbenih letova na jednom ratištu
        Ono što uništite ostaje uništeno
menu-campaign = DINAMIČNA KAMPANJA
    .facts =
        Dinamična kampanja u stvarnom vremenu
        Zauzmite neprijateljske gradove i zračne luke
        Misije prema trenutnoj situaciji
menu-multiplayer = VIŠE IGRAČA
    .facts = Koop u dinamičnoj kampanji
    .join = Pridružite se poslužitelju s javnog popisa
    .host = Pridružite se poslužitelju ili ugostite kampanju i letite u njoj
menu-reference = PREGLED
    .facts =
        Svi zrakoplovi, vozila, brodovi i protuzračna obrana obiju strana
        Okrećite i zumirajte njihove 3D modele
ref-helicopters = HELIKOPTERI
ref-vehicles = KOPNENA VOZILA
ref-ships = BRODOVI
ref-missiles = PROJEKTILI
ref-hint = Povucite za okretanje, kotačić za zum
ref-view-external = VANJSKI POGLED
ref-view-front = POGLED S PREDNJEG SJEDALA
ref-view-back = POGLED SA STRAŽNJEG SJEDALA
ref-view-side = POGLED SA SUSJEDNOG SJEDALA
ref-fishing-boat = Naoružani ribarski brod
ref-trawler = Koćarica
ref-submarine = Podmornica
menu-options = OPCIJE
    .facts =
        Igra: stil kokpita, HUD-a i avionike, automatski trim
        Grafika, glasnoća zvuka, tipke i joystick
        Spremljeno za sljedeće letove
    .short = Igra, grafika, zvuk i upravljanje
menu-download = PREUZMI
    .facts =
        Desktop igra za Windows, Linux i macOS
        S VR-om i igrom za više igrača
        Steam Deck i Steam Frame: Linux AppImage
menu-discord = DISCORD
    .facts =
        Letite zajedno, prijavite greške i dijelite misije
        Pratite razvoj
menu-quit = IZLAZ
    .facts = Izlaz na radnu površinu
menu-quit-confirm = IZAĆI IZ IGRE?
    .text = Povratak na radnu površinu.
menu-version = VERZIJA { $version }
menu-new-version = DOSTUPNA JE NOVA VERZIJA { $version }
    .facts = Otvara stranicu za preuzimanje

## Zaslon pojedinačne misije

menu-career-sortie = KARIJERNI BORBENI LET
menu-tour-sortie = { $pilot }  //  BORBENI LET { $sortie } OD { $length } U RAZDOBLJU
menu-msn = SUSTAV PLANIRANJA MISIJE  //  MSN { $seed }
menu-no-targets = Za ovo razdoblje službe nije ostao nijedan cilj
menu-plan-route = PLANIRAJ RUTU
    .facts =
        Karta ratišta s pokrivenošću neprijateljskih radara i SAM-ova
        Dodajte, pomičite i uklanjajte navigacijske točke
        Ciljevi i baza slijetanja ostaju nepromijenjeni
menu-loadout = NAORUŽANJE
    .facts =
        Odaberite teret na svakom odjeljku ili nosaču
        Počinje s naoružanjem iz briefinga
menu-generating = GENERIRANJE...
menu-back-records = Natrag na dosjee pilota
menu-back-main = Natrag na glavni izbornik
menu-new-sortie = NOVI BORBENI LET
menu-new-mission = NOVA MISIJA
    .facts =
        Izvlači drukčije ciljeve
        Zadržava sve opcije i vrijeme polaska
menu-load = UČITAJ
    .facts =
        Misije spremljene tijekom leta (izbornik: SPREMI MISIJU)
        Nastavite let od mjesta spremanja
menu-fly = LETI
    .facts = Poletite na misiju iz briefinga
menu-lined-up = POČETAK NA STAZI
    .facts =
        Uključeno: počinjete na stazi, spremni za polijetanje
        Isključeno: počinjete na stajanci i voznite do staze; pratitelji voze za vama
menu-cold-start = HLADNI START
    .facts =
        Uključeno: na stajanci je sve isključeno: pokreni motor, uključi avioniku i poravnaj INS
        Isklj.: sve uključeno i poravnano
menu-fly-vr = LETI U VR-U
    .facts =
        Ponovno pokreće igru u VR headsetu
        Leti upravo ovu misiju
    .no-mission = Prvo generirajte misiju
    .no-runtime = Nijedan OpenXR runtime (Monado, WiVRn, SteamVR) nije aktivan
menu-vr-failed = pokretanje u VR-u nije uspjelo: { $error }

## Sažetak misije

summary-theater = RATIŠTE
summary-situation = SITUACIJA
summary-mission = MISIJA
summary-opponents = PROTIVNICI
summary-time = VRIJEME
summary-weather = METEO
summary-fuel = GORIVO
summary-night = Noć
summary-day = Dan
summary-time-value = { $daytime }  polazak { $depart }
summary-weather-value = { $sky }  vid. { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Naoružanje: { $stores }
summary-intelligence = OBAVJEŠTAJNI PODACI
aircraft-rah66 =
    .facts =
        Prikriveni izvidnički helikopter
        Odjeljci: Hellfire ili Stinger
        Teško ga je vidjeti na radaru, spor ili u lebdenju
menu-ai-flight = Let UI
    .facts =
        Zrakoplovi UI
        Klasično: mlažnjaci UI lete kao po tračnicama stalnom brzinom i ne mare za projektile ispaljene na njih
        Realistično: model leta kao tvoj (potisak, otpor, granice g): oštri zaokreti i penjanje koštaju ih brzine
        Realistično: brane se od projektila koje primijete: crank s jedne strane na drugu protiv dalekih hitaca, poniranje s bakljama ili pljevom protiv bliskih
menu-terrain = Teren
    .facts =
        Reljef terena
        Klasičan: ravno tlo izvorne igre (planine ostaju)
        Realističan: valoviti brežuljci i viši visoravni; kopnene jedinice, mjesta SAM i piloti mogu se skriti iza njih
aircraft-oh58 =
    .facts =
        Naoružani izvidnički helikopter, okretan
        Nosači: Hellfire, Stinger ili kontejneri 12,7 mm
        Nišan na jarbolu, zaslon na kacigi
aircraft-ch47 =
    .facts =
        Teretni helikopter s tandemskim rotorima
        Vješa terete za opskrbu i logistiku
        Nema reaktivnog momenta: rotori se poništavaju
aircraft-c5 =
    .facts =
        Četveromotorni strateški transportni avion
        Prevozi streljivo između zračnih baza
        Težak: sporo se naginje i podiže nos
aircraft-ac130 =
    .facts =
        Bočno pucajući vatreni zrakoplov
        Topovi od 40 mm i 105 mm ciljani kontejnerom
        Kružite ulijevo da bi topovi dosegnuli cilj

menu-wind = Vjetar
wind-random = Nasumično
    .facts =
        Prema vremenu: oluje pušu najjače
        Mijenja se sa svakom novom misijom
wind-calm = Tišina
    .facts =
        0-3 kt
        Miran zrak, glatko more
wind-light = Slab
    .facts =
        5-10 kt
        Mali valovi
wind-moderate = Umjeren
    .facts =
        12-18 kt, na mahove do 25 kt
        Bijele kreste, brodovi se lagano ljuljaju
wind-strong = Jak
    .facts =
        20-30 kt, na mahove do 45 kt
        Turbulencija nisko, uzburkano more
wind-gale = Olujni
    .facts =
        32-45 kt, na mahove do 65 kt
        Jaka turbulencija, visoko more, pomične palube nosača zrakoplova
