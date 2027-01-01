# Logs OPCIJAS (src/options.rs) un tā lapas lidojuma izvēlnē.

options-title = OPCIJAS
options-tab-game = SPĒLE
options-tab-graphics = GRAFIKA
options-tab-sound = SKAŅA
options-tab-controls = VADĪBA
options-footer = Saglabāts nākamajiem lidojumiem; reālisma slēdži tiek izvēlēti katrai spēlei

## SPĒLE

options-section-language = Valoda
options-section-classic-modern = Klasisks / Moderns
options-hud = HUD
    .facts =
        Moderns: augstas izšķirtspējas zaļš F-16 stila HUD ar NAV, AA un AG režīmiem
        Klasisks: DOS laikmeta HUD
options-avionics = Avionika
    .facts =
        Moderns: F-16 stila MFD formāti uz katra MFD (situācijas displejs, HARM, targeting pod, karte, bruņojums) ar pārvietojamu kursoru
        Klasisks: karte un TAC pa kreisi, kamera, WAY, WPN un ORD pa labi
options-flight-model = Lidojuma modelis
    .facts =
        Moderns: aerodinamisks lidojuma modelis ar fly-by-wire: stick komandē ruļļa un tangāžas ātrumu; atlaists, deguns paliek vietā un lidojuma trajektorija tiek noturēta
        Klasisks: DOS laikmeta lidojuma modelis
options-section-flying = Pilotēšana
options-auto-trim = Automātiskais trim
    .facts =
        Ar atlaistu stick trim notur stāvokli, kādā to atstājāt
        Helikopteri: deguns vairs necelas līdz ar ātrumu; reaktīvās lidmašīnas: kompensē bojātas vadības virsmas
        Manuālais trim: Alt + bulttaustiņi, Alt + Home to centrē
options-keep-time-accel = Saglabāt laika paātrinājumu
    .facts =
        Paātrinājums vairs neizslēdzas, kad jūs pamana, izšaujat ieroci vai notriec
        To maina tikai poga TIME un { KEY("TimeAccel") } / { KEY("TimeNormal") }
options-tooltips = Kabīnes tooltips
    .facts = Kas ir kabīnes vadības elements vai displejs, zem peles vai VR pirksta gala
options-kill-cam = Trāpījuma kamera
    .facts = Dažas sekundes no tā, ko iznīcināja jūsu ierocis (ne zemu, ne ar raķeti pret jums, ne VR)
options-hit-feedback = Trāpījuma atgriezeniskā saite
    .facts = Kad tavs ierocis kaut ko iznīcina: apstiprinājuma signāls, iznīcināto saraksts un grūdiens vadības svirā, VR kontrolieros vai spēļu pultī
options-player-labels = Spēlētāju vārdi
    .facts = Daudzspēlētāju režīms: citu pilotu vārdi virs viņu lidmašīnām, jebkurā attālumā
options-unit-icons = Vienību ikonas
    .facts = Zīmes virs redzamajiem lidaparātiem, transportlīdzekļiem un kuģiem: kas tas ir, tips, attālums (km), zilie mūsu, sarkanie ienaidnieka. Vārdu izmērs nosaka arī to izmēru
options-label-size =
    .facts =
        Spēlētāju vārdu izmērs
        50 %: noklusējums
options-seat-height = Sēdekļa augstums
    .facts =
        Cik augstu jūs sēžat kabīnē, ekrānā un VR
        0 cm: lidaparāta parastais acu augstums
options-section-vr-size = VR kabīnes izmērs
options-vr-size =
    .facts =
        Kabīnes (un pasaules) izmērs austiņās
        100%: dabiskais izmērs
options-section-updates = Atjauninājumi
options-update-check = Pārbaudīt jaunas versijas
    .facts =
        Katrā palaišanas reizē jautā stealth-mission.com, vai ir jaunāka versija
        Galvenā izvēlne to parāda. Nekas netiek lejupielādēts
options-section-gif = GIF ierakstīšana
options-gif-size = IZMĒRS
options-gif-rate = KADRI
options-gif-scale-100 =
    .facts = Pilna loga izšķirtspēja: lieli faili
options-gif-scale-25 =
    .facts = Mazi faili
options-gif-rate-50 =
    .facts = Tikai ja spēle darbojas ar 100 fps vai vairāk (tiek tverts katrs otrais kadrs)
