# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = LISTA DE PORNIRE

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Așteptați 20 % turație
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Așteptați ralantiul (JFS se oprește singur)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, poziția confirmată (ENTR)
chk-f16-ins-ready = Așteptați INS: stare 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Așteptați APU: 100 % turație
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Maneta stângă: IDLE
chk-a10-idle-left = Așteptați motorul stâng: ralanti, 56 % miez
chk-a10-throttle-right = Maneta dreaptă: IDLE
chk-a10-idle-right = Așteptați motorul drept: ralanti
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Așteptați EGI: aliniat (circa 4 minute)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Așteptați să crească turația
chk-av8b-throttle = Maneta: IDLE la sol
chk-av8b-idle = Așteptați ralantiul: 28,5 % turație, ENG ST înapoi pe OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Așteptați INS: QUAL OK (circa 3 minute)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Așteptați lumina READY a APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Așteptați 25 % la motorul drept
chk-fa18-throttle-right = Maneta dreaptă: IDLE
chk-fa18-idle-right = Așteptați motorul drept: ralanti, ENG CRANK se oprește singur
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Așteptați 25 % la motorul stâng
chk-fa18-throttle-left = Maneta stângă: IDLE
chk-fa18-idle-left = Așteptați motorul stâng: ralanti
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Așteptați INS: OK (circa 8 minute)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Așteptați ca APU să se oprească singur

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Așteptați lumina JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Așteptați 26 % la motorul drept
chk-f15e-throttle-right = Maneta dreaptă: IDLE
chk-f15e-idle-right = Așteptați motorul drept: ralanti, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Așteptați 26 % la motorul stâng
chk-f15e-throttle-left = Maneta stângă: IDLE
chk-f15e-idle-left = Așteptați motorul stâng: ralanti
chk-f15e-jfs-off = Așteptați ca JFS să se oprească singur
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Așteptați INS: aliniat (circa 4 minute)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, echipa de sol: conectați alimentarea
chk-f4e-air = Radio, echipa de sol: conectați aerul de pornire
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Așteptați 10 % la motorul drept
chk-f4e-ignition-right = Butonul de aprindere drept: țineți
chk-f4e-throttle-right = Maneta dreaptă: IDLE
chk-f4e-idle-right = Așteptați motorul drept: ralanti, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Așteptați 10 % la motorul stâng
chk-f4e-ignition-left = Butonul de aprindere stâng: țineți
chk-f4e-throttle-left = Maneta stângă: IDLE
chk-f4e-idle-left = Așteptați motorul stâng: ralanti
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, echipa de sol: deconectați
chk-f4e-ins = Așteptați alinierea INS de către WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Așteptați 20 % la motorul drept
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Așteptați motorul drept: ralanti, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Așteptați 20 % la motorul stâng
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Așteptați alinierea INS de către RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Așteptați lumina ON a APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Așteptați motorul 1: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Așteptați motorul 2: ralanti, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Așteptați rotorul: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
