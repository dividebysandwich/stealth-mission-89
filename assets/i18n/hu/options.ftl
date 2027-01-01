# A BEÁLLÍTÁSOK ablak (src/options.rs) és oldalai a repülés közbeni menüben.

options-title = BEÁLLÍTÁSOK
options-tab-game = JÁTÉK
options-tab-graphics = GRAFIKA
options-tab-sound = HANG
options-tab-controls = VEZÉRLÉS
options-footer = Mentve a következő repülésekhez; a realizmus kapcsolóit minden játékhoz külön kell megadni

## JÁTÉK

options-section-language = Nyelv
options-section-classic-modern = Klasszikus / Modern
options-hud = HUD
    .facts =
        Modern: nagy felbontású, zöld F-16-stílusú HUD NAV, AA és AG módokkal
        Klasszikus: a DOS-kor HUD-ja
options-avionics = Avionika
    .facts =
        Modern: F-16-stílusú MFD-oldalak bármelyik MFD-n (helyzetkép, HARM, célzópod, térkép, függesztmények) mozgatható kurzorral
        Klasszikus: térkép és TAC balra, kamera, WAY, WPN és ORD jobbra
options-flight-model = Repülési modell
    .facts =
        Modern: aerodinamikai repülési modell fly-by-wire vezérléssel: a botkormány a bólintási és orsózási sebességet parancsolja; elengedve az orr a helyén marad és a repülési pálya megmarad
        Klasszikus: DOS-kori repülési modell
options-section-flying = Repülés
options-auto-trim = Automatikus trim
    .facts =
        Elengedett botkormánynál a trim ott tartja a helyzetet, ahol hagyta
        Helikopterek: az orr nem emelkedik tovább a sebességgel; vadászgépek: kitrimmeli a sérült kormányfelületeket
        Kézi trim: Alt + nyílbillentyűk, az Alt + Home középre állítja
options-keep-time-accel = Időgyorsítás megtartása
    .facts =
        A gyorsítás már nem szakad meg, ha felfednek, fegyvert lősz ki, vagy lelőnek
        Csak a TIME gomb és a { KEY("TimeAccel") } / { KEY("TimeNormal") } változtatja meg
options-tooltips = Pilótafülke-tooltipek
    .facts = Mi a pilótafülke egy kezelőszerve vagy kijelzője, az egér alatt vagy VR-ban egy ujjhegynél
options-kill-cam = Találatkamera
    .facts = Néhány másodperc abból, amit a fegyvered elpusztított (nem alacsonyan, rád tartó rakétával és VR-ben sem)
options-hit-feedback = Találati visszajelzés
    .facts = Ha a fegyvered megsemmisít valamit: megerősítő hang, találati lista és egy rándulás a botkormányban, a VR-kontrollerekben vagy a gamepadben
options-player-labels = Játékosnevek
    .facts = Többjátékos: a többi pilóta neve a gépe fölött, bármilyen távolságból
options-unit-icons = Egységikonok
    .facts = Jelek a látható repülőgépek, járművek és hajók fölött: mi az, típus, távolság (km), kék a miénk, piros az ellenségé. A névcímkék mérete adja a méretüket
options-label-size =
    .facts =
        A játékosnevek mérete
        50%: alapértelmezett
options-seat-height = Ülésmagasság
    .facts =
        Milyen magasan ülsz a pilótafülkében, a képernyőn és VR-ben
        0 cm: a gép szokásos szemmagassága
options-section-vr-size = VR pilótafülke mérete
options-vr-size =
    .facts =
        A pilótafülke (és a világ) mérete a headsetben
        100%: valódi méret
options-section-updates = Frissítések
options-update-check = Új verziók keresése
    .facts =
        Minden indításkor megkérdezi a stealth-mission.com oldalt, van-e újabb verzió
        A főmenü jelzi. Semmi sem töltődik le
options-section-gif = GIF-felvétel
options-gif-size = MÉRET
options-gif-rate = KÉPKOCKA
options-gif-scale-100 =
    .facts = Az ablak teljes felbontása: nagy fájlok
options-gif-scale-25 =
    .facts = Kis fájlok
options-gif-rate-50 =
    .facts = Csak ha a játék 100 fps-sel vagy gyorsabban fut (minden második képkocka kerül rögzítésre)
