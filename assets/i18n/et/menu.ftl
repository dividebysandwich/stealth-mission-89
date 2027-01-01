# Peamenüü ja üksikmissiooni ekraan (src/menu.rs).

## Operatsioonialad (stealth_host::theater::THEATERS)

theater-libya = Liibüa (1986)
    .facts =
        Sidra laht ja Liibüa rannik
        Operatsiooni El Dorado Canyon aeg
        Enamasti selge kõrbetaevas
theater-persian_gulf = Pärsia laht (1984)
    .facts =
        Iraani-Iraagi tankersõja aeg
        Meri ja rannikukõrb
        Kõigist operatsioonialadest selgeim ilm
theater-north_cape = North Cape
    .facts =
        Arktiline Norra ja Koola poolsaar
        Nõukogude Põhjalaevastiku kodu
        Sage madal pilvekiht
theater-central_europe = Kesk-Euroopa
    .facts =
        NATO vs Varssavi pakt Saksamaa kohal
        Selge taevas vaid 15% ajast
theater-vietnam = Vietnam
    .facts =
        Hanoi ja Haiphongi piirkond
        Džungel ja mägimaastik
        Äikesetormid 30% missioonidest
theater-middle_east = Lähis-Ida
    .facts =
        Ida-Vahemeri ja Levant
        Enamasti selge taevas
theater-desert_storm = Desert Storm
    .facts =
        Kuveit ja Iraak, 1991
        F-117A päris lahingdebüüt
        Enamasti selge kõrbetaevas
theater-cuba = Kuuba
    .facts =
        Kariibi mere saarte operatsiooniala
        Mere- ja maismaasihtmärgid
        Troopiline: tormid 15% missioonidest
theater-korea = Korea
    .facts =
        Korea poolsaar DMZ-st põhja pool
        Mägimaastik
        Muutlik ilm, võimalik on iga taevas
theater-ukraine = Ukraina (2026)
    .facts =
        Ida-Ukraina, Krimm ja Lõuna-Venemaa
        Rindejoon Harkivist Hersonini põleb
        Avatud põllumaa, rindel varemetes linnad
theater-gulf_of_finland = Soome laht (2027)
    .facts =
        Lõuna-Soome, Eesti ja Peterburi piirkond
        Soome ja Eesti piiril puhkeb sõda
        Okasmetsad, järved ja hall põhjameri
theater-suwalki = Suwałki koridor (2027)
    .facts =
        Kaliningrad, Kirde-Poola, Leedu ja Lääne-Valgevene
        Venemaa haardetangid sulguvad Suwałki koridori ümber
        Järved, metsad ja põllumaa

## Olukorrad (kokkupuute reeglid)

roe-0 = Külm sõda
    .facts =
        Varjatud rahuaegne operatsioon
        Kõige olulisem on jääda märkamatuks
        Patrullil vähem vaenlase lennukeid
        Täpsed kokkupuutereeglid on briifingus
roe-1 = Piiratud sõda
    .facts =
        Piirkondlik relvakonflikt
        Vaenlase õhutõrje on valmis
        Vaenlase lennukeid rohkem kui külma sõja ajal
roe-2 = Tavasõda
    .facts =
        Täiemahuline sõda
        Kõik vaenlase väed on aktiivsed
        Vaenlase lennukeid rohkem kui külma sõja ajal

## Missioonitüübid

kind-strike = Löök
    .facts =
        Hävita, pildista või jõua maapealse sihtmärgini
        Põhi- ja lisaeesmärk
        Õhk-maa relvastus
kind-air = Õhk-õhk
    .facts =
        Pealtkuulamine: vaenlase õhusõiduk
        Transpordilennukid, pommitajad või hävitajate patrullid
        Õhk-õhk rakettide relvastus
kind-strike-training = Löögitreening
    .facts =
        Harjutuslöögi missioon
        Õpi relvi ja navigatsiooni
kind-air-training = Õhutreening
    .facts =
        Õhk-õhk harjutusmissioon
        Õpi pealtkuulamisi ja rakette
