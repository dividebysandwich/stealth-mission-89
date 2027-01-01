# A főmenü és az egyedi küldetés képernyő (src/menu.rs).

## Hadszínterek (stealth_host::theater::THEATERS)

theater-libya = Líbia (1986)
    .facts =
        A Szidra-öböl és a líbiai part
        Az El Dorado Canyon hadművelet kora
        Legtöbbször tiszta sivatagi égbolt
theater-persian_gulf = Perzsa-öböl (1984)
    .facts =
        Az iráni-iraki tankerháború kora
        Tenger és tengerparti sivatag felett
        Az összes hadszíntér közül a legtisztább időjárás
theater-north_cape = Északi-fok
    .facts =
        Sarkvidéki Norvégia és a Kola-félsziget
        A szovjet Északi Flotta otthona
        Gyakori alacsony felhőzet
theater-central_europe = Közép-Európa
    .facts =
        NATO a Varsói Szerződés ellen Németország felett
        Az idő csak 15%-ában tiszta az ég
theater-vietnam = Vietnam
    .facts =
        Hanoi és Haiphong térsége
        Dzsungel és hegyvidék
        A küldetések 30%-ában zivatar
theater-middle_east = Közel-Kelet
    .facts =
        A Földközi-tenger keleti medencéje és a Levante
        Többnyire tiszta égbolt
theater-desert_storm = Sivatagi vihar
    .facts =
        Kuvait és Irak, 1991
        Az F-117A valódi harci bemutatkozása
        Többnyire tiszta sivatagi égbolt
theater-cuba = Kuba
    .facts =
        Karib-tengeri szigeti hadszíntér
        Tengeri és szárazföldi célpontok
        Trópusi: a küldetések 15%-ában vihar
theater-korea = Korea
    .facts =
        A Koreai-félsziget a DMZ-től északra
        Hegyvidéki terep
        Változékony időjárás, bármilyen égbolt előfordulhat
theater-ukraine = Ukrajna (2026)
    .facts =
        Kelet-Ukrajna, a Krím és Dél-Oroszország
        A frontvonal Harkivtól Herszonig ég
        Nyílt szántóföldek, romos városok a fronton
theater-gulf_of_finland = Finn-öböl (2027)
    .facts =
        Dél-Finnország, Észtország és Szentpétervár környéke
        Kitör a háború a finn és az észt határon
        Tajga, tavak és szürke északi tenger
theater-suwalki = Suwałki-folyosó (2027)
    .facts =
        Kalinyingrád, Északkelet-Lengyelország, Litvánia és Nyugat-Fehéroroszország
        Az orosz harapófogó bezárul a Suwałki-folyosó körül
        Tavak, erdők és szántóföldek

## Helyzetek (bevetési szabályok)

roe-0 = Hidegháború
    .facts =
        Titkos békeidős művelet
        A leleplezetlenség a legfontosabb
        Kevesebb ellenséges repülőgép járőrözik
        A pontos bevetési szabályok a briefingben vannak
roe-1 = Korlátozott háború
    .facts =
        Regionális fegyveres konfliktus
        Az ellenséges légvédelem készültségben
        Több ellenséges repülőgép, mint a hidegháborúban
roe-2 = Hagyományos háború
    .facts =
        Teljes körű háború
        Minden ellenséges erő aktív
        Több ellenséges repülőgép, mint a hidegháborúban

## Küldetéstípusok

kind-strike = Csapásmérés
    .facts =
        Földi cél megsemmisítése, lefényképezése vagy elérése
        Elsődleges és másodlagos célpont
        Levegő-föld fegyverzet
kind-air = Légi harc
    .facts =
        Ellenséges repülőgép elfogása
        Szállítók, bombázók vagy vadászjárőrök
        Levegő-levegő rakétás fegyverzet
kind-strike-training = Csapásmérő gyakorlat
    .facts =
        Gyakorló csapásmérő küldetés
        A fegyverek és a navigáció megtanulása
kind-air-training = Légiharc-gyakorlat
    .facts =
        Gyakorló levegő-levegő küldetés
        Az elfogás és a rakéták megtanulása
