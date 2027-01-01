# An fhuinneog ROGHANNA (src/options.rs) agus a leathanaigh sa roghchlár eitilte.

options-title = ROGHANNA
options-tab-game = CLUICHE
options-tab-graphics = GRAFAICÍ
options-tab-sound = FUAIM
options-tab-controls = RIALUITHE
options-footer = Sábháilte do na heitiltí seo chugainn; roghnaítear na lasca réalachais le gach cluiche

## CLUICHE

options-section-language = Teanga
options-section-classic-modern = Clasaiceach / Nua-aimseartha
options-hud = HUD
    .facts =
        Nua-aimseartha: HUD ardtaifigh uaine i stíl F-16 le modhanna NAV, AA agus AG
        Clasaiceach: HUD ré an DOS
options-avionics = Avionics
    .facts =
        Nua-aimseartha: formáidí MFD i stíl F-16 ar gach MFD (taispeáint cúrsa, HARM, targeting pod, léarscáil, stóir) le cúrsóir so-ghluaiste
        Clasaiceach: léarscáil agus TAC ar chlé, ceamara, WAY, WPN agus ORD ar dheis
options-flight-model = Samhail eitilte
    .facts =
        Nua-aimseartha: samhail eitilte aeraidinimiciúil le fly-by-wire: ordaíonn an stick luas pitch agus roll; nuair a scaoiltear é, fanann an srón i bhfeidhm agus coinnítear an cosán eitilte
        Clasaiceach: samhail eitilte ré an DOS
options-section-flying = Eitilt
options-auto-trim = Uath-trim
    .facts =
        Nuair a scaoiltear an stick, coinníonn an trim an dearcadh mar a d'fhág tú é
        Héileacaptair: an tsrón gan ardú le luas a thuilleadh; scairdeitleáin: cuireann dromchlaí rialaithe damáistithe i dtrim
        Trim láimhe: Alt + eochracha saighde, lárú le Alt + Home
options-keep-time-accel = Coinnigh luasghéarú ama
    .facts =
        Ní stopann an luasghéarú a thuilleadh nuair a bhraitear thú, nuair a scaoileann tú arm nó nuair a scaoiltear anuas thú
        Ní athraíonn ach an cnaipe TIME agus { KEY("TimeAccel") } / { KEY("TimeNormal") } é
options-tooltips = Leideanna uirlise an chockpit
    .facts = Cad is rialú nó scáileán cockpit ann, faoin luch nó faoi bharr méire i VR
options-kill-cam = Ceamara scriosta
    .facts = Cúpla soicind den rud a scrios d'arm (ní íseal, le diúracán chugat ná i VR)
options-hit-feedback = Aiseolas buille
    .facts = Nuair a scriosann d'arm rud éigin: fuaim dheimhnithe, liosta scriosta agus preab sa mhaide, sna rialaitheoirí VR nó sa cheap cluiche
options-player-labels = Ainmneacha imreoirí
    .facts = Ilimreoir: ainmneacha na bpíolótaí eile os cionn a n-aerárthaí, is cuma cé chomh fada uait
options-unit-icons = Deilbhíní aonad
    .facts = Comharthaí os cionn aerárthaí, feithiclí agus longa atá le feiceáil: cad é, cineál, fad (km), gorm linne, dearg leis an namhaid. Socraíonn méid na n-ainmneacha a méid
options-label-size =
    .facts =
        Méid ainmneacha na n-imreoirí
        50%: an réamhshocrú
options-seat-height = Airde an tsuíocháin
    .facts =
        Cé chomh hard is a shuíonn tú sa chockpit, ar an scáileán agus i VR
        0 cm: gnáth-airde súl an aerárthaigh
options-section-vr-size = Méid an chockpit i VR
options-vr-size =
    .facts =
        Méid an chockpit (agus an domhain) sa cheannsraith
        100%: méid iarbhír
options-section-updates = Nuashonruithe
options-update-check = Seiceáil le haghaidh leaganacha nua
    .facts =
        Fiafraíonn sé de stealth-mission.com ag gach tosú an bhfuil leagan níos nuaí ann
        Taispeánann an príomh-roghchlár é. Ní íoslódáiltear aon rud