kind-drone-defense = Droonitõrje
    .facts =
        Ainult Ukraina, Soome laht ja Suwałki koridor
        Peata Geran rünnakudroonide laine enne, kui see tabab linna või tuumajaama
        Seejärel pommita nende stardikohta
kind-cap = Lahingupatrull
    .facts =
        Kaitse lennuvälja või paika mõni minut ründelennukite eest
        Maasihtmärki pole; õhk-õhk raketid
kind-intercept = Pealtkuulamine
    .facts =
        Tulista ründelennukid alla enne, kui nad sihtmärgini jõuavad
        Maasihtmärki pole; õhk-õhk raketid
kind-cas = Lähiõhutoetus
    .facts =
        Hävita tankirühm mõne paiga ümbruses või liikuv kolonn
        A-10-le, kopteritele ja igale ründelennukile
quick-patriot = Patriot-patarei
    .facts =
        Võta üle Patriot-patarei pult
        Vaenlase ründelennukid tulevad lennuvälja kallale, mida see kaitseb
quick-gepard = Gepard
    .facts =
        Võta üle Gepardi õhutõrjekahur
        Kopterid, lennukid ja ründedroonid tulevad lennuvälja kallale, mida see kaitseb
quick-drones = Droonide juhtimiskeskus
    .facts =
        Juhi luure-, ründe- ja püüdurdroone rindelt
        Leia ja hävita lähedal vaenlase kahurid ja õhutõrjeraketid

## Vastased

opponents-0 = Algaja
    .facts =
        Kogenematud vaenlase meeskonnad
        Kõige kergem raskusaste
opponents-1 = Tavaline
    .facts =
        Keskmised vaenlase meeskonnad
        Vaikimisi raskusaste
opponents-2 = Veteran
    .facts =
        Oskuslikud vaenlase meeskonnad
        Rohkem laevu ja patrulle
opponents-3 = Eliit
    .facts =
        Vaenlase parimad piloodid ja SAM-meeskonnad
        Kõige raskem raskusaste
opponents-free = Vaba lend
    .facts =
        Vaenlase vägesid pole, ainult omad lennukid
        Lenda marsruut juhuslike kohtade kohal või kuhu soovid
section-air-defences = Õhutõrje
air-defences-none = Puudub
    .facts =
        SAM-positsioone ega kahureid pole
        Ohtlikud on ainult vaenlase hävitajad
air-defences-low = Kerge
    .facts =
        Umbes pooled SAM-positsioonid, vanemad tüübid
        Pooled kahurid
air-defences-normal = Tavaline
    .facts =
        Olukorra ja vastaste järgi
        Vaikimisi raskusaste
air-defences-high = Raske
    .facts =
        Kõik SAM-positsioonid mehitatud, uuemad tüübid
        Kaks korda rohkem kahureid
section-enemy-aircraft = Vaenlase lennukid
enemy-aircraft-none = Puudub
    .facts =
        Vaenlase hävitajaid pole
        Õhumissiooni sihtmärk lendab ikkagi
enemy-aircraft-low = Vähe
    .facts =
        Pooled patrullid
        Kõige rohkem kaks häirestarti
enemy-aircraft-normal = Tavaline
    .facts =
        Olukorra ja vastaste järgi
        Vaikimisi raskusaste
enemy-aircraft-high = Palju
    .facts =
        Teine patrull iga patrulli kõrval
        Häirestardid kaks korda sagedamini
section-length = Missiooni pikkus
length-short = Lühike
    .facts =
        Sihtmärgid baaside lähedal
        Lühikesed lõigud, umbes pool tavalisest marsruudist
length-medium = Keskmine
    .facts =
        Tavalised vahemaad
        Tavaseade
length-long = Pikk
    .facts =
        Kauged baasid ja sihtmärgid
        Pikad lõigud, umbes poolteist korda tavaline marsruut
section-support = Toetus
support-none = Puudub
    .facts =
        Lendad üksi
support-wingman = Tiivamehed
    .facts =
        1 kuni 3 TI-tiivameest sinu lennukitüübiga
        Täidavad sinu raadiokäske
