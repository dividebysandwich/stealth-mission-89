# カスタムミッション：メインメニューのカスタムミッション、自作ミッションの一覧、
# ミッションエディター（src/custom_mission/）、カスタムミッションのブリーフィング
# （crates/stealth-mission/src/custom.rs）。

## メインメニュー

menu-custom-mission = カスタムミッション
    .facts =
        ミッションエディターで自作するミッション
        ユニットを配置し、ルートを設定し、目標を選ぶ
        ファイルとして保存、エクスポート、インポートできる

## 一覧

cust-list-note = 自作ミッション
cust-none = カスタムミッションはまだありません。「新規」を押して作成してください。
cust-unnamed = （無名）
cust-row = { $theater } · { $date } { $time } · ユニット { $units }
cust-row-issues = 飛行前に直す点が { $count } 件あります
cust-unreadable = 読み込めませんでした：{ $error }
cust-new = 新規
    .facts =
        エディターで新しいミッションを作成
cust-edit = 編集
    .facts =
        ミッションをエディターで開く
cust-copy = コピー
    .facts =
        ミッションのコピーを新しい名前で保存
cust-delete = 削除
    .facts =
        ミッションを削除（先に確認あり）
cust-delete-confirm = 本当に削除
cust-export = エクスポート
    .facts =
        共有用にミッションをJSONファイルへ書き出す
cust-import = インポート
    .facts =
        JSONファイルからミッションを読み込む
        デスクトップ版：エクスポートフォルダーから、またはウィンドウにファイルをドロップ
cust-fly = 出撃
    .facts =
        ミッションを飛行する
    .issues = 先にエディターが示す問題を直してください
cust-exported = { $path } にエクスポートしました
cust-downloaded = エクスポート完了：ブラウザーがファイルを保存します
cust-copied = クリップボードにコピーしました
cust-import-none = { $path } にインポートできるJSONファイルはありません
cust-import-pick = インポートするファイルを選択：
cust-paste = ミッションのJSONを貼り付け：
cust-imported = 「{ $name }」をインポートしました
cust-import-failed = インポートできませんでした：{ $error }

## エディター

cust-editor = ミッションエディター
cust-unsaved = 未保存
cust-name = 名前
    .hint = ミッションの名前
cust-save = 保存
    .facts =
        ミッションを自作ミッションに保存
    .unnamed = 先にミッションに名前を付けてください
cust-saved = 保存しました
cust-leave-unsaved = ミッションに保存していない変更があります。
cust-leave = 保存せずに戻る
cust-theater-clears = 戦域や時代を変えると、ユニット、飛行場の陣営、目標が消えます。
cust-change-theater = 変更
cust-page-mission = ミッション
cust-page-units = ユニット
cust-date = 日付
cust-year = 年
cust-month = 月
cust-day = 日
cust-defences = 戦域の防空
    .switch = 戦域の防空
    .facts =
        戦域本来のSAMサイトと、敵の拠点周辺の対空砲
        各サイトは最寄りの飛行場と同じ陣営になる
cust-briefing = ブリーフィング
    .hint = 飛行前にパイロットに伝える内容
cust-help-mission = ここで戦域、日付、天候を設定し、「ユニット」ページでユニットを配置します。マップ上の飛行場をクリックすると陣営を設定できます。
cust-blue = 青軍
cust-red = 赤軍
cust-cat-player = 自機
cust-cat-aircraft = 航空機
cust-cat-helicopters = ヘリコプター
cust-cat-air-defence = 防空
cust-cat-armour = 機甲
cust-cat-ships = 艦船
cust-cat-structures = 建物
cust-player-placed = 自機は配置済みです：2機目は削除してください。
cust-other-side-types = 相手側の機種：
cust-battery = { $system } 部隊
cust-red-sam-sites = このリストの中隊はどこにでも配置でき、発射機がレーダーを囲みます。戦域に元からあるSAMサイトも、地図上でクリックすると有効にできます。
cust-help-place = マップをクリックして配置します。
cust-help-units = ユニットを選び、マップをクリックして配置します。
cust-in-water = 水上に置かれています。陸上に配置してください。
cust-ship-aground = この艦船または経路の一部が陸上にあります。艦船には水面が必要です。
cust-help-route = マップをクリックしてウェイポイントを追加します。終わったらESC。
cust-help-pick = マップ上の目標をクリックします。
cust-help-select = マップ上のユニット、飛行場、SAMサイト、拠点をクリックします。ユニットとウェイポイントはドラッグで移動できます。
cust-nothing-selected = 何も選択されていません
cust-primary = 主目標
cust-secondary-optional = 副目標 (任意)
cust-defend = 防衛
    .facts =
        破壊ではなく、守り抜く目標
        この分数が過ぎるか、攻撃部隊がいなくなれば達成
