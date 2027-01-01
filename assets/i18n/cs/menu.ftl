# Hlavní nabídka a obrazovka jednotlivé mise (src/menu.rs).

## Operační prostory (stealth_host::theater::THEATERS)

theater-libya = Libye (1986)
    .facts =
        Zátoka Velká Syrta a libyjské pobřeží
        Doba operace El Dorado Canyon
        Většinou jasná pouštní obloha
theater-persian_gulf = Perský záliv (1984)
    .facts =
        Doba tankerové války mezi Íránem a Irákem
        Nad mořem a pobřežní pouští
        Nejjasnější počasí ze všech operačních prostorů
theater-north_cape = Nordkapp
    .facts =
        Arktické Norsko a poloostrov Kola
        Domovina sovětské Severní flotily
        Časté nízké zatažení
theater-central_europe = Střední Evropa
    .facts =
        NATO proti Varšavské smlouvě nad Německem
        Jasná obloha jen v 15 % případů
theater-vietnam = Vietnam
    .facts =
        Oblast Hanoje a Haiphongu
        Džungle a horský terén
        Bouřky u 30 % misí
theater-middle_east = Blízký východ
    .facts =
        Východní Středomoří a Levanta
        Většinou jasná obloha
theater-desert_storm = Pouštní bouře
    .facts =
        Kuvajt a Irák, 1991
        Skutečný bojový debut F-117A
        Většinou jasná pouštní obloha
theater-cuba = Kuba
    .facts =
        Karibský ostrovní operační prostor
        Námořní a pozemní cíle
        Tropy: bouřky u 15 % misí
theater-korea = Korea
    .facts =
        Korejský poloostrov severně od DMZ
        Hornatý terén
        Proměnlivé počasí, možná je jakákoli obloha
theater-ukraine = Ukrajina (2026)
    .facts =
        Východní Ukrajina, Krym a jih Ruska
        Frontová linie od Charkova po Cherson hoří
        Otevřená pole, zničená města na frontě
theater-gulf_of_finland = Finský záliv (2027)
    .facts =
        Jižní Finsko, Estonsko a okolí Petrohradu
        Na finské a estonské hranici vypuká válka
        Tajga, jezera a šedé severní moře
theater-suwalki = Suwalský koridor (2027)
    .facts =
        Kaliningrad, severovýchodní Polsko, Litva a západní Bělorusko
        Ruská kleště se svírají kolem Suwalského koridoru
        Jezera, lesy a pole

## Situace (pravidla nasazení)

roe-0 = Studená válka
    .facts =
        Skrytá operace v době míru
        Nejvíce záleží na tom, aby vás nikdo neodhalil
        Méně nepřátelských letounů na hlídce
        Přesná pravidla nasazení jsou v briefingu
roe-1 = Omezená válka
    .facts =
        Regionální ozbrojený konflikt
        Nepřátelská protivzdušná obrana v pohotovosti
        Více nepřátelských letounů než ve studené válce
roe-2 = Konvenční válka
    .facts =
        Válka v plném rozsahu
        Všechny nepřátelské síly jsou aktivní
        Více nepřátelských letounů než ve studené válce

## Druhy misí

kind-strike = Úder
    .facts =
        Zničit, vyfotografovat nebo zasáhnout pozemní cíl
        Hlavní a vedlejší cíl
        Výzbroj vzduch-země
kind-air = Vzduch-vzduch
    .facts =
        Zachytit nepřátelský letoun
        Transportní letouny, bombardéry nebo stíhací hlídky
        Výzbroj střel vzduch-vzduch
kind-strike-training = Trénink úderu
    .facts =
        Cvičná úderná mise
        Naučte se zbraně a navigaci
kind-air-training = Trénink vzduch-vzduch
    .facts =
        Cvičná mise vzduch-vzduch
        Naučte se zachycení a střely
