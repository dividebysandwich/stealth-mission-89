# Päävalikko ja yksittäisen tehtävän näyttö (src/menu.rs).

## Operaatioalueet (stealth_host::theater::THEATERS)

theater-libya = Libya (1986)
    .facts =
        Sirtinlahti ja Libyan rannikko
        Operaatio El Dorado Canyonin aika
        Useimpina päivinä selkeä aavikkotaivas
theater-persian_gulf = Persianlahti (1984)
    .facts =
        Iranin ja Irakin tankkerisodan aika
        Meren ja rannikkoaavikon yllä
        Kaikista operaatioalueista selkein sää
theater-north_cape = Pohjoiskap
    .facts =
        Arktinen Norja ja Kuolan niemimaa
        Neuvostoliiton Pohjoisen laivaston kotipaikka
        Usein matala pilvikerros
theater-central_europe = Keski-Eurooppa
    .facts =
        Nato vastaan Varsovan liitto Saksan yllä
        Selkeä taivas vain 15 % ajasta
theater-vietnam = Vietnam
    .facts =
        Hanoin ja Haiphongin alue
        Viidakkoa ja vuoristoa
        Ukkosmyrskyjä 30 %:ssa tehtävistä
theater-middle_east = Lähi-itä
    .facts =
        Itäinen Välimeri ja Levantti
        Enimmäkseen selkeä taivas
theater-desert_storm = Desert Storm
    .facts =
        Kuwait ja Irak, 1991
        F-117A:n todellinen taistelukaste
        Enimmäkseen selkeä aavikkotaivas
theater-cuba = Kuuba
    .facts =
        Karibian saarioperaatioalue
        Meri- ja maamaaleja
        Trooppinen: myrskyjä 15 %:ssa tehtävistä
theater-korea = Korea
    .facts =
        Korean niemimaa DMZ:n pohjoispuolella
        Vuoristoista maastoa
        Vaihteleva sää, mikä tahansa taivas on mahdollinen
theater-ukraine = Ukraina (2026)
    .facts =
        Itä-Ukraina, Krim ja Etelä-Venäjä
        Rintamalinja Harkovasta Hersoniin palaa
        Avointa viljelysmaata, rintaman raunioituneita kaupunkeja
theater-gulf_of_finland = Suomenlahti (2027)
    .facts =
        Etelä-Suomi, Viro ja Pietarin alue
        Sota syttyy Suomen ja Viron rajoilla
        Havumetsää, järviä ja harmaa pohjoinen meri
theater-suwalki = Suwałkin käytävä (2027)
    .facts =
        Kaliningrad, Koillis-Puola, Liettua ja Länsi-Valko-Venäjä
        Venäjän pihtiliike sulkeutuu Suwałkin käytävän ympärille
        Järviä, metsiä ja peltoja

## Tilanteet (toimintasäännöt)

roe-0 = Kylmä sota
    .facts =
        Salainen rauhanajan operaatio
        Huomaamatta pysyminen on tärkeintä
        Vähemmän vihollisen koneita partioimassa
        Tarkat toimintasäännöt ovat tehtävänannossa
roe-1 = Rajoitettu sota
    .facts =
        Alueellinen asekonflikti
        Vihollisen ilmatorjunta on hälytystilassa
        Enemmän vihollisen koneita kuin kylmässä sodassa
roe-2 = Perinteinen sota
    .facts =
        Täysimittainen sota
        Kaikki vihollisen joukot ovat toiminnassa
        Enemmän vihollisen koneita kuin kylmässä sodassa

## Tehtävätyypit

kind-strike = Isku
    .facts =
        Tuhoa, valokuvaa tai saavuta maamaali
        Pää- ja sivutavoite
        Ilma-maa-aseistus
kind-air = Ilmataistelu
    .facts =
        Sieppaa vihollisen kone
        Kuljetuskoneita, pommittajia tai hävittäjäpartioita
        Ilma-ilma-ohjusaseistus
kind-strike-training = Iskuharjoitus
    .facts =
        Harjoitusiskutehtävä
        Opettele aseet ja navigointi
kind-air-training = Ilmataisteluharjoitus
    .facts =
        Ilma-ilma-harjoitustehtävä
        Opettele siepaukset ja ohjukset
