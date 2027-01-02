# Fereastra OPȚIUNI (src/options.rs) și paginile ei din meniul din zbor.

options-title = OPȚIUNI
options-tab-game = JOC
options-tab-graphics = GRAFICĂ
options-tab-sound = SUNET
options-tab-controls = COMENZI
options-footer = Salvate pentru zborurile următoare; comutatoarele de realism se aleg la fiecare joc

## JOC

options-section-language = Limba
options-section-classic-modern = Clasic / Modern
options-hud = HUD
    .facts =
        Modern: HUD verde de înaltă rezoluție, în stil F-16, cu modurile NAV, AA și AG
        Clasic: HUD-ul din epoca DOS
options-avionics = Avionică
    .facts =
        Modern: formate MFD în stil F-16 pe oricare MFD (afișaj tactic, HARM, nacelă de desemnare, hartă, încărcături) cu un cursor deplasabil
        Clasic: harta și TAC în stânga, camera, WAY, WPN și ORD în dreapta
options-flight-model = Model de zbor
    .facts =
        Modern: model de zbor aerodinamic cu comenzi electrice: stick-ul comandă viteza de tangaj și de ruliu; eliberat, botul rămâne pe loc și traiectoria este menținută
        Clasic: un model de zbor din epoca DOS
options-section-flying = Zbor
options-auto-trim = Trim automat
    .facts =
        Cu stick-ul eliberat, trimul menține atitudinea în care ați lăsat aeronava
        Elicoptere: botul nu se mai ridică odată cu viteza; avioane: compensează suprafețele de comandă avariate
        Trim manual: Alt + tastele săgeți, Alt + Home îl centrează
options-keep-time-accel = Păstrează accelerarea timpului
    .facts =
        Accelerarea nu se mai oprește când ești detectat, lansezi o armă sau ești doborât
        Doar butonul TIME și { KEY("TimeAccel") } / { KEY("TimeNormal") } o schimbă
options-tooltips = Tooltip-uri din cockpit
    .facts = Ce este o comandă sau un afișaj din cockpit, sub mouse sau sub vârful degetului în VR
options-kill-cam = Cameră de doborâre
    .facts = Câteva secunde din ce a distrus arma ta (nu la joasă altitudine, cu rachetă spre tine, nici în VR)
options-hit-feedback = Răspuns la lovitură
    .facts = Când arma ta distruge ceva: un semnal de confirmare, o listă a țintelor distruse și o zvâcnire a manșei, a controlerelor VR sau a gamepadului
options-player-labels = Numele jucătorilor
    .facts = Multiplayer: numele celorlalți piloți deasupra aeronavelor lor, la orice distanță
options-unit-icons = Pictograme pentru unități
    .facts = Semne deasupra avioanelor, vehiculelor și navelor vizibile: ce este, tip, distanță (km), albastru ale noastre, roșu ale inamicului. Mărimea numelor o stabilește și pe a lor
options-label-size =
    .facts =
        Mărimea numelor jucătorilor
        50%: implicit
options-seat-height = Înălțimea scaunului
    .facts =
        Cât de sus stai în carlingă, pe ecran și în VR
        0 cm: înălțimea normală a ochilor în avion
options-section-vr-size = Dimensiunea cockpitului în VR
options-vr-size =
    .facts =
        Dimensiunea cockpitului (și a lumii) în cască
        100%: mărime naturală
options-section-updates = Actualizări
options-update-check = Caută versiuni noi
    .facts =
        Întreabă stealth-mission.com la fiecare pornire dacă există o versiune mai nouă
        Meniul principal o afișează. Nu se descarcă nimic
options-section-gif = Înregistrare GIF
options-gif-size = MĂRIME
options-gif-rate = CADRE
options-gif-scale-100 =
    .facts = Rezoluția completă a ferestrei: fișiere mari
options-gif-scale-25 =
    .facts = Fișiere mici
options-gif-rate-50 =
    .facts = Doar când jocul rulează la 100 fps sau mai mult (se captează un cadru din două)
