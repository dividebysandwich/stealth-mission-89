# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = INDÍTÁSI ELLENŐRZŐLISTA

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Várjon 20 % fordulatig
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Várjon alapjáratig (a JFS magától leáll)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, pozíció megerősítve (ENTR)
chk-f16-ins-ready = Várjon az INS-re: állapot 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Várjon az APU-ra: 100 % fordulat
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Bal gázkar: IDLE
chk-a10-idle-left = Várjon a bal hajtóműre: alapjárat, 56 % mag
chk-a10-throttle-right = Jobb gázkar: IDLE
chk-a10-idle-right = Várjon a jobb hajtóműre: alapjárat
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Várjon az EGI-re: beállt (kb. 4 perc)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Várjon, amíg a fordulat emelkedik
chk-av8b-throttle = Gázkar: földi IDLE
chk-av8b-idle = Várjon alapjáratig: 28,5 % fordulat, ENG ST vissza OFF-ra
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Várjon az INS-re: QUAL OK (kb. 3 perc)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Várjon az APU READY lámpájára
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Várjon 25 %-ra a jobb hajtóművön
chk-fa18-throttle-right = Jobb gázkar: IDLE
chk-fa18-idle-right = Várjon a jobb hajtóműre: alapjárat, az ENG CRANK magától kikapcsol
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Várjon 25 %-ra a bal hajtóművön
chk-fa18-throttle-left = Bal gázkar: IDLE
chk-fa18-idle-left = Várjon a bal hajtóműre: alapjárat
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Várjon az INS-re: OK (kb. 8 perc)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Várjon, amíg az APU magától leáll

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Várjon a JFS READY lámpára
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Várjon 26 %-ra a jobb hajtóművön
chk-f15e-throttle-right = Jobb gázkar: IDLE
chk-f15e-idle-right = Várjon a jobb hajtóműre: alapjárat, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Várjon 26 %-ra a bal hajtóművön
chk-f15e-throttle-left = Bal gázkar: IDLE
chk-f15e-idle-left = Várjon a bal hajtóműre: alapjárat
chk-f15e-jfs-off = Várjon, amíg a JFS magától leáll
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Várjon az INS-re: beállt (kb. 4 perc)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Rádió, földi személyzet: földi áram
chk-f4e-air = Rádió, földi személyzet: indítólevegő
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Várjon 10 %-ra a jobb hajtóművön
chk-f4e-ignition-right = Jobb gyújtógomb: tartsa
chk-f4e-throttle-right = Jobb gázkar: IDLE
chk-f4e-idle-right = Várjon a jobb hajtóműre: alapjárat, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Várjon 10 %-ra a bal hajtóművön
chk-f4e-ignition-left = Bal gyújtógomb: tartsa
chk-f4e-throttle-left = Bal gázkar: IDLE
chk-f4e-idle-left = Várjon a bal hajtóműre: alapjárat
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Rádió, földi személyzet: lecsatlakoztatás
chk-f4e-ins = Várjon a WSO INS-beállítására

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Várjon 20 %-ra a jobb hajtóművön
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Várjon a jobb hajtóműre: alapjárat, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Várjon 20 %-ra a bal hajtóművön
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Várjon a RIO INS-beállítására

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Várjon az APU ON lámpájára
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Várjon az 1. hajtóműre: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Várjon a 2. hajtóműre: alapjárat, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Várjon a rotorra: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
