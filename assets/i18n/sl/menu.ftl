# Glavni meni in zaslon posamezne misije (src/menu.rs).

## Bojišča (stealth_host::theater::THEATERS)

theater-libya = Libija (1986)
    .facts =
        Zaliv Sidra in libijska obala
        Doba operacije El Dorado Canyon
        Večino dni jasno puščavsko nebo
theater-persian_gulf = Perzijski zaliv (1984)
    .facts =
        Doba tankerske vojne med Iranom in Irakom
        Nad morjem in obalno puščavo
        Najjasnejše vreme med vsemi bojišči
theater-north_cape = Severni rt
    .facts =
        Arktična Norveška in polotok Kola
        Dom sovjetske severne flote
        Pogosta nizka oblačnost
theater-central_europe = Srednja Evropa
    .facts =
        Nato proti Varšavskemu paktu nad Nemčijo
        Jasno nebo le v 15 % primerov
theater-vietnam = Vietnam
    .facts =
        Območje Hanoja in Haiphonga
        Džungla in gorat teren
        Nevihte v 30 % misij
theater-middle_east = Bližnji vzhod
    .facts =
        Vzhodno Sredozemlje in Levanta
        Večinoma jasno nebo
theater-desert_storm = Puščavska nevihta
    .facts =
        Kuvajt in Irak, 1991
        Pravi bojni krst letala F-117A
        Večinoma jasno puščavsko nebo
theater-cuba = Kuba
    .facts =
        Karibsko otoško bojišče
        Pomorski in kopenski cilji
        Tropsko: nevihte v 15 % misij
theater-korea = Koreja
    .facts =
        Korejski polotok severno od DMZ
        Gorat teren
        Spremenljivo vreme, mogoče je vsako nebo
theater-ukraine = Ukrajina (2026)
    .facts =
        Vzhodna Ukrajina, Krim in južna Rusija
        Frontna črta od Harkova do Hersona gori
        Odprta kmetijska zemljišča, porušena mesta ob fronti
theater-gulf_of_finland = Finski zaliv (2027)
    .facts =
        Južna Finska, Estonija in območje Sankt Peterburga
        Na finski in estonski meji izbruhne vojna
        Tajga, jezera in sivo severno morje
theater-suwalki = Suwałški koridor (2027)
    .facts =
        Kaliningrad, severovzhodna Poljska, Litva in zahodna Belorusija
        Ruske klešče se zapirajo okoli suwałškega koridorja
        Jezera, gozdovi in obdelovalna zemlja

## Razmere (pravila spopada)

roe-0 = Hladna vojna
    .facts =
        Prikrita operacija v miru
        Najpomembneje je ostati neodkrit
        Manj sovražnih letal na patrulji
        Natančna pravila spopada so v briefingu
roe-1 = Omejena vojna
    .facts =
        Regionalni oborožen spopad
        Sovražna protizračna obramba je v pripravljenosti
        Več sovražnih letal kot v hladni vojni
roe-2 = Konvencionalna vojna
    .facts =
        Vojna polnih razsežnosti
        Vse sovražne sile so aktivne
        Več sovražnih letal kot v hladni vojni

## Vrste misij

kind-strike = Napad
    .facts =
        Uničite, fotografirajte ali dosezite kopenski cilj
        Glavni in sekundarni cilj
        Oborožitev zrak-zemlja
kind-air = Zrak-zrak
    .facts =
        Prestrezite sovražno letalo
        Transporterji, bombniki ali lovske patrulje
        Oborožitev z izstrelki zrak-zrak
kind-strike-training = Vadba napada
    .facts =
        Vadbena misija napada
        Spoznajte orožje in navigacijo
kind-air-training = Vadba zrak-zrak
    .facts =
        Vadbena misija zrak-zrak
        Spoznajte prestrezanje in izstrelke