kind-drone-defense = Drónvédelem
    .facts =
        Csak Ukrajna, Finn-öböl és Suwałki-folyosó
        Geran csapásmérő drónok hullámának megállítása, mielőtt várost vagy atomerőművet érne
        Majd a kilövőhelyük bombázása
kind-cap = Harci légi járőr
    .facts =
        Védj meg néhány percig egy repteret vagy helyet a csapásmérő gépektől
        Nincs földi cél; légiharc-rakéták
kind-intercept = Elfogás
    .facts =
        Lődd le a csapásmérő gépeket, mielőtt elérik a céljukat
        Nincs földi cél; légiharc-rakéták
kind-cas = Közvetlen légi támogatás
    .facts =
        Semmisíts meg egy harckocsicsoportot egy hely körül vagy egy mozgó oszlopot
        Az A-10-hez, a helikopterekhez és minden csapásmérő géphez
quick-patriot = Patriot üteg
    .facts =
        Vedd át egy Patriot üteg konzolját
        Ellenséges csapásmérő gépek támadják az általa védett repülőteret
quick-gepard = Gepard
    .facts =
        Vedd át egy Gepard légvédelmi gépágyút
        Helikopterek, repülőgépek és csapásmérő drónok támadják az általa védett repülőteret
quick-drones = Drón-irányítóközpont
    .facts =
        Irányíts felderítő, csapásmérő és elfogó drónokat a frontról
        Keresd meg és semmisítsd meg a közeli ellenséges gépágyúkat és légvédelmi rakétákat

## Ellenfelek

opponents-0 = Újonc
    .facts =
        Tapasztalatlan ellenséges személyzetek
        A legkönnyebb fokozat
opponents-1 = Átlagos
    .facts =
        Átlagos ellenséges személyzetek
        Alapértelmezett fokozat
opponents-2 = Veterán
    .facts =
        Képzett ellenséges személyzetek
        Több hajó és járőr
opponents-3 = Elit
    .facts =
        A legjobb ellenséges pilóták és SAM-kezelők
        A legnehezebb fokozat
opponents-free = Szabad repülés
    .facts =
        Nincsenek ellenséges erők, csak baráti gépek
        Repülj egy útvonalat véletlen helyek fölött, vagy bárhová
section-air-defences = Légvédelem
air-defences-none = Nincs
    .facts =
        Nincs SAM-állás és légvédelmi löveg
        Csak ellenséges vadászok fenyegetnek
air-defences-low = Gyenge
    .facts =
        A SAM-állások mintegy fele, régebbi típusok
        Feleannyi löveg
air-defences-normal = Normál
    .facts =
        A helyzet és az ellenfelek szerint
        Alapértelmezett fokozat
air-defences-high = Erős
    .facts =
        Minden SAM-állás működik, újabb típusok
        Kétszer annyi löveg
section-enemy-aircraft = Ellenséges gépek
enemy-aircraft-none = Nincs
    .facts =
        Nincsenek ellenséges vadászok
        A légi küldetés célpontja így is repül
enemy-aircraft-low = Kevés
    .facts =
        Feleannyi járőr
        Legfeljebb két riasztásos felszállás
enemy-aircraft-normal = Normál
    .facts =
        A helyzet és az ellenfelek szerint
        Alapértelmezett fokozat
enemy-aircraft-high = Sok
    .facts =
        Egy második járőr mindegyik mellett
        Kétszer gyakoribb riasztásos felszállások
section-length = Küldetés hossza
length-short = Rövid
    .facts =
        Célpontok a bázisok közelében
        Rövid szakaszok, a szokásos útvonal körülbelül fele
length-medium = Közepes
    .facts =
        A szokásos távolságok
        Alapbeállítás
length-long = Hosszú
    .facts =
        Távoli bázisok és célpontok
        Hosszú szakaszok, a szokásos útvonal körülbelül másfélszerese
section-support = Támogatás
support-none = Nincs
    .facts =
        Egyedül repülsz
support-wingman = Kísérők
    .facts =
        1–3 MI-kísérő a te géptípusodban
        Teljesítik a rádióparancsaidat
support-sead = SEAD-kötelék
    .facts =
        F-16-osok szállnak fel előtted
        HARM-ok az útvonalad SAM-állásaira
