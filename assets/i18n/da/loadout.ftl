# Bevæbningseditoren (src/loadout.rs). Våbennavnene er de rigtige, uoversatte.

loadout-none = Ingen
loadout-briefed = BRIEFING
    .facts = Den last, missionen blev briefet med
loadout-own = Din egen bevæbning: den kommer igen på de næste missioner af denne slags med dette fly. { loadout-briefed } giver missionens tilbage.
loadout-clear = RYD
    .facts = Alle våbenpunkter tomme
loadout-sync = SYNK FORMATION
    .facts = De andre på denne mission, der stadig er i briefingen, får dette fly og denne bevæbning
loadout-synced = Fly og bevæbning fra { $name }, missionens planlægger
loadout-done = OK
loadout-no-hardpoints = Ingen våbenpunkter
loadout-no-stores = Dette fly bærer ingen last
loadout-fantasy = Findes ikke på det rigtige fly
loadout-empty = Tom
loadout-out-of-stock = Ingen på lager til denne mission
loadout-mirror = Ens på begge sider
    .facts = Lader også { $station }
loadout-stores = Last
loadout-stations = Ophæng
loadout-click-drawing = Eller klik på et ophæng på tegningen
loadout-needs-equipment = Missionen kræver sit kamera eller sit specialudstyr

## Hvad hvert våben bruges til

# AIM-9M Sidewinder
weapon-role-0 = Luft-til-luft, infrarød målsøgning, kort rækkevidde
# AIM-120A AMRAAM
weapon-role-1 = Luft-til-luft, radarmålsøgning, mellemlang rækkevidde
# AGM-88A HARM
weapon-role-2 = Antiradarmissil: radarer og SAM-stillinger
# Penguin 3 ASM
weapon-role-3 = Antiskibsmissil
# AGM-84A Harpoon
weapon-role-4 = Antiskibsmissil med lang rækkevidde
# AGM-65 Maverick
weapon-role-5 = TV-styret missil: køretøjer, bunkere, bygninger
# GBU-12 Paveway
weapon-role-6 = Lasersyret bombe: hårde mål
# Mk 20 Rockeye
weapon-role-7 = Klyngebombe: bløde mål og områdemål
# Durandal
weapon-role-8 = Bombe til at ødelægge landingsbaner
# Mk 82 LDGP
weapon-role-9 = Frit faldende bombe på 500 lb
# Mk 82 Snakeye
weapon-role-10 = Bremset bombe på 500 lb til udløsning i lav højde
# Mk 20 Rockeye II
weapon-role-11 = Klyngebombe: panserkøretøjer og områdemål
# Mk 122 Fireye
weapon-role-12 = Brandbombe
# CBU-72 FAE
weapon-role-13 = Brændstof-luft-sprængstof: områdemål
# Mk 35 incendiary
weapon-role-14 = Brandklyngebombe
# ISCB-1 mines
weapon-role-15 = Miner til områdespærring
# IR/optical camera
weapon-role-16 = Rekognosceringsfotos af målet
# 1900 lb fuel tank
weapon-role-17 = Ekstra brændstof, overføres ved udløsning
# Special cargo
weapon-role-18 = Forsyninger eller fragt til missionen
# 20 mm cannon
weapon-role-19 = Kanonen (ikke last)
# AGM-114 Hellfire
weapon-role-20 = Lasersyret panserværnsmissil: flyver mod det sted, podden kigger på

## Hvordan hvert våben bruges (rækkevidder i HUD'ens km, højder i fod)

employment-0 = Rækkevidde: 1-12 km, længere forfra
employment-1 = Rækkevidde: 1-38 km, længere forfra
employment-2 =
    Rækkevidde: 9-50 km
    Affyring: 5.000-20.000 ft
employment-3 =
    Rækkevidde: 6-14 km (klassisk målsøgning: 13-14 km)
    Affyring: 100-500 ft
employment-4 =
    Rækkevidde: 6-41 km
    Affyring: 2.000-5.000 ft
employment-5 =
    Rækkevidde: 5-10 km
    Affyring: 2.000-5.000 ft
employment-6 =
    Rækkevidde: fra 1,5 km til 2,5 gange højden, LOCK konstant (14 km fra 15.000 ft, 18 km fra 25.000 ft)
    Udløsning: 15.000-25.000 ft
employment-8 =
    Rækkevidde: 0,9-1,3 km før landingsbanen
    Udløsning: 200-500 ft
employment-9 =
    Rækkevidde: 5-11 km før målet
    Udløsning: 3.000-20.000 ft