kind-drone-defense = Obrana proti dronům
    .facts =
        Pouze Ukrajina, Finský záliv a Suwalský koridor
        Zastavit vlnu útočných dronů Geran dřív, než zasáhnou město nebo jadernou elektrárnu
        Poté bombardovat jejich odpalovací stanoviště
kind-cap = Bojová hlídka
    .facts =
        Několik minut braňte letiště nebo místo před nálety bitevních letounů
        Bez pozemního cíle; střely vzduch-vzduch
kind-intercept = Přepad
    .facts =
        Sestřelte útočící letouny dřív, než dosáhnou cíle
        Bez pozemního cíle; střely vzduch-vzduch
kind-cas = Přímá letecká podpora
    .facts =
        Zničte skupinu tanků kolem místa nebo kolonu na pochodu
        Pro A-10, vrtulníky a každý bitevní letoun
quick-patriot = Baterie Patriot
    .facts =
        Obsaď konzoli baterie Patriot
        Nepřátelské bitevní letouny útočí na letiště, které chrání
quick-gepard = Gepard
    .facts =
        Obsaď protiletadlový kanón Gepard
        Vrtulníky, letouny a útočné drony útočí na letiště, které chrání
quick-drones = Velitelské centrum dronů
    .facts =
        Řiď průzkumné, útočné a záchytné drony z fronty
        Najdi a znič nepřátelské kanóny a protiletadlové rakety poblíž

## Protivníci

opponents-0 = Nezkušení
    .facts =
        Nezkušené nepřátelské posádky
        Nejsnazší nastavení
opponents-1 = Běžní
    .facts =
        Průměrné nepřátelské posádky
        Výchozí nastavení
opponents-2 = Veteráni
    .facts =
        Zkušené nepřátelské posádky
        Více lodí a hlídek
opponents-3 = Elita
    .facts =
        Nejlepší nepřátelští piloti a posádky SAM
        Nejtěžší nastavení
opponents-free = Volný let
    .facts =
        Žádné nepřátelské síly, jen spojenecká letadla
        Trasa přes náhodná místa, nebo kamkoli chcete
section-air-defences = Protivzdušná obrana
air-defences-none = Žádná
    .facts =
        Žádná stanoviště SAM ani kanóny
        Hrozbou jsou jen nepřátelské stíhačky
air-defences-low = Slabá
    .facts =
        Asi polovina stanovišť SAM, starší typy
        Poloviční počet kanónů
air-defences-normal = Normální
    .facts =
        Podle situace a protivníků
        Výchozí nastavení
air-defences-high = Silná
    .facts =
        Všechna stanoviště SAM obsazená, novější typy
        Dvojnásobek kanónů
section-enemy-aircraft = Nepřátelské letouny
enemy-aircraft-none = Žádná
    .facts =
        Žádné nepřátelské stíhačky
        Cíl vzdušné mise přesto letí
enemy-aircraft-low = Málo
    .facts =
        Poloviční počet hlídek
        Nejvýše dva poplachové starty
enemy-aircraft-normal = Normální
    .facts =
        Podle situace a protivníků
        Výchozí nastavení
enemy-aircraft-high = Hodně
    .facts =
        Druhá hlídka vedle každé
        Poplachové starty dvakrát častěji
section-length = Délka mise
length-short = Krátká
    .facts =
        Cíle blízko základen
        Krátké úseky, asi polovina obvyklé trasy
length-medium = Střední
    .facts =
        Obvyklé vzdálenosti
        Výchozí nastavení
length-long = Dlouhá
    .facts =
        Vzdálené základny a cíle
        Dlouhé úseky, asi jedenapůlnásobek obvyklé trasy
section-support = Podpora
support-none = Žádná
    .facts =
        Letíte sami
support-wingman = Wingmani
    .facts =
        1 až 3 AI wingmani ve vašem typu letounu
        Plní vaše rádiové rozkazy
support-sead = Balík SEAD
    .facts =
        F-16 startují před vámi
        HARMy na stanoviště SAM na vaší trase
