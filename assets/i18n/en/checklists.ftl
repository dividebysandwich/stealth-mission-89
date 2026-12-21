# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = START CHECKLIST

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Wait for 20 % RPM
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Wait for idle (the JFS stops by itself)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, position confirmed (ENTR)
chk-f16-ins-ready = Wait for the INS: status 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Wait for the APU: 100 % RPM
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Left throttle: IDLE
chk-a10-idle-left = Wait for the left engine: idle, 56 % core
chk-a10-throttle-right = Right throttle: IDLE
chk-a10-idle-right = Wait for the right engine: idle
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Wait for the EGI: aligned (about 4 minutes)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Wait for the RPM to rise
chk-av8b-throttle = Throttle: ground IDLE
chk-av8b-idle = Wait for idle: 28.5 % RPM, ENG ST back to OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Wait for the INS: QUAL OK (about 3 minutes)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Wait for the APU's READY light
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Wait for 25 % on the right engine
chk-fa18-throttle-right = Right throttle: IDLE
chk-fa18-idle-right = Wait for the right engine: idle, ENG CRANK off by itself
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Wait for 25 % on the left engine
chk-fa18-throttle-left = Left throttle: IDLE
chk-fa18-idle-left = Wait for the left engine: idle
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Wait for the INS: OK (about 8 minutes)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Wait for the APU to shut down by itself

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Wait for the JFS READY light
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Wait for 26 % on the right engine
chk-f15e-throttle-right = Right throttle: IDLE
chk-f15e-idle-right = Wait for the right engine: idle, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Wait for 26 % on the left engine
chk-f15e-throttle-left = Left throttle: IDLE
chk-f15e-idle-left = Wait for the left engine: idle
chk-f15e-jfs-off = Wait for the JFS to shut down by itself
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Wait for the INS: aligned (about 4 minutes)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, ground crew: connect ground power
chk-f4e-air = Radio, ground crew: connect start air
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Wait for 10 % on the right engine
chk-f4e-ignition-right = Right ignition button: hold
chk-f4e-throttle-right = Right throttle: IDLE
chk-f4e-idle-right = Wait for the right engine: idle, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Wait for 10 % on the left engine
chk-f4e-ignition-left = Left ignition button: hold
chk-f4e-throttle-left = Left throttle: IDLE
chk-f4e-idle-left = Wait for the left engine: idle
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, ground crew: disconnect
chk-f4e-ins = Wait for the WSO's INS alignment

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Wait for 20 % on the right engine
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Wait for the right engine: idle, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Wait for 20 % on the left engine
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Wait for the RIO's INS alignment

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Wait for the APU's ON light
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Wait for engine 1: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Wait for engine 2: idle, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Wait for the rotor: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
