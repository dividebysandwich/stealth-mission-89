vd-title = 音声
vd-back = オプションに戻ります
vd-radio-voices = 無線音声
vd-none-yet = 音声がまだありません。下からダウンロードしてください。それまで呼び出しはテキストです。
vd-pilot = パイロット
vd-controllers = 管制官
vd-none = なし (テキストのみ)
vd-speaker = 話者
    .one = 音声の話者の一人 (ドラッグ、またはクリックして入力)
    .corpus = 録音中の { $corpus }
    .preview = 試聴して聞く
vd-preview = 試聴
    .facts = 無線で聞く
vd-vary = ステーションごとに別の管制官
    .facts =
        タワー、アプローチ、出発、GCAはそれぞれ音声の別の話者で話します
        タワーは上で選んだものです
vd-installed = インストール済み
vd-licence-unknown = ライセンス不明：音声の MODEL_CARD を参照
vd-speakers = 話者：{ $count }
vd-beside-game = ゲームの隣
    .facts = ゲームの隣の音声フォルダーにありました。そこで削除してください
vd-keep = 残す
vd-delete =
    .facts = ファイルを削除します (再度確認します)
vd-deleted = { $name } を削除しました
vd-download = ダウンロード
vd-no-folder = 音声を保存するフォルダーがありません (ホームディレクトリなし)
vd-download-button = ダウンロード
    .facts =
        huggingface.co/rhasspy/piper-voices から
        使用前に検証されます
vd-open = 開く
    .facts =
        音声フォルダーを開きます
        ここに置いたPiper音声 (.onnx と .onnx.json) も見つかります
vd-folder = 音声フォルダー：{ $path }
vd-downloading = { $name } をダウンロード中
vd-installed-ok = { $name } をインストールしました
vd-cancelled = { $name }：ダウンロードをキャンセルしました
vd-failed = { $name }：ダウンロードに失敗しました：{ $error }
vr-pilot = パイロット { $id }
vr-on-radio = { $name } が無線中
vr-transmitting = 送信中
vr-microphone = マイク：{ $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = 聞いています...
vo-not-an-order = 音声：コマンドではありません
vo-heard = 音声：「{ $words }」はコマンドではありません
vo-nothing-heard = 音声：何も聞こえませんでした
vo-unavailable = 音声：「{ $order }」は今は呼び出せません
vo-no-model = 音声コマンド：オプション > サウンドで音声認識モデルをダウンロードしてください
vo-error = 音声コマンド：{ $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = タワー
# OPTIONS > SOUND.
vo-section = 音声コマンド
vo-privacy = このコンピューターで認識します。あなたの声はどこにも送信されません
vo-installed = 音声認識モデル：Whisper tiny
vo-download = 音声認識モデルをダウンロード ({ $size } MB)
    .facts =
        OpenAI の Whisper tiny、huggingface.co/onnx-community から
        使用前に検証されます
vo-downloading = 音声認識モデルをダウンロード中
vo-failed = ダウンロードに失敗しました：{ $error }
vo-delete =
    .facts = 音声認識モデルのファイルを削除します (再度確認します)
vo-mode-off = オフ
    .facts = 音声なし：無線メニューとキーのみ
vo-mode-key = プッシュトゥトーク
    .facts =
        音声コマンドキー ({ $key }、または割り当てたジョイスティック/VRボタン) を押し続け、コマンドを話して離します
        無線メニューの行をそのまま、または呼び出し相手に続けて話します：「2番機、援護しろ」
        コックピットの操作も話せます：「ギア」
vo-mode-auto = 自動
    .facts =
        いつでもコマンドを話せます。話すのを止めると受け付けます
        ヘッドセットの使用がおすすめです。無線の送話中は聞き取りません
        音声コマンドキーも使えます
vo-english = 英語の音声コマンド
    .facts = ゲームの言語に関係なく、コマンドを英語で話します
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = コマンド一覧
    .facts = 認識される言語で言えるすべての指示
vo-list-intro = 指示だけを言うか、呼びかける相手の名前に続けて言ってください。使えるコマンドは機体と状況によります。
vo-list-language = コマンドの言語: { $language }
vo-list-callers = 先に言える名前: { $names }
vo-list-to-pilot = 乗員: パイロット
vo-list-to-seat = 乗員: もう一方の座席
