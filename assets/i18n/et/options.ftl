# SEADETE aken (src/options.rs) ja selle lehed lennusisese menüüs.

options-title = SEADED
options-tab-game = MÄNG
options-tab-graphics = GRAAFIKA
options-tab-sound = HELI
options-tab-controls = JUHTIMINE
options-footer = Salvestatakse järgmisteks lendudeks; realismilülitid valitakse iga mänguga

## MÄNG

options-section-language = Keel
options-section-classic-modern = Klassikaline / kaasaegne
options-hud = HUD
    .facts =
        Kaasaegne: kõrglahutusega F-16 stiilis roheline HUD režiimidega NAV, AA ja AG
        Klassikaline: DOS-ajastu HUD
options-avionics = Avioonika
    .facts =
        Kaasaegne: F-16 stiilis MFD formaadid kummalgi MFD-l (olukorra ekraan, HARM, targeting pod, kaart, stores) liigutatava kursoriga
        Klassikaline: kaart ja TAC vasakul, kaamera, WAY, WPN ja ORD paremal
options-flight-model = Lennumudel
    .facts =
        Kaasaegne: aerodünaamiline lennumudel fly-by-wire'iga: stick määrab tõusu- ja rullikiiruse; lahti lastuna jääb nina paigale ja lennutrajektoor säilib
        Klassikaline: DOS-ajastu lennumudel
options-section-flying = Lendamine
options-auto-trim = Auto trim
    .facts =
        Kui stick on lahti, hoiab trim lennuasendit seal, kus selle jätsid
        Kopterid: nina ei tõuse enam kiirusega; jetid: trimmib kahjustatud juhtpinnad välja
        Käsitsi trim: Alt + nooleklahvid, Alt + Home tsentreerib
options-keep-time-accel = Hoia aja kiirendus alles
    .facts =
        Kiirendus ei katke enam, kui sind avastatakse, laskes relva või alla tulistatakse
        Seda muudavad ainult nupp TIME ning { KEY("TimeAccel") } / { KEY("TimeNormal") }
options-tooltips = Cockpiti tooltips
    .facts = Mis on cockpiti juhtelement või ekraan, hiire all või VR-i sõrmeotsas
options-kill-cam = Tabamuskaamera
    .facts = Mõni sekund sellest, mille su relv hävitas (mitte madalal, rakett sinu poole ega VR-is)
options-hit-feedback = Tabamuse tagasiside
    .facts = Kui su relv midagi hävitab: kinnitav helin, hävitatute nimekiri ja tõuge juhtkangis, VR-kontrollerites või mängupuldis
options-player-labels = Mängijate nimed
    .facts = Mitmikmäng: teiste pilootide nimed nende lennukite kohal, mis tahes kauguselt
options-unit-icons = Üksuste ikoonid
    .facts = Märgid nähtavate lennukite, sõidukite ja laevade kohal: mis see on, tüüp, kaugus (km), sinised omad, punased vaenlase omad. Nimede suurus määrab ka nende suuruse
options-label-size =
    .facts =
        Mängijate nimede suurus
        50%: vaikimisi
options-seat-height = Istme kõrgus
    .facts =
        Kui kõrgel sa kokpitis istud, ekraanil ja VR-is
        0 cm: lennuki tavaline silmade kõrgus
options-section-vr-size = VR-cockpiti suurus
options-vr-size =
    .facts =
        Cockpiti (ja maailma) suurus peakomplektis
        100%: elusuurus
options-section-updates = Uuendused
options-update-check = Otsi uusi versioone
    .facts =
        Küsib igal käivitusel saidilt stealth-mission.com, kas on uuem versioon
        Peamenüü näitab seda. Midagi ei laadita alla
options-section-gif = GIF-salvestus
options-gif-size = SUURUS
options-gif-rate = KAADRID
options-gif-scale-100 =
    .facts = Akna täislahutus: suured failid
options-gif-scale-25 =
    .facts = Väikesed failid
options-gif-rate-50 =
    .facts = Ainult siis, kui mäng jookseb 100 fps või rohkem (salvestatakse iga teine kaader)
options-gif-hint = F12 (kui pole ümber määratud) alustab ja lõpetab; salvestatakse kausta Pildid

