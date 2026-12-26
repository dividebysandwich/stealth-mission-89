vd-title = 语音
vd-back = 返回选项
vd-radio-voices = 无线电语音
vd-none-yet = 还没有语音：请在下方下载一个。在此之前呼叫以文字显示。
vd-pilot = 飞行员
vd-controllers = 管制员
vd-none = 无（仅文字）
vd-speaker = 说话人
    .one = 该语音的说话人之一（拖动，或点击后输入）
    .corpus = 录音中的 { $corpus }
    .preview = 预览以试听
vd-preview = 预览
    .facts = 在无线电中试听
vd-vary = 每个站位使用不同的管制员
    .facts =
        塔台、进近、离场和 GCA 各使用该语音的不同说话人
        塔台使用上面选定的那个
vd-installed = 已安装
vd-licence-unknown = 许可证未知：参见该语音的 MODEL_CARD
vd-speakers = 说话人：{ $count }
vd-beside-game = 游戏旁
    .facts = 在游戏旁的语音文件夹中找到：请在那里删除
vd-keep = 保留
vd-delete =
    .facts = 删除其文件（会再次确认）
vd-deleted = 已删除 { $name }
vd-download = 下载
vd-no-folder = 没有可保存语音的文件夹（没有主目录）
vd-download-button = 下载
    .facts =
        来自 huggingface.co/rhasspy/piper-voices
        使用前会校验
vd-open = 打开
    .facts =
        打开语音文件夹
        放在这里的 Piper 语音（.onnx 及其 .onnx.json）也会被找到
vd-folder = 语音文件夹：{ $path }
vd-downloading = 正在下载 { $name }
vd-installed-ok = 已安装 { $name }
vd-cancelled = { $name }：下载已取消
vd-failed = { $name }：下载失败：{ $error }
vr-pilot = 飞行员 { $id }
vr-on-radio = { $name } 在无线电中
vr-transmitting = 发射中
vr-microphone = 麦克风：{ $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = 正在听...
vo-not-an-order = 语音：不是命令
vo-heard = 语音：“{ $words }”不是命令
vo-nothing-heard = 语音：什么也没听到
vo-unavailable = 语音：现在无法呼叫“{ $order }”
vo-no-model = 语音命令：请在“选项 > 声音”中下载语音模型
vo-error = 语音命令：{ $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = 塔台
# OPTIONS > SOUND.
vo-section = 语音命令
vo-privacy = 在你的电脑上识别：你的声音不会发送到任何地方
vo-installed = 语音模型：Whisper tiny
vo-download = 下载语音模型（{ $size } MB）
    .facts =
        OpenAI 的 Whisper tiny，来自 huggingface.co/onnx-community
        使用前会校验
vo-downloading = 正在下载语音模型
vo-failed = 下载失败：{ $error }
vo-delete =
    .facts = 删除语音模型的文件（会再次确认）
vo-mode-off = 关闭
    .facts = 不用语音：只用无线电菜单和按键
vo-mode-key = 按键通话
    .facts =
        按住语音命令键（{ $key }，或分配给它的摇杆/VR 按钮），说出命令，然后松开
        说出无线电菜单中的那一行，可以单独说，也可以先说呼叫对象：“二号机，掩护我”
        座舱指令也可以说：“起落架”
vo-mode-auto = 自动
    .facts =
        随时说出命令：话一说完即被接受
        最好使用耳机；无线电通话时不会听取
        语音命令键同样有效
vo-english = 英语语音命令
    .facts = 无论游戏是什么语言，都用英语说出命令
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = 命令列表
    .facts = 可以说的所有指令，用识别的语言
vo-list-intro = 可以单独说一条指令，也可以先说呼叫对象的名称。可用的命令取决于飞机和情况。
vo-list-language = 命令语言：{ $language }
vo-list-callers = 可以先说：{ $names }
vo-list-to-pilot = 机组：你的飞行员
vo-list-to-seat = 机组：另一座位
