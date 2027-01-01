# 主菜单和单次任务界面（src/menu.rs）。

## 战区（stealth_host::theater::THEATERS）

theater-libya = 利比亚（1986）
    .facts =
        锡德拉湾和利比亚海岸
        “黄金峡谷行动”时期
        多数时候沙漠晴空万里
theater-persian_gulf = 波斯湾（1984）
    .facts =
        两伊“油轮战争”时期
        海上和沿海沙漠
        所有战区中天气最晴朗
theater-north_cape = 北角
    .facts =
        挪威北极地区和科拉半岛
        苏联北方舰队的母港
        低云层频繁
theater-central_europe = 中欧
    .facts =
        德国上空的北约对华约
        晴天仅占 15% 的时间
theater-vietnam = 越南
    .facts =
        河内和海防地区
        丛林和山地地形
        30% 的任务有雷暴
theater-middle_east = 中东
    .facts =
        地中海东部和黎凡特
        天空大多晴朗
theater-desert_storm = 沙漠风暴
    .facts =
        科威特和伊拉克，1991 年
        F-117A 的真实首战
        沙漠天空大多晴朗
theater-cuba = 古巴
    .facts =
        加勒比海岛屿战区
        海上和陆地目标
        热带：15% 的任务有风暴
theater-korea = 朝鲜半岛
    .facts =
        非军事区以北的朝鲜半岛
        山地地形
        天气多变，各种天空都有可能
theater-ukraine = 乌克兰（2026）
    .facts =
        乌克兰东部、克里米亚和俄罗斯南部
        从哈尔科夫到赫尔松的前线燃烧不止
        开阔的农田，前线的城镇满目疮痍
theater-gulf_of_finland = 芬兰湾（2027）
    .facts =
        芬兰南部、爱沙尼亚和圣彼得堡地区
        芬兰和爱沙尼亚边境爆发战争
        北方针叶林、湖泊和灰色的北方海洋
theater-suwalki = 苏瓦乌基走廊（2027）
    .facts =
        加里宁格勒、波兰东北部、立陶宛和白俄罗斯西部
        俄军钳形攻势向苏瓦乌基走廊合拢
        湖泊、森林和农田

## 态势（交战规则）

roe-0 = 冷战
    .facts =
        和平时期的秘密行动
        保持不被发现最为重要
        巡逻的敌机较少
        确切的交战规则见简报
roe-1 = 有限战争
    .facts =
        地区性武装冲突
        敌方防空处于戒备状态
        敌机比冷战时更多
roe-2 = 常规战争
    .facts =
        全面战争
        敌方所有部队都处于活动状态
        敌机比冷战时更多

## 任务类型

kind-strike = 打击
    .facts =
        摧毁、拍摄或抵达地面目标
        主要目标和次要目标
        对地武器配置
kind-air = 空战
    .facts =
        拦截敌机
        运输机、轰炸机或战斗机巡逻队
        空对空导弹武器配置
kind-strike-training = 打击训练
    .facts =
        打击任务练习
        学习武器和导航
kind-air-training = 空战训练
    .facts =
        空对空任务练习
        学习拦截和导弹
kind-drone-defense = 无人机防御
    .facts =
        仅限乌克兰、芬兰湾和苏瓦乌基走廊
        在“天竺葵”攻击无人机机群袭击城市或核电站之前将其拦下
        然后轰炸其发射场
kind-cap = 战斗空中巡逻
    .facts =
        在数分钟内保卫机场或据点，抵御攻击机空袭
        无地面目标；空对空导弹
kind-intercept = 拦截
    .facts =
        在来袭的攻击机到达目标前将其击落
        无地面目标；空对空导弹
kind-cas = 近距空中支援
    .facts =
        摧毁据点周围的坦克群或行进中的车队
        适合 A-10、直升机和各种攻击机
quick-patriot = 爱国者导弹连
    .facts =
        操作爱国者导弹连的控制台
        敌方攻击机来袭其守卫的机场
quick-gepard = 猎豹防空炮
    .facts =
        操作猎豹自行防空炮
        直升机、飞机和攻击无人机来袭其守卫的机场
quick-drones = 无人机指挥中心
    .facts =
        在前线操纵侦察、攻击和拦截无人机
        找到并摧毁附近的敌方高炮和防空导弹

## 对手

opponents-0 = 新手
    .facts =
        缺乏经验的敌方机组
        最简单的设置
