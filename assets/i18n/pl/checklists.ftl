# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = LISTA KONTROLNA ROZRUCHU

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Czekaj na 20 % obrotów
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Czekaj na bieg jałowy (JFS wyłącza się sam)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, pozycja potwierdzona (ENTR)
chk-f16-ins-ready = Czekaj na INS: status 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Czekaj na APU: 100 % obrotów
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Lewa przepustnica: IDLE
chk-a10-idle-left = Czekaj na lewy silnik: bieg jałowy, 56 % rdzenia
chk-a10-throttle-right = Prawa przepustnica: IDLE
chk-a10-idle-right = Czekaj na prawy silnik: bieg jałowy
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Czekaj na EGI: wyrównany (około 4 minut)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Czekaj, aż obroty wzrosną
chk-av8b-throttle = Przepustnica: naziemny IDLE
chk-av8b-idle = Czekaj na bieg jałowy: 28,5 % obrotów, ENG ST z powrotem na OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Czekaj na INS: QUAL OK (około 3 minut)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Czekaj na lampkę READY APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Czekaj na 25 % prawego silnika
chk-fa18-throttle-right = Prawa przepustnica: IDLE
chk-fa18-idle-right = Czekaj na prawy silnik: bieg jałowy, ENG CRANK wyłącza się sam
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Czekaj na 25 % lewego silnika
chk-fa18-throttle-left = Lewa przepustnica: IDLE
chk-fa18-idle-left = Czekaj na lewy silnik: bieg jałowy
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Czekaj na INS: OK (około 8 minut)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Czekaj, aż APU wyłączy się samo

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Czekaj na lampkę JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Czekaj na 26 % prawego silnika
chk-f15e-throttle-right = Prawa przepustnica: IDLE
chk-f15e-idle-right = Czekaj na prawy silnik: bieg jałowy, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Czekaj na 26 % lewego silnika
chk-f15e-throttle-left = Lewa przepustnica: IDLE
chk-f15e-idle-left = Czekaj na lewy silnik: bieg jałowy
chk-f15e-jfs-off = Czekaj, aż JFS wyłączy się sam
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Czekaj na INS: wyrównany (około 4 minut)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, obsługa: podłącz zasilanie lotniskowe
chk-f4e-air = Radio, obsługa: podłącz powietrze rozruchowe
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Czekaj na 10 % prawego silnika
chk-f4e-ignition-right = Prawy przycisk zapłonu: trzymaj
chk-f4e-throttle-right = Prawa przepustnica: IDLE
chk-f4e-idle-right = Czekaj na prawy silnik: bieg jałowy, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Czekaj na 10 % lewego silnika
chk-f4e-ignition-left = Lewy przycisk zapłonu: trzymaj
chk-f4e-throttle-left = Lewa przepustnica: IDLE
chk-f4e-idle-left = Czekaj na lewy silnik: bieg jałowy
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, obsługa: odłącz
chk-f4e-ins = Czekaj na ustawienie INS przez WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Czekaj na 20 % prawego silnika
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Czekaj na prawy silnik: bieg jałowy, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Czekaj na 20 % lewego silnika
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Czekaj na ustawienie INS przez RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Czekaj na lampkę ON APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Czekaj na silnik 1: NG 66 %, wirnik 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Czekaj na silnik 2: bieg jałowy, wirnik 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Czekaj na wirnik: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
