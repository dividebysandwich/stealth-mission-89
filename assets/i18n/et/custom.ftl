# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = OMA MISSIOON
    .facts =
        Missioonid, mille ehitad ise missiooniredaktoris
        Paiguta üksused, määra nende marsruudid, vali sihtmärgid
        Salvesta, ekspordi ja impordi neid failidena

## The list

cust-list-note = SINU MISSIOONID
cust-none = Omi missioone veel pole. Vajuta UUS, et üks ehitada.
cust-unnamed = (nimetu)
cust-row = { $theater } · { $date } { $time } · { $units } üksust
cust-row-issues = { $count ->
    [one] Enne lendu tuleb parandada 1 asi
   *[other] Enne lendu tuleb parandada { $count } asja
}
cust-unreadable = Ei saanud lugeda: { $error }
cust-new = UUS
    .facts =
        Uus missioon redaktoris
cust-edit = MUUDA
    .facts =
        Avab missiooni redaktoris
cust-copy = KOPEERI
    .facts =
        Salvestab missioonist koopia uue nimega
cust-delete = KUSTUTA
    .facts =
        Kustutab missiooni (küsib enne)
cust-delete-confirm = TÕESTI KUSTUTA
cust-export = EKSPORDI
    .facts =
        Kirjutab missiooni jagamiseks JSON-faili
cust-import = IMPORDI
    .facts =
        Loeb missiooni JSON-failist
        Lauaarvutis: ekspordikaustast, või lohista fail aknale
cust-fly = LENDA
    .facts =
        Lendab missiooni
    .issues = Paranda enne ära, mida redaktor loetleb
cust-exported = Eksporditud: { $path }
cust-downloaded = Eksporditud: brauser salvestab faili
cust-copied = Kopeeritud lõikelauale
cust-import-none = Kaustas { $path } pole imporditavaid JSON-faile
cust-import-pick = Vali imporditav fail:
cust-paste = Kleebi missiooni JSON:
cust-imported = Imporditud „{ $name }”
cust-import-failed = Ei saanud importida: { $error }

## The editor

cust-editor = MISSIOONIREDAKTOR
cust-unsaved = SALVESTAMATA
cust-name = Nimi
    .hint = Missiooni nimi
cust-save = SALVESTA
    .facts =
        Salvestab missiooni sinu missioonide hulka
    .unnamed = Anna missioonile enne nimi
cust-saved = Salvestatud
cust-leave-unsaved = Missioonis on salvestamata muudatusi.
cust-leave = LAHKU SALVESTAMATA
cust-theater-clears = Teine operatsiooniala või ajastu eemaldab üksused, lennuväljade pooled ja sihtmärgid.
cust-change-theater = MUUDA
cust-page-mission = MISSIOON
cust-page-units = ÜKSUSED
cust-date = Kuupäev
cust-year = A
cust-month = K
cust-day = P
cust-defences = Operatsiooniala õhutõrje
    .switch = ALA ÕHUTÕRJE
    .facts =
        Operatsiooniala enda SAM-kohad ja kahurid vaenlase paikade ümber
        Iga koht lähima lennuvälja poolel
cust-briefing = Briifing
    .hint = Mida piloodile enne lendu räägitakse
cust-help-mission = Määra siin operatsiooniala, kuupäev ja ilm, seejärel paiguta üksused lehel ÜKSUSED. Klõpsa kaardil lennuväljal, et määrata selle pool.
cust-blue = SININE
cust-red = PUNANE
cust-cat-player = Sinu lennuk
cust-cat-aircraft = Lennukid
cust-cat-helicopters = Kopterid
cust-cat-air-defence = Õhutõrje
cust-cat-armour = Soomustehnika
cust-cat-ships = Laevad
cust-cat-structures = Hooned
cust-player-placed = Sinu lennuk on juba paigutatud: teine tuleb eemaldada.
cust-other-side-types = Teise poole tüübid:
cust-battery = { $system } patarei
cust-red-sam-sites = Selle loendi patarei võib seista kõikjal, laskeseadmed radari ümber. Sisse saab lülitada ka sõjatandri enda SAM-positsioone: klõpsa kaardil mõnda.
cust-help-place = Klõpsa kaardil, et see paigutada.
cust-help-units = Vali üksus, seejärel klõpsa kaardil, et see paigutada.
cust-in-water = See asub vees: selle koht on maismaal.
cust-ship-aground = See laev või osa selle teekonnast on maismaal: laevad vajavad vett.
cust-help-route = Klõpsa kaardil, et lisada marsruudipunkte. ESC lõpetab.
cust-help-pick = Klõpsa kaardil sihtmärgil.
cust-help-select = Klõpsa kaardil üksusel, lennuväljal, SAM-kohal või asulal. Lohista üksusi ja marsruudipunkte, et neid liigutada.
cust-nothing-selected = Midagi pole valitud
cust-primary = PÕHISIHTMÄRK
cust-secondary-optional = TEISENE (VALIKULINE)
cust-defend = KAITSE
    .facts =
        See peab ellu jääma, mitte hävima
        Täidetud nende minutite järel või kui ründajad on läinud
