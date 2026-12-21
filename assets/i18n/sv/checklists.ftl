# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = STARTCHECKLISTA

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Vänta på 20 % varvtal
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Vänta på tomgång (JFS stannar av sig själv)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, position bekräftad (ENTR)
chk-f16-ins-ready = Vänta på INS: status 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Vänta på APU: 100 % varvtal
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Vänster gasreglage: IDLE
chk-a10-idle-left = Vänta på vänster motor: tomgång, 56 % kärna
chk-a10-throttle-right = Höger gasreglage: IDLE
chk-a10-idle-right = Vänta på höger motor: tomgång
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Vänta på EGI: inriktad (cirka 4 minuter)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Vänta tills varvtalet stiger
chk-av8b-throttle = Gasreglage: mark-IDLE
chk-av8b-idle = Vänta på tomgång: 28,5 % varvtal, ENG ST tillbaka till OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Vänta på INS: QUAL OK (cirka 3 minuter)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Vänta på APU:ns READY-lampa
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Vänta på 25 % på höger motor
chk-fa18-throttle-right = Höger gasreglage: IDLE
chk-fa18-idle-right = Vänta på höger motor: tomgång, ENG CRANK slår ifrån av sig själv
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Vänta på 25 % på vänster motor
chk-fa18-throttle-left = Vänster gasreglage: IDLE
chk-fa18-idle-left = Vänta på vänster motor: tomgång
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Vänta på INS: OK (cirka 8 minuter)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Vänta tills APU:n stängs av själv

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Vänta på JFS READY-lampan
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Vänta på 26 % på höger motor
chk-f15e-throttle-right = Höger gasreglage: IDLE
chk-f15e-idle-right = Vänta på höger motor: tomgång, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Vänta på 26 % på vänster motor
chk-f15e-throttle-left = Vänster gasreglage: IDLE
chk-f15e-idle-left = Vänta på vänster motor: tomgång
chk-f15e-jfs-off = Vänta tills JFS stängs av själv
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Vänta på INS: inriktad (cirka 4 minuter)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, markpersonal: anslut markström
chk-f4e-air = Radio, markpersonal: anslut startluft
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Vänta på 10 % på höger motor
chk-f4e-ignition-right = Höger tändknapp: håll
chk-f4e-throttle-right = Höger gasreglage: IDLE
chk-f4e-idle-right = Vänta på höger motor: tomgång, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Vänta på 10 % på vänster motor
chk-f4e-ignition-left = Vänster tändknapp: håll
chk-f4e-throttle-left = Vänster gasreglage: IDLE
chk-f4e-idle-left = Vänta på vänster motor: tomgång
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, markpersonal: koppla bort
chk-f4e-ins = Vänta på WSO:ns INS-inriktning

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Vänta på 20 % på höger motor
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Vänta på höger motor: tomgång, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Vänta på 20 % på vänster motor
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Vänta på RIO:ns INS-inriktning

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Vänta på APU:ns ON-lampa
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Vänta på motor 1: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Vänta på motor 2: tomgång, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Vänta på rotorn: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
