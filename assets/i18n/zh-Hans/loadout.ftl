# 武器配置编辑器（src/loadout.rs）。武器名称是真实名称，不翻译。

loadout-none = 无
loadout-briefed = 简报配置
    .facts = 任务简报规定的外挂
loadout-own = 你自己的挂载: 用这架飞机执行同类任务时会再次使用。{ loadout-briefed } 恢复任务的挂载。
loadout-clear = 清空
    .facts = 所有挂点都清空
loadout-sync = 同步编队
    .facts = 本任务中仍在简报的其他成员将获得此飞机和此挂载
loadout-synced = 来自任务规划者 { $name } 的飞机和挂载
loadout-done = 完成
loadout-no-hardpoints = 没有挂点
loadout-no-stores = 这架飞机不携带外挂
loadout-fantasy = 真实飞机上没有
loadout-empty = 空
loadout-out-of-stock = 本次任务无库存
loadout-mirror = 两侧相同
    .facts = 同时装载 { $station }
loadout-stores = 外挂
loadout-stations = 挂点
loadout-click-drawing = 或点击示意图上的挂点
loadout-needs-equipment = 任务需要其摄像机或特殊设备

## 各武器的用途（武器类型 0 至 20）

# AIM-9M Sidewinder
weapon-role-0 = 空对空，红外制导，近程
# AIM-120A AMRAAM
weapon-role-1 = 空对空，雷达制导，中程
# AGM-88A HARM
weapon-role-2 = 反辐射导弹：打击雷达和 SAM 阵地
# Penguin 3 ASM
weapon-role-3 = 反舰导弹
# AGM-84A Harpoon
weapon-role-4 = 远程反舰导弹
# AGM-65 Maverick
weapon-role-5 = 电视制导导弹：打击车辆、掩体、建筑
# GBU-12 Paveway
weapon-role-6 = 激光制导炸弹：打击坚固目标
# Mk 20 Rockeye
weapon-role-7 = 集束炸弹：打击软目标和面目标
# Durandal
weapon-role-8 = 破坏跑道的炸弹
# Mk 82 LDGP
weapon-role-9 = 500 lb 自由落体炸弹
# Mk 82 Snakeye
weapon-role-10 = 500 lb 减速炸弹，用于低空投放
# Mk 20 Rockeye II
weapon-role-11 = 集束炸弹：打击装甲和面目标
# Mk 122 Fireye
weapon-role-12 = 燃烧弹
# CBU-72 FAE
weapon-role-13 = 燃料空气炸药：打击面目标
# Mk 35 incendiary
weapon-role-14 = 燃烧集束炸弹
# ISCB-1 mines
weapon-role-15 = 区域封锁地雷
# IR/optical camera
weapon-role-16 = 拍摄目标的侦察照片
# 1900 lb fuel tank
weapon-role-17 = 额外燃油，投放时转移
# Special cargo
weapon-role-18 = 任务所需的补给或货物
# 20 mm cannon
weapon-role-19 = 机炮（不是外挂）
# AGM-114 Hellfire
weapon-role-20 = 激光制导反装甲导弹：飞向瞄准吊舱所指之处

## 各武器的使用方式（射程为 HUD 上的 km，高度为 ft）

employment-0 = 射程：1-12 km，迎头时更远
employment-1 = 射程：1-38 km，迎头时更远
employment-2 =
    射程：9-50 km
    发射高度：5,000-20,000 ft
employment-3 =
    射程：6-14 km（经典制导：13-14 km）
    发射高度：100-500 ft
employment-4 =
    射程：6-41 km
    发射高度：2,000-5,000 ft
employment-5 =
    射程：5-10 km
    发射高度：2,000-5,000 ft
employment-6 =
    射程：1.5 km 至高度的 2.5 倍，LOCK 稳定（15,000 ft 时 14 km，25,000 ft 时 18 km）
    投放高度：15,000-25,000 ft
employment-8 =
    射程：距跑道前 0.9-1.3 km
    投放高度：200-500 ft
employment-9 =
    射程：距目标前 5-11 km
    投放高度：3,000-20,000 ft
employment-12 =
    射程：距目标前 0.9-2.2 km
    投放高度：100-500 ft