## GRAAFIKA

options-section-rendering = Renderdus
options-shaders = Shaders
    .facts =
        Kaasaegne: õrn suunatud varjutus, sujuv kauguse uduhõõre
        Klassikaline: lame varjutus
options-shadows = Varjud
    .facts =
        Kaasaegne: päikesevarjud cockpitis ja maailmas (koormab GPU-d)
        Klassikaline: varje pole
options-point-lights = Punktvalgustid
    .facts =
        Kaasaegne: cockpiti ja ekraanide valgustus; plahvatused, suitsusabad ja rajatuled valgustavad stseeni
        Klassikaline: ainult päikese- ja taevavalgus
options-time-of-day = Kellaaeg
    .facts =
        Kaasaegne: päike ja kuu liiguvad missiooni kellaga, taevas tumeneb ja heleneb päikesega; öösel tähed ja kuufaas
        Kaasaegne: kuuvalgus määrab, kui kaugele vaenlase piloodid sind öösel näevad (2 km kuuta ööl, 4 km täiskuu all)
        Klassikaline: aeglane värvide muutus ja fikseeritud päike
options-msaa = Anti-aliasing (MSAA)
    .facts =
        Siledad servad: 4x MSAA, VR-is 2x (koormab GPU-d)
        Väljas: teravad piksliservad
options-section-display = Kuva
options-fullscreen = Täisekraan
    .facts = Aken täidab ekraani (ka Alt Enter või F11)
options-window-size = Akna suurus
    .facts =
        Akna suurus pikslites väljaspool täisekraani, jääb järgmiseks käivituseks meelde. Loendis on suurused, mis sellele ekraanile mahuvad
        Maksimum: kogu töölaud, tegumiriba katmata
options-window-size-maximum = Maksimum
options-window-size-forced = Väljas, kuni täisekraan on sees
options-vsync = Vertikaalne sünkroonimine
    .facts = Kaadrid ootavad ekraani värskendust: rebenemiseta. Väljas: nii palju kaadreid, kui arvuti joonistab
options-fps-cap = Kaadrisageduse piir
    .facts = Kõige rohkem nii palju kaadreid sekundis: vähem voolu, soojust ja ventilaatorimüra (sülearvutid)
options-fps-cap-off = Väljas
options-fps-cap-vr = VR-is määrab kaadrisageduse peakomplekt
options-ui-scale = Menüü suurus
    .facts = Menüüde ja akende suurus, kuivõrd ekraanile mahub. 100%: nende enda suurus
options-preset = Eelseadistus
options-preset-low = Madal
    .facts = Klassikaline varjutus, lihtsad pilved, kulukate efektideta: aeglastele arvutitele
options-preset-medium = Keskmine
    .facts = Moodne varjutus, keskmised pilved, ilma silumise, udu ja pilvevarjudeta
options-preset-high = Kõrge
    .facts = Uue mängija seaded: moodne varjutus, silumine, efektid sees
options-preset-ultra = Ultra
    .facts = Kõik sees: varjud, punkttuled, parimad pilved ja kõik efektid, 15 km maastikku
options-preset-custom = (enda oma)
options-detect = TUVASTA
    .facts = Mõõdab arvuti kaadrisagedust alates Kõrgest ja vähendab detaili, kuni menüü jookseb sujuvalt (paar sekundit)
options-reset = LÄHTESTA VAHEKAART
    .facts = Selle vahekaardi seaded vaikeväärtustele (küsib enne)
options-reset-confirm = LÄHTESTADA { $tab }?
    .text = Need seaded lähevad tagasi uue mängija omadele. Keel, hääled ja klahvid jäävad.
options-auto-detail = Automaatne maastiku detailsus (VR)
    .facts =
        Peakomplektis kahaneb linnade, metsade ja põldude kuvamiskaugus, kui kaadrid hilinevad, ja kasvab tagasi, kui aega jätkub
        Graafikaseaded jäävad valituks
options-sun-moon = Päike ja kuu
    .facts =
        Päike taevas päeval, kuu ja tähed öösel
        Kuu näitab missiooni faasi