options-gif-hint = F12 (ja nav pārpiešķirts) sāk un aptur; saglabāts mapē Attēli

## GRAFIKA

options-section-rendering = Renderēšana
options-shaders = Shaders
    .facts =
        Moderns: smalks virziena ēnojums, mīksta attāluma dūmaka
        Klasisks: plakans ēnojums
options-shadows = Ēnas
    .facts =
        Moderns: saules ēnas kabīnē un pasaulē (patērē GPU laiku)
        Klasisks: bez ēnām
options-point-lights = Punktveida gaismas
    .facts =
        Moderns: kabīnes un displeju apgaismojums; sprādzieni, dūmu joslas un skrejceļa gaismas apgaismo ainu
        Klasisks: tikai saules un debesu gaisma
options-time-of-day = Diennakts laiks
    .facts =
        Moderns: saule un Mēness seko misijas pulkstenim, debesis satumst un noskaidrojas līdz ar sauli; naktī zvaigznes un Mēness fāze
        Moderns: mēness gaisma nosaka, no cik tāluma ienaidnieka piloti jūs redz naktī (2 km bezmēness naktī, 4 km pilnmēness laikā)
        Klasisks: lēna krāsu maiņa un nekustīga saule
options-msaa = Kropļojumu mazināšana (MSAA)
    .facts =
        Gludas malas: 4x MSAA, 2x VR (patērē GPU laiku)
        Izslēgta: asas pikseļu malas
options-section-display = Displejs
options-fullscreen = Pilnekrāns
    .facts = Logs aizpilda ekrānu (arī Alt Enter vai F11)
options-window-size = Loga izmērs
    .facts =
        Loga izmērs pikseļos ārpus pilnekrāna, saglabāts nākamajai palaišanai. Sarakstā ir izmēri, kas ietilpst šajā ekrānā
        Maksimums: visa darbvirsma, neaizsedzot uzdevumjoslu
options-window-size-maximum = Maksimums
options-window-size-forced = Izslēgts, kamēr pilnekrāns ir ieslēgts
options-vsync = Vertikālā sinhronizācija
    .facts = Kadri gaida ekrāna atsvaidzi: bez plīsumiem. Izslēgts: tik kadru, cik dators uzzīmē
options-fps-cap = Kadru nomaiņas ierobežojums
    .facts = Ne vairāk kadru sekundē: mazāk enerģijas, siltuma un ventilatora trokšņa (klēpjdatori)
options-fps-cap-off = Izslēgts
options-fps-cap-vr = VR režīmā kadru nomaiņu nosaka austiņas
options-ui-scale = Izvēlņu izmērs
    .facts = Izvēlņu un logu izmērs, cik ekrāns atļauj. 100%: to pašu izmērs
options-preset = Priekšiestatījums
options-preset-low = Zems
    .facts = Klasiska ēnošana, vienkārši mākoņi, bez dārgiem efektiem: lēniem datoriem
options-preset-medium = Vidējs
    .facts = Moderna ēnošana, vidēji mākoņi, bez nogludināšanas, miglas un mākoņu ēnām
options-preset-high = Augsts
    .facts = Jauna spēlētāja iestatījumi: moderna ēnošana, nogludināšana, efekti ieslēgti
options-preset-ultra = Ultra
    .facts = Viss ieslēgts: ēnas, punktveida gaismas, labākie mākoņi un visi efekti, 15 km ainavas
options-preset-custom = (savs)
options-detect = NOTEIKT
    .facts = Mēra datora kadru nomaiņu no Augsta un samazina detaļas, līdz izvēlne darbojas gludi (dažas sekundes)
options-reset = ATIESTATĪT CILNI
    .facts = Šīs cilnes iestatījumi atpakaļ uz noklusējumu (vispirms jautā)
options-reset-confirm = ATIESTATĪT { $tab }?
    .text = Šie iestatījumi atgriežas pie jauna spēlētāja iestatījumiem. Valoda, balsis un taustiņi paliek.
options-auto-detail = Automātiska ainavas detalizācija (VR)
    .facts =
        Austiņās pilsētu, mežu un lauku redzamības rādiuss samazinās, kamēr kadri kavējas, un atkal pieaug, kad ir laika rezerve
        Grafikas iestatījumi paliek, kā izvēlēti
options-sun-moon = Saule un Mēness
    .facts =
        Saule debesīs dienā, Mēness un zvaigznes naktī
        Mēness parāda misijas fāzi
