# ASETUKSET-ikkuna (src/options.rs) ja sen sivut lennon aikaisessa valikossa.

options-title = ASETUKSET
options-tab-game = PELI
options-tab-graphics = GRAFIIKKA
options-tab-sound = ÄÄNI
options-tab-controls = OHJAUS
options-footer = Tallennetaan seuraavia lentoja varten; realismikytkimet valitaan aina pelikohtaisesti

## PELI

options-section-language = Kieli
options-section-classic-modern = Klassinen / moderni
options-hud = HUD
    .facts =
        Moderni: korkearesoluutioinen vihreä F-16-tyylinen HUD, tilat NAV, AA ja AG
        Klassinen: DOS-ajan HUD
options-avionics = Avioniikka
    .facts =
        Moderni: F-16-tyyliset MFD-formaatit kummallakin MFD:llä (tilannenäyttö, HARM, tähtäinpodi, kartta, asekuorma) ja liikutettava kursori
        Klassinen: kartta ja TAC vasemmalla, kamera, WAY, WPN ja ORD oikealla
options-flight-model = Lentomalli
    .facts =
        Moderni: aerodynaaminen lentomalli ja fly-by-wire: sauva ohjaa nousu- ja kallistusnopeutta; vapautettuna nokka pysyy paikallaan ja lentorata säilyy
        Klassinen: DOS-ajan lentomalli
options-section-flying = Lentäminen
options-auto-trim = Autotrimmi
    .facts =
        Kun sauva on vapaana, trimmi pitää asennon siinä, mihin sen jätit
        Helikopterit: nokka ei enää nouse nopeuden mukana; suihkukoneet: vaurioituneet ohjauspinnat trimmataan pois
        Manuaalinen trimmi: Alt + nuolinäppäimet, Alt + Home keskittää sen
options-keep-time-accel = Pidä ajan kiihdytys päällä
    .facts =
        Kiihdytys ei enää katkea, kun sinut havaitaan, laukaiset aseen tai sinut ammutaan alas
        Sitä muuttavat vain TIME-painike ja { KEY("TimeAccel") } / { KEY("TimeNormal") }
options-tooltips = Ohjaamon työkaluvihjeet
    .facts = Mikä ohjaamon säädin tai näyttö on, hiiren tai VR-sormenpään alla
options-kill-cam = Tuhoamiskamera
    .facts = Muutama sekunti siitä, minkä aseesi tuhosi (ei matalalla, ohjus perässä eikä VR:ssä)
options-hit-feedback = Osumapalaute
    .facts = Kun aseesi tuhoaa jotain: vahvistusääni, tuhottujen lista ja nykäisy sauvassa, VR-ohjaimissa tai peliohjaimessa
options-player-labels = Pelaajien nimet
    .facts = Moninpeli: muiden lentäjien nimet heidän koneidensa yllä, etäisyydestä riippumatta
options-unit-icons = Yksiköiden kuvakkeet
    .facts = Merkit näkyvien lentokoneiden, ajoneuvojen ja alusten yllä: mikä se on, tyyppi, etäisyys (km), siniset omia, punaiset vihollisen. Nimien koko määrää niidenkin koon
options-label-size =
    .facts =
        Pelaajien nimien koko
        50 %: oletus
options-seat-height = Istuimen korkeus
    .facts =
        Kuinka korkealla istut ohjaamossa, näytöllä ja VR:ssä
        0 cm: koneen tavallinen silmien korkeus
options-section-vr-size = VR-ohjaamon koko
options-vr-size =
    .facts =
        Ohjaamon (ja maailman) koko lasien sisällä
        100 %: luonnollinen koko
options-section-updates = Päivitykset
options-update-check = Tarkista uudet versiot
    .facts =
        Kysyy jokaisella käynnistyksellä sivustolta stealth-mission.com, onko uudempaa versiota
        Päävalikko näyttää sen. Mitään ei ladata
options-section-gif = GIF-tallennus
options-gif-size = KOKO
options-gif-rate = KUVAT
options-gif-scale-100 =
    .facts = Ikkunan täysi tarkkuus: suuret tiedostot
options-gif-scale-25 =
    .facts = Pienet tiedostot
options-gif-rate-50 =
    .facts = Vain kun peli pyörii 100 fps:n tai suuremmalla nopeudella (joka toinen kuva tallennetaan)
options-gif-hint = F12 (ellei vaihdettu) aloittaa ja lopettaa; tallennetaan Kuvat-kansioon