options-section-gif = Taifeadadh GIF
options-gif-size = MÉID
options-gif-rate = FRÁMAÍ
options-gif-scale-100 =
    .facts = Taifeach iomlán na fuinneoige: comhaid mhóra
options-gif-scale-25 =
    .facts = Comhaid bheaga
options-gif-rate-50 =
    .facts = Ach amháin nuair a ritheann an cluiche ag 100 fps nó níos mó (gabhtar gach dara fráma)
options-gif-hint = F12 (mura ndearnadh athcheangal) tosaíonn agus stopann; sábháilte i d'fhillteán Pictiúir

## GRAFAICÍ

options-section-rendering = Rindreáil
options-shaders = Shaders
    .facts =
        Nua-aimseartha: scáthú treorach caolchúiseach, ceo faid mín
        Clasaiceach: scáthú comhréidh
options-shadows = Scáthanna
    .facts =
        Nua-aimseartha: scáthanna na gréine sa chockpit agus sa domhan (cosnaíonn sé am GPU)
        Clasaiceach: gan scáthanna
options-point-lights = Solais phointe
    .facts =
        Nua-aimseartha: solas tuilte an chockpit agus na scáileán; soilsíonn pléascanna, scamaill agus soilse rúidbhealaigh an radharc
        Clasaiceach: solas na gréine agus na spéire amháin
options-time-of-day = Am den lá
    .facts =
        Nua-aimseartha: leanann an ghrian agus an ghealach cloc an mhisin, dorchaíonn agus geal an spéir leis an ngrian; réaltaí agus céim na gealaí san oíche
        Nua-aimseartha: socraíonn solas na gealaí cé chomh fada uait a fheiceann píolótaí naimhdeacha thú san oíche (2 km gan gealach, 4 km faoi ghealach lán)
        Clasaiceach: athrú mall datha agus grian sheasta
options-msaa = Frith-ailiasú (MSAA)
    .facts =
        Imill mhíne: MSAA 4x, 2x i VR (cosnaíonn sé am GPU)
        As: imill chrua picteilíní
options-section-display = Taispeáint
options-fullscreen = Lánscáileán
    .facts = Líonann an fhuinneog an scáileán (Alt Enter nó F11 freisin)
options-window-size = Méid na fuinneoige
    .facts =
        Méid na fuinneoige i bpicteilíní lasmuigh den lánscáileán, coinnithe don chéad tosú eile. Tá na méideanna a oireann don scáileán seo ar an liosta
        Uasmhéid: an deasc ar fad, gan an tascbharra a chlúdach
options-window-size-maximum = Uasmhéid
options-window-size-forced = As cé go bhfuil an lánscáileán air
options-vsync = Sioncrónú ingearach
    .facts = Fanann frámaí le hathnuachan an scáileáin: gan stróiceadh. As: an oiread frámaí agus a tharraingíonn an ríomhaire
options-fps-cap = Teorainn ráta frámaí
    .facts = Uasmhéid frámaí sa soicind: níos lú cumhachta, teasa agus torainn (ríomhairí glúine)
options-fps-cap-off = As
options-fps-cap-vr = I VR socraíonn an cloigeann an ráta frámaí
options-ui-scale = Méid na roghchlár
    .facts = Méid na roghchlár agus na bhfuinneog, a mhéid a bhfuil spás ar an scáileán. 100%: a méid féin
options-preset = Réamhshocrú
options-preset-low = Íseal
    .facts = Scáthú clasaiceach, scamaill shimplí, gan éifeachtaí costasacha: do ríomhairí malla
options-preset-medium = Meánach
    .facts = Scáthú nua-aimseartha, scamaill mheánacha, gan frithailiasáil, ceo ná scáthanna scamall
options-preset-high = Ard
    .facts = Socruithe imreora nua: scáthú nua-aimseartha, frithailiasáil, éifeachtaí air