support-both = Kísérők + SEAD
    .facts =
        MI-kísérők, és F-16-osok előtted
        HARM-ok az útvonalad SAM-állásaira
ff-title = Szabad repülés
ff-summary = Sehol nincsenek ellenséges erők: csak baráti repülőgépek és egységek. Repülj, amerre kedved tartja.
ff-objective = Javasolt útvonal: { $route }, majd vissza ide: { $base }.

## Időjárás

sky-random = Véletlen
    .facts =
        A hadszíntér éghajlatából sorsolva
        Minden új küldetéssel változik
        A felhők mindkét fél látóvonalát elzárják
sky-clear = Tiszta
    .facts =
        Nincs felhő
        Látástávolság 40 km
        A klasszikus DOS-kor égboltja
sky-scattered = Szórt
    .facts =
        Gomolyfelhő 20-45%, alap 2500-6000 ft
        Néha vékony magas rétegfelhő fent
        Látástávolság 30 km
sky-broken = Szakadozott
    .facts =
        Gomolyfelhő 45-70%, alap 2000-5000 ft
        Gyakran gomolyos rétegfelhő-réteg fölötte
        Látástávolság 25 km
sky-overcast = Borult
    .facts =
        Rétegfelhő 80-100%, alap 1500-5000 ft
        Néhány gomolyfelhő-töredék alatta
        Látástávolság 20 km
sky-storm = Vihar
    .facts =
        Zivatarfelhő-tornyok 40000 ft-ig
        Alacsony rétegfelhő és gomolyfelhő 1000 ft-tól
        Látástávolság 8 km
menu-random-cover = Véletlen borítottság
    .facts =
        A fő felhőréteg borítottsága az időjárással együtt sorsolva
        Törölje a pipát, ha kézzel állítja be
        Fő réteg: borult és viharos időben rétegfelhő, egyébként gomolyfelhő
menu-cover-slider =
    .facts =
        Az égbolt azon része, amelyet a fő réteg borít
        Tiszta égbolton nincs hatása

## Hold

moon-date = A küldetés dátuma
    .facts =
        A briefing dátumának valódi holdja
        Szükséges hozzá a napszak kapcsoló (modern)
moon-0 = Újhold
    .facts =
        Nincs holdfény: fekete éjszaka, csak fények és csillagok
        Az ellenséges pilóták 2 km-ről látják Önt
moon-1 = Növekvő sarló
    .facts = Vékony hold az esti égen, éjfél előtt lenyugszik
moon-2 = Első negyed
    .facts = Félig megvilágított, este fent van, éjfél körül lenyugszik
moon-3 = Növekvő hold
    .facts = Fényes, délutántól éjfél utánig fent van
moon-4 = Telihold
    .facts =
        Egész éjjel fent van, éjfélkor magasan
        Az ellenséges pilóták 4 km-ről látják Önt
moon-5 = Fogyó hold
    .facts = Fényes, este kel, reggelig fent van
moon-6 = Utolsó negyed
    .facts = Félig megvilágított, éjfél körül kel
moon-7 = Fogyó sarló
    .facts = Vékony hold, hajnal előtt kel

## Repülőgépek

aircraft-f117 =
    .facts =
        Lopakodó csapásmérő repülőgép
        Szubszonikus, 7 g
        Mint a valódi: 2 fegyverterem, gépágyú nélkül
aircraft-f117retro =
    .facts =
        A klasszikus játék F-117A-ja
        Klasszikus pilótafülke, 4 fegyverterem, gépágyú
        Levegő-levegő rakéták, nagyobb radarkeresztmetszet
aircraft-f16 =
    .facts =
        Sokoldalú vadászgép
        Mach 2 kategória, 9 g, gyors orsózás
        F-16 pilótafülke RWR-rel
aircraft-f22 =
    .facts =
        Lopakodó légifölény-vadászgép
        Mach 2 kategória, szuperszonikus utazósebesség, 9 g
        Belső fegyverterek, tolóerő-vektorálás
aircraft-fa18e =
    .facts =
        Sokoldalú vadászgép, a repülőgép-hordozókról
        Mach 1,6 – 7,5 g
        Üvegpilótafülke, érintőképernyős UFC
