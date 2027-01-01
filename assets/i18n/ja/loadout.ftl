# 兵装エディター（src/loadout.rs）。兵装名は実際の名称のままで翻訳しません。

loadout-none = なし
loadout-briefed = ブリーフィング通り
    .facts = ミッションがブリーフィングされた時の兵装
loadout-own = あなた独自の兵装: この機体での同じ種類の次のミッションでも使われます。{ loadout-briefed } でミッションの兵装に戻ります。
loadout-clear = クリア
    .facts = すべてのハードポイントを空にします
loadout-sync = 編隊に同期
    .facts = まだブリーフィング中のこの任務の他のメンバーに、この機体と兵装を適用します
loadout-synced = 任務の立案者 { $name } からの機体と兵装
loadout-done = 完了
loadout-no-hardpoints = ハードポイントなし
loadout-no-stores = この機体は兵装を搭載しません
loadout-fantasy = 実機には搭載されません
loadout-empty = 空
loadout-out-of-stock = このミッションでは在庫なし
loadout-mirror = 左右同じ
    .facts = { $station } にも搭載します
loadout-stores = 兵装
loadout-stations = ステーション
loadout-click-drawing = または図のステーションをクリック
loadout-needs-equipment = ミッションにはカメラまたは特殊装備が必要です

## What each weapon is for (weapon types 0 to 20)

# AIM-9M Sidewinder
weapon-role-0 = 空対空、赤外線ホーミング、短射程
# AIM-120A AMRAAM
weapon-role-1 = 空対空、レーダーホーミング、中射程
# AGM-88A HARM
weapon-role-2 = 対レーダーミサイル：レーダーと SAM サイト
# Penguin 3 ASM
weapon-role-3 = 対艦ミサイル
# AGM-84A Harpoon
weapon-role-4 = 長射程対艦ミサイル
# AGM-65 Maverick
weapon-role-5 = TV誘導ミサイル：車両、掩蔽壕、建物
# GBU-12 Paveway
weapon-role-6 = レーザー誘導爆弾：堅固な目標
# Mk 20 Rockeye
weapon-role-7 = クラスター爆弾：軟目標と面目標
# Durandal
weapon-role-8 = 滑走路破壊爆弾
# Mk 82 LDGP
weapon-role-9 = 500 lb 自由落下爆弾
# Mk 82 Snakeye
weapon-role-10 = 低空投下用の 500 lb 減速爆弾
# Mk 20 Rockeye II
weapon-role-11 = クラスター爆弾：装甲目標と面目標
# Mk 122 Fireye
weapon-role-12 = 焼夷弾
# CBU-72 FAE
weapon-role-13 = 燃料気化爆弾：面目標
# Mk 35 incendiary
weapon-role-14 = 焼夷クラスター爆弾
# ISCB-1 mines
weapon-role-15 = 地域拒否用の地雷
# IR/optical camera
weapon-role-16 = 目標の偵察写真
# 1900 lb fuel tank
weapon-role-17 = 増槽、投下時に燃料を移送
# Special cargo
weapon-role-18 = ミッション用の物資または貨物
# 20 mm cannon
weapon-role-19 = 機関砲（兵装ではありません）
# AGM-114 Hellfire
weapon-role-20 = レーザー誘導対戦車ミサイル：ターゲティングポッドの向く先へ飛ぶ

## How each weapon is used (ranges in the HUD's km, heights in feet)

employment-0 = 射程：1-12 km、正面ならさらに遠く
employment-1 = 射程：1-38 km、正面ならさらに遠く
employment-2 =
    射程：9-50 km
    発射：5,000-20,000 ft
employment-3 =
    射程：6-14 km（クラシック誘導：13-14 km）
    発射：100-500 ft
employment-4 =
    射程：6-41 km
    発射：2,000-5,000 ft
employment-5 =
    射程：5-10 km
    発射：2,000-5,000 ft
employment-6 =
    射程：1.5 km から高度の 2.5 倍まで、LOCK 点灯（15,000 ft から 14 km、25,000 ft から 18 km）
    投下：15,000-25,000 ft
employment-8 =
    射程：滑走路の手前 0.9-1.3 km
    投下：200-500 ft
employment-9 =
    射程：目標の手前 5-11 km
    投下：3,000-20,000 ft
employment-12 =
    射程：目標の手前 0.9-2.2 km
    投下：100-500 ft
