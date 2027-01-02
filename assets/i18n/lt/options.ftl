# NUSTATYMŲ langas (src/options.rs) ir jo puslapiai meniu skrydžio metu.

options-title = NUSTATYMAI
options-tab-game = ŽAIDIMAS
options-tab-graphics = GRAFIKA
options-tab-sound = GARSAS
options-tab-controls = VALDYMAS
options-footer = Išsaugoma kitiems skrydžiams; realizmo jungikliai pasirenkami kiekvienam žaidimui

## ŽAIDIMAS

options-section-language = Kalba
options-section-classic-modern = Klasikinis / moderni
options-hud = HUD
    .facts =
        Moderni: didelės raiškos F-16 stiliaus žalias HUD su NAV, AA ir AG režimais
        Klasikinė: DOS eros HUD
options-avionics = Avionika
    .facts =
        Moderni: F-16 stiliaus MFD formatai bet kuriame MFD (situacijos ekranas, HARM, žymėjimo konteineris, žemėlapis, krovinys) su slenkamu žymekliu
        Klasikinė: žemėlapis ir TAC kairėje, kamera, WAY, WPN ir ORD dešinėje
options-flight-model = Skrydžio modelis
    .facts =
        Moderni: aerodinaminis skrydžio modelis su fly-by-wire: stick nurodo posvyrio ir polėkio greitį; paleidus nosis lieka vietoje ir išlaikoma skrydžio trajektorija
        Klasikinė: DOS eros skrydžio modelis
options-section-flying = Skrydis
options-auto-trim = Autom. trim
    .facts =
        Paleidus stick, trim išlaiko padėtį, kurioje ją palikote
        Sraigtasparniai: nosis nebekyla didėjant greičiui; reaktyviniai: kompensuoja pažeistus valdymo paviršius
        Rankinis trim: Alt + rodyklių klavišai, Alt + Home centruoja
options-keep-time-accel = Išlaikyti laiko spartinimą
    .facts =
        Spartinimas nebeišsijungia, kai jus aptinka, paleidžiate ginklą ar numuša
        Jį keičia tik mygtukas TIME ir { KEY("TimeAccel") } / { KEY("TimeNormal") }
options-tooltips = Kabinos paaiškinimai
    .facts = Kas yra kabinos valdiklis ar ekranas, po pele arba VR piršto galiuku
options-kill-cam = Pataikymo kamera
    .facts = Kelios sekundės to, ką sunaikino jūsų ginklas (ne žemai, ne kai skrenda raketa į jus ir ne VR)
options-hit-feedback = Pataikymo grįžtamasis ryšys
    .facts = Kai tavo ginklas ką nors sunaikina: patvirtinimo signalas, sunaikintų taikinių sąrašas ir vairalazdės, VR valdiklių ar žaidimų pulto stumtelėjimas
options-player-labels = Žaidėjų vardai
    .facts = Daugelio žaidėjų režimas: kitų pilotų vardai virš jų lėktuvų, bet kokiu atstumu
options-unit-icons = Vienetų piktogramos
    .facts = Ženklai virš matomų orlaivių, mašinų ir laivų: kas tai, tipas, atstumas (km), mėlyni mūsų, raudoni priešo. Vardų dydis nustato ir jų dydį
options-label-size =
    .facts =
        Žaidėjų vardų dydis
        50 %: numatytasis
options-seat-height = Sėdynės aukštis
    .facts =
        Kaip aukštai sėdite kabinoje, ekrane ir VR
        0 cm: įprastas orlaivio akių aukštis
options-section-vr-size = VR kabinos dydis
options-vr-size =
    .facts =
        Kabinos (ir pasaulio) dydis ausinėje
        100 %: natūralus dydis
options-section-updates = Naujiniai
options-update-check = Tikrinti, ar yra naujų versijų
    .facts =
        Kiekvieną kartą paleidus klausia stealth-mission.com, ar yra naujesnė versija
        Pagrindinis meniu ją parodo. Niekas neatsiunčiama
options-section-gif = GIF įrašymas
options-gif-size = DYDIS
options-gif-rate = KADRAI
options-gif-scale-100 =
    .facts = Visa lango raiška: dideli failai
options-gif-scale-25 =
    .facts = Maži failai
options-gif-rate-50 =
    .facts = Tik kai žaidimas veikia 100 fps ar daugiau (įrašomas kas antras kadras)
