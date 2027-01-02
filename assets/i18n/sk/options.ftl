# Okno MOŽNOSTI (src/options.rs) a jeho stránky v ponuke za letu.

options-title = MOŽNOSTI
options-tab-game = HRA
options-tab-graphics = GRAFIKA
options-tab-sound = ZVUK
options-tab-controls = OVLÁDANIE
options-footer = Uložené pre ďalšie lety; prepínače realizmu sa volia pri každej hre

## HRA

options-section-language = Jazyk
options-section-classic-modern = Klasický / Moderný
options-hud = HUD
    .facts =
        Moderný: zelený HUD s vysokým rozlíšením v štýle F-16 s režimami NAV, AA a AG
        Klasický: HUD z čias DOSu
options-avionics = Avionika
    .facts =
        Moderný: formáty MFD v štýle F-16 na ktoromkoľvek MFD (situačný displej, HARM, zameriavacia gondola, mapa, výzbroj) s posuvným kurzorom
        Klasický: mapa a TAC vľavo, kamera, WAY, WPN a ORD vpravo
options-flight-model = Model letu
    .facts =
        Moderný: aerodynamický model letu s fly-by-wire: stick riadi rýchlosť klopenia a klonenia; po uvoľnení nos zostane na mieste a dráha letu sa drží
        Klasický: model letu z čias DOSu
options-section-flying = Pilotovanie
options-auto-trim = Automatický trim
    .facts =
        S uvoľneným stickom trim drží polohu, v akej ste ho nechali
        Vrtuľníky: nos sa už nedvíha s rýchlosťou; prúdové lietadlá: vytrimuje poškodené kormidlá
        Ručný trim: Alt + šípky, Alt + Home ho vycentruje
options-keep-time-accel = Zachovať zrýchlenie času
    .facts =
        Zrýchlenie sa už nevypne, keď vás odhalia, vypustíte zbraň alebo vás zostrelia
        Zmení ho len tlačidlo TIME a { KEY("TimeAccel") } / { KEY("TimeNormal") }
options-tooltips = Tooltipy v kokpite
    .facts = Čo je ovládací prvok alebo displej kokpitu, pod myšou alebo prstom vo VR
options-kill-cam = Kamera zásahu
    .facts = Niekoľko sekúnd toho, čo vaša zbraň zničila (nie nízko, s raketou na vás ani vo VR)
options-hit-feedback = Odozva zásahu
    .facts = Keď tvoja zbraň niečo zničí: potvrdzovací tón, zoznam zničených cieľov a trhnutie knipla, VR ovládačov alebo gamepadu
options-player-labels = Mená hráčov
    .facts = Hra viacerých hráčov: mená ostatných pilotov nad ich lietadlami, na akúkoľvek vzdialenosť
options-unit-icons = Ikony jednotiek
    .facts = Značky nad viditeľnými lietadlami, vozidlami a loďami: čo to je, typ, vzdialenosť (km), modré naše, červené nepriateľské. Veľkosť menoviek určuje aj ich veľkosť
options-label-size =
    .facts =
        Veľkosť mien hráčov
        50 %: predvolená
options-seat-height = Výška sedadla
    .facts =
        Ako vysoko sedíte v kokpite, na obrazovke aj vo VR
        0 cm: bežná výška očí v lietadle
options-section-vr-size = Veľkosť kokpitu vo VR
options-vr-size =
    .facts =
        Veľkosť kokpitu (a sveta) v headsete
        100 %: v životnej veľkosti
options-section-updates = Aktualizácie
options-update-check = Kontrolovať nové verzie
    .facts =
        Pri každom spustení sa opýta stealth-mission.com, či existuje novšia verzia
        Hlavná ponuka ju zobrazí. Nič sa nesťahuje
options-section-gif = Nahrávanie GIF
options-gif-size = VEĽKOSŤ
options-gif-rate = SNÍMKY
options-gif-scale-100 =
    .facts = Plné rozlíšenie okna: veľké súbory
options-gif-scale-25 =
    .facts = Malé súbory
options-gif-rate-50 =
    .facts = Len keď hra beží na 100 fps a viac (zachytený je každý druhý snímok)
