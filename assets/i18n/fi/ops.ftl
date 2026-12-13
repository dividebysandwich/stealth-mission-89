# Kampanjan Ops-näyttö (src/campaign/ops.rs).

ops-thunderstorms = UKKOSMYRSKYJÄ
ops-wx-short = SÄÄ { $now }, { $next } KLO { $at }
ops-wx-line = { $weather } Muuttuu: { $next } klo { $at }.
ops-clock = PÄIVÄ { $day }  { $time }
ops-landed-at = LASKEUTUNUT: { $base }
ops-ground-crew = Maahenkilöstö on valmiina
ops-rearm = ASEISTUS JA TANKKAUS
ops-end-sortie = PÄÄTÄ LENTO
ops-on-server = PALVELIMELLA { $server }
ops-serving = PALVELEE
ops-tab-missions = TEHTÄVÄT
ops-tab-map = SOTAKARTTA
ops-tab-flights = LENNOT
ops-tab-air-defence = ILMATORJUNTA
ops-tab-forces = VOIMAT
ops-tab-players = PELAAJAT
ops-tab-debrief = PURKU
ops-tab-log = LOKI
ops-tab-chat = CHAT
ops-top-campaign = KAMPANJA
ops-view-war = SOTA
ops-view-ground = MAA
ops-view-weather = SÄÄ
ops-bar-missions = Tehtäviä taululla: { $count }
ops-bar-hint = Napsauta kohdemerkkiä tai TEHTÄVÄT valitaksesi, yksikköä katsoaksesi sitä suorana
ops-filter-all = KAIKKI
ops-filter-attack = HYÖKKÄYS
ops-filter-support = TUKI
ops-watch = KATSO
ops-blue = SININEN { $count }
ops-red = PUNAINEN { $count }
ops-war-over = Sota on ohi
ops-running = Sotasimulaatio käynnissä
ops-save-exit = TALLENNA JA POISTU
ops-disconnect = KATKAISE YHTEYS
ops-leave-local = TALLENNA JA POISTU KAMPANJASTA?
    .text = Sota pysähtyy, kunnes jatkat sitä. Ilmassa olevat koneet menetetään; käynnissä olevat maihinnousut alkavat alusta tukikohdasta.
ops-leave-host = TALLENNA JA LOPETA KAMPANJAN ISÄNNÖINTI?
    .text = Liittyneiden pelaajien yhteys katkeaa ja sota pysähtyy, kunnes jatkat sitä. Ilmassa olevat koneet menetetään; käynnissä olevat maihinnousut alkavat alusta tukikohdasta.
ops-leave-client = KATKAISE YHTEYS PALVELIMEEN?
    .text = Kampanja jatkuu palvelimella; täällä ei tallenneta mitään. Lentosi päättyy.
ops-leave-stay = Jos haluat jäädä, valitse toinen painike vasemmalta.
ops-unit-destroyed = Tuhottu: { $unit }. Takaisin operaatioihin

## Tehtävät

ops-section-missions = Tehtävät
ops-threat = UHKA { $threat }
ops-no-missions = Ei tehtäviä: rintama on hiljainen
ops-ai-helicopter = Tekoälyn helikopteri hoitaa sen ajassa { $time }, ellei UH-60:n lentäjä ehdi ensin
ops-defences = Puolustus: SAM-asemia { $sams }, uhka { $threat }
ops-recon-intel = TIEDUSTELUTIETO
ops-order-insertion = TILAA MAIHINNOUSU
    .facts = Lennä saattajana suojaamassa niitä tai johda ne perille UH-60:llä
ops-from = Lähtö
ops-planned-by-group = Ryhmän suunnittelema
ops-stores = { $aircraft } - aseistus: { $stores }
ops-fly-uh60 = LENNÄ UH-60:LLÄ
ops-accept = HYVÄKSY TEHTÄVÄ
ops-fly-with-ai = LENTOONLÄHTÖ
ops-take-control = OTA OHJAT
    .facts = Jatka tekoälyn osaston koneella siitä, missä se on
ops-join-gunner = LIITY AMPUJAKSI
    .facts = Istu tämän koneen ampujan konsolille: käännä maalinosoitussäiliötä ja ammu sivutykeillä, kun sen lentäjä lentää
    .ai = Istu tämän koneen ampujan konsolille: tekoäly kiertää pistettä, jota pidät maalinosoitussäiliöllä