options-scenery-distance = Ainavas attālums
    .facts = Tālas apdzīvotas vietas: 7–30 km; lauki: 24–30 km. Koku attālumi nemainās. Automātiskā VR detalizācija var samazināt ainavas attālumus.
options-city-light-distance = Pilsētas gaismu attālums
    .facts = Ielu lampas, logi un ēku brīdinājuma gaismas neatkarīgi no ainavas attāluma. Laikapstākļi var ierobežot redzamību.
options-render-scale = Renderēšanas mērogs
    .facts = Zīmē 3D skatu zemākā izšķirtspējā un izstiepj to līdz logam: ātrāk vājās grafiskajās kartēs un augstas izšķirtspējas ekrānos, nedaudz izplūdušāk. Izvēlnes paliek asas. Ne VR.
options-render-scale-forced = Pilna izšķirtspēja, kamēr Pixelize (Retro) ir ieslēgts
options-cloud-quality = Mākoņi
cloud-quality-auto = Auto
    .facts = Zema VR, augsta ekrānā; nosaka arī sprādzienu detalizāciju
cloud-quality-billboard = Plakanie
    .facts = Pret aci pagriezti plakani mākoņu kamoli tilpuma mākoņu vietā (ātrākais)
cloud-quality-polygon = Daudzstūri
    .facts = Vienmērīgi ēnoti daudzstūri, arī mākoņu sega, bez spalvu mākoņiem: kā vecajos DOS lidojumu simulatoros
cloud-quality-low = Zema
    .facts = Rupji mākoņi trešdaļas izšķirtspējā (ātrākais)
cloud-quality-medium = Vidēja
    .facts = Puse izšķirtspējas, smalkākas detaļas
cloud-quality-high = Augsta
    .facts = Pilna izšķirtspēja, smalkākās detaļas un pašēna (patērē GPU laiku)
cloud-quality-ultra = Ultra
    .facts = Mākoņu slānis, gubu un negaisa mākoņi kā cauri lidojami tilpumi (visdārgākais GPU)

## SKAŅA

options-section-volume = Skaļums
options-volume-master = Kopējais
    .facts = Visas skaņas
options-volume-engine = Dzinējs
    .facts = Jūsu dzinējs vai rotors un lidmašīnas, kas dzirdamas jums apkārt
options-volume-effects = Efekti
    .facts = Ieroči, sprādzieni, šasija, radio un pārējais
options-volume-warnings = Brīdinājumi
    .facts = Pārvilkšanas signāls, radara un raķešu brīdinājumi, ugunsgrēka sirēna, Sidewinder toņi
options-volume-rwr = RWR
    .facts = Radara brīdinājuma toņi, kā daļa no brīdinājumu skaļuma
options-section-rwr-tones = Radara brīdinājuma toņi
rwr-tones-all = VISI
    .facts = Radars, kas jūs apgaismo, katrs apskats, kas jūs atklāj, raķešu palaišanas
rwr-tones-detect = TIKAI ATKLĀŠANA
    .facts =
        Viens tonis, kad radars jūs atklāj (atkal, kad radari jūs kādu laiku zaudējuši)
        Un raķešu palaišanas
rwr-tones-launch = TIKAI PALAIŠANAS
    .facts = Tikai uz jums palaistās raķetes
rwr-tones-off = IZSL
    .facts = Bez radara brīdinājuma toņiem (lampiņas un displeji joprojām brīdina)
options-section-cockpit = Kabīne
options-low-pass = Dzinēja zemfrekvenču filtrs
    .facts =
        Lidmašīnas iekšpusē dzinējs skan apslāpēti (nojume un ķivere nogriež augstos toņus)
        Izslēgts: tāpat kā ārpusē

## VADĪBA

options-section-bindings = Piesaistes
options-keys-joystick = TAUSTIŅI UN JOYSTICK
    .facts =
        Piesaistīt taustiņus, joystick un HOTAS asis un pogas
        Saglabāts nākamajiem lidojumiem
options-mfd-panels = MFD PANEĻI
    .facts =
        Jūsu pašu MFD: monitori ar kabīnes displejiem un to pogas
options-section-mouse-flight = Lidošana ar peli
mouse-flight-relative = Relatīvi
    .facts = Pele pārvieto vadības punktu ekrānā: vidū lidojat taisni, tālāk pagriežaties ātrāk