## GRAFIIKKA

options-section-rendering = Piirto
options-shaders = Shaderit
    .facts =
        Moderni: hienovarainen suuntavarjostus, pehmeä etäisyyssumu
        Klassinen: tasainen varjostus
options-shadows = Varjot
    .facts =
        Moderni: auringon varjot ohjaamossa ja maailmassa (kuormittaa GPU:ta)
        Klassinen: ei varjoja
options-point-lights = Pistevalot
    .facts =
        Moderni: ohjaamon yleisvalo ja näyttöjen valot; räjähdykset, savupilvet ja kiitotien valot valaisevat näkymää
        Klassinen: vain auringon ja taivaan valo
options-time-of-day = Vuorokaudenaika
    .facts =
        Moderni: aurinko ja kuu liikkuvat tehtävän kellon mukana, taivas tummuu ja kirkastuu auringon mukana; yöllä tähdet ja kuun vaihe
        Moderni: kuunvalo määrää, kuinka kauas vihollisen lentäjät näkevät sinut yöllä (2 km kuuttomana yönä, 4 km täysikuussa)
        Klassinen: hidas värien muutos ja paikallaan pysyvä aurinko
options-msaa = Reunanpehmennys (MSAA)
    .facts =
        Pehmeät reunat: 4x MSAA, VR:ssä 2x (kuormittaa GPU:ta)
        Pois: kovat pikselireunat
options-section-display = Näyttö
options-fullscreen = Koko näyttö
    .facts = Ikkuna täyttää näytön (myös Alt Enter tai F11)
options-window-size = Ikkunan koko
    .facts =
        Ikkunan koko pikseleinä, kun koko näyttö ei ole käytössä; säilyy seuraavaan käynnistykseen. Luettelossa ovat tälle näytölle mahtuvat koot
        Maksimi: koko työpöytä tehtäväpalkkia peittämättä
options-window-size-maximum = Maksimi
options-window-size-forced = Pois, kun koko näyttö on päällä
options-vsync = Pystytahdistus
    .facts = Kuvat odottavat näytön päivitystä: ei repeilyä. Pois: niin monta kuvaa kuin tietokone piirtää
options-fps-cap = Kuvataajuuden raja
    .facts = Enintään näin monta kuvaa sekunnissa: vähemmän virtaa, lämpöä ja tuuletinmelua (kannettavat)
options-fps-cap-off = Pois
options-fps-cap-vr = VR:ssä lasit määräävät kuvataajuuden
options-ui-scale = Valikkojen koko
    .facts = Valikkojen ja ikkunoiden koko sikäli kuin näytölle mahtuu. 100 %: niiden oma koko
options-preset = Esiasetus
options-preset-low = Matala
    .facts = Klassinen varjostus, yksinkertaiset pilvet, ei raskaita tehosteita: hitaille koneille
options-preset-medium = Keskitaso
    .facts = Moderni varjostus, keskitason pilvet, ei reunanpehmennystä, usvaa eikä pilvien varjoja
options-preset-high = Korkea
    .facts = Uuden pelaajan asetukset: moderni varjostus, reunanpehmennys, tehosteet päällä
options-preset-ultra = Ultra
    .facts = Kaikki päällä: varjot, pistevalot, parhaat pilvet ja kaikki tehosteet, 15 km maisemaa
options-preset-custom = (omat)
options-detect = TUNNISTA
    .facts = Mittaa koneen kuvataajuuden Korkeasta alkaen ja laskee yksityiskohtia, kunnes valikko pyörii sujuvasti (muutama sekunti)
options-reset = PALAUTA VÄLILEHTI
    .facts = Tämän välilehden asetukset oletuksiin (kysyy ensin)
options-reset-confirm = PALAUTETAANKO { $tab }?
    .text = Nämä asetukset palaavat uuden pelaajan asetuksiin. Kieli, äänet ja näppäimet säilyvät.
options-auto-detail = Maiseman automaattiset yksityiskohdat (VR)
    .facts =
        Lasien kanssa kaupunkien, metsien ja peltojen näkyvyysetäisyys lyhenee, kun ruudunpäivitys myöhästyy, ja kasvaa takaisin, kun aikaa jää yli
        Grafiikka-asetukset pysyvät valittuina
options-sun-moon = Aurinko ja kuu
    .facts =
        Aurinko taivaalla päivällä, kuu ja tähdet yöllä
        Kuu näyttää tehtävän vaiheen