options-gif-hint = F12 (dacă nu e reasignat) pornește și oprește; salvat în dosarul Imagini

## GRAFICĂ

options-section-rendering = Randare
options-shaders = Shadere
    .facts =
        Modern: umbrire direcțională discretă, ceață de distanță fină
        Clasic: umbrire plată
options-shadows = Umbre
    .facts =
        Modern: umbre solare în cockpit și în lume (consumă timp GPU)
        Clasic: fără umbre
options-point-lights = Lumini punctuale
    .facts =
        Modern: lumini ambientale ale cockpitului și ale afișajelor; exploziile, penele de fum și luminile pistei luminează scena
        Clasic: doar lumina soarelui și a cerului
options-time-of-day = Ora zilei
    .facts =
        Modern: soarele și luna se mișcă odată cu ceasul misiunii, cerul se întunecă și se luminează odată cu soarele; stele și faza lunii noaptea
        Modern: lumina lunii stabilește de la ce distanță vă văd piloții inamici noaptea (2 km pe o noapte fără lună, 4 km sub luna plină)
        Clasic: o schimbare lentă a culorilor și un soare fix
options-msaa = Anti-aliasing (MSAA)
    .facts =
        Margini netede: MSAA 4x, 2x în VR (consumă timp GPU)
        Oprit: margini dure de pixeli
options-section-display = Afișaj
options-fullscreen = Ecran complet
    .facts = Fereastra umple ecranul (și Alt Enter sau F11)
options-window-size = Dimensiunea ferestrei
    .facts =
        Dimensiunea ferestrei în pixeli în afara ecranului complet, păstrată pentru următoarea pornire. Lista conține dimensiunile care încap pe acest ecran
        Maxim: tot desktopul, fără a acoperi bara de activități
options-window-size-maximum = Maxim
options-window-size-forced = Dezactivată cât timp ecranul complet este activ
options-vsync = Sincronizare verticală
    .facts = Cadrele așteaptă reîmprospătarea ecranului: fără rupturi. Oprită: câte cadre desenează calculatorul
options-fps-cap = Limită de cadre
    .facts = Cel mult atâtea cadre pe secundă: mai puțină energie, căldură și zgomot (laptopuri)
options-fps-cap-off = Oprit
options-fps-cap-vr = În VR casca stabilește rata cadrelor
options-ui-scale = Dimensiunea meniurilor
    .facts = Dimensiunea meniurilor și ferestrelor, cât permite ecranul. 100%: dimensiunea lor
options-preset = Presetare
options-preset-low = Scăzut
    .facts = Umbrire clasică, nori simpli, fără efecte costisitoare: pentru calculatoare lente
options-preset-medium = Mediu
    .facts = Umbrire modernă, nori medii, fără netezire, ceață sau umbre de nori
options-preset-high = Ridicat
    .facts = Setările unui jucător nou: umbrire modernă, netezire, efecte pornite
options-preset-ultra = Ultra
    .facts = Totul pornit: umbre, lumini punctiforme, cei mai buni nori și toate efectele, 15 km de peisaj
options-preset-custom = (proprii)
options-detect = DETECTEAZĂ
    .facts = Măsoară rata cadrelor de la Ridicat și scade detaliile până când meniul merge fluent (câteva secunde)
options-reset = RESETEAZĂ FILA
    .facts = Setările acestei file revin la cele implicite (întreabă mai întâi)
options-reset-confirm = RESETEZI { $tab }?
    .text = Aceste setări revin la cele ale unui jucător nou. Limba, vocile și tastele rămân.
options-auto-detail = Detalii automate ale peisajului (VR)
    .facts =
        În cască, raza de afișare a orașelor, pădurilor și câmpurilor scade cât timp cadrele întârzie și crește la loc când rămâne timp
        Setările grafice rămân cele alese
options-sun-moon = Soare și lună
    .facts =
        Soarele pe cer ziua, luna și stelele noaptea
        Luna arată faza din data misiunii