options-preset-ultra = Ultra
    .facts = Gach rud air: scáthanna, soilse pointe, na scamaill is fearr agus gach éifeacht, 15 km de radharc tíre
options-preset-custom = (do chuid féin)
options-detect = BRAITH
    .facts = Tomhaiseann sé ráta frámaí an ríomhaire ó Ard agus íslíonn sé an mionsonra go dtí go ritheann an roghchlár go réidh (cúpla soicind)
options-reset = ATHSHOCRAIGH AN CLUAISÍN
    .facts = Socruithe an chluaisín seo ar ais go dtí na réamhshocruithe (fiafraíonn sé ar dtús)
options-reset-confirm = ATHSHOCRAIGH { $tab }?
    .text = Téann na socruithe seo ar ais go dtí socruithe imreora nua. Fanann an teanga, na guthanna agus na heochracha.
options-auto-detail = Mionsonraí uathoibríocha na tírdhreacha (VR)
    .facts =
        Sa cheannsraith, laghdaíonn raon na mbailte, na foraoisí agus na bpáirceanna nuair a bhíonn fráma déanach agus fásann sé ar ais nuair a bhíonn am le spáráil
        Fanann na socruithe grafaicí mar a roghnaíodh
options-sun-moon = An ghrian agus an ghealach
    .facts =
        An ghrian sa spéir sa lá, an ghealach agus na réaltaí san oíche
        Taispeánann an ghealach céim an mhisin
options-scenery-distance = Fad an tírdhreacha
    .facts = Bailte i gcéin: 7–30 km; páirceanna: 24–30 km. Ní athraíonn faid na gcrann. Féadfaidh sonraí uathoibríocha VR faid an tírdhreacha a laghdú.
options-city-light-distance = Fad shoilse na cathrach
    .facts = Lampaí sráide, fuinneoga agus soilse rabhaidh foirgneamh, neamhspleách ar fhad an tírdhreacha. Féadfaidh an aimsir an infheictheacht a theorannú.
options-render-scale = Scála rindreála
    .facts = Tarraingíonn sé an t-amharc 3D ag taifeach níos ísle agus síneann sé é go dtí an fhuinneog: níos tapúla ar chártaí grafaicí laga agus ar scáileáin ardtaifigh, beagán níos doiléire. Fanann na roghchláir géar. Ní in VR.
options-render-scale-forced = Taifeach iomlán fad atá Pixelize (Retro) ar siúl
options-cloud-quality = Scamaill
cloud-quality-auto = Uathoibríoch
    .facts = Íseal i VR, ard ar an scáileán; socraíonn sé mionsonraí na bpléascanna freisin
cloud-quality-billboard = Clár fógraí
    .facts = Scamaill chothroma dírithe ar an tsúil in ionad scamall toirtiúil (is tapúla)
cloud-quality-polygon = Polagáin
    .facts = Polagáin le scáthú cothrom, an spéir mhodartha san áireamh, gan ciorras: mar a bhí i seaninsamhlóirí eitilte DOS
cloud-quality-low = Íseal
    .facts = Scamaill gharbha ag trian den taifeach (is tapúla)
cloud-quality-medium = Meánach
    .facts = Leath den taifeach, mionsonraí níos mine
cloud-quality-high = Ard
    .facts = Taifeach iomlán, na mionsonraí is mine agus féinscáth (cosnaíonn sé am GPU)
cloud-quality-ultra = Ultra
    .facts = Brat scamall, carnáin agus stoirmeacha mar thoirteanna a eitlíonn tú tríd (is mó am GPU)

## FUAIM

options-section-volume = Airde fuaime
options-volume-master = Príomh
    .facts = Gach fuaim
options-volume-engine = Inneall
    .facts = D'inneall nó do rótar, agus na haerárthaigh a chloistear timpeall ort
options-volume-effects = Éifeachtaí
    .facts = Airm, pléascanna, gear, raidió agus an chuid eile
options-volume-warnings = Rabhaidh
    .facts = Adharc stalla, rabhaidh radair agus diúracáin, siren tine, tonnta an Sidewinder
