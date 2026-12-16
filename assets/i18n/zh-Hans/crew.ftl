## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = 机组
crew-name-pilot = 飞行员
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = 射手

## The menu's lines: what the player says

radio-crew-route = 航线...
radio-crew-altitude = 高度...
radio-crew-pattern = 攻击方式...
radio-crew-next-waypoint = 下一个航路点
radio-crew-prev-waypoint = 上一个航路点
radio-crew-direct-primary = 直飞主要目标
radio-crew-direct-secondary = 直飞次要目标
radio-crew-home = 带我们返航
radio-crew-orbit = 在此盘旋
radio-crew-noe = 下降到 NOE
radio-crew-low = 飞低空
radio-crew-medium = 飞中空
radio-crew-high = 飞高空
radio-crew-level = 水平攻击
radio-crew-dive = 俯冲攻击
radio-crew-popup = 跃升攻击
radio-crew-laydown = 低空平投攻击
radio-crew-loft = 上仰投弹攻击
radio-crew-abort = 中止攻击
radio-crew-attack-primary = 攻击主要目标
radio-crew-attack-secondary = 攻击次要目标
radio-crew-engage-air = 攻击最近的空中威胁
radio-crew-engage-ground = 攻击最近的地面威胁
radio-crew-hold-fire = 停止射击
radio-crew-resume = 继续

## The AI pilot's answers and calls

crew-ack-waypoint = 收到，飞往航路点 { $waypoint }
crew-ack-direct-primary = 收到，直飞主要目标
crew-ack-direct-secondary = 收到，直飞次要目标
crew-ack-home = 收到，返航
crew-ack-orbit = 收到，在此盘旋
crew-ack-noe = 收到，下降贴地飞行
crew-ack-low = 收到，飞低空
crew-ack-medium = 收到，爬升到中空
crew-ack-high = 收到，飞高空
crew-ack-level = 收到，水平攻击
crew-ack-dive = 收到，俯冲攻击
crew-ack-popup = 收到，跃升攻击
crew-ack-laydown = 收到，低空平投
crew-ack-loft = 收到，上仰投弹
crew-ack-abort = 收到，脱离目标，回到航线
crew-ack-resume = 收到，继续
crew-unable-no-point = 无法执行，航线上没有这个点
crew-unable-no-attack = 当前没有攻击
crew-say-reached = 航路点 { $waypoint }，沿航线继续
crew-say-taking-off = 起飞
crew-say-landing = 进场着陆
crew-say-run-in = 进入攻击航路
crew-say-bombs-away = 炸弹投出
crew-say-shrike-away = Shrike 发射
crew-say-again = 未投弹，再来一圈
crew-say-off-target = 脱离目标，回到航线
crew-say-target-destroyed = 目标摧毁，回到航线
crew-say-engaging = 攻击敌机
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = 导弹，向左急转
crew-say-break-right = 导弹，向右急转
crew-say-rolling-in = 进入俯冲
crew-say-popping-up = 跃升
crew-say-pulling-up = 拉起

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = 收到，处理主要目标
crew-ack-attack-secondary = 收到，处理次要目标
crew-ack-engage-air = 收到，敌机 { $clock } 点钟方向，{ $miles } 海里
crew-ack-engage-ground = 收到，威胁 { $clock } 点钟方向，{ $miles } 海里
crew-ack-hold-fire = 停止射击
crew-unable-primary-done = 主要目标已解决
crew-unable-secondary-done = 次要目标已解决
crew-unable-no-bandit = 雷达上没有敌机
crew-unable-no-threat = 没有发现地面威胁
crew-say-designated = 目标已标定，{ $clock } 点钟方向，{ $miles } 海里
crew-say-locked = 已锁定，{ $clock } 点钟方向，{ $miles } 海里
crew-say-primary-destroyed = 主要目标摧毁
crew-say-secondary-destroyed = 次要目标摧毁
crew-say-splash = 击落一架
crew-say-threat-destroyed = 目标摧毁
crew-say-good-kill = 漂亮击落
crew-say-good-hits = 命中良好
wing-say-splash = 击落一架，好枪法，长机
wing-say-good-hits = 命中良好，长机
crew-say-resuming = 继续
crew-say-rifle = Rifle
crew-say-guns = 机炮
crew-say-winchester = 弹药耗尽
crew-say-no-gimbal = 超出云台范围，向左转过来
crew-say-bandit = 敌机，{ $clock } 点钟方向，{ $miles } 海里
crew-say-spike = 被照射，{ $label }，{ $clock } 点钟方向
crew-say-launch = 导弹发射，{ $clock } 点钟方向
crew-say-contact = 发现目标，{ $clock } 点钟方向，{ $miles } 海里，正在询问
crew-say-friendly = IFF 显示友机，放过他