options-scenery-distance = Maiseman piirtoetäisyys
    .facts = Kaukaiset taajamat: 7–30 km; pellot: 24–30 km. Puiden etäisyydet eivät muutu. VR:n automaattinen yksityiskohtaisuus voi lyhentää maiseman etäisyyksiä.
options-city-light-distance = Kaupunkivalojen etäisyys
    .facts = Katuvalot, ikkunat ja rakennusten varoitusvalot maiseman piirtoetäisyydestä riippumatta. Sää voi rajoittaa näkyvyyttä.
options-render-scale = Renderöintiskaala
    .facts = Piirtää 3D-näkymän pienemmällä resoluutiolla ja venyttää sen ikkunaan: nopeampi heikoilla näytönohjaimilla ja korkearesoluutioisilla näytöillä, hieman sumeampi. Valikot pysyvät terävinä. Ei VR:ssä.
options-render-scale-forced = Täysi resoluutio, kun Pixelize (Retro) on päällä
options-cloud-quality = Pilvet
cloud-quality-auto = Auto
    .facts = Matala VR:ssä, korkea näytöllä; määrää myös räjähdysten tarkkuuden
cloud-quality-billboard = Billboard
    .facts = Katsojaa kohti käännetyt litteät pilvitupsut tilavuuspilvien sijaan (nopein)
cloud-quality-polygon = Monikulmiot
    .facts = Tasavarjostetut monikulmiot, myös pilvipeite, ei untuvapilviä: kuten vanhoissa DOS-lentosimulaattoreissa
cloud-quality-low = Matala
    .facts = Karkeat pilvet kolmasosaresoluutiolla (nopein)
cloud-quality-medium = Keskitaso
    .facts = Puolet resoluutiosta, tarkemmat yksityiskohdat
cloud-quality-high = Korkea
    .facts = Täysi resoluutio, tarkimmat yksityiskohdat ja omavarjo (vie GPU-aikaa)
cloud-quality-ultra = Ultra
    .facts = Pilvikerros, kumpu- ja ukkospilvet läpi lennettävinä tilavuuksina (vie eniten GPU-aikaa)

## ÄÄNI

options-section-volume = Äänenvoimakkuus
options-volume-master = Pää
    .facts = Kaikki äänet
options-volume-engine = Moottori
    .facts = Oma moottorisi tai roottorisi sekä ympärilläsi kuuluvat koneet
options-volume-effects = Efektit
    .facts = Aseet, räjähdykset, laskuteline, radio ja muu
options-volume-warnings = Varoitukset
    .facts = Sakkaussummeri, tutka- ja ohjusvaroitukset, palohälytys, Sidewinder-äänet
options-volume-rwr = RWR
    .facts = Tutkavaroitusäänet, osana varoitusten äänenvoimakkuutta
options-section-rwr-tones = Tutkavaroitusäänet
rwr-tones-all = KAIKKI
    .facts = Sinua valaiseva tutka, jokainen sinut havaitseva pyyhkäisy, ohjusten laukaisut
rwr-tones-detect = VAIN HAVAINTO
    .facts =
        Yksi ääni, kun tutka havaitsee sinut (uudelleen, kun tutkat ovat hetken kadottaneet sinut)
        Ja ohjusten laukaisut
rwr-tones-launch = VAIN LAUKAISUT
    .facts = Vain sinua kohti laukaistut ohjukset
rwr-tones-off = POIS
    .facts = Ei tutkavaroitusääniä (merkkivalot ja näytöt varoittavat silti)
options-section-cockpit = Ohjaamo
options-low-pass = Moottorin alipäästö
    .facts =
        Koneen sisällä moottori kuulostaa vaimeammalta (ohjaamokupu ja kypärä leikkaavat korkeat äänet)
        Pois: sama kuin ulkona

## OHJAUS

options-section-bindings = Näppäinmääritykset
options-keys-joystick = NÄPPÄIMET JA OHJAUSSAUVA
    .facts =
        Näppäinten, ohjaussauvan ja HOTAS-akselien sekä -painikkeiden määritys
        Tallennetaan seuraavia lentoja varten
options-mfd-panels = MFD-PANEELIT
    .facts =
        Omat MFD:t: ohjaamon näyttöjä näyttävät monitorit ja niiden painikkeet
options-section-mouse-flight = Hiiriohjaus
mouse-flight-relative = Suhteellinen
    .facts = Hiiri liikuttaa ohjauspistettä näytöllä: keskellä lennät suoraan, kauempana käännyt nopeammin