kind-drone-defense = Obramba pred droni
    .facts =
        Samo Ukrajina, Finski zaliv in suwałški koridor
        Ustavite val napadalnih dronov Geran, preden zadane mesto ali jedrsko elektrarno
        Nato bombardirajte njihovo izstrelišče
kind-cap = Bojna zračna patrulja
    .facts =
        Nekaj minut brani letališče ali kraj pred jurišnimi letali
        Brez kopenskega cilja; rakete zrak-zrak
kind-intercept = Prestrezanje
    .facts =
        Sestreli jurišna letala, preden dosežejo svoj cilj
        Brez kopenskega cilja; rakete zrak-zrak
kind-cas = Neposredna zračna podpora
    .facts =
        Uniči skupino tankov okoli kraja ali kolono na pohodu
        Za A-10, helikopterje in vsako jurišno letalo
quick-patriot = Baterija Patriot
    .facts =
        Prevzemi konzolo baterije Patriot
        Sovražna jurišna letala napadajo letališče, ki ga varuje
quick-gepard = Gepard
    .facts =
        Prevzemi protiletalski top Gepard
        Helikopterji, letala in jurišni droni napadajo letališče, ki ga varuje
quick-drones = Poveljniški center dronov
    .facts =
        Upravljaj izvidniške, jurišne in prestrezniške drone s fronte
        Poišči in uniči sovražne topove in rakete zemlja-zrak v bližini

## Nasprotniki

opponents-0 = Novinci
    .facts =
        Neizkušene sovražne posadke
        Najlažja stopnja
opponents-1 = Redni
    .facts =
        Povprečne sovražne posadke
        Privzeta stopnja
opponents-2 = Veterani
    .facts =
        Izurjene sovražne posadke
        Več ladij in patrulj
opponents-3 = Elita
    .facts =
        Najboljši sovražni piloti in posadke SAM
        Najtežja stopnja
opponents-free = Prosti let
    .facts =
        Brez sovražnih sil, le prijateljska letala
        Letite po poti nad naključnimi kraji ali kamor želite
section-air-defences = Protizračna obramba
air-defences-none = Brez
    .facts =
        Brez položajev SAM in topov
        Nevarni so le sovražni lovci
air-defences-low = Šibka
    .facts =
        Približno polovica položajev SAM, starejši tipi
        Polovica topov
air-defences-normal = Običajna
    .facts =
        Glede na razmere in nasprotnike
        Privzeta stopnja
air-defences-high = Močna
    .facts =
        Vsi položaji SAM zasedeni, novejši tipi
        Dvakrat več topov
section-enemy-aircraft = Sovražna letala
enemy-aircraft-none = Brez
    .facts =
        Brez sovražnih lovcev
        Cilj zračne naloge vseeno leti
enemy-aircraft-low = Malo
    .facts =
        Polovica patrulj
        Največ dva alarmna vzleta
enemy-aircraft-normal = Običajna
    .facts =
        Glede na razmere in nasprotnike
        Privzeta stopnja
enemy-aircraft-high = Veliko
    .facts =
        Druga patrulja ob vsaki
        Alarmni vzleti dvakrat pogosteje
section-length = Dolžina misije
length-short = Kratka
    .facts =
        Cilji blizu oporišč
        Kratki odseki, približno polovica običajne poti
length-medium = Srednja
    .facts =
        Običajne razdalje
        Privzeta nastavitev
length-long = Dolga
    .facts =
        Oddaljena oporišča in cilji
        Dolgi odseki, približno poldruga običajna pot
section-support = Podpora
support-none = Brez
    .facts =
        Letite sami
support-wingman = Krilni piloti
    .facts =
        1 do 3 krilni piloti UI v vašem tipu letala
        Izvajajo vaše radijske ukaze
support-sead = Paket SEAD
    .facts =
        F-16 vzletijo pred vami
        HARM-i na položaje SAM na vaši poti
support-both = Krilni piloti + SEAD
    .facts =
        Krilni piloti UI in F-16 pred vami
        HARM-i na položaje SAM na vaši poti
