# 自定义任务：主菜单的自定义任务、玩家的任务列表和任务编辑器
# （src/custom_mission/），以及自定义任务的简报
# （crates/stealth-mission/src/custom.rs）。

## 主菜单

menu-custom-mission = 自定义任务
    .facts =
        在任务编辑器中自己制作的任务
        放置单位，设定航线，选择目标
        以文件形式保存、导出和导入

## 列表

cust-list-note = 我的任务
cust-none = 还没有自定义任务。按“新建”来制作一个。
cust-unnamed = （未命名）
cust-row = { $theater } · { $date } { $time } · { $units } 个单位
cust-row-issues = 起飞前还有 { $count } 处需要修正
cust-unreadable = 无法读取：{ $error }
cust-new = 新建
    .facts =
        在编辑器中新建任务
cust-edit = 编辑
    .facts =
        在编辑器中打开任务
cust-copy = 复制
    .facts =
        以新名称保存任务的副本
cust-delete = 删除
    .facts =
        删除任务（会先确认）
cust-delete-confirm = 确认删除
cust-export = 导出
    .facts =
        把任务写入 JSON 文件以便分享
cust-import = 导入
    .facts =
        从 JSON 文件读取任务
        桌面版：从导出文件夹读取，或把文件拖到窗口上
cust-fly = 起飞
    .facts =
        执行任务
    .issues = 请先修正编辑器列出的问题
cust-exported = 已导出到 { $path }
cust-downloaded = 已导出：浏览器会保存文件
cust-copied = 已复制到剪贴板
cust-import-none = { $path } 中没有可导入的 JSON 文件
cust-import-pick = 选择要导入的文件：
cust-paste = 粘贴任务的 JSON：
cust-imported = 已导入“{ $name }”
cust-import-failed = 无法导入：{ $error }

## 编辑器

cust-editor = 任务编辑器
cust-unsaved = 未保存
cust-name = 名称
    .hint = 任务名称
cust-save = 保存
    .facts =
        把任务保存到我的任务
    .unnamed = 请先给任务命名
cust-saved = 已保存
cust-leave-unsaved = 任务有未保存的更改。
cust-leave = 不保存并离开
cust-theater-clears = 更换战区或时代会清除单位、机场归属和目标。
cust-change-theater = 更换
cust-page-mission = 任务
cust-page-units = 单位
cust-date = 日期
cust-year = 年
cust-month = 月
cust-day = 日
cust-defences = 战区防空
    .switch = 战区防空
    .facts =
        战区自带的 SAM 阵地和敌方地点周围的高炮
        每个阵地归属离它最近的机场一方
cust-briefing = 简报
    .hint = 起飞前告诉飞行员的内容
cust-help-mission = 在这里设定战区、日期和天气，然后在“单位”页放置单位。点击地图上的机场可设定其归属。
cust-blue = 蓝方
cust-red = 红方
cust-cat-player = 你的飞机
cust-cat-aircraft = 飞机
cust-cat-helicopters = 直升机
cust-cat-air-defence = 防空
cust-cat-armour = 装甲
cust-cat-ships = 舰船
cust-cat-structures = 建筑
cust-player-placed = 你的飞机已经放置：必须删掉第二架。
cust-other-side-types = 对方的型号：
cust-battery = { $system } 连
cust-red-sam-sites = 此列表中的导弹连可部署在任何位置，发射车环绕其雷达。战区原有的防空导弹阵地也可以启用：在地图上点击即可。
cust-help-place = 点击地图放置。
cust-help-units = 选择一个单位，然后点击地图放置。
cust-in-water = 该单位位于水中：应放置在陆地上。
cust-ship-aground = 这艘舰船或其部分航线位于陆地上：舰船需要水面。
cust-help-route = 点击地图添加航路点。完成后按 ESC。
cust-help-pick = 点击地图上的目标。
cust-help-select = 点击地图上的单位、机场、SAM 阵地或地点。拖动单位和航路点可移动它们。
cust-nothing-selected = 未选中任何对象
cust-primary = 主要目标
cust-secondary-optional = 次要目标 (可选)
cust-defend = 防守
    .facts =
        要让它存活，而不是摧毁它
        坚持这些分钟，或进攻者全部消失后完成