employment-16 = 射程：2-8 km 处拍摄（越近，对手越多），机头对准目标
employment-18 = 射程：在出现“Drop supplies now”时投放，距投放区 4 km 以内
employment-20 =
    射程：4-8 km
    发射高度：2,000-3,000 ft
employment-guided-cluster =
    射程：1.5 km 至高度的 2.5 倍，LOCK 稳定（3,000 ft 时 3.7 km，5,000 ft 时 6 km）
    投放高度：3,000-5,000 ft
employment-medium-retarded =
    射程：距目标前 1.1-1.6 km
    投放高度：300-1,000 ft
employment-low-retarded =
    射程：距目标前 0.9-1.3 km
    投放高度：200-500 ft

## 挂点

hardpoint-left-bay = 左弹舱
hardpoint-right-bay = 右弹舱
hardpoint-left-wing-bay = 左翼弹舱
hardpoint-right-wing-bay = 右翼弹舱
hardpoint-station-1-left-wingtip = 1 号挂点，左翼尖
hardpoint-station-2-left-outer-wing = 2 号挂点，左外翼
hardpoint-station-3-left-wing = 3 号挂点，左翼
hardpoint-station-4-left-inner-wing = 4 号挂点，左内翼
hardpoint-station-5-centreline = 5 号挂点，中线
hardpoint-station-6-right-inner-wing = 6 号挂点，右内翼
hardpoint-station-7-right-wing = 7 号挂点，右翼
hardpoint-station-8-right-outer-wing = 8 号挂点，右外翼
hardpoint-station-9-right-wingtip = 9 号挂点，右翼尖
hardpoint-station-1-left-wingtip-rail = 1 号挂点，左翼尖导轨
hardpoint-station-2-left-outer-pylon = 2 号挂点，左外侧挂架
hardpoint-station-3-left-inner-pylon = 3 号挂点，左内侧挂架
hardpoint-station-4-right-inner-pylon = 4 号挂点，右内侧挂架
hardpoint-station-5-right-outer-pylon = 5 号挂点，右外侧挂架
hardpoint-station-6-right-wingtip-rail = 6 号挂点，右翼尖导轨
hardpoint-tornado-left-wing-rail = 左翼，Sidewinder 导轨
hardpoint-tornado-left-wing-pylon = 左翼挂架
hardpoint-tornado-left-shoulder-forward = 左肩，前
hardpoint-tornado-left-shoulder-aft = 左肩，后
hardpoint-tornado-right-shoulder-aft = 右肩，后
hardpoint-tornado-right-shoulder-forward = 右肩，前
hardpoint-tornado-right-wing-pylon = 右翼挂架
hardpoint-tornado-right-wing-rail = 右翼，Sidewinder 导轨
hardpoint-a10-1-left-outer-wing = 1 号挂点，左外翼
hardpoint-a10-2-left-wing = 2 号挂点，左翼
hardpoint-a10-3-left-wing = 3 号挂点，左翼
hardpoint-a10-4-left-centre-wing = 4 号挂点，左中翼
hardpoint-a10-5-left-fuselage = 5 号挂点，左机身
hardpoint-a10-6-centreline = 6 号挂点，中线
hardpoint-a10-7-right-fuselage = 7 号挂点，右机身
hardpoint-a10-8-right-centre-wing = 8 号挂点，右中翼
hardpoint-a10-9-right-wing = 9 号挂点，右翼
hardpoint-a10-10-right-wing = 10 号挂点，右翼
hardpoint-a10-11-right-outer-wing = 11 号挂点，右外翼
hardpoint-av8b-1-left-rail = 1 号挂点，左侧 Sidewinder 导轨
hardpoint-av8b-3-left-middle-wing = 3 号挂点，左翼中段
hardpoint-av8b-4-left-inboard-wing = 4 号挂点，左翼内侧
hardpoint-av8b-6-right-inboard-wing = 6 号挂点，右翼内侧
hardpoint-av8b-7-right-middle-wing = 7 号挂点，右翼中段
hardpoint-av8b-9-right-rail = 9 号挂点，右侧 Sidewinder 导轨
hardpoint-f22-left-side-bay = 左侧弹舱（Sidewinder）
hardpoint-f22-left-main-bay = 主弹舱左半部
hardpoint-f22-right-main-bay = 主弹舱右半部
hardpoint-f22-right-side-bay = 右侧弹舱（Sidewinder）
hardpoint-f35c-4-left-outer-bay = 4 号挂点，左弹舱外侧
hardpoint-f35c-5-left-inner-bay = 5 号挂点，左弹舱内侧（AMRAAM）
hardpoint-f35c-7-right-inner-bay = 7 号挂点，右弹舱内侧（AMRAAM）
hardpoint-f35c-8-right-outer-bay = 8 号挂点，右弹舱外侧
hardpoint-fa18e-8-right-inner-wing = 8 号挂点，右内翼
hardpoint-fa18e-10-right-outer-wing = 10 号挂点，右外翼
hardpoint-fa18e-11-right-wingtip = 11 号挂点，右翼尖
hardpoint-a6-1-left-outer-wing = 1 号挂点，左外翼
hardpoint-a6-2-left-inner-wing = 2 号挂点，左内翼
hardpoint-a6-4-right-inner-wing = 4 号挂点，右内翼
hardpoint-a6-5-right-outer-wing = 5 号挂点，右外翼
hardpoint-f14-1a-left-shoulder = 1A 号挂点，左肩部导轨
hardpoint-f14-1b-left-glove = 1B 号挂点，左翼套挂架
hardpoint-f14-2-left-nacelle = 2 号挂点，左发动机舱
hardpoint-f14-3-left-front-tunnel = 3 号挂点，前隧道，左侧
hardpoint-f14-4-left-rear-tunnel = 4 号挂点，后隧道，左侧
hardpoint-f14-5-right-rear-tunnel = 5 号挂点，后隧道，右侧
hardpoint-f14-6-right-front-tunnel = 6 号挂点，前隧道，右侧
hardpoint-f14-7-right-nacelle = 7 号挂点，右发动机舱
hardpoint-f14-8b-right-glove = 8B 号挂点，右翼套挂架
hardpoint-f14-8a-right-shoulder = 8A 号挂点，右肩部导轨
hardpoint-f111-3a-left-rail = 3A 号挂点，左侧 Sidewinder 导轨
hardpoint-f111-3-left-outer-wing = 3 号挂点，左外翼
hardpoint-f111-4-left-inner-wing = 4 号挂点，左内翼
hardpoint-f111-5-right-inner-wing = 5 号挂点，右内翼
hardpoint-f111-6-right-outer-wing = 6 号挂点，右外翼
hardpoint-f111-6a-right-rail = 6A 号挂点，右侧 Sidewinder 导轨
hardpoint-f4-1-left-outboard = 1 号挂点，左外侧挂架
hardpoint-f4-2a-left-outer-rail = 2A 号挂点，左外侧 Sidewinder 导轨
hardpoint-f4-2-left-inboard = 2 号挂点，左内侧挂架
hardpoint-f4-2b-left-inner-rail = 2B 号挂点，左内侧 Sidewinder 导轨
hardpoint-f4-3-left-forward-well = 3 号挂点，左前 Sparrow 半埋挂点
hardpoint-f4-4-left-aft-well = 4 号挂点，左后 Sparrow 半埋挂点
hardpoint-f4-5-centreline = 5 号挂点，中线
hardpoint-f4-6-right-aft-well = 6 号挂点，右后 Sparrow 半埋挂点
hardpoint-f4-7-right-forward-well = 7 号挂点，右前 Sparrow 半埋挂点
hardpoint-f4-8b-right-inner-rail = 8B 号挂点，右内侧 Sidewinder 导轨
hardpoint-f4-8-right-inboard = 8 号挂点，右内侧挂架
hardpoint-f4-8a-right-outer-rail = 8A 号挂点，右外侧 Sidewinder 导轨
hardpoint-f4-9-right-outboard = 9 号挂点，右外侧挂架
hardpoint-f15e-2a-left-outer-rail = 2A 号挂点，左外侧导弹导轨
hardpoint-f15e-2-left-wing = 2 号挂点，左机翼挂架
hardpoint-f15e-2b-left-inner-rail = 2B 号挂点，左内侧导弹导轨
hardpoint-f15e-lcft-outer = 左保形油箱，外排
hardpoint-f15e-lcft-inner = 左保形油箱，内排
hardpoint-f15e-3c-left-forward-cft = 3C 号挂点，左保形油箱，前导弹位
hardpoint-f15e-4c-left-aft-cft = 4C 号挂点，左保形油箱，后导弹位
hardpoint-f15e-7c-right-aft-cft = 7C 号挂点，右保形油箱，后导弹位
hardpoint-f15e-6c-right-forward-cft = 6C 号挂点，右保形油箱，前导弹位
hardpoint-f15e-rcft-inner = 右保形油箱，内排
hardpoint-f15e-rcft-outer = 右保形油箱，外排
hardpoint-f15e-8b-right-inner-rail = 8B 号挂点，右内侧导弹导轨
hardpoint-f15e-8-right-wing = 8 号挂点，右机翼挂架
hardpoint-f15e-8a-right-outer-rail = 8A 号挂点，右外侧导弹导轨
hardpoint-c5-hold = 货舱 (空投货盘)
hardpoint-ch47-cabin = 机舱（伞兵）
weapon-role-21 = 空对空，红外制导，射程很短
employment-21 = 射程：1-6 km，正面更远
loadout-none-in-stock = （无库存）
loadout-empties = 装载时清空站位 { $stations }
loadout-empties-two = 装载时清空站位 { $first } 和 { $second }
hardpoint-oh58-left-pylon = 左侧武器挂架
hardpoint-oh58-right-pylon = 右侧武器挂架
hardpoint-mh60r-left-outer = 左外侧挂点（地狱火发射架）
hardpoint-mh60r-left-inner = 左内侧挂点
hardpoint-mh60r-right-inner = 右内侧挂点
hardpoint-typhoon-5-left-front-fuselage = 5 号挂点，左机身前部
hardpoint-typhoon-6-left-rear-fuselage = 6 号挂点，左机身后部
hardpoint-typhoon-7-centreline = 7 号挂点，中线
hardpoint-typhoon-8-right-rear-fuselage = 8 号挂点，右机身后部
hardpoint-typhoon-9-right-front-fuselage = 9 号挂点，右机身前部
hardpoint-typhoon-10-right-inner-wing = 10 号挂点，右内翼
hardpoint-typhoon-11-right-wing = 11 号挂点，右翼
hardpoint-typhoon-12-right-wing = 12 号挂点，右翼
hardpoint-typhoon-13-right-outer-wing = 13 号挂点，右外翼
weapon-role-22 = 机枪吊舱：像机炮一样沿机头方向射击
employment-22 = 射程：最远 1.5 km，每个吊舱 500 发
weapon-role-23 = 传感器引信武器：四十枚“飞碟”向下方车辆射击
employment-23 =
    制导至投放时用瞄准吊舱标定的点
    投放：高于 SMS 页面设定的开舱高度 (500-3,000 ft)