opponents-1 = 普通
    .facts =
        水平一般的敌方机组
        默认设置
opponents-2 = 老手
    .facts =
        技术娴熟的敌方机组
        舰船和巡逻队更多
opponents-3 = 精英
    .facts =
        最优秀的敌方飞行员和 SAM 机组
        最难的设置
opponents-free = 自由飞行
    .facts =
        没有敌军，只有友军飞机
        沿随机地点的航线飞行，或随意飞往任何地方
section-air-defences = 防空
air-defences-none = 无
    .facts =
        没有地空导弹阵地和高炮
        只有敌方战斗机构成威胁
air-defences-low = 薄弱
    .facts =
        约一半地空导弹阵地，型号较旧
        高炮减半
air-defences-normal = 普通
    .facts =
        取决于局势和对手
        默认设置
air-defences-high = 密集
    .facts =
        所有地空导弹阵地启用，型号较新
        高炮加倍
section-enemy-aircraft = 敌机
enemy-aircraft-none = 无
    .facts =
        没有敌方战斗机
        空战任务的目标仍会飞行
enemy-aircraft-low = 少
    .facts =
        巡逻减半
        最多两次紧急起飞
enemy-aircraft-normal = 普通
    .facts =
        取决于局势和对手
        默认设置
enemy-aircraft-high = 多
    .facts =
        每支巡逻旁再加一支
        紧急起飞频率加倍
section-length = 任务长度
length-short = 短
    .facts =
        目标靠近基地
        航段较短，约为通常航线的一半
length-medium = 中
    .facts =
        通常的距离
        标准设置
length-long = 长
    .facts =
        基地和目标较远
        航段较长，约为通常航线的一倍半
section-support = 支援
support-none = 无
    .facts =
        单机飞行
support-wingman = 僚机
    .facts =
        1 至 3 架与你同型的 AI 僚机
        听从你的无线电指令
support-sead = SEAD 编队
    .facts =
        F-16 先于你起飞
        用 HARM 攻击航线上的地空导弹阵地
support-both = 僚机 + SEAD
    .facts =
        AI 僚机，以及先行的 F-16
        用 HARM 攻击航线上的地空导弹阵地
ff-title = 自由飞行
ff-summary = 任何地方都没有敌军：只有友军飞机和部队。想飞到哪里就飞到哪里。
ff-objective = 建议航线：{ $route }，然后返回 { $base }。

## 天气

sky-random = 随机
    .facts =
        根据战区气候随机生成
        每次新任务都会变化
        云层会遮挡双方的视线
sky-clear = 晴朗
    .facts =
        无云
        能见度 40 km
        经典 DOS 时代的天空
sky-scattered = 少云
    .facts =
        积云 20-45%，云底 2500-6000 ft
        有时高空有一层薄高层云
        能见度 30 km
sky-broken = 多云
    .facts =
        积云 45-70%，云底 2000-5000 ft
        上方常有一层层积云
        能见度 25 km
sky-overcast = 阴天
    .facts =
        层云 80-100%，云底 1500-5000 ft
        下方有少量碎积云
        能见度 20 km
sky-storm = 风暴
    .facts =
        积雨云高达 40000 ft
        1000 ft 以上有低层云和积云
        能见度 8 km
menu-random-cover = 随机云量
    .facts =
        主云层的云量随天气随机生成
        取消勾选可自行设定
        主云层：阴天和风暴为层云，其余为积云
menu-cover-slider =
    .facts =
        主云层覆盖天空的比例
        对晴朗天空无效

## 月亮

moon-date = 任务日期
    .facts =
        简报日期的真实月相
        需要开启昼夜变化开关（现代）
moon-0 = 新月
    .facts =
        没有月光：漆黑的夜晚，只有灯光和星星
        敌方飞行员在 2 km 处看到您
moon-1 = 蛾眉月
    .facts = 傍晚天空中的一弯细月，午夜前落下
moon-2 = 上弦月
    .facts = 半边被照亮，傍晚升起，午夜前后落下
moon-3 = 盈凸月
    .facts = 明亮，下午升起，午夜后才落下
moon-4 = 满月
    .facts =
        整夜在天，午夜时最高
        敌方飞行员在 4 km 处看到您
moon-5 = 亏凸月
    .facts = 明亮，傍晚升起，一直到早晨
moon-6 = 下弦月
    .facts = 半边被照亮，午夜前后升起
moon-7 = 残月
    .facts = 黎明前升起的一弯细月

## 飞机