kind-drone-defense = Dronetorjunta
    .facts =
        Vain Ukraina, Suomenlahti ja Suwałkin käytävä
        Pysäytä Geran-hyökkäysdronejen aalto ennen kuin se osuu kaupunkiin tai ydinvoimalaan
        Pommita sen jälkeen niiden laukaisupaikka
kind-cap = Taistelupartio
    .facts =
        Puolusta lentokenttää tai paikkaa muutaman minuutin rynnäkkökoneilta
        Ei maamaalia; ilmataisteluohjukset
kind-intercept = Torjunta
    .facts =
        Ammu rynnäkkökoneet alas ennen kuin ne ehtivät kohteeseensa
        Ei maamaalia; ilmataisteluohjukset
kind-cas = Lähitulituki
    .facts =
        Tuhoa panssarijoukko paikan ympärillä tai liikkuva kolonna
        A-10:lle, helikoptereille ja kaikille rynnäkkökoneille
quick-patriot = Patriot-patteri
    .facts =
        Miehitä Patriot-patterin konsoli
        Vihollisen rynnäkkökoneet hyökkäävät sen suojaamalle lentokentälle
quick-gepard = Gepard
    .facts =
        Miehitä Gepard-ilmatorjuntapanssari
        Helikopterit, lentokoneet ja iskulennokit hyökkäävät sen suojaamalle lentokentälle
quick-drones = Lennokkien komentokeskus
    .facts =
        Lennätä tiedustelu-, isku- ja torjuntalennokkeja rintamalta
        Etsi ja tuhoa lähellä olevat vihollisen tykit ja ohjukset

## Vastustajat

opponents-0 = Vihreät
    .facts =
        Kokemattomat vihollismiehistöt
        Helpoin taso
opponents-1 = Tavalliset
    .facts =
        Keskitasoiset vihollismiehistöt
        Oletustaso
opponents-2 = Veteraanit
    .facts =
        Taitavat vihollismiehistöt
        Enemmän aluksia ja partioita
opponents-3 = Eliitti
    .facts =
        Vihollisen parhaat lentäjät ja SAM-miehistöt
        Vaikein taso
opponents-free = Vapaa lento
    .facts =
        Ei vihollisjoukkoja, vain omia koneita
        Lennä reitti satunnaisten paikkojen yli tai minne haluat
section-air-defences = Ilmatorjunta
air-defences-none = Ei mitään
    .facts =
        Ei SAM-asemia eikä tykkejä
        Vain vihollisen hävittäjät ovat uhka
air-defences-low = Kevyt
    .facts =
        Noin puolet SAM-asemista, vanhempia tyyppejä
        Puolet tykeistä
air-defences-normal = Normaali
    .facts =
        Tilanteen ja vastustajien mukaan
        Oletustaso
air-defences-high = Raskas
    .facts =
        Kaikki SAM-asemat miehitetty, uudempia tyyppejä
        Kaksi kertaa enemmän tykkejä
section-enemy-aircraft = Vihollisen koneet
enemy-aircraft-none = Ei mitään
    .facts =
        Ei vihollisen hävittäjiä
        Ilmatehtävän maali lentää silti
enemy-aircraft-low = Vähän
    .facts =
        Puolet partioista
        Enintään kaksi hälytyslähtöä
enemy-aircraft-normal = Normaali
    .facts =
        Tilanteen ja vastustajien mukaan
        Oletustaso
enemy-aircraft-high = Paljon
    .facts =
        Toinen partio jokaisen viereen
        Hälytyslähtöjä kaksi kertaa useammin
section-length = Tehtävän pituus
length-short = Lyhyt
    .facts =
        Kohteet lähellä tukikohtia
        Lyhyet osuudet, noin puolet tavallisesta reitistä
length-medium = Keskipitkä
    .facts =
        Tavalliset etäisyydet
        Vakioasetus
length-long = Pitkä
    .facts =
        Kaukaiset tukikohdat ja kohteet
        Pitkät osuudet, noin puolitoistakertainen reitti
section-support = Tuki
support-none = Ei mitään
    .facts =
        Lennät yksin
support-wingman = Siipimiehet
    .facts =
        1–3 tekoälysiipimiestä omalla konetyypilläsi
        Tottelevat radiokäskyjäsi
support-sead = SEAD-osasto
    .facts =
        F-16:t nousevat ennen sinua
        HARM-ohjukset reittisi SAM-asemiin