options-gif-hint = F12 (jei nepriskirta kitaip) pradeda ir sustabdo; įrašoma į aplanką Paveikslėliai

## GRAFIKA

options-section-rendering = Vaizdavimas
options-shaders = Šeideriai
    .facts =
        Moderni: subtilus kryptinis šešėliavimas, švelnus atstumo rūkas
        Klasikinė: plokščias šešėliavimas
options-shadows = Šešėliai
    .facts =
        Moderni: saulės šešėliai kabinoje ir pasaulyje (naudoja GPU laiką)
        Klasikinė: be šešėlių
options-point-lights = Taškiniai šviestuvai
    .facts =
        Moderni: kabinos ir ekranų apšvietimas; sprogimai, dūmų kamienai ir pakilimo tako žibintai apšviečia sceną
        Klasikinė: tik saulės ir dangaus šviesa
options-time-of-day = Paros laikas
    .facts =
        Moderni: saulė ir Mėnulis juda su misijos laikrodžiu, dangus tamsėja ir šviesėja su saule; naktį žvaigždės ir Mėnulio fazė
        Moderni: mėnesiena nustato, iš kokio atstumo priešo lakūnai jus mato naktį (2 km bemėnulę naktį, 4 km per pilnatį)
        Klasikinė: lėtas spalvų kitimas ir nejudanti saulė
options-msaa = Glotninimas (MSAA)
    .facts =
        Glotnūs kraštai: 4x MSAA, 2x VR (naudoja GPU laiką)
        Išjungta: aštrūs pikselių kraštai
options-section-display = Ekranas
options-fullscreen = Visas ekranas
    .facts = Langas užpildo ekraną (taip pat Alt Enter arba F11)
options-window-size = Lango dydis
    .facts =
        Lango dydis pikseliais ne viso ekrano režimu, išsaugomas kitam paleidimui. Sąraše yra dydžiai, telpantys šiame ekrane
        Maksimumas: visas darbalaukis, neuždengiant užduočių juostos
options-window-size-maximum = Maksimumas
options-window-size-forced = Išjungta, kol visas ekranas įjungtas
options-vsync = Vertikalioji sinchronizacija
    .facts = Kadrai laukia ekrano atnaujinimo: be plyšimų. Išjungta: tiek kadrų, kiek kompiuteris nupiešia
options-fps-cap = Kadrų dažnio riba
    .facts = Daugiausia kadrų per sekundę: mažiau energijos, šilumos ir triukšmo (nešiojamieji)
options-fps-cap-off = Išjungta
options-fps-cap-vr = VR režime kadrų dažnį nustato šalmas
options-ui-scale = Meniu dydis
    .facts = Meniu ir langų dydis, kiek leidžia ekranas. 100 %: jų pačių dydis
options-preset = Šablonas
options-preset-low = Žemas
    .facts = Klasikinis šešėliavimas, paprasti debesys, be brangių efektų: lėtiems kompiuteriams
options-preset-medium = Vidutinis
    .facts = Modernus šešėliavimas, vidutiniai debesys, be glotninimo, rūko ir debesų šešėlių
options-preset-high = Aukštas
    .facts = Naujo žaidėjo nustatymai: modernus šešėliavimas, glotninimas, efektai įjungti
options-preset-ultra = Ultra
    .facts = Viskas įjungta: šešėliai, taškiniai šviesos šaltiniai, geriausi debesys ir visi efektai, 15 km kraštovaizdžio
options-preset-custom = (savo)
options-detect = APTIKTI
    .facts = Išmatuoja kompiuterio kadrų dažnį nuo Aukšto ir mažina detalumą, kol meniu veikia sklandžiai (kelios sekundės)
options-reset = ATKURTI SKIRTUKĄ
    .facts = Šio skirtuko nustatymai grąžinami į numatytuosius (pirmiausia paklausia)
options-reset-confirm = ATKURTI { $tab }?
    .text = Šie nustatymai grįžta į naujo žaidėjo. Kalba, balsai ir klavišai lieka.
options-auto-detail = Automatinis aplinkos detalumas (VR)
    .facts =
        Ausinėje miestų, miškų ir laukų matomumo atstumas mažėja, kai kadrai vėluoja, ir didėja, kai yra laiko atsargos
        Grafikos nustatymai lieka tokie, kokius pasirinkote
options-sun-moon = Saulė ir Mėnulis
    .facts =
        Saulė danguje dieną, Mėnulis ir žvaigždės naktį
        Mėnulis rodo misijos fazę