options-gif-hint = F12 (ak nie je premapovaná) spúšťa a zastavuje; uložené v priečinku Obrázky

## GRAFIKA

options-section-rendering = Vykresľovanie
options-shaders = Shadery
    .facts =
        Moderný: jemné smerové tieňovanie, plynulá hmla vo vzdialenosti
        Klasický: ploché tieňovanie
options-shadows = Tiene
    .facts =
        Moderný: tiene od slnka v kokpite a vo svete (stojí výkon GPU)
        Klasický: bez tieňov
options-point-lights = Bodové svetlá
    .facts =
        Moderný: osvetlenie kokpitu a displejov; výbuchy, dymové chvosty a svetlá dráhy osvetľujú scénu
        Klasický: iba svetlo slnka a oblohy
options-time-of-day = Denná doba
    .facts =
        Moderný: slnko a mesiac sa pohybujú podľa hodín misie, obloha tmavne a rozjasňuje sa so slnkom; v noci hviezdy a fáza mesiaca
        Moderný: mesačné svetlo určuje, odkiaľ vás v noci vidia nepriateľskí piloti (2 km bez mesiaca, 4 km za splnu)
        Klasický: pomalá zmena farieb a pevné slnko
options-msaa = Vyhladzovanie hrán (MSAA)
    .facts =
        Hladké hrany: 4x MSAA, vo VR 2x (stojí výkon GPU)
        Vyp: tvrdé pixelové hrany
options-section-display = Zobrazenie
options-fullscreen = Celá obrazovka
    .facts = Okno vyplní obrazovku (aj Alt Enter alebo F11)
options-window-size = Veľkosť okna
    .facts =
        Veľkosť okna v pixeloch mimo celej obrazovky, zapamätaná pre ďalšie spustenie. Zoznam obsahuje veľkosti, ktoré sa zmestia na túto obrazovku
        Maximum: celá plocha bez zakrytia panela úloh
options-window-size-maximum = Maximum
options-window-size-forced = Vypnuté, kým je celá obrazovka zapnutá
options-vsync = Vertikálna synchronizácia
    .facts = Snímky čakajú na obnovenie obrazovky: bez trhania. Vypnuté: toľko snímok, koľko počítač vykreslí
options-fps-cap = Obmedzenie snímkovej frekvencie
    .facts = Najviac snímok za sekundu: menej energie, tepla a hluku ventilátora (notebooky)
options-fps-cap-off = Vypnuté
options-fps-cap-vr = Vo VR určuje snímkovú frekvenciu headset
options-ui-scale = Veľkosť ponúk
    .facts = Veľkosť ponúk a okien, pokiaľ má obrazovka miesto. 100 %: ich vlastná veľkosť
options-preset = Predvoľba
options-preset-low = Nízke
    .facts = Klasické tieňovanie, jednoduché mraky, bez náročných efektov: pre pomalé počítače
options-preset-medium = Stredné
    .facts = Moderné tieňovanie, stredné mraky, bez vyhladzovania, hmly a tieňov mrakov
options-preset-high = Vysoké
    .facts = Nastavenia nového hráča: moderné tieňovanie, vyhladzovanie, efekty zapnuté
options-preset-ultra = Ultra
    .facts = Všetko zapnuté: tiene, bodové svetlá, najlepšie mraky a všetky efekty, 15 km krajiny
options-preset-custom = (vlastné)
options-detect = ZISTIŤ
    .facts = Zmeria snímkovú frekvenciu od Vysokých a zníži detaily, kým ponuka nebeží plynulo (pár sekúnd)
options-reset = OBNOVIŤ KARTU
    .facts = Nastavenia tejto karty späť na predvolené (najprv sa opýta)
options-reset-confirm = OBNOVIŤ { $tab }?
    .text = Tieto nastavenia sa vrátia na stav nového hráča. Jazyk, hlasy a klávesy zostanú.
options-auto-detail = Automatický detail krajiny (VR)
    .facts =
        V headsete sa dosah miest, lesov a polí zmenšuje, kým snímky meškajú, a vracia sa, keď je čas nazvyš
        Nastavenia grafiky zostávajú, ako ste ich zvolili
options-sun-moon = Slnko a mesiac
    .facts =
        Slnko na oblohe cez deň, mesiac a hviezdy v noci
        Mesiac ukazuje fázu v čase misie