ops-planning = SUUNNITTELEE: { $pilots }
ops-flying = LENTÄÄ: { $pilots }
ops-package = PAKETTI, mukana { $kinds }: saavuta täällä kaksi lajia { $mins } min sisällä, +{ $bonus } pistettä kustakin
ops-sead-on-way = Tekoälyn SEAD on matkalla
ops-request-sead = PYYDÄ TEKOÄLYN SEAD ({ $cost } materiaalia, { $aircraft } konetta)
    .facts = Omat iskukoneet hyökkäävät tämän paikan SAM-asemaan ennen sinua
    .disabled = Materiaali tai koneet maassa eivät riitä (katso VOIMAT)

## Säännöt, materiaali, voimat

ops-rule-damage = realistiset vauriot
ops-rule-guidance = realistinen ohjaus
ops-rule-no-crashes = ei syöksyjä
ops-rule-time = jatkuva aika
ops-rule-friendly-fire = omien tulitus
ops-rule-airframe-losses = menetykset maksavat resursseja
ops-rule-no-ai-missions = ei omia tekoälytehtäviä
ops-rule-classic = klassinen
ops-materiel = MATERIAALI
ops-materiel-blue = SININEN { $materiel } (+{ $income }/h)
ops-materiel-red = PUNAINEN { $materiel } (+{ $income }/h)
ops-crew-tempo = VIHOLLISEN TAHTI ×{ $pace }
ops-due = T-{ $mins } min
ops-due-now = NYT
ops-front-blue = RINTAMA: SININEN ETENEE
ops-front-red = RINTAMA: PUNAINEN ETENEE
ops-front-even = RINTAMA: PITÄÄ
ops-operation = { $place } valtaus:
ops-friendly = OMAT
ops-enemy = VIHOLLINEN
ops-section-forces = Voimat
ops-places-held = Hallitut paikat
ops-materiel-row = Materiaali
ops-income = Tulo tunnissa
ops-income-from = lähde
ops-income-sources = { $base } + paikkoja { $places } x { $per_place } + kaupunkeja { $cities } x { $per_city }
ops-fighters-ground = Hävittäjät maassa
ops-helicopters-ground = Helikopterit maassa
ops-in-air = Ilmassa
ops-in-air-value = hävittäjiä { $fighters }, iskukoneita { $strike }, helikoptereita { $helicopters }
ops-since-start = Alusta lähtien
ops-earned = ansaittu
ops-repairs = korjaukset
ops-operations = lennot, iskut, maihinnousut
ops-new-aircraft = uudet koneet
ops-lost = menetetty (kaupungit, lentäjät)
ops-section-how = Näin se toimii
ops-how =
    Kumpikin osapuoli ansaitsee materiaalia joka tunti: perusmäärän sekä lisää jokaisesta hallitsemastaan paikasta ja jokaisesta ehjästä kaupungista. Pommita vihollisen kaupunkeja (ERISTYS) leikataksesi sen tuloja.
    Tekoäly maksaa kaikesta, mitä se tekee: korjauksista, jokaisesta hävittäjälennosta, iskuista ja omista maihinnousuistaan. Jos materiaali loppuu, sen vauriot jäävät korjaamatta ja sen koneet pysyvät kotona.
    Tekoäly lentää vain koneilla, jotka sillä on; alasammutut ovat poissa, laskeutuneet lentävät taas. Joka tunti kumpikin osapuoli ostaa uusia, kunhan materiaalia riittää.
    Sinulta ei lopu mikään: koneesi, tukikohtasi (pommitettuina tai ei) ja omien maihinnousutilaustesi helikopterit ovat aina saatavilla.
ops-how-repairs = Kumpikin puoli korjaa vain muutaman kohteen kerrallaan (enemmän, kun ehjiä kaupunkeja on enemmän), rintamaa lähimmät ensin, ja pian korjauksen jälkeen uudelleen tuhottu kohde vie joka kerta kauemmin.
ops-how-airframes = Menetykset maksavat resursseja: jokainen lentäjän menettämä kone on yksi hävittäjä tai helikopteri vähemmän omalle tekoälylle.
ops-section-prices = Hinnat
ops-price-airfield = Lentokentän korjaus
ops-price-sam = SAM-aseman korjaus
ops-price-city = Kaupungin jälleenrakennus
ops-price-ship = Laivan korjaus
ops-price-gun = Tykki tai MANPADS-ryhmä
ops-price-sortie = Hävittäjälento
ops-price-raid = Isku
ops-price-insertion = Tekoälyn maihinnousu
ops-price-fighter = Uusi hävittäjä
ops-price-helicopter = Uusi helikopteri
ops-price-city-lost = Kaupunki tuhottu (menetetty)
ops-price-captured = Lentäjä vangittu (menetetty)