support-both = Siipimiehet + SEAD
    .facts =
        Tekoälysiipimiehet ja F-16:t edelläsi
        HARM-ohjukset reittisi SAM-asemiin
ff-title = Vapaa lento
ff-summary = Vihollisjoukkoja ei ole missään: vain omia koneita ja yksiköitä. Lennä minne haluat.
ff-objective = Ehdotettu reitti: { $route }, sitten takaisin kohteeseen { $base }.

## Sää

sky-random = Satunnainen
    .facts =
        Arvotaan operaatioalueen ilmaston mukaan
        Muuttuu jokaisen uuden tehtävän mukana
        Pilvet estävät näköyhteyden kummaltakin puolelta
sky-clear = Selkeä
    .facts =
        Ei pilviä
        Näkyvyys 40 km
        Klassisen DOS-ajan taivas
sky-scattered = Hajanainen
    .facts =
        Kumpupilviä 20-45 %, alaraja 2500-6000 ft
        Joskus ohut keskipilvi korkealla
        Näkyvyys 30 km
sky-broken = Puolipilvinen
    .facts =
        Kumpupilviä 45-70 %, alaraja 2000-5000 ft
        Usein kerrospilvikerros yllä
        Näkyvyys 25 km
sky-overcast = Pilvinen
    .facts =
        Kerrospilviä 80-100 %, alaraja 1500-5000 ft
        Muutamia kumpupilven riekaleita alapuolella
        Näkyvyys 20 km
sky-storm = Myrsky
    .facts =
        Ukkospilvitornit jopa 40000 ft:iin
        Matalia kerros- ja kumpupilviä 1000 ft:stä alkaen
        Näkyvyys 8 km
menu-random-cover = Satunnainen peitto
    .facts =
        Pääpilvikerroksen peitto arvotaan sään mukana
        Poista valinta, jos haluat asettaa sen itse
        Pääkerros: kerrospilvi pilviselle ja myrskylle, muuten kumpupilvi
menu-cover-slider =
    .facts =
        Kuinka suuren osan taivaasta pääkerros peittää
        Ei vaikutusta selkeällä taivaalla

## Kuu

moon-date = Tehtävän päivämäärä
    .facts =
        Tehtävänannon päivämäärän todellinen kuu
        Vaatii vuorokaudenajan kytkimen (moderni)
moon-0 = Uusikuu
    .facts =
        Ei kuunvaloa: musta yö, vain valot ja tähdet
        Vihollisen lentäjät näkevät sinut 2 km:n päästä
moon-1 = Kasvava sirppi
    .facts = Ohut kuu iltataivaalla, laskee ennen keskiyötä
moon-2 = Ensimmäinen neljännes
    .facts = Puoliksi valaistu, illalla taivaalla, laskee keskiyön aikaan
moon-3 = Kasvava kuu
    .facts = Kirkas, taivaalla iltapäivästä keskiyön jälkeiseen aikaan
moon-4 = Täysikuu
    .facts =
        Taivaalla koko yön, keskiyöllä korkealla
        Vihollisen lentäjät näkevät sinut 4 km:n päästä
moon-5 = Vähenevä kuu
    .facts = Kirkas, nousee illalla, taivaalla aamuun asti
moon-6 = Viimeinen neljännes
    .facts = Puoliksi valaistu, nousee keskiyön aikaan
moon-7 = Vähenevä sirppi
    .facts = Ohut kuu nousee ennen aamunkoittoa

## Koneet

aircraft-f117 =
    .facts =
        Häivehyökkäyskone
        Aliääninen, 7 g
        Kuten oikea: 2 asekuilua, ei tykkiä
aircraft-f117retro =
    .facts =
        Klassisen pelin F-117A
        Klassinen ohjaamo, 4 asekuilua, tykki
        Ilmataisteluohjukset, suurempi tutkapoikkipinta
aircraft-f16 =
    .facts =
        Monitoimihävittäjä
        Mach 2 -luokka, 9 g, nopea kallistus
        F-16-ohjaamo RWR:llä
aircraft-f22 =
    .facts =
        Häivetekniikkaa käyttävä ilmaherruushävittäjä
        Mach 2 -luokka, superristeily, 9 g
        Sisäiset asekuilut, työntövoiman suuntaus
aircraft-fa18e =
    .facts =
        Monitoimihävittäjä, lentotukialuksilta
        Mach 1,6 – 7,5 g
        Lasiohjaamo, kosketusnäyttö-UFC
