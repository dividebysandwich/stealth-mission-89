## The TOOLS screen and the recordings (src/recordings)

menu-tools = ツール
    .facts = 塗装エディター、リファレンス、飛行の記録
rec-title = 飛行記録
    .facts = 自分の飛行をどの機体からでも見直せます
menu-auto-record = すべての飛行を記録
    .facts =
        飛行ごとに Tacview の記録 (.acmi) を保存します
        保存先: ツール > 飛行記録
rec-none = まだ記録がありません。飛行するとここに表示されます。
rec-play = 再生
    .facts = 記録をゲームの世界で再生します
rec-delete-all = すべて削除
    .facts = すべての記録を削除
rec-delete-all-ask = すべての記録を削除しますか？
rec-count = 記録：{ $count }
rec-reading = 記録を読み込んでいます...
rec-not-in-vr = 記録はモニターでのみ再生できます。VR では再生できません。
rec-error-read = ファイルを読み込めません: { $error }
rec-error-format = ACMI のテキストファイルではありません。
rec-error-theater = この記録はゲームの戦域のものではありません。
rec-error-empty = この記録には表示するものがありません。

## The bar while one plays

rec-bar =
    .play = 再生 (スペース)
    .pause = 一時停止 (スペース)
    .back = 10 秒戻る (左矢印)
    .forward = 10 秒進む (右矢印)
    .previous = 前の機体 (Page Up)
    .next = 次の機体 (Page Down)
rec-speed = 速度
rec-free-camera = フリーカメラ
    .facts = { KEY("FreeCamera") } で移動、Shift: 速く、Ctrl: 遅く
rec-hide = 隠す
    .facts = Esc でバーを戻します
rec-gone = 消失
fm-end-playback = 飛行記録に戻る
