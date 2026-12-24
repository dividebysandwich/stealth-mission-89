# Pelin viestit HUD:lla ja lennon 2D-peittokuvissa (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD piirtää ne isoin kirjaimin ilman aksentteja;
# avioniikan omat sanat (CCIP, THR, KM, MAX...) pysyvät englanniksi.

hud-no-ejection-seat = EI KATAPULTTI-ISTUINTA
hud-catapult-power = TÄYSI TEHO LAUKAISUUN
hud-catapult-wait = ODOTTAA KATAPULTTIA
hud-waypoint-reached = Reittipiste { $waypoint } saavutettu
hud-crew-landing = Lentäjä: laskeutumislähestyminen
hud-crew-takeoff = Lentäjä: lentoonlähtö
hud-select-camera = VALITSE KAMERA
hud-open-bay = AVAA RUUMA
hud-camera-page = SIVU { $page }
hud-target-in-view-shoot = KOHDE NÄKYVISSÄ - KUVAA
hud-target-in-view = KOHDE NÄKYVISSÄ
hud-aim-at-target = TÄHTÄÄ KOHTEESEEN
hud-photo = KUVA { $state }
hud-rearmed = Aseistettu ja tankattu
hud-jett-select = Valitse pudotettava ripustin
hud-jettisoned = Ripustin { $station } pudotettu
hud-jett-off = Valikoiva pudotus pois
hud-jett-station = Pudotus: ripustin { $station } { $store }
hud-iff = IFF-kysely
hud-observing = Tarkkailu - lopeta tehtävä valikosta
hud-landed-rearm = Laskeuduttu - aseista tai päätä lento
hud-divert-accept = Uudelleenohjaus: { $title } - { $key } hyväksyy
hud-objective-achieved = Tavoite saavutettu

## Tehtävän lopetusnäyttö

end-accomplished = suoritettu
end-not-accomplished = ei suoritettu
end-primary = Päätavoite { $result }
end-secondary = Sivutavoite { $result }
end-kills = Tuhotut: koneita { $air }, maakohteita { $ground }
end-time = Tehtävän kesto { $time }
end-damage = Vauriot: osumia { $hits }
end-training = Harjoitustehtävä

## Alasammutun lentäjän paneeli

csar-flare = MERKKITULI
csar-faster = NOPEAMMIN
csar-normal = NORMAALI AIKA
csar-skip = OHITA EVAKUOINTI
csar-parachute = LASKUVARJO AUKI
csar-on-ground = MAASSA
csar-down = ALHAALLA VIHOLLISEN ALUEELLA
csar-pickup = PELASTUS   UH-60 YLLÄ - NOUTO
csar-inbound = PELASTUS   UH-60 { $km } KM { $direction } - LÄHESTYY
csar-fire-flare = PELASTUS   UH-60 { $km } KM { $direction } - AMMU MERKKITULI KUN LÄHELLÄ
csar-enemy = VIHOLLINEN    HINDEJÄ { $count }, LÄHIN { $km } KM
csar-flares = MERKKITULET   { $count }      MAASSA { $time }

## Yhteistyön ilmoitukset paneelilla, ilmatorjuntakonsolin huomautus

notice-joined = { $pilot } liittyi
notice-left = { $pilot } poistui
notice-lost-connection = { $pilot } menetti yhteyden
st-select-track = Valitse ensin kohde
hud-auto-hover = AUTOMAATTILEVITAATIO
hud-auto-start-on = AUTOMAATTIKÄYNNISTYS
hud-auto-start-off = AUTOMAATTIKÄYNNISTYS POIS
hud-auto-start-done = MOOTTORIT KÄYVÄT
hud-hover-too-fast = LIIAN NOPEA LEVITAATIOON (YLI { $knots } KT)
csar-abort = KESKEYTÄ
radio-wing-title = SIIPIMIES
radio-wing-engage = Hyökkää maaliini
radio-wing-sams = Hyökkää SAM-asemiin
radio-wing-cover = Suojaa minua
radio-wing-rejoin = Liity takaisin
radio-wing-rtb = Palaa tukikohtaan
radio-wing-trail = Jonoon
radio-wing-spread = Rinnalle
radio-wing-ground = Hyökkää maamaaleihin
radio-wing-air = Hyökkää ilmamaaleihin
radio-wing-type = Hyökkää tämän tyypin maaleihin
radio-wing-callsign = Kakkonen
radio-menu-title = RADIO
radio-station-wingman = Siipimies
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Pyydä tilannekuva
radio-awacs-bogey-dope = Lähin vihollinen
radio-awacs-reinforce = Pyydä vahvistuksia
radio-awacs-nearest-base = Lähin oma tukikohta
radio-atc-title = ATC
radio-atc-approach = Pyydä lähestymistä
radio-atc-weather = Pyydä säätiedot
radio-station-ground = Maahenkilöstö
radio-ground-power = Kytke maavirta
radio-ground-air = Kytke käynnistysilma
radio-ground-disconnect = Irrota
hud-ground-power = MAA: VIRTA PÄÄLLÄ
hud-ground-air = MAA: ILMA PÄÄLLÄ
hud-ground-disconnected = MAA: IRROTETTU
radio-panel-hint = KOSKETA + LIIPAISIN, TAI SAUVA: YLÖS/ALAS, OIKEA = KUTSU, VASEN = TAKAISIN