mouse-flight-absolute = Absoluuttinen
    .facts = Kone kallistuu ja nousee tai laskee hiiren liikkuessa ja pysähtyy sen mukana
options-section-head-tracking = Pään/silmien seuranta
options-head-tracking = Pään/silmien seuranta
    .facts =
        Pääsi kääntää ja liikuttaa näkymää ohjaamossa (työpöytä; VR:ssä lasit hoitavat sen)
        Seurantaohjelma (OpenTrack...): FreeTrack-ulostulo tai UDP osoitteeseen 127.0.0.1 portti 4242
        Home: nykyisestä pään asennosta tulee keskipiste
options-tracking = Seuranta ({ $source })
options-no-tracker = Seurantalaitetta ei kuulu: käynnistä seurantaohjelma

## EFFECTS

options-section-effects = Efektit
options-section-retro = Retro
effect-shake = Kameran tärinä
    .facts =
        Näkymä tärisee tykin, lähellä olevien räjähdysten, sakkauksen, kosketusten ja kiitotien mukana
        VR: ohjaamo värisee, pää pysyy paikallaan
effect-flashes = Taisteluvälähdykset
    .facts = Ilmatorjuntasirpaleet, räjähdykset ja ohjuslaukaisut valaisevat hetkeksi pilvet, maan ja ohjaamon
effect-barrage = Yöllinen sulkutuli
    .facts =
        Tavanomainen sota yöllä: kaupunkien tykit ampuvat sokkona jälkiluotia taivaalle, valonheittimet pyyhkivät niiden yli
        Kaupungin yllä olevat vihollisen droonit jäävät sen valonheittimiin ja vetävät puoleensa sen tykkien tulen
        Vain ulkonäön vuoksi: sulutus ei osu mihinkään
effect-cockpit-night = Ohjaamon yövalaistus
    .facts =
        Himmeä punainen valo ohjaamossa pimeän tultua (sinivihreä laseissa)
        Master caution sykkii meripihkanvärisenä paneelin yllä niin kauan kuin varoitus on päällä
effect-cockpit-sky = Taivaan valo ohjaamossa
    .facts =
        Taivas valaisee ohjaamon ylhäältä ja maa alhaalta, ei tasaisesti
        Kaarto ja kallistus muuttavat, mitkä pinnat saavat valoa
effect-cockpit-occlusion = Ympäristövarjostus ohjaamossa
    .facts =
        Varjostaa ohjaamoa siellä, missä sen omat osat peittävät taivaan: jalkatila, häikäisysuojan alla
        Lasketaan ohjaamon latautuessa
effect-screen-glare = Auringonvalo näytöillä
    .facts =
        Aurinko ja taivas heijastuvat näyttöjen lasista ja haalistavat kuvan
        Varjossa, häikäisysuojan alla, ne pysyvät selkeinä
effect-dial-glass = Mittarilasi
    .facts =
        Aurinko kiiltää ja taivas heijastuu mittareiden suojalasista
        Ei häikäisysuojan varjossa
effect-nvg = Yönäkölasit
    .facts =
        Kirkkaat valot turpoavat sädekehiksi, kuva rakeistuu enemmän pimeässä
        Työpöytä: lasien pyöreä näkökenttä
effect-snow = Lumi
    .facts = Pakkasrajan yläpuolella myrskyt tuovat lunta sateen sijaan: matalalla pohjoisessa talvella, korkealla kesällä
effect-mist = Maasumu
    .facts =
        Nykyaikaiset shaderit: sumu peittää alavan maan ja meren aamunkoitteessa, hämärässä ja yöllä
        Ohutta aavikoilla, ei lainkaan myrskyissä
effect-cloud-shadows = Pilvien varjot
    .facts = Nykyaikaiset shaderit: pilvien varjot alla olevalla maalla
effect-ground-detail = Maaston yksityiskohdat
    .facts =
        Nykyaikaiset shaderit: tasainen maa näyttää pintansa läheltä
        Viljarivit pelloilla, tupsut nurmessa, betonin ja asfaltin rakeisuus
effect-city-lights = Kaupungin valot
    .facts =
        Modernit varjostimet: kaupungit kimaltelevat yöllä pehmeinä valoina, tiheimmin keskustoissa
        Korkeissa rakennuksissa näkyy valaistuja ikkunoita
effect-world-light = Maailman valaistus
    .facts =
        Modernit varjostimet: aurinko valaisee maailman omalla värillään, taivas ja maa täyttävät varjot
        Lentokoneiden maali kiiltää ja heijastaa taivasta, usva hehkuu aurinkoa kohti