mouse-flight-absolute = Absolūti
    .facts = Lidmašīna sasveras un maina tangāžu, kamēr pele kustas, un apstājas līdz ar to
options-section-head-tracking = Galvas un acu izsekošana
options-head-tracking = Galvas un acu izsekošana
    .facts =
        Jūsu galva griež un pārvieto skatu kabīnē (galddatorā; VR to dara austiņas)
        Izsekošanas programma (OpenTrack...): FreeTrack izvade vai UDP uz 127.0.0.1 portu 4242
        Home: pašreizējā galvas pozīcija kļūst par centru
options-tracking = Izsekošana ({ $source })
options-no-tracker = Izsekotājs nav konstatēts: palaidiet izsekošanas programmu

## EFFECTS

options-section-effects = Efekti
options-section-retro = Retro
effect-shake = Kameras drebēšana
    .facts =
        Skats trīc no lielgabala, tuviem sprādzieniem, pārrāvuma, nosēšanās un skrejceļa
        VR: kabīne vibrē, galva paliek nekustīga
effect-flashes = Kaujas uzliesmojumi
    .facts = Zenītlielgabalu sprādzieni, sprādzieni un raķešu palaišanas uz mirkli apgaismo mākoņus, zemi un kabīni
effect-barrage = Nakts aizsprosta uguns
    .facts =
        Parasts karš naktī: pilsētu lielgabali aklā šauj trasējošos šāviņus debesīs, prožektori tos pārlūko
        Ienaidnieka dronus virs pilsētas notver tās prožektori, un tie piesaista tās lielgabalu uguni
        Tikai izskatam: aizsprosts neko netrāpa
effect-cockpit-night = Kabīnes nakts apgaismojums
    .facts =
        Blāva sarkana gaisma kabīnē pēc krēslas (zili zaļa zem brillēm)
        Master caution pulsē dzintara krāsā virs paneļa, kamēr ir aktīvs brīdinājums
effect-cockpit-sky = Debess gaisma kabīnē
    .facts =
        Debess apgaismo kabīni no augšas, bet zeme no apakšas, nevis vienmērīgi
        Pagriezieni un sasvērumi maina, kuras virsmas uztver gaismu
effect-cockpit-occlusion = Apkārtējās gaismas aizsegums kabīnē
    .facts =
        Aizēno kabīni, kur tās pašas daļas aizsedz debesis: kāju telpa, zem pretapžilbināšanas vairoga
        Aprēķina, ielādējot kabīni
effect-screen-glare = Saules gaisma uz ekrāniem
    .facts =
        Saule un debesis atspīd ekrānu stiklā un izbalina attēlu
        Ēnā, zem pretapžilbināšanas vairoga, tie paliek skaidri
effect-dial-glass = Instrumentu stikls
    .facts =
        Saule atmirdz un debesis atspīd instrumentu segstiklā
        Ne pretapžilbināšanas vairoga ēnā
effect-nvg = Nakts redzamības brilles
    .facts =
        Spilgtas gaismas pārvēršas oreolos, attēls tumsā kļūst graudaināks
        Galddators: briļļu apaļais redzeslauks
effect-snow = Sniegs
    .facts = Virs sasalšanas līmeņa vētras nes sniegu lietus vietā: zemu ziemeļu ziemā, augstu vasarā
effect-mist = Zemes migla
    .facts =
        Mūsdienīgi šaderi: migla klāj zemo apvidu un jūru rītausmā, krēslā un naktī
        Reta tuksnešos, nav vētrās
effect-cloud-shadows = Mākoņu ēnas
    .facts = Mūsdienīgi šaderi: mākoņu ēnas uz zemes zemāk
effect-ground-detail = Zemes detaļas
    .facts =
        Mūsdienīgi ēnotāji: līdzena zeme tuvumā parāda savu virsmu
        Sējumu rindas laukos, ceri zālē, betona un asfalta graudainums
effect-city-lights = Pilsētas gaismas
    .facts =
        Mūsdienīgi ēnotāji: naktī pilsētas mirdz maigās gaismās, visblīvāk centros
        Augstās ēkās redzami izgaismoti logi
effect-world-light = Pasaules apgaismojums
    .facts =
        Mūsdienīgi ēnotāji: saule apgaismo pasauli savā krāsā, debesis un zeme aizpilda ēnas
        Lidmašīnu krāsa mirdz un atspoguļo debesis, dūmaka kvēlo saules virzienā
