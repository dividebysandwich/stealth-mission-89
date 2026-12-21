# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = КАРТА ЗАПУСКА

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Ждать 20 % оборотов
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Ждать малого газа (JFS выключается сам)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, позиция подтверждена (ENTR)
chk-f16-ins-ready = Ждать INS: статус 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Ждать APU: 100 % оборотов
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Левый РУД: IDLE
chk-a10-idle-left = Ждать левый двигатель: малый газ, 56 % ВД
chk-a10-throttle-right = Правый РУД: IDLE
chk-a10-idle-right = Ждать правый двигатель: малый газ
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Ждать EGI: выставлена (около 4 минут)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Ждать роста оборотов
chk-av8b-throttle = РУД: наземный IDLE
chk-av8b-idle = Ждать малого газа: 28,5 % оборотов, ENG ST вернулся в OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Ждать INS: QUAL OK (около 3 минут)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Ждать лампу READY APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Ждать 25 % на правом двигателе
chk-fa18-throttle-right = Правый РУД: IDLE
chk-fa18-idle-right = Ждать правый двигатель: малый газ, ENG CRANK выключается сам
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Ждать 25 % на левом двигателе
chk-fa18-throttle-left = Левый РУД: IDLE
chk-fa18-idle-left = Ждать левый двигатель: малый газ
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Ждать INS: OK (около 8 минут)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Ждать, пока APU выключится сама

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Ждать лампу JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Ждать 26 % на правом двигателе
chk-f15e-throttle-right = Правый РУД: IDLE
chk-f15e-idle-right = Ждать правый двигатель: малый газ, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Ждать 26 % на левом двигателе
chk-f15e-throttle-left = Левый РУД: IDLE
chk-f15e-idle-left = Ждать левый двигатель: малый газ
chk-f15e-jfs-off = Ждать, пока JFS выключится сам
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Ждать INS: выставлена (около 4 минут)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Радио, наземный персонал: аэродромное питание
chk-f4e-air = Радио, наземный персонал: воздух запуска
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Ждать 10 % на правом двигателе
chk-f4e-ignition-right = Правая кнопка зажигания: держать
chk-f4e-throttle-right = Правый РУД: IDLE
chk-f4e-idle-right = Ждать правый двигатель: малый газ, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Ждать 10 % на левом двигателе
chk-f4e-ignition-left = Левая кнопка зажигания: держать
chk-f4e-throttle-left = Левый РУД: IDLE
chk-f4e-idle-left = Ждать левый двигатель: малый газ
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Радио, наземный персонал: отключить
chk-f4e-ins = Ждать выставки INS оператором WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Ждать 20 % на правом двигателе
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Ждать правый двигатель: малый газ, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Ждать 20 % на левом двигателе
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Ждать выставки INS оператором RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Ждать лампу ON APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Ждать двигатель 1: NG 66 %, несущий винт 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Ждать двигатель 2: малый газ, несущий винт 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Ждать несущий винт: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