aircraft-f117 =
    .facts =
        隐形攻击机
        亚音速，7 g
        与真机相同：2 个弹舱，无机炮
aircraft-f117retro =
    .facts =
        经典游戏中的 F-117A
        经典座舱，4 个弹舱，机炮
        空对空导弹，雷达反射更大
aircraft-f16 =
    .facts =
        多用途战斗机
        2 马赫级，9 g，滚转迅速
        带 RWR 的 F-16 座舱
aircraft-f22 =
    .facts =
        隐身空优战斗机
        2 马赫级，超音速巡航，9 g
        内置弹舱，推力矢量
aircraft-fa18e =
    .facts =
        多用途战斗机，从航母起飞
        1.6 马赫，7.5 g
        玻璃座舱，触摸屏 UFC
aircraft-ea18g =
    .facts =
        电子攻击机，从航母起飞
        为打击干扰敌方雷达
        双座：飞行员和电子战军官
aircraft-f14 =
    .facts =
        舰载舰队防空战斗机，双人纵列
        1.9 马赫，可变后掠翼，不死鸟导弹
        模拟座舱，RIO 的雷达显示器
aircraft-f111 =
    .facts =
        远程低空突防攻击机，并列双座
        2 马赫，可变后掠翼，地形跟随雷达
        “铺路钉”吊舱，带两台多功能显示器的模拟座舱
aircraft-f4e =
    .facts =
        越战时代的战斗轰炸机，飞行员和武器系统军官
        马赫 2.2，机鼻下方 M61 机炮
        机腹下四个半埋位置挂 Sparrow，以及 Sidewinder
aircraft-f15e =
    .facts =
        双重任务战斗轰炸机，飞行员和武器系统军官
        马赫 2.3，M61 机炮，地形跟随雷达
        保形油箱上成排挂弹，LANTIRN 吊舱
aircraft-f35c =
    .facts =
        舰载隐身多用途战斗机
        马赫 1.6，7.5 g，全景触摸屏座舱
        内置弹舱，翼下挂架可挂重型弹药
aircraft-rafale =
    .facts =
        鸭式三角翼多用途战斗机
        马赫 1.8、9 g、30 毫米机炮、地形跟随
        触摸屏座舱；MICA 导弹、Hammer 炸弹
aircraft-typhoon =
    .facts =
        灵活的鸭式三角翼战斗机
        马赫 2、9 g、27 毫米机炮、超音速巡航
        点阵显示按键；Meteor 和 ASRAAM 导弹
aircraft-a6 =
    .facts =
        舰载全天候攻击机，双人并列座舱
        亚音速，6.5 g，无加力
        模拟座舱：VDI 和雷达显示器
aircraft-tornado =
    .facts =
        低空突击机
        变后掠翼随速度后掠
        现代座舱，三块 MFD
aircraft-a10 =
    .facts =
        近距空中支援飞机
        速度慢，皮实耐打，30 mm 机炮
        A-10C 座舱，两块 MFD
aircraft-av8b =
    .facts =
        V/STOL 攻击机
        推力矢量：悬停，随处降落
        喷口杆：R / F，Shift 用于止动位
aircraft-uh60 =
    .facts =
        通用直升机
        运送部队：降落在目标附近
        周期变距杆和总距杆
aircraft-ah1z =
    .facts =
        攻击直升机
        炮塔机炮、Hellfire、AIM-9
        机炮和 Hellfire 跟随吊舱的指向
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        双座攻击直升机
        炮塔机炮、地狱火、毒刺
        第二名玩家可作为射手搭乘
aircraft-mh60r =
    .facts =
        反潜直升机，从航母起飞
        声呐浮标、吊放声呐、磁异探测、Mk 54
        第二名玩家可担任传感器操作员

## 分区和分组

section-theater = 战区
section-era = 时代
era-native = 战区默认
    .facts =
        每个战区按原样，使用其自身年份
        所有飞机和武器
era-vietnam = 越战时代（1960-1975）
    .facts =
        米格-17、米格-21 和 SA-2
        F-4、A-6 和 F-111：没有 AMRAAM、HARM 或隐身
era-cold-war = 冷战（1976-1999）
    .facts =
        米格-29、侧卫和 SA-10
        隐身、狂风和 F-16
era-modern = 现代（2000-2030）
    .facts =
        苏-35、S-400 和铠甲
        F-22、超级大黄蜂和 NASAMS