effect-glass = Atspīdumi stiklā
    .facts =
        Modernie ēnotāji: stikls atspoguļo debesis
        Kabīņu pārsegi, logi un stikla torņi atmirdz saulē un mēnesgaismā
effect-water = Atspīdumi ūdenī
    .facts =
        Modernie ēnotāji: jūra un ezeri viļņos atspoguļo debesis
        Saules un mēness gaisma mirdz uz ūdens
        Mierīgā ūdenī, skatoties zemā leņķī, atspoguļojas arī kuģi, krasts un lidaparāti (dators)
effect-ocean-waves = Simulēts okeāns
    .facts =
        Ar ūdens atspulgiem: atklātas jūras viļņi simulēti no vēja spektra
        Īsts jūras viļņojums ap lidmašīnu, kuģi un aviobāzes kuģi uz tā šūpojas
        Izslēgts: vieglāka viļņaina jūra Steam Frame un tālruņiem
effect-vapour = Tvaiks un rotora plūsma
    .facts =
        Asos manevros no spārnu galiem stiepjas tvaika sliedes
        Tuvu skaņas ātrumam lidmašīnu apņem tvaika konuss
        Zemu karājošs helikopters saceļ putekļus, virs ūdens - šļakatas
        Braucoši transportlīdzekļi saceļ putekļus aiz sevis
effect-polygon-explosions = Daudzstūru sprādzieni
    .facts =
        Lieli sprādzieni no plakaniem daudzstūriem kā pirmajos 3D simulatoros: dzeltena un sarkana uguns, pelēki dūmi
        Tilpuma sprādzienu vai mākonīšu vietā, neatkarīgi no mākoņu kvalitātes
effect-night-sky = Nakts debesis
    .facts =
        Laiku pa laikam krītošas zvaigznes, zemās zvaigznes virs apvāršņa mirgo
        Ziemeļblāzma virs Nordkapa
effect-vga = VGA krāsas
    .facts = 1989. gada izskats ar mūsdienīgu ēnojumu: 256 krāsas vienlaikus kā VGA kartei, līdzenās pakāpēs, nevis maigās pārejās
effect-scanlines = Rindu līnijas
    .facts = CRT monitora rindu līnijas (ne VR)

## LANGUAGE NAMES

lang-name-en = angļu
lang-name-bg = bulgāru
lang-name-zh-Hans = ķīniešu (vienkāršotā)
lang-name-hr = horvātu
lang-name-cs = čehu
lang-name-da = dāņu
lang-name-nl = holandiešu
lang-name-et = igauņu
lang-name-fi = somu
lang-name-fr = franču
lang-name-de = vācu
lang-name-el = grieķu
lang-name-hu = ungāru
lang-name-id = indonēziešu
lang-name-ga = īru
lang-name-it = itāļu
lang-name-ja = japāņu
lang-name-ko = korejiešu
lang-name-lv = latviešu
lang-name-lt = lietuviešu
lang-name-mt = maltiešu
lang-name-pl = poļu
lang-name-pt-BR = portugāļu (Brazīlija)
lang-name-ro = rumāņu
lang-name-ru = krievu
lang-name-sk = slovāku
lang-name-sl = slovēņu
lang-name-es = spāņu
lang-name-sv = zviedru
lang-name-uk = ukraiņu

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Pārlūka valoda: { $language }. Vai spēlēt šajā valodā?
language-offer-yes = Jā
language-offer-no = Nē
language-offer-never = Vairs nejautāt
detail-benchmark-lowered = Grafikas detalizācija samazināta atbilstoši šīs ierīces kadru ātrumam. OPCIJAS > GRAFIKA to var atkal palielināt.
effect-sunbeams = Saules stari
    .facts = Saules gaismas kūļi cauri plīsuša mākoņu segas spraugām
options-msaa-forced = Izslēgts, kamēr pikselizācija (retro) ir ieslēgta
options-volume-radio = Radio
    .facts = Pārējie spēlētāji, kas runā kooperatīvajā radio, un ierunātais ATC
options-volume-atc = ATC balss
    .facts = Ierunātie ATC izsaukumi kā daļa no radio skaļuma
options-volume-music = Mūzika
    .facts = Galvenās izvēlnes mūzika
options-radio-ducking = Radio klusināšana
    .facts = Cik daudz klusāks kļūst dzinējs un efekti, kamēr radio runā balss (ATC, pārinieks, citi spēlētāji). 0%: nemaz