support-sead = SEAD-üksus
    .facts =
        F-16-d stardivad sinu ees
        HARM-id sinu marsruudi SAM-positsioonidele
support-both = Tiivamehed + SEAD
    .facts =
        TI-tiivamehed ja F-16-d sinu ees
        HARM-id sinu marsruudi SAM-positsioonidele
ff-title = Vaba lend
ff-summary = Vaenlase vägesid pole kusagil: ainult omad lennukid ja üksused. Lenda kuhu soovid.
ff-objective = Soovitatud marsruut: { $route }, siis tagasi { $base }.

## Ilm

sky-random = Juhuslik
    .facts =
        Loositakse operatsiooniala kliimast
        Muutub iga uue missiooniga
        Pilved varjavad nähtavust mõlemale poolele
sky-clear = Selge
    .facts =
        Pilvi pole
        Nähtavus 40 km
        Klassikaline DOS-ajastu taevas
sky-scattered = Hajusad pilved
    .facts =
        Rünkpilved 20-45%, alus 2500-6000 ft
        Mõnikord õhuke kõrgkihtpilv kõrgemal
        Nähtavus 30 km
sky-broken = Katkendlik pilvisus
    .facts =
        Rünkpilved 45-70%, alus 2000-5000 ft
        Sageli kihtrünkpilvede kiht kõrgemal
        Nähtavus 25 km
sky-overcast = Pilvine
    .facts =
        Kihtpilved 80-100%, alus 1500-5000 ft
        Allpool mõned rünkpilvede killud
        Nähtavus 20 km
sky-storm = Torm
    .facts =
        Rünksajupilved kuni 40000 ft kõrguseni
        Madalad kihtpilved ja rünkpilved alates 1000 ft
        Nähtavus 8 km
menu-random-cover = Juhuslik pilvisus
    .facts =
        Peamise pilvekihi pilvisus loositakse koos ilmaga
        Eemalda linnuke, et see ise määrata
        Peamine kiht: kihtpilved pilvise ja tormise taeva korral, muidu rünkpilved
menu-cover-slider =
    .facts =
        Kui suure osa taevast peamine kiht katab
        Selgele taevale mõju pole

## Kuu

moon-date = Missiooni kuupäev
    .facts =
        Briifingu kuupäeva tegelik kuu
        Vajab kellaaja lülitit (kaasaegne)
moon-0 = Noorkuu
    .facts =
        Kuuvalgust pole: must öö, ainult tuled ja tähed
        Vaenlase piloodid näevad sind 2 km kauguselt
moon-1 = Kasvav sirp
    .facts = Õhuke kuu õhtutaevas, loojub enne südaööd
moon-2 = Esimene veerand
    .facts = Pooleldi valgustatud, õhtul taevas, loojub südaöö paiku
moon-3 = Kasvav kuu
    .facts = Särav, taevas pärastlõunast kuni pärast südaööd
moon-4 = Täiskuu
    .facts =
        Taevas terve öö, südaööl kõrgel
        Vaenlase piloodid näevad sind 4 km kauguselt
moon-5 = Kahanev kuu
    .facts = Särav, tõuseb õhtul, taevas hommikuni
moon-6 = Viimane veerand
    .facts = Pooleldi valgustatud, tõuseb südaöö paiku
moon-7 = Kahanev sirp
    .facts = Õhuke kuu, tõuseb enne koitu

## Õhusõidukid

aircraft-f117 =
    .facts =
        Stealth-ründelennuk
        Alahelikiirus, 7 g
        Nagu päris: 2 relvaruumi, kahurita
aircraft-f117retro =
    .facts =
        Klassikalise mängu F-117A
        Klassikaline cockpit, 4 relvaruumi, kahur
        Õhk-õhk raketid, suurem radarijälg
aircraft-f16 =
    .facts =
        Mitmeotstarbeline hävitaja
        Mach 2 klass, 9 g, kiire rull
        F-16 cockpit RWR-iga
aircraft-f22 =
    .facts =
        Varjatud õhuülekaalu hävitaja
        Mach 2 klass, ülehelikiirusel ilma järelpõletita, 9 g
        Sisemised relvaruumid, veojõuvektori juhtimine