options-scenery-distance = Vzdialenosť scenérie
    .facts = Vzdialené sídla: 7–30 km; polia: 24–30 km. Vzdialenosti stromov sa nemenia. Automatické detaily vo VR môžu skrátiť vzdialenosti scenérie.
options-city-light-distance = Vzdialenosť mestských svetiel
    .facts = Pouličné lampy, okná a výstražné svetlá budov nezávisle od vzdialenosti scenérie. Počasie môže obmedziť viditeľnosť.
options-render-scale = Mierka vykresľovania
    .facts = Vykresľuje 3D pohľad v nižšom rozlíšení a roztiahne ho na okno: rýchlejšie na slabých grafických kartách a obrazovkách s vysokým rozlíšením, o niečo rozmazanejšie. Ponuky zostávajú ostré. Nie vo VR.
options-render-scale-forced = Plné rozlíšenie, kým je zapnuté Pixelize (Retro)
options-cloud-quality = Oblaky
cloud-quality-auto = Auto
    .facts = Nízka vo VR, vysoká na obrazovke; určuje aj podrobnosť výbuchov
cloud-quality-billboard = Billboardy
    .facts = Ploché obláčiky natočené k oku namiesto objemových oblakov (najrýchlejšie)
cloud-quality-polygon = Polygóny
    .facts = Plocho tieňované polygóny, aj zamračená obloha, bez cirov: ako v starých leteckých simulátoroch pre DOS
cloud-quality-low = Nízka
    .facts = Hrubé oblaky v tretinovom rozlíšení (najrýchlejšie)
cloud-quality-medium = Stredná
    .facts = Polovičné rozlíšenie, jemnejšie detaily
cloud-quality-high = Vysoká
    .facts = Plné rozlíšenie, najjemnejšie detaily a vlastný tieň (stojí čas GPU)
cloud-quality-ultra = Ultra
    .facts = Oblačná vrstva, kopy aj búrkové oblaky ako objemy, ktorými sa dá preletieť (najnáročnejšie na GPU)

## ZVUK

options-section-volume = Hlasitosť
options-volume-master = Celková
    .facts = Všetky zvuky
options-volume-engine = Motor
    .facts = Váš motor alebo rotor a lietadlá počuteľné vo vašom okolí
options-volume-effects = Efekty
    .facts = Zbrane, výbuchy, podvozok, rádio a zvyšok
options-volume-warnings = Výstrahy
    .facts = Húkačka pádu, výstrahy radaru a rakiet, požiarna siréna, tóny Sidewindera
options-volume-rwr = RWR
    .facts = Tóny radarovej výstrahy, ako časť hlasitosti výstrah
options-section-rwr-tones = Tóny radarovej výstrahy
rwr-tones-all = VŠETKY
    .facts = Radar, ktorý vás ožaruje, každé otočenie, ktoré vás odhalí, odpaly rakiet
rwr-tones-detect = LEN ODHALENIE
    .facts =
        Jeden tón, keď vás radar odhalí (znova, keď vás radary na chvíľu stratia)
        A odpaly rakiet
rwr-tones-launch = LEN ODPALY
    .facts = Len rakety odpálené na vás
rwr-tones-off = VYP
    .facts = Žiadne tóny radarovej výstrahy (kontrolky a displeje stále varujú)
options-section-cockpit = Kokpit
options-low-pass = Dolná prepusť motora
    .facts =
        Vo vnútri lietadla znie motor tlmene (kabína a prilba odfiltrujú výšky)
        Vyp: rovnako ako vonku

## OVLÁDANIE

options-section-bindings = Priradenia
options-keys-joystick = KLÁVESY A JOYSTICK
    .facts =
        Mapovanie klávesov, osí a tlačidiel joysticku a HOTAS
        Uložené pre ďalšie lety
options-mfd-panels = PANELY MFD
    .facts =
        Vaše vlastné MFD: monitory zobrazujúce displeje kokpitu a ich tlačidlá
options-section-mouse-flight = Let myšou
mouse-flight-relative = Relatívny
    .facts = Myš posúva riadiaci bod na obrazovke: v strede letíte rovno, ďalej od stredu zatáčate rýchlejšie
