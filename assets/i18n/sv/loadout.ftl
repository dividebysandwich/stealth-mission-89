# Beväpningsredigeraren (src/loadout.rs). Vapennamnen är de verkliga och översätts inte.

loadout-none = Ingen
loadout-briefed = BRIEFAD
    .facts = Lasten som uppdraget briefades med
loadout-own = Din egen beväpning: den kommer igen på nästa uppdrag av det här slaget med det här flygplanet. { loadout-briefed } ger tillbaka uppdragets.
loadout-clear = RENSA
    .facts = Alla lastpunkter tomma
loadout-sync = SYNKA ROTE
    .facts = De andra på uppdraget som fortfarande är i genomgången får detta flygplan och denna beväpning
loadout-synced = Flygplan och beväpning från { $name }, uppdragets planerare
loadout-done = KLAR
loadout-no-hardpoints = Inga lastpunkter
loadout-no-stores = Det här flygplanet bär ingen last
loadout-fantasy = Finns inte på det verkliga flygplanet
loadout-empty = Tom
loadout-out-of-stock = Inget i lager för det här uppdraget
loadout-mirror = Samma på båda sidor
    .facts = Lastar även { $station }
loadout-stores = Last
loadout-stations = Stationer
loadout-click-drawing = Eller klicka på en station på ritningen
loadout-needs-equipment = Uppdraget kräver sin kamera eller sin specialutrustning

## Vad varje vapen är till för (vapentyp 0 till 20)

# AIM-9M Sidewinder
weapon-role-0 = Luft-luft, infraröd målsökning, kort räckvidd
# AIM-120A AMRAAM
weapon-role-1 = Luft-luft, radarmålsökning, medellång räckvidd
# AGM-88A HARM
weapon-role-2 = Antiradarrobot: radarer och SAM-ställningar
# Penguin 3 ASM
weapon-role-3 = Sjömålsrobot
# AGM-84A Harpoon
weapon-role-4 = Sjömålsrobot med lång räckvidd
# AGM-65 Maverick
weapon-role-5 = TV-styrd robot: fordon, bunkrar, byggnader
# GBU-12 Paveway
weapon-role-6 = Laserstyrd bomb: hårda mål
# Mk 20 Rockeye
weapon-role-7 = Klusterbomb: mjuka mål och ytmål
# Durandal
weapon-role-8 = Bomb för att kratera startbanor
# Mk 82 LDGP
weapon-role-9 = Fritt fallande bomb på 500 lb
# Mk 82 Snakeye
weapon-role-10 = Bromsad bomb på 500 lb för fällning på låg höjd
# Mk 20 Rockeye II
weapon-role-11 = Klusterbomb: pansar och ytmål
# Mk 122 Fireye
weapon-role-12 = Brandbomb
# CBU-72 FAE
weapon-role-13 = Bränsle-luft-sprängämne: ytmål
# Mk 35 incendiary
weapon-role-14 = Brandklusterbomb
# ISCB-1 mines
weapon-role-15 = Minor för områdesspärr
# IR/optical camera
weapon-role-16 = Spaningsbilder av målet
# 1900 lb fuel tank
weapon-role-17 = Extra bränsle, överförs när den fälls
# Special cargo
weapon-role-18 = Förnödenheter eller last för uppdraget
# 20 mm cannon
weapon-role-19 = Kanonen (ingen last)
# AGM-114 Hellfire
weapon-role-20 = Laserstyrd pansarvärnsrobot: flyger dit målpoden tittar

## Hur varje vapen används (räckvidder i HUD:ens km, höjder i fot)

employment-0 = Räckvidd: 1-12 km, längre rakt framifrån
employment-1 = Räckvidd: 1-38 km, längre rakt framifrån
employment-2 =
    Räckvidd: 9-50 km
    Avfyring: 5 000-20 000 ft
employment-3 =
    Räckvidd: 6-14 km (klassisk målsökning: 13-14 km)
    Avfyring: 100-500 ft
employment-4 =
    Räckvidd: 6-41 km
    Avfyring: 2 000-5 000 ft
employment-5 =
    Räckvidd: 5-10 km
    Avfyring: 2 000-5 000 ft
employment-6 =
    Räckvidd: 1,5 km till 2,5 gånger höjden, LOCK stadig (14 km från 15 000 ft, 18 km från 25 000 ft)
    Fällning: 15 000-25 000 ft
employment-8 =
    Räckvidd: 0,9-1,3 km före startbanan
    Fällning: 200-500 ft