## Sotakartta

ops-click-to-watch = { $unit } - katso napsauttamalla
ops-section-legend = Selite
ops-legend-friendly-airfield = Oma lentokenttä
ops-legend-enemy-airfield = Vihollisen lentokenttä
ops-legend-city = Oma / vihollisen kaupunki
ops-legend-airfield = Oma / vihollisen lentokenttä
ops-legend-insertion = Maahanlaskun reitti
ops-legend-missions = Taulun tehtävät
ops-legend-defence-reach = Ilmatorjunta-asemat ja kantama
ops-watch-hint = Napsauta yksikköä seurataksesi sitä livenä
ops-map-hint = Pyörä: zoom, vedä: panoroi
ops-patriot = Patriot-patteri
ops-nasams = NASAMS-patteri
ops-manned-by = Miehittäjä: { $pilot }
ops-manned-by-other = Toinen pelaaja miehittää
ops-control = OHJAA
    .facts = Ota sen konsoli haltuun

## Purku, loppu, loki, chat

ops-no-sortie = Ei vielä lentoja
ops-section-sortie = Lento
ops-achieved = TAVOITE SAAVUTETTU
ops-not-achieved = TAVOITETTA EI SAAVUTETTU
ops-waiting-raid = ODOTTAA ISKUA
ops-waiting-insertion = ODOTTAA MAIHINNOUSUA
ops-flight-time = Lentoaika { $mins } min
ops-kills = Tuhotut: koneita { $air }, maassa { $ground }
ops-kill-near = { $what } - { $place }
ops-kill-weapon = { $what } - { $place } ({ $weapon }, { $km } km)
ops-crew = Miehistö: { $names }
ops-points = { $points } pistettä
ops-points-bonus = { $points } pistettä (pakettibonus +{ $bonus })
ops-campaign-points = { $rank } - kampanjapisteet { $points }
ops-campaign-record = Kampanja: lentoja { $sorties }, tavoitteita saavutettu { $won }
ops-section-meanwhile = Sillä välin
ops-section-effects = Vaikutuksesi sotaan
ops-victory = VOITTO
    .text = Vihollisella ei ole enää yhtään lentokenttää: operaatioalue on meidän.
ops-defeat = TAPPIO
    .text = Omia lentokenttiä ei ole jäljellä: operaatioalue on menetetty.
ops-end-day = Päivä { $day }. Omat paikat { $friendly }, vihollisen paikat { $enemy }.
ops-next-campaign = SEURAAVA KAMPANJA ALKAA: { $time }
ops-next-campaign-now = SEURAAVA KAMPANJA ALKAA
ops-next-from-menu = Aloita seuraava kampanja päävalikosta.
ops-section-log = Kampanjaloki
ops-section-chat = Chat
ops-no-messages = Ei vielä viestejä
ops-message = Viesti
    .hint = Kirjoita viesti, Enter lähettää
ops-send = LÄHETÄ

## Tehtävänanto

ops-briefing = TEHTÄVÄNANTO
ops-briefing-line = Lähtö: { $base } - { $km } km kohteeseen - { $aircraft } - aseistus: { $stores }
brief-choose-aircraft = VALITSE KONE
brief-aircraft-for = Koneet tukikohdassa { $base }: { $kind }
brief-next = SEURAAVA: { $step }
brief-from = { $aircraft } tukikohdasta { $base }, kohteeseen { $km } km
ops-route-locked = Reitti lukittu: lentäjät { $pilots }
ops-route-threats = REITTI JA UHKAT
ops-take-off = LENTOON
ops-radars-shown = Näytetyt tutkat: omien koneiden havaitsemat, yhä toiminnassa

## Pelaajat