options-scenery-distance = Kraštovaizdžio nuotolis
    .facts = Tolimos gyvenvietės: 7–30 km; laukai: 24–30 km. Medžių nuotoliai nesikeičia. Automatinis VR detalumas gali sumažinti kraštovaizdžio nuotolius.
options-city-light-distance = Miesto šviesų nuotolis
    .facts = Gatvių žibintai, langai ir pastatų įspėjamosios šviesos, nepriklausomai nuo kraštovaizdžio nuotolio. Oras gali riboti matomumą.
options-render-scale = Atvaizdavimo mastelis
    .facts = Piešia 3D vaizdą mažesne raiška ir ištempia jį iki lango: greičiau silpnose vaizdo plokštėse ir didelės raiškos ekranuose, šiek tiek neryškiau. Meniu lieka ryškūs. Ne VR.
options-render-scale-forced = Visa raiška, kol įjungtas Pixelize (Retro)
options-cloud-quality = Debesys
cloud-quality-auto = Auto
    .facts = Žema VR, aukšta ekrane; nustato ir sprogimų detalumą
cloud-quality-billboard = Plokšti
    .facts = Į akį atsukti plokšti debesų kamuoliai vietoj tūrinių debesų (greičiausia)
cloud-quality-polygon = Daugiakampiai
    .facts = Vienodai nuspalvinti daugiakampiai, ir ištisinis debesuotumas, be plunksninių debesų: kaip senuose DOS skrydžių simuliatoriuose
cloud-quality-low = Žema
    .facts = Šiurkštūs debesys trečdaliu raiškos (greičiausia)
cloud-quality-medium = Vidutinė
    .facts = Pusė raiškos, smulkesnės detalės
cloud-quality-high = Aukšta
    .facts = Visa raiška, smulkiausios detalės ir savas šešėlis (naudoja GPU laiką)
cloud-quality-ultra = Ultra
    .facts = Debesų sluoksnis, kamuoliniai ir perkūnijos debesys kaip praskrendami tūriai (brangiausia GPU)

## GARSAS

options-section-volume = Garsas
options-volume-master = Bendras
    .facts = Visi garsai
options-volume-engine = Variklis
    .facts = Jūsų variklis ar rotorius ir aplink girdimi orlaiviai
options-volume-effects = Efektai
    .facts = Ginklai, sprogimai, važiuoklė, radijas ir kita
options-volume-warnings = Įspėjimai
    .facts = Praradimo signalas, radaro ir raketų įspėjimai, gaisro sirena, Sidewinder tonai
options-volume-rwr = RWR
    .facts = Radaro įspėjimo tonai, kaip įspėjimų garsumo dalis
options-section-rwr-tones = Radaro įspėjimo tonai
rwr-tones-all = VISI
    .facts = Jus apšviečiantis radaras, kiekvienas jus aptinkantis apžvalgos ciklas, raketų paleidimai
rwr-tones-detect = TIK APTIKIMAS
    .facts =
        Vienas tonas, kai radaras jus aptinka (vėl, kai radarai jus kuriam laikui paleidžia)
        Ir raketų paleidimai
rwr-tones-launch = TIK PALEIDIMAI
    .facts = Tik į jus paleistos raketos
rwr-tones-off = IŠJ
    .facts = Jokių radaro įspėjimo tonų (lemputės ir ekranai vis tiek įspėja)
options-section-cockpit = Kabina
options-low-pass = Variklio žemų dažnių filtras
    .facts =
        Orlaivio viduje variklis skamba duslinamai (gaubtas ir šalmas pašalina aukštus dažnius)
        Išjungta: kaip lauke

## VALDYMAS

options-section-bindings = Priskyrimai
options-keys-joystick = KLAVIŠAI IR JOYSTICK
    .facts =
        Žemėlapio klavišai, joystick ir HOTAS ašys bei mygtukai
        Išsaugoma kitiems skrydžiams
options-mfd-panels = MFD PANELĖS
    .facts =
        Jūsų pačių MFD: monitoriai su kabinos ekranais ir jų mygtukai
options-section-mouse-flight = Skrydis pele
mouse-flight-relative = Santykinis
    .facts = Pelė judina valdymo tašką ekrane: viduryje skrendate tiesiai, toliau sukate greičiau
mouse-flight-absolute = Absoliutus
    .facts = Lėktuvas krypsta ir kelia ar leidžia nosį, kol pelė juda, ir sustoja kartu su ja