aircraft-fa18e =
    .facts =
        Mitmeotstarbeline hävitaja, lennukikandjatelt
        Mach 1,6 – 7,5 g
        Klaaskokpit, puutetundlik UFC
aircraft-ea18g =
    .facts =
        Elektrooniline rünnak, lennukikandjatelt
        Segab rünnaku eel vaenlase radareid
        Kaks istet: piloot ja elektroonilise sõjapidamise ohvitser
aircraft-f14 =
    .facts =
        Lennukikandja laevastikukaitse hävitaja, kaks meeskonnaliiget järjestikku
        Mach 1,9, muutuva noolsusega tiivad, Phoenixi raketid
        Analoogkokpit, RIO radariekraanid
aircraft-f111 =
    .facts =
        Kaugmaa madallennu-ründelennuk, kaks meeskonnaliiget kõrvuti
        Mach 2, muudetava noolsusega tiivad, maastikujälgimisradar
        Pave Tacki konteiner, analoogkabiin kahe MFD-ga
aircraft-f4e =
    .facts =
        Vietnami sõja aegne hävituspommitaja, piloot ja relvasüsteemide ohvitser
        Mach 2,2, M61 kahur nina all
        Sparrow'd neljas süvendis kere all, Sidewinderid
aircraft-f15e =
    .facts =
        Kahe rolliga ründehävitaja, piloot ja relvasüsteemide ohvitser
        Mach 2,3, M61 kahur, maastikujälgimisradar
        Pommid ridadena konformpaakidel, LANTIRNi konteinerid
aircraft-f35c =
    .facts =
        Lennukikandjal baseeruv varjatud mitmeotstarbeline hävitaja
        Mach 1,6, 7,5 g, panoraamne puutetundlik kokpit
        Sisemised relvaruumid, tiivapüloonid raskete koormate jaoks
aircraft-rafale =
    .facts =
        Mitmeotstarbeline hävitaja, deltatiib ja eessabad
        Mach 1,8, 9 g, 30 mm kahur, maastojälgimine
        Puuteekraanidega kokpit; MICA raketid, Hammer pommid
aircraft-typhoon =
    .facts =
        Väle kanardide ja deltatiivaga hävitaja
        Mach 2, 9 g, 27 mm kahur, ülehelikiirusel lend järelpõletita
        Punktmaatriksnäidikutega klahvid; Meteori ja ASRAAMi raketid
aircraft-a6 =
    .facts =
        Lennukikandjate iga ilma ründelennuk, kaks meeskonnaliiget kõrvuti
        Alahelikiirus, 6,5 g, järelpõletita
        Analoog-cockpit: VDI ja radariekraanid
aircraft-tornado =
    .facts =
        Madallennu ründelennuk
        Muudetava noolega tiivad pöörduvad kiirusega kaasa
        Kaasaegne cockpit, kolm MFD-d
aircraft-a10 =
    .facts =
        Lähitoetuslennuk
        Aeglane ja vastupidav, 30 mm kahur
        A-10C cockpit, kaks MFD-d
aircraft-av8b =
    .facts =
        V/STOL ründelennuk
        Suunatav tõukejõud: hõljumine, maandub kõikjal
        Düüside hoob: R / F, Shift piirikuteks
aircraft-uh60 =
    .facts =
        Üldotstarbeline kopter
        Maandab vägesid: maandu sihtmärgi lähedal
        Tsükliline ja ühine samm
aircraft-ah1z =
    .facts =
        Ründekopter
        Tornikahur, Hellfire'id, AIM-9
        Kahur ja Hellfire'id järgivad pod'i
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Ründekopter, kahekohaline
        Tornikahur, Hellfire'id, Stingerid
        Teine mängija saab lennata laskurina
aircraft-mh60r =
    .facts =
        Allveelaevavastane kopter, lennukikandjatelt
        Sonopoid, süvasonar, MAD, Mk 54
        Teine mängija võib olla sensorioperaator

## Jaotised ja rühmad

