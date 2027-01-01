# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = SAVA MISIJA
    .facts =
        Misijos, kurias patys sukuriate misijų redaktoriuje
        Išdėstykite vienetus, nustatykite jų maršrutus, pasirinkite tikslus
        Išsaugokite, eksportuokite ir importuokite jas kaip failus

## The list

cust-list-note = JŪSŲ MISIJOS
cust-none = Savų misijų dar nėra. Paspauskite NAUJA, kad sukurtumėte.
cust-unnamed = (be pavadinimo)
cust-row = { $theater } · { $date } { $time } · vienetų: { $units }
cust-row-issues = { $count ->
    [one] Prieš skrydį reikia ištaisyti { $count } dalyką
    [few] Prieš skrydį reikia ištaisyti { $count } dalykus
    [many] Prieš skrydį reikia ištaisyti { $count } dalyko
   *[other] Prieš skrydį reikia ištaisyti { $count } dalykų
}
cust-unreadable = Nepavyko perskaityti: { $error }
cust-new = NAUJA
    .facts =
        Nauja misija redaktoriuje
cust-edit = REDAGUOTI
    .facts =
        Atveria misiją redaktoriuje
cust-copy = KOPIJUOTI
    .facts =
        Išsaugo misijos kopiją nauju pavadinimu
cust-delete = IŠTRINTI
    .facts =
        Ištrina misiją (pirma paklausia)
cust-delete-confirm = TIKRAI IŠTRINTI
cust-export = EKSPORTUOTI
    .facts =
        Įrašo misiją į JSON failą, kad galėtumėte ja pasidalinti
cust-import = IMPORTUOTI
    .facts =
        Nuskaito misiją iš JSON failo
        Kompiuteryje: iš eksporto aplanko, arba numeskite failą ant lango
cust-fly = SKRISTI
    .facts =
        Skrendama misija
    .issues = Pirma ištaisykite tai, ką išvardija redaktorius
cust-exported = Eksportuota į { $path }
cust-downloaded = Eksportuota: failą išsaugo naršyklė
cust-copied = Nukopijuota į iškarpinę
cust-import-none = Aplanke { $path } nėra JSON failų importuoti
cust-import-pick = Pasirinkite failą importuoti:
cust-paste = Įklijuokite misijos JSON:
cust-imported = Importuota „{ $name }“
cust-import-failed = Nepavyko importuoti: { $error }

## The editor

cust-editor = MISIJŲ REDAKTORIUS
cust-unsaved = NEIŠSAUGOTA
cust-name = Pavadinimas
    .hint = Misijos pavadinimas
cust-save = IŠSAUGOTI
    .facts =
        Išsaugo misiją tarp jūsų misijų
    .unnamed = Pirma suteikite misijai pavadinimą
cust-saved = Išsaugota
cust-leave-unsaved = Misijoje yra neišsaugotų pakeitimų.
cust-leave = IŠEITI NEIŠSAUGOJUS
cust-theater-clears = Kitas operacijų teatras ar era pašalina vienetus, aerodromų puses ir tikslus.
cust-change-theater = KEISTI
cust-page-mission = MISIJA
cust-page-units = VIENETAI
cust-date = Data
cust-year = M
cust-month = Mėn
cust-day = D
cust-defences = Teatro priešlėktuvinė gynyba
    .switch = TEATRO PRIEŠLĖKTUVINĖ GYNYBA
    .facts =
        Paties teatro SAM vietos ir pabūklai aplink priešo vietoves
        Kiekviena vieta artimiausio aerodromo pusėje
cust-briefing = Instruktažas
    .hint = Ką pilotui pasako prieš skrydį
cust-help-mission = Čia nustatykite teatrą, datą ir orą, tada puslapyje VIENETAI išdėstykite vienetus. Spustelėkite aerodromą žemėlapyje, kad nustatytumėte jo pusę.
cust-blue = MĖLYNIEJI
cust-red = RAUDONIEJI
cust-cat-player = Jūsų orlaivis
cust-cat-aircraft = Orlaiviai
cust-cat-helicopters = Sraigtasparniai
cust-cat-air-defence = Priešlėktuvinė gynyba
cust-cat-armour = Šarvuočiai
cust-cat-ships = Laivai
cust-cat-structures = Pastatai
cust-player-placed = Jūsų orlaivis jau padėtas: antrąjį reikia pašalinti.
cust-other-side-types = Kitos pusės tipai:
cust-battery = { $system } baterija
cust-red-sam-sites = Šio sąrašo baterija gali stovėti bet kur, paleidimo įrenginiai aplink jos radarą. Galima įjungti ir paties regiono SAM pozicijas: spustelėkite vieną žemėlapyje.
cust-help-place = Spustelėkite žemėlapyje, kad padėtumėte.
cust-help-units = Pasirinkite vienetą, tada spustelėkite žemėlapyje, kad jį padėtumėte.
cust-in-water = Tai stovi vandenyje: jo vieta sausumoje.
cust-ship-aground = Šis laivas arba jo maršruto dalis yra sausumoje: laivams reikia vandens.
cust-help-route = Spustelėkite žemėlapyje, kad pridėtumėte maršruto taškų. ESC – baigti.
cust-help-pick = Spustelėkite tikslą žemėlapyje.
cust-help-select = Spustelėkite vienetą, aerodromą, SAM vietą ar vietovę žemėlapyje. Vilkite vienetus ir maršruto taškus, kad juos perkeltumėte.
cust-nothing-selected = Nieko nepasirinkta
cust-primary = PAGRINDINIS
cust-secondary-optional = ANTRINIS (NEPRIVALOMA)
cust-defend = GINTI
    .facts =
        Turi išlikti, o ne būti sunaikintas
        Įvykdyta po šių minučių arba kai nebelieka puolėjų