ff-title = Prosti let
ff-summary = Nikjer ni sovražnih sil: le prijateljska letala in enote. Letite, kamor želite.
ff-objective = Predlagana pot: { $route }, nato nazaj v { $base }.

## Vreme

sky-random = Naključno
    .facts =
        Izžrebano glede na podnebje bojišča
        Spremeni se z vsako novo misijo
        Oblaki zastirajo vidno linijo obema stranema
sky-clear = Jasno
    .facts =
        Brez oblakov
        Vidljivost 40 km
        Klasično nebo dobe DOS
sky-scattered = Razpršena oblačnost
    .facts =
        Kopasti oblaki 20-45 %, spodnja meja 2500-6000 ft
        Včasih tanka višinska plast visoko zgoraj
        Vidljivost 30 km
sky-broken = Razdrobljena oblačnost
    .facts =
        Kopasti oblaki 45-70 %, spodnja meja 2000-5000 ft
        Pogosto plast kopasto-slojastih oblakov nad njimi
        Vidljivost 25 km
sky-overcast = Oblačno
    .facts =
        Slojasti oblaki 80-100 %, spodnja meja 1500-5000 ft
        Nekaj kopastih koscev pod njimi
        Vidljivost 20 km
sky-storm = Nevihta
    .facts =
        Nevihtni stolpi do 40000 ft
        Nizki slojasti in kopasti oblaki od 1000 ft
        Vidljivost 8 km
menu-random-cover = Naključna pokritost
    .facts =
        Pokritost glavne plasti oblakov se izžreba z vremenom
        Odkljukajte, da jo nastavite sami
        Glavna plast: slojasta za oblačno in nevihto, sicer kopasta
menu-cover-slider =
    .facts =
        Delež neba, ki ga pokriva glavna plast
        Brez učinka pri jasnem nebu

## Luna

moon-date = Datum misije
    .facts =
        Prava luna na datum briefinga
        Zahteva stikalo časa dneva (sodobno)
moon-0 = Mlaj
    .facts =
        Brez mesečine: črna noč, samo luči in zvezde
        Sovražni piloti vas vidijo na 2 km
moon-1 = Naraščajoči srp
    .facts = Tanka luna na večernem nebu, zaide pred polnočjo
moon-2 = Prvi krajec
    .facts = Pol osvetljena, zvečer na nebu, zaide okoli polnoči
moon-3 = Naraščajoča luna
    .facts = Svetla, na nebu od popoldneva do po polnoči
moon-4 = Polna luna
    .facts =
        Vso noč na nebu, opolnoči visoko
        Sovražni piloti vas vidijo na 4 km
moon-5 = Padajoča luna
    .facts = Svetla, vzide zvečer, na nebu do jutra
moon-6 = Zadnji krajec
    .facts = Pol osvetljena, vzide okoli polnoči
moon-7 = Padajoči srp
    .facts = Tanka luna, ki vzide pred zoro

## Letala

aircraft-f117 =
    .facts =
        Prikrito jurišno letalo
        Podzvočno, 7 g
        Kot pravo: 2 prostora, brez topa
aircraft-f117retro =
    .facts =
        F-117A iz klasične igre
        Klasična kabina, 4 prostori, top
        Rakete zrak-zrak, večji radarski odboj
aircraft-f16 =
    .facts =
        Večnamenski lovec
        Razred Mach 2, 9 g, hitro kotaljenje
        Kabina F-16 z RWR
aircraft-f22 =
    .facts =
        Nevidni lovec za prevlado v zraku
        Razred Mach 2, nadzvočno križarjenje, 9 g
        Notranji prostori za orožje, usmerjanje potiska
aircraft-fa18e =
    .facts =
        Večnamenski lovec, z letalonosilk
        Mach 1,6 – 7,5 g
        Stekleni kokpit, UFC na dotik