options-gif-hint = F12 (ha nincs átállítva) indítja és leállítja; a Képek mappába menti

## GRAFIKA

options-section-rendering = Megjelenítés
options-shaders = Shaderek
    .facts =
        Modern: finom irányított árnyalás, lágy távolsági köd
        Klasszikus: lapos árnyalás
options-shadows = Árnyékok
    .facts =
        Modern: napárnyékok a pilótafülkében és a világban (GPU-időbe kerül)
        Klasszikus: nincsenek árnyékok
options-point-lights = Pontfények
    .facts =
        Modern: a pilótafülke és a kijelzők megvilágítása; a robbanások, füstoszlopok és kifutópálya-fények megvilágítják a jelenetet
        Klasszikus: csak nap- és égbolt-fény
options-time-of-day = Napszak
    .facts =
        Modern: a nap és a hold a küldetés órájával mozog, az égbolt a nappal sötétedik és világosodik; éjjel csillagok és a hold fázisa
        Modern: a holdfény szabja meg, milyen messziről látják Önt az ellenséges pilóták éjjel (2 km holdtalan éjszakán, 4 km teliholdnál)
        Klasszikus: lassú színváltozás és rögzített nap
options-msaa = Élsimítás (MSAA)
    .facts =
        Sima élek: 4x MSAA, VR-ban 2x (GPU-időbe kerül)
        Kikapcsolva: kemény pixelélek
options-section-display = Megjelenítés
options-fullscreen = Teljes képernyő
    .facts = Az ablak kitölti a képernyőt (Alt Enter vagy F11 is)
options-window-size = Ablakméret
    .facts =
        Az ablak mérete képpontban, ha nem teljes képernyős; a következő indításra is megmarad. A listában az erre a képernyőre ráférő méretek vannak
        Maximum: a teljes asztal, a tálca eltakarása nélkül
options-window-size-maximum = Maximum
options-window-size-forced = Kikapcsolva, amíg a teljes képernyő be van kapcsolva
options-vsync = Függőleges szinkron
    .facts = A képkockák megvárják a képernyő frissítését: nincs szakadás. Ki: annyi képkocka, amennyit a gép rajzol
options-fps-cap = Képkockasebesség-korlát
    .facts = Legfeljebb ennyi képkocka másodpercenként: kevesebb áram, hő és ventilátorzaj (laptopok)
options-fps-cap-off = Ki
options-fps-cap-vr = VR-ben a headset szabja meg a képkockasebességet
options-ui-scale = Menük mérete
    .facts = A menük és ablakok mérete, amennyire a képernyőn elfér. 100%: a saját méretük
options-preset = Előbeállítás
options-preset-low = Alacsony
    .facts = Klasszikus árnyékolás, egyszerű felhők, drága effektek nélkül: lassú gépekhez
options-preset-medium = Közepes
    .facts = Modern árnyékolás, közepes felhők, élsimítás, pára és felhőárnyék nélkül
options-preset-high = Magas
    .facts = Egy új játékos beállításai: modern árnyékolás, élsimítás, effektek bekapcsolva
options-preset-ultra = Ultra
    .facts = Minden bekapcsolva: árnyékok, pontfények, a legjobb felhők és minden effekt, 15 km táj
options-preset-custom = (saját)
options-detect = FELISMERÉS
    .facts = Méri a gép képkockasebességét a Magastól, és csökkenti a részleteket, amíg a menü simán nem fut (néhány másodperc)
options-reset = LAP VISSZAÁLLÍTÁSA
    .facts = A lap beállításai vissza az alapértékekre (előbb rákérdez)
options-reset-confirm = { $tab } VISSZAÁLLÍTÁSA?
    .text = Ezek a beállítások egy új játékoséra állnak vissza. A nyelv, a hangok és a billentyűk maradnak.
options-auto-detail = Automatikus tájdetail (VR)
    .facts =
        A headsetben a városok, erdők és mezők látótávolsága csökken, amíg a képkockák késnek, és visszanő, ha van tartalék idő
        A grafikai beállítások a választottak maradnak
options-sun-moon = Nap és hold
    .facts =
        Nappal a nap az égen, éjjel a hold és a csillagok
        A hold a küldetés fázisát mutatja
