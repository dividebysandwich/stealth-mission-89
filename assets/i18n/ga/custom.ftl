# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = MISEAN DE DO CHUID FÉIN
    .facts =
        Misin a thógann tú féin san eagarthóir misin
        Cuir aonaid ina n-áit, socraigh a mbealaí, roghnaigh na spriocanna
        Sábháil, easpórtáil agus iompórtáil iad mar chomhaid

## The list

cust-list-note = DO MHISIN
cust-none = Níl aon mhisin de do chuid féin fós. Brúigh NUA chun ceann a thógáil.
cust-unnamed = (gan ainm)
cust-row = { $theater } · { $date } { $time } · aonaid: { $units }
cust-row-issues = { $count ->
    [one] Rud amháin le socrú sular féidir é a eitilt
    [two] Dhá rud le socrú sular féidir é a eitilt
    [few] { $count } rud le socrú sular féidir é a eitilt
    [many] { $count } rud le socrú sular féidir é a eitilt
   *[other] { $count } rud le socrú sular féidir é a eitilt
}
cust-unreadable = Níorbh fhéidir é a léamh: { $error }
cust-new = NUA
    .facts =
        Misean nua san eagarthóir
cust-edit = CUIR IN EAGAR
    .facts =
        Osclaíonn sé an misean san eagarthóir
cust-copy = CÓIPEÁIL
    .facts =
        Sábhálann sé cóip den mhisean faoi ainm nua
cust-delete = SCRIOS
    .facts =
        Scriosann sé an misean (fiafraíonn sé ar dtús)
cust-delete-confirm = SCRIOS DÁIRÍRE
cust-export = EASPÓRTÁIL
    .facts =
        Scríobhann sé an misean i gcomhad JSON le roinnt
cust-import = IOMPÓRTÁIL
    .facts =
        Léann sé misean ó chomhad JSON
        Ar an ríomhaire: ón bhfillteán easpórtálacha, nó scaoil comhad ar an bhfuinneog
cust-fly = EITIL
    .facts =
        Eitlíonn tú an misean
    .issues = Socraigh ar dtús a bhfuil liostaithe ag an eagarthóir
cust-exported = Easpórtáilte go { $path }
cust-downloaded = Easpórtáilte: sábhálann an brabhsálaí an comhad
cust-copied = Cóipeáilte chuig an ngearrthaisce
cust-import-none = Níl aon chomhaid JSON le hiompórtáil in { $path }
cust-import-pick = Roghnaigh comhad le hiompórtáil:
cust-paste = Greamaigh JSON an mhisin:
cust-imported = Iompórtáilte: "{ $name }"
cust-import-failed = Níorbh fhéidir é a iompórtáil: { $error }

## The editor

cust-editor = EAGARTHÓIR MISIN
cust-unsaved = GAN SÁBHÁIL
cust-name = Ainm
    .hint = Ainm an mhisin
cust-save = SÁBHÁIL
    .facts =
        Sábhálann sé an misean i measc do mhisin
    .unnamed = Tabhair ainm don mhisean ar dtús
cust-saved = Sábháilte
cust-leave-unsaved = Tá athruithe sa mhisean nach bhfuil sábháilte.
cust-leave = FÁG GAN SÁBHÁIL
cust-theater-clears = Baineann amharclann nó ré eile na haonaid, taobhanna na n-aerpháirceanna agus na spriocanna.
cust-change-theater = ATHRAIGH
cust-page-mission = MISEAN
cust-page-units = AONAID
cust-date = Dáta
cust-year = B
cust-month = M
cust-day = L
cust-defences = Aerchosaint na hamharclainne
    .switch = AERCHOSAINT NA HAMHARCLAINNE
    .facts =
        Suíomhanna SAM na hamharclainne féin agus na gunnaí timpeall áiteanna an namhad
        Gach suíomh ar thaobh na haerpháirce is gaire dó
cust-briefing = Eolas
    .hint = An méid a insítear don phíolóta roimh an eitilt
cust-help-mission = Socraigh an amharclann, an dáta agus an aimsir anseo, ansin cuir na haonaid ina n-áit ar an leathanach AONAID. Cliceáil aerpháirc ar an léarscáil chun a taobh a shocrú.
cust-blue = GORM
cust-red = DEARG
cust-cat-player = D'aerárthach
cust-cat-aircraft = Aerárthaí
cust-cat-helicopters = Héileacaptair
cust-cat-air-defence = Aerchosaint
cust-cat-armour = Armúr
cust-cat-ships = Longa
cust-cat-structures = Foirgnimh
cust-player-placed = Tá d'aerárthach curtha cheana féin: caithfidh an dara ceann imeacht.
cust-other-side-types = Cineálacha an taoibh eile:
cust-battery = Bataire { $system }
cust-red-sam-sites = Is féidir ceallra ón liosta seo a chur áit ar bith, a lainseálaithe timpeall ar a radar. Is féidir suíomhanna SAM an cheantair féin a chur ar siúl freisin: cliceáil ar cheann ar an léarscáil.
cust-help-place = Cliceáil ar an léarscáil chun é a chur ann.
cust-help-units = Roghnaigh aonad, ansin cliceáil ar an léarscáil chun é a chur ann.
cust-in-water = Tá sé seo san uisce: ar an talamh is cóir dó a bheith.
cust-ship-aground = Tá an long seo nó cuid dá bealach ar an talamh: teastaíonn uisce ó longa.
cust-help-route = Cliceáil ar an léarscáil chun pointí bealaigh a chur leis. ESC nuair atá tú réidh.
cust-help-pick = Cliceáil an sprioc ar an léarscáil.
cust-help-select = Cliceáil aonad, aerpháirc, suíomh SAM nó áit ar an léarscáil. Tarraing aonaid agus pointí bealaigh chun iad a bhogadh.
cust-nothing-selected = Níl aon rud roghnaithe
cust-primary = PRÍOMHSPRIOC
cust-secondary-optional = TÁNAISTEACH (ROGHNACH)
cust-defend = COSAIN
    .facts =
        Caithfidh sé maireachtáil, gan a bheith scriosta
        Déanta tar éis na nóiméad seo, nó nuair atá na hionsaitheoirí imithe