employment-16 = 射程：2-8 km から撮影（近いほど敵が増える）、機首を目標に向ける
employment-18 = 射程：「Drop supplies now」で投下、投下地点から 4 km 以内
employment-20 =
    射程：4-8 km
    発射：2,000-3,000 ft
employment-guided-cluster =
    射程：1.5 km から高度の 2.5 倍まで、LOCK 点灯（3,000 ft から 3.7 km、5,000 ft から 6 km）
    投下：3,000-5,000 ft
employment-medium-retarded =
    射程：目標の手前 1.1-1.6 km
    投下：300-1,000 ft
employment-low-retarded =
    射程：目標の手前 0.9-1.3 km
    投下：200-500 ft

## Hardpoints

hardpoint-left-bay = 左ベイ
hardpoint-right-bay = 右ベイ
hardpoint-left-wing-bay = 左翼ベイ
hardpoint-right-wing-bay = 右翼ベイ
hardpoint-station-1-left-wingtip = ステーション 1、左翼端
hardpoint-station-2-left-outer-wing = ステーション 2、左翼外側
hardpoint-station-3-left-wing = ステーション 3、左翼
hardpoint-station-4-left-inner-wing = ステーション 4、左翼内側
hardpoint-station-5-centreline = ステーション 5、中心線
hardpoint-station-6-right-inner-wing = ステーション 6、右翼内側
hardpoint-station-7-right-wing = ステーション 7、右翼
hardpoint-station-8-right-outer-wing = ステーション 8、右翼外側
hardpoint-station-9-right-wingtip = ステーション 9、右翼端
hardpoint-station-1-left-wingtip-rail = ステーション 1、左翼端レール
hardpoint-station-2-left-outer-pylon = ステーション 2、左外側パイロン
hardpoint-station-3-left-inner-pylon = ステーション 3、左内側パイロン
hardpoint-station-4-right-inner-pylon = ステーション 4、右内側パイロン
hardpoint-station-5-right-outer-pylon = ステーション 5、右外側パイロン
hardpoint-station-6-right-wingtip-rail = ステーション 6、右翼端レール
hardpoint-tornado-left-wing-rail = 左翼、サイドワインダーレール
hardpoint-tornado-left-wing-pylon = 左翼パイロン
hardpoint-tornado-left-shoulder-forward = 左ショルダー、前方
hardpoint-tornado-left-shoulder-aft = 左ショルダー、後方
hardpoint-tornado-right-shoulder-aft = 右ショルダー、後方
hardpoint-tornado-right-shoulder-forward = 右ショルダー、前方
hardpoint-tornado-right-wing-pylon = 右翼パイロン
hardpoint-tornado-right-wing-rail = 右翼、サイドワインダーレール
hardpoint-a10-1-left-outer-wing = ステーション 1、左翼外側
hardpoint-a10-2-left-wing = ステーション 2、左翼
hardpoint-a10-3-left-wing = ステーション 3、左翼
hardpoint-a10-4-left-centre-wing = ステーション 4、左翼中央
hardpoint-a10-5-left-fuselage = ステーション 5、左胴体
hardpoint-a10-6-centreline = ステーション 6、中心線
hardpoint-a10-7-right-fuselage = ステーション 7、右胴体
hardpoint-a10-8-right-centre-wing = ステーション 8、右翼中央
hardpoint-a10-9-right-wing = ステーション 9、右翼
hardpoint-a10-10-right-wing = ステーション 10、右翼
hardpoint-a10-11-right-outer-wing = ステーション 11、右翼外側
hardpoint-av8b-1-left-rail = ステーション 1、左サイドワインダーレール
hardpoint-av8b-3-left-middle-wing = ステーション 3、左翼中央
hardpoint-av8b-4-left-inboard-wing = ステーション 4、左翼内側
hardpoint-av8b-6-right-inboard-wing = ステーション 6、右翼内側
hardpoint-av8b-7-right-middle-wing = ステーション 7、右翼中央
hardpoint-av8b-9-right-rail = ステーション 9、右サイドワインダーレール
hardpoint-f22-left-side-bay = 左サイドベイ（サイドワインダー）
hardpoint-f22-left-main-bay = メインベイ左半分
hardpoint-f22-right-main-bay = メインベイ右半分
hardpoint-f22-right-side-bay = 右サイドベイ（サイドワインダー）
hardpoint-f35c-4-left-outer-bay = ステーション 4、左ベイ外側
hardpoint-f35c-5-left-inner-bay = ステーション 5、左ベイ内側（AMRAAM）
hardpoint-f35c-7-right-inner-bay = ステーション 7、右ベイ内側（AMRAAM）
hardpoint-f35c-8-right-outer-bay = ステーション 8、右ベイ外側
hardpoint-fa18e-8-right-inner-wing = ステーション 8、右翼内側
hardpoint-fa18e-10-right-outer-wing = ステーション 10、右翼外側
hardpoint-fa18e-11-right-wingtip = ステーション 11、右翼端
hardpoint-a6-1-left-outer-wing = ステーション 1、左翼外側
hardpoint-a6-2-left-inner-wing = ステーション 2、左翼内側
hardpoint-a6-4-right-inner-wing = ステーション 4、右翼内側
hardpoint-a6-5-right-outer-wing = ステーション 5、右翼外側
hardpoint-f14-1a-left-shoulder = ステーション 1A、左ショルダーレール
hardpoint-f14-1b-left-glove = ステーション 1B、左グローブパイロン
hardpoint-f14-2-left-nacelle = ステーション 2、左ナセル
hardpoint-f14-3-left-front-tunnel = ステーション 3、前部トンネル、左
hardpoint-f14-4-left-rear-tunnel = ステーション 4、後部トンネル、左
hardpoint-f14-5-right-rear-tunnel = ステーション 5、後部トンネル、右
hardpoint-f14-6-right-front-tunnel = ステーション 6、前部トンネル、右
hardpoint-f14-7-right-nacelle = ステーション 7、右ナセル
hardpoint-f14-8b-right-glove = ステーション 8B、右グローブパイロン
hardpoint-f14-8a-right-shoulder = ステーション 8A、右ショルダーレール
hardpoint-f111-3a-left-rail = ステーション 3A、左サイドワインダーレール
hardpoint-f111-3-left-outer-wing = ステーション 3、左翼外側
hardpoint-f111-4-left-inner-wing = ステーション 4、左翼内側
hardpoint-f111-5-right-inner-wing = ステーション 5、右翼内側
hardpoint-f111-6-right-outer-wing = ステーション 6、右翼外側
hardpoint-f111-6a-right-rail = ステーション 6A、右サイドワインダーレール
hardpoint-f4-1-left-outboard = ステーション 1、左外側パイロン
hardpoint-f4-2a-left-outer-rail = ステーション 2A、左外側サイドワインダーレール
hardpoint-f4-2-left-inboard = ステーション 2、左内側パイロン
hardpoint-f4-2b-left-inner-rail = ステーション 2B、左内側サイドワインダーレール
hardpoint-f4-3-left-forward-well = ステーション 3、左前方スパロー埋め込み部
hardpoint-f4-4-left-aft-well = ステーション 4、左後方スパロー埋め込み部
hardpoint-f4-5-centreline = ステーション 5、中心線
hardpoint-f4-6-right-aft-well = ステーション 6、右後方スパロー埋め込み部
hardpoint-f4-7-right-forward-well = ステーション 7、右前方スパロー埋め込み部
hardpoint-f4-8b-right-inner-rail = ステーション 8B、右内側サイドワインダーレール
hardpoint-f4-8-right-inboard = ステーション 8、右内側パイロン
hardpoint-f4-8a-right-outer-rail = ステーション 8A、右外側サイドワインダーレール
hardpoint-f4-9-right-outboard = ステーション 9、右外側パイロン
hardpoint-f15e-2a-left-outer-rail = ステーション 2A、左外側ミサイルレール
hardpoint-f15e-2-left-wing = ステーション 2、左翼パイロン
hardpoint-f15e-2b-left-inner-rail = ステーション 2B、左内側ミサイルレール
hardpoint-f15e-lcft-outer = 左コンフォーマルタンク、外側列
hardpoint-f15e-lcft-inner = 左コンフォーマルタンク、内側列
hardpoint-f15e-3c-left-forward-cft = ステーション 3C、左コンフォーマルタンク、前方ミサイル
hardpoint-f15e-4c-left-aft-cft = ステーション 4C、左コンフォーマルタンク、後方ミサイル
hardpoint-f15e-7c-right-aft-cft = ステーション 7C、右コンフォーマルタンク、後方ミサイル
hardpoint-f15e-6c-right-forward-cft = ステーション 6C、右コンフォーマルタンク、前方ミサイル
hardpoint-f15e-rcft-inner = 右コンフォーマルタンク、内側列
hardpoint-f15e-rcft-outer = 右コンフォーマルタンク、外側列
hardpoint-f15e-8b-right-inner-rail = ステーション 8B、右内側ミサイルレール
hardpoint-f15e-8-right-wing = ステーション 8、右翼パイロン
hardpoint-f15e-8a-right-outer-rail = ステーション 8A、右外側ミサイルレール
hardpoint-c5-hold = 貨物室 (空中投下パレット)
hardpoint-ch47-cabin = キャビン (空挺部隊)
weapon-role-21 = 空対空、赤外線誘導、非常に短射程
employment-21 = 射程：1-6 km、正面からはさらに遠く
loadout-none-in-stock = (在庫なし)
loadout-empties = 搭載時にステーション { $stations } を空にします
loadout-empties-two = 搭載時にステーション { $first } と { $second } を空にします
hardpoint-oh58-left-pylon = 左兵装パイロン
hardpoint-oh58-right-pylon = 右兵装パイロン
hardpoint-mh60r-left-outer = 左外側ステーション（ヘルファイア発射機）
hardpoint-mh60r-left-inner = 左内側ステーション
hardpoint-mh60r-right-inner = 右内側ステーション
hardpoint-typhoon-5-left-front-fuselage = ステーション 5、左胴体、前方
hardpoint-typhoon-6-left-rear-fuselage = ステーション 6、左胴体、後方
hardpoint-typhoon-7-centreline = ステーション 7、中心線
hardpoint-typhoon-8-right-rear-fuselage = ステーション 8、右胴体、後方
hardpoint-typhoon-9-right-front-fuselage = ステーション 9、右胴体、前方
hardpoint-typhoon-10-right-inner-wing = ステーション 10、右翼内側
hardpoint-typhoon-11-right-wing = ステーション 11、右翼
hardpoint-typhoon-12-right-wing = ステーション 12、右翼
hardpoint-typhoon-13-right-outer-wing = ステーション 13、右翼外側
weapon-role-22 = 機関銃ポッド：機関砲と同様に機首方向へ発射します
employment-22 = 射程：最大 1.5 km、ポッドあたり 500 発
weapon-role-23 = センサー信管兵器：40 個のスキートが下方の車両を撃ちます
employment-23 =
    投下時に照準ポッドで指示した地点へ誘導
    投下：SMS ページで設定した散布高度以上 (500-3,000 ft)
