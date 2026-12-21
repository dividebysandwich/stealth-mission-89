# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = CHECKLIST DE PARTIDA

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Aguarde 20 % de RPM
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Aguarde a marcha lenta (o JFS desliga sozinho)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, posição confirmada (ENTR)
chk-f16-ins-ready = Aguarde o INS: status 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Aguarde o APU: 100 % de RPM
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Manete esquerda: IDLE
chk-a10-idle-left = Aguarde o motor esquerdo: marcha lenta, 56 % do núcleo
chk-a10-throttle-right = Manete direita: IDLE
chk-a10-idle-right = Aguarde o motor direito: marcha lenta
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Aguarde o EGI: alinhado (cerca de 4 minutos)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Aguarde o RPM subir
chk-av8b-throttle = Manete: IDLE de solo
chk-av8b-idle = Aguarde a marcha lenta: 28,5 % de RPM, ENG ST de volta a OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Aguarde o INS: QUAL OK (cerca de 3 minutos)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Aguarde a luz READY do APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Aguarde 25 % no motor direito
chk-fa18-throttle-right = Manete direita: IDLE
chk-fa18-idle-right = Aguarde o motor direito: marcha lenta, ENG CRANK desliga sozinho
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Aguarde 25 % no motor esquerdo
chk-fa18-throttle-left = Manete esquerda: IDLE
chk-fa18-idle-left = Aguarde o motor esquerdo: marcha lenta
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Aguarde o INS: OK (cerca de 8 minutos)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Aguarde o APU desligar sozinho

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Aguarde a luz JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Aguarde 26 % no motor direito
chk-f15e-throttle-right = Manete direita: IDLE
chk-f15e-idle-right = Aguarde o motor direito: marcha lenta, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Aguarde 26 % no motor esquerdo
chk-f15e-throttle-left = Manete esquerda: IDLE
chk-f15e-idle-left = Aguarde o motor esquerdo: marcha lenta
chk-f15e-jfs-off = Aguarde o JFS desligar sozinho
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Aguarde o INS: alinhado (cerca de 4 minutos)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Rádio, equipe de solo: conectar energia de solo
chk-f4e-air = Rádio, equipe de solo: conectar ar de partida
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Aguarde 10 % no motor direito
chk-f4e-ignition-right = Botão de ignição direito: segurar
chk-f4e-throttle-right = Manete direita: IDLE
chk-f4e-idle-right = Aguarde o motor direito: marcha lenta, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Aguarde 10 % no motor esquerdo
chk-f4e-ignition-left = Botão de ignição esquerdo: segurar
chk-f4e-throttle-left = Manete esquerda: IDLE
chk-f4e-idle-left = Aguarde o motor esquerdo: marcha lenta
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Rádio, equipe de solo: desconectar
chk-f4e-ins = Aguarde o alinhamento do INS pelo WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Aguarde 20 % no motor direito
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Aguarde o motor direito: marcha lenta, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Aguarde 20 % no motor esquerdo
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Aguarde o alinhamento do INS pelo RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Aguarde a luz ON do APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Aguarde o motor 1: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Aguarde o motor 2: marcha lenta, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Aguarde o rotor: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