aircraft-ea18g =
    .facts =
        Elektronski napad, z letalonosilk
        Moti sovražne radarje za napad
        Dva sedeža: pilot in častnik za elektronsko bojevanje
aircraft-f14 =
    .facts =
        Palubni lovec za obrambo flote, dva člana posadke v tandemu
        Mach 1,9, krila s spremenljivo geometrijo, izstrelki Phoenix
        Analogni kokpit, radarski zasloni RIO
aircraft-f111 =
    .facts =
        Jurišno letalo dolgega dosega za nizko letenje, dvočlanska posadka drug ob drugem
        Mach 2, krila s spremenljivo puščico, radar za sledenje terenu
        Zabojnik Pave Tack, analogna kabina z dvema MFD
aircraft-f4e =
    .facts =
        Lovski bombnik iz obdobja Vietnama, pilot in častnik orožnih sistemov
        Mach 2,2, top M61 pod nosom
        Sparrow v štirih ležiščih pod trupom, Sidewinder
aircraft-f15e =
    .facts =
        Dvovlogovni jurišni lovec, pilot in častnik orožnih sistemov
        Mach 2,3, top M61, radar za sledenje terenu
        Bombe v vrstah na konformnih rezervoarjih, zabojniki LANTIRN
aircraft-f35c =
    .facts =
        Palubni nevidni večnamenski lovec
        Mach 1,6, 7,5 g, panoramski kokpit z zaslonom na dotik
        Notranji prostori za orožje, krilni piloni za težke tovore
aircraft-rafale =
    .facts =
        Večnamenski lovec z delta krilom in kanardi
        Mach 1,8, 9 g, top 30 mm, sledenje terenu
        Pilotska kabina z zasloni na dotik; izstrelki MICA, bombe Hammer
aircraft-typhoon =
    .facts =
        Okreten lovec s kanardi in delta krilom
        Mach 2, 9 g, top 27 mm, nadzvočni let brez dodatnega zgorevanja
        Tipke z zasloni s točkovno matriko; izstrelki Meteor in ASRAAM
aircraft-a6 =
    .facts =
        Palubno jurišno letalo za vse vremenske razmere, dva člana posadke drug ob drugem
        Podzvočno, 6,5 g, brez dodatnega zgorevanja
        Analogna kabina: VDI in radarski zasloni
aircraft-tornado =
    .facts =
        Jurišno letalo za nizko letenje
        Krila se z naraščajočo hitrostjo pomikajo nazaj
        Sodobna kabina, trije MFD
aircraft-a10 =
    .facts =
        Letalo za neposredno podporo kopenskim enotam
        Počasno in robustno, top 30 mm
        Kabina A-10C, dva MFD
aircraft-av8b =
    .facts =
        Jurišno letalo V/STOL
        Usmerjeni potisk: lebdenje, pristane kjerkoli
        Ročica šob: R / F, Shift za omejila
aircraft-uh60 =
    .facts =
        Večnamenski helikopter
        Prevaža vojake: pristanite blizu cilja
        Cyclic in collective
aircraft-ah1z =
    .facts =
        Bojni helikopter
        Topovska kupola, Hellfire, AIM-9
        Top in Hellfire sledita podu
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Dvosedežni bojni helikopter
        Topovska kupola, Hellfire, Stinger
        Drugi igralec lahko leti kot strelec
aircraft-mh60r =
    .facts =
        Protipodmorniški helikopter, z letalonosilk
        Sonarne boje, potopni sonar, MAD, Mk 54
        Drugi igralec je lahko operater senzorjev

## Razdelki in skupine

section-theater = Bojišče
section-era = Obdobje
era-native = Lastno bojišču
    .facts =
        Vsako bojišče, kot je bilo zgrajeno, v svojem letu
        Vsa letala in oborožitev
era-vietnam = Obdobje Vietnama (1960-1975)
    .facts =
        MiG-17, MiG-21 in SA-2
        F-4, A-6 in F-111: brez AMRAAM, HARM in prikritosti