section-theater = Operatsiooniala
section-era = Ajastu
era-native = Ala enda oma
    .facts =
        Iga operatsiooniala nagu ehitatud, oma aastas
        Kõik lennukid ja relvad
era-vietnam = Vietnami sõja ajastu (1960-1975)
    .facts =
        MiG-17d, MiG-21d ja SA-2d
        F-4, A-6 ja F-111: pole AMRAAMi, HARMi ega varjetehnoloogiat
era-cold-war = Külm sõda (1976-1999)
    .facts =
        MiG-29d, Flankerid ja SA-10
        Varjetehnoloogia, Tornado ja F-16
era-modern = Tänapäev (2000-2030)
    .facts =
        Su-35d, S-400d ja Pantsirid
        F-22, Super Hornet ja NASAMS
era-any-aircraft = Iga lennuk
    .facts =
        Lenda iga ajastu lennukite ja relvadega
        Vaenlane ja tema õhutõrje jäävad ajastusse
section-opponents = Vastased
section-situation = Olukord
section-mission = Missioon
section-moon = Kuu
section-start-time = Algusaeg
section-weather = Ilm
section-realism = Realism
section-tacview = Tacview
section-mission-summary = Missiooni kokkuvõte
section-briefing = Briifing
group-mission = Missioon
group-conditions = Tingimused
group-vehicle = Sõiduk
group-simulation = Simulatsioon

## Missiooni seaded

menu-start-random = Juhuslik
    .facts =
        Loositakse iga uue missiooniga, nagu klassikalises režiimis
        06:00-08:00 päeval või 18:00-20:00 öösel
        Eemalda linnuke, et kellaaeg ise valida
menu-start-slider =
    .facts =
        Õhkutõusu aeg
        Öö kell 18:00 kuni 06:00
        Säilib nupuga UUS MISSIOON
menu-crash-protection = Kokkupõrkekaitse
    .facts =
        Tõmbab maa lähedal automaatselt üles (telik sees)
        Maapinna puudutus ja kokkupõrked pole saatuslikud
        Väljas: maapinda saab alati tabada
menu-tacview-real-time = Reaalaja telemeetria
    .facts =
        Saadab lennu Tacview'sse lennu ajal
        Tacview's: Record > Real-Time Telemetry
        Aadress 127.0.0.1, port 42674 (--tacview-address)
switch-game = MÄNG
switch-real = REAAL
menu-damage = Kahjustused
    .facts =
        Relvade kahjustus
        Mäng: klassikaline kahjustus; tabamused summeeruvad, kuid ei too lennukit alla
        Realistlik: raketitabamus võib lennuki hävitada (katapulteeru!), kahjustab rohkem süsteeme ja süütab tihti tulekahju, mis kustub või lennuki õhku lööb
        Realistlik: kahjustatud juhtpinnad viivad lennuki trimmist välja või panevad selle võnkuma
menu-guidance = Juhtimine
    .facts =
        Rakettide juhtimine
        Klassikaline: raketid lendavad sihtmärgi poole sirgjooneliselt
        Realistlik: proportsionaalne navigatsioon kokkupõrkepunkti; mootorid põlevad läbi ja raketid libisevad edasi, kaotades igas pöördes kiirust (suits ainult mootori töötamise ajal)
        Realistlik: SAM-id tõusevad kaugete sihtmärkide vastu kõrgele kaarele; AIM-120 lendab 3 s sirgelt (tõmba üles, et seda kaarega visata)
menu-air-defence = Õhutõrje
    .facts =
        Madalatel kõrgustel tegutsev õhutõrje
        Klassikaline: ainult SAM-kohad ja hävitajad
        Realistlik: radariga juhitud ZSU-23-4 kahurid (nende radar näeb sind nagu SAM-i oma) ja S-60 õhutõrjepatareid valvavad lennuvälju ja sihtmärke; linnades MANPADS-meeskonnad tulistavad SA-14-sid sihtmärkide pihta, mida nad näevad
        Madal lend kaitstud kohtade kohal muutub ohtlikuks; pommid ja kahurid hävitavad kahureid

## Peaekraan