support-both = Wingmani + SEAD
    .facts =
        AI wingmani a F-16 před vámi
        HARMy na stanoviště SAM na vaší trase
ff-title = Volný let
ff-summary = Nikde žádné nepřátelské síly: jen spojenecká letadla a jednotky. Leťte, kam chcete.
ff-objective = Navržená trasa: { $route }, pak zpět na { $base }.

## Počasí

sky-random = Náhodné
    .facts =
        Losuje se podle podnebí operačního prostoru
        Mění se s každou novou misí
        Oblaka brání ve výhledu oběma stranám
sky-clear = Jasno
    .facts =
        Bez oblačnosti
        Dohlednost 40 km
        Klasická obloha z éry DOSu
sky-scattered = Polojasno
    .facts =
        Kupovitá oblačnost 20-45 %, základna 2 500-6 000 ft
        Občas tenká vysoká oblačnost altostratus
        Dohlednost 30 km
sky-broken = Oblačno
    .facts =
        Kupovitá oblačnost 45-70 %, základna 2 000-5 000 ft
        Často vrstva stratocumulů nad ní
        Dohlednost 25 km
sky-overcast = Zataženo
    .facts =
        Stratus 80-100 %, základna 1 500-5 000 ft
        Pod ním několik cárů kupovité oblačnosti
        Dohlednost 20 km
sky-storm = Bouřka
    .facts =
        Věže cumulonimbů až do 40 000 ft
        Nízký stratus a kupovitá oblačnost od 1 000 ft
        Dohlednost 8 km
menu-random-cover = Náhodná oblačnost
    .facts =
        Pokrytí hlavní vrstvy se losuje podle počasí
        Zrušte zaškrtnutí a nastavte si je sami
        Hlavní vrstva: stratus při zatažení a bouřce, jinak kupovitá oblačnost
menu-cover-slider =
    .facts =
        Podíl oblohy, který hlavní vrstva pokrývá
        Na jasnou oblohu nemá vliv

## Měsíc

moon-date = Datum mise
    .facts =
        Skutečný měsíc v den briefingu
        Vyžaduje přepínač denní doby (moderní)
moon-0 = Nov
    .facts =
        Žádný měsíční svit: černá noc, jen světla a hvězdy
        Nepřátelští piloti vás uvidí ze 2 km
moon-1 = Dorůstající srpek
    .facts = Tenký měsíc na večerní obloze, zapadá před půlnocí
moon-2 = První čtvrť
    .facts = Z poloviny osvětlený, večer nad obzorem, zapadá kolem půlnoci
moon-3 = Dorůstající měsíc
    .facts = Jasný, nad obzorem od odpoledne až po půlnoc
moon-4 = Úplněk
    .facts =
        Nad obzorem celou noc, o půlnoci vysoko
        Nepřátelští piloti vás uvidí ze 4 km
moon-5 = Ubývající měsíc
    .facts = Jasný, vychází večer, svítí do rána
moon-6 = Poslední čtvrť
    .facts = Z poloviny osvětlený, vychází kolem půlnoci
moon-7 = Ubývající srpek
    .facts = Tenký měsíc vycházející před úsvitem

## Letouny

aircraft-f117 =
    .facts =
        Útočný letoun stealth
        Podzvukový, 7 g
        Jako skutečný: 2 šachty, bez kanónu
aircraft-f117retro =
    .facts =
        F-117A z klasické hry
        Klasický kokpit, 4 šachty, kanón
        Střely vzduch-vzduch, větší radarový odraz
aircraft-f16 =
    .facts =
        Víceúčelová stíhačka
        Třída Mach 2, 9 g, rychlé klonění
        Kokpit F-16 s RWR
aircraft-f22 =
    .facts =
        Stealth stíhačka pro vzdušnou převahu
        Třída Mach 2, supercruise, 9 g
        Vnitřní pumovnice, vektorování tahu
