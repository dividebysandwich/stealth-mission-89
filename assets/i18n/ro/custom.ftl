# Misiuni proprii: intrarea MISIUNE PROPRIE din meniul principal, lista misiunilor jucătorului și
# editorul de misiuni (src/custom_mission/), plus briefingul unei misiuni proprii
# (crates/stealth-mission/src/custom.rs).

## Meniul principal

menu-custom-mission = MISIUNE PROPRIE
    .facts =
        Misiuni construite chiar de dumneavoastră în editorul de misiuni
        Plasați unitățile, stabiliți-le rutele, alegeți țintele
        Salvați-le, exportați-le și importați-le ca fișiere

## Lista

cust-list-note = MISIUNILE DUMNEAVOASTRĂ
cust-none = Încă nu există misiuni proprii. Apăsați NOUĂ pentru a construi una.
cust-unnamed = (fără nume)
cust-row = { $theater } · { $date } { $time } · unități: { $units }
cust-row-issues = { $count ->
    [one] { $count } lucru de rezolvat înainte de zbor
    [few] { $count } lucruri de rezolvat înainte de zbor
   *[other] { $count } de lucruri de rezolvat înainte de zbor
}
cust-unreadable = Nu a putut fi citită: { $error }
cust-new = NOUĂ
    .facts =
        O misiune nouă în editor
cust-edit = EDITEAZĂ
    .facts =
        Deschide misiunea în editor
cust-copy = COPIAZĂ
    .facts =
        Salvează o copie a misiunii sub un nume nou
cust-delete = ȘTERGE
    .facts =
        Șterge misiunea (întreabă mai întâi)
cust-delete-confirm = ȘTERGE DEFINITIV
cust-export = EXPORTĂ
    .facts =
        Scrie misiunea într-un fișier JSON, pentru a o partaja
cust-import = IMPORTĂ
    .facts =
        Citește o misiune dintr-un fișier JSON
        Pe desktop: din dosarul de exporturi sau trageți un fișier pe fereastră
cust-fly = ZBOARĂ
    .facts =
        Zboară misiunea
    .issues = Rezolvați mai întâi ce listează editorul
cust-exported = Exportată în { $path }
cust-downloaded = Exportată: browserul salvează fișierul
cust-copied = Copiată în clipboard
cust-import-none = Niciun fișier JSON de importat în { $path }
cust-import-pick = Alegeți un fișier de importat:
cust-paste = Lipiți JSON-ul misiunii:
cust-imported = Importată: „{ $name }”
cust-import-failed = Nu s-a putut importa: { $error }

## Editorul

cust-editor = EDITOR DE MISIUNI
cust-unsaved = NESALVATĂ
cust-name = Nume
    .hint = Numele misiunii
cust-save = SALVEAZĂ
    .facts =
        Salvează misiunea printre misiunile dumneavoastră
    .unnamed = Dați mai întâi un nume misiunii
cust-saved = Salvată
cust-leave-unsaved = Misiunea are modificări nesalvate.
cust-leave = IEȘI FĂRĂ SALVARE
cust-theater-clears = Alt teatru de operații sau altă epocă elimină unitățile, taberele aerodromurilor și țintele.
cust-change-theater = SCHIMBĂ
cust-page-mission = MISIUNE
cust-page-units = UNITĂȚI
cust-date = Data
cust-year = A
cust-month = L
cust-day = Z
cust-defences = Apărarea teatrului
    .switch = APĂRAREA TEATRULUI
    .facts =
        Amplasamentele SAM proprii ale teatrului și tunurile din jurul localităților inamicului
        Fiecare amplasament în tabăra celui mai apropiat aerodrom
cust-briefing = Briefing
    .hint = Ce i se spune pilotului înainte de zbor
cust-help-mission = Aici setați teatrul de operații, data și vremea, apoi plasați unitățile pe pagina UNITĂȚI. Faceți clic pe un aerodrom de pe hartă pentru a-i stabili tabăra.
cust-blue = ALBASTRU
cust-red = ROȘU
cust-cat-player = Avionul dumneavoastră
cust-cat-aircraft = Avioane
cust-cat-helicopters = Elicoptere
cust-cat-air-defence = Apărare antiaeriană
cust-cat-armour = Blindate
cust-cat-ships = Nave
cust-cat-structures = Clădiri
cust-player-placed = Avionul dumneavoastră e deja plasat: al doilea trebuie să dispară.
cust-other-side-types = Tipurile celeilalte tabere:
cust-battery = Baterie { $system }
cust-red-sam-sites = O baterie din această listă poate sta oriunde, cu lansatoarele în jurul radarului. Pot fi pornite și pozițiile SAM proprii ale teatrului: faceți clic pe una pe hartă.
cust-help-place = Faceți clic pe hartă pentru a o plasa.
cust-help-units = Alegeți o unitate, apoi faceți clic pe hartă pentru a o plasa.
cust-in-water = Aceasta se află în apă: locul ei este pe uscat.
cust-ship-aground = Această navă sau o parte din ruta ei este pe uscat: navele au nevoie de apă.
cust-help-route = Faceți clic pe hartă pentru a adăuga waypointuri. ESC când ați terminat.
cust-help-pick = Faceți clic pe țintă pe hartă.
cust-help-select = Faceți clic pe o unitate, un aerodrom, un amplasament SAM sau o localitate de pe hartă. Trageți unitățile și waypointurile pentru a le muta.
cust-nothing-selected = Nimic selectat
cust-primary = PRINCIPALĂ
cust-secondary-optional = SECUNDARĂ (OPȚIONAL)
cust-defend = APĂRĂ
    .facts =
        Trebuie să supraviețuiască, nu să fie distrusă
        Îndeplinit după aceste minute sau când nu mai sunt atacatori