options-scenery-distance = Distanța peisajului
    .facts = Localități îndepărtate: 7–30 km; câmpuri: 24–30 km. Distanțele copacilor rămân neschimbate. Detaliile automate VR pot reduce distanțele peisajului.
options-city-light-distance = Distanța luminilor urbane
    .facts = Lămpi stradale, ferestre și lumini de avertizare ale clădirilor, independent de distanța peisajului. Vremea poate limita vizibilitatea.
options-render-scale = Scară de randare
    .facts = Desenează vederea 3D la o rezoluție mai mică și o întinde pe fereastră: mai rapid pe plăci video slabe și ecrane cu rezoluție mare, puțin mai neclar. Meniurile rămân clare. Nu în VR.
options-render-scale-forced = Rezoluție completă cât timp Pixelize (Retro) este activ
options-cloud-quality = Nori
cloud-quality-auto = Auto
    .facts = Scăzută în VR, ridicată pe ecran; stabilește și detaliul exploziilor
cloud-quality-billboard = Billboard
    .facts = Smocuri plate orientate spre ochi în loc de nori volumetrici (cel mai rapid)
cloud-quality-polygon = Poligoane
    .facts = Poligoane cu umbrire plată, și cerul acoperit, fără cirus: ca în vechile simulatoare de zbor DOS
cloud-quality-low = Scăzută
    .facts = Nori grosieri la o treime din rezoluție (cel mai rapid)
cloud-quality-medium = Medie
    .facts = Jumătate din rezoluție, detalii mai fine
cloud-quality-high = Ridicată
    .facts = Rezoluție completă, cele mai fine detalii și umbră proprie (costă timp GPU)
cloud-quality-ultra = Ultra
    .facts = Strat noros, cumulus și furtuni ca volume prin care zbori (cel mai costisitor pentru GPU)

## SUNET

options-section-volume = Volum
options-volume-master = General
    .facts = Toate sunetele
options-volume-engine = Motor
    .facts = Motorul sau rotorul dumneavoastră și aeronavele auzite în jur
options-volume-effects = Efecte
    .facts = Arme, explozii, tren de aterizare, radio și restul
options-volume-warnings = Alarme
    .facts = Claxonul de angajare, avertizările radar și de rachetă, sirena de incendiu, tonurile Sidewinder
options-volume-rwr = RWR
    .facts = Tonurile de avertizare radar, ca parte a volumului alarmelor
options-section-rwr-tones = Tonuri de avertizare radar
rwr-tones-all = TOATE
    .facts = Un radar care vă iluminează, fiecare baleiaj care vă detectează, lansările de rachete
rwr-tones-detect = DOAR DETECȚIE
    .facts =
        Un ton când un radar vă detectează (din nou după ce radarele vă pierd o vreme)
        Și lansările de rachete
rwr-tones-launch = DOAR LANSĂRI
    .facts = Doar rachetele lansate asupra dumneavoastră
rwr-tones-off = OPRIT
    .facts = Niciun ton de avertizare radar (luminile și ecranele avertizează în continuare)
options-section-cockpit = Cockpit
options-low-pass = Filtru trece-jos motor
    .facts =
        În interiorul aeronavei motorul sună înfundat (carlinga și casca taie frecvențele înalte)
        Oprit: la fel ca în exterior

## COMENZI

options-section-bindings = Asignări
options-keys-joystick = TASTE ȘI JOYSTICK
    .facts =
        Taste pentru hartă, axe și butoane de joystick și HOTAS
        Salvate pentru zborurile următoare
options-mfd-panels = PANOURI MFD
    .facts =
        MFD-urile proprii: monitoare care arată afișajele cockpitului și butoanele lor
options-section-mouse-flight = Zbor cu mouse-ul
mouse-flight-relative = Relativ
    .facts = Mouse-ul mută un punct de comandă pe ecran: în mijloc zburați drept, mai departe virați mai repede