employment-9 =
    Räckvidd: 5-11 km före målet
    Fällning: 3 000-20 000 ft
employment-12 =
    Räckvidd: 0,9-2,2 km före målet
    Fällning: 100-500 ft
employment-16 = Räckvidd: bilder från 2-8 km (ju kortare, desto fler motståndare), nosen mot målet
employment-18 = Räckvidd: fäll vid "Drop supplies now", inom 4 km från fällningsplatsen
employment-20 =
    Räckvidd: 4-8 km
    Avfyring: 2 000-3 000 ft
employment-guided-cluster =
    Räckvidd: 1,5 km till 2,5 gånger höjden, LOCK stadig (3,7 km från 3 000 ft, 6 km från 5 000 ft)
    Fällning: 3 000-5 000 ft
employment-medium-retarded =
    Räckvidd: 1,1-1,6 km före målet
    Fällning: 300-1 000 ft
employment-low-retarded =
    Räckvidd: 0,9-1,3 km före målet
    Fällning: 200-500 ft

## Lastpunkter

hardpoint-left-bay = Vänster utrymme
hardpoint-right-bay = Höger utrymme
hardpoint-left-wing-bay = Vänster vingutrymme
hardpoint-right-wing-bay = Höger vingutrymme
hardpoint-station-1-left-wingtip = Station 1, vänster vingspets
hardpoint-station-2-left-outer-wing = Station 2, vänster yttervinge
hardpoint-station-3-left-wing = Station 3, vänster vinge
hardpoint-station-4-left-inner-wing = Station 4, vänster innervinge
hardpoint-station-5-centreline = Station 5, mittlinje
hardpoint-station-6-right-inner-wing = Station 6, höger innervinge
hardpoint-station-7-right-wing = Station 7, höger vinge
hardpoint-station-8-right-outer-wing = Station 8, höger yttervinge
hardpoint-station-9-right-wingtip = Station 9, höger vingspets
hardpoint-station-1-left-wingtip-rail = Station 1, vänster vingspetsskena
hardpoint-station-2-left-outer-pylon = Station 2, vänster ytterpylon
hardpoint-station-3-left-inner-pylon = Station 3, vänster innerpylon
hardpoint-station-4-right-inner-pylon = Station 4, höger innerpylon
hardpoint-station-5-right-outer-pylon = Station 5, höger ytterpylon
hardpoint-station-6-right-wingtip-rail = Station 6, höger vingspetsskena
hardpoint-tornado-left-wing-rail = Vänster vinge, Sidewinder-skena
hardpoint-tornado-left-wing-pylon = Vänster vingpylon
hardpoint-tornado-left-shoulder-forward = Vänster skuldra, fram
hardpoint-tornado-left-shoulder-aft = Vänster skuldra, bak
hardpoint-tornado-right-shoulder-aft = Höger skuldra, bak
hardpoint-tornado-right-shoulder-forward = Höger skuldra, fram
hardpoint-tornado-right-wing-pylon = Höger vingpylon
hardpoint-tornado-right-wing-rail = Höger vinge, Sidewinder-skena
hardpoint-a10-1-left-outer-wing = Station 1, vänster yttervinge
hardpoint-a10-2-left-wing = Station 2, vänster vinge
hardpoint-a10-3-left-wing = Station 3, vänster vinge
hardpoint-a10-4-left-centre-wing = Station 4, vänster mittvinge
hardpoint-a10-5-left-fuselage = Station 5, vänster flygkropp
hardpoint-a10-6-centreline = Station 6, mittlinje
hardpoint-a10-7-right-fuselage = Station 7, höger flygkropp
hardpoint-a10-8-right-centre-wing = Station 8, höger mittvinge
hardpoint-a10-9-right-wing = Station 9, höger vinge
hardpoint-a10-10-right-wing = Station 10, höger vinge
hardpoint-a10-11-right-outer-wing = Station 11, höger yttervinge
hardpoint-av8b-1-left-rail = Station 1, vänster Sidewinder-skena
hardpoint-av8b-3-left-middle-wing = Station 3, vänster vinge, mitten
hardpoint-av8b-4-left-inboard-wing = Station 4, vänster vinge, inre
hardpoint-av8b-6-right-inboard-wing = Station 6, höger vinge, inre
hardpoint-av8b-7-right-middle-wing = Station 7, höger vinge, mitten
hardpoint-av8b-9-right-rail = Station 9, höger Sidewinder-skena
hardpoint-f22-left-side-bay = Vänster sidoutrymme (Sidewinder)
hardpoint-f22-left-main-bay = Huvudutrymme, vänster halva
hardpoint-f22-right-main-bay = Huvudutrymme, höger halva
hardpoint-f22-right-side-bay = Höger sidoutrymme (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Station 4, vänster utrymme, yttre
hardpoint-f35c-5-left-inner-bay = Station 5, vänster utrymme, inre (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Station 7, höger utrymme, inre (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Station 8, höger utrymme, yttre
hardpoint-fa18e-8-right-inner-wing = Station 8, höger innervinge
hardpoint-fa18e-10-right-outer-wing = Station 10, höger yttervinge
hardpoint-fa18e-11-right-wingtip = Station 11, höger vingspets
hardpoint-a6-1-left-outer-wing = Station 1, vänster yttervinge
hardpoint-a6-2-left-inner-wing = Station 2, vänster innervinge
hardpoint-a6-4-right-inner-wing = Station 4, höger innervinge
hardpoint-a6-5-right-outer-wing = Station 5, höger yttervinge
hardpoint-f14-1a-left-shoulder = Station 1A, vänster axelskena
hardpoint-f14-1b-left-glove = Station 1B, vänster vingrotspylon
hardpoint-f14-2-left-nacelle = Station 2, vänster motorgondol
hardpoint-f14-3-left-front-tunnel = Station 3, främre tunneln, vänster
hardpoint-f14-4-left-rear-tunnel = Station 4, bakre tunneln, vänster
hardpoint-f14-5-right-rear-tunnel = Station 5, bakre tunneln, höger
hardpoint-f14-6-right-front-tunnel = Station 6, främre tunneln, höger
hardpoint-f14-7-right-nacelle = Station 7, höger motorgondol
hardpoint-f14-8b-right-glove = Station 8B, höger vingrotspylon
hardpoint-f14-8a-right-shoulder = Station 8A, höger axelskena
hardpoint-f111-3a-left-rail = Station 3A, vänster Sidewinder-skena
hardpoint-f111-3-left-outer-wing = Station 3, vänster yttervinge
hardpoint-f111-4-left-inner-wing = Station 4, vänster innervinge
hardpoint-f111-5-right-inner-wing = Station 5, höger innervinge
hardpoint-f111-6-right-outer-wing = Station 6, höger yttervinge
hardpoint-f111-6a-right-rail = Station 6A, höger Sidewinder-skena
hardpoint-f4-1-left-outboard = Station 1, vänster yttre pylon
hardpoint-f4-2a-left-outer-rail = Station 2A, vänster yttre Sidewinder-skena
hardpoint-f4-2-left-inboard = Station 2, vänster inre pylon
hardpoint-f4-2b-left-inner-rail = Station 2B, vänster inre Sidewinder-skena
hardpoint-f4-3-left-forward-well = Station 3, vänster främre Sparrow-urtag
hardpoint-f4-4-left-aft-well = Station 4, vänster bakre Sparrow-urtag
hardpoint-f4-5-centreline = Station 5, mittlinje
hardpoint-f4-6-right-aft-well = Station 6, höger bakre Sparrow-urtag
hardpoint-f4-7-right-forward-well = Station 7, höger främre Sparrow-urtag
hardpoint-f4-8b-right-inner-rail = Station 8B, höger inre Sidewinder-skena
hardpoint-f4-8-right-inboard = Station 8, höger inre pylon
hardpoint-f4-8a-right-outer-rail = Station 8A, höger yttre Sidewinder-skena
hardpoint-f4-9-right-outboard = Station 9, höger yttre pylon
hardpoint-f15e-2a-left-outer-rail = Station 2A, vänster yttre robotskena
hardpoint-f15e-2-left-wing = Station 2, vänster vingpylon
hardpoint-f15e-2b-left-inner-rail = Station 2B, vänster inre robotskena
hardpoint-f15e-lcft-outer = Vänster konformtank, yttre rad
hardpoint-f15e-lcft-inner = Vänster konformtank, inre rad
hardpoint-f15e-3c-left-forward-cft = Station 3C, vänster konformtank, främre robot
hardpoint-f15e-4c-left-aft-cft = Station 4C, vänster konformtank, bakre robot
hardpoint-f15e-7c-right-aft-cft = Station 7C, höger konformtank, bakre robot
hardpoint-f15e-6c-right-forward-cft = Station 6C, höger konformtank, främre robot
hardpoint-f15e-rcft-inner = Höger konformtank, inre rad
hardpoint-f15e-rcft-outer = Höger konformtank, yttre rad
hardpoint-f15e-8b-right-inner-rail = Station 8B, höger inre robotskena
hardpoint-f15e-8-right-wing = Station 8, höger vingpylon
hardpoint-f15e-8a-right-outer-rail = Station 8A, höger yttre robotskena
hardpoint-c5-hold = Lastrum (fällningspallar)
hardpoint-ch47-cabin = Kabin (fallskärmsjägare)
weapon-role-21 = Luft-luft, infraröd målsökning, mycket kort räckvidd
employment-21 = Räckvidd: 1-6 km, längre rakt framifrån
loadout-none-in-stock = (slut i lager)
loadout-empties = Tömmer station { $stations } vid lastning
loadout-empties-two = Tömmer stationerna { $first } och { $second } vid lastning
hardpoint-oh58-left-pylon = Vänster vapenpylon
hardpoint-oh58-right-pylon = Höger vapenpylon
hardpoint-mh60r-left-outer = Vänster yttre balk (Hellfire-lavett)
hardpoint-mh60r-left-inner = Vänster inre balk
hardpoint-mh60r-right-inner = Höger inre balk
hardpoint-typhoon-5-left-front-fuselage = Station 5, vänster flygkropp, fram
hardpoint-typhoon-6-left-rear-fuselage = Station 6, vänster flygkropp, bak
hardpoint-typhoon-7-centreline = Station 7, mittlinje
hardpoint-typhoon-8-right-rear-fuselage = Station 8, höger flygkropp, bak
hardpoint-typhoon-9-right-front-fuselage = Station 9, höger flygkropp, fram
hardpoint-typhoon-10-right-inner-wing = Station 10, höger innervinge
hardpoint-typhoon-11-right-wing = Station 11, höger vinge
hardpoint-typhoon-12-right-wing = Station 12, höger vinge
hardpoint-typhoon-13-right-outer-wing = Station 13, höger yttervinge
weapon-role-22 = Kulsprutebehållare: avfyras som kanonen, längs nosen
employment-22 = Räckvidd: upp till 1,5 km, 500 skott per behållare
weapon-role-23 = Sensortänt vapen: fyrtio skeets skjuter ner mot fordonen under mönstret
employment-23 =
    Styrs mot punkten som märktes med siktkapseln vid fällningen
    Fällning: över öppningshöjden inställd på SMS-sidan (500-3 000 ft)
weapon-role-24 = Lätt torped: faller i fallskärm, söker under vattnet och målsöker en ubåt
employment-24 =
    Programmeras på sensoroperatörens WPN-sida: kurs, aktiveringsfördröjning, sökmönster
    Fällning: över vatten, under 300 ft och 100 kt
weapon-role-25 = Avståndsrobot mot markmål: flyger till målet, sedan styr piloten den efter målsökarens bild
employment-25 =
    Programmeras på SLAM-sidan: marschhöjd, målsökaravstånd, primärt eller sekundärt mål
    Räckvidd: upp till 250 km, fyra i luften samtidigt
weapon-role-26 = Glidbomb: glider till den utpekade punkten; räckvidden växer med fällhöjd och fart
employment-26 =
    Riktas mot kapselns punkt eller marklåsningen, annars primärmålet
    Räckvidd: cirka 20 km lågt, upp till 130 km från hög höjd; luftvärnet kan skjuta ned den
weapon-role-27 = Luftburet skenmål: flyger med ett flygplans signatur in i luftvärnet och drar till sig dess robotar
employment-27 =
    Flyger till den utpekade punkten och sedan rakt fram i upp till 10 minuter
    Ofarlig för mål
weapon-role-28 = Fallskärmsjägare: en grupp soldater att släppa över en plats de tar
employment-28 =
    Ut genom C-5:ans dörrar (två grupper) eller CH-47:ans ramp (en grupp) över hoppzonen
    Hopp mellan 500 och 1500 ft över marken, under 150 kt; större delen av gruppen måste landa i zonen
weapon-role-29 = Taktisk störkapsel: kortar de störda radarstationerna till deras genombränningsavstånd
employment-29 =
    Ställs in på JAM-sidan: en radar eller sektor per kapsel, på eller av
    Störning gör dig synlig på längre håll
weapon-role-30 = Behållare för attack mot flygfält: lägger kraterbomber och pansarminor i fallskärmar längs en 500 m remsa
employment-30 =
    Sitter kvar på pylonen och fäller i två sekunder; flyg plant och lågt över målet
    Från högst 1000 ft över marken; tre kratrar stänger en bana, minorna väntar på fordon
weapon-role-31 = Ostyrda 70 mm-raketer i kapsel: par eller salvor mot fordon och trupp i det fria
employment-31 =
    Sikta med raketsiktet (CCIP): det visar var en raket som avfyras nu slår ned
    Tryck för ett par, håll för en salva; bäst från en flack dykning inom 4 km
weapon-role-32 = Laserstyrda 70 mm-raketer: var och en styr mot målkapselns laserpunkt
employment-32 =
    Rikta målkapseln mot målet och skjut längs nosen; de svänger mot punkten
    Upp till 6 km; håll kapseln på målet tills de träffar
weapon-role-33 = Fritt fallande bomb på 1000 lb
weapon-role-34 = Fritt fallande bomb på 2000 lb
weapon-role-35 = Antiradarrobot: radarer och SAM-ställningar, på kort avstånd
employment-35 =
    Räckvidd: 9-20 km
    Avfyring: 3 000-10 000 ft
weapon-role-36 = Ostyrda 127 mm-raketer i kapsel: par eller salvor mot fordon och trupp i det fria
employment-36 =
    Sikta med raketsiktet (CCIP): det visar var en raket som avfyras nu slår ned
    Tryck för ett par, håll för en salva; bäst från en flack dykning inom 6 km
weapon-role-37 = Antiradarrobot byggd på Sidewinder: radarer och SAM-ställningar, från helikopter eller lågt
employment-37 =
    Räckvidd: 1-10 km
    Under 1 000 ft stiger den och dyker på radarn uppifrån
# AIM-54C Phoenix
weapon-role-38 = Luft-luft, radarstyrd, lång räckvidd: upp till sex mål på en gång
employment-38 =
    Räckvidd: 2-76 km, längre rakt framifrån
    Radarn styr den på dess spår; dess egen målsökare från 10 nm (PH ACT: från skenan)
# AIM-7M Sparrow
weapon-role-39 = Luft-luft, semiaktiv radarmålsökning, medellång räckvidd
employment-39 =
    Räckvidd: 1-31 km, längre rakt framifrån
    Håll radarns enmålsföljning tills den träffar
# AIM-174B
weapon-role-40 = Luft-luft, radarstyrd, lång räckvidd
employment-40 = Räckvidd: 3-112 km, längre rakt framifrån
# ALARM
weapon-role-41 = Antiradarrobot med vänteläge: radarer och SAM-ställningar
employment-41 =
    Räckvidd: 9-32 km mot en låst radar
    Annars stiger den över punkten, hänger 30 s i sin fallskärm och dyker mot en radar som slås på nedanför
# MICA IR
weapon-role-42 = Luft-luft, infraröd målsökning, medellång räckvidd
employment-42 = Räckvidd: 1-22 km, längre rakt framifrån
# MICA EM
weapon-role-43 = Luft-luft, radarmålsökning, medellång räckvidd
employment-43 = Räckvidd: 1-36 km, längre rakt framifrån
# AASM Hammer
weapon-role-44 = Glidbomb: glider till den utpekade punkten; räckvidden växer med fällhöjd och fart
employment-44 =
    Riktas mot kapselns punkt eller marklåsningen, annars primärmålet
    Räckvidd: cirka 14 km lågt, upp till 55 km från hög höjd; luftvärnet kan skjuta ned den
# Meteor
weapon-role-45 = Luft-luft, radarstyrd, lång räckvidd
employment-45 = Räckvidd: 1-72 km, längre rakt framifrån
# ASRAAM
weapon-role-46 = Luft-luft, infraröd målsökning, kort räckvidd
employment-46 = Räckvidd: 1-27 km, längre rakt framifrån
loadout-wingmen = ROTEKAMRATER
    .facts = 1 till 3 AI-rotekamrater i samma flygplan med samma beväpning startar förskjutet med dig (eller ansluter i luften) och flyger i V-formation; radiomenyn ({ KEY("RadioMenu") }) ger dem order

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Samla underrättelser om ett mål som följs i DLIR
employment-sigint =
    Välj SIGINT POD; Enter slår på och av insamlingen.
    Öppna bombutrymmet och håll spaningsmålet låst i DLIR inom insamlingsavstånd.
    Maskering, minne, förlorad följning, väder och stängda luckor pausar insamlingen; framstegen sparas per mål.
    Avstånd och tid som krävs beror på svårighetsgraden; framstegen visas på mitt-MFD:n.