aircraft-fa18e =
    .facts =
        Víceúčelová stíhačka, z letadlových lodí
        Mach 1,6 – 7,5 g
        Skleněný kokpit, dotykový UFC
aircraft-ea18g =
    .facts =
        Elektronický útok, z letadlových lodí
        Ruší nepřátelské radiolokátory pro úder
        Dvě sedadla: pilot a důstojník elektronického boje
aircraft-f14 =
    .facts =
        Palubní stíhač pro obranu flotily, dva členové posádky za sebou
        Mach 1,9, křídla s měnitelnou geometrií, střely Phoenix
        Analogový kokpit, radarové obrazovky RIO
aircraft-f111 =
    .facts =
        Dálkový úderný letoun pro malé výšky, dvoučlenná posádka vedle sebe
        Mach 2, měnitelná geometrie křídel, radar pro sledování terénu
        Kontejner Pave Tack, analogový kokpit se dvěma MFD
aircraft-f4e =
    .facts =
        Stíhací bombardér z éry Vietnamu, pilot a operátor zbraňových systémů
        Mach 2,2, kanón M61 pod přídí
        Sparrow ve čtyřech lůžkách pod trupem, Sidewinder
aircraft-f15e =
    .facts =
        Dvouúčelový úderný stíhací letoun, pilot a operátor zbraňových systémů
        Mach 2,3, kanón M61, radar pro sledování terénu
        Pumy v řadách na konformních nádržích, kontejnery LANTIRN
aircraft-f35c =
    .facts =
        Palubní víceúčelová stealth stíhačka
        Mach 1,6, 7,5 g, panoramatický dotykový kokpit
        Vnitřní pumovnice, křídlové pylony pro těžké náklady
aircraft-rafale =
    .facts =
        Víceúčelový stíhač s delta křídlem a kachními plochami
        Mach 1,8, 9 g, kanón 30 mm, sledování terénu
        Kokpit s dotykovými displeji; střely MICA, pumy Hammer
aircraft-typhoon =
    .facts =
        Obratný stíhací letoun s kachními plochami a delta křídlem
        Mach 2, 9 g, 27mm kanón, nadzvukový let bez přídavného spalování
        Tlačítka s maticovými displeji; střely Meteor a ASRAAM
aircraft-a6 =
    .facts =
        Palubní útočný letoun do každého počasí, dva členové posádky vedle sebe
        Podzvukový, 6,5 g, bez přídavného spalování
        Analogový kokpit: VDI a radarové obrazovky
aircraft-tornado =
    .facts =
        Útočný letoun pro nízké výšky
        Natáčecí křídla se sklápějí s rychlostí
        Moderní kokpit, tři MFD
aircraft-a10 =
    .facts =
        Letoun blízké letecké podpory
        Pomalý a odolný, kanón 30 mm
        Kokpit A-10C, dvě MFD
aircraft-av8b =
    .facts =
        Bitevní letoun V/STOL
        Vektorování tahu: visení, přistání kdekoli
        Páka trysek: R / F, Shift pro dorazy
aircraft-uh60 =
    .facts =
        Víceúčelový vrtulník
        Vysazuje vojáky: přistaňte poblíž cíle
        Cyklická a kolektivní páka
aircraft-ah1z =
    .facts =
        Bitevní vrtulník
        Kanón ve věži, Hellfire, AIM-9
        Kanón a Hellfire sledují kontejner
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Bitevní vrtulník, dvoumístný
        Kanón ve věži, Hellfire, Stinger
        Druhý hráč může letět jako střelec
aircraft-mh60r =
    .facts =
        Protiponorkový vrtulník, z letadlových lodí
        Sonarové bóje, ponorný sonar, MAD, Mk 54
        Druhý hráč může být operátorem senzorů

## Sekce a skupiny

section-theater = Operační prostor
section-era = Éra
era-native = Vlastní prostoru
    .facts =
        Každý operační prostor tak, jak byl postaven, ve svém roce
        Všechna letadla a výzbroj