mouse-flight-absolute = Absolut
    .facts = Avionul se înclină și tanghează cât timp mouse-ul se mișcă și se oprește odată cu el
options-section-head-tracking = Urmărirea capului/ochilor
options-head-tracking = Urmărirea capului/ochilor
    .facts =
        Capul dumneavoastră întoarce și mută vederea în cockpit (desktop; în VR o face casca)
        Program de urmărire (OpenTrack...): ieșire FreeTrack sau UDP către 127.0.0.1 portul 4242
        Home: poziția curentă a capului devine centrul
options-tracking = Urmărire ({ $source })
options-no-tracker = Niciun tracker detectat: porniți programul de urmărire

## EFFECTS

options-section-effects = Efecte
options-section-retro = Retro
effect-shake = Scuturarea camerei
    .facts =
        Vederea se scutură la tragerea tunului, explozii apropiate, pierderea portanței, aterizări și pistă
        VR: cabina vibrează, capul rămâne nemișcat
effect-flashes = Fulgere de luptă
    .facts = Explozii de antiaeriană, explozii și lansări de rachete luminează o clipă norii, solul și cabina
effect-barrage = Baraj de noapte
    .facts =
        Război convențional noaptea: tunurile orașelor trag orbește cu trasoare în cer, proiectoarele le mătură
        Dronele inamice deasupra unui oraș sunt prinse de proiectoarele lui și atrag focul tunurilor lui
        Doar pentru aspect: bariera nu lovește nimic
effect-cockpit-night = Iluminarea de noapte a cabinei
    .facts =
        O lumină roșie slabă în cabină după lăsarea întunericului (albastru-verzui sub ochelari)
        Master caution pulsează chihlimbar peste panou cât timp o avertizare este activă
effect-cockpit-sky = Lumina cerului în cabină
    .facts =
        Cerul luminează cabina de sus, iar solul de jos, nu uniform
        Virajele și înclinările schimbă suprafețele care prind lumina
effect-cockpit-occlusion = Ocluzie ambientală în cabină
    .facts =
        Umbrește cabina acolo unde propriile piese ascund cerul: spațiul pentru picioare, sub parasolar
        Se calculează la încărcarea cabinei
effect-screen-glare = Lumina soarelui pe ecrane
    .facts =
        Soarele și cerul se reflectă în sticla ecranelor și decolorează imaginea
        La umbră, sub parasolar, rămân clare
effect-dial-glass = Sticla instrumentelor
    .facts =
        Soarele sclipește și cerul se reflectă în sticla instrumentelor
        Nu în umbra parasolarului
effect-nvg = Ochelari de vedere nocturnă
    .facts =
        Luminile puternice se revarsă în aureole, imaginea este mai granulată în întuneric
        Desktop: câmpul vizual rotund al ochelarilor
effect-snow = Zăpadă
    .facts = Deasupra nivelului de îngheț furtunile aduc zăpadă în loc de ploaie: jos în iarna nordică, sus vara
effect-mist = Ceață la sol
    .facts =
        Shadere moderne: ceața stă peste terenul jos și mare în zori, la amurg și noaptea
        Subțire în deșerturi, deloc în furtuni
effect-cloud-shadows = Umbrele norilor
    .facts = Shadere moderne: umbrele norilor pe solul de dedesubt
effect-ground-detail = Detaliile solului
    .facts =
        Shadere moderne: terenul plat își arată suprafața de aproape
        Rânduri de culturi pe câmpuri, smocuri în iarbă, granulație pe beton și asfalt
effect-city-lights = Luminile orașelor
    .facts =
        Shadere moderne: noaptea orașele sclipesc cu lumini blânde, cel mai dens în centre
        Clădirile înalte au ferestre luminate
effect-world-light = Iluminarea lumii
    .facts =
        Shadere moderne: soarele luminează lumea în propria culoare, cerul și solul umplu umbrele
        Vopseaua avioanelor strălucește și oglindește cerul, ceața strălucește spre soare
