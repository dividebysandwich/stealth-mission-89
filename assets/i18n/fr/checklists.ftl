# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = CHECK-LIST DE DÉMARRAGE

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Attendre 20 % de régime
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Attendre le ralenti (le JFS s'arrête seul)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS : NORM, position confirmée (ENTR)
chk-f16-ins-ready = Attendre l'INS : état 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Attendre l'APU : 100 % de régime
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Manette gauche : IDLE
chk-a10-idle-left = Attendre le moteur gauche : ralenti, 56 % du corps
chk-a10-throttle-right = Manette droite : IDLE
chk-a10-idle-right = Attendre le moteur droit : ralenti
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Attendre l'EGI : aligné (environ 4 minutes)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Attendre que le régime monte
chk-av8b-throttle = Manette : IDLE sol
chk-av8b-idle = Attendre le ralenti : 28,5 % de régime, ENG ST revenu sur OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Attendre l'INS : QUAL OK (environ 3 minutes)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Attendre le voyant READY de l'APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Attendre 25 % sur le moteur droit
chk-fa18-throttle-right = Manette droite : IDLE
chk-fa18-idle-right = Attendre le moteur droit : ralenti, ENG CRANK revient seul
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Attendre 25 % sur le moteur gauche
chk-fa18-throttle-left = Manette gauche : IDLE
chk-fa18-idle-left = Attendre le moteur gauche : ralenti
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Attendre l'INS : OK (environ 8 minutes)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Attendre que l'APU s'arrête seul

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Attendre le voyant JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Attendre 26 % sur le moteur droit
chk-f15e-throttle-right = Manette droite : IDLE
chk-f15e-idle-right = Attendre le moteur droit : ralenti, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Attendre 26 % sur le moteur gauche
chk-f15e-throttle-left = Manette gauche : IDLE
chk-f15e-idle-left = Attendre le moteur gauche : ralenti
chk-f15e-jfs-off = Attendre que le JFS s'arrête seul
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Attendre l'INS : aligné (environ 4 minutes)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, mécaniciens : brancher le groupe électrique
chk-f4e-air = Radio, mécaniciens : brancher l'air de démarrage
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Attendre 10 % sur le moteur droit
chk-f4e-ignition-right = Bouton d'allumage droit : maintenir
chk-f4e-throttle-right = Manette droite : IDLE
chk-f4e-idle-right = Attendre le moteur droit : ralenti, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Attendre 10 % sur le moteur gauche
chk-f4e-ignition-left = Bouton d'allumage gauche : maintenir
chk-f4e-throttle-left = Manette gauche : IDLE
chk-f4e-idle-left = Attendre le moteur gauche : ralenti
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, mécaniciens : débrancher
chk-f4e-ins = Attendre l'alignement de l'INS par le WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Attendre 20 % sur le moteur droit
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Attendre le moteur droit : ralenti, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Attendre 20 % sur le moteur gauche
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Attendre l'alignement de l'INS par le RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Attendre le voyant ON de l'APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Attendre le moteur 1 : NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Attendre le moteur 2 : ralenti, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Attendre le rotor : 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
