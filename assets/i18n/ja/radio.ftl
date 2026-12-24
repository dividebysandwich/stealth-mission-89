## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }、{ $next }
radio-sentences = { $first }。{ $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } タワー
atc-station-ground = { $base } グラウンド
atc-station-approach = { $base } アプローチ
atc-station-departure = { $base } デパーチャー
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = 風は静穏
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = 風{ $from }度{ $knots }ノット
atc-wind-gusting = 風{ $from }度{ $knots }ノット、最大{ $gust }ノット
atc-visibility-good = 視程10キロ以上
atc-visibility = 視程{ $km }キロ
# $feet: cloud base.
atc-ceiling = シーリング{ $feet }フィート
atc-sky-clear = 雲なし
atc-field-ifr = 飛行場はIFR
atc-field-vfr = 飛行場はVFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = 北
atc-northeast = 北東
atc-east = 東
atc-southeast = 南東
atc-south = 南
atc-southwest = 南西
atc-west = 西
atc-northwest = 北西

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = 各局、{ $callsign }、感明チェック
atc-request-weather = { $station }、{ $callsign }、気象情報を要請
atc-request-approach = { $station }、{ $callsign }、進入を要請
atc-request-vectors = { $station }、{ $callsign }、レーダー誘導を要請
atc-ready-taxi = { $station }、{ $callsign }、タキシー準備完了
atc-ready-pad = { $station }、{ $callsign }、パッドから出発準備完了
atc-ready-runway = { $station }、{ $callsign }、出発準備完了、滑走路{ $runway }
atc-inbound = { $station }、{ $callsign }、{ $direction }{ $miles }マイル、インバウンド
atc-inbound-land = { $station }、{ $callsign }、{ $direction }{ $miles }マイル、着陸のためインバウンド
atc-straight-in = { $station }、{ $callsign }、ストレートイン{ $miles }マイル、ギアダウン
atc-initial = { $station }、{ $callsign }、イニシャル、滑走路{ $runway }
atc-base = { $callsign }、ベース、ギアダウン
atc-runway-in-sight = { $callsign }、滑走路を視認

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }、{ $wind }、{ $visibility }、{ $sky }、{ $rules }
atc-on-ground = { $callsign }、まだ地上です、離陸後にもう一度呼んでください
atc-radar-contact = { $callsign }、レーダーコンタクト、そのまま継続してください
atc-vectors = { $callsign }、レーダーコンタクト、{ $base } の{ $direction }{ $miles }マイル、ヘディング{ $heading }で飛行、{ $report }マイルで報告してください
atc-taxi = { $callsign }、滑走路{ $runway }へタキシーしてください、{ $wind }
atc-line-up = { $callsign }、滑走路{ $runway }に入って待機、ファイナルに他機あり
atc-takeoff-pad = { $callsign }、{ $wind }、離陸を許可します
atc-takeoff = { $callsign }、{ $wind }、滑走路{ $runway }、離陸を許可します
atc-frequency-change = { $callsign }、周波数の変更を許可します
atc-departed = { $callsign }、レーダーコンタクト、飛行計画どおり上昇、自主航法に戻ってください
atc-closed-divert = { $callsign }、{ $base } は閉鎖中、{ $divert } へダイバートしてください、ヘディング{ $heading }、{ $miles }マイル
atc-closed-no-divert = { $callsign }、{ $base } は閉鎖中、代替飛行場はありません、着陸は機長判断で
atc-cleared-helipad = { $callsign }、ヘリパッドへの着陸を許可します
atc-expect-gca = { $callsign }、レーダーコンタクト、{ $direction }{ $miles }マイル、滑走路{ $runway }のGCAを予定、ヘディング{ $heading }で飛行してください
atc-descend = 2,000フィートまで降下して維持してください
atc-expect-overhead = { $callsign }、レーダーコンタクト、{ $direction }{ $miles }マイル、滑走路{ $runway }のオーバーヘッドを予定、イニシャルで報告してください
atc-service-terminated = { $callsign }、レーダーサービスを終了します
atc-break = { $callsign }、滑走路{ $runway }、滑走路番号上でブレイク、ベースでギアダウンを報告してください
atc-break-number-two = { $callsign }、滑走路{ $runway }、順番は2番、滑走路番号上でブレイク、ベースでギアダウンを報告してください
atc-go-around-gear = { $callsign }、ゴーアラウンド、ゴーアラウンド、ギアが上がっています
atc-check-gear = { $callsign }、ギアダウンを確認してください
atc-missed-approach = { $callsign }、進入復行、滑走路の方位で飛行、2,000フィートまで上昇して維持してください
atc-re-enter = { $callsign }、イニシャルに入り直してください
atc-continue = { $callsign }、進入を継続、滑走路上に他機あり
atc-cleared-land = { $callsign }、{ $wind }、滑走路{ $runway }、着陸を許可します
atc-go-around-traffic = { $callsign }、ゴーアラウンド、滑走路上に他機あり
atc-welcome = { $callsign }、お帰りなさい
atc-welcome-taxi = { $callsign }、お帰りなさい、駐機場へタキシーしてください
atc-turn-right = { $callsign }、右旋回、ヘディング{ $heading }
atc-turn-left = { $callsign }、左旋回、ヘディング{ $heading }
atc-established = { $callsign }、オンコース、接地点まで{ $miles }マイル、ギアは下がっていること、グライドパスで降下を開始してください
atc-too-far = { $callsign }、コースから外れすぎです、2,000フィートまで上昇して維持してください
atc-decision-height = { $callsign }、決心高度です、滑走路は視認できますか？
atc-too-low = { $callsign }、低すぎます、直ちに上昇してください

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = 接地点まで{ $miles }マイル
atc-on-course = オンコース
atc-slightly-right = コースよりやや右、ヘディング{ $heading }へ旋回
atc-right = コースより右、ヘディング{ $heading }へ旋回
atc-slightly-left = コースよりやや左、ヘディング{ $heading }へ旋回
atc-left = コースより左、ヘディング{ $heading }へ旋回
atc-on-glidepath = オングライドパス
atc-well-above = グライドパスより大幅に高い
atc-slightly-above = グライドパスよりやや高い
atc-slightly-below = グライドパスよりやや低い
atc-below = グライドパスより低い、降下率を調整してください
atc-check-wheels = ギアダウンを確認してください
atc-continue-traffic = 進入を継続、滑走路上に他機あり
atc-cleared-runway = { $wind }、滑走路{ $runway }への着陸を許可します

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = 状況報告を要請
awacs-request-bogey-dope = ボギー・ドープ
awacs-request-support = 戦闘機の支援を要請
awacs-request-base = 最寄りの友軍飛行場を要請
awacs-divert = { $callsign }、{ $station }、任務変更：{ $mission }、了解か
awacs-wilco = { $station }、{ $callsign }、ウィルコ、任務を変更して向かう

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = グループ、方位{ $bearing }、{ $miles }マイル
awacs-low = 低高度
awacs-angels = エンジェル{ $angels }
awacs-hot = ホット
awacs-flank = フランク
awacs-beam = ビーム
awacs-cold = コールド
awacs-hostile = 敵機
awacs-hostile-helicopters = 敵ヘリ
awacs-contacts = { $count }機
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = ピクチャー・クリーン
awacs-single = 単一{ $group }
awacs-groups = { $count }グループ
awacs-nearest = 最寄りの{ $group }
awacs-next = 次の{ $group }
awacs-third = 3番目の{ $group }
awacs-bogey-dope = ボギー・ドープ
awacs-clean = クリーン
awacs-field = 最寄りの友軍飛行場は { $base }、方位{ $bearing }、{ $miles }マイル
awacs-deck = 最寄りの友軍艦は { $base }、方位{ $bearing }、{ $miles }マイル
awacs-no-field = ネガティブ、使用可能な友軍飛行場はない
awacs-primary-destroyed = 効果良好、主目標撃破
awacs-secondary-destroyed = 効果良好、副目標撃破
awacs-splash = 了解、スプラッシュ・ワン
awacs-splash-clean = スプラッシュ・ワン、ピクチャー・クリーン

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $aircraft } { $count }機
awacs-scrambling-from = 了解、{ $fighters }が { $base } からスクランブル発進、そちらから{ $miles }マイル
awacs-scrambling = 了解、{ $fighters }がスクランブル発進
awacs-committing = 了解、{ $fighters }がそちらへ向かう、距離{ $miles }マイル
awacs-en-route = 増援はすでに向かっている
awacs-unable = ネガティブ、出せる戦闘機はない

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }、Paddlesコンタクト、ボールをコールせよ。
lso-ball = { $callsign }、ボール、{ $fuel }。
lso-roger = ラジャー、ボール。
lso-wave-off = ウェーブオフ、ウェーブオフ。
lso-wave-off-gear = ウェーブオフ、ウェーブオフ。ギア。
lso-wave-off-foul-deck = ウェーブオフ、ウェーブオフ。ファウル・デッキ。
lso-power = パワー。
lso-low = 低いぞ。
lso-high = 高いぞ。
lso-come-left = 左へ寄せろ。
lso-right-lineup = ラインナップ、右へ。
lso-fast = 速いぞ。
lso-slow = 遅いぞ。

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = 撃墜
notice-kill = 撃破