effect-glass = Reflexii în sticlă
    .facts =
        Shadere moderne: sticla oglindește cerul
        Carlingile, ferestrele și turnurile de sticlă prind sclipirea soarelui și a lunii
effect-water = Reflexii în apă
    .facts =
        Shadere moderne: marea și lacurile oglindesc cerul în valuri
        Lumina soarelui și a lunii sclipește pe apă
        În apa liniștită privită sub un unghi mic se oglindesc și navele, țărmul și aeronavele (desktop)
effect-ocean-waves = Ocean simulat
    .facts =
        Cu reflexii pe apă: valurile largului simulate din spectrul vântului
        Hulă adevărată în jurul avionului, navele și portavioanele se leagănă pe ea
        Oprit: marea încrețită mai ușoară, pentru Steam Frame și telefoane
effect-vapour = Vapori și curent de rotor
    .facts =
        La manevre strânse, dâre de vapori la vârfurile aripilor
        Aproape de viteza sunetului, un con de vapori învăluie avionul
        Un elicopter în zbor staționar jos ridică praf, sau spumă deasupra apei
        Vehiculele în mișcare ridică praf în urma lor
effect-polygon-explosions = Explozii poligonale
    .facts =
        Explozii mari din poligoane plate, ca în primele simulatoare 3D: foc galben și roșu, fum gri
        În locul celor volumetrice sau al norișorilor, indiferent de calitatea norilor
effect-night-sky = Cer de noapte
    .facts =
        din când în când stele căzătoare, stelele joase peste orizont scânteiază
        Aurora boreală peste Capul Nord
effect-vga = Culori VGA
    .facts = Aspectul din 1989 cu umbrire modernă: 256 de culori deodată, ca pe o placă VGA, în trepte plate în loc de treceri line
effect-scanlines = Linii de scanare
    .facts = Liniile de scanare ale unui monitor CRT (nu în VR)

## LANGUAGE NAMES

lang-name-en = engleză
lang-name-bg = bulgară
lang-name-zh-Hans = chineză (simplificată)
lang-name-hr = croată
lang-name-cs = cehă
lang-name-da = daneză
lang-name-nl = olandeză
lang-name-et = estonă
lang-name-fi = finlandeză
lang-name-fr = franceză
lang-name-de = germană
lang-name-el = greacă
lang-name-hu = maghiară
lang-name-id = indoneziană
lang-name-ga = irlandeză
lang-name-it = italiană
lang-name-ja = japoneză
lang-name-ko = coreeană
lang-name-lv = letonă
lang-name-lt = lituaniană
lang-name-mt = malteză
lang-name-pl = poloneză
lang-name-pt-BR = portugheză (Brazilia)
lang-name-ro = română
lang-name-ru = rusă
lang-name-sk = slovacă
lang-name-sl = slovenă
lang-name-es = spaniolă
lang-name-sv = suedeză
lang-name-uk = ucraineană

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Limba browserului: { $language }. Doriți să jucați în această limbă?
language-offer-yes = Da
language-offer-no = Nu
language-offer-never = Nu mai întreba
detail-benchmark-lowered = Detaliile grafice au fost reduse pentru a se potrivi cu rata de cadre a acestui dispozitiv. OPȚIUNI > GRAFICĂ le poate crește din nou.
effect-sunbeams = Raze de soare
    .facts = Fascicule de lumină solară prin golurile unui înnorat fragmentat
options-msaa-forced = Dezactivat cât timp pixelarea (retro) este activă
options-volume-radio = Radio
    .facts = Ceilalți jucători care vorbesc la radioul coop și ATC-ul vorbit
options-volume-atc = Voce ATC
    .facts = Apelurile ATC vorbite, ca parte a volumului radioului
options-volume-music = Muzică
    .facts = Muzica meniului principal
options-radio-ducking = Atenuare la radio
    .facts = Cât de mult scad motorul și efectele cât timp vorbește o voce la radio (ATC, coechipier, alți jucători). 0%: deloc