aircraft-ea18g =
    .facts =
        Elektroninen hyökkäys, lentotukialuksilta
        Häiritsee vihollisen tutkia iskun tieltä
        Kaksi istuinta: lentäjä ja elektronisen sodankäynnin upseeri
aircraft-f14 =
    .facts =
        Lentotukialuksen laivastonpuolustushävittäjä, kaksi miehistön jäsentä peräkkäin
        Mach 1,9, kääntösiivet, Phoenix-ohjukset
        Analoginen ohjaamo, RIO:n tutkanäytöt
aircraft-f111 =
    .facts =
        Pitkän kantaman matalalentorynnäkkökone, kaksi miestä rinnakkain
        Mach 2, kääntyvät siivet, maastonseurantatutka
        Pave Tack -säiliö, analoginen ohjaamo ja kaksi MFD:tä
aircraft-f4e =
    .facts =
        Vietnamin sodan aikainen hävittäjäpommittaja, lentäjä ja asejärjestelmäupseeri
        Mach 2,2, M61-tykki nokan alla
        Sparrowit neljässä syvennyksessä rungon alla, Sidewinderit
aircraft-f15e =
    .facts =
        Kaksoisroolin rynnäkköhävittäjä, lentäjä ja asejärjestelmäupseeri
        Mach 2,3, M61-tykki, maastonseurantatutka
        Pommit riveittäin konformaalitankeissa, LANTIRN-säiliöt
aircraft-f35c =
    .facts =
        Lentotukialuksen häivetekniikkaa käyttävä monitoimihävittäjä
        Mach 1,6, 7,5 g, panoraamakosketusnäyttöohjaamo
        Sisäiset asekuilut, siipikannattimet raskaille kuormille
aircraft-rafale =
    .facts =
        Monitoimihävittäjä, deltasiipi ja canard-siivekkeet
        Mach 1,8, 9 g, 30 mm:n tykki, maastonseuranta
        Kosketusnäyttöohjaamo; MICA-ohjukset, Hammer-pommit
aircraft-typhoon =
    .facts =
        Ketterä canard-deltasiipinen hävittäjä
        Mach 2, 9 g, 27 mm:n tykki, superristeily
        Pistematriisinäytöin varustetut näppäimet; Meteor- ja ASRAAM-ohjukset
aircraft-a6 =
    .facts =
        Lentotukialusten jokasään rynnäkkökone, kaksi miehistön jäsentä rinnakkain
        Aliääninen, 6,5 g, ei jälkipoltinta
        Analoginen ohjaamo: VDI ja tutkanäytöt
aircraft-tornado =
    .facts =
        Matalalento-iskukone
        Kääntösiivet kääntyvät nopeuden mukana
        Moderni ohjaamo, kolme MFD:tä
aircraft-a10 =
    .facts =
        Lähitukikone
        Hidas ja kestävä, 30 mm:n tykki
        A-10C-ohjaamo, kaksi MFD:tä
aircraft-av8b =
    .facts =
        V/STOL-rynnäkkökone
        Työntövoiman suuntaus: leijunta, laskeutuu minne vain
        Suutinvipu: R / F, Shift rajoittimiin
aircraft-uh60 =
    .facts =
        Yleiskäyttöhelikopteri
        Kuljettaa joukkoja: laskeudu maalin lähelle
        Syklinen ja kollektiivinen ohjain
aircraft-ah1z =
    .facts =
        Taisteluhelikopteri
        Tornitykki, Hellfire-ohjuksia, AIM-9
        Tykki ja Hellfire-ohjukset seuraavat podia
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Taisteluhelikopteri, kaksipaikkainen
        Tornitykki, Hellfire- ja Stinger-ohjuksia
        Toinen pelaaja voi lentää ampujana
aircraft-mh60r =
    .facts =
        Sukellusveneentorjuntahelikopteri, lentotukialuksilta
        Kaikuluotainpoijut, upotettava kaikuluotain, MAD, Mk 54
        Toinen pelaaja voi toimia sensorioperaattorina

## Osiot ja ryhmät

section-theater = Operaatioalue
section-era = Aikakausi
era-native = Alueen oma
    .facts =
        Jokainen operaatioalue rakennettuna, omana vuotenaan
        Kaikki koneet ja aseet