era-any-aircraft = 任意飞机
    .facts =
        驾驶任何时代的飞机和武器
        敌人及其防空仍属于该时代
section-opponents = 对手
section-situation = 态势
section-mission = 任务
section-moon = 月亮
section-start-time = 起始时间
section-weather = 天气
section-realism = 拟真度
section-tacview = Tacview
section-mission-summary = 任务概要
section-briefing = 简报
group-mission = 任务
group-conditions = 条件
group-vehicle = 载具
group-simulation = 模拟

## 任务选项

menu-start-random = 随机
    .facts =
        每次新任务随机生成，与经典模式相同
        白天 06:00-08:00 或夜间 18:00-20:00
        取消勾选可自选时刻
menu-start-slider =
    .facts =
        起飞时间
        夜间为 18:00 至 06:00
        新任务时保留此设置
menu-crash-protection = 防撞保护
    .facts =
        在近地面时自动拉起（起落架收起）
        触地和碰撞不会致命
        关闭：始终可能撞地
menu-tacview-real-time = 实时遥测
    .facts =
        飞行时将飞行数据发送给 Tacview
        在 Tacview 中：Record > Real-Time Telemetry
        地址 127.0.0.1，端口 42674（--tacview-address）
switch-game = 游戏
switch-real = 真实
menu-damage = 损伤
    .facts =
        武器损伤
        游戏：经典损伤；命中会累积，但不会击落飞机
        真实：一发导弹命中就可能摧毁飞机（弹射！），损坏更多系统，常引发火灾，火会自行烧尽或使飞机爆炸
        真实：受损的操纵面会使飞机失去配平或产生振荡
menu-guidance = 制导
    .facts =
        导弹制导
        经典：导弹径直飞向目标
        真实：按比例导引飞向碰撞点；发动机会燃尽，导弹继续滑翔，每次转弯都会损失速度（仅在发动机燃烧时有烟）
        真实：SAM 对远距离目标采用抛物线弹道；AIM-120 先直飞 3 秒（拉起可使其抛射）
menu-air-defence = 防空
    .facts =
        低空防空火力
        经典：只有 SAM 阵地和战斗机
        真实：雷达引导的 ZSU-23-4 高炮（其雷达像 SAM 的雷达一样能发现您）和 S-60 高射炮连守卫机场和目标；城镇中的 MANPADS 小组会向所见目标发射 SA-14
        在设防地区低空飞行会变得危险；炸弹和机炮可摧毁这些火炮

## 主界面

menu-title = STEALTH MISSION 89
menu-subtitle = 任务规划系统
menu-single-mission = 单次任务
    .facts =
        在您选择的战区执行一次任务
        选择选项，规划航线和武器配置
menu-career = 生涯
    .facts =
        飞行员记录：军衔、勋章、出击
        服役期：在一个战区执行 12 次出击
        被摧毁的目标不会复原
menu-campaign = 动态战役
    .facts =
        实时动态战役
        夺取敌方的城市和机场
        任务根据实时态势生成
menu-multiplayer = 多人游戏
    .facts = 动态战役中的合作模式
    .join = 加入公共列表中的服务器
    .host = 加入服务器，或创建战役并在其中飞行
menu-reference = 资料库
    .facts =
        双方的全部飞机、车辆、舰船和防空武器
        旋转并缩放它们的 3D 模型
ref-helicopters = 直升机
ref-vehicles = 地面车辆
ref-ships = 舰船
ref-missiles = 导弹
ref-hint = 拖动旋转，滚动缩放
ref-view-external = 外部视角
ref-view-front = 前座视角
ref-view-back = 后座视角
ref-view-side = 侧座视角
ref-fishing-boat = 武装渔船
ref-trawler = 拖网渔船
ref-submarine = 潜艇
menu-options = 选项
    .facts =
        游戏：座舱、HUD 和航电风格，自动配平
        图形、音量、按键和摇杆绑定
        保存后用于之后的飞行
    .short = 游戏、图形、声音和控制
menu-download = 下载
    .facts =
        适用于 Windows、Linux 和 macOS 的桌面版游戏
        支持 VR 和多人游戏
        Steam Deck 和 Steam Frame：Linux AppImage
menu-discord = DISCORD
    .facts =
        一起飞行、报告错误、分享任务
        关注开发进展
menu-quit = 退出
    .facts = 退出到桌面
menu-quit-confirm = 退出游戏?
    .text = 返回桌面。
