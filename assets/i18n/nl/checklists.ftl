# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = STARTCHECKLIST

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Wacht op 20 % toerental
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Wacht op stationair (de JFS stopt vanzelf)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, positie bevestigd (ENTR)
chk-f16-ins-ready = Wacht op de INS: status 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Wacht op de APU: 100 % toerental
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Linker gashendel: IDLE
chk-a10-idle-left = Wacht op de linkermotor: stationair, 56 % kern
chk-a10-throttle-right = Rechter gashendel: IDLE
chk-a10-idle-right = Wacht op de rechtermotor: stationair
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Wacht op de EGI: uitgelijnd (ongeveer 4 minuten)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Wacht tot het toerental stijgt
chk-av8b-throttle = Gashendel: grond-IDLE
chk-av8b-idle = Wacht op stationair: 28,5 % toerental, ENG ST terug op OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Wacht op de INS: QUAL OK (ongeveer 3 minuten)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Wacht op het READY-lampje van de APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Wacht op 25 % op de rechtermotor
chk-fa18-throttle-right = Rechter gashendel: IDLE
chk-fa18-idle-right = Wacht op de rechtermotor: stationair, ENG CRANK valt vanzelf af
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Wacht op 25 % op de linkermotor
chk-fa18-throttle-left = Linker gashendel: IDLE
chk-fa18-idle-left = Wacht op de linkermotor: stationair
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Wacht op de INS: OK (ongeveer 8 minuten)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Wacht tot de APU vanzelf uitgaat

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Wacht op het lampje JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Wacht op 26 % op de rechtermotor
chk-f15e-throttle-right = Rechter gashendel: IDLE
chk-f15e-idle-right = Wacht op de rechtermotor: stationair, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Wacht op 26 % op de linkermotor
chk-f15e-throttle-left = Linker gashendel: IDLE
chk-f15e-idle-left = Wacht op de linkermotor: stationair
chk-f15e-jfs-off = Wacht tot de JFS vanzelf uitgaat
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Wacht op de INS: uitgelijnd (ongeveer 4 minuten)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, grondpersoneel: grondstroom aansluiten
chk-f4e-air = Radio, grondpersoneel: startlucht aansluiten
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Wacht op 10 % op de rechtermotor
chk-f4e-ignition-right = Rechter ontstekingsknop: vasthouden
chk-f4e-throttle-right = Rechter gashendel: IDLE
chk-f4e-idle-right = Wacht op de rechtermotor: stationair, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Wacht op 10 % op de linkermotor
chk-f4e-ignition-left = Linker ontstekingsknop: vasthouden
chk-f4e-throttle-left = Linker gashendel: IDLE
chk-f4e-idle-left = Wacht op de linkermotor: stationair
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, grondpersoneel: afkoppelen
chk-f4e-ins = Wacht op de INS-uitlijning door de WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Wacht op 20 % op de rechtermotor
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Wacht op de rechtermotor: stationair, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Wacht op 20 % op de linkermotor
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Wacht op de INS-uitlijning door de RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Wacht op het ON-lampje van de APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Wacht op motor 1: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Wacht op motor 2: stationair, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Wacht op de rotor: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