aircraft-ea18g =
    .facts =
        Elektronikus támadás, a repülőgép-hordozókról
        Zavarja az ellenség radarjait a csapás előtt
        Két ülés: pilóta és elektronikai hadviselési tiszt
aircraft-f14 =
    .facts =
        Hordozóalapú flottavédelmi vadászgép, két fős személyzet egymás mögött
        1,9 Mach, változtatható nyilazású szárny, Phoenix rakéták
        Analóg pilótafülke, a RIO radarképernyői
aircraft-f111 =
    .facts =
        Nagy hatótávolságú, mélyrepülő csapásmérő gép, kétfős személyzet egymás mellett
        Mach 2, változtatható nyilazású szárny, terepkövető radar
        Pave Tack konténer, analóg pilótafülke két MFD-vel
aircraft-f4e =
    .facts =
        Vietnami korszakbeli vadászbombázó, pilóta és fegyverrendszer-tiszt
        Mach 2,2, M61-es gépágyú az orr alatt
        Sparrow-k négy fészekben a törzs alatt, Sidewinderek
aircraft-f15e =
    .facts =
        Kettős szerepkörű csapásmérő vadászgép, pilóta és fegyverrendszer-tiszt
        Mach 2,3, M61-es gépágyú, terepkövető radar
        Bombák sorokban a konform tartályokon, LANTIRN konténerek
aircraft-f35c =
    .facts =
        Hordozóalapú lopakodó sokoldalú vadászgép
        Mach 1,6, 7,5 g, panoráma érintőképernyős pilótafülke
        Belső fegyverterek, szárny alatti pilonok nehéz terhekhez
aircraft-rafale =
    .facts =
        Többfeladatú kacsa-delta vadászgép
        Mach 1,8, 9 g, 30 mm-es gépágyú, terepkövetés
        Érintőképernyős pilótafülke; MICA rakéták, Hammer bombák
aircraft-typhoon =
    .facts =
        Fordulékony kacsa-delta szárnyú vadászgép
        2 Mach, 9 g, 27 mm-es gépágyú, utánégető nélküli szuperszonikus repülés
        Pontmátrix-kijelzős gombok; Meteor és ASRAAM rakéták
aircraft-a6 =
    .facts =
        Hordozófedélzeti, minden időjárási csapásmérő repülőgép, kétfős személyzet egymás mellett
        Szubszonikus, 6,5 g, utánégető nélkül
        Analóg pilótafülke: VDI és radarernyők
aircraft-tornado =
    .facts =
        Kis magasságú csapásmérő repülőgép
        A változtatható szárnynyilazás a sebességgel áll be
        Modern pilótafülke, három MFD
aircraft-a10 =
    .facts =
        Közvetlen légi támogató repülőgép
        Lassú és strapabíró, 30 mm-es gépágyú
        A-10C pilótafülke, két MFD
aircraft-av8b =
    .facts =
        V/STOL csatarepülőgép
        Tolóerő-vektorálás: függés, bárhol leszáll
        Fúvócsőkar: R / F, Shift az ütközőkhöz
aircraft-uh60 =
    .facts =
        Szállítóhelikopter
        Katonákat tesz le: szálljon le a cél közelében
        Ciklikus és kollektív
aircraft-ah1z =
    .facts =
        Támadóhelikopter
        Forgótornyos gépágyú, Hellfire-ok, AIM-9
        Az ágyú és a Hellfire-ok a pod-ot követik
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Kétüléses támadóhelikopter
        Forgótornyos gépágyú, Hellfire-ok, Stingerek
        Egy második játékos fegyverkezelőként repülhet
aircraft-mh60r =
    .facts =
        Tengeralattjáró-elhárító helikopter, a repülőgép-hordozókról
        Hidroakusztikus bóják, merülőszonár, MAD, Mk 54
        Egy második játékos lehet a szenzorkezelő

## Szakaszok és csoportok

section-theater = Hadszíntér
section-era = Korszak
era-native = A hadszíntéré
    .facts =
        Minden hadszíntér úgy, ahogy épült, a saját évében
        Minden repülőgép és fegyver
era-vietnam = Vietnami korszak (1960-1975)
    .facts =
        MiG-17-esek, MiG-21-esek és SA-2-esek
        F-4, A-6 és F-111: nincs AMRAAM, HARM és lopakodás