options-scenery-distance = Maastiku kuvamiskaugus
    .facts = Kauged asulad: 7–30 km; põllud: 24–30 km. Puude kaugused ei muutu. VR-i automaatne detailsus võib maastiku kaugusi vähendada.
options-city-light-distance = Linnatulede kuvamiskaugus
    .facts = Tänavalambid, aknad ja hoonete hoiatustuled, sõltumata maastiku kuvamiskaugusest. Ilm võib nähtavust piirata.
options-render-scale = Renderdamise skaala
    .facts = Joonistab 3D-vaate madalama eraldusvõimega ja venitab selle aknale: kiirem nõrkadel graafikakaartidel ja kõrge eraldusvõimega ekraanidel, veidi hägusam. Menüüd jäävad teravaks. Mitte VR-is.
options-render-scale-forced = Täielik eraldusvõime, kuni Pixelize (Retro) on sees
options-cloud-quality = Pilved
cloud-quality-auto = Auto
    .facts = Madal VR-is, kõrge ekraanil; määrab ka plahvatuste detailsuse
cloud-quality-billboard = Plakatid
    .facts = Silma poole pööratud lamedad pilvetupsud mahuliste pilvede asemel (kiireim)
cloud-quality-polygon = Hulknurgad
    .facts = Ühtlaselt varjutatud hulknurgad, ka lauspilvisus, kiudpilvedeta: nagu vanades DOS-i lennusimulaatorites
cloud-quality-low = Madal
    .facts = Jämedad pilved kolmandiku eraldusvõimega (kiireim)
cloud-quality-medium = Keskmine
    .facts = Pool eraldusvõimest, peenemad detailid
cloud-quality-high = Kõrge
    .facts = Täielik eraldusvõime, peenimad detailid ja omavari (kulutab GPU aega)
cloud-quality-ultra = Ultra
    .facts = Pilvekiht, rünkpilved ja äikesepilved läbilennatavate ruumaladena (kulutab kõige rohkem GPU aega)

## HELI

options-section-volume = Helitugevus
options-volume-master = Üldine
    .facts = Kõik helid
options-volume-engine = Mootor
    .facts = Sinu mootor või rootor ja sinu ümber kuuldavad lennukid
options-volume-effects = Efektid
    .facts = Relvad, plahvatused, telik, raadio ja ülejäänu
options-volume-warnings = Hoiatused
    .facts = Kukkumishoiatus, radari ja raketi hoiatused, tulesireen, Sidewinderi toonid
options-volume-rwr = RWR
    .facts = Radarihoiatuse toonid, osana hoiatuste helitugevusest
options-section-rwr-tones = Radarihoiatuse toonid
rwr-tones-all = KÕIK
    .facts = Sind valgustav radar, iga sind avastav pühkimine, rakettide stardid
rwr-tones-detect = AINULT AVASTAMINE
    .facts =
        Üks toon, kui radar sind avastab (uuesti, kui radarid on sind mõneks ajaks kaotanud)
        Ja rakettide stardid
rwr-tones-launch = AINULT STARDID
    .facts = Ainult sinu pihta lastud raketid
rwr-tones-off = VÄLJAS
    .facts = Radarihoiatuse toone pole (tuled ja ekraanid hoiatavad endiselt)
options-section-cockpit = Cockpit
options-low-pass = Mootori madalpääs
    .facts =
        Lennuki sees kõlab mootor summutatult (kupu ja kiiver võtavad kõrged toonid ära)
        Väljas: sama mis väljas

## JUHTIMINE

options-section-bindings = Sidumised
options-keys-joystick = KLAHVID JA JOYSTICK
    .facts =
        Kaardi klahvid, joystick'i ja HOTAS-i teljed ja nupud
        Salvestatakse järgmisteks lendudeks
options-mfd-panels = MFD PANEELID
    .facts =
        Sinu oma MFD-d: kokpiti ekraane näitavad monitorid ja nende nupud
options-section-mouse-flight = Hiirega lendamine
mouse-flight-relative = Suhteline
    .facts = Hiir liigutab ekraanil juhtpunkti: keskel lendate otse, kaugemal pöörate kiiremini