options-scenery-distance = Táj megjelenítési távolsága
    .facts = Távoli települések: 7–30 km; szántóföldek: 24–30 km. A fák távolságai változatlanok. Az automatikus VR-részletesség csökkentheti a táj távolságait.
options-city-light-distance = Városi fények távolsága
    .facts = Utcai lámpák, ablakok és épületek jelzőfényei, a táj távolságától függetlenül. Az időjárás korlátozhatja a látótávolságot.
options-render-scale = Renderelési arány
    .facts = A 3D nézetet kisebb felbontásban rajzolja, és az ablakra nyújtja: gyorsabb gyenge videokártyákon és nagy felbontású kijelzőkön, kicsit elmosódottabb. A menük élesek maradnak. VR-ben nem.
options-render-scale-forced = Teljes felbontás, amíg a Pixelize (Retró) be van kapcsolva
options-cloud-quality = Felhők
cloud-quality-auto = Auto
    .facts = Alacsony VR-ben, magas a képernyőn; a robbanások részletességét is meghatározza
cloud-quality-billboard = Billboard
    .facts = A szem felé forduló lapos felhőpamacsok térfogati felhők helyett (leggyorsabb)
cloud-quality-polygon = Poligonok
    .facts = Egyszínű lapokból álló poligonok, a borult ég is, pehelyfelhők nélkül: mint a régi DOS-os repülőszimulátorokban
cloud-quality-low = Alacsony
    .facts = Durva felhők harmad felbontásban (leggyorsabb)
cloud-quality-medium = Közepes
    .facts = Fél felbontás, finomabb részletek
cloud-quality-high = Magas
    .facts = Teljes felbontás, legfinomabb részletek és saját árnyék (GPU-időbe kerül)
cloud-quality-ultra = Ultra
    .facts = Felhőréteg, gomolyfelhők és zivatarfelhők átrepülhető térfogatként (a legtöbb GPU-időbe kerül)

## HANG

options-section-volume = Hangerő
options-volume-master = Fő
    .facts = Minden hang
options-volume-engine = Hajtómű
    .facts = A saját hajtóműve vagy rotorja, és az Ön körül hallható gépek
options-volume-effects = Effektek
    .facts = Fegyverek, robbanások, futó, rádió és a többi
options-volume-warnings = Figyelmeztetések
    .facts = Átesési kürt, radar- és rakétafigyelmeztetések, a tűzjelző szirénája, a Sidewinder hangjai
options-volume-rwr = RWR
    .facts = A radarfigyelmeztető hangok, a figyelmeztetések hangerejének részeként
options-section-rwr-tones = Radarfigyelmeztető hangok
rwr-tones-all = MIND
    .facts = Egy radar, amely megvilágít, minden pásztázás, amely észlel, rakétaindítások
rwr-tones-detect = CSAK ÉSZLELÉS
    .facts =
        Egy hang, amikor egy radar észlel (újra, miután a radarok egy időre elengedtek)
        És a rakétaindítások
rwr-tones-launch = CSAK INDÍTÁSOK
    .facts = Csak a rád indított rakéták
rwr-tones-off = KI
    .facts = Nincs radarfigyelmeztető hang (a lámpák és a kijelzők továbbra is figyelmeztetnek)
options-section-cockpit = Pilótafülke
options-low-pass = Hajtómű aluláteresztő szűrő
    .facts =
        A gép belsejében a hajtómű tompán szól (a kabinfedél és a sisak levágja a magasakat)
        Kikapcsolva: ugyanaz, mint kint

## VEZÉRLÉS

options-section-bindings = Kiosztások
options-keys-joystick = BILLENTYŰK ÉS JOYSTICK
    .facts =
        A billentyűk, a joystick és a HOTAS tengelyeinek és gombjainak kiosztása
        Mentve a következő repülésekhez
options-mfd-panels = MFD PANELEK
    .facts =
        Saját MFD-k: a pilótafülke kijelzőit mutató monitorok és a gombjaik
options-section-mouse-flight = Repülés egérrel
mouse-flight-relative = Relatív
    .facts = Az egér egy kormánypontot mozgat a képernyőn: középen egyenesen repül, kijjebb gyorsabban fordul