effect-glass = Lasin heijastukset
    .facts =
        Modernit varjostimet: lasi heijastaa taivasta
        Ohjaamokuvut, ikkunat ja lasitornit välkehtivät auringossa ja kuunvalossa
effect-water = Veden heijastukset
    .facts =
        Modernit varjostimet: meri ja järvet heijastavat taivasta aalloissaan
        Auringon ja kuun valo kimaltelee vedessä
        Tyynessä vedessä loivassa kulmassa katsottuna heijastuvat myös laivat, ranta ja lentokoneet (tietokone)
effect-ocean-waves = Simuloitu meri
    .facts =
        Vesiheijastusten kanssa: avomeren aallot simuloituna tuulen spektristä
        Todellinen maininki koneen ympärillä, alukset ja tukialukset keinuvat siinä
        Pois: kevyempi väreilevä meri Steam Framelle ja puhelimille
effect-vapour = Höyry ja roottorivirtaus
    .facts =
        Jyrkissä liikkeissä höyryvanat siivenkärjistä
        Lähellä äänennopeutta höyrykartio verhoaa koneen
        Matalalla leijuva helikopteri nostaa pölyä, veden yllä vesisumua
        Liikkuvat ajoneuvot nostavat pölyä perässään
effect-polygon-explosions = Monikulmioräjähdykset
    .facts =
        Suuret räjähdykset tasaisina monikulmioina kuten ensimmäisissä 3D-lentosimulaattoreissa: keltainen ja punainen tuli, harmaa savu
        Volumetristen räjähdysten tai savupilvien sijaan pilvien laadusta riippumatta
effect-night-sky = Yötaivas
    .facts =
        Silloin tällöin tähdenlentoja, horisontin matalat tähdet tuikkivat
        Revontulet Pohjoiskapin yllä
effect-vga = VGA-värit
    .facts = Vuoden 1989 ilme nykyaikaisella varjostuksella: 256 väriä kerrallaan kuten VGA-kortissa, tasaisina portaina pehmeiden liukujen sijaan
effect-scanlines = Raakaviivat
    .facts = CRT-näytön raakaviivat (ei VR:ssä)

## LANGUAGE NAMES

lang-name-en = englanti
lang-name-bg = bulgaria
lang-name-zh-Hans = kiina (yksinkertaistettu)
lang-name-hr = kroatia
lang-name-cs = tšekki
lang-name-da = tanska
lang-name-nl = hollanti
lang-name-et = viro
lang-name-fi = suomi
lang-name-fr = ranska
lang-name-de = saksa
lang-name-el = kreikka
lang-name-hu = unkari
lang-name-id = indonesia
lang-name-ga = iiri
lang-name-it = italia
lang-name-ja = japani
lang-name-ko = korea
lang-name-lv = latvia
lang-name-lt = liettua
lang-name-mt = malta
lang-name-pl = puola
lang-name-pt-BR = portugali (Brasilia)
lang-name-ro = romania
lang-name-ru = venäjä
lang-name-sk = slovakki
lang-name-sl = sloveeni
lang-name-es = espanja
lang-name-sv = ruotsi
lang-name-uk = ukraina

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Selaimen kieli: { $language }. Pelataanko peliä tällä kielellä?
language-offer-yes = Kyllä
language-offer-no = Ei
language-offer-never = Älä kysy uudelleen
detail-benchmark-lowered = Grafiikan yksityiskohtia vähennettiin tämän laitteen kuvataajuuden mukaan. ASETUKSET > GRAFIIKKA voi nostaa niitä taas.
effect-sunbeams = Auringonsäteet
    .facts = Auringonvalon kajot rikkonaisen pilvipeitteen raoista
options-msaa-forced = Pois, kun pikselöinti (retro) on päällä
options-volume-radio = Radio
    .facts = Muut pelaajat puhumassa yhteispelin radiossa, ja puhuttu ATC
options-volume-atc = ATC-ääni
    .facts = Puhutut ATC-kutsut radion äänenvoimakkuuden osana
options-volume-music = Musiikki
    .facts = Päävalikon musiikki
options-radio-ducking = Radion vaimennus
    .facts = Kuinka paljon moottori ja tehosteet hiljenevät, kun radiossa puhuu ääni (ATC, siipimies, muut pelaajat). 0 %: ei lainkaan