era-cold-war = Hidegháború (1976-1999)
    .facts =
        MiG-29-esek, Flankerek és az SA-10
        Lopakodók, a Tornado és az F-16
era-modern = Jelenkor (2000-2030)
    .facts =
        Szu-35-ösök, Sz-400-asok és Pancirok
        Az F-22, a Super Hornet és a NASAMS
era-any-aircraft = Bármely repülőgép
    .facts =
        Bármely korszak repülőgépeivel és fegyvereivel repülhetsz
        Az ellenség és légvédelme a korszakban marad
section-opponents = Ellenfelek
section-situation = Helyzet
section-mission = Küldetés
section-moon = Hold
section-start-time = Indulási idő
section-weather = Időjárás
section-realism = Realizmus
section-tacview = Tacview
section-mission-summary = Küldetés összegzése
section-briefing = Briefing
group-mission = Küldetés
group-conditions = Körülmények
group-vehicle = Gép
group-simulation = Szimuláció

## A küldetés beállításai

menu-start-random = Véletlen
    .facts =
        Minden új küldetéssel sorsolva, mint a klasszikus módban
        06:00-08:00 nappal vagy 18:00-20:00 éjjel
        Törölje a pipát az óra kiválasztásához
menu-start-slider =
    .facts =
        Felszállás ideje
        Éjszaka 18:00-tól 06:00-ig
        Az ÚJ KÜLDETÉS megtartja
menu-crash-protection = Ütközésvédelem
    .facts =
        Automatikusan felhúz a talaj közelében (behúzott futóval)
        A földet érés és az ütközések nem végzetesek
        Kikapcsolva: a talajnak mindig neki lehet menni
menu-tacview-real-time = Valós idejű telemetria
    .facts =
        Repülés közben a Tacview-nak küldi a repülést
        A Tacview-ban: Record > Real-Time Telemetry
        Cím 127.0.0.1, port 42674 (--tacview-address)
switch-game = JÁTÉK
switch-real = VALÓS
menu-damage = Sérülés
    .facts =
        A fegyverek sérülése
        Játék: klasszikus sérülés; a találatok összeadódnak, de sosem lőnek le
        Valósághű: egy rakétatalálat megsemmisítheti a gépet (katapultáljon!), több rendszert sért és gyakran tüzet okoz, amely kialszik vagy felrobbantja a gépet
        Valósághű: a sérült kormányfelületek kitrimmelik vagy lengésbe hozzák a gépet
menu-guidance = Rávezetés
    .facts =
        A rakéták rávezetése
        Klasszikus: a rakéták egyenesen a célra repülnek
        Valósághű: arányos navigáció az ütközési pontra; a hajtómű kiég, a rakéták tovább siklanak, és minden fordulóban sebességet vesztenek (füst csak égés közben)
        Valósághű: a SAM-ok távoli célpontnál ívben emelkednek; az AIM-120 3 másodpercig egyenesen repül (húzza fel a lobbolásához)
menu-air-defence = Légvédelem
    .facts =
        Kis magasságú légvédelem
        Klasszikus: csak a SAM-állások és a vadászgépek
        Valósághű: radarvezérelt ZSU-23-4 ágyúk (radarjuk SAM-radarként lát Önt) és S-60 légvédelmi ütegek őrzik a repülőtereket és a célpontokat; a városokban MANPADS-csapatok SA-14-esekkel lőnek arra, amit látnak
        Védett helyek felett alacsonyan repülni veszélyessé válik; a bombák és az ágyú megsemmisítik az ágyúkat

## Főképernyő

menu-title = STEALTH MISSION 89
menu-subtitle = KÜLDETÉSTERVEZŐ RENDSZER
menu-single-mission = EGYEDI KÜLDETÉS
    .facts =
        Egy küldetés a választott hadszíntéren
        Válassza ki a beállításokat, tervezze meg az útvonalat és a fegyverzetet
menu-career = KARRIER
    .facts =
        A pilóták nyilvántartása: rendfokozat, kitüntetések, bevetések
        Szolgálati idő: 12 bevetés egy hadszíntéren
        Amit megsemmisít, megsemmisítve marad