menu-version = 版本 { $version }
menu-new-version = 新版本 { $version } 可用
    .facts = 打开下载页面

## 单次任务界面

menu-career-sortie = 生涯出击
menu-tour-sortie = { $pilot }  //  服役期出击 { $sortie }/{ $length }
menu-msn = 任务规划系统  //  MSN { $seed }
menu-no-targets = 本服役期已没有尚存的目标
menu-plan-route = 规划航线
    .facts =
        显示敌方雷达和 SAM 覆盖范围的战区地图
        添加、移动和删除导航点
        目标和着陆基地保持固定
menu-loadout = 武器配置
    .facts =
        选择每个弹舱或挂架上的外挂
        初始为简报规定的武器
menu-generating = 生成中...
menu-back-records = 返回飞行员记录
menu-back-main = 返回主菜单
menu-new-sortie = 新出击
menu-new-mission = 新任务
    .facts =
        随机生成不同的目标
        保留所有选项和起始时间
menu-load = 载入
    .facts =
        飞行中保存的任务（菜单：保存任务）
        从保存的位置继续飞行
menu-fly = 起飞
    .facts = 执行简报规定的任务并起飞
menu-lined-up = 跑道上开始
    .facts =
        开:在跑道上开始,准备起飞
        关:在停机坪开始并滑行到跑道;僚机在你身后滑行
menu-cold-start = 冷启动
    .facts =
        开：在停机坪上全部关闭：启动发动机，打开航电并对准 INS
        关：全部开启并已对准
menu-fly-vr = 以 VR 飞行
    .facts =
        在 VR 头显中重新启动游戏
        飞行的就是这个任务
    .no-mission = 请先生成任务
    .no-runtime = 没有运行中的 OpenXR 运行时（Monado、WiVRn、SteamVR）
menu-vr-failed = 无法以 VR 启动：{ $error }

## 任务概要

summary-theater = 战区
summary-situation = 态势
summary-mission = 任务
summary-opponents = 对手
summary-time = 时间
summary-weather = 天气
summary-fuel = 燃油
summary-night = 夜间
summary-day = 白天
summary-time-value = { $daytime }  起飞 { $depart }
summary-weather-value = { $sky }  能见度 { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = 武器：{ $stores }
summary-intelligence = 情报
aircraft-rah66 =
    .facts =
        隐身侦察直升机
        弹舱：地狱火或毒刺
        在雷达上难以发现，速度慢或悬停
menu-ai-flight = AI飞行
    .facts =
        AI飞机
        经典：AI的喷气机像在轨道上一样以固定速度飞行，无视向它们发射的导弹
        真实：与你相同的飞行模型（推力、阻力、过载限制）：急转弯和爬升会让它们损失速度
        真实：它们会防御所发现的导弹：对远距离射击左右规避（crank），对近距离射击投放红外诱饵弹或箔条并俯冲
menu-terrain = 地形
    .facts =
        地形起伏
        经典：原版游戏的平坦地面（山脉保留）¶ 真实：起伏的丘陵和更高的高地；地面单位、SAM 阵地和飞行员可以躲在其后
aircraft-oh58 =
    .facts =
        武装侦察直升机，灵活
        挂架：地狱火、毒刺或 12.7 mm 吊舱
        桅杆瞄准具，头盔显示
aircraft-ch47 =
    .facts =
        串列旋翼货运直升机
        吊运补给和后勤货物
        无需抵消扭矩：旋翼相互抵消
aircraft-c5 =
    .facts =
        四发战略运输机
        在空军基地之间运送弹药
        很重: 滚转和抬头都很慢
aircraft-ac130 =
    .facts =
        侧射炮艇机
        以吊舱瞄准的 40 毫米和 105 毫米火炮
        向左盘旋使火炮指向目标

menu-wind = 风
wind-random = 随机
    .facts =
        随天气而定: 雷暴时风最强
        每次新任务都会改变
wind-calm = 静风
    .facts =
        0-3 kt
        空气平稳, 海面如镜
wind-light = 微风
    .facts =
        5-10 kt
        小浪
wind-moderate = 和风
    .facts =
        12-18 kt, 阵风可达 25 kt
        白浪, 舰船轻微摇晃
wind-strong = 强风
    .facts =
        20-30 kt, 阵风可达 45 kt
        低空湍流, 海面汹涌
wind-gale = 大风
    .facts =
        32-45 kt, 阵风可达 65 kt
        强烈湍流, 巨浪, 航母甲板晃动