cust-defend-row = Kaitse: { $target } ({ $minutes } min)
cust-target = Sihtmärk
cust-owner = Pool
cust-sam-site = SAM-koht
cust-place = Asula
cust-sam-radar = SAM-süsteem
cust-site-off = Väljas
cust-site-theater = Ala oma
cust-site-help = Missiooni alguses asub siin selle süsteemi vaenlase koht.
cust-player-unit = Sinu lennuk
cust-side = Pool
cust-type = Tüüp
cust-waiting-soldier = Sõduri animatsioon
cust-soldier-lookout = 1. Vaatab kaugusse
cust-soldier-kneeling = 2. Põlvitab ja lehvitab
cust-soldier-waving = 3. Seisab ja lehvitab
cust-cat-rescue = Päästmine
cust-soldier = Ootav sõdur
cust-soldier-placed = Sõdur on paigutatud: missioonil saab olla ainult üks.
cust-soldier-help = Oma sõdur, kes tuleb üles korjata: maandu kopteriga temast vähem kui 40 m kaugusele ja püsi 10 sekundit paigal.
cust-soldier-only-target = Tema pardale võtmine on missiooni ainus eesmärk.
cust-issue-two-soldiers = korjamist saab oodata ainult üks sõdur
cust-issue-soldier-target = sõdur peab olema ainus eesmärk
cust-issue-soldier-settings = kustuta sõdur ja paiguta ta uuesti
cust-issue-soldier-helicopter = sõduri korjamiseks on vaja kopterit
cust-aircraft = Lennuk
cust-count = lennukit
cust-wingmen = tiivameest
cust-vehicles = sõidukit
cust-start = Start
cust-start-air = ÕHUS
cust-start-ground = LENNUVÄLI
cust-start-carrier = LENNUKIKANDJA
cust-starts-at = Startib: { $base }
cust-snap-other = Seal pole tema poole baasi: ta startib teise poole baasist.
cust-snap-none = Sellist baasi operatsioonialal pole: ta startib õhus.
cust-heading = Kurss
cust-delay = Startib pärast
cust-route = Marsruut
cust-add-waypoints = LISA PUNKTE
    .facts =
        Seejärel klõpsa kaardil, et lisada marsruudipunkte
        Lohista punkte, et neid liigutada, parem klõps eemaldab punkti
cust-adding-waypoints = VALMIS
cust-loop = KORDUV
    .facts =
        Pärast viimast punkti lendab (sõidab) see marsruudi uuesti läbi
cust-action-continue = Jätka
cust-action-attack = Ründa
cust-action-cap = CAP
cust-action-armed-recon = Relvastatud luure
cust-action-sead = SEAD
cust-action-hold = Oota
cust-action-land = Maandu
cust-remove-waypoint = Eemalda punkt
cust-no-target = Sihtmärki veel pole
cust-pick = VALI
cust-lands-at = Maandub: { $base }
cust-altitude = Kõrgus
cust-delete-unit = KUSTUTA ÜKSUS
cust-ready = Valmis lendama.
cust-issues = Parandada:
cust-issue-no-player = paiguta oma lennuk (ÜKSUSED, Sinu lennuk)
cust-issue-two-players = sinu oma saab olla ainult üks lennuk
cust-issue-no-primary = vali põhisihtmärk
cust-issue-missing-target = üks sihtmärk on kadunud
cust-issue-no-base = { $unit }: pole baasi, kust startida
cust-issue-enemy-base = { $unit }: startib teise poole baasist
cust-issue-player-loop = sinu marsruut ei saa olla korduv
cust-issue-theater = tundmatu operatsiooniala
cust-zoom-in = Suurenda
cust-zoom-out = Vähenda
cust-zoom-fit = Kogu operatsiooniala

## The briefing

cust-briefing-title = Oma missioon
cust-briefing-none = Puudub
cust-briefing-primary = Hävita: { $targets }
cust-briefing-secondary = Teisesed: { $targets }
cust-briefing-defend = Kaitse: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Koha { $place } kohale oodatakse vaenlase ründelennukeid. Hoia õhuruumi, kuni nad on tagasi löödud: ka üksainus läbipääsenu võib selle rivist välja viia.
scen-intercept = Eelhoiatus teatab: { $aircraft } on teel sihtkohta { $place }. Tulista nad alla enne kohalejõudmist.
scen-escorted = Neid saadavad hävitajad.
scen-cas-column = Vaenlase { $count } soomukist koosnev kolonn liigub paiga { $place } lähedal. Leia ja hävita see.
scen-cas-group = { $count } vaenlase soomukit on kogunenud paiga { $place } ümbrusse. Hävita need enne, kui nad edasi liiguvad.
scen-armour = { $count } soomukit paiga { $place } lähedal