menu-campaign = DINAMIKUS KAMPÁNY
    .facts =
        Valós idejű dinamikus kampány
        Foglalja el az ellenség városait és repülőtereit
        Küldetések az élő helyzetből
menu-multiplayer = TÖBBJÁTÉKOS
    .facts = Kooperatív játék a dinamikus kampányban
    .join = Csatlakozás a nyilvános lista egyik szerveréhez
    .host = Csatlakozás szerverhez, vagy kampány hosztolása és repülés benne
menu-reference = ADATTÁR
    .facts =
        Mindkét oldal összes repülőgépe, járműve, hajója és légvédelme
        Forgasd és nagyítsd a 3D modelleket
ref-helicopters = HELIKOPTEREK
ref-vehicles = SZÁRAZFÖLDI JÁRMŰVEK
ref-ships = HAJÓK
ref-missiles = RAKÉTÁK
ref-hint = Húzással forgatás, görgetéssel nagyítás
ref-view-external = KÜLSŐ NÉZET
ref-view-front = NÉZET AZ ELSŐ ÜLÉSBŐL
ref-view-back = NÉZET A HÁTSÓ ÜLÉSBŐL
ref-view-side = NÉZET A MELLETTES ÜLÉSBŐL
ref-fishing-boat = Felfegyverzett halászhajó
ref-trawler = Vonóhálós hajó
ref-submarine = Tengeralattjáró
menu-options = BEÁLLÍTÁSOK
    .facts =
        Játék: pilótafülke, HUD és avionika stílusa, automatikus trim
        Grafika, hangerők, billentyű- és joystick-kiosztás
        Mentve a következő repülésekhez
    .short = Játék, grafika, hang és vezérlés
menu-download = LETÖLTÉS
    .facts =
        Az asztali játék Windowsra, Linuxra és macOS-re
        VR-rel és többjátékos móddal
        Steam Deck és Steam Frame: a Linux AppImage
menu-discord = DISCORD
    .facts =
        Repüljenek együtt, jelentsék a hibákat és osszák meg a küldetéseket
        Kövesse a fejlesztést
menu-quit = KILÉPÉS
    .facts = Kilépés az asztalra
menu-quit-confirm = KILÉPSZ A JÁTÉKBÓL?
    .text = Vissza az asztalra.
menu-version = VERZIÓ { $version }
menu-new-version = ÚJ VERZIÓ ÉRHETŐ EL: { $version }
    .facts = Megnyitja a letöltési oldalt

## Egyedi küldetés képernyő

menu-career-sortie = KARRIER-BEVETÉS
menu-tour-sortie = { $pilot }  //  SZOLGÁLATI IDŐ { $sortie }. BEVETÉS / { $length }
menu-msn = KÜLDETÉSTERVEZŐ RENDSZER  //  MSN { $seed }
menu-no-targets = Nem maradt álló célpont ehhez a szolgálati időhöz
menu-plan-route = ÚTVONALTERVEZÉS
    .facts =
        A hadszíntér térképe az ellenséges radar- és SAM-lefedettséggel
        Navigációs pontok hozzáadása, mozgatása és törlése
        A célpontok és a leszállóbázis rögzítettek
menu-loadout = FEGYVERZET
    .facts =
        Válassza ki a felszerelést minden teremhez vagy fegyverfüggesztőhöz
        A briefingben szereplő fegyverekkel indul
menu-generating = GENERÁLÁS...
menu-back-records = Vissza a pilóták nyilvántartásához
menu-back-main = Vissza a főmenübe
menu-new-sortie = ÚJ BEVETÉS
menu-new-mission = ÚJ KÜLDETÉS
    .facts =
        Más célpontokat sorsol
        Megtartja az összes beállítást és az indulási időt
menu-load = BETÖLTÉS
    .facts =
        A repülés közben mentett küldetések (menü: KÜLDETÉS MENTÉSE)
        Folytassa ott, ahol mentette
menu-fly = REPÜLÉS
    .facts = Felszállás a briefingben szereplő küldetésre
