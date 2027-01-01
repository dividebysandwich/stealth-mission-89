# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = MISSJONI TIEGĦEK
    .facts =
        Missjonijiet li tibni int stess fl-editur tal-missjonijiet
        Qiegħed l-unitajiet, issettja r-rotot tagħhom, agħżel il-miri
        Issejvjahom, esportahom u importahom bħala fajls

## The list

cust-list-note = IL-MISSJONIJIET TIEGĦEK
cust-none = Għad m'hemmx missjonijiet tiegħek. Agħfas ĠDIDA biex tibni waħda.
cust-unnamed = (bla isem)
cust-row = { $theater } · { $date } { $time } · unitajiet: { $units }
cust-row-issues = { $count ->
    [one] Ħaġa waħda x'tirranġa qabel it-titjira
    [two] Żewġ affarijiet x'tirranġa qabel it-titjira
    [few] { $count } affarijiet x'tirranġa qabel it-titjira
    [many] { $count }-il ħaġa x'tirranġa qabel it-titjira
   *[other] { $count } ħaġa x'tirranġa qabel it-titjira
}
cust-unreadable = Ma setgħetx tinqara: { $error }
cust-new = ĠDIDA
    .facts =
        Missjoni ġdida fl-editur
cust-edit = EDITJA
    .facts =
        Tiftaħ il-missjoni fl-editur
cust-copy = IKKOPJA
    .facts =
        Issejvja kopja tal-missjoni b'isem ġdid
cust-delete = ĦASSAR
    .facts =
        Tħassar il-missjoni (tistaqsi l-ewwel)
cust-delete-confirm = ĦASSAR TASSEW
cust-export = ESPORTA
    .facts =
        Tikteb il-missjoni f'fajl JSON biex taqsamha
cust-import = IMPORTA
    .facts =
        Taqra missjoni minn fajl JSON
        Fuq il-kompjuter: mill-folder tal-esportazzjonijiet, jew itfa' fajl fuq it-tieqa
cust-fly = TIR
    .facts =
        Ittajjar il-missjoni
    .issues = L-ewwel irranġa dak li jelenka l-editur
cust-exported = Esportata f'{ $path }
cust-downloaded = Esportata: il-browser jissejvja l-fajl
cust-copied = Ikkupjata fil-clipboard
cust-import-none = M'hemmx fajls JSON x'timporta f'{ $path }
cust-import-pick = Agħżel fajl x'timporta:
cust-paste = Waħħal il-JSON tal-missjoni:
cust-imported = Importata "{ $name }"
cust-import-failed = Ma setgħetx tiġi importata: { $error }

## The editor

cust-editor = EDITUR TAL-MISSJONIJIET
cust-unsaved = MHUX SEJVJATA
cust-name = Isem
    .hint = L-isem tal-missjoni
cust-save = SEJVJA
    .facts =
        Issejvja l-missjoni mal-missjonijiet tiegħek
    .unnamed = L-ewwel agħti isem lill-missjoni
cust-saved = Sejvjata
cust-leave-unsaved = Il-missjoni għandha bidliet li mhumiex sejvjati.
cust-leave = OĦROĠ MINGĦAJR MA TISSEJVJA
cust-theater-clears = Teatru jew era oħra jneħħu l-unitajiet, il-ġnub tal-ajrudromi u l-miri.
cust-change-theater = IBDEL
cust-page-mission = MISSJONI
cust-page-units = UNITAJIET
cust-date = Data
cust-year = S
cust-month = X
cust-day = J
cust-defences = Id-difiżi tat-teatru
    .switch = DIFIŻI TAT-TEATRU
    .facts =
        Is-siti SAM tat-teatru stess u l-kanuni madwar il-postijiet tal-għadu
        Kull sit fuq in-naħa tal-eqreb ajrudrom
cust-briefing = Briefing
    .hint = X'jingħad lill-pilota qabel it-titjira
cust-help-mission = Issettja hawn it-teatru, id-data u t-temp, imbagħad qiegħed l-unitajiet fil-paġna UNITAJIET. Ikklikkja ajrudrom fuq il-mappa biex tissettja n-naħa tiegħu.
cust-blue = BLU
cust-red = AĦMAR
cust-cat-player = L-ajruplan tiegħek
cust-cat-aircraft = Ajruplani
cust-cat-helicopters = Ħelikopters
cust-cat-air-defence = Difiża tal-ajru
cust-cat-armour = Korazzati
cust-cat-ships = Bastimenti
cust-cat-structures = Bini
cust-player-placed = L-ajruplan tiegħek diġà tqiegħed: it-tieni wieħed irid jitneħħa.
cust-other-side-types = It-tipi tan-naħa l-oħra:
cust-battery = Batterija { $system }
cust-red-sam-sites = Batterija minn din il-lista tista' toqgħod kullimkien, bil-lanċaturi madwar ir-radar tagħha. Jistgħu jinxtegħlu wkoll is-siti SAM tat-teatru stess: ikklikkja fuq wieħed fuq il-mappa.
cust-help-place = Ikklikkja fuq il-mappa biex tqiegħdu.
cust-help-units = Agħżel unità, imbagħad ikklikkja fuq il-mappa biex tqiegħedha.
cust-in-water = Dan qiegħed fl-ilma: postu fuq l-art.
cust-ship-aground = Dan il-bastiment jew parti mir-rotta tiegħu qiegħed fuq l-art: il-bastimenti jeħtieġu l-ilma.
cust-help-route = Ikklikkja fuq il-mappa biex iżżid punti tar-rotta. ESC meta tlesti.
cust-help-pick = Ikklikkja l-mira fuq il-mappa.
cust-help-select = Ikklikkja unità, ajrudrom, sit SAM jew post fuq il-mappa. Kaxkar l-unitajiet u l-punti tar-rotta biex iċċaqlaqhom.
cust-nothing-selected = Xejn magħżul
cust-primary = PRIMARJA
cust-secondary-optional = SEKONDARJA (MHUX OBBLIGATORJU)
cust-defend = IDDEFENDI
    .facts =
        Trid tibqa' ħajja, mhux tinqered
        Lest wara dawn il-minuti, jew meta l-attakkanti jispiċċaw