era-cold-war = Hladna vojna (1976-1999)
    .facts =
        MiG-29, Flankerji in SA-10
        Prikritost, Tornado in F-16
era-modern = Sodobnost (2000-2030)
    .facts =
        Su-35, S-400 in Pancirji
        F-22, Super Hornet in NASAMS
era-any-aircraft = Katero koli letalo
    .facts =
        Letite z letali in oborožitvijo katerega koli obdobja
        Sovražnik in njegova zračna obramba ostaneta v obdobju
section-opponents = Nasprotniki
section-situation = Razmere
section-mission = Misija
section-moon = Luna
section-start-time = Čas začetka
section-weather = Vreme
section-realism = Realizem
section-tacview = Tacview
section-mission-summary = Povzetek misije
section-briefing = Briefing
group-mission = Misija
group-conditions = Pogoji
group-vehicle = Vozilo
group-simulation = Simulacija

## Možnosti misije

menu-start-random = Naključno
    .facts =
        Izžrebano z vsako novo misijo, kot v klasičnem načinu
        06:00-08:00 podnevi ali 18:00-20:00 ponoči
        Odkljukajte, da izberete uro
menu-start-slider =
    .facts =
        Ura vzleta
        Noč od 18:00 do 06:00
        Ohrani jo NOVA MISIJA
menu-crash-protection = Zaščita pred strmoglavljenjem
    .facts =
        Samodejno izravna blizu tal (podvozje uvlečeno)
        Stik s tlemi in trki niso usodni
        Izklopljeno: v tla se je vedno mogoče zabiti
menu-tacview-real-time = Telemetrija v realnem času
    .facts =
        Med letenjem pošilja let v Tacview
        V Tacview: Record > Real-Time Telemetry
        Naslov 127.0.0.1, vrata 42674 (--tacview-address)
switch-game = IGRA
switch-real = REALNO
menu-damage = Poškodbe
    .facts =
        Poškodbe od orožja
        Igra: klasične poškodbe; zadetki se seštevajo, a letala nikoli ne sestrelijo
        Realistično: zadetek izstrelka lahko uniči letalo (katapultirajte se!), poškoduje več sistemov in pogosto zaneti požar, ki ugasne ali letalo raznese
        Realistično: poškodovane krmilne ploskve vržejo letalo iz trima ali ga povzročijo nihati
menu-guidance = Vodenje
    .facts =
        Vodenje izstrelkov
        Klasično: izstrelki letijo naravnost proti cilju
        Realistično: proporcionalna navigacija do točke trka; motorji pogorijo in izstrelki jadrajo naprej ter z vsakim zavojem izgubljajo hitrost (dim samo, dokler motor gori)
        Realistično: SAM se proti oddaljenim ciljem dvignejo v lok; AIM-120 3 s leti naravnost (potegnite navzgor, da ga vržete v lok)
menu-air-defence = Protizračna obramba
    .facts =
        Protizračna obramba na nizkih višinah
        Klasično: samo položaji SAM in lovci
        Realistično: radarsko vodeni topovi ZSU-23-4 (njihov radar vas vidi kot radar SAM) in protiletalske baterije S-60 varujejo letališča in cilje; ekipe MANPADS v mestih izstreljujejo SA-14 na vse, kar vidijo
        Nizko letenje nad branjenimi kraji postane nevarno; bombe in topovi uničijo topove

## Glavni zaslon

menu-title = STEALTH MISSION 89
menu-subtitle = SISTEM ZA NAČRTOVANJE MISIJ
menu-single-mission = POSAMEZNA MISIJA
    .facts =
        Ena misija na bojišču po vaši izbiri
        Izberite možnosti, načrtujte pot in oborožitev