options-volume-rwr = RWR
    .facts = Toin rabhaidh radair, mar chuid d'airde na rabhadh
options-section-rwr-tones = Toin rabhaidh radair
rwr-tones-all = GACH CEANN
    .facts = Radar do do shoilsiú, gach scuabadh a bhraitheann thú, seoltaí diúracán
rwr-tones-detect = BRAITH AMHÁIN
    .facts =
        Ton amháin nuair a bhraitheann radar thú (arís tar éis do na radair thú a scaoileadh ar feadh tamaill)
        Agus seoltaí diúracán
rwr-tones-launch = SEOLTAÍ AMHÁIN
    .facts = Diúracáin a seoladh ort amháin
rwr-tones-off = AS
    .facts = Gan toin rabhaidh radair (tugann na soilse agus na scáileáin rabhadh fós)
options-section-cockpit = Cábán
options-low-pass = Scagaire ísealpháis an einnill
    .facts =
        Taobh istigh den aerárthach, bíonn fuaim múchta ar an inneall (bainíonn an canopy agus an clogad na hardtonnta de)
        As: an fhuaim chéanna agus taobh amuigh

## RIALUITHE

options-section-bindings = Ceangail
options-keys-joystick = EOCHRACHA AGUS JOYSTICK
    .facts =
        Eochracha, aiseanna agus cnaipí an joystick agus an HOTAS a cheangal
        Sábháilte do na heitiltí seo chugainn
options-mfd-panels = PAINÉIL MFD
    .facts =
        Do MFDanna féin: monatóirí a thaispeánann taispeáintí an chábáin, agus a gcnaipí
options-section-mouse-flight = Eitilt leis an luch
mouse-flight-relative = Coibhneasta
    .facts = Bogann an luch pointe stiúrtha ar an scáileán: sa lár eitlíonn tú díreach, níos faide amach casann tú níos tapúla
mouse-flight-absolute = Absalóideach
    .facts = Rollann agus claonann an t-eitleán fad is atá an luch ag bogadh, agus stopann sé léi
options-section-head-tracking = Rianú cinn agus súl
options-head-tracking = Rianú cinn agus súl
    .facts =
        Casann do cheann agus bogann an radharc sa chockpit (ar an deasc; i VR, is é an cheannsraith a dhéanann é)
        Clár rianaithe (OpenTrack...): aschur FreeTrack, nó UDP chuig 127.0.0.1 port 4242
        Home: déantar lár de shuíomh reatha an chinn
options-tracking = Rianú ({ $source })
options-no-tracker = Níor aimsíodh aon rianóir: tosaigh an clár rianaithe

## EFFECTS

options-section-effects = Éifeachtaí
options-section-retro = Retro
effect-shake = Croitheadh ceamara
    .facts =
        Croitheann an radharc leis an ngunna, pléascanna in aice láimhe, stalla, tuirlingtí agus an rúidbhealach
        VR: creathann an cábán, fanann do cheann socair
effect-flashes = Splancanna comhraic
    .facts = Pléascanna frith-aerárthaigh, pléascanna agus tosaithe diúracán a las na scamaill, an talamh agus an cábán ar feadh nóiméid
effect-barrage = Baráiste oíche
    .facts =
        Cogadh gnáth san oíche: lámhachann gunnaí na gcathracha aimsitheoirí go dall isteach sa spéir, scuabann soilsitheoirí thar na gcathracha
        Gabhann a soilsitheoirí drónaí namhad os cionn cathrach agus tarraingíonn siad tine a gunnaí
        Don chuma amháin: ní bhuaileann an baráiste faic
effect-cockpit-night = Soilsiú oíche an chábáin
    .facts =
        Solas dearg breacdhorcha sa chábán tar éis titim na hoíche (gorm-ghlas faoi na spéaclaí)
        Pulsálann an master caution ómra thar an bpainéal fad atá rabhadh gníomhach
effect-cockpit-sky = Solas na spéire sa chockpit
    .facts =
        Lasann an spéir an cockpit ó thuas agus an talamh ó thíos, ní go cothrom
        Athraíonn casadh agus rolladh na dromchlaí a fhaigheann an solas