options-section-atc = Ierunātais ATC
options-section-radio = Kooperatīvais radio
options-push-to-talk = Nospied un runā
    .facts =
        Turiet nospiestu runas taustiņu (Caps Lock vai PTT piešķirta joysticka vai VR poga), un visi spēlētāji jūs dzird
        Mikrofons atveras pirmajā nospiešanas reizē
options-mic-gain = MIKROFONA PIEAUGUMS
    .facts =
        Cik skaļi iziet jūsu mikrofons
        100%: kā ir
options-mic-default = Noklusējums
options-voice-text-only = tikai teksts
options-voices-line = Dispečeri: { $controllers }   Pilots: { $pilot }
options-voices = BALSIS
    .facts =
        Lejupielādēt balsis radio izsaukumiem, dzēst tās
        Izvēlēties dispečeru balsis un savējo un noklausīties tās
options-voices-web = Pārlūkā tikai teksts
options-radio-english = Radio ziņojumi angļu valodā
    .facts = Radio izvēlne un izsaukumi ziņojumu panelī angļu valodā, kā tos saka balsis
options-tracking-mouse = Skatīšanās ar peli sekošanas laikā
    .facts =
        Ieslēgts: peles labā poga joprojām griež un tuvina kabīnes skatu
        Izslēgts: kamēr izsekotājs raida, peles labā poga kabīnē neko nedara
options-tracking-level = Horizontāls skats sekošanas laikā
    .facts =
        Ieslēgts: kamēr izsekotājs raida, kabīnes skats uz priekšu ir līdzens ar horizontu
        Izslēgts: skats uz priekšu paliek noliekts uz leju pret instrumentu paneli
options-tracking-zoom = Tālummaiņa noliecoties
    .facts =
        Iesl.: noliecieties pret ekrānu, lai pietuvinātu, atpakaļ – plašākam skatam (noliekšanās vairs nekustina aci)
        Izsl.: noliekšanās kustina aci kabīnē
options-tracking-fov-default = Redzeslauks, centrā
options-tracking-fov-min = Redzeslauks, noliecoties uz priekšu
options-tracking-fov-max = Redzeslauks, atliecoties
options-atc = Gaisa satiksmes vadība
    .facts =
        Torņa, tuvošanās un GCA radio izsaukumi draudzīgajos lidlaukos
        Pacelšanās atļauja, overhead break un talkdown zemos mākoņos vai sliktā redzamībā
        Aviobāzes kuģa nolaišanās signālu virsnieks: “ball” izsaukums, labojumi un wave-off
options-pixel-block = Pikselizācijas bloka izmērs
    .facts = Bloka mala ekrāna pikseļos (2: smalks, 5: rupjš)
effect-pixelize = Pikselizācija
    .facts =
        Viss 3D skats (reljefs, lidmašīnas, ēkas, kabīne) lielos kvadrātveida pikseļos kā MS-DOS datorā; izvēlnes un padomi paliek asi (ne VR)
        Slīdnis nosaka bloka izmēru ekrāna pikseļos (2: smalks, 5: rupjš)
        Malu izlīdzināšana ir izslēgta, kamēr tā ir ieslēgta
        Četri slēdži zem tās atstāj HUD, kabīni, MFD, instrumentus un Kneeboard vai mākoņus un debesis skaidrus
effect-sharp-hud = Bez HUD
    .facts =
        Pikselizācija: HUD (un ķiveres displejs) tiek zīmēts skaidri virs pikselizētā skata, lai tā smalkie simboli paliktu salasāmi
effect-sharp-cockpit = Bez kabīnes (pogas, slēdži...)
    .facts =
        Pikselizācija: kabīnes panelis, rāmis, sēdeklis, pogas, slēdži, vadības rokturis un gāzes svira tiek zīmēti skaidri
effect-sharp-gauges = Bez MFD, instrumentiem un Kneeboard
    .facts =
        Pikselizācija: MFD, mākslīgais horizonts, instrumenti, lampiņas, rādījumi, uzraksti un Kneeboard tiek zīmēti skaidri
effect-sharp-sky = Bez mākoņiem un debesīm
    .facts =
        Pikselizācija: mākoņi un debesis paliek gludi
options-needs-pixelize = Nepieciešama pikselizācija
options-needs-cockpit-lighting = Nepieciešamas ēnas vai punktveida gaismas
options-needs-shadows = Nepieciešamas ēnas
