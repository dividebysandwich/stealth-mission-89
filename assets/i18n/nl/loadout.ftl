# De bewapeningseditor (src/loadout.rs). De wapennamen zijn de echte, onvertaald.

loadout-none = Geen
loadout-briefed = BRIEFING
    .facts = De stores waarmee de missie is gebriefd
loadout-own = Je eigen bewapening: die komt terug bij de volgende missies van deze soort met dit toestel. { loadout-briefed } zet die van de missie terug.
loadout-clear = LEEGMAKEN
    .facts = Elk ophangpunt leeg
loadout-sync = VLUCHT SYNCEN
    .facts = De anderen op deze missie die nog in de briefing zijn krijgen dit toestel en deze bewapening
loadout-synced = Toestel en bewapening van { $name }, de planner van de missie
loadout-done = KLAAR
loadout-no-hardpoints = Geen ophangpunten
loadout-no-stores = Dit vliegtuig draagt geen stores
loadout-fantasy = Niet op het echte vliegtuig
loadout-empty = Leeg
loadout-out-of-stock = Geen voorraad voor deze missie
loadout-mirror = Aan beide kanten hetzelfde
    .facts = Laadt ook { $station }
loadout-stores = Wapenlasten
loadout-stations = Stations
loadout-click-drawing = Of klik op een station in de tekening
loadout-needs-equipment = De missie heeft haar camera of speciale uitrusting nodig

## Waar elk wapen voor dient (wapentypes 0 tot 20)

# AIM-9M Sidewinder
weapon-role-0 = Lucht-lucht, infraroodgeleiding, korte afstand
# AIM-120A AMRAAM
weapon-role-1 = Lucht-lucht, radargeleiding, middellange afstand
# AGM-88A HARM
weapon-role-2 = Anti-radarraket: radars en SAM-stellingen
# Penguin 3 ASM
weapon-role-3 = Antischeepsraket
# AGM-84A Harpoon
weapon-role-4 = Antischeepsraket met groot bereik
# AGM-65 Maverick
weapon-role-5 = Tv-geleide raket: voertuigen, bunkers, gebouwen
# GBU-12 Paveway
weapon-role-6 = Lasergeleide bom: versterkte doelen
# Mk 20 Rockeye
weapon-role-7 = Clusterbom: zachte doelen en gebiedsdoelen
# Durandal
weapon-role-8 = Bom tegen start- en landingsbanen
# Mk 82 LDGP
weapon-role-9 = Vrijvallende bom van 500 lb
# Mk 82 Snakeye
weapon-role-10 = Afgeremde bom van 500 lb voor afworpen op lage hoogte
# Mk 20 Rockeye II
weapon-role-11 = Clusterbom: pantservoertuigen en gebiedsdoelen
# Mk 122 Fireye
weapon-role-12 = Brandbom
# CBU-72 FAE
weapon-role-13 = Brandstof-luchtexplosief: gebiedsdoelen
# Mk 35 incendiary
weapon-role-14 = Brandclusterbom
# ISCB-1 mines
weapon-role-15 = Mijnen om een gebied te blokkeren
# IR/optical camera
weapon-role-16 = Verkenningsfoto's van het doel
# 1900 lb fuel tank
weapon-role-17 = Extra brandstof, overgepompt bij het afwerpen
# Special cargo
weapon-role-18 = Voorraden of lading voor de missie
# 20 mm cannon
weapon-role-19 = Het kanon (geen store)
# AGM-114 Hellfire
weapon-role-20 = Lasergeleide antitankraket: vliegt naar waar de targeting pod kijkt

## Hoe elk wapen wordt ingezet (bereik in km van de HUD, hoogtes in voet)

employment-0 = Bereik: 1-12 km, verder van voren
employment-1 = Bereik: 1-38 km, verder van voren
employment-2 =
    Bereik: 9-50 km
    Lancering: 5.000-20.000 ft
employment-3 =
    Bereik: 6-14 km (klassieke geleiding: 13-14 km)
    Lancering: 100-500 ft
employment-4 =
    Bereik: 6-41 km
    Lancering: 2.000-5.000 ft
employment-5 =
    Bereik: 5-10 km
    Lancering: 2.000-5.000 ft
employment-6 =
    Bereik: van 1,5 km tot 2,5 keer de hoogte, LOCK constant (14 km vanaf 15.000 ft, 18 km vanaf 25.000 ft)
    Afworp: 15.000-25.000 ft
employment-8 =
    Bereik: 0,9-1,3 km voor de baan
    Afworp: 200-500 ft
employment-9 =
    Bereik: 5-11 km voor het doel
    Afworp: 3.000-20.000 ft