weapon-role-24 = 轻型鱼雷：伞降入水，在水下搜索并自导攻击潜艇
employment-24 =
    在传感器操作员的 WPN 页面设定：航向、启动延时、搜索模式
    投放：水面上空，300 ft 和 100 kt 以下
weapon-role-25 = 防区外对地攻击导弹：巡航至目标，然后由飞行员根据导引头画面操纵
employment-25 =
    在 SLAM 页面设定：巡航高度、导引头开启距离、主要或次要目标
    射程：最远 250 公里，可同时有四枚在飞
weapon-role-26 = 滑翔炸弹：滑翔至指定点，射程随投放高度和速度增加
employment-26 =
    瞄准吊舱点或地面锁定，否则瞄准主要目标
    射程：低空约 20 公里，高空最远 130 公里；可被防空火力击落
weapon-role-27 = 空射诱饵：以飞机的信号特征飞入防空区，吸引其导弹
employment-27 =
    飞至指定点，然后直飞最多 10 分钟
    对目标无害
weapon-role-28 = 伞兵：在其将夺取的地点上空空投的一个分队
employment-28 =
    从 C-5 的舱门（两个分队）或 CH-47 的尾舱门（一个分队）在空降区上空跳出
    离地 500 至 1500 英尺、低于 150 节时跳伞；分队大部分须落在空降区内