weapon-role-24 = 短魚雷：パラシュートで降下し、水中を捜索して潜水艦にホーミング
employment-24 =
    センサー員のWPNページで設定：針路、起動遅延、捜索パターン
    投下：水上、300 ft・100 kt以下
weapon-role-25 = スタンドオフ対地ミサイル: 目標まで巡航し、その後パイロットがシーカー映像を見ながら誘導する
employment-25 =
    SLAMページで設定: 巡航高度、シーカー起動距離、主目標または副目標
    射程: 最大250 km、同時に4発まで飛行
weapon-role-26 = 滑空爆弾: 指定地点まで滑空する。射程は投下高度と速度で伸びる
employment-26 =
    ポッドの地点か地上ロックを狙う。なければ主目標
    射程: 低空で約20 km、高空から最大130 km。防空網に撃墜されることがある
weapon-role-27 = 空中発射デコイ: 航空機の信号を示して防空網に飛び込み、ミサイルを引きつける
employment-27 =
    指定地点まで飛び、その後最大10分間まっすぐ飛ぶ
    目標には無害
weapon-role-28 = 空挺部隊: 奪取する地点の上空で降下させる一個班
employment-28 =
    C-5 の扉 (二個班) か CH-47 のランプ (一個班) から降下地域の上空で
    対地 500〜1500 ft、150 kt 未満で降下。班の大半が降下地域に着地すること
