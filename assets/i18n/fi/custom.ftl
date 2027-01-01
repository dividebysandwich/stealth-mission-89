# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = OMA TEHTÄVÄ
    .facts =
        Tehtävät, jotka rakennat itse tehtäväeditorissa
        Sijoita yksiköt, aseta niiden reitit, valitse kohteet
        Tallenna, vie ja tuo ne tiedostoina

## The list

cust-list-note = OMAT TEHTÄVÄSI
cust-none = Omia tehtäviä ei vielä ole. Paina UUSI rakentaaksesi sellaisen.
cust-unnamed = (nimetön)
cust-row = { $theater } · { $date } { $time } · { $units } yksikköä
cust-row-issues = { $count ->
    [one] 1 korjattava asia ennen kuin sillä voi lentää
   *[other] { $count } korjattavaa asiaa ennen kuin sillä voi lentää
}
cust-unreadable = Ei voitu lukea: { $error }
cust-new = UUSI
    .facts =
        Uusi tehtävä editorissa
cust-edit = MUOKKAA
    .facts =
        Avaa tehtävän editorissa
cust-copy = KOPIOI
    .facts =
        Tallentaa tehtävästä kopion uudella nimellä
cust-delete = POISTA
    .facts =
        Poistaa tehtävän (kysyy ensin)
cust-delete-confirm = POISTA VARMASTI
cust-export = VIE
    .facts =
        Kirjoittaa tehtävän JSON-tiedostoon jaettavaksi
cust-import = TUO
    .facts =
        Lukee tehtävän JSON-tiedostosta
        Työpöydällä: vientikansiosta, tai pudota tiedosto ikkunaan
cust-fly = LENNÄ
    .facts =
        Lennä tehtävä
    .issues = Korjaa ensin editorin luettelemat asiat
cust-exported = Viety: { $path }
cust-downloaded = Viety: selain tallentaa tiedoston
cust-copied = Kopioitu leikepöydälle
cust-import-none = Ei tuotavia JSON-tiedostoja kansiossa { $path }
cust-import-pick = Valitse tuotava tiedosto:
cust-paste = Liitä tehtävän JSON:
cust-imported = Tuotu ”{ $name }”
cust-import-failed = Ei voitu tuoda: { $error }

## The editor

cust-editor = TEHTÄVÄEDITORI
cust-unsaved = EI TALLENNETTU
cust-name = Nimi
    .hint = Tehtävän nimi
cust-save = TALLENNA
    .facts =
        Tallentaa tehtävän omiin tehtäviisi
    .unnamed = Anna tehtävälle ensin nimi
cust-saved = Tallennettu
cust-leave-unsaved = Tehtävässä on tallentamattomia muutoksia.
cust-leave = POISTU TALLENTAMATTA
cust-theater-clears = Toinen operaatioalue tai aikakausi poistaa yksiköt, lentokenttien puolet ja kohteet.
cust-change-theater = VAIHDA
cust-page-mission = TEHTÄVÄ
cust-page-units = YKSIKÖT
cust-date = Päivämäärä
cust-year = V
cust-month = K
cust-day = P
cust-defences = Operaatioalueen ilmatorjunta
    .switch = ALUEEN ILMATORJUNTA
    .facts =
        Operaatioalueen omat SAM-paikat ja tykit vihollisen paikkojen ympärillä
        Kukin paikka lähimmän lentokentän puolella
cust-briefing = Tehtävänanto
    .hint = Mitä lentäjälle kerrotaan ennen lentoa
cust-help-mission = Aseta tässä operaatioalue, päivämäärä ja sää, ja sijoita sitten yksiköt YKSIKÖT-sivulla. Napsauta kartalla lentokenttää asettaaksesi sen puolen.
cust-blue = SININEN
cust-red = PUNAINEN
cust-cat-player = Oma koneesi
cust-cat-aircraft = Lentokoneet
cust-cat-helicopters = Helikopterit
cust-cat-air-defence = Ilmatorjunta
cust-cat-armour = Panssarit
cust-cat-ships = Laivat
cust-cat-structures = Rakennukset
cust-player-placed = Oma koneesi on jo sijoitettu: toinen on poistettava.
cust-other-side-types = Toisen puolen tyypit:
cust-battery = { $system }-patteri
cust-red-sam-sites = Tämän luettelon patteri voi seistä missä tahansa, laukaisulavetit tutkansa ympärillä. Myös alueen omat SAM-asemat voi kytkeä päälle: napsauta asemaa kartalla.
cust-help-place = Napsauta karttaa sijoittaaksesi sen.
cust-help-units = Valitse yksikkö ja napsauta sitten karttaa sijoittaaksesi sen.
cust-in-water = Tämä on vedessä: sen paikka on maalla.
cust-ship-aground = Tämä laiva tai osa sen reitistä on maalla: laivat tarvitsevat vettä alleen.
cust-help-route = Napsauta karttaa lisätäksesi reittipisteitä. ESC lopettaa.
cust-help-pick = Napsauta kohdetta kartalla.
cust-help-select = Napsauta kartalla yksikköä, lentokenttää, SAM-paikkaa tai paikkakuntaa. Siirrä yksiköitä ja reittipisteitä vetämällä.
cust-nothing-selected = Mitään ei ole valittu
cust-primary = PÄÄKOHDE
cust-secondary-optional = TOISSIJAINEN (VALINNAINEN)
cust-defend = PUOLUSTA
    .facts =
        Sen on selvittävä, ei tuhouduttava
        Valmis näiden minuuttien jälkeen tai kun hyökkääjät ovat poissa