ops-section-players = Pelaajat
ops-col-name = NIMI
ops-col-status = TILA
ops-col-sorties = LENNOT
ops-col-points = PISTEET
ops-col-pilot = LENTÄJÄ
ops-col-objectives = TAVOITTEET
ops-col-kills = TUHOT ILMA/MAA
ops-col-medal = PARAS MITALI
ops-you = (sinä)
ops-host = ISÄNTÄ
ops-status-planning = Suunnittelee: { $title }
ops-status-board = Tehtävätaululla
ops-status-flying = Lentää: { $title } - { $aircraft }
ops-status-reconnecting = Yhteys katkennut - kone odottaa { $seconds } s
ops-status-gunner = Ampujana lentäjän { $pilot } koneessa: { $title } - { $aircraft }
ops-flown = { $flown } (saavutettu { $won })
ops-section-leaderboard = Tulostaulu
ops-alone = Lennät yksin. Lentääksesi yhdessä isännöi tämä kampanja päävalikon MONINPELI-kohdasta.
ops-rules = Tämän kampanjan säännöt (säilyvät alusta asti): { $rules }
ops-no-sorties = Ei vielä lentoja
ops-ai-load = Tekoälyhelikopteri ottaa kuorman { $time } kuluttua, jos UH-60-lentäjä ei sitä tee
ops-ai-takes-off = Lentoonlähtö { $time } kuluttua
ops-ai-aircraft = Tekoäly { $aircraft }
ops-cargo-in = Kuorma { $delivered } / { $loads } perillä - kopterikenttä odottaa vielä { $time } h
ops-rule-classic-terrain = klassinen maasto
ops-rule-classic-ai-flight = klassinen tekoälyn lento
ops-layers-hint = TASOT (oikealla ylhäällä): mitä kartta näyttää
ops-map-tab = KARTTA
ops-on-radio = RADIOSSA
ops-mute = MYKISTÄ
    .facts = Kuule (tai älä) tämä pelaaja radiossa
ops-unmute = ÄÄNI PÄÄLLE

## Flights

ops-section-flights = Omat lennot
ops-no-flights = Ei omia koneita ilmassa tai odottamassa lentoonlähtöä
ops-flight-pilot = Lentäjä:
ops-flight-gunner = Ampuja:
ops-seat-ai = Tekoäly
ops-seat-free = vapaa
ops-flight-airborne = Ilmassa
ops-flight-on-ground = Maassa
ops-flight-starting = Käynnistää
ops-wind-rising = Tuuli voimistuu noin { $kt } solmuun.
ops-filter-frags = FRAGIT
ops-fragged-by = FRAG: { $pilot }
fr-frag-mission = FRAG-TEHTÄVÄ
    .facts = Luo oma tehtävä: valitse tehtävän tyyppi ja kohde kartalta
fr-title = FRAG-TEHTÄVÄ
fr-banner = FRAG { $kind }: napsauta kohdetta kartalla
fr-hint-sead = Napsauta kartalla 1–{ $max } tunnettua vihollisen SAM-asemaa tai tutkaa, kaikki enintään 30 km:n päässä ensimmäisestä
fr-hint-strike = Napsauta vihollisen lentokenttää kartalla
fr-hint-interdiction = Napsauta kartalla vihollisen kaupunkia, lentokenttää tai strategista laitosta
fr-hint-cas = Napsauta kartalla paikkakuntaa, jolla on vihollisen ilmatorjuntaa, patteria, Iskander-TELiä tai -laukaisupaikkaa tai panssarikolonnaa (vihollisen kolonna pysäytetään, omalle raivataan tie)
fr-hint-recon = Napsauta vihollisen paikkakuntaa kartalla
fr-hint-anti-ship = Napsauta vihollisen alusta kartalla
fr-hint-cap = Napsauta kartalla pistettä, joka pidetään
fr-none-picked = Kohdetta ei valittu
fr-remove = Poista
tk-strike = TOMAHAWK-ISKU
    .facts = Tilaa risteilyohjuksia tukialusosaston saattoaluksilta kartan maaliin materiaalia vastaan
tk-banner = TOMAHAWK-ISKU: napsauta maalia kartalla
tk-hint = Napsauta kartalla tunnettua vihollisen ilmatorjuntaohjusasemaa, lentokenttää, alusta, laitosta tai patteria
tk-missiles = Ohjuksia
tk-cost = { $cost } materiaalia · osuma noin { $mins } min käskystä
tk-order = TILAA
fr-open = Avoimet FRAGisi: { $count } / { $max }
fr-targets = Kohteita: { $count }
fr-frag = FRAG
    .facts = Laita tehtävä taululle. Sinä, muut pelaajat tai tekoäly voivat lentää sen
fr-cancel-frag = PERUUTA FRAG
