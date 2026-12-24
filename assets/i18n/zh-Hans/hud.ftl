# 游戏在 HUD 和飞行 2D 叠加层上的消息（src/hud、src/combat.rs、src/csar_view.rs、src/campaign）。
# HUD 以无重音大写绘制；航电自带的词（CCIP、THR、KM、MAX...）保持英文。

hud-no-ejection-seat = 无弹射座椅
hud-catapult-power = 全推力准备弹射
hud-catapult-wait = 等待弹射器
hud-waypoint-reached = 已到达航路点 { $waypoint }
hud-crew-landing = 飞行员：进近着陆
hud-crew-takeoff = 飞行员：起飞
hud-select-camera = 选择摄像机
hud-open-bay = 打开弹舱
hud-camera-page = { $page } 页
hud-target-in-view-shoot = 目标在视野内 - 射击
hud-target-in-view = 目标在视野内
hud-aim-at-target = 瞄准目标
hud-photo = 拍照 { $state }
hud-rearmed = 已重新挂弹并加油
hud-jett-select = 选择要抛弃的挂点
hud-jettisoned = 挂点 { $station } 已抛弃
hud-jett-off = 选择性抛弃 关
hud-jett-station = 抛弃：挂点 { $station } { $store }
hud-iff = 敌我识别询问
hud-observing = 观察中 - 从菜单结束任务
hud-landed-rearm = 已着陆 - 重新挂弹或结束出击
hud-divert-accept = 改派：{ $title } - 按 { $key } 接受
hud-objective-achieved = 目标已达成

## 任务结束叠加层

end-accomplished = 已完成
end-not-accomplished = 未完成
end-primary = 主要目标：{ $result }
end-secondary = 次要目标：{ $result }
end-kills = 击毁：飞机 { $air } 架，地面目标 { $ground } 个
end-time = 任务时间 { $time }
end-damage = 受损：被击中 { $hits } 次
end-training = 训练任务

## 被击落飞行员的面板

csar-flare = 信号弹
csar-faster = 加速
csar-normal = 正常时间
csar-skip = 跳过营救
csar-parachute = 降落伞已展开
csar-on-ground = 已着地
csar-down = 坠落在敌方领土
csar-pickup = 救援   UH-60 在头顶 - 接应
csar-inbound = 救援   UH-60 { $km } KM { $direction } - 正在赶来
csar-fire-flare = 救援   UH-60 { $km } KM { $direction } - 接近时发射信号弹
csar-enemy = 敌军    { $count } 架 HIND，最近 { $km } KM
csar-flares = 信号弹   { $count }      着地 { $time }

## 面板上的合作模式通知（src/player_notices.rs），防空控制台的提示

notice-joined = { $pilot } 已加入
notice-left = { $pilot } 已离开
notice-lost-connection = { $pilot } 已断开连接
st-select-track = 请先选择一个航迹
hud-auto-hover = 自动悬停
hud-auto-start-on = 自动启动
hud-auto-start-off = 自动启动关
hud-auto-start-done = 发动机运转
hud-hover-too-fast = 速度太快，无法悬停（超过 { $knots } KT）
csar-abort = 中止
radio-wing-title = 僚机
radio-wing-engage = 攻击我的目标
radio-wing-sams = 攻击防空导弹
radio-wing-cover = 掩护我
radio-wing-rejoin = 归队
radio-wing-rtb = 返回基地
radio-wing-trail = 纵队
radio-wing-spread = 横队
radio-wing-ground = 攻击地面目标
radio-wing-air = 攻击空中目标
radio-wing-type = 攻击同类目标
radio-wing-callsign = 二号机
radio-menu-title = 无线电
radio-station-wingman = 僚机
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = 请求态势
radio-awacs-bogey-dope = 最近的敌机
radio-awacs-reinforce = 请求增援
radio-awacs-nearest-base = 最近的友军基地
radio-atc-title = ATC
radio-atc-approach = 请求进近
radio-atc-weather = 请求天气
radio-station-ground = 地勤
radio-ground-power = 接通地面电源
radio-ground-air = 接通起动气源
radio-ground-disconnect = 断开
hud-ground-power = 地勤：电源已接通
hud-ground-air = 地勤：气源已接通
hud-ground-disconnected = 地勤：已断开
radio-panel-hint = 触摸 + 扳机，或摇杆：上/下，右 = 呼叫，左 = 返回