cust-defend-row = 防守：{ $target } ({ $minutes } min)
cust-target = 目标
cust-owner = 归属
cust-sam-site = SAM 阵地
cust-place = 地点
cust-sam-radar = SAM 系统
cust-site-off = 关闭
cust-site-theater = 战区默认
cust-site-help = 任务开始时，此系统的敌方阵地会部署在这里。
cust-player-unit = 你的飞机
cust-side = 阵营
cust-type = 类型
cust-waiting-soldier = 士兵动作
cust-soldier-lookout = 1. 眺望远方
cust-soldier-kneeling = 2. 单膝跪地挥手
cust-soldier-waving = 3. 站立挥手
cust-cat-rescue = 营救
cust-soldier = 待接士兵
cust-soldier-placed = 士兵已放置：每个任务只能有一名。
cust-soldier-help = 需要接走的友军士兵：将直升机降落在他40 m以内，并保持静止10秒。
cust-soldier-only-target = 接走他是本任务的唯一目标。
cust-issue-two-soldiers = 只能有一名士兵等待接应
cust-issue-soldier-target = 士兵必须是唯一目标
cust-issue-soldier-settings = 请删除该士兵并重新放置
cust-issue-soldier-helicopter = 接走士兵需要直升机
cust-aircraft = 飞机
cust-count = 架数
cust-wingmen = 僚机
cust-vehicles = 车辆
cust-start = 起始
cust-start-air = 空中
cust-start-ground = 机场
cust-start-carrier = 航空母舰
cust-starts-at = 从 { $base } 出发
cust-snap-other = 那里没有己方基地：将从对方基地出发。
cust-snap-none = 战区中没有这类基地：将在空中开始。
cust-heading = 航向
cust-delay = 延迟出发
cust-route = 航线
cust-add-waypoints = 添加航路点
    .facts =
        然后点击地图添加航路点
        拖动航路点可移动，右键点击可删除
cust-adding-waypoints = 完成添加
cust-loop = 循环
    .facts =
        到达最后一个航路点后再次飞行（行驶）该航线
cust-action-continue = 继续
cust-action-attack = 攻击
cust-action-cap = CAP
cust-action-armed-recon = 武装侦察
cust-action-sead = SEAD
cust-action-hold = 待命
cust-action-land = 降落
cust-remove-waypoint = 删除航路点
cust-no-target = 尚无目标
cust-pick = 选取
cust-lands-at = 在 { $base } 降落
cust-altitude = 高度
cust-delete-unit = 删除单位
cust-ready = 可以起飞。
cust-issues = 需要修正：
cust-issue-no-player = 放置你的飞机（单位，你的飞机）
cust-issue-two-players = 只能有一架你的飞机
cust-issue-no-primary = 选择主要目标
cust-issue-missing-target = 有一个目标已不存在
cust-issue-no-base = { $unit } 没有可出发的基地
cust-issue-enemy-base = { $unit } 从对方基地出发
cust-issue-player-loop = 你的航线不能循环
cust-issue-theater = 未知战区
cust-zoom-in = 放大
cust-zoom-out = 缩小
cust-zoom-fit = 整个战区

## 简报

cust-briefing-title = 自定义任务
cust-briefing-none = 无
cust-briefing-primary = 摧毁：{ $targets }
cust-briefing-secondary = 次要：{ $targets }
cust-briefing-defend = 防守：{ $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = 预计敌方攻击机将空袭{ $place }。守住上空直到击退它们：只要有一架突破，就可能使其失去作用。
scen-intercept = 预警报告：{ $aircraft }正飞往{ $place }。在它们到达前将其击落。
scen-escorted = 有战斗机护航。
scen-cas-column = 敌方 { $count } 辆装甲车的车队正在{ $place }附近行进。找到并摧毁它。
scen-cas-group = 敌方 { $count } 辆装甲车集结在{ $place }周围。在它们继续前进之前将其摧毁。
scen-armour = { $place }附近的 { $count } 辆装甲车