era-vietnam = Éra Vietnamu (1960-1975)
    .facts =
        MiG-17, MiG-21 a SA-2
        F-4, A-6 a F-111: žádné AMRAAM, HARM ani stealth
era-cold-war = Studená válka (1976-1999)
    .facts =
        MiG-29, Flankery a SA-10
        Stealth, Tornado a F-16
era-modern = Současnost (2000-2030)
    .facts =
        Su-35, S-400 a Pancíře
        F-22, Super Hornet a NASAMS
era-any-aircraft = Jakékoli letadlo
    .facts =
        Létat s letadly a výzbrojí jakékoli éry
        Nepřítel a jeho protivzdušná obrana zůstávají v éře
section-opponents = Protivníci
section-situation = Situace
section-mission = Mise
section-moon = Měsíc
section-start-time = Čas startu
section-weather = Počasí
section-realism = Realismus
section-tacview = Tacview
section-mission-summary = Shrnutí mise
section-briefing = Briefing
group-mission = Mise
group-conditions = Podmínky
group-vehicle = Stroj
group-simulation = Simulace

## Možnosti mise

menu-start-random = Náhodně
    .facts =
        Losuje se s každou novou misí, jako v klasickém režimu
        06:00-08:00 ve dne nebo 18:00-20:00 v noci
        Zrušte zaškrtnutí a zvolte hodinu
menu-start-slider =
    .facts =
        Čas vzletu
        Noc od 18:00 do 06:00
        Zachová se při NOVÉ MISI
menu-crash-protection = Ochrana před nárazem
    .facts =
        U země automaticky přejde do stoupání (podvozek zasunut)
        Dotyk se zemí a srážky nejsou smrtelné
        Vypnuto: do země lze vždy narazit
menu-tacview-real-time = Telemetrie v reálném čase
    .facts =
        Posílá let do Tacview, zatímco letíte
        V Tacview: Record > Real-Time Telemetry
        Adresa 127.0.0.1, port 42674 (--tacview-address)
switch-game = HRA
switch-real = REÁLNĚ
menu-damage = Poškození
    .facts =
        Poškození zbraněmi
        Hra: klasické poškození; zásahy se sčítají, ale letoun nikdy nesestřelí
        Reálně: zásah střelou může letoun zničit (katapultujte se!), poškodí více systémů a často způsobí požár, který vyhasne nebo letoun roztrhne
        Reálně: poškozená kormidla vyvedou letoun z trimu nebo způsobí kmitání
menu-guidance = Navádění
    .facts =
        Navádění střel
        Klasické: střely letí přímo na cíl
        Reálně: proporcionální navigace do bodu srážky; motory dohoří a střely klouzají dál a v každé zatáčce ztrácejí rychlost (kouř jen při hoření motoru)
        Reálně: SAM stoupají obloukem proti vzdáleným cílům; AIM-120 letí 3 s rovně (přitáhněte a vrhněte ji obloukem)
menu-air-defence = Protivzdušná obrana
    .facts =
        Protivzdušná obrana v nízkých výškách
        Klasické: jen stanoviště SAM a stíhačky
        Reálně: radarem naváděné kanóny ZSU-23-4 (jejich radar vás vidí jako radar SAM) a flakové baterie S-60 hlídají letiště a cíle; týmy MANPADS ve městech pálí střelami SA-14 na to, co vidí
        Let nízko nad hájenými místy se stává nebezpečným; bomby a kanóny je ničí

## Hlavní obrazovka

menu-title = STEALTH MISSION 89
menu-subtitle = SYSTÉM PLÁNOVÁNÍ MISÍ
menu-single-mission = JEDNOTLIVÁ MISE
    .facts =
        Jedna mise v operačním prostoru podle vašeho výběru
        Zvolte možnosti, naplánujte trasu a výzbroj