employment-12 =
    Rækkevidde: 0,9-2,2 km før målet
    Udløsning: 100-500 ft
employment-16 = Rækkevidde: fotos fra 2-8 km (jo flere modstandere, jo tættere), næsen mod målet
employment-18 = Rækkevidde: udløs ved "Drop supplies now", inden for 4 km af nedkastningszonen
employment-20 =
    Rækkevidde: 4-8 km
    Affyring: 2.000-3.000 ft
employment-guided-cluster =
    Rækkevidde: fra 1,5 km til 2,5 gange højden, LOCK konstant (3,7 km fra 3.000 ft, 6 km fra 5.000 ft)
    Udløsning: 3.000-5.000 ft
employment-medium-retarded =
    Rækkevidde: 1,1-1,6 km før målet
    Udløsning: 300-1.000 ft
employment-low-retarded =
    Rækkevidde: 0,9-1,3 km før målet
    Udløsning: 200-500 ft

## Våbenpunkter

hardpoint-left-bay = Venstre skakt
hardpoint-right-bay = Højre skakt
hardpoint-left-wing-bay = Venstre vingeskakt
hardpoint-right-wing-bay = Højre vingeskakt
hardpoint-station-1-left-wingtip = Station 1, venstre vingespids
hardpoint-station-2-left-outer-wing = Station 2, venstre ydre vinge
hardpoint-station-3-left-wing = Station 3, venstre vinge
hardpoint-station-4-left-inner-wing = Station 4, venstre indre vinge
hardpoint-station-5-centreline = Station 5, midterlinje
hardpoint-station-6-right-inner-wing = Station 6, højre indre vinge
hardpoint-station-7-right-wing = Station 7, højre vinge
hardpoint-station-8-right-outer-wing = Station 8, højre ydre vinge
hardpoint-station-9-right-wingtip = Station 9, højre vingespids
hardpoint-station-1-left-wingtip-rail = Station 1, venstre vingespidsskinne
hardpoint-station-2-left-outer-pylon = Station 2, venstre ydre pylon
hardpoint-station-3-left-inner-pylon = Station 3, venstre indre pylon
hardpoint-station-4-right-inner-pylon = Station 4, højre indre pylon
hardpoint-station-5-right-outer-pylon = Station 5, højre ydre pylon
hardpoint-station-6-right-wingtip-rail = Station 6, højre vingespidsskinne
hardpoint-tornado-left-wing-rail = Venstre vinge, Sidewinder-skinne
hardpoint-tornado-left-wing-pylon = Venstre vingepylon
hardpoint-tornado-left-shoulder-forward = Venstre skulder, forrest
hardpoint-tornado-left-shoulder-aft = Venstre skulder, bagest
hardpoint-tornado-right-shoulder-aft = Højre skulder, bagest
hardpoint-tornado-right-shoulder-forward = Højre skulder, forrest
hardpoint-tornado-right-wing-pylon = Højre vingepylon
hardpoint-tornado-right-wing-rail = Højre vinge, Sidewinder-skinne
hardpoint-a10-1-left-outer-wing = Station 1, venstre ydre vinge
hardpoint-a10-2-left-wing = Station 2, venstre vinge
hardpoint-a10-3-left-wing = Station 3, venstre vinge
hardpoint-a10-4-left-centre-wing = Station 4, venstre midtervinge
hardpoint-a10-5-left-fuselage = Station 5, venstre skrog
hardpoint-a10-6-centreline = Station 6, midterlinje
hardpoint-a10-7-right-fuselage = Station 7, højre skrog
hardpoint-a10-8-right-centre-wing = Station 8, højre midtervinge
hardpoint-a10-9-right-wing = Station 9, højre vinge
hardpoint-a10-10-right-wing = Station 10, højre vinge
hardpoint-a10-11-right-outer-wing = Station 11, højre ydre vinge
hardpoint-av8b-1-left-rail = Station 1, venstre Sidewinder-skinne
hardpoint-av8b-3-left-middle-wing = Station 3, venstre vinge, midt
hardpoint-av8b-4-left-inboard-wing = Station 4, venstre vinge, inderst
hardpoint-av8b-6-right-inboard-wing = Station 6, højre vinge, inderst
hardpoint-av8b-7-right-middle-wing = Station 7, højre vinge, midt
hardpoint-av8b-9-right-rail = Station 9, højre Sidewinder-skinne
hardpoint-f22-left-side-bay = Venstre sideskakt (Sidewinder)
hardpoint-f22-left-main-bay = Hovedskakt, venstre halvdel
hardpoint-f22-right-main-bay = Hovedskakt, højre halvdel
hardpoint-f22-right-side-bay = Højre sideskakt (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Station 4, venstre skakt, yderst
hardpoint-f35c-5-left-inner-bay = Station 5, venstre skakt, inderst (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Station 7, højre skakt, inderst (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Station 8, højre skakt, yderst
hardpoint-fa18e-8-right-inner-wing = Station 8, højre indre vinge
hardpoint-fa18e-10-right-outer-wing = Station 10, højre ydre vinge
hardpoint-fa18e-11-right-wingtip = Station 11, højre vingespids
hardpoint-a6-1-left-outer-wing = Station 1, venstre ydre vinge
hardpoint-a6-2-left-inner-wing = Station 2, venstre indre vinge
hardpoint-a6-4-right-inner-wing = Station 4, højre indre vinge
hardpoint-a6-5-right-outer-wing = Station 5, højre ydre vinge
hardpoint-f14-1a-left-shoulder = Station 1A, venstre skulderskinne
hardpoint-f14-1b-left-glove = Station 1B, venstre vingerodspylon
hardpoint-f14-2-left-nacelle = Station 2, venstre motorgondol
hardpoint-f14-3-left-front-tunnel = Station 3, forreste tunnel, venstre
hardpoint-f14-4-left-rear-tunnel = Station 4, bagerste tunnel, venstre
hardpoint-f14-5-right-rear-tunnel = Station 5, bagerste tunnel, højre
hardpoint-f14-6-right-front-tunnel = Station 6, forreste tunnel, højre
hardpoint-f14-7-right-nacelle = Station 7, højre motorgondol
hardpoint-f14-8b-right-glove = Station 8B, højre vingerodspylon
hardpoint-f14-8a-right-shoulder = Station 8A, højre skulderskinne
hardpoint-f111-3a-left-rail = Station 3A, venstre Sidewinder-skinne
hardpoint-f111-3-left-outer-wing = Station 3, venstre ydre vinge
hardpoint-f111-4-left-inner-wing = Station 4, venstre indre vinge
hardpoint-f111-5-right-inner-wing = Station 5, højre indre vinge
hardpoint-f111-6-right-outer-wing = Station 6, højre ydre vinge
hardpoint-f111-6a-right-rail = Station 6A, højre Sidewinder-skinne
hardpoint-f4-1-left-outboard = Station 1, venstre ydre pylon
hardpoint-f4-2a-left-outer-rail = Station 2A, venstre ydre Sidewinder-skinne
hardpoint-f4-2-left-inboard = Station 2, venstre indre pylon
hardpoint-f4-2b-left-inner-rail = Station 2B, venstre indre Sidewinder-skinne
hardpoint-f4-3-left-forward-well = Station 3, venstre forreste Sparrow-fordybning
hardpoint-f4-4-left-aft-well = Station 4, venstre bagerste Sparrow-fordybning
hardpoint-f4-5-centreline = Station 5, midterlinje
hardpoint-f4-6-right-aft-well = Station 6, højre bagerste Sparrow-fordybning
hardpoint-f4-7-right-forward-well = Station 7, højre forreste Sparrow-fordybning
hardpoint-f4-8b-right-inner-rail = Station 8B, højre indre Sidewinder-skinne
hardpoint-f4-8-right-inboard = Station 8, højre indre pylon
hardpoint-f4-8a-right-outer-rail = Station 8A, højre ydre Sidewinder-skinne
hardpoint-f4-9-right-outboard = Station 9, højre ydre pylon
hardpoint-f15e-2a-left-outer-rail = Station 2A, venstre ydre missilskinne
hardpoint-f15e-2-left-wing = Station 2, venstre vingepylon
hardpoint-f15e-2b-left-inner-rail = Station 2B, venstre indre missilskinne
hardpoint-f15e-lcft-outer = Venstre konformtank, ydre række
hardpoint-f15e-lcft-inner = Venstre konformtank, indre række
hardpoint-f15e-3c-left-forward-cft = Station 3C, venstre konformtank, forreste missil
hardpoint-f15e-4c-left-aft-cft = Station 4C, venstre konformtank, bagerste missil
hardpoint-f15e-7c-right-aft-cft = Station 7C, højre konformtank, bagerste missil
hardpoint-f15e-6c-right-forward-cft = Station 6C, højre konformtank, forreste missil
hardpoint-f15e-rcft-inner = Højre konformtank, indre række
hardpoint-f15e-rcft-outer = Højre konformtank, ydre række
hardpoint-f15e-8b-right-inner-rail = Station 8B, højre indre missilskinne
hardpoint-f15e-8-right-wing = Station 8, højre vingepylon
hardpoint-f15e-8a-right-outer-rail = Station 8A, højre ydre missilskinne
hardpoint-c5-hold = Lastrum (nedkastningspaller)
hardpoint-ch47-cabin = Kabine (faldskærmstropper)
weapon-role-21 = Luft-luft, infrarød målsøgning, meget kort rækkevidde
employment-21 = Rækkevidde: 1-6 km, længere forfra
loadout-none-in-stock = (ikke på lager)
loadout-empties = Tømmer station { $stations } ved lastning
loadout-empties-two = Tømmer stationerne { $first } og { $second } ved lastning
hardpoint-oh58-left-pylon = Venstre våbenpylon
hardpoint-oh58-right-pylon = Højre våbenpylon
hardpoint-mh60r-left-outer = Venstre yderstation (Hellfire-affyringsrampe)
hardpoint-mh60r-left-inner = Venstre inderstation
hardpoint-mh60r-right-inner = Højre inderstation
hardpoint-typhoon-5-left-front-fuselage = Station 5, venstre skrog, forrest
hardpoint-typhoon-6-left-rear-fuselage = Station 6, venstre skrog, bagest
hardpoint-typhoon-7-centreline = Station 7, midterlinje
hardpoint-typhoon-8-right-rear-fuselage = Station 8, højre skrog, bagest
hardpoint-typhoon-9-right-front-fuselage = Station 9, højre skrog, forrest
hardpoint-typhoon-10-right-inner-wing = Station 10, højre indre vinge
hardpoint-typhoon-11-right-wing = Station 11, højre vinge
hardpoint-typhoon-12-right-wing = Station 12, højre vinge
hardpoint-typhoon-13-right-outer-wing = Station 13, højre ydre vinge
weapon-role-22 = Maskingeværbeholder: affyres som kanonen, langs næsen
employment-22 = Rækkevidde: op til 1,5 km, 500 skud pr. beholder
weapon-role-23 = Sensorudløst våben: fyrre skeets skyder ned mod køretøjerne under mønsteret
employment-23 =
    Styres mod punktet, der var markeret med sigtepoden ved udløsningen
    Udløsning: over åbningshøjden sat på SMS-siden (500-3.000 ft)
weapon-role-24 = Let torpedo: falder i faldskærm, søger under vandet og målsøger en ubåd
employment-24 =
    Programmeres på sensoroperatørens WPN-side: kurs, aktiveringsforsinkelse, søgemønster
    Udløsning: over vand, under 300 ft og 100 kt
weapon-role-25 = Stand-off-missil mod landmål: flyver til målet, hvorefter piloten styrer det efter søgerens billede
employment-25 =
    Programmeres på SLAM-siden: marchhøjde, søgerafstand, primært eller sekundært mål
    Rækkevidde: op til 250 km, fire i luften ad gangen
weapon-role-26 = Glidebombe: glider til det udpegede punkt; rækkevidden vokser med udløsningshøjde og fart
employment-26 =
    Rettet mod podens punkt eller jordlåsningen, ellers det primære mål
    Rækkevidde: omkring 20 km lavt, op til 130 km fra stor højde; luftforsvaret kan skyde den ned
weapon-role-27 = Luftaffyret lokkemiddel: flyver med et flys signatur ind i luftforsvaret og trækker dets missiler til sig
employment-27 =
    Flyver til det udpegede punkt og derefter ligeud i op til 10 minutter
    Ufarlig for mål
weapon-role-28 = Faldskærmstropper: en stick soldater, der springer over et sted, de indtager
employment-28 =
    Ud af C-5'ens døre (to sticks) eller CH-47'ens rampe (én stick) over springzonen
    Spring mellem 500 og 1500 ft over jorden, under 150 kt; det meste af en stick skal lande i zonen
weapon-role-29 = Taktisk støjsenderpod: skærer de forstyrrede radarer ned til deres gennembrændingsafstand
employment-29 =
    Indstilles på JAM-siden: én radar eller sektor pr. pod, tænd eller sluk
    Støjsending gør dig synlig længere væk fra
weapon-role-30 = Beholder til angreb på flyvepladser: lægger kraterbomber og panserminer i faldskærme langs en 500 m stribe
employment-30 =
    Bliver på pylonen og kaster i to sekunder; flyv vandret og lavt over målet
    Fra højst 1000 ft over jorden; tre kratere lukker en bane, minerne venter på køretøjer
weapon-role-31 = Ustyrede 70 mm-raketter i en kapsel: par eller salver mod køretøjer og tropper i det åbne
employment-31 =
    Sigt med raketsigtet (CCIP): det viser, hvor en raket affyret nu rammer
    Tryk for et par, hold for en salve; bedst fra et fladt dyk inden for 4 km
weapon-role-32 = Laserstyrede 70 mm-raketter: hver styrer mod målbelysningskapslens laserplet
employment-32 =
    Sæt målkapslen på målet og skyd langs næsen; de drejer ind mod pletten
    Op til 6 km; hold kapslen på målet, til de rammer
weapon-role-33 = Frit faldende bombe på 1000 lb
weapon-role-34 = Frit faldende bombe på 2000 lb
weapon-role-35 = Antiradarmissil: radarer og SAM-stillinger, på kort afstand
employment-35 =
    Rækkevidde: 9-20 km
    Affyring: 3.000-10.000 ft
weapon-role-36 = Ustyrede 127 mm-raketter i en kapsel: par eller salver mod køretøjer og tropper i det åbne
employment-36 =
    Sigt med raketsigtet (CCIP): det viser, hvor en raket affyret nu rammer
    Tryk for et par, hold for en salve; bedst fra et fladt dyk inden for 6 km
weapon-role-37 = Antiradarmissil bygget på Sidewinder: radarer og SAM-stillinger, fra helikopter eller lav højde
employment-37 =
    Rækkevidde: 1-10 km
    Under 1.000 ft stiger den op og dykker ned på radaren ovenfra
# AIM-54C Phoenix
weapon-role-38 = Luft-til-luft, radarstyret, lang rækkevidde: op til seks mål på én gang
employment-38 =
    Rækkevidde: 2-76 km, længere forfra
    Radaren styrer den på dens spor; dens egen målsøger fra 10 sømil (PH ACT: fra skinnen)
# AIM-7M Sparrow
weapon-role-39 = Luft-til-luft, semiaktiv radarmålsøgning, mellemlang rækkevidde
employment-39 =
    Rækkevidde: 1-31 km, længere forfra
    Hold radarens enkeltmålsfølgning, til den rammer
# AIM-174B
weapon-role-40 = Luft-til-luft, radarstyret, lang rækkevidde
employment-40 = Rækkevidde: 3-112 km, længere forfra
# ALARM
weapon-role-41 = Antiradarmissil med ventetilstand: radarer og SAM-stillinger
employment-41 =
    Rækkevidde: 9-32 km mod en låst radar
    Ellers stiger den op over punktet, hænger i sin faldskærm i 30 s og dykker mod en radar, der tænder nedenunder
# MICA IR
weapon-role-42 = Luft-til-luft, infrarød målsøgning, mellemlang rækkevidde
employment-42 = Rækkevidde: 1-22 km, længere forfra
# MICA EM
weapon-role-43 = Luft-til-luft, radarmålsøgning, mellemlang rækkevidde
employment-43 = Rækkevidde: 1-36 km, længere forfra
# AASM Hammer
weapon-role-44 = Glidebombe: glider til det udpegede punkt; rækkevidden vokser med udløsningshøjde og fart
employment-44 =
    Rettet mod podens punkt eller jordlåsningen, ellers det primære mål
    Rækkevidde: omkring 14 km lavt, op til 55 km fra stor højde; luftforsvaret kan skyde den ned
# Meteor
weapon-role-45 = Luft-til-luft, radarstyret, lang rækkevidde
employment-45 = Rækkevidde: 1-72 km, længere forfra
# ASRAAM
weapon-role-46 = Luft-til-luft, infrarød målsøgning, kort rækkevidde
employment-46 = Rækkevidde: 1-27 km, længere forfra
loadout-wingmen = WINGMEN
    .facts = 1 til 3 AI-wingmen i samme fly med samme bevæbning letter forskudt efter dig (eller slutter sig til dig i luften) og flyver i V-formation; radiomenuen ({ KEY("RadioMenu") }) giver dem ordrer

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Indsaml efterretninger om et mål fulgt i DLIR
employment-sigint =
    Vælg SIGINT POD; Enter slår indsamlingen til og fra.
    Åbn bomberummet og hold rekognosceringsmålet låst i DLIR inden for indsamlingsafstand.
    Maskering, hukommelse, tabt sporing, vejr og lukkede luger afbryder indsamlingen; fremskridtet gemmes for hvert mål.
    Krævet afstand og tid afhænger af sværhedsgraden; se fremskridtet på den midterste MFD.