options-section-head-tracking = Galvos / akių sekimas
options-head-tracking = Galvos / akių sekimas
    .facts =
        Jūsų galva sukioja ir juda vaizdą kabinoje (kompiuteryje; VR tai daro ausinė)
        Sekimo programa (OpenTrack...): FreeTrack išvestis arba UDP į 127.0.0.1 prievadą 4242
        Home: dabartinė galvos padėtis tampa centru
options-tracking = Sekimas ({ $source })
options-no-tracker = Sekiklis negirdimas: paleiskite sekimo programą

## EFFECTS

options-section-effects = Efektai
options-section-retro = Retro
effect-shake = Kameros drebėjimas
    .facts =
        Vaizdas dreba nuo patrankos, netoli esančių sprogimų, srauto nutrūkimo, nusileidimų ir tako
        VR: kabina vibruoja, galva lieka nejudri
effect-flashes = Mūšio blyksniai
    .facts = Zenitinių sviedinių sprogimai, sprogimai ir raketų paleidimai akimirkai apšviečia debesis, žemę ir kabiną
effect-barrage = Naktinė užtvarinė ugnis
    .facts =
        Įprastinis karas naktį: miestų patrankos aklai šaudo sekamaisiais sviediniais į dangų, prožektoriai juos šluoja
        Priešo dronus virš miesto sučiumpa jo prožektoriai, ir jie pritraukia jo patrankų ugnį
        Tik dėl vaizdo: užtvara nieko nepataiko
effect-cockpit-night = Kabinos naktinis apšvietimas
    .facts =
        Blausi raudona šviesa kabinoje sutemus (melsvai žalia pro akinius)
        Master caution pulsuoja gintaro spalva virš skydelio, kol įspėjimas aktyvus
effect-cockpit-sky = Dangaus šviesa kabinoje
    .facts =
        Dangus apšviečia kabiną iš viršaus, o žemė – iš apačios, ne tolygiai
        Posūkiai ir posvyriai keičia, kurie paviršiai gauna šviesos
effect-cockpit-occlusion = Aplinkos šviesos užstojimas kabinoje
    .facts =
        Pritemdo kabiną ten, kur jos pačios dalys užstoja dangų: kojų erdvė, po skydeliu nuo akinimo
        Apskaičiuojama įkeliant kabiną
effect-screen-glare = Saulės šviesa ekranuose
    .facts =
        Saulė ir dangus atsispindi ekranų stikle ir išblukina vaizdą
        Pavėsyje, po skydeliu nuo akinimo, jie lieka aiškūs
effect-dial-glass = Prietaisų stiklas
    .facts =
        Saulė žybsi ir dangus atsispindi prietaisų dengiamajame stikle
        Ne skydelio nuo akinimo šešėlyje
effect-nvg = Naktinio matymo akiniai
    .facts =
        Ryškios šviesos išsiplečia į aureoles, vaizdas tamsoje grūdėtesnis
        Kompiuteris: akinių apvalus matymo laukas
effect-snow = Sniegas
    .facts = Virš užšalimo ribos audros atneša sniegą vietoj lietaus: žemai šiaurės žiemą, aukštai vasarą
effect-mist = Žemės rūkas
    .facts =
        Šiuolaikiniai šešėliuokliai: rūkas dengia žemumas ir jūrą aušroje, prieblandoje ir naktį
        Retas dykumose, jokio per audras
effect-cloud-shadows = Debesų šešėliai
    .facts = Šiuolaikiniai šešėliuokliai: debesų šešėliai žemėje apačioje
effect-ground-detail = Žemės detalės
    .facts =
        Modernūs šešėliuokliai: plokščia žemė iš arti rodo savo paviršių
        Pasėlių eilės laukuose, kuokštai žolėje, betono ir asfalto grūdėtumas
effect-city-lights = Miesto šviesos
    .facts =
        Modernūs šešėliuokliai: naktį miestai mirga švelniomis šviesomis, tankiausiai centruose
        Aukštuose pastatuose matyti apšviesti langai
effect-world-light = Pasaulio apšvietimas
    .facts =
        Modernūs šešėliuokliai: saulė apšviečia pasaulį savo spalva, dangus ir žemė užpildo šešėlius
        Orlaivių dažai blizga ir atspindi dangų, migla švyti saulės link