menu-career = KARIÉRA
    .facts =
        Záznamy pilota: hodnost, vyznamenání, bojové lety
        Doba služby: 12 bojových letů v jednom operačním prostoru
        Co zničíte, zůstane zničené
menu-campaign = DYNAMICKÁ KAMPAŇ
    .facts =
        Dynamická kampaň v reálném čase
        Dobývejte nepřátelská města a letiště
        Mise podle živé situace
menu-multiplayer = MULTIPLAYER
    .facts = Koop v dynamické kampani
    .join = Připojit se k serveru z veřejného seznamu
    .host = Připojit se k serveru, nebo vytvořit kampaň a létat v ní
menu-reference = PŘEHLED
    .facts =
        Všechna letadla, vozidla, lodě a protivzdušná obrana obou stran
        Otáčejte a přibližujte jejich 3D modely
ref-helicopters = VRTULNÍKY
ref-vehicles = POZEMNÍ VOZIDLA
ref-ships = LODĚ
ref-missiles = ŘÍZENÉ STŘELY
ref-hint = Tažením otáčejte, kolečkem přibližujte
ref-view-external = VNĚJŠÍ POHLED
ref-view-front = POHLED Z PŘEDNÍHO SEDADLA
ref-view-back = POHLED ZE ZADNÍHO SEDADLA
ref-view-side = POHLED Z VEDLEJŠÍHO SEDADLA
ref-fishing-boat = Ozbrojený rybářský člun
ref-trawler = Trawler
ref-submarine = Ponorka
menu-options = NASTAVENÍ
    .facts =
        Hra: styl kokpitu, HUD a avioniky, automatický trim
        Grafika, hlasitost zvuku, přiřazení kláves a joysticku
        Uloženo pro další lety
    .short = Hra, grafika, zvuk a ovládání
menu-download = STÁHNOUT
    .facts =
        Desktopová hra pro Windows, Linux a macOS
        S podporou VR a multiplayeru
        Steam Deck a Steam Frame: Linux AppImage
menu-discord = DISCORD
    .facts =
        Létejte společně, hlaste chyby a sdílejte mise
        Sledujte vývoj
menu-quit = KONEC
    .facts = Ukončit do systému
menu-quit-confirm = UKONČIT HRU?
    .text = Zpět na plochu.
menu-version = VERZE { $version }
menu-new-version = K DISPOZICI JE NOVÁ VERZE { $version }
    .facts = Otevře stránku ke stažení

## Obrazovka jednotlivé mise

menu-career-sortie = BOJOVÝ LET KARIÉRY
menu-tour-sortie = { $pilot }  //  BOJOVÝ LET { $sortie } Z { $length }
menu-msn = SYSTÉM PLÁNOVÁNÍ MISÍ  //  MSN { $seed }
menu-no-targets = Pro tuto dobu služby nezbyly žádné cíle
menu-plan-route = NAPLÁNOVAT TRASU
    .facts =
        Mapa operačního prostoru s pokrytím nepřátelských radarů a SAM
        Přidávejte, posouvejte a odstraňujte navigační body
        Cíle a základna přistání zůstávají pevné
menu-loadout = VÝZBROJ
    .facts =
        Zvolte výzbroj na každé šachtě nebo pylonu
        Začíná se zbraněmi z briefingu
menu-generating = GENEROVÁNÍ...
menu-back-records = Zpět na záznamy pilotů
menu-back-main = Zpět do hlavní nabídky
menu-new-sortie = NOVÝ BOJOVÝ LET
menu-new-mission = NOVÁ MISE
    .facts =
        Vylosuje jiné cíle
        Zachová všechna nastavení a čas startu
menu-load = NAČÍST
    .facts =
        Mise uložené za letu (nabídka: ULOŽIT MISI)
        Pokračujte odtud, kde byly uloženy
menu-fly = LETĚT
    .facts = Vzlétnout na zadanou misi