weapon-role-29 = 戦術妨害ポッド: 妨害したレーダーをバーンスルー距離まで縮める
employment-29 =
    JAM ページで設定: ポッドごとにレーダーかセクター、オン/オフ
    妨害すると遠くから探知される
weapon-role-30 = 飛行場攻撃ディスペンサー: 滑走路破壊子弾と対戦車地雷をパラシュートで長さ500 mの帯状に散布
employment-30 =
    パイロンに付いたまま2秒間散布する。目標上空を低く水平に飛ぶこと
    対地1000 ft以下から。3つのクレーターで滑走路は閉鎖、地雷は車両を待ち受ける
weapon-role-31 = ポッド搭載の無誘導70 mmロケット: 2発ずつまたは連射で車両や暴露した兵員を攻撃
employment-31 =
    ロケット照準(CCIP)で狙う: 今発射したロケットの着弾点を示す
    押すと2発、押し続けると連射。4 km以内の浅い降下からが最適
weapon-role-32 = レーザー誘導70 mmロケット: 各弾が照準ポッドのレーザースポットへ向かう
employment-32 =
    照準ポッドを目標に向け、機首方向に発射する。ロケットはスポットへ旋回する
    最大6 km。命中までポッドを目標に向け続けること
weapon-role-33 = 1000 lb 自由落下爆弾
weapon-role-34 = 2000 lb 自由落下爆弾
weapon-role-35 = 対レーダーミサイル：レーダーと SAM サイト、短射程
employment-35 =
    射程：9-20 km
    発射：3,000-10,000 ft