employment-12 =
    Bereik: 0,9-2,2 km voor het doel
    Afworp: 100-500 ft
employment-16 = Bereik: foto's vanaf 2-8 km (hoe meer tegenstanders, hoe korter), neus op het doel
employment-18 = Bereik: afwerpen bij "Drop supplies now", binnen 4 km van de dropzone
employment-20 =
    Bereik: 4-8 km
    Lancering: 2.000-3.000 ft
employment-guided-cluster =
    Bereik: van 1,5 km tot 2,5 keer de hoogte, LOCK constant (3,7 km vanaf 3.000 ft, 6 km vanaf 5.000 ft)
    Afworp: 3.000-5.000 ft
employment-medium-retarded =
    Bereik: 1,1-1,6 km voor het doel
    Afworp: 300-1.000 ft
employment-low-retarded =
    Bereik: 0,9-1,3 km voor het doel
    Afworp: 200-500 ft

## Ophangpunten

hardpoint-left-bay = Linker schacht
hardpoint-right-bay = Rechter schacht
hardpoint-left-wing-bay = Linker vleugelschacht
hardpoint-right-wing-bay = Rechter vleugelschacht
hardpoint-station-1-left-wingtip = Station 1, linker vleugeltip
hardpoint-station-2-left-outer-wing = Station 2, linker buitenvleugel
hardpoint-station-3-left-wing = Station 3, linker vleugel
hardpoint-station-4-left-inner-wing = Station 4, linker binnenvleugel
hardpoint-station-5-centreline = Station 5, middenlijn
hardpoint-station-6-right-inner-wing = Station 6, rechter binnenvleugel
hardpoint-station-7-right-wing = Station 7, rechter vleugel
hardpoint-station-8-right-outer-wing = Station 8, rechter buitenvleugel
hardpoint-station-9-right-wingtip = Station 9, rechter vleugeltip
hardpoint-station-1-left-wingtip-rail = Station 1, rail op linker vleugeltip
hardpoint-station-2-left-outer-pylon = Station 2, linker buitenpylon
hardpoint-station-3-left-inner-pylon = Station 3, linker binnenpylon
hardpoint-station-4-right-inner-pylon = Station 4, rechter binnenpylon
hardpoint-station-5-right-outer-pylon = Station 5, rechter buitenpylon
hardpoint-station-6-right-wingtip-rail = Station 6, rail op rechter vleugeltip
hardpoint-tornado-left-wing-rail = Linker vleugel, Sidewinder-rail
hardpoint-tornado-left-wing-pylon = Pylon van de linker vleugel
hardpoint-tornado-left-shoulder-forward = Linker schouder, voor
hardpoint-tornado-left-shoulder-aft = Linker schouder, achter
hardpoint-tornado-right-shoulder-aft = Rechter schouder, achter
hardpoint-tornado-right-shoulder-forward = Rechter schouder, voor
hardpoint-tornado-right-wing-pylon = Pylon van de rechter vleugel
hardpoint-tornado-right-wing-rail = Rechter vleugel, Sidewinder-rail
hardpoint-a10-1-left-outer-wing = Station 1, linker buitenvleugel
hardpoint-a10-2-left-wing = Station 2, linker vleugel
hardpoint-a10-3-left-wing = Station 3, linker vleugel
hardpoint-a10-4-left-centre-wing = Station 4, linker middenvleugel
hardpoint-a10-5-left-fuselage = Station 5, linker romp
hardpoint-a10-6-centreline = Station 6, middenlijn
hardpoint-a10-7-right-fuselage = Station 7, rechter romp
hardpoint-a10-8-right-centre-wing = Station 8, rechter middenvleugel
hardpoint-a10-9-right-wing = Station 9, rechter vleugel
hardpoint-a10-10-right-wing = Station 10, rechter vleugel
hardpoint-a10-11-right-outer-wing = Station 11, rechter buitenvleugel
hardpoint-av8b-1-left-rail = Station 1, linker Sidewinder-rail
hardpoint-av8b-3-left-middle-wing = Station 3, linker vleugel, midden
hardpoint-av8b-4-left-inboard-wing = Station 4, linker vleugel, binnen
hardpoint-av8b-6-right-inboard-wing = Station 6, rechter vleugel, binnen
hardpoint-av8b-7-right-middle-wing = Station 7, rechter vleugel, midden
hardpoint-av8b-9-right-rail = Station 9, rechter Sidewinder-rail
hardpoint-f22-left-side-bay = Linker zijschacht (Sidewinder)
hardpoint-f22-left-main-bay = Hoofdschacht, linkerhelft
hardpoint-f22-right-main-bay = Hoofdschacht, rechterhelft
hardpoint-f22-right-side-bay = Rechter zijschacht (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Station 4, linker schacht, buiten
hardpoint-f35c-5-left-inner-bay = Station 5, linker schacht, binnen (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Station 7, rechter schacht, binnen (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Station 8, rechter schacht, buiten
hardpoint-fa18e-8-right-inner-wing = Station 8, rechter binnenvleugel
hardpoint-fa18e-10-right-outer-wing = Station 10, rechter buitenvleugel
hardpoint-fa18e-11-right-wingtip = Station 11, rechter vleugeltip
hardpoint-a6-1-left-outer-wing = Station 1, linker buitenvleugel
hardpoint-a6-2-left-inner-wing = Station 2, linker binnenvleugel
hardpoint-a6-4-right-inner-wing = Station 4, rechter binnenvleugel
hardpoint-a6-5-right-outer-wing = Station 5, rechter buitenvleugel
hardpoint-f14-1a-left-shoulder = Station 1A, linker schouderrail
hardpoint-f14-1b-left-glove = Station 1B, linker vleugelwortelpyloon
hardpoint-f14-2-left-nacelle = Station 2, linker motorgondel
hardpoint-f14-3-left-front-tunnel = Station 3, voorste tunnel, links
hardpoint-f14-4-left-rear-tunnel = Station 4, achterste tunnel, links
hardpoint-f14-5-right-rear-tunnel = Station 5, achterste tunnel, rechts
hardpoint-f14-6-right-front-tunnel = Station 6, voorste tunnel, rechts
hardpoint-f14-7-right-nacelle = Station 7, rechter motorgondel
hardpoint-f14-8b-right-glove = Station 8B, rechter vleugelwortelpyloon
hardpoint-f14-8a-right-shoulder = Station 8A, rechter schouderrail
hardpoint-f111-3a-left-rail = Station 3A, linker Sidewinder-rail
hardpoint-f111-3-left-outer-wing = Station 3, linker buitenvleugel
hardpoint-f111-4-left-inner-wing = Station 4, linker binnenvleugel
hardpoint-f111-5-right-inner-wing = Station 5, rechter binnenvleugel
hardpoint-f111-6-right-outer-wing = Station 6, rechter buitenvleugel
hardpoint-f111-6a-right-rail = Station 6A, rechter Sidewinder-rail
hardpoint-f4-1-left-outboard = Station 1, linker buitenpylon
hardpoint-f4-2a-left-outer-rail = Station 2A, linker buitenste Sidewinder-rail
hardpoint-f4-2-left-inboard = Station 2, linker binnenpylon
hardpoint-f4-2b-left-inner-rail = Station 2B, linker binnenste Sidewinder-rail
hardpoint-f4-3-left-forward-well = Station 3, linker voorste Sparrow-nis
hardpoint-f4-4-left-aft-well = Station 4, linker achterste Sparrow-nis
hardpoint-f4-5-centreline = Station 5, middenlijn
hardpoint-f4-6-right-aft-well = Station 6, rechter achterste Sparrow-nis
hardpoint-f4-7-right-forward-well = Station 7, rechter voorste Sparrow-nis
hardpoint-f4-8b-right-inner-rail = Station 8B, rechter binnenste Sidewinder-rail
hardpoint-f4-8-right-inboard = Station 8, rechter binnenpylon
hardpoint-f4-8a-right-outer-rail = Station 8A, rechter buitenste Sidewinder-rail
hardpoint-f4-9-right-outboard = Station 9, rechter buitenpylon
hardpoint-f15e-2a-left-outer-rail = Station 2A, linker buitenste raketrail
hardpoint-f15e-2-left-wing = Station 2, linker vleugelpylon
hardpoint-f15e-2b-left-inner-rail = Station 2B, linker binnenste raketrail
hardpoint-f15e-lcft-outer = Linker conformale tank, buitenste rij
hardpoint-f15e-lcft-inner = Linker conformale tank, binnenste rij
hardpoint-f15e-3c-left-forward-cft = Station 3C, linker conformale tank, voorste raket
hardpoint-f15e-4c-left-aft-cft = Station 4C, linker conformale tank, achterste raket
hardpoint-f15e-7c-right-aft-cft = Station 7C, rechter conformale tank, achterste raket
hardpoint-f15e-6c-right-forward-cft = Station 6C, rechter conformale tank, voorste raket
hardpoint-f15e-rcft-inner = Rechter conformale tank, binnenste rij
hardpoint-f15e-rcft-outer = Rechter conformale tank, buitenste rij
hardpoint-f15e-8b-right-inner-rail = Station 8B, rechter binnenste raketrail
hardpoint-f15e-8-right-wing = Station 8, rechter vleugelpylon
hardpoint-f15e-8a-right-outer-rail = Station 8A, rechter buitenste raketrail
hardpoint-c5-hold = Laadruim (afwerppallets)
hardpoint-ch47-cabin = Cabine (parachutisten)
weapon-role-21 = Lucht-lucht, infraroodgeleiding, zeer kort bereik
employment-21 = Bereik: 1-6 km, verder frontaal
loadout-none-in-stock = (niet op voorraad)
loadout-empties = Maakt station { $stations } leeg bij het laden
loadout-empties-two = Maakt stations { $first } en { $second } leeg bij het laden
hardpoint-oh58-left-pylon = Linker wapenpylon
hardpoint-oh58-right-pylon = Rechter wapenpylon
hardpoint-mh60r-left-outer = Linker buitenstation (Hellfire-lanceerder)
hardpoint-mh60r-left-inner = Linker binnenstation
hardpoint-mh60r-right-inner = Rechter binnenstation
hardpoint-typhoon-5-left-front-fuselage = Station 5, linker romp, voor
hardpoint-typhoon-6-left-rear-fuselage = Station 6, linker romp, achter
hardpoint-typhoon-7-centreline = Station 7, middenlijn
hardpoint-typhoon-8-right-rear-fuselage = Station 8, rechter romp, achter
hardpoint-typhoon-9-right-front-fuselage = Station 9, rechter romp, voor
hardpoint-typhoon-10-right-inner-wing = Station 10, rechter binnenvleugel
hardpoint-typhoon-11-right-wing = Station 11, rechter vleugel
hardpoint-typhoon-12-right-wing = Station 12, rechter vleugel
hardpoint-typhoon-13-right-outer-wing = Station 13, rechter buitenvleugel
weapon-role-22 = Machinegeweerpod: wordt als het kanon afgevuurd, langs de neus
employment-22 = Bereik: tot 1,5 km, 500 patronen per pod
weapon-role-23 = Wapen met sensorontsteking: veertig skeets vuren omlaag op de voertuigen eronder
employment-23 =
    Geleid naar het punt dat bij het lossen met de richtpod is gemarkeerd
    Lossen: boven de openingshoogte op de SMS-pagina (500-3.000 ft)
weapon-role-24 = Lichte torpedo: daalt aan een parachute, zoekt onder water en stuurt naar een onderzeeboot
employment-24 =
    Geprogrammeerd op de WPN-pagina van de sensoroperator: koers, activeringsvertraging, zoekpatroon
    Lossen: boven water, onder 300 ft en 100 kt
weapon-role-25 = Stand-off-raket tegen gronddoelen: vliegt naar het doel, daarna stuurt de piloot hem op het zoekerbeeld
employment-25 =
    Geprogrammeerd op de SLAM-pagina: kruishoogte, zoekerafstand, primair of secundair doel
    Bereik: tot 250 km, vier tegelijk in de lucht
weapon-role-26 = Glijbom: glijdt naar het aangewezen punt; het bereik groeit met afwerphoogte en snelheid
employment-26 =
    Gericht op het punt van de pod of de grondvergrendeling, anders op het primaire doel
    Bereik: zo'n 20 km laag, tot 130 km van grote hoogte; de luchtverdediging kan hem neerschieten
weapon-role-27 = Lokdoel vanuit de lucht: vliegt met de signatuur van een vliegtuig de luchtverdediging in en trekt haar raketten aan
employment-27 =
    Vliegt naar het aangewezen punt en dan rechtdoor, tot 10 minuten
    Onschadelijk voor doelen
weapon-role-28 = Parachutisten: een stick soldaten om af te werpen boven een plaats die ze innemen
employment-28 =
    Uit de deuren van de C-5 (twee sticks) of over de laadklep van de CH-47 (één stick) boven de dropzone
    Springen tussen 500 en 1500 ft boven de grond, onder 150 kt; het grootste deel van een stick moet in de zone landen
weapon-role-29 = Tactische stoorpod: brengt de gestoorde radars terug tot hun doorbrandafstand
employment-29 =
    Ingesteld op de JAM-pagina: per pod een radar of sector, aan of uit
    Storen maakt je van verder weg zichtbaar
weapon-role-30 = Vliegveldaanvalscontainer: legt kraterbommetjes en antitankmijnen aan parachutes over een strook van 500 m
employment-30 =
    Blijft aan de pyloon en werpt twee seconden lang af; vlieg horizontaal en laag over het doel
    Vanaf hooguit 1000 ft boven de grond; drie kraters sluiten een baan, de mijnen wachten op voertuigen
weapon-role-31 = Ongeleide 70 mm-raketten in een houder: paren of salvo's tegen voertuigen en troepen in het open veld
employment-31 =
    Richt met het raketvizier (CCIP): het toont waar een nu afgevuurde raket inslaat
    Druk voor een paar, houd vast voor een salvo; het best vanuit een ondiepe duik binnen 4 km
weapon-role-32 = Lasergeleide 70 mm-raketten: elke raket stuurt naar de laservlek van de doelaanwijspod
employment-32 =
    Richt de pod op het doel en vuur langs de neus; ze draaien naar de vlek
    Tot 6 km; houd de pod op het doel tot de inslag
weapon-role-33 = Vrijvallende bom van 1000 lb
weapon-role-34 = Vrijvallende bom van 2000 lb
weapon-role-35 = Anti-radarraket: radars en SAM-stellingen, op korte afstand
employment-35 =
    Bereik: 9-20 km
    Lancering: 3.000-10.000 ft
weapon-role-36 = Ongeleide 127 mm-raketten in een houder: paren of salvo's tegen voertuigen en troepen in het open veld
employment-36 =
    Richt met het raketvizier (CCIP): het toont waar een nu afgevuurde raket inslaat
    Druk voor een paar, houd vast voor een salvo; het best vanuit een ondiepe duik binnen 6 km
weapon-role-37 = Anti-radarraket op basis van de Sidewinder: radars en SAM-stellingen, vanuit een helikopter of laag
employment-37 =
    Bereik: 1-10 km
    Onder 1.000 ft klimt hij op en duikt van bovenaf op de radar
# AIM-54C Phoenix
weapon-role-38 = Lucht-lucht, radargeleid, groot bereik: tot zes doelen tegelijk
employment-38 =
    Bereik: 2-76 km, verder van voren
    De radar geleidt hem op zijn spoor; zijn eigen zoekkop vanaf 10 nmi (PH ACT: vanaf de rail)
# AIM-7M Sparrow
weapon-role-39 = Lucht-lucht, semi-actieve radargeleiding, middellange afstand
employment-39 =
    Bereik: 1-31 km, verder van voren
    Houd de enkeldoelvolging van de radar vast tot de inslag
# AIM-174B
weapon-role-40 = Lucht-lucht, radargeleid, groot bereik
employment-40 = Bereik: 3-112 km, verder van voren
# ALARM
weapon-role-41 = Anti-radarraket met wachtstand: radars en SAM-stellingen
employment-41 =
    Bereik: 9-32 km op een vergrendelde radar
    Anders klimt hij boven het punt, hangt 30 s aan zijn parachute en duikt op een radar die eronder aangaat
# MICA IR
weapon-role-42 = Lucht-lucht, infraroodgeleiding, middellange afstand
employment-42 = Bereik: 1-22 km, verder van voren
# MICA EM
weapon-role-43 = Lucht-lucht, radargeleiding, middellange afstand
employment-43 = Bereik: 1-36 km, verder van voren
# AASM Hammer
weapon-role-44 = Glijbom: glijdt naar het aangewezen punt; het bereik groeit met afwerphoogte en snelheid
employment-44 =
    Gericht op het punt van de pod of de grondvergrendeling, anders op het primaire doel
    Bereik: zo'n 14 km laag, tot 55 km van grote hoogte; de luchtverdediging kan hem neerschieten
# Meteor
weapon-role-45 = Lucht-lucht, radargeleid, groot bereik
employment-45 = Bereik: 1-72 km, verder van voren
# ASRAAM
weapon-role-46 = Lucht-lucht, infraroodgeleiding, korte afstand
employment-46 = Bereik: 1-27 km, verder van voren
loadout-wingmen = WINGMEN
    .facts = 1 tot 3 AI-wingmen in hetzelfde toestel met dezelfde bewapening stijgen gespreid met je op (of sluiten in de lucht aan) en vliegen in V-formatie; het radiomenu ({ KEY("RadioMenu") }) geeft hun opdrachten

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Inlichtingen verzamelen over een doel gevolgd in de DLIR
employment-sigint =
    Kies SIGINT POD; Enter zet het verzamelen aan en uit.
    Open het bommenruim en houd het verkenningsdoel vergrendeld in de DLIR, binnen verzamelbereik.
    Maskering, geheugen, verloren volgen, weer en gesloten luiken pauzeren het verzamelen; de voortgang blijft per doel bewaard.
    Benodigd bereik en tijd hangen af van de moeilijkheid; de voortgang staat op de middelste MFD.
