# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = LISTA DE ARRANQUE

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = Esperar al 20 % de RPM
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = Esperar al ralentí (el JFS se para solo)
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM, posición confirmada (ENTR)
chk-f16-ins-ready = Esperar al INS: estado 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = Esperar al APU: 100 % de RPM
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = Gases izquierdos: IDLE
chk-a10-idle-left = Esperar al motor izquierdo: ralentí, 56 % del núcleo
chk-a10-throttle-right = Gases derechos: IDLE
chk-a10-idle-right = Esperar al motor derecho: ralentí
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = Esperar al EGI: alineado (unos 4 minutos)

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = Esperar a que suban las RPM
chk-av8b-throttle = Gases: IDLE de tierra
chk-av8b-idle = Esperar al ralentí: 28,5 % de RPM, ENG ST de vuelta a OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = Esperar al INS: QUAL OK (unos 3 minutos)
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = Esperar la luz READY del APU
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = Esperar al 25 % en el motor derecho
chk-fa18-throttle-right = Gases derechos: IDLE
chk-fa18-idle-right = Esperar al motor derecho: ralentí, ENG CRANK se desconecta solo
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = Esperar al 25 % en el motor izquierdo
chk-fa18-throttle-left = Gases izquierdos: IDLE
chk-fa18-idle-left = Esperar al motor izquierdo: ralentí
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = Esperar al INS: OK (unos 8 minutos)
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = Esperar a que el APU se apague solo

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = Esperar la luz JFS READY
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = Esperar al 26 % en el motor derecho
chk-f15e-throttle-right = Gases derechos: IDLE
chk-f15e-idle-right = Esperar al motor derecho: ralentí, 72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = Esperar al 26 % en el motor izquierdo
chk-f15e-throttle-left = Gases izquierdos: IDLE
chk-f15e-idle-left = Esperar al motor izquierdo: ralentí
chk-f15e-jfs-off = Esperar a que el JFS se apague solo
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = Esperar al INS: alineado (unos 4 minutos)
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = Radio, personal de tierra: conectar energía de tierra
chk-f4e-air = Radio, personal de tierra: conectar aire de arranque
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = Esperar al 10 % en el motor derecho
chk-f4e-ignition-right = Botón de encendido derecho: mantener
chk-f4e-throttle-right = Gases derechos: IDLE
chk-f4e-idle-right = Esperar al motor derecho: ralentí, 65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = Esperar al 10 % en el motor izquierdo
chk-f4e-ignition-left = Botón de encendido izquierdo: mantener
chk-f4e-throttle-left = Gases izquierdos: IDLE
chk-f4e-idle-left = Esperar al motor izquierdo: ralentí
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = Radio, personal de tierra: desconectar
chk-f4e-ins = Esperar la alineación del INS del WSO

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = Esperar al 20 % en el motor derecho
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = Esperar al motor derecho: ralentí, 70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = Esperar al 20 % en el motor izquierdo
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = Esperar la alineación del INS del RIO

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = Esperar la luz ON del APU
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = Esperar al motor 1: NG 66 %, rotor 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = Esperar al motor 2: ralentí, rotor 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = Esperar al rotor: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