mouse-flight-absolute = Absoluutne
    .facts = Lennuk kaldub ja muudab ninaasendit, kuni hiir liigub, ja peatub koos sellega
options-section-head-tracking = Pea/silmade jälgimine
options-head-tracking = Pea/silmade jälgimine
    .facts =
        Sinu pea pöörab ja liigutab vaadet cockpitis (töölaual; VR-is teeb seda peakomplekt)
        Jälgimisprogramm (OpenTrack...): FreeTracki väljund või UDP aadressile 127.0.0.1 port 4242
        Home: praegune pea asend saab keskpunktiks
options-tracking = Jälgimine ({ $source })
options-no-tracker = Jälgijat ei kuule: käivita jälgimisprogramm

## EFFECTS

options-section-effects = Efektid
options-section-retro = Retro
effect-shake = Kaamera värin
    .facts =
        Vaade väriseb kahuri, lähedaste plahvatuste, kaotatud tõstejõu, maandumiste ja raja tõttu
        VR: kabiin vibreerib, pea püsib paigal
effect-flashes = Lahingusähvatused
    .facts = Õhutõrjelaengute plahvatused, plahvatused ja rakettide start valgustavad hetkeks pilvi, maad ja kabiini
effect-barrage = Öine tõkkekuri
    .facts =
        Tavasõda öösel: linnade kahurid tulistavad pimesi jälgkuule taevasse, prožektorid pühivad nende kohal
        Vaenlase droonid linna kohal jäävad selle prožektoritesse ja tõmbavad selle kahurite tule ligi
        Ainult välimuse pärast: tõke ei taba midagi
effect-cockpit-night = Kabiini öövalgustus
    .facts =
        Hämar punane valgus kabiinis pärast pimenemist (sinakasroheline prillide all)
        Master caution pulseerib merevaigukarva paneeli kohal, kuni hoiatus on aktiivne
effect-cockpit-sky = Taevavalgus kokpitis
    .facts =
        Taevas valgustab kokpitti ülevalt ja maapind altpoolt, mitte ühtlaselt
        Pööramine ja kallutamine muudavad, millised pinnad valgust püüavad
effect-cockpit-occlusion = Ümbritseva valguse varjestus kokpitis
    .facts =
        Varjutab kokpitti seal, kus selle enda osad taevast varjavad: jalaruum, päikesevarju all
        Arvutatakse kokpiti laadimisel
effect-screen-glare = Päikesevalgus ekraanidel
    .facts =
        Päike ja taevas peegelduvad ekraanide klaasis ja pleegitavad pildi
        Varjus, päikesevarju all, jäävad need selgeks
effect-dial-glass = Mõõteriistade klaas
    .facts =
        Päike helgib ja taevas peegeldub mõõteriistade kaaneklaasis
        Mitte päikesevarju all varjus
effect-nvg = Öönägemisprillid
    .facts =
        Eredad tuled paisuvad halodeks, pilt on pimedas teralisem
        Töölaud: prillide ümar vaateväli
effect-snow = Lumi
    .facts = Külmumispiirist kõrgemal toovad tormid vihma asemel lund: madalal põhjapoolsel talvel, kõrgel suvel
effect-mist = Maaudu
    .facts =
        Kaasaegsed shaderid: udu katab madalat maad ja merd koidikul, hämaruses ja öösel
        Õhuke kõrbetes, tormis puudub
effect-cloud-shadows = Pilvevarjud
    .facts = Kaasaegsed shaderid: pilvede varjud all olevale maale
effect-ground-detail = Maapinna detailid
    .facts =
        Kaasaegsed varjutajad: tasane maa näitab lähedalt oma pinda
        Viljaread põldudel, puhmad rohus, betooni ja asfaldi tekstuur
effect-city-lights = Linnatuled
    .facts =
        Kaasaegsed varjutid: linnad säravad öösel pehmete tuledega, kõige tihedamalt keskustes
        Kõrghoonetel paistavad valgustatud aknad
effect-world-light = Maailma valgustus
    .facts =
        Kaasaegsed varjutid: päike valgustab maailma oma värviga, taevas ja maapind täidavad varjud
        Lennukite värv läigib ja peegeldab taevast, vine helendab päikese suunas