era-vietnam = Vietnamin sodan aika (1960-1975)
    .facts =
        MiG-17:t, MiG-21:t ja SA-2:t
        F-4, A-6 ja F-111: ei AMRAAMia, HARMia eikä häivetekniikkaa
era-cold-war = Kylmä sota (1976-1999)
    .facts =
        MiG-29:t, Flankerit ja SA-10
        Häivetekniikka, Tornado ja F-16
era-modern = Nykyaika (2000-2030)
    .facts =
        Su-35:t, S-400:t ja Pantsirit
        F-22, Super Hornet ja NASAMS
era-any-aircraft = Mikä tahansa kone
    .facts =
        Lennä minkä tahansa aikakauden koneilla ja aseilla
        Vihollinen ja sen ilmatorjunta pysyvät aikakaudessa
section-opponents = Vastustajat
section-situation = Tilanne
section-mission = Tehtävä
section-moon = Kuu
section-start-time = Aloitusaika
section-weather = Sää
section-realism = Realismi
section-tacview = Tacview
section-mission-summary = Tehtävän yhteenveto
section-briefing = Tehtävänanto
group-mission = Tehtävä
group-conditions = Olosuhteet
group-vehicle = Ajoneuvo
group-simulation = Simulaatio

## Tehtävän asetukset

menu-start-random = Satunnainen
    .facts =
        Arvotaan jokaiselle uudelle tehtävälle, kuten klassisessa tilassa
        06:00-08:00 päivällä tai 18:00-20:00 yöllä
        Poista valinta, jos haluat valita kellonajan
menu-start-slider =
    .facts =
        Lentoonlähdön aika
        Yö klo 18:00-06:00
        UUSI TEHTÄVÄ säilyttää sen
menu-crash-protection = Törmäyssuoja
    .facts =
        Nostaa koneen automaattisesti lähellä maata (teline sisällä)
        Maakosketus ja törmäykset eivät ole kohtalokkaita
        Pois: maahan voi aina osua
menu-tacview-real-time = Reaaliaikainen telemetria
    .facts =
        Lähettää lennon Tacviewiin lentäessäsi
        Tacviewissa: Record > Real-Time Telemetry
        Osoite 127.0.0.1, portti 42674 (--tacview-address)
switch-game = PELI
switch-real = TODELLINEN
menu-damage = Vauriot
    .facts =
        Aseiden vaikutus
        Peli: klassinen vaurio; osumat kasautuvat mutta eivät koskaan pudota konetta
        Realistinen: ohjusosuma voi tuhota koneen (pelastaudu!), vaurioittaa useampia järjestelmiä ja aiheuttaa usein tulipalon, joka sammuu itsestään tai räjäyttää koneen
        Realistinen: vaurioituneet ohjauspinnat saavat koneen epätrimmiin tai heilumaan
menu-guidance = Ohjaus
    .facts =
        Ohjusten ohjaus
        Klassinen: ohjukset lentävät suoraan maaliinsa
        Realistinen: suhteellinen navigointi törmäyspisteeseen; moottorit palavat loppuun ja ohjukset liitävät eteenpäin menettäen nopeutta jokaisessa käännöksessä (savua vain moottorin palaessa)
        Realistinen: SAM-ohjukset nousevat kaukaisiin maaleihin korkealentoratana; AIM-120 lentää 3 s suoraan (nosta nokkaa lobbausta varten)
menu-air-defence = Ilmatorjunta
    .facts =
        Matalan korkeuden ilmatorjunta
        Klassinen: vain SAM-asemat ja hävittäjät
        Realistinen: tutkaohjatut ZSU-23-4-tykit (niiden tutka näkee sinut kuten SAM:n) ja S-60-ilmatorjuntapatterit vartioivat lentokenttiä ja maaleja; kaupunkien MANPADS-ryhmät ampuvat SA-14-ohjuksia näkemäänsä
        Matala lento puolustettujen paikkojen yllä muuttuu vaaralliseksi; pommit ja tykit tuhoavat tykit

## Päänäyttö

menu-title = STEALTH MISSION 89
menu-subtitle = TEHTÄVÄNSUUNNITTELUJÄRJESTELMÄ
menu-single-mission = YKSITTÄINEN TEHTÄVÄ
    .facts =
        Yksi tehtävä valitsemallasi operaatioalueella
        Valitse asetukset, suunnittele reitti ja aseistus
