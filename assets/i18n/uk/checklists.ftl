# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = КАРТА ЗАПУСКУ

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Чекати 20 % обертів
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Чекати малого газу (JFS вимикається сам)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, позицію підтверджено (ENTR)
chk-f16-ins-ready = Чекати INS: статус 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Чекати APU: 100 % обертів
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Лівий РУД: IDLE
chk-a10-idle-left = Чекати лівий двигун: малий газ, 56 % ВТ
chk-a10-throttle-right = Правий РУД: IDLE
chk-a10-idle-right = Чекати правий двигун: малий газ
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Чекати EGI: виставлена (близько 4 хвилин)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Чекати зростання обертів
chk-av8b-throttle = РУД: наземний IDLE
chk-av8b-idle = Чекати малого газу: 28,5 % обертів, ENG ST повернувся в OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Чекати INS: QUAL OK (близько 3 хвилин)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Чекати лампу READY APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Чекати 25 % на правому двигуні
chk-fa18-throttle-right = Правий РУД: IDLE
chk-fa18-idle-right = Чекати правий двигун: малий газ, ENG CRANK вимикається сам
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Чекати 25 % на лівому двигуні
chk-fa18-throttle-left = Лівий РУД: IDLE
chk-fa18-idle-left = Чекати лівий двигун: малий газ
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Чекати INS: OK (близько 8 хвилин)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Чекати, доки APU вимкнеться сама

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Чекати лампу JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Чекати 26 % на правому двигуні
chk-f15e-throttle-right = Правий РУД: IDLE
chk-f15e-idle-right = Чекати правий двигун: малий газ, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Чекати 26 % на лівому двигуні
chk-f15e-throttle-left = Лівий РУД: IDLE
chk-f15e-idle-left = Чекати лівий двигун: малий газ
chk-f15e-jfs-off = Чекати, доки JFS вимкнеться сам
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Чекати INS: виставлена (близько 4 хвилин)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Радіо, наземний персонал: аеродромне живлення
chk-f4e-air = Радіо, наземний персонал: повітря запуску
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Чекати 10 % на правому двигуні
chk-f4e-ignition-right = Права кнопка запалювання: тримати
chk-f4e-throttle-right = Правий РУД: IDLE
chk-f4e-idle-right = Чекати правий двигун: малий газ, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Чекати 10 % на лівому двигуні
chk-f4e-ignition-left = Ліва кнопка запалювання: тримати
chk-f4e-throttle-left = Лівий РУД: IDLE
chk-f4e-idle-left = Чекати лівий двигун: малий газ
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Радіо, наземний персонал: від'єднати
chk-f4e-ins = Чекати виставки INS оператором WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Чекати 20 % на правому двигуні
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Чекати правий двигун: малий газ, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Чекати 20 % на лівому двигуні
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Чекати виставки INS оператором RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Чекати лампу ON APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Чекати двигун 1: NG 66 %, несний гвинт 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Чекати двигун 2: малий газ, несний гвинт 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Чекати несний гвинт: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