mouse-flight-absolute = Abszolút
    .facts = A gép addig dől és bólint, amíg az egér mozog, és vele együtt megáll
options-section-head-tracking = Fej- és szemkövetés
options-head-tracking = Fej-/szemkövetés
    .facts =
        A feje elfordítja és mozgatja a nézetet a pilótafülkében (asztali gépen; VR-ban a headset teszi)
        Követőprogram (OpenTrack...): FreeTrack kimenet, vagy UDP a 127.0.0.1 címre, 4242-es porton
        Home: a fej jelenlegi helyzete lesz a középpont
options-tracking = Követés ({ $source })
options-no-tracker = Nem érkezik követőjel: indítsa el a követőprogramot

## EFFECTS

options-section-effects = Effektek
options-section-retro = Retro
effect-shake = Kamerarázkódás
    .facts =
        A nézet remeg az ágyútűztől, a közeli robbanásoktól, átesésektől, földetérésektől és a kifutótól
        VR: a pilótafülke vibrál, a fejed nyugodt marad
effect-flashes = Harci villanások
    .facts = Légvédelmi lövedékrobbanások, robbanások és rakétakilövések egy pillanatra megvilágítják a felhőket, a talajt és a pilótafülkét
effect-barrage = Éjszakai záróvonal
    .facts =
        Hagyományos háború éjjel: a városok ágyúi vakon nyomjelzőt lőnek az égre, fényszórók pásztázzák
        A város fölötti ellenséges drónokat elkapják a fényszórói, és magukra vonják az ágyúi tüzét
        Csak a látvány kedvéért: a zárótűz semmit sem talál
effect-cockpit-night = Éjszakai pilótafülke-világítás
    .facts =
        Halvány vörös fény a pilótafülkében sötétedés után (kékeszöld a szemüveg alatt)
        A master caution borostyánsárgán pulzál a panel fölött, amíg figyelmeztetés aktív
effect-cockpit-sky = Égbolt fénye a pilótafülkében
    .facts =
        Az ég felülről, a talaj alulról világítja meg a pilótafülkét, nem egyenletesen
        Fordulóban és bedöntéskor változik, mely felületekre esik a fény
effect-cockpit-occlusion = Környezeti takarás a pilótafülkében
    .facts =
        Árnyékolja a fülkét, ahol a saját részei eltakarják az eget: a lábtér, a műszerfal ellenzője alatt
        A pilótafülke betöltésekor számolódik
effect-screen-glare = Napfény a kijelzőkön
    .facts =
        A nap és az ég tükröződik a kijelzők üvegén, és kifakítja a képet
        Árnyékban, az ellenző alatt tiszták maradnak
effect-dial-glass = Műszerüveg
    .facts =
        A nap megcsillan, és az ég tükröződik a műszerek fedőüvegén
        Az ellenző árnyékában nem
effect-nvg = Éjjellátó szemüveg
    .facts =
        Az erős fények glóriává dagadnak, a kép szemcsésebb sötétben
        Asztali: a szemüveg kerek látómezeje
effect-snow = Hó
    .facts = A fagypont fölött a viharok esők helyett havat hoznak: északi télen alacsonyan, nyáron magasan
effect-mist = Talajköd
    .facts =
        Modern shaderek: köd fekszik az alacsony terep és a tenger fölött hajnalban, alkonyatkor és éjjel
        Vékony a sivatagokban, viharban nincs
effect-cloud-shadows = Felhőárnyékok
    .facts = Modern shaderek: a felhők árnyéka az alatta lévő talajon
effect-ground-detail = Talajrészletek
    .facts =
        Modern árnyalók: a sík talaj közelről megmutatja a felszínét
        Vetéssorok a földeken, csomók a fűben, szemcsézettség a betonon és az aszfalton
effect-city-lights = Városi fények
    .facts =
        Modern árnyalók: éjjel a városok lágy fényekkel csillognak, a központokban a legsűrűbben
        A magas épületeken kivilágított ablakok látszanak
effect-world-light = Világ megvilágítása
    .facts =
        Modern árnyalók: a nap a saját színében világítja meg a világot, az ég és a talaj kitölti az árnyékot
        A repülőgépek festése csillog és tükrözi az eget, a pára a nap felé izzik