effect-cockpit-occlusion = Coimhdeacht timpeallach sa chockpit
    .facts =
        Scáthaíonn sé an cockpit san áit a gcuireann a chodanna féin an spéir i bhfolach: spás na gcos, faoin sciath dallraithe
        Ríomhtar é nuair a lódáiltear an cockpit
effect-screen-glare = Solas na gréine ar na scáileáin
    .facts =
        Frithchaitear an ghrian agus an spéir i ngloine na scáileán agus tréigeann an pictiúr
        Faoi scáth na scéithe dallraithe, fanann siad soiléir
effect-dial-glass = Gloine na n-ionstraimí
    .facts =
        Lonraíonn an ghrian agus frithchaitear an spéir i ngloine chlúdaigh na n-ionstraimí
        Ní faoi scáth na scéithe dallraithe
effect-nvg = Spéaclaí amhairc oíche
    .facts =
        Fairsingíonn solais ghéara ina ha-lóanna, bíonn an pictiúr níos grán sa dorchadas
        Deasc: réimse amhairc cruinn na spéaclaí
effect-snow = Sneachta
    .facts = Os cionn leibhéal an reo tugann stoirmeacha sneachta in ionad báistí: íseal i ngeimhreadh thuaidh, ard sa samhradh
effect-mist = Ceo talún
    .facts =
        Scáthaitheoirí nua-aimseartha: luíonn ceo thar thalamh íseal agus an fharraige ag breacadh an lae, i ndorchadas agus san oíche
        Tanaí sna fásaigh, ceann ar bith i stoirmeacha
effect-cloud-shadows = Scáthanna scamall
    .facts = Scáthaitheoirí nua-aimseartha: scáthanna na scamall ar an talamh thíos
effect-ground-detail = Mionsonraí na talún
    .facts =
        Scáthóirí nua-aimseartha: taispeánann an talamh cothrom a dhromchla in aice láimhe
        Sraitheanna barr ar na páirceanna, tomóga san fhéar, gráinne ar choincréit agus ar tharramhacadam
effect-city-lights = Soilse na cathrach
    .facts =
        Scáthóirí nua-aimseartha: san oíche glioscarnaíonn na bailte le soilse boga, is dlúithe i lár baile
        Taispeánann foirgnimh arda fuinneoga lasta
effect-world-light = Soilsiú an domhain
    .facts =
        Scáthóirí nua-aimseartha: lasann an ghrian an domhan ina dath féin, líonann an spéir agus an talamh na scáthanna
        Lonraíonn péint na n-aerárthaí agus scáthánaíonn sí an spéir, lasann an ceo i dtreo na gréine
effect-glass = Frithchaitheamh gloine
    .facts =
        Scáthóirí nua-aimseartha: léiríonn an ghloine an spéir
        Ceannbhrait, fuinneoga agus túir ghloine ag breith ar loinnir na gréine agus na gealaí
effect-water = Frithchaitheamh uisce
    .facts =
        Scáthóirí nua-aimseartha: léiríonn an fharraige agus na lochanna an spéir ina dtonnta
        Glioscarnach sholas na gréine agus na gealaí ar an uisce
        In uisce ciúin a fheictear ag uillinn íseal, frithchaitear na longa, an cósta agus na haerárthaí freisin (ríomhaire)
effect-ocean-waves = Aigéan insamhalta
    .facts =
        Le frithchaitheamh uisce: tonnta na farraige móire insamhalta ó speictream na gaoithe
        Fíor-mhaidhmeanna timpeall an aerárthaigh, marcaíonn longa agus iompróirí orthu
        As: an fharraige chatach níos éadroime, don Steam Frame agus fóin
effect-vapour = Gal agus sruth rótair
    .facts =
        Le hainlithe géara, rianta gaile ó bharr na sciathán
        Gar do luas na fuaime, timpeallaíonn cón gaile an scairdeitleán
        Ardaíonn héileacaptar íseal ag ainliú deannach, nó sprae os cionn uisce
        Ardaíonn feithiclí ag gluaiseacht deannach ina ndiaidh
