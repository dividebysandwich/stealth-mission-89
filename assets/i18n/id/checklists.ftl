# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = DAFTAR PERIKSA START

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Tunggu 20 % RPM
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Tunggu idle (JFS berhenti sendiri)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, posisi dikonfirmasi (ENTR)
chk-f16-ins-ready = Tunggu INS: status 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Tunggu APU: 100 % RPM
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Tuas gas kiri: IDLE
chk-a10-idle-left = Tunggu mesin kiri: idle, inti 56 %
chk-a10-throttle-right = Tuas gas kanan: IDLE
chk-a10-idle-right = Tunggu mesin kanan: idle
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Tunggu EGI: selaras (sekitar 4 menit)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Tunggu RPM naik
chk-av8b-throttle = Tuas gas: IDLE darat
chk-av8b-idle = Tunggu idle: RPM 28,5 %, ENG ST kembali ke OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Tunggu INS: QUAL OK (sekitar 3 menit)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Tunggu lampu READY APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Tunggu 25 % pada mesin kanan
chk-fa18-throttle-right = Tuas gas kanan: IDLE
chk-fa18-idle-right = Tunggu mesin kanan: idle, ENG CRANK mati sendiri
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Tunggu 25 % pada mesin kiri
chk-fa18-throttle-left = Tuas gas kiri: IDLE
chk-fa18-idle-left = Tunggu mesin kiri: idle
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Tunggu INS: OK (sekitar 8 menit)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Tunggu APU mati sendiri

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Tunggu lampu JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Tunggu 26 % pada mesin kanan
chk-f15e-throttle-right = Tuas gas kanan: IDLE
chk-f15e-idle-right = Tunggu mesin kanan: idle, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Tunggu 26 % pada mesin kiri
chk-f15e-throttle-left = Tuas gas kiri: IDLE
chk-f15e-idle-left = Tunggu mesin kiri: idle
chk-f15e-jfs-off = Tunggu JFS mati sendiri
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Tunggu INS: selaras (sekitar 4 menit)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, kru darat: sambungkan daya darat
chk-f4e-air = Radio, kru darat: sambungkan udara start
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Tunggu 10 % pada mesin kanan
chk-f4e-ignition-right = Tombol pengapian kanan: tahan
chk-f4e-throttle-right = Tuas gas kanan: IDLE
chk-f4e-idle-right = Tunggu mesin kanan: idle, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Tunggu 10 % pada mesin kiri
chk-f4e-ignition-left = Tombol pengapian kiri: tahan
chk-f4e-throttle-left = Tuas gas kiri: IDLE
chk-f4e-idle-left = Tunggu mesin kiri: idle
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, kru darat: lepaskan
chk-f4e-ins = Tunggu penyelarasan INS oleh WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Tunggu 20 % pada mesin kanan
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Tunggu mesin kanan: idle, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Tunggu 20 % pada mesin kiri
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Tunggu penyelarasan INS oleh RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Tunggu lampu ON APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Tunggu mesin 1: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Tunggu mesin 2: idle, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Tunggu rotor: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