effect-glass = Üvegtükröződés
    .facts =
        Modern árnyalók: az üveg tükrözi az eget
        A kabintetők, ablakok és üvegtornyok megcsillantják a nap és a hold fényét
effect-water = Víztükröződés
    .facts =
        Modern árnyalók: a tenger és a tavak hullámai tükrözik az eget
        A nap és a hold fénye csillog a vízen
        Nyugodt vízben, lapos szögből nézve a hajók, a part és a repülőgépek is tükröződnek (asztali gép)
effect-ocean-waves = Szimulált óceán
    .facts =
        Vízi tükröződéssel: a nyílt tenger hullámai a szél spektrumából szimulálva
        Valódi hullámzás a gép körül, a hajók és repülőgép-hordozók ringanak rajta
        Ki: a könnyebb fodrozódó tenger, Steam Frame-re és telefonokra
effect-vapour = Pára és rotorleáramlás
    .facts =
        Éles manővereknél párafátyol a szárnyvégeken
        A hangsebesség közelében párakúp öleli körül a gépet
        Az alacsonyan függő helikopter port ver fel, víz fölött permetet
        A mozgó járművek port vernek fel maguk mögött
effect-polygon-explosions = Poligonos robbanások
    .facts =
        Nagy robbanások lapos poligonokból, mint az első 3D-s szimulátorokban: sárga és vörös tűz, szürke füst
        A térfogati robbanások vagy a füstpamacsok helyett, a felhők minőségétől függetlenül
effect-night-sky = Éjszakai égbolt
    .facts =
        Néha hullócsillagok, a horizont fölötti alacsony csillagok pislákolnak
        A sarki fény az Északi-fok fölött
effect-vga = VGA-színek
    .facts = Az 1989-es megjelenés modern árnyalással: egyszerre 256 szín, mint egy VGA-kártyánál, lágy átmenetek helyett egyszínű lépcsőkben
effect-scanlines = Pásztázó sorok
    .facts = Egy CRT monitor pásztázó sorai (VR-ban nem)

## LANGUAGE NAMES

lang-name-en = angol
lang-name-bg = bolgár
lang-name-zh-Hans = kínai (egyszerűsített)
lang-name-hr = horvát
lang-name-cs = cseh
lang-name-da = dán
lang-name-nl = holland
lang-name-et = észt
lang-name-fi = finn
lang-name-fr = francia
lang-name-de = német
lang-name-el = görög
lang-name-hu = magyar
lang-name-id = indonéz
lang-name-ga = ír
lang-name-it = olasz
lang-name-ja = japán
lang-name-ko = koreai
lang-name-lv = lett
lang-name-lt = litván
lang-name-mt = máltai
lang-name-pl = lengyel
lang-name-pt-BR = portugál (brazil)
lang-name-ro = román
lang-name-ru = orosz
lang-name-sk = szlovák
lang-name-sl = szlovén
lang-name-es = spanyol
lang-name-sv = svéd
lang-name-uk = ukrán

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = A böngésző nyelve: { $language }. Ezen a nyelven szeretnél játszani?
language-offer-yes = Igen
language-offer-no = Nem
language-offer-never = Ne kérdezd újra
detail-benchmark-lowered = A grafikai részletesség csökkent, hogy illeszkedjen az eszköz képfrissítéséhez. A BEÁLLÍTÁSOK > GRAFIKA menüben újra növelhető.
effect-sunbeams = Napsugarak
    .facts = Napfénynyalábok egy szakadozott felhőzet résein át
options-msaa-forced = Kikapcsolva, amíg a pixelesítés (retro) be van kapcsolva
options-volume-radio = Rádió
    .facts = A többi játékos, aki a koop rádión beszél, és a beszélt ATC
options-volume-atc = ATC hang
    .facts = A beszélt ATC-hívások, a rádió hangerejének részeként
options-volume-music = Zene
    .facts = A főmenü zenéje
options-radio-ducking = Rádió alatti halkítás
    .facts = Mennyire halkul a hajtómű és az effektek, amíg hang szól a rádióban (ATC, kísérő, más játékosok). 0%: egyáltalán nem
