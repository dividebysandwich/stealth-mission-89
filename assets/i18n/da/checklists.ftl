# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = STARTTJEKLISTE

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Vent på 20 % omdrejninger
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Vent på tomgang (JFS stopper af sig selv)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, position bekræftet (ENTR)
chk-f16-ins-ready = Vent på INS: status 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Vent på APU: 100 % omdrejninger
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Venstre gashåndtag: IDLE
chk-a10-idle-left = Vent på venstre motor: tomgang, 56 % kerne
chk-a10-throttle-right = Højre gashåndtag: IDLE
chk-a10-idle-right = Vent på højre motor: tomgang
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Vent på EGI: justeret (ca. 4 minutter)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Vent på at omdrejningerne stiger
chk-av8b-throttle = Gashåndtag: jord-IDLE
chk-av8b-idle = Vent på tomgang: 28,5 % omdrejninger, ENG ST tilbage på OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Vent på INS: QUAL OK (ca. 3 minutter)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Vent på APU'ens READY-lys
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Vent på 25 % på højre motor
chk-fa18-throttle-right = Højre gashåndtag: IDLE
chk-fa18-idle-right = Vent på højre motor: tomgang, ENG CRANK slår selv fra
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Vent på 25 % på venstre motor
chk-fa18-throttle-left = Venstre gashåndtag: IDLE
chk-fa18-idle-left = Vent på venstre motor: tomgang
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Vent på INS: OK (ca. 8 minutter)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Vent på at APU'en slukker af sig selv

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Vent på JFS READY-lyset
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Vent på 26 % på højre motor
chk-f15e-throttle-right = Højre gashåndtag: IDLE
chk-f15e-idle-right = Vent på højre motor: tomgang, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Vent på 26 % på venstre motor
chk-f15e-throttle-left = Venstre gashåndtag: IDLE
chk-f15e-idle-left = Vent på venstre motor: tomgang
chk-f15e-jfs-off = Vent på at JFS slukker af sig selv
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Vent på INS: justeret (ca. 4 minutter)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, jordpersonel: tilslut jordstrøm
chk-f4e-air = Radio, jordpersonel: tilslut startluft
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Vent på 10 % på højre motor
chk-f4e-ignition-right = Højre tændingsknap: hold
chk-f4e-throttle-right = Højre gashåndtag: IDLE
chk-f4e-idle-right = Vent på højre motor: tomgang, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Vent på 10 % på venstre motor
chk-f4e-ignition-left = Venstre tændingsknap: hold
chk-f4e-throttle-left = Venstre gashåndtag: IDLE
chk-f4e-idle-left = Vent på venstre motor: tomgang
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, jordpersonel: frakobl
chk-f4e-ins = Vent på WSO'ens INS-justering

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Vent på 20 % på højre motor
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Vent på højre motor: tomgang, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Vent på 20 % på venstre motor
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Vent på RIO'ens INS-justering

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Vent på APU'ens ON-lys
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Vent på motor 1: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Vent på motor 2: tomgang, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Vent på rotoren: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