menu-title = STEALTH MISSION 89
menu-subtitle = MISSIOONIPLANEERIMISE SÜSTEEM
menu-single-mission = ÜKSIKMISSIOON
    .facts =
        Üks missioon sinu valitud operatsioonialal
        Vali seaded, planeeri marsruut ja relvastus
menu-career = KARJÄÄR
    .facts =
        Pilootide andmed: auaste, autasud, lennud
        Teenistusperiood: 12 lendu ühel operatsioonialal
        Mida hävitad, jääb hävitatuks
menu-campaign = DÜNAAMILINE KAMPAANIA
    .facts =
        Dünaamiline kampaania reaalajas
        Vallu vaenlase linnad ja lennuväljad
        Missioonid hetkeolukorrast
menu-multiplayer = MITMIKMÄNG
    .facts = Koostöö dünaamilises kampaanias
    .join = Liitu avalikus nimekirjas oleva serveriga
    .host = Liitu serveriga või korralda kampaania ja lenda selles
menu-reference = TEATMIK
    .facts =
        Mõlema poole kõik lennukid, sõidukid, laevad ja õhutõrje
        Pööra ja suumi nende 3D-mudeleid
ref-helicopters = KOPTERID
ref-vehicles = MAISMAASÕIDUKID
ref-ships = LAEVAD
ref-missiles = RAKETID
ref-hint = Lohista pööramiseks, keri suumimiseks
ref-view-external = VÄLISVAADE
ref-view-front = VAADE EESMISELT ISTMELT
ref-view-back = VAADE TAGAISTMELT
ref-view-side = VAADE KÕRVALISTMELT
ref-fishing-boat = Relvastatud kalapaat
ref-trawler = Traaler
ref-submarine = Allveelaev
menu-options = SEADED
    .facts =
        Mäng: cockpiti, HUD-i ja avioonika stiil, auto trim
        Graafika, helitugevused, klahvide ja joystick'i sidumised
        Salvestatakse järgmisteks lendudeks
    .short = Mäng, graafika, heli ja juhtimine
menu-download = LAADI ALLA
    .facts =
        Töölauamäng Windowsile, Linuxile ja macOS-ile
        VR-i ja mitmikmänguga
        Steam Deck ja Steam Frame: Linuxi AppImage
menu-discord = DISCORD
    .facts =
        Lenda koos, teata vigadest ja jaga missioone
        Jälgi arendust
menu-quit = VÄLJU
    .facts = Välju töölauale
menu-quit-confirm = LÕPETADA MÄNG?
    .text = Tagasi töölauale.
menu-version = VERSIOON { $version }
menu-new-version = UUS VERSIOON { $version } ON SAADAVAL
    .facts = Avab allalaadimislehe

## Üksikmissiooni ekraan

menu-career-sortie = KARJÄÄRI LEND
menu-tour-sortie = { $pilot }  //  PERIOODI LEND { $sortie } / { $length }
menu-msn = MISSIOONIPLANEERIMISE SÜSTEEM  //  MSN { $seed }
menu-no-targets = Sellel teenistusperioodil pole enam püsti seisvaid sihtmärke
menu-plan-route = PLANEERI MARSRUUT
    .facts =
        Operatsiooniala kaart vaenlase radari ja SAM-ide katvusega
        Lisa, nihuta ja eemalda navigatsioonipunkte
        Sihtmärgid ja maandumisbaas jäävad paigale
menu-loadout = RELVASTUS
    .facts =
        Vali varustus igale relvaruumile või pülooni
        Algab briifingus antud relvadega
menu-generating = LOOMINE...
menu-back-records = Tagasi pilootide andmete juurde
menu-back-main = Tagasi peamenüüsse
menu-new-sortie = UUS LEND
menu-new-mission = UUS MISSIOON
    .facts =
        Loosib uued eesmärgid
        Säilitab kõik seaded ja algusaja
menu-load = LAADI
    .facts =
        Lennu ajal salvestatud missioonid (menüü: SALVESTA MISSIOON)
        Jätka sealt, kus need salvestati
menu-fly = LENDA
    .facts = Tõuse õhku briifitud missioonil