cust-defend-row = Ginti: { $target } ({ $minutes } min)
cust-target = Tikslas
cust-owner = Pusė
cust-sam-site = SAM vieta
cust-place = Vietovė
cust-sam-radar = SAM sistema
cust-site-off = Išjungta
cust-site-theater = Kaip teatre
cust-site-help = Misijos pradžioje čia stovi šios sistemos priešo vieta.
cust-player-unit = Jūsų orlaivis
cust-side = Pusė
cust-type = Tipas
cust-waiting-soldier = Kario animacija
cust-soldier-lookout = 1. Žvalgosi į tolį
cust-soldier-kneeling = 2. Klūpi ir moja
cust-soldier-waving = 3. Stovi ir moja
cust-cat-rescue = Gelbėjimas
cust-soldier = Laukiantis karys
cust-soldier-placed = Karys jau pastatytas: misijoje gali būti tik vienas.
cust-soldier-help = Savas karys, kurį reikia paimti: nutūpkite sraigtasparniu arčiau nei 40 m nuo jo ir 10 sekundžių nejudėkite.
cust-soldier-only-target = Jo paėmimas yra vienintelis misijos tikslas.
cust-issue-two-soldiers = paėmimo gali laukti tik vienas karys
cust-issue-soldier-target = karys turi būti vienintelis tikslas
cust-issue-soldier-settings = pašalinkite karį ir pastatykite jį iš naujo
cust-issue-soldier-helicopter = kariui paimti reikia sraigtasparnio
cust-aircraft = Orlaivis
cust-count = orlaiviai
cust-wingmen = sparnininkai
cust-vehicles = mašinos
cust-start = Startas
cust-start-air = ORE
cust-start-ground = AERODROMAS
cust-start-carrier = LĖKTUVNEŠIS
cust-starts-at = Startuoja iš { $base }
cust-snap-other = Ten nėra jo pusės bazės: jis startuoja iš kitos pusės bazės.
cust-snap-none = Tokios bazės teatre nėra: jis startuoja ore.
cust-heading = Kursas
cust-delay = Startuoja po
cust-route = Maršrutas
cust-add-waypoints = PRIDĖTI TAŠKŲ
    .facts =
        Tada spustelėkite žemėlapyje, kad pridėtumėte maršruto taškų
        Vilkite taškus, kad juos perkeltumėte, dešinysis spustelėjimas pašalina tašką
cust-adding-waypoints = BAIGTI
cust-loop = KARTOTI
    .facts =
        Po paskutinio taško jis vėl skrenda (važiuoja) maršrutu
cust-action-continue = Tęsti
cust-action-attack = Pulti
cust-action-cap = CAP
cust-action-armed-recon = Ginkluota žvalgyba
cust-action-sead = SEAD
cust-action-hold = Laukti
cust-action-land = Nusileisti
cust-remove-waypoint = Pašalinti tašką
cust-no-target = Tikslo dar nėra
cust-pick = PASIRINKTI
cust-lands-at = Nusileidžia { $base }
cust-altitude = Aukštis
cust-delete-unit = IŠTRINTI VIENETĄ
cust-ready = Paruošta skrydžiui.
cust-issues = Ištaisyti:
cust-issue-no-player = padėkite savo orlaivį (VIENETAI, Jūsų orlaivis)
cust-issue-two-players = jūsų gali būti tik vienas orlaivis
cust-issue-no-primary = pasirinkite pagrindinį tikslą
cust-issue-missing-target = vieno tikslo nebėra
cust-issue-no-base = { $unit }: nėra bazės startui
cust-issue-enemy-base = { $unit }: startuoja iš kitos pusės bazės
cust-issue-player-loop = jūsų maršrutas negali kartotis
cust-issue-theater = nežinomas teatras
cust-zoom-in = Priartinti
cust-zoom-out = Nutolinti
cust-zoom-fit = Visas teatras

## The briefing

cust-briefing-title = Sava misija
cust-briefing-none = Nėra
cust-briefing-primary = Sunaikinti: { $targets }
cust-briefing-secondary = Antriniai: { $targets }
cust-briefing-defend = Ginti: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Virš { $place } laukiama priešo smogiamųjų lėktuvų. Laikykite dangų, kol jie bus atremti: net vienas prasiveržęs gali išvesti taikinį iš rikiuotės.
scen-intercept = Išankstinis perspėjimas: { $aircraft } skrenda į { $place }. Numuškite juos, kol jie ten nepasiekė.
scen-escorted = Juos lydi naikintuvai.
scen-cas-column = Priešo šarvuotų mašinų kolona ({ $count }) juda netoli { $place }. Raskite ją ir sunaikinkite.
scen-cas-group = Aplink { $place } susibūrė priešo šarvuotos mašinos ({ $count }). Sunaikinkite jas, kol nepajudėjo toliau.
scen-armour = Šarvuotos mašinos netoli { $place }: { $count }