menu-career = URA
    .facts =
        Lentäjän tiedot: arvo, kunniamerkit, lennot
        Palveluskausi: 12 lentoa yhdellä operaatioalueella
        Se mitä tuhoat, pysyy tuhottuna
menu-campaign = DYNAAMINEN KAMPANJA
    .facts =
        Dynaaminen kampanja reaaliajassa
        Valtaa vihollisen kaupungit ja lentokentät
        Tehtävät elävästä tilanteesta
menu-multiplayer = MONINPELI
    .facts = Yhteistyö dynaamisessa kampanjassa
    .join = Liity palvelimeen julkiselta listalta
    .host = Liity palvelimeen tai isännöi kampanja ja lennä siinä
menu-reference = HAKUTEOS
    .facts =
        Molempien puolten kaikki lentokoneet, ajoneuvot, alukset ja ilmatorjunta
        Käännä ja zoomaa niiden 3D-malleja
ref-helicopters = HELIKOPTERIT
ref-vehicles = MAA-AJONEUVOT
ref-ships = ALUKSET
ref-missiles = OHJUKSET
ref-hint = Käännä vetämällä, zoomaa rullaamalla
ref-view-external = ULKONÄKYMÄ
ref-view-front = NÄKYMÄ ETUISTUIMELTA
ref-view-back = NÄKYMÄ TAKAISTUIMELTA
ref-view-side = NÄKYMÄ VIEREISELTÄ ISTUIMELTA
ref-fishing-boat = Aseistettu kalastusvene
ref-trawler = Troolari
ref-submarine = Sukellusvene
menu-options = ASETUKSET
    .facts =
        Peli: ohjaamon, HUD:n ja avioniikan tyyli, autotrimmi
        Grafiikka, äänenvoimakkuudet, näppäin- ja ohjaussauvamääritykset
        Tallennetaan seuraavia lentoja varten
    .short = Peli, grafiikka, ääni ja ohjaus
menu-download = LATAA
    .facts =
        Työpöytäpeli Windowsille, Linuxille ja macOS:lle
        VR:llä ja moninpelillä
        Steam Deck ja Steam Frame: Linuxin AppImage
menu-discord = DISCORD
    .facts =
        Lennä yhdessä, ilmoita virheistä ja jaa tehtäviä
        Seuraa kehitystä
menu-quit = LOPETA
    .facts = Poistu työpöydälle
menu-quit-confirm = LOPETETAANKO PELI?
    .text = Takaisin työpöydälle.
menu-version = VERSIO { $version }
menu-new-version = UUSI VERSIO { $version } SAATAVILLA
    .facts = Avaa lataussivun

## Yksittäisen tehtävän näyttö

menu-career-sortie = URAN LENTO
menu-tour-sortie = { $pilot }  //  PALVELUSKAUDEN LENTO { $sortie } / { $length }
menu-msn = TEHTÄVÄNSUUNNITTELUJÄRJESTELMÄ  //  MSN { $seed }
menu-no-targets = Tälle palveluskaudelle ei ole jäänyt pystyssä olevia maaleja
menu-plan-route = SUUNNITTELE REITTI
    .facts =
        Operaatioalueen kartta vihollisen tutka- ja SAM-peittoalueineen
        Lisää, siirrä ja poista navigointipisteitä
        Maalit ja laskeutumistukikohta pysyvät paikoillaan
menu-loadout = ASEISTUS
    .facts =
        Valitse asekuorma jokaiseen kuiluun tai kannattimeen
        Alkaa tehtävänannon mukaisilla aseilla
menu-generating = LUODAAN...
menu-back-records = Takaisin lentäjätietoihin
menu-back-main = Takaisin päävalikkoon
menu-new-sortie = UUSI LENTO
menu-new-mission = UUSI TEHTÄVÄ
    .facts =
        Arpoo uudet tavoitteet
        Säilyttää kaikki asetukset ja aloitusajan
menu-load = LATAA
    .facts =
        Lennon aikana tallennetut tehtävät (valikko: TALLENNA TEHTÄVÄ)
        Jatka siitä, mihin ne tallennettiin
menu-fly = LENNÄ
    .facts = Lähde lentoon tehtävänannon mukaiseen tehtävään
menu-lined-up = ALOITA KIITOTIELTÄ
    .facts =
        Päällä: aloitat kiitotieltä lentoonlähtövalmiina
        Pois: aloitat asematasolta ja rullaat kiitotielle; siipimiehet rullaavat perässäsi