menu-lined-up = INDULÁS A PÁLYÁRÓL
    .facts =
        Be: a futópályán kezdesz, felszállásra készen
        Ki: a forgalmi előtéren kezdesz és kigurulsz a pályára; a kísérők mögötted gurulnak
menu-cold-start = HIDEGINDÍTÁS
    .facts =
        Be: az előtéren minden ki van kapcsolva: indítsd be a hajtóművet, kapcsold be az avionikát és állítsd be az INS-t
        Ki: minden bekapcsolva és beállítva
menu-fly-vr = REPÜLÉS VR-BAN
    .facts =
        Újraindítja a játékot a VR headsetben
        Pontosan ezt a küldetést repüli
    .no-mission = Előbb generáljon küldetést
    .no-runtime = Nincs aktív OpenXR runtime (Monado, WiVRn, SteamVR)
menu-vr-failed = nem sikerült VR-ban elindítani: { $error }

## Küldetés összegzése

summary-theater = HADSZÍNTÉR
summary-situation = HELYZET
summary-mission = KÜLDETÉS
summary-opponents = ELLENFELEK
summary-time = IDŐ
summary-weather = IDŐJÁRÁS
summary-fuel = ÜZEMANYAG
summary-night = Éjszaka
summary-day = Nappal
summary-time-value = { $daytime }  indulás { $depart }
summary-weather-value = { $sky }  látástáv. { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Fegyverzet: { $stores }
summary-intelligence = FELDERÍTÉS
aircraft-rah66 =
    .facts =
        Lopakodó felderítő helikopter
        Rekeszek: Hellfire vagy Stinger
        Nehezen látható a radaron, lassú vagy lebegő
menu-ai-flight = MI-repülés
    .facts =
        MI-repülőgépek
        Klasszikus: az MI vadászai mintha sínen futnának, állandó sebességgel repülnek, és nem törődnek a rájuk lőtt rakétákkal
        Valósághű: a tiédhez hasonló repülési modell (tolóerő, légellenállás, g-határok): az éles fordulók és emelkedések sebességbe kerülnek
        Valósághű: védekeznek az észlelt rakéták ellen: távoli lövésnél oldalról oldalra kitérnek (crank), közelinél fáklyákkal vagy dipólokkal lebuknak
menu-terrain = Terep
    .facts =
        Terepdomborzat
        Klasszikus: az eredeti játék sík talaja (a hegyek maradnak)
        Valósághű: hullámos dombok és magasabb fennsíkok; a földi egységek, a SAM-állások és a pilóták elbújhatnak mögöttük
aircraft-oh58 =
    .facts =
        Fegyveres felderítő helikopter, fürge
        Fegyvertartók: Hellfire, Stinger vagy 12,7 mm-es tárolók
        Árbocra szerelt célzó, sisakkijelző
aircraft-ch47 =
    .facts =
        Tandemrotoros teherszállító helikopter
        Utánpótlási és logisztikai terheket függeszt
        Nincs ellennyomaték: a rotorok kioltják egymást
aircraft-c5 =
    .facts =
        Négyhajtóműves stratégiai szállító repülőgép
        Lőszert szállít a légibázisok között
        Nehéz: lassan dől és emeli az orrát
aircraft-ac130 =
    .facts =
        Oldalra tüzelő tűztámogató repülőgép
        40 mm-es és 105 mm-es ágyúk a konténerrel célozva
        Körözzön balra, hogy az ágyúk célba érjenek

menu-wind = Szél
wind-random = Véletlen
    .facts =
        Az időjáráshoz illik: a zivatarok fújnak a legerősebben
        Minden új küldetéssel változik
wind-calm = Szélcsend
    .facts =
        0-3 kt
        Nyugodt levegő, tükörsima tenger
wind-light = Gyenge
    .facts =
        5-10 kt
        Kis hullámok
wind-moderate = Mérsékelt
    .facts =
        12-18 kt, széllökések 25 kt
        Tajtékos hullámok, a hajók kissé dülöngélnek
wind-strong = Erős
    .facts =
        20-30 kt, széllökések 45 kt
        Turbulencia alacsonyan, háborgó tenger
wind-gale = Viharos
    .facts =
        32-45 kt, széllökések 65 kt
        Erős turbulencia, magas hullámok, mozgó repülőgép-hordozó fedélzetek