mouse-flight-absolute = Absolútny
    .facts = Lietadlo sa nakláňa a klopí, kým sa myš pohybuje, a zastaví sa s ňou
options-section-head-tracking = Sledovanie hlavy/očí
options-head-tracking = Sledovanie hlavy/očí
    .facts =
        Hlava otáča a posúva pohľad v kokpite (desktop; vo VR to robí headset)
        Program na sledovanie (OpenTrack...): výstup FreeTrack alebo UDP na 127.0.0.1 port 4242
        Home: aktuálna poloha hlavy sa stane stredom
options-tracking = Sledovanie ({ $source })
options-no-tracker = Žiadny tracker nebol zachytený: spustite program na sledovanie

## EFFECTS

options-section-effects = Efekty
options-section-retro = Retro
effect-shake = Otrasy kamery
    .facts =
        Pohľad sa trasie pri streľbe z kanóna, blízkych výbuchoch, preťahovaní, dosadnutiach a na dráhe
        VR: kabína vibruje, hlava zostáva v pokoji
effect-flashes = Záblesky boja
    .facts = Výbuchy flaku, explózie a štarty rakiet na okamih osvetlia mraky, zem a kabínu
effect-barrage = Nočná zátarasová paľba
    .facts =
        Konvenčná vojna v noci: delá miest strieľajú naslepo svietiace strely do neba, reflektory cez ne prechádzajú
        Nepriateľské drony nad mestom chytia jeho reflektory a pritiahnu paľbu jeho diel
        Len pre efekt: paľba nič nezasiahne
effect-cockpit-night = Nočné osvetlenie kabíny
    .facts =
        Slabé červené svetlo v kabíne po zotmení (modrozelené pod okuliarmi)
        Master caution pulzuje jantárovo nad panelom, kým trvá varovanie
effect-cockpit-sky = Svetlo oblohy v kabíne
    .facts =
        Obloha osvetľuje kabínu zhora a zem zdola, nie rovnomerne
        Zatáčanie a náklon menia, ktoré plochy zachytia svetlo
effect-cockpit-occlusion = Zatienenie okolitého svetla v kabíne
    .facts =
        Zatieňuje kabínu tam, kde jej vlastné časti zakrývajú oblohu: priestor pre nohy, pod clonou palubnej dosky
        Počíta sa pri načítaní kabíny
effect-screen-glare = Slnečné svetlo na obrazovkách
    .facts =
        Slnko a obloha sa odrážajú v skle obrazoviek a vyblednú ich obraz
        V tieni clony palubnej dosky zostanú čitateľné
effect-dial-glass = Sklo prístrojov
    .facts =
        Slnko sa ligoce a obloha sa odráža v krycom skle prístrojov
        Nie v tieni clony palubnej dosky
effect-nvg = Okuliare nočného videnia
    .facts =
        Jasné svetlá sa rozlievajú do svätožiar, obraz je v tme zrnitejší
        Desktop: okrúhle zorné pole okuliarov
effect-snow = Sneh
    .facts = Nad hladinou mrazu búrky prinášajú sneh namiesto dažďa: nízko v severskej zime, vysoko v lete
effect-mist = Prízemná hmla
    .facts =
        Moderné shadery: hmla leží nad nížinou a morom za svitania, súmraku a v noci
        Riedka v púšťach, žiadna pri búrke
effect-cloud-shadows = Tiene mrakov
    .facts = Moderné shadery: tiene mrakov na zemi pod nimi
effect-ground-detail = Detail terénu
    .facts =
        Moderné shadery: rovná zem zblízka ukazuje svoj povrch
        Riadky plodín na poliach, trsy v tráve, zrnitosť betónu a asfaltu
effect-city-lights = Svetlá miest
    .facts =
        Moderné shadery: mestá v noci trblietajú mäkkými svetlami, najhustejšie v centrách
        Vysoké budovy majú rozsvietené okná
effect-world-light = Osvetlenie sveta
    .facts =
        Moderné shadery: slnko osvetľuje svet vlastnou farbou, obloha a zem presvetľujú tiene
        Lak lietadiel sa leskne a zrkadlí oblohu, opar žiari smerom k slnku