menu-lined-up = START NA DRÁZE
    .facts =
        Zapnuto: začnete na dráze, připraveni ke vzletu
        Vypnuto: začnete na odbavovací ploše a pojíždíte na dráhu; wingmani pojíždějí za vámi
menu-cold-start = STUDENÝ START
    .facts =
        Zap.: na stojánce je vše vypnuté: spusťte motor, zapněte avioniku a vyrovnejte INS
        Vyp.: vše zapnuto a srovnáno
menu-fly-vr = LETĚT VE VR
    .facts =
        Restartuje hru v headsetu VR
        Poletíte přesně tuto misi
    .no-mission = Nejdřív vygenerujte misi
    .no-runtime = Není aktivní žádný runtime OpenXR (Monado, WiVRn, SteamVR)
menu-vr-failed = nepodařilo se spustit ve VR: { $error }

## Shrnutí mise

summary-theater = OPERAČNÍ PROSTOR
summary-situation = SITUACE
summary-mission = MISE
summary-opponents = PROTIVNÍCI
summary-time = ČAS
summary-weather = POČASÍ
summary-fuel = PALIVO
summary-night = Noc
summary-day = Den
summary-time-value = { $daytime }  odlet { $depart }
summary-weather-value = { $sky }  dohl. { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Výzbroj: { $stores }
summary-intelligence = ZPRAVODAJSKÉ INFORMACE
aircraft-rah66 =
    .facts =
        Stealth průzkumný vrtulník
        Pumovnice: Hellfire nebo Stinger
        Těžko viditelný na radaru, pomalý nebo ve visení
menu-ai-flight = Let AI
    .facts =
        Letadla AI
        Klasické: proudové stroje AI létají jako po kolejích stálou rychlostí a ignorují střely vypálené na ně
        Reálně: letový model jako tvůj (tah, odpor, limity g): ostré zatáčky a stoupání je stojí rychlost
        Reálně: brání se střelám, které zpozorují: crank ze strany na stranu proti vzdáleným výstřelům, střemhlavý únik se světlicemi nebo plevami proti blízkým
menu-terrain = Terén
    .facts =
        Reliéf terénu
        Klasický: plochá zem původní hry (hory zůstávají)
        Realistický: zvlněné pahorkatiny a vyšší vysočiny; pozemní jednotky, stanoviště SAM i piloti se za nimi mohou skrýt
aircraft-oh58 =
    .facts =
        Ozbrojený průzkumný vrtulník, hbitý
        Závěsníky: Hellfire, Stinger nebo kontejnery 12,7 mm
        Zaměřovač na stožáru, displej v přilbě
aircraft-ch47 =
    .facts =
        Nákladní vrtulník s tandemovými rotory
        Zavěšuje náklady zásobování a logistiky
        Žádný reakční moment: rotory se ruší
aircraft-c5 =
    .facts =
        Čtyřmotorový strategický transportní letoun
        Vozí munici mezi leteckými základnami
        Těžký: pomalu se naklání i zvedá příď
aircraft-ac130 =
    .facts =
        Bočně střílející palebný letoun
        Kanóny 40 mm a 105 mm mířené kontejnerem
        Kroužete vlevo, aby kanóny dosáhly

menu-wind = Vítr
wind-random = Náhodný
    .facts =
        Podle počasí: bouřky foukají nejsilněji
        Mění se s každou novou misí
wind-calm = Bezvětří
    .facts =
        0-3 kt
        Klidný vzduch, hladké moře
wind-light = Slabý
    .facts =
        5-10 kt
        Malé vlny
wind-moderate = Mírný
    .facts =
        12-18 kt, v nárazech až 25 kt
        Bílé hřebeny vln, lodě se mírně kolébají
wind-strong = Silný
    .facts =
        20-30 kt, v nárazech až 45 kt
        Turbulence nízko nad zemí, rozbouřené moře
wind-gale = Vichřice
    .facts =
        32-45 kt, v nárazech až 65 kt
        Silná turbulence, vysoké vlny, pohyblivé paluby letadlových lodí