weapon-role-29 = 战术干扰吊舱：把被干扰的雷达压缩到其烧穿距离
employment-29 =
    在 JAM 页面设置：每个吊舱一部雷达或一个扇区，开或关
    干扰会让你在更远处被发现
weapon-role-30 = 机场攻击布撒器：用降落伞将跑道破坏子弹和反装甲地雷布撒成一条 500 米长的地带
employment-30 =
    留在挂架上布撒两秒钟；在目标上空低空平飞
    离地不超过 1000 ft；三个弹坑即可封闭一条跑道，地雷等待车辆
weapon-role-31 = 吊舱装无制导70 mm火箭弹:成对或连射打击车辆和暴露的人员
employment-31 =
    用火箭弹瞄准环(CCIP)瞄准:显示现在发射的火箭弹落点
    按下发射一对,按住连射;最好在4 km内浅俯冲发射
weapon-role-32 = 激光制导70 mm火箭弹:每发都飞向瞄准吊舱的激光光斑
employment-32 =
    将瞄准吊舱对准目标,沿机头方向发射;火箭弹会转向光斑
    最远6 km;保持吊舱对准目标直到命中
weapon-role-33 = 1000 lb 自由落体炸弹
weapon-role-34 = 2000 lb 自由落体炸弹
weapon-role-35 = 反辐射导弹：打击雷达和 SAM 阵地，近程
employment-35 =
    射程：9-20 km
    发射高度：3,000-10,000 ft
