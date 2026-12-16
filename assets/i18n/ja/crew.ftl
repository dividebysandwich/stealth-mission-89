## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = クルー
crew-name-pilot = パイロット
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = ガンナー

## The menu's lines: what the player says

radio-crew-route = ルート...
radio-crew-altitude = 高度...
radio-crew-pattern = 攻撃パターン...
radio-crew-next-waypoint = 次のウェイポイント
radio-crew-prev-waypoint = 前のウェイポイント
radio-crew-direct-primary = 主目標へ直行
radio-crew-direct-secondary = 副目標へ直行
radio-crew-home = 帰投しろ
radio-crew-orbit = ここで旋回待機
radio-crew-noe = NOEまで降下
radio-crew-low = 低高度へ
radio-crew-medium = 中高度へ
radio-crew-high = 高高度へ
radio-crew-level = 水平爆撃
radio-crew-dive = 降下爆撃
radio-crew-popup = ポップアップ攻撃
radio-crew-laydown = レイダウン攻撃
radio-crew-loft = ロフト攻撃
radio-crew-abort = 攻撃中止
radio-crew-attack-primary = 主目標を攻撃
radio-crew-attack-secondary = 副目標を攻撃
radio-crew-engage-air = 最寄りの空中脅威と交戦
radio-crew-engage-ground = 最寄りの地上脅威と交戦
radio-crew-hold-fire = 射撃待て
radio-crew-resume = 再開

## The AI pilot's answers and calls

crew-ack-waypoint = 了解、ウェイポイント { $waypoint } へ向かう
crew-ack-direct-primary = 了解、主目標へ直行
crew-ack-direct-secondary = 了解、副目標へ直行
crew-ack-home = 了解、帰投する
crew-ack-orbit = 了解、ここで旋回待機
crew-ack-noe = 了解、超低空まで降下
crew-ack-low = 了解、低高度へ
crew-ack-medium = 了解、中高度へ上昇
crew-ack-high = 了解、高高度へ
crew-ack-level = 了解、水平爆撃
crew-ack-dive = 了解、降下爆撃でいく
crew-ack-popup = 了解、ポップアップ攻撃
crew-ack-laydown = 了解、低空レイダウン
crew-ack-loft = 了解、ロフトで投下する
crew-ack-abort = 了解、目標離脱、ルートに戻る
crew-ack-resume = 了解、再開する
crew-unable-no-point = 不可、ルートにその地点なし
crew-unable-no-attack = 攻撃は実行していない
crew-say-reached = ウェイポイント { $waypoint }、ルートを続行
crew-say-taking-off = 離陸する
crew-say-landing = 着陸進入中
crew-say-run-in = 目標へ進入中
crew-say-bombs-away = 爆弾投下
crew-say-shrike-away = Shrike発射
crew-say-again = 投下なし、再進入する
crew-say-off-target = 目標離脱、ルートに戻る
crew-say-target-destroyed = 目標撃破、ルートに戻る
crew-say-engaging = バンディットと交戦
crew-say-fox-one = フォックス・ワン
crew-say-fox-two = フォックス・ツー
crew-say-fox-three = フォックス・スリー
crew-say-break-left = ミサイル、左ブレイク
crew-say-break-right = ミサイル、右ブレイク
crew-say-rolling-in = ロールイン
crew-say-popping-up = ポップアップ
crew-say-pulling-up = 引き起こす

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = 了解、主目標にかかる
crew-ack-attack-secondary = 了解、副目標にかかる
crew-ack-engage-air = 了解、バンディット { $clock }時方向、{ $miles }マイル
crew-ack-engage-ground = 了解、脅威 { $clock }時方向、{ $miles }マイル
crew-ack-hold-fire = 射撃待機
crew-unable-primary-done = 主目標は完了済み
crew-unable-secondary-done = 副目標は完了済み
crew-unable-no-bandit = スコープにバンディットなし
crew-unable-no-threat = 地上脅威は視認できず
crew-say-designated = 目標指定、{ $clock }時方向、{ $miles }マイル
crew-say-locked = ロックオン、{ $clock }時方向、{ $miles }マイル
crew-say-primary-destroyed = 主目標撃破
crew-say-secondary-destroyed = 副目標撃破
crew-say-splash = スプラッシュ・ワン
crew-say-threat-destroyed = 目標撃破
crew-say-good-kill = 撃墜確認
crew-say-good-hits = 命中良好
wing-say-splash = スプラッシュ・ワン、ナイスショット、リード
wing-say-good-hits = 命中良好、リード
crew-say-resuming = 再開する
crew-say-rifle = ライフル
crew-say-guns = ガンズ
crew-say-winchester = ウィンチェスター
crew-say-no-gimbal = ジンバル限界外、左へ旋回してくれ
crew-say-bandit = バンディット、{ $clock }時方向、{ $miles }マイル
crew-say-spike = スパイク、{ $label }、{ $clock }時方向
crew-say-launch = ミサイル発射、{ $clock }時方向
crew-say-contact = コンタクト、{ $clock }時方向、{ $miles }マイル、IFF照会中
crew-say-friendly = IFFは友軍、攻撃中止