weapon-role-36 = ポッド搭載の無誘導127 mmロケット: 2発ずつまたは連射で車両や暴露した兵員を攻撃
employment-36 =
    ロケット照準(CCIP)で狙う: 今発射したロケットの着弾点を示す
    押すと2発、押し続けると連射。6 km以内の浅い降下からが最適
weapon-role-37 = サイドワインダー改造の対レーダーミサイル：レーダーと SAM サイト、ヘリや低空から
employment-37 =
    射程：1-10 km
    1,000 ft 未満で発射すると上昇し、レーダーへ真上から突入する
# AIM-54C Phoenix
weapon-role-38 = 空対空、レーダー誘導、長射程：最大 6 目標同時
employment-38 =
    射程：2-76 km、正面ならさらに遠く
    レーダーが航跡で誘導、10 海里から自らのシーカー（PH ACT：レールから）
# AIM-7M Sparrow
weapon-role-39 = 空対空、セミアクティブレーダーホーミング、中射程
employment-39 =
    射程：1-31 km、正面ならさらに遠く
    命中までレーダーの単一目標追尾を維持
# AIM-174B
weapon-role-40 = 空対空、レーダー誘導、長射程
employment-40 = 射程：3-112 km、正面ならさらに遠く
# ALARM
weapon-role-41 = 待機モード付き対レーダーミサイル：レーダーと SAM サイト
employment-41 =
    射程：ロックしたレーダーへ 9-32 km
    それ以外は地点の上空へ上昇し、パラシュートで 30 秒滞空して、下で電波を出したレーダーへ急降下する
# MICA IR
weapon-role-42 = 空対空、赤外線ホーミング、中射程
employment-42 = 射程：1-22 km、正面ならさらに遠く
# MICA EM
weapon-role-43 = 空対空、レーダーホーミング、中射程
employment-43 = 射程：1-36 km、正面ならさらに遠く
# AASM Hammer
weapon-role-44 = 滑空爆弾: 指定地点まで滑空する。射程は投下高度と速度で伸びる
employment-44 =
    ポッドの地点か地上ロックを狙う。なければ主目標
    射程: 低空で約14 km、高空から最大55 km。防空網に撃墜されることがある
# Meteor
weapon-role-45 = 空対空、レーダー誘導、長射程
employment-45 = 射程：1-72 km、正面ならさらに遠く
# ASRAAM
weapon-role-46 = 空対空、赤外線ホーミング、短射程
employment-46 = 射程：1-27 km、正面ならさらに遠く
loadout-wingmen = 僚機
    .facts = 同じ機体と兵装のAI僚機1〜3機が時間差で一緒に離陸し(または離陸後に合流し)、V字編隊を組む。無線メニュー({ KEY("RadioMenu") })で指示を出す

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = DLIRで追尾する目標の情報を収集
employment-sigint =
    SIGINT PODを選択し、Enterで収集をオン/オフ。
    ウェポンベイを開き、収集距離内で偵察目標をDLIRにロックし続ける。
    遮蔽、メモリー、追尾喪失、天候、扉の閉鎖で収集は中断する。進捗は目標ごとに保持される。
    必要な距離と時間は難易度による。進捗は中央MFDに表示。