weapon-role-36 = 吊舱装无制导127 mm火箭弹:成对或连射打击车辆和暴露的人员
employment-36 =
    用火箭弹瞄准环(CCIP)瞄准:显示现在发射的火箭弹落点
    按下发射一对,按住连射;最好在6 km内浅俯冲发射
weapon-role-37 = 由响尾蛇改成的反辐射导弹：打击雷达和 SAM 阵地，可由直升机或低空发射
employment-37 =
    射程：1-10 km
    低于 1,000 ft 发射时先跃升，再从上方俯冲攻击雷达
# AIM-54C Phoenix
weapon-role-38 = 空对空，雷达制导，远程：同时最多六个目标
employment-38 =
    射程：2-76 km，迎头时更远
    雷达沿航迹制导；10 海里起使用自身导引头（PH ACT：离轨即主动）
# AIM-7M Sparrow
weapon-role-39 = 空对空，半主动雷达制导，中程
employment-39 =
    射程：1-31 km，迎头时更远
    保持雷达单目标跟踪直到命中
# AIM-174B
weapon-role-40 = 空对空，雷达制导，远程
employment-40 = 射程：3-112 km，迎头时更远
# ALARM
weapon-role-41 = 带待机模式的反辐射导弹：打击雷达和 SAM 阵地
employment-41 =
    射程：对锁定的雷达 9-32 km
    否则爬升到该点上空，挂在降落伞下 30 秒，俯冲攻击下方开机的雷达
# MICA IR
weapon-role-42 = 空对空，红外制导，中程
employment-42 = 射程：1-22 km，迎头时更远
# MICA EM
weapon-role-43 = 空对空，雷达制导，中程
employment-43 = 射程：1-36 km，迎头时更远
# AASM Hammer
weapon-role-44 = 滑翔炸弹：滑翔至指定点，射程随投放高度和速度增加
employment-44 =
    瞄准吊舱点或地面锁定，否则瞄准主要目标
    射程：低空约 14 公里，高空最远 55 公里；可被防空火力击落
# Meteor
weapon-role-45 = 空对空，雷达制导，远程
employment-45 = 射程：1-72 km，迎头时更远
# ASRAAM
weapon-role-46 = 空对空，红外制导，近程
employment-46 = 射程：1-27 km，迎头时更远
loadout-wingmen = 僚机
    .facts = 1 至 3 架同型号、同挂载的AI僚机与你错开起飞(或在你升空后加入),并以V字编队飞行;用无线电菜单({ KEY("RadioMenu") })下达命令

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = 收集 DLIR 跟踪目标的情报
employment-sigint =
    选择 SIGINT POD；Enter 开启或关闭收集。
    打开弹舱，在收集距离内保持侦察目标锁定于 DLIR。
    遮蔽、记忆、跟踪丢失、天气和关闭的舱门会暂停收集；每个目标的进度都会保留。
    所需距离和时间取决于难度；进度显示在中央 MFD 上。