effect-polygon-explosions = Pléascanna polagánacha
    .facts =
        Pléascanna móra as polagáin chothroma, mar a bhí sna chéad insamhlóirí 3D: tine bhuí agus dhearg, deatach liath
        In ionad na gcinn toirtmhéadracha nó na bputhanna, is cuma cén cháilíocht scamall
effect-night-sky = Spéir na hoíche
    .facts =
        Anois is arís réaltaí scuaine, croithníonn na réaltaí ísle ar bharr na spéire
        Na soilse thuaidh thar Nordkap
effect-vga = Dathanna VGA
    .facts = Cuma 1989 le scáthú nua-aimseartha: 256 dath ag an am céanna, mar a bheadh ar chárta VGA, ina gcéimeanna cothroma in ionad grádán bog
effect-scanlines = Línte scanta
    .facts = Línte scanta monatóra CRT (ní i VR)

## LANGUAGE NAMES

lang-name-en = Béarla
lang-name-bg = Bulgáiris
lang-name-zh-Hans = Sínis (Simplithe)
lang-name-hr = Cróitis
lang-name-cs = Seicis
lang-name-da = Danmhairgis
lang-name-nl = Ollainnis
lang-name-et = Eastóinis
lang-name-fi = Fionlainnis
lang-name-fr = Fraincis
lang-name-de = Gearmáinis
lang-name-el = Gréigis
lang-name-hu = Ungáiris
lang-name-id = Indinéisis
lang-name-ga = Gaeilge
lang-name-it = Iodáilis
lang-name-ja = Seapáinis
lang-name-ko = Cóiréis
lang-name-lv = Laitvis
lang-name-lt = Liotuáinis
lang-name-mt = Máltais
lang-name-pl = Polainnis
lang-name-pt-BR = Portaingéilis (an Bhrasaíl)
lang-name-ro = Rómáinis
lang-name-ru = Rúisis
lang-name-sk = Slóvaicis
lang-name-sl = Slóivéinis
lang-name-es = Spáinnis
lang-name-sv = Sualainnis
lang-name-uk = Úcráinis

## Browser build: offer to play in the browser's language (src/i18n.rs)

language-offer-question = Teanga an bhrabhsálaí: { $language }. An bhfuil tú ag iarraidh imirt sa teanga seo?
language-offer-yes = Tá
language-offer-no = Níl
language-offer-never = Ná fiafraigh arís
detail-benchmark-lowered = Laghdaíodh mionsonraí na ngrafaicí chun ráta frámaí an ghléis seo a oiriúnú. Is féidir iad a ardú arís i ROGHANNA > GRAFAICÍ.
effect-sunbeams = Gathanna gréine
    .facts = Bíoga solais gréine trí bhearnaí scamallachta briste
options-msaa-forced = As cé go bhfuil an pixealú (retro) air
options-volume-radio = Raidió
    .facts = An chuid eile d'imreoirí ag labhairt ar an raidió coop, agus an ATC labhartha
options-volume-atc = Guth ATC
    .facts = Glaonna labhartha ATC, mar chuid d'airde an raidió
options-volume-music = Ceol
    .facts = Ceol an phríomh-roghchláir
options-radio-ducking = Ísliú don raidió
    .facts = An méid a íslítear an t-inneall agus na héifeachtaí fad atá guth ar an raidió (ATC, comhphíolóta, imreoirí eile). 0%: ní íslítear
options-section-atc = ATC labhartha
options-section-radio = Raidió coop
options-push-to-talk = Brúigh agus labhair
    .facts =
        Coinnigh síos an eochair cainte (Caps Lock, nó cnaipe joystick nó VR sannta do PTT) agus cloiseann gach imreoir thú
        Osclaíonn an micreafón an chéad uair a bhrúann tú
options-mic-gain = GLAC MICREAFÓIN
    .facts =
        Cé chomh hard is a théann do mhicreafón amach
        100%: mar atá sé