menu-career = KARIERA
    .facts =
        Dosjeji pilotov: čin, odlikovanja, bojni leti
        Doba službovanja: 12 bojnih letov na enem bojišču
        Kar uničite, ostane uničeno
menu-campaign = DINAMIČNA KAMPANJA
    .facts =
        Dinamična kampanja v realnem času
        Zavzemite sovražnikova mesta in letališča
        Misije iz žive situacije
menu-multiplayer = VEČIGRALSKI NAČIN
    .facts = Sodelovanje v dinamični kampanji
    .join = Pridružite se strežniku na javnem seznamu
    .host = Pridružite se strežniku ali gostite kampanjo in letite v njej
menu-reference = PREGLED
    .facts =
        Vsa letala, vozila, ladje in zračna obramba obeh strani
        Vrtite in približajte njihove 3D-modele
ref-helicopters = HELIKOPTERJI
ref-vehicles = KOPENSKA VOZILA
ref-ships = LADJE
ref-missiles = IZSTRELKI
ref-hint = Vlecite za vrtenje, drsajte za povečavo
ref-view-external = ZUNANJI POGLED
ref-view-front = POGLED S SPREDNJEGA SEDEŽA
ref-view-back = POGLED Z ZADNJEGA SEDEŽA
ref-view-side = POGLED S SOSEDNJEGA SEDEŽA
ref-fishing-boat = Oborožen ribiški čoln
ref-trawler = Vlečna ribiška ladja
ref-submarine = Podmornica
menu-options = MOŽNOSTI
    .facts =
        Igra: slog kabine, HUD in avionike, samodejni trim
        Grafika, glasnosti zvoka, dodelitve tipk in joysticka
        Shranjeno za naslednje lete
    .short = Igra, grafika, zvok in krmiljenje
menu-download = PRENOS
    .facts =
        Namizna igra za Windows, Linux in macOS
        Z VR in večigralskim načinom
        Steam Deck in Steam Frame: Linux AppImage
menu-discord = DISCORD
    .facts =
        Letite skupaj, prijavite napake in delite misije
        Spremljajte razvoj
menu-quit = IZHOD
    .facts = Izhod na namizje
menu-quit-confirm = ZAPUSTITI IGRO?
    .text = Nazaj na namizje.
menu-version = RAZLIČICA { $version }
menu-new-version = NA VOLJO JE NOVA RAZLIČICA { $version }
    .facts = Odpre stran za prenos

## Zaslon posamezne misije

menu-career-sortie = BOJNI LET KARIERE
menu-tour-sortie = { $pilot }  //  BOJNI LET { $sortie } OD { $length } V DOBI SLUŽBOVANJA
menu-msn = SISTEM ZA NAČRTOVANJE MISIJ  //  MSN { $seed }
menu-no-targets = V tej dobi službovanja ni ostalo nobenega cilja
menu-plan-route = NAČRTUJ POT
    .facts =
        Zemljevid bojišča s sovražnim radarskim in SAM pokritjem
        Dodajte, premaknite in odstranite navigacijske točke
        Cilji in pristajalna baza ostanejo nespremenjeni
menu-loadout = OBOROŽITEV
    .facts =
        Izberite oborožitev na vsakem prostoru ali pilonu
        Začne z orožjem iz briefinga
menu-generating = USTVARJANJE...
menu-back-records = Nazaj na dosjeje pilotov
menu-back-main = Nazaj v glavni meni
menu-new-sortie = NOV BOJNI LET
menu-new-mission = NOVA MISIJA
    .facts =
        Izžreba drugačne cilje
        Ohrani vse možnosti in čas začetka
menu-load = NALOŽI
    .facts =
        Misije, shranjene med letom (meni: SHRANI MISIJO)
        Letite naprej od mesta shranjevanja
menu-fly = LETI
    .facts = Vzletite na misijo iz briefinga
menu-lined-up = ZAČETEK NA STEZI
    .facts =
        Vklopljeno: začnete na stezi, pripravljeni za vzlet
        Izklopljeno: začnete na ploščadi in voznite do steze; krilni piloti vozijo za vami
