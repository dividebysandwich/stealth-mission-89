## The TOOLS screen and the recordings (src/recordings)

menu-tools = 工具
    .facts = 涂装编辑器、资料库和飞行记录
rec-title = 飞行记录
    .facts = 从任意飞机重新观看您的飞行
menu-auto-record = 记录每次飞行
    .facts =
        将每次飞行保存为 Tacview 记录 (.acmi)
        位置: 工具 > 飞行记录
rec-none = 还没有记录。您的飞行会显示在这里。
rec-play = 播放
    .facts = 在游戏世界中播放记录
rec-delete-all = 全部删除
    .facts = 删除所有记录
rec-delete-all-ask = 删除所有记录？
rec-count = 记录：{ $count }
rec-reading = 正在读取记录...
rec-not-in-vr = 记录只能在显示器上播放, 不能在 VR 中播放。
rec-error-read = 无法读取文件: { $error }
rec-error-format = 这不是 ACMI 文本文件。
rec-error-theater = 该记录不是游戏中战区的记录。
rec-error-empty = 该记录中没有可看的内容。

## The bar while one plays

rec-bar =
    .play = 播放 (空格)
    .pause = 暂停 (空格)
    .back = 后退 10 秒 (左箭头)
    .forward = 前进 10 秒 (右箭头)
    .previous = 上一架飞机 (Page Up)
    .next = 下一架飞机 (Page Down)
rec-speed = 速度
rec-free-camera = 自由相机
    .facts = 用 { KEY("FreeCamera") } 移动, Shift: 加快, Ctrl: 减慢
rec-hide = 隐藏
    .facts = 按 Esc 重新显示控制栏
rec-gone = 已消失
fm-end-playback = 返回飞行记录