options-section-atc = Beszélt ATC
options-section-radio = Koop rádió
options-push-to-talk = Nyomd és beszélj
    .facts =
        Tartsd lenyomva a beszédgombot (Caps Lock, vagy egy PTT-hez rendelt joystick- vagy VR-gomb), és minden játékos hall téged
        A mikrofon az első megnyomáskor nyílik meg
options-mic-gain = MIKROFON ERŐSÍTÉS
    .facts =
        Mennyire hangosan szól a mikrofonod
        100%: úgy, ahogy van
options-mic-default = Alapértelmezett
options-voice-text-only = csak szöveg
options-voices-line = Irányítók: { $controllers }   Pilóta: { $pilot }
options-voices = HANGOK
    .facts =
        Hangok letöltése a rádióhívásokhoz, törlésük
        Az irányítók és a saját hang kiválasztása, meghallgatása
options-voices-web = A böngészőben csak szöveg
options-radio-english = Rádióüzenetek angolul
    .facts = A rádiómenü és a rádióforgalom az üzenőpanelen angolul, ahogy a hangok mondják
options-tracking-mouse = Egérrel nézelődés követéskor
    .facts =
        Be: a jobb egérgomb továbbra is forgatja és nagyítja a pilótafülke nézetét
        Ki: amíg a követő küld, a jobb egérgomb nem csinál semmit a pilótafülkében
options-tracking-level = Vízszintes nézet követéskor
    .facts =
        Be: amíg a követő küld, a pilótafülke előre nézete vízszintesen a horizontra néz
        Ki: az előre nézet lefelé, a műszerfal felé döntve marad
options-tracking-zoom = Nagyítás előrehajlással
    .facts =
        Be: a képernyő felé hajolva nagyít, hátradőlve tágítja a képet (a hajlás már nem mozgatja a szemet)
        Ki: a hajlás mozgatja a szemet a pilótafülkében
options-tracking-fov-default = Látómező, középen
options-tracking-fov-min = Látómező, előrehajolva
options-tracking-fov-max = Látómező, hátradőlve
options-atc = Légiforgalmi irányítás
    .facts =
        Torony-, megközelítési és GCA rádióhívások a baráti repülőtereken
        Felszállási engedély, overhead break és talkdown alacsony felhőzetnél vagy rossz látásnál
        A repülőgép-hordozó leszállásirányító tisztje: ball-hívás, korrekciók és wave-off
options-pixel-block = A pixelesítés blokkmérete
    .facts = Egy blokk oldala képernyőpixelben (2: finom, 5: durva)
effect-pixelize = Pixelesítés
    .facts =
        A teljes 3D nézet (terep, repülőgépek, épületek, pilótafülke) nagy négyzet alakú pixelekkel, mint egy MS-DOS-os PC-n; a menük és a súgók éles marad (VR-ban nem)
        A csúszka a blokk méretét állítja képernyőpixelben (2: finom, 5: durva)
        Az élsimítás ki van kapcsolva, amíg be van kapcsolva
        Az alatta lévő négy kapcsoló élesen hagyja a HUD-ot, a pilótafülkét, az MFD-ket, a műszereket és a Kneeboardot vagy a felhőket és az eget
effect-sharp-hud = HUD nélkül
    .facts =
        Pixelesítés: A HUD (és a sisakkijelző) élesen jelenik meg a pixelesített kép felett, így vékony jelei olvashatók maradnak
effect-sharp-cockpit = Pilótafülke nélkül (gombok, kapcsolók...)
    .facts =
        Pixelesítés: A pilótafülke panelje, kerete, ülése, gombjai, kapcsolói, botkormánya és gázkarja élesen jelenik meg
effect-sharp-gauges = MFD-k, műszerek és Kneeboard nélkül
    .facts =
        Pixelesítés: Az MFD-k, a műhorizont, a műszerek, a lámpák, a kijelzések, a feliratok és a Kneeboard élesen jelennek meg
effect-sharp-sky = Felhők és ég nélkül
    .facts =
        Pixelesítés: A felhők és az ég simák maradnak
options-needs-pixelize = Pixelesítést igényel
options-needs-cockpit-lighting = Árnyékokat vagy pontfényeket igényel
options-needs-shadows = Árnyékokat igényel