effect-glass = Odrazy v skle
    .facts =
        Moderné shadery: sklo zrkadlí oblohu
        Kryty kabín, okná a sklenené veže zachytia odlesk slnka a mesiaca
effect-water = Odrazy na vode
    .facts =
        Moderné shadery: more a jazerá zrkadlia oblohu vo vlnách
        Svetlo slnka a mesiaca sa trbliece na vode
        V pokojnej vode pri pohľade pod nízkym uhlom sa zrkadlia aj lode, pobrežie a lietadlá (počítač)
effect-ocean-waves = Simulovaný oceán
    .facts =
        S odrazmi na vode: vlny otvoreného mora simulované zo spektra vetra
        Skutočné vlnobitie okolo lietadla, lode a lietadlové lode sa na ňom hojdajú
        Vypnuté: ľahšie zvlnené more pre Steam Frame a telefóny
effect-vapour = Para a prúd od rotora
    .facts =
        Pri ostrých manévroch stopy pary z koncov krídel
        Blízko rýchlosti zvuku obalí lietadlo kužeľ pary
        Nízko visiaci vrtuľník dvíha prach, nad vodou triešť
        Idúce vozidlá za sebou dvíhajú prach
effect-polygon-explosions = Polygónové výbuchy
    .facts =
        Veľké výbuchy z plochých polygónov ako v prvých 3D simulátoroch: žltý a červený oheň, sivý dym
        Namiesto objemových výbuchov alebo obláčikov, bez ohľadu na kvalitu oblakov
effect-night-sky = Nočná obloha
    .facts =
        Z času na čas padajúce hviezdy, hviezdy nízko nad obzorom sa trblietajú
        Polárna žiara nad Nordkappom
effect-vga = Farby VGA
    .facts = Vzhľad z roku 1989 s moderným tieňovaním: 256 farieb naraz ako pri karte VGA, v plochých stupňoch namiesto jemných prechodov
effect-scanlines = Rastrové riadky
    .facts = Riadky CRT monitora (nie vo VR)

## LANGUAGE NAMES

lang-name-en = angličtina
lang-name-bg = bulharčina
lang-name-zh-Hans = čínština (zjednodušená)
lang-name-hr = chorvátčina
lang-name-cs = čeština
lang-name-da = dánčina
lang-name-nl = holandčina
lang-name-et = estónčina
lang-name-fi = fínčina
lang-name-fr = francúzština
lang-name-de = nemčina
lang-name-el = gréčtina
lang-name-hu = maďarčina
lang-name-id = indonézština
lang-name-ga = írčina
lang-name-it = taliančina
lang-name-ja = japončina
lang-name-ko = kórejčina
lang-name-lv = lotyština
lang-name-lt = litovčina
lang-name-mt = maltčina
lang-name-pl = poľština
lang-name-pt-BR = portugalčina (Brazília)
lang-name-ro = rumunčina
lang-name-ru = ruština
lang-name-sk = slovenčina
lang-name-sl = slovinčina
lang-name-es = španielčina
lang-name-sv = švédčina
lang-name-uk = ukrajinčina

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Jazyk prehliadača: { $language }. Chcete hrať v tomto jazyku?
language-offer-yes = Áno
language-offer-no = Nie
language-offer-never = Viac sa nepýtať
detail-benchmark-lowered = Detaily grafiky boli znížené podľa snímkovej frekvencie tohto zariadenia. V ponuke MOŽNOSTI > GRAFIKA ich možno opäť zvýšiť.
effect-sunbeams = Slnečné lúče
    .facts = Zväzky slnečného svetla cez medzery v rozbitej oblačnosti
options-msaa-forced = Vypnuté, kým je pixelizácia (retro) zapnutá
options-volume-radio = Rádio
    .facts = Ostatní hráči hovoriaci v koop rádiu a hovorený ATC
options-volume-atc = Hlas ATC
    .facts = Hovorené výzvy ATC, ako súčasť hlasitosti rádia
options-volume-music = Hudba
    .facts = Hudba hlavnej ponuky
options-radio-ducking = Stlmenie pri rádiu
    .facts = Ako veľmi sa stlmí motor a efekty, kým v rádiu hovorí hlas (ATC, wingman, ostatní hráči). 0 %: vôbec