menu-lined-up = ALUSTA RAJAL
    .facts =
        Sees: alustad rajal stardivalmis
        Väljas: alustad perroonil ja ruleerid rajale; tiivamehed ruleerivad sinu järel
menu-cold-start = KÜLMKÄIVITUS
    .facts =
        Sees: perroonil on kõik välja lülitatud: käivita mootor, lülita avioonika sisse ja joonda INS
        Väljas: kõik sees ja joondatud
menu-fly-vr = LENDA VR-IS
    .facts =
        Taaskäivitab mängu VR-peakomplektis
        Lendab täpselt seda missiooni
    .no-mission = Loo kõigepealt missioon
    .no-runtime = Ükski OpenXR runtime (Monado, WiVRn, SteamVR) pole aktiivne
menu-vr-failed = VR-is käivitamine ebaõnnestus: { $error }

## Missiooni kokkuvõte

summary-theater = OPERATSIOONIALA
summary-situation = OLUKORD
summary-mission = MISSIOON
summary-opponents = VASTASED
summary-time = AEG
summary-weather = ILM
summary-fuel = KÜTUS
summary-night = Öö
summary-day = Päev
summary-time-value = { $daytime }  start { $depart }
summary-weather-value = { $sky }  nähtavus { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = Relvastus: { $stores }
summary-intelligence = LUURE
aircraft-rah66 =
    .facts =
        Varjatud luurehelikopter
        Sektsioonid: Hellfire või Stinger
        Raskesti nähtav radaril, aeglane või hõljumas
menu-ai-flight = AI lend
    .facts =
        AI lennukid
        Klassikaline: AI reaktiivlennukid lendavad nagu rööbastel püsikiirusel ega hooli neile tulistatud rakettidest
        Realistlik: sinu omaga sarnane lennumudel (tõukejõud, takistus, g-piirid): järsud pöörded ja tõusud maksavad neile kiirust
        Realistlik: nad kaitsevad end märgatud rakettide eest: põiklevad küljelt küljele kaugete lasude vastu, sukelduvad soojuspeibutiste või fooliumiga lähedaste eest
menu-terrain = Maastik
    .facts =
        Maastiku reljeef
        Klassikaline: algse mängu lame maa (mäed jäävad)
        Realistlik: lainjad künkad ja kõrgemad kõrgendikud; maaüksused, SAM-kohad ja piloodid võivad nende taha peituda
aircraft-oh58 =
    .facts =
        Relvastatud luurehelikopter, väle
        Kandurid: Hellfire, Stinger või 12,7 mm konteinerid
        Mastile paigaldatud sihik, kiivrinäidik
aircraft-ch47 =
    .facts =
        Tandemrootoritega kaubahelikopter
        Riputab varustus- ja logistikakoormaid
        Pole pöördemomenti tasakaalustada: rootorid tühistavad teineteist
aircraft-c5 =
    .facts =
        Neljamootoriline strateegiline transpordilennuk
        Veab laskemoona lennubaaside vahel
        Raske: aeglane kalduma ja nina tõstma
aircraft-ac130 =
    .facts =
        Küljelt tulistav suurtükilennuk
        40 mm ja 105 mm kahurid, suunatud konteineriga
        Tiirle vasakule, et kahurid ulatuksid

menu-wind = Tuul
wind-random = Juhuslik
    .facts =
        Vastab ilmale: äikesetormid puhuvad kõige tugevamalt
        Muutub iga uue missiooniga
wind-calm = Tuulevaikus
    .facts =
        0-3 kt
        Rahulik õhk, peegelsile meri
wind-light = Nõrk
    .facts =
        5-10 kt
        Väikesed lained
wind-moderate = Mõõdukas
    .facts =
        12-18 kt, puhangud kuni 25 kt
        Valged vahupead, laevad õõtsuvad veidi
wind-strong = Tugev
    .facts =
        20-30 kt, puhangud kuni 45 kt
        Turbulents madalal, tormine meri
wind-gale = Torm
    .facts =
        32-45 kt, puhangud kuni 65 kt
        Tugev turbulents, kõrge laine, liikuvad lennukikandja tekid