menu-cold-start = HLADEN ZAGON
    .facts =
        Vklopljeno: na ploščadi je vse izklopljeno: zaženi motor, vklopi avioniko in poravnaj INS
        Izklop: vse vklopljeno in poravnano
menu-fly-vr = LETI V VR
    .facts =
        Ponovno zažene igro v očalih VR
        Leti natanko to misijo
    .no-mission = Najprej ustvarite misijo
    .no-runtime = Noben izvajalnik OpenXR (Monado, WiVRn, SteamVR) ni aktiven
menu-vr-failed = zagon v VR ni uspel: { $error }

## Povzetek misije

summary-theater = BOJIŠČE
summary-situation = RAZMERE
summary-mission = MISIJA
summary-opponents = NASPROTNIKI
summary-time = ČAS
summary-weather = VREME
summary-fuel = GORIVO
summary-night = Noč
summary-day = Dan
summary-time-value = { $daytime }  odhod { $depart }
summary-weather-value = { $sky }  vid. { $vis } km
summary-fuel-value = { $fuel } lb
summary-armament = Oborožitev: { $stores }
summary-intelligence = OBVEŠČEVALNI PODATKI
aircraft-rah66 =
    .facts =
        Prikriti izvidniški helikopter
        Predali: Hellfire ali Stinger
        Težko viden na radarju, počasen ali v lebdenju
menu-ai-flight = Let UI
    .facts =
        Letala UI
        Klasično: reaktivci UI letijo kot po tirih s stalno hitrostjo in ne menijo za izstrelke, izstreljene nanje
        Realistično: model letenja, kot je tvoj (potisk, upor, meje g): ostri zavoji in vzpenjanje jih stanejo hitrosti
        Realistično: branijo se pred izstrelki, ki jih opazijo: crank z ene strani na drugo proti oddaljenim strelom, strmoglav umik z bakljami ali plevami proti bližnjim
menu-terrain = Teren
    .facts =
        Relief terena
        Klasičen: ravna tla izvirne igre (gore ostanejo)
        Realističen: valoviti griči in višje planote; kopenske enote, mesta SAM in piloti se lahko skrijejo za njimi
aircraft-oh58 =
    .facts =
        Oboroženi izvidniški helikopter, okreten
        Nosilci: Hellfire, Stinger ali kontejnerji 12,7 mm
        Merilnik na jamboru, zaslon na čeladi
aircraft-ch47 =
    .facts =
        Tovorni helikopter s tandemskima rotorjema
        Obesi tovore za oskrbo in logistiko
        Brez reakcijskega momenta: rotorja se izničita
aircraft-c5 =
    .facts =
        Štirimotorno strateško transportno letalo
        Prevaža strelivo med letalskimi bazami
        Težko: počasi se nagiba in dviguje nos
aircraft-ac130 =
    .facts =
        Bočno strelsko ognjeno letalo
        Topova 40 mm in 105 mm, merjena s kontejnerjem
        Krožite levo, da topovi dosežejo cilj

menu-wind = Veter
wind-random = Naključno
    .facts =
        Glede na vreme: nevihte pihajo najmočneje
        Spremeni se z vsako novo misijo
wind-calm = Brezvetrje
    .facts =
        0-3 kt
        Mirn zrak, gladko morje
wind-light = Šibek
    .facts =
        5-10 kt
        Majhni valovi
wind-moderate = Zmeren
    .facts =
        12-18 kt, sunki do 25 kt
        Bele penaste krone, ladje se rahlo zibljejo
wind-strong = Močan
    .facts =
        20-30 kt, sunki do 45 kt
        Turbulenca nizko, razburkano morje
wind-gale = Vihar
    .facts =
        32-45 kt, sunki do 65 kt
        Močna turbulenca, visoki valovi, premikajoče se palube letalonosilk
