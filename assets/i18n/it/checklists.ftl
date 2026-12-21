# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = CHECKLIST DI AVVIAMENTO

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Attendere il 20 % di giri
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Attendere il minimo (il JFS si spegne da solo)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, posizione confermata (ENTR)
chk-f16-ins-ready = Attendere l'INS: stato 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Attendere l'APU: 100 % di giri
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Manetta sinistra: IDLE
chk-a10-idle-left = Attendere il motore sinistro: minimo, 56 % del nucleo
chk-a10-throttle-right = Manetta destra: IDLE
chk-a10-idle-right = Attendere il motore destro: minimo
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Attendere l'EGI: allineato (circa 4 minuti)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Attendere che i giri salgano
chk-av8b-throttle = Manetta: IDLE a terra
chk-av8b-idle = Attendere il minimo: 28,5 % di giri, ENG ST tornato su OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Attendere l'INS: QUAL OK (circa 3 minuti)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Attendere la luce READY dell'APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Attendere il 25 % sul motore destro
chk-fa18-throttle-right = Manetta destra: IDLE
chk-fa18-idle-right = Attendere il motore destro: minimo, ENG CRANK si disinserisce da solo
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Attendere il 25 % sul motore sinistro
chk-fa18-throttle-left = Manetta sinistra: IDLE
chk-fa18-idle-left = Attendere il motore sinistro: minimo
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Attendere l'INS: OK (circa 8 minuti)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Attendere che l'APU si spenga da sola

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Attendere la luce JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Attendere il 26 % sul motore destro
chk-f15e-throttle-right = Manetta destra: IDLE
chk-f15e-idle-right = Attendere il motore destro: minimo, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Attendere il 26 % sul motore sinistro
chk-f15e-throttle-left = Manetta sinistra: IDLE
chk-f15e-idle-left = Attendere il motore sinistro: minimo
chk-f15e-jfs-off = Attendere che il JFS si spenga da solo
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Attendere l'INS: allineato (circa 4 minuti)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, personale di terra: collegare l'alimentazione
chk-f4e-air = Radio, personale di terra: collegare l'aria di avviamento
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Attendere il 10 % sul motore destro
chk-f4e-ignition-right = Pulsante di accensione destro: tenere
chk-f4e-throttle-right = Manetta destra: IDLE
chk-f4e-idle-right = Attendere il motore destro: minimo, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Attendere il 10 % sul motore sinistro
chk-f4e-ignition-left = Pulsante di accensione sinistro: tenere
chk-f4e-throttle-left = Manetta sinistra: IDLE
chk-f4e-idle-left = Attendere il motore sinistro: minimo
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, personale di terra: scollegare
chk-f4e-ins = Attendere l'allineamento dell'INS del WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Attendere il 20 % sul motore destro
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Attendere il motore destro: minimo, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Attendere il 20 % sul motore sinistro
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Attendere l'allineamento dell'INS del RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Attendere la luce ON dell'APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Attendere il motore 1: NG 66 %, rotore 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Attendere il motore 2: minimo, rotore 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Attendere il rotore: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
