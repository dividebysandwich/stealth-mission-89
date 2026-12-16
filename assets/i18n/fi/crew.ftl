## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Miehistö
crew-name-pilot = Lentäjä
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Ampuja

## The menu's lines: what the player says

radio-crew-route = Reitti...
radio-crew-altitude = Korkeus...
radio-crew-pattern = Hyökkäystapa...
radio-crew-next-waypoint = Seuraava reittipiste
radio-crew-prev-waypoint = Edellinen reittipiste
radio-crew-direct-primary = Suoraan päätavoitteelle
radio-crew-direct-secondary = Suoraan sivutavoitteelle
radio-crew-home = Vie meidät kotiin
radio-crew-orbit = Kaarra tässä
radio-crew-noe = Vie meidät alas NOE-lentoon
radio-crew-low = Mene matalalle
radio-crew-medium = Mene keskikorkeuteen
radio-crew-high = Mene korkealle
radio-crew-level = Vaakahyökkäys
radio-crew-dive = Syöksyhyökkäys
radio-crew-popup = Pop-up-hyökkäys
radio-crew-laydown = Matalapudotus
radio-crew-loft = Heittohyökkäys
radio-crew-abort = Keskeytä hyökkäys
radio-crew-attack-primary = Hyökkää päätavoitteeseen
radio-crew-attack-secondary = Hyökkää sivutavoitteeseen
radio-crew-engage-air = Torju lähin ilmauhka
radio-crew-engage-ground = Torju lähin maauhka
radio-crew-hold-fire = Älä ammu
radio-crew-resume = Jatka

## The AI pilot's answers and calls

crew-ack-waypoint = Kuitti, ohjaan reittipisteelle { $waypoint }
crew-ack-direct-primary = Kuitti, suoraan päätavoitteelle
crew-ack-direct-secondary = Kuitti, suoraan sivutavoitteelle
crew-ack-home = Kuitti, suunta kotiin
crew-ack-orbit = Kuitti, kaarran tässä
crew-ack-noe = Kuitti, mennään pintaan
crew-ack-low = Kuitti, menen matalalle
crew-ack-medium = Kuitti, nousen keskikorkeuteen
crew-ack-high = Kuitti, menen korkealle
crew-ack-level = Kuitti, vaakahyökkäys
crew-ack-dive = Kuitti, syöksytään päälle
crew-ack-popup = Kuitti, pop-up-hyökkäys
crew-ack-laydown = Kuitti, matalapudotus
crew-ack-loft = Kuitti, heitetään kaarelta
crew-ack-abort = Kuitti, irti maalista, takaisin reitille
crew-ack-resume = Kuitti, jatkan
crew-unable-no-point = Kielteinen, reitillä ei ole sellaista pistettä
crew-unable-no-attack = Hyökkäystä ei ole käynnissä
crew-say-reached = Reittipiste { $waypoint }, jatketaan reittiä
crew-say-taking-off = Lähden nousuun
crew-say-landing = Tulossa laskuun
crew-say-run-in = Lähestyn maalia
crew-say-bombs-away = Pommit irti
crew-say-shrike-away = Shrike irti
crew-say-again = Ei pudotusta, tulen uudelleen
crew-say-off-target = Irti maalista, takaisin reitillä
crew-say-target-destroyed = Maali tuhottu, takaisin reitillä
crew-say-engaging = Hyökkään banditin kimppuun
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Ohjus, väistö vasemmalle
crew-say-break-right = Ohjus, väistö oikealle
crew-say-rolling-in = Kaarran sisään
crew-say-popping-up = Vedän ylös pop-upiin
crew-say-pulling-up = Vedän ylös

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Kuitti, hoidan päätavoitteen
crew-ack-attack-secondary = Kuitti, hoidan sivutavoitteen
crew-ack-engage-air = Kuitti, bandit kello { $clock }, { $miles } mailia
crew-ack-engage-ground = Kuitti, uhka kello { $clock }, { $miles } mailia
crew-ack-hold-fire = En ammu
crew-unable-primary-done = Päätavoite on hoidettu
crew-unable-secondary-done = Sivutavoite on hoidettu
crew-unable-no-bandit = Ei banditia tutkassa
crew-unable-no-threat = Ei maauhkaa näkyvissä
crew-say-designated = Maali osoitettu, kello { $clock }, { $miles } mailia
crew-say-locked = Lukittu, kello { $clock }, { $miles } mailia
crew-say-primary-destroyed = Päätavoite tuhottu
crew-say-secondary-destroyed = Sivutavoite tuhottu
crew-say-splash = Splash one
crew-say-threat-destroyed = Maali tuhottu
crew-say-good-kill = Hyvä pudotus
crew-say-good-hits = Hyviä osumia
wing-say-splash = Splash one, hieno laukaus, johtaja
wing-say-good-hits = Hyviä osumia, johtaja
crew-say-resuming = Jatkan
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Ulkona gimbaalin rajoista, käännä vasemmalle
crew-say-bandit = Bandit, kello { $clock }, { $miles } mailia
crew-say-spike = Spike, { $label }, kello { $clock }
crew-say-launch = Laukaisu, kello { $clock }
crew-say-contact = Kontakti, kello { $clock }, { $miles } mailia, kysyn tunnusta
crew-say-friendly = IFF sanoo oma, jätän sen