options-section-atc = Hovorený ATC
options-section-radio = Koop rádio
options-push-to-talk = Stlač a hovor
    .facts =
        Podržte kláves na hovorenie (Caps Lock alebo tlačidlo joysticku či VR priradené k PTT) a všetci hráči vás počujú
        Mikrofón sa otvorí pri prvom stlačení
options-mic-gain = ZISK MIKR.
    .facts =
        Ako hlasno váš mikrofón vysiela
        100 %: bez zmeny
options-mic-default = Predvolené
options-voice-text-only = iba text
options-voices-line = Dispečeri: { $controllers }   Pilot: { $pilot }
options-voices = HLASY
    .facts =
        Stiahnuť hlasy pre rádiové výzvy, vymazať ich
        Vybrať hlasy dispečerov a vlastný a vypočuť si ich
options-voices-web = V prehliadači iba text
options-radio-english = Rádiové správy po anglicky
    .facts = Menu rádia a hlásenia na paneli správ po anglicky, tak ako ich hovoria hlasy
options-tracking-mouse = Pohľad myšou pri trackingu
    .facts =
        Zap.: pravé tlačidlo myši stále otáča a približuje pohľad z kabíny
        Vyp.: kým tracker vysiela, pravé tlačidlo myši v kabíne nič nerobí
options-tracking-level = Vodorovný pohľad pri trackingu
    .facts =
        Zap.: kým tracker vysiela, pohľad z kabíny dopredu mieri vodorovne s horizontom
        Vyp.: pohľad dopredu zostáva sklonený nadol k prístrojovej doske
options-tracking-zoom = Priblíženie náklonom
    .facts =
        Zap.: nakloňte sa k obrazovke na priblíženie, dozadu na širší pohľad (náklon už nehýbe okom)
        Vyp.: náklon posúva oko v kokpite
options-tracking-fov-default = Zorné pole, v strede
options-tracking-fov-min = Zorné pole, v predklone
options-tracking-fov-max = Zorné pole, v záklone
options-atc = Riadenie letovej prevádzky
    .facts =
        Rádiové výzvy veže, priblíženia a GCA na spojeneckých letiskách
        Povolenie na vzlet, overhead break a talkdown pri nízkej oblačnosti alebo zlej viditeľnosti
        Pristávací dôstojník lietadlovej lode: hlásenie „ball“, opravy a príkaz na prelet
options-pixel-block = Veľkosť bloku pixelizácie
    .facts = Strana bloku v pixeloch obrazovky (2: jemný, 5: hrubý)
effect-pixelize = Pixelizácia
    .facts =
        Celý 3D pohľad (terén, lietadlá, budovy, kabína) vo veľkých štvorcových pixeloch ako na PC s MS-DOS; ponuky a popisky zostávajú ostré (nie vo VR)
        Posuvník nastavuje veľkosť bloku v pixeloch obrazovky (2: jemný, 5: hrubý)
        Vyhladzovanie hrán je vypnuté, kým je zapnutá
        Štyri prepínače pod ňou nechajú HUD, kokpit, MFD, prístroje a Kneeboard alebo mraky a oblohu ostré
effect-sharp-hud = Bez HUD
    .facts =
        Pixelizácia: HUD (aj displej na prilbe) sa kreslí ostro nad pixelizovaným obrazom, aby jeho tenké symboly zostali čitateľné
effect-sharp-cockpit = Bez kokpitu (tlačidlá, prepínače...)
    .facts =
        Pixelizácia: panel, rám, sedadlo, tlačidlá, prepínače, riadiaca páka a plynová páka kokpitu sa kreslia ostro
effect-sharp-gauges = Bez MFD, prístrojov a Kneeboardu
    .facts =
        Pixelizácia: MFD, umelý horizont, prístroje, kontrolky, hodnoty, popisky a Kneeboard sa kreslia ostro
effect-sharp-sky = Bez mrakov a oblohy
    .facts =
        Pixelizácia: mraky a obloha zostanú hladké
options-needs-pixelize = Vyžaduje Pixelizáciu
options-needs-cockpit-lighting = Vyžaduje Tiene alebo Bodové svetlá
options-needs-shadows = Vyžaduje Tiene
