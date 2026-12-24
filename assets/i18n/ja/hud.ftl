# ゲームのHUDメッセージとフライト中の2Dオーバーレイ（src/hud、src/combat.rs、
# src/csar_view.rs、src/campaign）。HUDは大文字・アクセントなしで描画します。
# アビオニクス固有の語（CCIP、THR、KM、MAXなど）は英語のままです。

hud-no-ejection-seat = 射出座席なし
hud-catapult-power = 発艦のため最大推力
hud-catapult-wait = カタパルト待機中
hud-waypoint-reached = ウェイポイント { $waypoint } 到達
hud-crew-landing = パイロット: 着陸進入
hud-crew-takeoff = パイロット: 離陸
hud-select-camera = カメラ選択
hud-open-bay = ベイを開く
hud-camera-page = { $page } ページ
hud-target-in-view-shoot = 目標視界内 - 撮影
hud-target-in-view = 目標視界内
hud-aim-at-target = 目標に照準
hud-photo = 撮影 { $state }
hud-rearmed = 再武装・給油完了
hud-jett-select = 投棄するステーションを選択
hud-jettisoned = ステーション { $station } 投棄
hud-jett-off = 選択投棄 オフ
hud-jett-station = 投棄: ステーション { $station } { $store }
hud-iff = IFF 問い合わせ
hud-observing = 観戦中 - メニューからミッションを終了
hud-landed-rearm = 着陸 - 再武装するか出撃を終了
hud-divert-accept = 任務変更：{ $title } - { $key } で受諾
hud-objective-achieved = 目標達成

## 任務終了オーバーレイ

end-accomplished = 達成
end-not-accomplished = 未達成
end-primary = 主目標：{ $result }
end-secondary = 副目標：{ $result }
end-kills = 撃破：航空機{ $air }、地上目標{ $ground }
end-time = 任務時間 { $time }
end-damage = 被害：被弾{ $hits }
end-training = 訓練ミッション

## 墜落したパイロットのパネル

csar-flare = 信号フレア
csar-faster = 加速
csar-normal = 通常速度
csar-skip = 回収をスキップ
csar-parachute = パラシュート展開
csar-on-ground = 地上
csar-down = 敵地に墜落
csar-pickup = 救出   UH-60が上空 - 回収中
csar-inbound = 救出   UH-60 { $direction } { $km } KM - 接近中
csar-fire-flare = 救出   UH-60 { $direction } { $km } KM - 接近したらフレアを発射
csar-enemy = 敵    ハインド{ $count }機、最寄り { $km } KM
csar-flares = フレア   { $count }      地上 { $time }

## パネルの協力プレイ通知（src/player_notices.rs）、防空コンソールの注記

notice-joined = { $pilot } が参加
notice-left = { $pilot } が退出
notice-lost-connection = { $pilot } の接続が切れた
st-select-track = 先にトラックを選択してください
hud-auto-hover = 自動ホバリング
hud-auto-start-on = 自動始動
hud-auto-start-off = 自動始動オフ
hud-auto-start-done = エンジン作動中
hud-hover-too-fast = ホバリングには速すぎます ({ $knots } KT 超)
csar-abort = 中止
radio-wing-title = 僚機
radio-wing-engage = 私の目標を攻撃
radio-wing-sams = SAMを攻撃
radio-wing-cover = 援護しろ
radio-wing-rejoin = 編隊に戻れ
radio-wing-rtb = 基地へ帰投
radio-wing-trail = トレイル隊形
radio-wing-spread = スプレッド隊形
radio-wing-ground = 地上目標を攻撃
radio-wing-air = 空中目標を攻撃
radio-wing-type = 同じ種類の目標を攻撃
radio-wing-callsign = 2番機
radio-menu-title = 無線
radio-station-wingman = 僚機
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = 状況報告を要請
radio-awacs-bogey-dope = 最寄りの敵機
radio-awacs-reinforce = 増援を要請
radio-awacs-nearest-base = 最寄りの友軍基地
radio-atc-title = ATC
radio-atc-approach = 進入を要請
radio-atc-weather = 気象を要請
radio-station-ground = 地上員
radio-ground-power = 地上電源を接続
radio-ground-air = 始動用空気を接続
radio-ground-disconnect = 切り離す
hud-ground-power = 地上: 電源接続
hud-ground-air = 地上: 空気接続
hud-ground-disconnected = 地上: 切り離し
radio-panel-hint = タッチ + トリガー、またはスティック：上/下、右 = 呼出、左 = 戻る