cust-defend-row = 防衛目標：{ $target } ({ $minutes } min)
cust-target = 目標
cust-owner = 陣営
cust-sam-site = SAMサイト
cust-place = 拠点
cust-sam-radar = SAMシステム
cust-site-off = オフ
cust-site-theater = 戦域既定
cust-site-help = ミッション開始時、このシステムの敵サイトがここに配置されます。
cust-player-unit = 自機
cust-side = 陣営
cust-type = 種類
cust-waiting-soldier = 兵士の動作
cust-soldier-lookout = 1. 遠くを見渡す
cust-soldier-kneeling = 2. 膝をついて手を振る
cust-soldier-waving = 3. 立って手を振る
cust-cat-rescue = 救出
cust-soldier = 待機中の兵士
cust-soldier-placed = 兵士は配置済みです。1つのミッションに1人だけです。
cust-soldier-help = 回収を待つ味方兵士です。40 m以内にヘリコプターを着陸させ、10秒間静止してください。
cust-soldier-only-target = 兵士の回収がミッション唯一の目標です。
cust-issue-two-soldiers = 回収を待てる兵士は1人だけです
cust-issue-soldier-target = 兵士を唯一の目標にする必要があります
cust-issue-soldier-settings = 兵士を削除して配置し直してください
cust-issue-soldier-helicopter = 兵士の回収にはヘリコプターが必要です
cust-aircraft = 機体
cust-count = 機数
cust-wingmen = 僚機
cust-vehicles = 車両
cust-start = 開始
cust-start-air = 空中
cust-start-ground = 飛行場
cust-start-carrier = 空母
cust-starts-at = { $base } から開始
cust-snap-other = そこに自陣営の基地がありません：相手側の基地から開始します。
cust-snap-none = 戦域にその種類の基地がありません：空中から開始します。
cust-heading = 方位
cust-delay = 開始の遅れ
cust-route = ルート
cust-add-waypoints = ウェイポイント追加
    .facts =
        その後マップをクリックしてウェイポイントを追加
        ウェイポイントはドラッグで移動、右クリックで削除
cust-adding-waypoints = 追加終了
cust-loop = ループ
    .facts =
        最後のウェイポイントの後、ルートを再び飛行（走行）する
cust-action-continue = 続行
cust-action-attack = 攻撃
cust-action-cap = CAP
cust-action-armed-recon = 武装偵察
cust-action-sead = SEAD
cust-action-hold = 待機
cust-action-land = 着陸
cust-remove-waypoint = ウェイポイントを削除
cust-no-target = 目標未設定
cust-pick = 選択
cust-lands-at = { $base } に着陸
cust-altitude = 高度
cust-delete-unit = ユニット削除
cust-ready = 出撃準備完了。
cust-issues = 要修正：
cust-issue-no-player = 自機を配置する（ユニット、自機）
cust-issue-two-players = 自機は1機だけ
cust-issue-no-primary = 主目標を選ぶ
cust-issue-missing-target = 目標が見つからない
cust-issue-no-base = { $unit } に開始する基地がない
cust-issue-enemy-base = { $unit } が相手側の基地から開始する
cust-issue-player-loop = 自機のルートはループできない
cust-issue-theater = 不明な戦域
cust-zoom-in = 拡大
cust-zoom-out = 縮小
cust-zoom-fit = 戦域全体

## ブリーフィング

cust-briefing-title = カスタムミッション
cust-briefing-none = なし
cust-briefing-primary = 破壊目標：{ $targets }
cust-briefing-secondary = 副目標：{ $targets }
cust-briefing-defend = 防衛目標：{ $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = { $place }に敵攻撃機の来襲が予想される。撃退するまで上空を守れ。1機でも突破されれば機能を失うおそれがある。
scen-intercept = 早期警戒によると{ $aircraft }が{ $place }へ向かっている。到達前に撃墜せよ。
scen-escorted = 戦闘機が護衛している。
scen-cas-column = 敵の装甲車両{ $count }両の車列が{ $place }付近を移動中。発見して破壊せよ。
scen-cas-group = 敵の装甲車両{ $count }両が{ $place }周辺に集結している。移動する前に破壊せよ。
scen-armour = { $place }付近の装甲車両{ $count }両