menu-cold-start = KYLMÄKÄYNNISTYS
    .facts =
        Päällä: asematasolla kaikki on sammutettu: käynnistä moottori, kytke avioniikka ja kohdista INS
        Pois: kaikki päällä ja kohdistettu
menu-fly-vr = LENNÄ VR:SSÄ
    .facts =
        Käynnistää pelin uudelleen VR-laseissa
        Lentää täsmälleen tämän tehtävän
    .no-mission = Luo ensin tehtävä
    .no-runtime = Mikään OpenXR-ajoympäristö (Monado, WiVRn, SteamVR) ei ole käynnissä
menu-vr-failed = VR-käynnistys epäonnistui: { $error }

## Tehtävän yhteenveto

summary-theater = OPERAATIOALUE
summary-situation = TILANNE
summary-mission = TEHTÄVÄ
summary-opponents = VASTUSTAJAT
summary-time = AIKA
summary-weather = SÄÄ
summary-fuel = POLTTOAINE
summary-night = Yö
summary-day = Päivä
summary-time-value = { $daytime }  lähtö { $depart }
summary-weather-value = { $sky }  näkyvyys { $vis } km
summary-fuel-value = { $fuel } lb
summary-armament = Aseistus: { $stores }
summary-intelligence = TIEDUSTELU
aircraft-rah66 =
    .facts =
        Häivetiedustelukopteri
        Lokerot: Hellfire tai Stinger
        Vaikea nähdä tutkassa, hidas tai leijunnassa
menu-ai-flight = Tekoälyn lento
    .facts =
        Tekoälyn koneet
        Klassinen: tekoälyn suihkukoneet lentävät kuin kiskoilla vakionopeudella eivätkä välitä niitä kohti ammutuista ohjuksista
        Realistinen: sinun kaltaisesi lentomalli (työntövoima, vastus, g-rajat): tiukat kaarrot ja nousut maksavat niille nopeutta
        Realistinen: ne puolustautuvat huomaamiaan ohjuksia vastaan: kaartelevat puolelta toiselle kaukaisia laukauksia vastaan, sukeltavat soihtujen tai silpun kanssa läheisiltä
menu-terrain = Maasto
    .facts =
        Maaston korkeus
        Klassinen: alkuperäisen pelin tasainen maa (vuoret pysyvät)
        Realistinen: aaltoilevat kukkulat ja korkeammat ylängöt; maayksiköt, SAM-paikat ja lentäjät voivat piiloutua niiden taakse
aircraft-oh58 =
    .facts =
        Aseistettu tiedustelukopteri, ketterä
        Pylonit: Hellfire, Stinger tai 12,7 mm:n kotelot
        Mastoon asennettu tähtäin, kypäränäyttö
aircraft-ch47 =
    .facts =
        Tandemroottorinen rahtihelikopteri
        Kuljettaa huolto- ja logistiikkakuormia ripustettuna
        Ei vääntömomenttia vastustettavana: roottorit kumoavat toisensa
aircraft-c5 =
    .facts =
        Nelimoottorinen strateginen kuljetuskone
        Lentää ammuksia lentotukikohtien välillä
        Raskas: kallistuu ja nostaa nokkaa hitaasti
aircraft-ac130 =
    .facts =
        Sivulle ampuva tykkikone
        40 mm:n ja 105 mm:n tykit suunnataan säiliöllä
        Kierrä vasemmalle saadaksesi tykit maaliin

menu-wind = Tuuli
wind-random = Satunnainen
    .facts =
        Sään mukaan: ukkoset puhaltavat kovimmin
        Vaihtuu joka tehtävässä
wind-calm = Tyyni
    .facts =
        0-3 kt
        Tyyni ilma, peilityyni meri
wind-light = Heikko
    .facts =
        5-10 kt
        Pieniä aaltoja
wind-moderate = Kohtalainen
    .facts =
        12-18 kt, puuskissa 25 kt
        Vaahtopäitä, alukset keinuvat hieman
wind-strong = Navakka
    .facts =
        20-30 kt, puuskissa 45 kt
        Turbulenssia matalalla, kova merenkäynti
wind-gale = Myrsky
    .facts =
        32-45 kt, puuskissa 65 kt
        Kova turbulenssi, korkea merenkäynti, liikkuvat lentotukialusten kannet
