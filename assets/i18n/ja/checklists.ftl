# Start checklists (the kneeboard's BRIEF page during a cold start, `flight::checklist`):
# the panels' legends as engraved, the waits in words.

kb-start-checklist = 始動チェックリスト

## F-16C
chk-f16-main-pwr = MAIN PWR: MAIN PWR
chk-f16-jfs = JFS: START 2
chk-f16-rpm-20 = 回転数 20 % を待つ
chk-f16-throttle-idle = THROTTLE: IDLE
chk-f16-idle = アイドルを待つ（JFS は自動で停止）
chk-f16-avionics = AVIONICS POWER: MMC, ST STA, MFD, UFC, GPS
chk-f16-sensors = SNSR PWR: RIGHT HDPT, FCR, RDR ALT ON
chk-f16-ins-norm = INS: NORM、位置を確認（ENTR）
chk-f16-ins-ready = INS を待つ: ステータス 10
chk-f16-ins-nav = INS: NAV

## A-10C
chk-a10-battery = BATTERY: PWR
chk-a10-inverter = INVERTER: STBY
chk-a10-ac-gens = AC GEN L, R: PWR
chk-a10-apu = APU: START
chk-a10-apu-ready = APU を待つ: 回転数 100 %
chk-a10-apu-gen = APU GEN: PWR
chk-a10-throttle-left = 左スロットル: IDLE
chk-a10-idle-left = 左エンジンを待つ: アイドル、コア 56 %
chk-a10-throttle-right = 右スロットル: IDLE
chk-a10-idle-right = 右エンジンを待つ: アイドル
chk-a10-apu-off = APU GEN: OFF, APU: OFF
chk-a10-cdu-egi = CDU, EGI: ON
chk-a10-cicu-jtrs = CICU, JTRS: ON
chk-a10-iffcc = IFFCC: ON
chk-a10-egi-aligned = EGI を待つ: アライメント完了（約 4 分）

## AV-8B
chk-av8b-battery = BATTERY: BATT
chk-av8b-gen = GEN: GEN
chk-av8b-decs = DECS: ON
chk-av8b-fuel = FUEL SHUTOFF: ON
chk-av8b-eng-st = ENG ST: START
chk-av8b-rpm = 回転数の上昇を待つ
chk-av8b-throttle = スロットル: 地上 IDLE
chk-av8b-idle = アイドルを待つ: 回転数 28.5 %、ENG ST は OFF に戻る
chk-av8b-ins-gnd = INS: GND
chk-av8b-ins-ready = INS を待つ: QUAL OK（約 3 分）
chk-av8b-ins-nav = INS: NAV

## F/A-18E, EA-18G
chk-fa18-batt = BATT: ON
chk-fa18-apu = APU: ON
chk-fa18-apu-ready = APU の READY ライトを待つ
chk-fa18-crank-right = ENG CRANK: RIGHT
chk-fa18-rpm-right = 右エンジンの 25 % を待つ
chk-fa18-throttle-right = 右スロットル: IDLE
chk-fa18-idle-right = 右エンジンを待つ: アイドル、ENG CRANK は自動で OFF
chk-fa18-crank-left = ENG CRANK: LEFT
chk-fa18-rpm-left = 左エンジンの 25 % を待つ
chk-fa18-throttle-left = 左スロットル: IDLE
chk-fa18-idle-left = 左エンジンを待つ: アイドル
chk-fa18-ins-gnd = INS: GND
chk-fa18-ins-ok = INS を待つ: OK（約 8 分）
chk-fa18-ins-nav = INS: NAV
chk-fa18-apu-off = APU の自動停止を待つ

## F-15E
chk-f15e-gens = L GEN, R GEN: ON
chk-f15e-masters = ENG MASTER L, R: ON
chk-f15e-jfs-enable = JFS ENABLE: ON
chk-f15e-jfs = JFS HANDLE: PULL
chk-f15e-jfs-ready = JFS READY ライトを待つ
chk-f15e-lift-right = FINGER LIFT: R
chk-f15e-rpm-right = 右エンジンの 26 % を待つ
chk-f15e-throttle-right = 右スロットル: IDLE
chk-f15e-idle-right = 右エンジンを待つ: アイドル、72 %
chk-f15e-lift-left = FINGER LIFT: L
chk-f15e-rpm-left = 左エンジンの 26 % を待つ
chk-f15e-throttle-left = 左スロットル: IDLE
chk-f15e-idle-left = 左エンジンを待つ: アイドル
chk-f15e-jfs-off = JFS の自動停止を待つ
chk-f15e-ins-gc = INS: GC
chk-f15e-ins-ready = INS を待つ: アライメント完了（約 4 分）
chk-f15e-ins-nav = INS: NAV

## F-4E
chk-f4e-power = 無線、地上員: 地上電源を接続
chk-f4e-air = 無線、地上員: 始動用空気を接続
chk-f4e-master-right = ENG MASTER R: ON
chk-f4e-rpm-right = 右エンジンの 10 % を待つ
chk-f4e-ignition-right = 右点火ボタン: 押し続ける
chk-f4e-throttle-right = 右スロットル: IDLE
chk-f4e-idle-right = 右エンジンを待つ: アイドル、65 %
chk-f4e-gen-right = R GEN: ON
chk-f4e-master-left = ENG MASTER L: ON
chk-f4e-rpm-left = 左エンジンの 10 % を待つ
chk-f4e-ignition-left = 左点火ボタン: 押し続ける
chk-f4e-throttle-left = 左スロットル: IDLE
chk-f4e-idle-left = 左エンジンを待つ: アイドル
chk-f4e-gen-left = L GEN: ON
chk-f4e-disconnect = 無線、地上員: 切り離し
chk-f4e-ins = WSO による INS アライメントを待つ

## F-14B
chk-f14-power = { chk-f4e-power }
chk-f14-air = { chk-f4e-air }
chk-f14-crank-right = ENG CRANK: R
chk-f14-rpm-right = 右エンジンの 20 % を待つ
chk-f14-throttle-right = { chk-f4e-throttle-right }
chk-f14-idle-right = 右エンジンを待つ: アイドル、70 %
chk-f14-crank-left = ENG CRANK: L
chk-f14-rpm-left = 左エンジンの 20 % を待つ
chk-f14-throttle-left = { chk-f4e-throttle-left }
chk-f14-idle-left = { chk-f4e-idle-left }
chk-f14-disconnect = { chk-f4e-disconnect }
chk-f14-ins = RIO による INS アライメントを待つ

## AH-64D
chk-ah64-batt = MSTR IGN: BATT
chk-ah64-apu = APU: START
chk-ah64-apu-on = APU の ON ライトを待つ
chk-ah64-rotor-brake = RTR BRK: OFF
chk-ah64-start-1 = ENG START 1: START
chk-ah64-lever-1 = PWR LVR 1: IDLE
chk-ah64-idle-1 = エンジン 1 を待つ: NG 66 %、ローター 49 %
chk-ah64-start-2 = ENG START 2: START
chk-ah64-lever-2 = PWR LVR 2: IDLE
chk-ah64-idle-2 = エンジン 2 を待つ: アイドル、ローター 58 %
chk-ah64-fly = PWR LVR 1, 2: FLY
chk-ah64-nr = ローターを待つ: 101 %
chk-ah64-apu-off = APU: OFF
chk-ah64-egi = { chk-a10-egi-aligned }