options-section-atc = Puhuttu ATC
options-section-radio = Yhteispelin radio
options-push-to-talk = Paina ja puhu
    .facts =
        Pidä puhenäppäintä painettuna (Caps Lock tai PTT:hen liitetty joystick- tai VR-painike) ja kaikki pelaajat kuulevat sinut
        Mikrofoni avautuu ensimmäisellä painalluksella
options-mic-gain = MIKROFONIN VAHVISTUS
    .facts =
        Kuinka kovaa mikrofonisi lähtee
        100 %: sellaisenaan
options-mic-default = Oletus
options-voice-text-only = vain teksti
options-voices-line = Lennonjohtajat: { $controllers }   Lentäjä: { $pilot }
options-voices = ÄÄNET
    .facts =
        Lataa äänet radiokutsuja varten, poista ne
        Valitse lennonjohtajien ja omasi, ja kuuntele ne
options-voices-web = Selaimessa vain teksti
options-radio-english = Radioviestit englanniksi
    .facts = Radiovalikko ja radiokutsut viestipaneelissa englanniksi, kuten äänet ne sanovat
options-tracking-mouse = Hiirellä katselu seurannassa
    .facts =
        Päällä: hiiren oikea painike kääntää ja zoomaa edelleen ohjaamonäkymää
        Pois: kun seurain lähettää, hiiren oikea painike ei tee mitään ohjaamossa
options-tracking-level = Vaakasuora näkymä seurannassa
    .facts =
        Päällä: kun seurain lähettää, ohjaamon etunäkymä katsoo vaakasuoraan horisonttiin
        Pois: etunäkymä pysyy kallistettuna alas mittaritauluun
options-tracking-zoom = Zoomaus nojaamalla
    .facts =
        Päällä: nojaa näyttöä kohti zoomataksesi, taakse laajentaaksesi näkymää (nojaus ei enää liikuta silmää)
        Pois: nojaaminen liikuttaa silmää ohjaamossa
options-tracking-fov-default = Näkökenttä, keskellä
options-tracking-fov-min = Näkökenttä, eteen nojaten
options-tracking-fov-max = Näkökenttä, taakse nojaten
options-atc = Ilmaliikenteen ohjaus
    .facts =
        Tornin, lähestymisen ja GCA:n radiokutsut ystävällisillä lentokentillä
        Lentoonlähtölupa, overhead break ja talkdown matalassa pilvessä tai huonossa näkyvyydessä
        Lentotukialuksen laskeutumisupseeri: ball-kutsu, korjaukset ja wave-off
options-pixel-block = Pikselöinnin lohkon koko
    .facts = Lohkon sivu näytön pikseleinä (2: hieno, 5: karkea)
effect-pixelize = Pikselöinti
    .facts =
        Koko 3D-näkymä (maasto, koneet, rakennukset, ohjaamo) isoina neliöpikseleinä kuin MS-DOS-koneella; valikot ja työkaluvihjeet pysyvät teräväpiirtoisina (ei VR:ssä)
        Liukusäädin asettaa lohkon koon näytön pikseleinä (2: hieno, 5: karkea)
        Reunojen pehmennys on pois päältä, kun se on päällä
        Sen alla olevat neljä kytkintä jättävät HUD:in, ohjaamon, MFD-näytöt, mittarit ja Kneeboardin tai pilvet ja taivaan teräviksi
effect-sharp-hud = Ilman HUD:ia
    .facts =
        Pikselöinti: HUD (ja kypärän näyttö) piirretään teräväksi pikselöidyn kuvan päälle, jotta sen ohuet symbolit pysyvät luettavina
effect-sharp-cockpit = Ilman ohjaamoa (painikkeet, kytkimet...)
    .facts =
        Pikselöinti: ohjaamon paneeli, runko, istuin, painikkeet, kytkimet, ohjaussauva ja kaasuvipu piirretään teräviksi
effect-sharp-gauges = Ilman MFD-näyttöjä, mittareita ja Kneeboardia
    .facts =
        Pikselöinti: MFD-näytöt, tekohorisontti, mittarit, merkkivalot, lukemat, tekstit ja Kneeboard piirretään teräviksi
effect-sharp-sky = Ilman pilviä ja taivasta
    .facts =
        Pikselöinti: Pilvet ja taivas pysyvät sileinä
options-needs-pixelize = Vaatii pikselöinnin
options-needs-cockpit-lighting = Vaatii varjot tai pistevalot
options-needs-shadows = Vaatii varjot