options-section-atc = ATC vorbit
options-section-radio = Radio coop
options-push-to-talk = Apasă și vorbește
    .facts =
        Țineți apăsată tasta de vorbit (Caps Lock sau un buton de joystick ori VR atribuit PTT) și toți jucătorii vă aud
        Microfonul se deschide la prima apăsare
options-mic-gain = AMPLIFICARE MIC.
    .facts =
        Cât de tare iese microfonul dvs.
        100%: așa cum este
options-mic-default = Implicit
options-voice-text-only = doar text
options-voices-line = Controlori: { $controllers }   Pilot: { $pilot }
options-voices = VOCI
    .facts =
        Descărcați voci pentru apelurile radio, ștergeți-le
        Alegeți vocile controlorilor și pe a dvs. și ascultați-le
options-voices-web = În browser doar text
options-radio-english = Mesaje radio în engleză
    .facts = Meniul radio și apelurile din panoul de mesaje în engleză, așa cum le rostesc vocile
options-tracking-mouse = Privire cu mouse-ul la tracking
    .facts =
        Activat: butonul drept al mouse-ului tot rotește și mărește vederea din cabină
        Dezactivat: cât timp trackerul transmite, butonul drept al mouse-ului nu face nimic în cabină
options-tracking-level = Vedere orizontală la tracking
    .facts =
        Activat: cât timp trackerul transmite, vederea înainte din cabină privește orizontal spre orizont
        Dezactivat: vederea înainte rămâne înclinată în jos spre panoul de bord
options-tracking-zoom = Zoom prin aplecare
    .facts =
        Pornit: aplecați-vă spre ecran pentru apropiere, înapoi pentru o vedere mai largă (aplecarea nu mai mută ochiul)
        Oprit: aplecarea mută ochiul în cabină
options-tracking-fov-default = Câmp vizual, centrat
options-tracking-fov-min = Câmp vizual, aplecat în față
options-tracking-fov-max = Câmp vizual, aplecat înapoi
options-atc = Controlul traficului aerian
    .facts =
        Apeluri radio ale turnului, apropierii și GCA pe aerodromurile aliate
        Autorizare de decolare, overhead break și talkdown pe nori joși sau vizibilitate slabă
        Ofițerul de semnalizare a apuntării de pe portavion: apelul „ball”, corecții și wave-off
options-pixel-block = Dimensiunea blocului de pixelare
    .facts = Latura unui bloc, în pixeli de ecran (2: fin, 5: grosier)
effect-pixelize = Pixelare
    .facts =
        Toată vederea 3D (teren, avioane, clădiri, cabină) în pixeli pătrați mari, ca pe un PC cu MS-DOS; meniurile și sfaturile rămân clare (nu în VR)
        Cursorul stabilește dimensiunea unui bloc, în pixeli de ecran (2: fin, 5: grosier)
        Antialiasing-ul este dezactivat cât timp este activă
        Cele patru comutatoare de sub ea lasă clare HUD-ul, cabina, MFD-urile, instrumentele și planșeta sau norii și cerul
effect-sharp-hud = Fără HUD
    .facts =
        Pixelare: HUD-ul (și afișajul căștii) este desenat clar peste imaginea pixelată, ca simbolurile sale subțiri să rămână lizibile
effect-sharp-cockpit = Fără cabină (butoane, comutatoare...)
    .facts =
        Pixelare: panoul, cadrul, scaunul, butoanele, comutatoarele, manșa și maneta de gaze ale cabinei sunt desenate clar
effect-sharp-gauges = Fără MFD-uri, instrumente și planșetă
    .facts =
        Pixelare: MFD-urile, orizontul artificial, instrumentele, becurile, afișajele, etichetele și planșeta sunt desenate clar
effect-sharp-sky = Fără nori și cer
    .facts =
        Pixelare: norii și cerul rămân netezi
options-needs-pixelize = Necesită Pixelare
options-needs-cockpit-lighting = Necesită Umbre sau Lumini punctuale
options-needs-shadows = Necesită Umbre