effect-glass = Atspindžiai stikle
    .facts =
        Modernūs šešėliuokliai: stiklas atspindi dangų
        Kabinų gaubtai, langai ir stikliniai bokštai sužimba saulėje ir mėnulio šviesoje
effect-water = Atspindžiai vandenyje
    .facts =
        Modernūs šešėliuokliai: jūra ir ežerai bangose atspindi dangų
        Saulės ir mėnulio šviesa žiba vandenyje
        Ramiame vandenyje, žiūrint mažu kampu, atsispindi ir laivai, krantas bei orlaiviai (kompiuteris)
effect-ocean-waves = Imituojamas vandenynas
    .facts =
        Su vandens atspindžiais: atviros jūros bangos imituojamos pagal vėjo spektrą
        Tikras bangavimas aplink orlaivį, laivai ir lėktuvnešiai supasi ant jo
        Išjungta: lengvesnė raibuliuojanti jūra, skirta Steam Frame ir telefonams
effect-vapour = Garai ir rotoriaus srautas
    .facts =
        Staigiai manevruojant nuo sparnų galų driekiasi garų pėdsakai
        Artėjant prie garso greičio, lėktuvą apgaubia garų kūgis
        Žemai kabantis sraigtasparnis kelia dulkes, virš vandens - purslus
        Važiuojančios mašinos kelia dulkes už savęs
effect-polygon-explosions = Daugiakampiai sprogimai
    .facts =
        Dideli sprogimai iš plokščių daugiakampių, kaip pirmuosiuose 3D simuliatoriuose: geltona ir raudona ugnis, pilki dūmai
        Vietoj tūrinių sprogimų ar debesėlių, nepriklausomai nuo debesų kokybės
effect-night-sky = Naktinis dangus
    .facts =
        Retkarčiais krintančios žvaigždės, žemos žvaigždės virš horizonto mirga
        Šiaurės pašvaistė virš Nordkapo
effect-vga = VGA spalvos
    .facts = 1989 m. išvaizda su šiuolaikiniu šešėliavimu: 256 spalvos vienu metu kaip VGA plokštėje, lygiomis pakopomis vietoj švelnių perėjimų
effect-scanlines = Skenavimo linijos
    .facts = CRT monitoriaus skenavimo linijos (ne VR)

## LANGUAGE NAMES

lang-name-en = anglų
lang-name-bg = bulgarų
lang-name-zh-Hans = kinų (supaprastinta)
lang-name-hr = kroatų
lang-name-cs = čekų
lang-name-da = danų
lang-name-nl = olandų
lang-name-et = estų
lang-name-fi = suomių
lang-name-fr = prancūzų
lang-name-de = vokiečių
lang-name-el = graikų
lang-name-hu = vengrų
lang-name-id = indoneziečių
lang-name-ga = airių
lang-name-it = italų
lang-name-ja = japonų
lang-name-ko = korėjiečių
lang-name-lv = latvių
lang-name-lt = lietuvių
lang-name-mt = maltiečių
lang-name-pl = lenkų
lang-name-pt-BR = portugalų (Brazilija)
lang-name-ro = rumunų
lang-name-ru = rusų
lang-name-sk = slovakų
lang-name-sl = slovėnų
lang-name-es = ispanų
lang-name-sv = švedų
lang-name-uk = ukrainiečių

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Naršyklės kalba: { $language }. Ar žaisti šia kalba?
language-offer-yes = Taip
language-offer-no = Ne
language-offer-never = Daugiau nebeklausti
detail-benchmark-lowered = Grafikos detalumas sumažintas pagal šio įrenginio kadrų dažnį. NUSTATYMAI > GRAFIKA galima jį vėl padidinti.
effect-sunbeams = Saulės spinduliai
    .facts = Saulės šviesos pluoštai pro suplyšusio debesuotumo properšas
options-msaa-forced = Išjungta, kol pikselizacija (retro) įjungta
options-volume-radio = Radijas
    .facts = Kiti kooperacinio radijo žaidėjai ir kalbamasis ATC
options-volume-atc = ATC balsas
    .facts = Kalbamieji ATC iškvietimai, kaip radijo garsumo dalis
options-volume-music = Muzika
    .facts = Pagrindinio meniu muzika
options-radio-ducking = Radijo prislopinimas
    .facts = Kiek prislopinami variklis ir efektai, kol radiju kalba balsas (ATC, sparnuotis, kiti žaidėjai). 0 %: visai ne