options-mic-default = Réamhshocrú
options-voice-text-only = téacs amháin
options-voices-line = Rialaitheoirí: { $controllers }   Píolótach: { $pilot }
options-voices = GLOTHA
    .facts =
        Íoslódáil glotha do na glaonna raidió, scrios iad
        Roghnaigh glotha na rialaitheoirí agus do ghuth féin, agus éist leo
options-voices-web = Téacs amháin sa bhrabhsálaí
options-radio-english = Teachtaireachtaí raidió i mBéarla
    .facts = An roghchlár raidió agus na glaonna ar phainéal na dteachtaireachtaí i mBéarla, mar a deir na guthanna iad
options-tracking-mouse = Breathnú leis an luchóg i rianú
    .facts =
        Air: casann agus súmálann cnaipe deas na luchóige radharc na cábáin fós
        As: fad a sheolann an rianaitheoir, ní dhéanann cnaipe deas na luchóige tada sa chábán
options-tracking-level = Radharc cothrom i rianú
    .facts =
        Air: fad a sheolann an rianaitheoir, féachann radharc tosaigh na cábáin cothrom leis an léaslíne
        As: fanann an radharc tosaigh claonta síos chuig an bpainéal ionstraimí
options-tracking-zoom = Zúmáil trí chlaonadh
    .facts =
        Air: claon i dtreo an scáileáin chun zúmáil isteach, siar chun an radharc a leathnú (ní bhogann an claonadh an tsúil a thuilleadh)
        As: bogann an claonadh an tsúil sa chábán
options-tracking-fov-default = Réimse radhairc, sa lár
options-tracking-fov-min = Réimse radhairc, claonta isteach
options-tracking-fov-max = Réimse radhairc, claonta siar
options-atc = Rialú tráchta aeir
    .facts =
        Glaonna raidió an túir, na gcóngaracha agus GCA ag aerpháirceanna cairdiúla
        Cead éirí de thalamh, overhead break agus talkdown i scamall íseal nó drochfheiceálacht
        Oifigeach comharthaí tuirlingthe an iompróra: glao ball, ceartúcháin agus wave-off
options-pixel-block = Méid bloic an phixealaithe
    .facts = Taobh bloic, i bpixil scáileáin (2: mín, 5: garbh)
effect-pixelize = Pixealú
    .facts =
        An radharc 3D ar fad (tír-raon, aerárthaigh, foirgnimh, cábán) i bpixil mhóra chearnacha mar ar ríomhaire MS-DOS; fanann na roghchláir agus na leideanna géar (ní i VR)
        Socraíonn an sleamhnán méid bloic, i bpixil scáileáin (2: mín, 5: garbh)
        Tá an frith-ailiasú as fad atá sé air
        Fágann na ceithre lasc faoi bhun é an HUD, an cábán, na MFDanna, na hionstraimí agus an Kneeboard, nó na scamaill agus an spéir géar
effect-sharp-hud = Gan HUD
    .facts =
        Pixealú: Tarraingítear an HUD (agus scáileán an chlogaid) géar thar an radharc pixealaithe, ionas go bhfanann a shiombailí tanaí inléite
effect-sharp-cockpit = Gan cábán an phíolóta (cnaipí, lasca...)
    .facts =
        Pixealú: Tarraingítear painéal, fráma, suíochán, cnaipí, lasca, maide stiúrtha agus luamhán sháiteach cábáin an phíolóta go géar
effect-sharp-gauges = Gan MFDanna, ionstraimí ná Kneeboard
    .facts =
        Pixealú: Tarraingítear na MFDanna, an liathróid dhearcaidh, na hionstraimí, na lampaí, na léamha, na lipéid agus an Kneeboard go géar
effect-sharp-sky = Gan scamaill ná spéir
    .facts =
        Pixealú: Fanann na scamaill agus an spéir mín
options-needs-pixelize = Teastaíonn Pixealú
options-needs-cockpit-lighting = Teastaíonn Scáthanna nó Solais phointe
options-needs-shadows = Teastaíonn Scáthanna