cust-defend-row = Iddefendi: { $target } ({ $minutes } min)
cust-target = Mira
cust-owner = Naħa
cust-sam-site = Sit SAM
cust-place = Post
cust-sam-radar = Sistema SAM
cust-site-off = Mitfi
cust-site-theater = Tat-teatru
cust-site-help = Sit tal-għadu ta' din is-sistema jinsab hawn meta tibda l-missjoni.
cust-player-unit = L-ajruplan tiegħek
cust-side = Naħa
cust-type = Tip
cust-waiting-soldier = Animazzjoni tas-suldat
cust-soldier-lookout = 1. Jgħarrex lejn ix-xefaq
cust-soldier-kneeling = 2. Għarkupptejh, ixejjer idu
cust-soldier-waving = 3. Bilwieqfa, ixejjer idu
cust-cat-rescue = Salvataġġ
cust-soldier = Suldat jistenna
cust-soldier-placed = Is-suldat tqiegħed: missjoni jkollha wieħed biss.
cust-soldier-help = Suldat alleat li jrid jinġabar: niżżel ħelikopter inqas minn 40 m minnu u ibqa' wieqaf għal 10 sekondi.
cust-soldier-only-target = Il-ġbir tiegħu huwa l-uniku għan tal-missjoni.
cust-issue-two-soldiers = suldat wieħed biss jista' jistenna li jinġabar
cust-issue-soldier-target = is-suldat irid ikun l-uniku għan
cust-issue-soldier-settings = ħassar is-suldat u erġa' qiegħdu
cust-issue-soldier-helicopter = hemm bżonn ħelikopter biex jinġabar is-suldat
cust-aircraft = Ajruplan
cust-count = ajruplani
cust-wingmen = wingmen
cust-vehicles = vetturi
cust-start = Bidu
cust-start-air = FL-ARJA
cust-start-ground = AJRUDROM
cust-start-carrier = VETTURA TAL-AJRUPLANI
cust-starts-at = Jibda minn { $base }
cust-snap-other = M'hemmx bażi tan-naħa tiegħu hemm: jibda mill-bażi tan-naħa l-oħra.
cust-snap-none = M'hemmx bażi bħal din fit-teatru: jibda fl-arja.
cust-heading = Rotta
cust-delay = Jibda wara
cust-route = Rotta
cust-add-waypoints = ŻID PUNTI
    .facts =
        Imbagħad ikklikkja fuq il-mappa biex iżżid punti tar-rotta
        Kaxkar il-punti biex iċċaqlaqhom, il-klikk tal-lemin ineħħi wieħed
cust-adding-waypoints = LESTEJT
cust-loop = ĊIRKWITU
    .facts =
        Wara l-aħħar punt itir (isuq) ir-rotta mill-ġdid
cust-action-continue = Kompli
cust-action-attack = Attakka
cust-action-cap = CAP
cust-action-armed-recon = Rikonoxximent armat
cust-action-sead = SEAD
cust-action-hold = Stenna
cust-action-land = Inżel
cust-remove-waypoint = Neħħi l-punt
cust-no-target = Għad m'hemmx mira
cust-pick = AGĦŻEL
cust-lands-at = Jinżel f'{ $base }
cust-altitude = Altitudni
cust-delete-unit = ĦASSAR L-UNITÀ
cust-ready = Lesta biex ittir.
cust-issues = X'tirranġa:
cust-issue-no-player = qiegħed l-ajruplan tiegħek (UNITAJIET, L-ajruplan tiegħek)
cust-issue-two-players = ajruplan wieħed biss jista' jkun tiegħek
cust-issue-no-primary = agħżel mira primarja
cust-issue-missing-target = mira m'għadhiex hemm
cust-issue-no-base = { $unit }: m'għandux bażi minn fejn jibda
cust-issue-enemy-base = { $unit }: jibda mill-bażi tan-naħa l-oħra
cust-issue-player-loop = ir-rotta tiegħek ma tistax tkun ċirkwitu
cust-issue-theater = teatru mhux magħruf
cust-zoom-in = Kabbar
cust-zoom-out = Ċekken
cust-zoom-fit = It-teatru kollu

## The briefing

cust-briefing-title = Missjoni tiegħek
cust-briefing-none = Xejn
cust-briefing-primary = Eqred: { $targets }
cust-briefing-secondary = Sekondarji: { $targets }
cust-briefing-defend = Iddefendi: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Mistennija ajruplani tal-attakk tal-għadu fuq { $place }. Żomm l-ajru sakemm jitreġġgħu lura: wieħed biss li jgħaddi jista' joħroġha mis-servizz.
scen-intercept = It-twissija bikrija tirrapporta { $aircraft } fi triqthom lejn { $place }. Waqqagħhom qabel ma jaslu.
scen-escorted = Jeskortawhom ajruplani tal-ġlied.
scen-cas-column = Kolonna tal-għadu ta' { $count } vetturi korazzati miexja qrib { $place }. Sibha u eqridha.
scen-cas-group = { $count } vetturi korazzati tal-għadu nġabru madwar { $place }. Eqridhom qabel ma jkomplu triqthom.
scen-armour = { $count } vetturi korazzati qrib { $place }
