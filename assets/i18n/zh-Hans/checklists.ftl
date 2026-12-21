# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = 启动检查单

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = 等待转速 20 %
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = 等待慢车（JFS 自动停止）
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS：NORM，确认位置（ENTR）
chk-f16-ins-ready = 等待 INS：状态 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = 等待 APU：转速 100 %
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = 左油门：IDLE
chk-a10-idle-left = 等待左发动机：慢车，核心 56 %
chk-a10-throttle-right = 右油门：IDLE
chk-a10-idle-right = 等待右发动机：慢车
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = 等待 EGI：对准完成（约 4 分钟）

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = 等待转速上升
chk-av8b-throttle = 油门：地面 IDLE
chk-av8b-idle = 等待慢车：转速 28.5 %，ENG ST 回到 OFF
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = 等待 INS：QUAL OK（约 3 分钟）
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = 等待 APU 的 READY 灯
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = 等待右发达到 25 %
chk-fa18-throttle-right = 右油门：IDLE
chk-fa18-idle-right = 等待右发：慢车，ENG CRANK 自动断开
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = 等待左发达到 25 %
chk-fa18-throttle-left = 左油门：IDLE
chk-fa18-idle-left = 等待左发：慢车
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = 等待 INS：OK（约 8 分钟）
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = 等待 APU 自动关闭

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = 等待 JFS READY 灯
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = 等待右发达到 26 %
chk-f15e-throttle-right = 右油门：IDLE
chk-f15e-idle-right = 等待右发：慢车，72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = 等待左发达到 26 %
chk-f15e-throttle-left = 左油门：IDLE
chk-f15e-idle-left = 等待左发：慢车
chk-f15e-jfs-off = 等待 JFS 自动关闭
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = 等待 INS：对准完成（约 4 分钟）
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = 无线电，地勤：接通地面电源
chk-f4e-air = 无线电，地勤：接通起动气源
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = 等待右发达到 10 %
chk-f4e-ignition-right = 右点火按钮：按住
chk-f4e-throttle-right = 右油门：IDLE
chk-f4e-idle-right = 等待右发：慢车，65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = 等待左发达到 10 %
chk-f4e-ignition-left = 左点火按钮：按住
chk-f4e-throttle-left = 左油门：IDLE
chk-f4e-idle-left = 等待左发：慢车
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = 无线电，地勤：断开
chk-f4e-ins = 等待 WSO 完成 INS 对准

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = 等待右发达到 20 %
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = 等待右发：慢车，70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = 等待左发达到 20 %
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = 等待 RIO 完成 INS 对准

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = 等待 APU 的 ON 灯
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = 等待 1 号发动机：NG 66 %，旋翼 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = 等待 2 号发动机：慢车，旋翼 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = 等待旋翼：101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