cust-defend-row = Apărați: { $target } ({ $minutes } min)
cust-target = Țintă
cust-owner = Tabără
cust-sam-site = Amplasament SAM
cust-place = Localitate
cust-sam-radar = Sistem SAM
cust-site-off = Oprit
cust-site-theater = Ca în teatru
cust-site-help = La începutul misiunii aici stă un amplasament inamic al acestui sistem.
cust-player-unit = Avionul dumneavoastră
cust-side = Tabără
cust-type = Tip
cust-waiting-soldier = Animația soldatului
cust-soldier-lookout = 1. Scrutează orizontul
cust-soldier-kneeling = 2. În genunchi, face semne
cust-soldier-waving = 3. În picioare, face semne
cust-cat-rescue = Salvare
cust-soldier = Soldat în așteptare
cust-soldier-placed = Soldatul este plasat: o misiune are unul singur.
cust-soldier-help = Un soldat aliat de recuperat: aterizați cu un elicopter la mai puțin de 40 m de el și stați nemișcat 10 secunde.
cust-soldier-only-target = Îmbarcarea lui este singurul obiectiv al misiunii.
cust-issue-two-soldiers = un singur soldat poate aștepta recuperarea
cust-issue-soldier-target = soldatul trebuie să fie singurul obiectiv
cust-issue-soldier-settings = ștergeți soldatul și plasați-l din nou
cust-issue-soldier-helicopter = este nevoie de un elicopter pentru a recupera soldatul
cust-aircraft = Avion
cust-count = avioane
cust-wingmen = coechipieri
cust-vehicles = vehicule
cust-start = Start
cust-start-air = ÎN AER
cust-start-ground = AERODROM
cust-start-carrier = PORTAVION
cust-starts-at = Pornește de la { $base }
cust-snap-other = Nicio bază a taberei sale acolo: pornește de la baza celeilalte tabere.
cust-snap-none = Nicio astfel de bază în teatru: pornește în aer.
cust-heading = Cap
cust-delay = Pornește după
cust-route = Rută
cust-add-waypoints = ADAUGĂ WAYPOINTURI
    .facts =
        Apoi faceți clic pe hartă pentru a adăuga waypointuri
        Trageți waypointurile pentru a le muta, clicul dreapta elimină unul
cust-adding-waypoints = GATA CU ADĂUGAREA
cust-loop = BUCLĂ
    .facts =
        După ultimul waypoint zboară (merge) din nou pe rută
cust-action-continue = Continuă
cust-action-attack = Atac
cust-action-cap = CAP
cust-action-armed-recon = Recunoaștere armată
cust-action-sead = SEAD
cust-action-hold = Așteptare
cust-action-land = Aterizare
cust-remove-waypoint = Elimină waypointul
cust-no-target = Încă nicio țintă
cust-pick = ALEGE
cust-lands-at = Aterizează la { $base }
cust-altitude = Altitudine
cust-delete-unit = ȘTERGE UNITATEA
cust-ready = Gata de zbor.
cust-issues = De rezolvat:
cust-issue-no-player = plasați-vă avionul (UNITĂȚI, Avionul dumneavoastră)
cust-issue-two-players = doar un avion poate fi al dumneavoastră
cust-issue-no-primary = alegeți o țintă principală
cust-issue-missing-target = o țintă a dispărut
cust-issue-no-base = { $unit }: nu are bază de unde să pornească
cust-issue-enemy-base = { $unit }: pornește de la baza celeilalte tabere
cust-issue-player-loop = ruta dumneavoastră nu poate fi buclă
cust-issue-theater = teatru de operații necunoscut
cust-zoom-in = Mărire
cust-zoom-out = Micșorare
cust-zoom-fit = Tot teatrul

## Briefingul

cust-briefing-title = Misiune proprie
cust-briefing-none = Niciuna
cust-briefing-primary = Distrugeți: { $targets }
cust-briefing-secondary = Secundare: { $targets }
cust-briefing-defend = Apărați: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Sunt așteptate avioane de atac inamice deasupra { $place }. Țineți cerul până sunt respinse: chiar și unul singur care trece îl poate scoate din luptă.
scen-intercept = Avertizarea timpurie raportează { $aircraft } în drum spre { $place }. Doborâți-le înainte să ajungă.
scen-escorted = Le escortează avioane de vânătoare.
scen-cas-column = O coloană inamică de { $count } vehicule blindate este în mișcare lângă { $place }. Găsiți-o și distrugeți-o.
scen-cas-group = { $count } vehicule blindate inamice s-au adunat în jurul { $place }. Distrugeți-le înainte să plece mai departe.
scen-armour = { $count } vehicule blindate lângă { $place }