effect-glass = Peegeldused klaasis
    .facts =
        Kaasaegsed varjutajad: klaas peegeldab taevast
        Kabiinikuplid, aknad ja klaastornid püüavad päikese ja kuu sära
effect-water = Peegeldused vees
    .facts =
        Kaasaegsed varjutajad: meri ja järved peegeldavad lainetes taevast
        Päikese- ja kuuvalgus sädeleb veel
        Vaikses vees peegelduvad madala nurga all vaadates ka laevad, rannik ja lennukid (arvuti)
effect-ocean-waves = Simuleeritud ookean
    .facts =
        Veepeegeldustega: avamere lained simuleeritud tuule spektrist
        Tõeline ummiklaine lennuki ümber, laevad ja lennukikandjad õõtsuvad sellel
        Väljas: kergem virvendav meri Steam Frame'i ja telefonide jaoks
effect-vapour = Aur ja rootori allavool
    .facts =
        Järskudel manöövritel auruvööd tiivaotstest
        Helikiiruse lähedal ümbritseb lennukit aurukoonus
        Madalal hõljuv helikopter tõstab tolmu, vee kohal pritsmeid
        Liikuvad masinad tõstavad enda taha tolmu
effect-polygon-explosions = Hulknurksed plahvatused
    .facts =
        Suured plahvatused lamedatest hulknurkadest nagu esimestes 3D-lennusimulaatorites: kollane ja punane tuli, hall suits
        Ruumiliste plahvatuste või suitsupilvekeste asemel, sõltumata pilvede kvaliteedist
effect-night-sky = Öötaevas
    .facts =
        Aeg-ajalt langevad tähed, horisondi kohal madalad tähed vilguvad
        Virmalised Nordkapi kohal
effect-vga = VGA värvid
    .facts = 1989. aasta ilme kaasaegse varjutusega: korraga 256 värvi nagu VGA-kaardil, sujuvate üleminekute asemel ühtlased astmed
effect-scanlines = Skaneerimisjooned
    .facts = CRT-monitori skaneerimisjooned (mitte VR-is)

## LANGUAGE NAMES

lang-name-en = inglise
lang-name-bg = bulgaaria
lang-name-zh-Hans = hiina (lihtsustatud)
lang-name-hr = horvaadi
lang-name-cs = tšehhi
lang-name-da = taani
lang-name-nl = hollandi
lang-name-et = eesti
lang-name-fi = soome
lang-name-fr = prantsuse
lang-name-de = saksa
lang-name-el = kreeka
lang-name-hu = ungari
lang-name-id = indoneesia
lang-name-ga = iiri
lang-name-it = itaalia
lang-name-ja = jaapani
lang-name-ko = korea
lang-name-lv = läti
lang-name-lt = leedu
lang-name-mt = malta
lang-name-pl = poola
lang-name-pt-BR = portugali (Brasiilia)
lang-name-ro = rumeenia
lang-name-ru = vene
lang-name-sk = slovaki
lang-name-sl = sloveeni
lang-name-es = hispaania
lang-name-sv = rootsi
lang-name-uk = ukraina

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Brauseri keel: { $language }. Kas mängida selles keeles?
language-offer-yes = Jah
language-offer-no = Ei
language-offer-never = Ära küsi enam
detail-benchmark-lowered = Graafika detailsust vähendati selle seadme kaadrisageduse järgi. SEADED > GRAAFIKA kaudu saab seda uuesti tõsta.
effect-sunbeams = Päikesekiired
    .facts = Päikesevalguse kiired rebenenud pilvkatte pragudest
options-msaa-forced = Väljas, kuni pikseldamine (retro) on sees
options-volume-radio = Raadio
    .facts = Teised koop-raadios rääkivad mängijad ja kõneldud ATC
options-volume-atc = ATC hääl
    .facts = Kõneldud ATC kutsed, raadio helitugevuse osana
options-volume-music = Muusika
    .facts = Peamenüü muusika
options-radio-ducking = Raadio summutus
    .facts = Kui palju mootor ja efektid vaiksemaks jäävad, kui raadios räägib hääl (ATC, paariline, teised mängijad). 0%: üldse mitte