cust-defend-row = Cosain: { $target } ({ $minutes } min)
cust-target = Sprioc
cust-owner = Taobh
cust-sam-site = Suíomh SAM
cust-place = Áit
cust-sam-radar = Córas SAM
cust-site-off = As
cust-site-theater = De réir na hamharclainne
cust-site-help = Tá suíomh namhad den chóras seo anseo nuair a thosaíonn an misean.
cust-player-unit = D'aerárthach
cust-side = Taobh
cust-type = Cineál
cust-waiting-soldier = Beochan an tsaighdiúra
cust-soldier-lookout = 1. Ag faire na spéire
cust-soldier-kneeling = 2. Ar leathghlúin, ag croitheadh láimhe
cust-soldier-waving = 3. Ina sheasamh, ag croitheadh láimhe
cust-cat-rescue = Tarrtháil
cust-soldier = Saighdiúir ag fanacht
cust-soldier-placed = Tá an saighdiúir curtha: níl ach duine amháin i misean.
cust-soldier-help = Saighdiúir cairdiúil le bailiú: tuirling héileacaptar laistigh de 40 m uaidh agus fan socair ar feadh 10 soicind.
cust-soldier-only-target = Is é é a bhailiú an t-aon chuspóir sa mhisean.
cust-issue-two-soldiers = ní féidir ach le saighdiúir amháin fanacht le bailiú
cust-issue-soldier-target = caithfidh an saighdiúir a bheith ina aon chuspóir
cust-issue-soldier-settings = scrios an saighdiúir agus cuir arís é
cust-issue-soldier-helicopter = tá héileacaptar ag teastáil chun an saighdiúir a bhailiú
cust-aircraft = Aerárthach
cust-count = aerárthaí
cust-wingmen = sciathánaithe
cust-vehicles = feithiclí
cust-start = Tús
cust-start-air = SAN AER
cust-start-ground = AERPHÁIRC
cust-start-carrier = IOMPRÓIR
cust-starts-at = Tosaíonn sé ag { $base }
cust-snap-other = Níl bunáit dá thaobh féin ansin: tosaíonn sé ag bunáit an taoibh eile.
cust-snap-none = Níl a leithéid de bhunáit san amharclann: tosaíonn sé san aer.
cust-heading = Cúrsa
cust-delay = Tosaíonn sé tar éis
cust-route = Bealach
cust-add-waypoints = CUIR POINTÍ LEIS
    .facts =
        Ansin cliceáil ar an léarscáil chun pointí bealaigh a chur leis
        Tarraing pointí chun iad a bhogadh, baineann deaschliceáil ceann
cust-adding-waypoints = DÉANTA
cust-loop = LÚB
    .facts =
        Tar éis a phointe deiridh eitlíonn (tiomáineann) sé an bealach arís
cust-action-continue = Lean ar aghaidh
cust-action-attack = Ionsaigh
cust-action-cap = CAP
cust-action-armed-recon = Taiscéalaíocht armtha
cust-action-sead = SEAD
cust-action-hold = Fan
cust-action-land = Tuirling
cust-remove-waypoint = Bain an pointe
cust-no-target = Gan sprioc fós
cust-pick = ROGHNAIGH
cust-lands-at = Tuirlingíonn sé ag { $base }
cust-altitude = Airde
cust-delete-unit = SCRIOS AONAD
cust-ready = Réidh le heitilt.
cust-issues = Le socrú:
cust-issue-no-player = cuir d'aerárthach ann (AONAID, D'aerárthach)
cust-issue-two-players = ní féidir ach aerárthach amháin a bheith agat
cust-issue-no-primary = roghnaigh príomhsprioc
cust-issue-missing-target = tá sprioc imithe
cust-issue-no-base = { $unit }: níl bunáit aige le tosú uaidh
cust-issue-enemy-base = { $unit }: tosaíonn sé ag bunáit an taoibh eile
cust-issue-player-loop = ní féidir le do bhealach lúbadh
cust-issue-theater = amharclann anaithnid
cust-zoom-in = Zúmáil isteach
cust-zoom-out = Zúmáil amach
cust-zoom-fit = An amharclann ar fad

## The briefing

cust-briefing-title = Misean de do chuid féin
cust-briefing-none = Dada
cust-briefing-primary = Scrios: { $targets }
cust-briefing-secondary = Tánaisteach: { $targets }
cust-briefing-defend = Cosain: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Táthar ag súil le haerárthaí ionsaithe namhad os cionn { $place }. Coinnigh an spéir go dtí go gcuirfear ar gcúl iad: is leor ceann amháin a thiocfaidh tríd chun í a chur as feidhm.
scen-intercept = Tuairiscíonn an luathrabhadh { $aircraft } ar an mbealach go { $place }. Leag iad sula sroicheann siad í.
scen-escorted = Tá trodairí á dtionlacan.
scen-cas-column = Tá colún namhad de { $count } feithicil armúrtha ag gluaiseacht in aice le { $place }. Aimsigh agus scrios é.
scen-cas-group = Tá { $count } feithicil armúrtha namhad cruinnithe timpeall { $place }. Scrios iad sula mbogann siad ar aghaidh.
scen-armour = { $count } feithicil armúrtha in aice le { $place }