cust-defend-row = Puolusta: { $target } ({ $minutes } min)
cust-target = Kohde
cust-owner = Puoli
cust-sam-site = SAM-paikka
cust-place = Paikkakunta
cust-sam-radar = SAM-järjestelmä
cust-site-off = Pois
cust-site-theater = Operaatioalueen
cust-site-help = Tämän järjestelmän vihollisasema on tässä tehtävän alkaessa.
cust-player-unit = Oma koneesi
cust-side = Puoli
cust-type = Tyyppi
cust-waiting-soldier = Sotilaan animaatio
cust-soldier-lookout = 1. Tähystää horisonttiin
cust-soldier-kneeling = 2. Polvillaan vilkuttaen
cust-soldier-waving = 3. Seisten vilkuttaen
cust-cat-rescue = Pelastus
cust-soldier = Odottava sotilas
cust-soldier-placed = Sotilas on sijoitettu: tehtävässä voi olla vain yksi.
cust-soldier-help = Noudettava oma sotilas: laskeudu helikopterilla alle 40 m päähän hänestä ja pysy paikallasi 10 sekuntia.
cust-soldier-only-target = Hänen noutonsa on tehtävän ainoa tavoite.
cust-issue-two-soldiers = vain yksi sotilas voi odottaa noutoa
cust-issue-soldier-target = sotilaan on oltava ainoa tavoite
cust-issue-soldier-settings = poista sotilas ja sijoita hänet uudelleen
cust-issue-soldier-helicopter = sotilaan noutoon tarvitaan helikopteri
cust-aircraft = Kone
cust-count = konetta
cust-wingmen = siipimiestä
cust-vehicles = ajoneuvoa
cust-start = Lähtö
cust-start-air = ILMASSA
cust-start-ground = LENTOKENTTÄ
cust-start-carrier = LENTOTUKIALUS
cust-starts-at = Lähtee kohteesta { $base }
cust-snap-other = Siellä ei ole sen puolen tukikohtaa: se lähtee toisen puolen tukikohdasta.
cust-snap-none = Operaatioalueella ei ole sellaista tukikohtaa: se lähtee ilmasta.
cust-heading = Suunta
cust-delay = Lähtee kuluttua
cust-route = Reitti
cust-add-waypoints = LISÄÄ REITTIPISTEITÄ
    .facts =
        Napsauta sitten karttaa lisätäksesi reittipisteitä
        Siirrä reittipisteitä vetämällä, oikea napsautus poistaa yhden
cust-adding-waypoints = VALMIS
cust-loop = SILMUKKA
    .facts =
        Viimeisen reittipisteen jälkeen se lentää (ajaa) reitin uudelleen
cust-action-continue = Jatka
cust-action-attack = Hyökkää
cust-action-cap = CAP
cust-action-armed-recon = Aseellinen tiedustelu
cust-action-sead = SEAD
cust-action-hold = Odota
cust-action-land = Laskeudu
cust-remove-waypoint = Poista reittipiste
cust-no-target = Ei vielä kohdetta
cust-pick = VALITSE
cust-lands-at = Laskeutuu kohteeseen { $base }
cust-altitude = Korkeus
cust-delete-unit = POISTA YKSIKKÖ
cust-ready = Valmis lennettäväksi.
cust-issues = Korjattavaa:
cust-issue-no-player = sijoita oma koneesi (YKSIKÖT, Oma koneesi)
cust-issue-two-players = vain yksi kone voi olla sinun
cust-issue-no-primary = valitse pääkohde
cust-issue-missing-target = kohde on kadonnut
cust-issue-no-base = { $unit }: ei tukikohtaa, josta lähteä
cust-issue-enemy-base = { $unit }: lähtee toisen puolen tukikohdasta
cust-issue-player-loop = oma reittisi ei voi olla silmukka
cust-issue-theater = tuntematon operaatioalue
cust-zoom-in = Lähennä
cust-zoom-out = Loitonna
cust-zoom-fit = Koko operaatioalue

## The briefing

cust-briefing-title = Oma tehtävä
cust-briefing-none = Ei mitään
cust-briefing-primary = Tuhoa: { $targets }
cust-briefing-secondary = Toissijaiset: { $targets }
cust-briefing-defend = Puolusta: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Vihollisen rynnäkkökoneita odotetaan kohteeseen { $place }. Pidä ilmatila, kunnes ne on torjuttu: yksikin läpi päässyt voi lamauttaa kohteen.
scen-intercept = Ennakkovaroitus: { $aircraft } matkalla kohteeseen { $place }. Ammu ne alas ennen kuin ne ehtivät perille.
scen-escorted = Hävittäjät saattavat niitä.
scen-cas-column = Vihollisen { $count } panssariajoneuvon kolonna on liikkeellä lähellä paikkaa { $place }. Etsi ja tuhoa se.
scen-cas-group = { $count } vihollisen panssariajoneuvoa on kokoontunut paikan { $place } ympärille. Tuhoa ne ennen kuin ne jatkavat matkaa.
scen-armour = { $count } panssariajoneuvoa lähellä paikkaa { $place }