options-section-atc = Kalbamasis ATC
options-section-radio = Kooperacinis radijas
options-push-to-talk = Spausk ir kalbėk
    .facts =
        Laikykite nuspaudę kalbėjimo klavišą (Caps Lock arba PTT priskirtą joysticko ar VR mygtuką) ir visi žaidėjai jus girdi
        Mikrofonas atsidaro pirmą kartą paspaudus
options-mic-gain = MIKROFONO STIPRINIMAS
    .facts =
        Kaip garsiai eina jūsų mikrofonas
        100 %: kaip yra
options-mic-default = Numatytasis
options-voice-text-only = tik tekstas
options-voices-line = Skrydžių vadovai: { $controllers }   Pilotas: { $pilot }
options-voices = BALSAI
    .facts =
        Atsisiųsti balsus radijo iškvietimams, juos ištrinti
        Pasirinkti skrydžių vadovų balsus ir savo, ir juos paklausyti
options-voices-web = Naršyklėje tik tekstas
options-radio-english = Radijo pranešimai anglų kalba
    .facts = Radijo meniu ir kvietimai pranešimų skydelyje anglų kalba, taip, kaip juos taria balsai
options-tracking-mouse = Žvalgymasis pele sekant
    .facts =
        Įjungta: dešinysis pelės mygtukas ir toliau sukioja bei artina kabinos vaizdą
        Išjungta: kol sekiklis siunčia, dešinysis pelės mygtukas kabinoje nieko nedaro
options-tracking-level = Horizontalus vaizdas sekant
    .facts =
        Įjungta: kol sekiklis siunčia, kabinos vaizdas į priekį žiūri lygiai su horizontu
        Išjungta: vaizdas į priekį lieka pakreiptas žemyn į prietaisų skydelį
options-tracking-zoom = Priartinimas pasilenkiant
    .facts =
        Įj.: pasilenkite prie ekrano priartinti, atgal – platesniam vaizdui (pasilenkimas nebejudina akies)
        Išj.: pasilenkimas judina akį kabinoje
options-tracking-fov-default = Matymo laukas, centre
options-tracking-fov-min = Matymo laukas, pasilenkus į priekį
options-tracking-fov-max = Matymo laukas, atsilošus
options-atc = Oro eismo valdymas
    .facts =
        Bokšto, artėjimo ir GCA radijo iškvietimai draugiškuose aerodromuose
        Leidimas kilti, overhead break ir talkdown esant žemiems debesims ar blogam matomumui
        Lėktuvnešio nusileidimo signalų karininkas: „ball“ iškvietimas, pataisos ir wave-off
options-pixel-block = Pikselizacijos bloko dydis
    .facts = Bloko kraštinė ekrano pikseliais (2: smulkus, 5: stambus)
effect-pixelize = Pikselizacija
    .facts =
        Visas 3D vaizdas (reljefas, lėktuvai, pastatai, kabina) dideliais kvadratiniais pikseliais kaip MS-DOS kompiuteryje; meniu ir patarimai lieka ryškūs (ne VR)
        Šliaužiklis nustato bloko dydį ekrano pikseliais (2: smulkus, 5: stambus)
        Kraštų glotninimas išjungtas, kol ji įjungta
        Keturi jungikliai po ja palieka HUD, kabiną, MFD, prietaisus ir Kneeboard arba debesis ir dangų ryškius
effect-sharp-hud = Be HUD
    .facts =
        Pikselizacija: HUD (ir šalmo ekranas) piešiamas ryškiai virš pikselizuoto vaizdo, kad plonieji simboliai išliktų įskaitomi
effect-sharp-cockpit = Be kabinos (mygtukai, jungikliai...)
    .facts =
        Pikselizacija: kabinos skydas, rėmas, sėdynė, mygtukai, jungikliai, vairalazdė ir greičio svirtis piešiami ryškiai
effect-sharp-gauges = Be MFD, prietaisų ir Kneeboard
    .facts =
        Pikselizacija: MFD, dirbtinis horizontas, prietaisai, lemputės, rodmenys, užrašai ir Kneeboard piešiami ryškiai
effect-sharp-sky = Be debesų ir dangaus
    .facts =
        Pikselizacija: debesys ir dangus lieka glotnūs
options-needs-pixelize = Reikia pikselizacijos
options-needs-cockpit-lighting = Reikia šešėlių arba taškinių šviestuvų
options-needs-shadows = Reikia šešėlių