options-section-atc = Kõneldud ATC
options-section-radio = Koop-raadio
options-push-to-talk = Vajuta ja räägi
    .facts =
        Hoia all rääkimisklahvi (Caps Lock või PTT-le määratud joysticki või VR-i nupp) ja kõik mängijad kuulevad sind
        Mikrofon avaneb esimesel vajutusel
options-mic-gain = MIKROFONI VÕIMENDUS
    .facts =
        Kui valjult su mikrofon väljub
        100%: nagu on
options-mic-default = Vaikimisi
options-voice-text-only = ainult tekst
options-voices-line = Juhid: { $controllers }   Piloot: { $pilot }
options-voices = HÄÄLED
    .facts =
        Laadi alla hääled raadiokutsete jaoks, kustuta need
        Vali juhtide ja enda hääl ning kuula neid
options-voices-web = Brauseris ainult tekst
options-radio-english = Raadioteated inglise keeles
    .facts = Raadiomenüü ja raadiokõned teadete paneelil inglise keeles, nagu hääled neid ütlevad
options-tracking-mouse = Hiirega vaatamine jälgimisel
    .facts =
        Sees: parem hiirenupp pöörab ja suumib endiselt kabiinivaadet
        Väljas: kuni jälgija saadab, ei tee parem hiirenupp kabiinis midagi
options-tracking-level = Horisontaalne vaade jälgimisel
    .facts =
        Sees: kuni jälgija saadab, vaatab kabiini eesvaade horisondiga tasa
        Väljas: eesvaade jääb armatuurlaua poole alla kallutatuks
options-tracking-zoom = Suum kallutades
    .facts =
        Sees: kaldu ekraani poole suurendamiseks, tagasi laiemaks vaateks (kallutus ei liiguta enam silma)
        Väljas: kallutamine liigutab silma kokpitis
options-tracking-fov-default = Vaateväli, keskel
options-tracking-fov-min = Vaateväli, ettepoole kallutatult
options-tracking-fov-max = Vaateväli, taha kallutatult
options-atc = Lennuliikluse juhtimine
    .facts =
        Torni, lähenemise ja GCA raadiokutsed sõbralikel lennuväljadel
        Stardiluba, overhead break ja talkdown madala pilvisuse või halva nähtavuse korral
        Lennukikandja maandumisohvitser: ball-kutse, parandused ja wave-off
options-pixel-block = Pikseldamise ploki suurus
    .facts = Ploki külg ekraanipikslites (2: peen, 5: jäme)
effect-pixelize = Pikseldamine
    .facts =
        Kogu 3D-vaade (maastik, lennukid, hooned, kabiin) suurte ruudukujuliste pikslitena nagu MS-DOS-arvutis; menüüd ja kohtspikrid jäävad teravaks (mitte VR-is)
        Liugur määrab ploki suuruse ekraanipikslites (2: peen, 5: jäme)
        Ääntesilumine on väljas, kuni see on sees
        Selle all olevad neli lülitit jätavad HUD-i, kokpiti, MFD-d, mõõteriistad ja Kneeboardi või pilved ja taeva teravaks
effect-sharp-hud = Ilma HUD-ita
    .facts =
        Pikseldamine: HUD (ja kiivrikuvar) joonistatakse teravana pikseldatud pildi peale, et selle peenikesed sümbolid püsiksid loetavad
effect-sharp-cockpit = Ilma kokpitita (nupud, lülitid...)
    .facts =
        Pikseldamine: kokpiti paneel, raam, iste, nupud, lülitid, juhtkang ja gaasihoob joonistatakse teravana
effect-sharp-gauges = Ilma MFD-de, mõõteriistade ja Kneeboardita
    .facts =
        Pikseldamine: MFD-d, tehishorisont, mõõteriistad, märgutuled, näidud, sildid ja Kneeboard joonistatakse teravana
effect-sharp-sky = Ilma pilvede ja taevata
    .facts =
        Pikseldamine: pilved ja taevas jäävad sujuvaks
options-needs-pixelize = Vajab pikseldamist
options-needs-cockpit-lighting = Vajab varje või punktvalgusteid
options-needs-shadows = Vajab varje
