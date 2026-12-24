## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }，{ $next }
radio-sentences = { $first }。{ $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } 塔台
atc-station-ground = { $base } 地面
atc-station-approach = { $base } 进近
atc-station-departure = { $base } 离场
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = 静风
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = 风向 { $from }，风速 { $knots } 节
atc-wind-gusting = 风向 { $from }，风速 { $knots } 节，阵风 { $gust } 节
atc-visibility-good = 能见度 10 公里以上
atc-visibility = 能见度 { $km } 公里
# $feet: cloud base.
atc-ceiling = 云底高 { $feet } 英尺
atc-sky-clear = 晴空无云
atc-field-ifr = 本场 IFR
atc-field-vfr = 本场 VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = 北面
atc-northeast = 东北面
atc-east = 东面
atc-southeast = 东南面
atc-south = 南面
atc-southwest = 西南面
atc-west = 西面
atc-northwest = 西北面

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = 任何电台，{ $callsign }，通话检查
atc-request-weather = { $station }，{ $callsign }，请求天气
atc-request-approach = { $station }，{ $callsign }，请求进近
atc-request-vectors = { $station }，{ $callsign }，请求雷达引导
atc-ready-taxi = { $station }，{ $callsign }，准备好滑行
atc-ready-pad = { $station }，{ $callsign }，停机坪准备好离场
atc-ready-runway = { $station }，{ $callsign }，准备好离场，跑道 { $runway }
atc-inbound = { $station }，{ $callsign }，{ $direction } { $miles } 海里，进场
atc-inbound-land = { $station }，{ $callsign }，{ $direction } { $miles } 海里，进场着陆
atc-straight-in = { $station }，{ $callsign }，{ $miles } 海里直线进近，起落架放下
atc-initial = { $station }，{ $callsign }，通过初始点，跑道 { $runway }
atc-base = { $callsign }，四边，起落架放下
atc-runway-in-sight = { $callsign }，看到跑道

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }，{ $wind }，{ $visibility }，{ $sky }，{ $rules }
atc-on-ground = { $callsign }，你还在地面，升空后再呼叫
atc-radar-contact = { $callsign }，雷达看到，继续
atc-vectors = { $callsign }，雷达看到，位置 { $base } { $direction } { $miles } 海里，飞航向 { $heading }，{ $report } 海里时报告
atc-taxi = { $callsign }，滑行到跑道 { $runway }，{ $wind }
atc-line-up = { $callsign }，跑道 { $runway }，进跑道等待，五边有飞机
atc-takeoff-pad = { $callsign }，{ $wind }，可以起飞
atc-takeoff = { $callsign }，{ $wind }，跑道 { $runway }，可以起飞
atc-frequency-change = { $callsign }，同意更换频率
atc-departed = { $callsign }，雷达看到，按飞行计划爬升，恢复自主领航
atc-closed-divert = { $callsign }，{ $base } 已关闭，备降 { $divert }，航向 { $heading }，{ $miles } 海里
atc-closed-no-divert = { $callsign }，{ $base } 已关闭，没有备降机场，自行决定着陆
atc-cleared-helipad = { $callsign }，可以在停机坪着陆
atc-expect-gca = { $callsign }，雷达看到，{ $direction } { $miles } 海里，预计跑道 { $runway } GCA 进近，飞航向 { $heading }
atc-descend = 下降到 2,000 英尺保持
atc-expect-overhead = { $callsign }，雷达看到，{ $direction } { $miles } 海里，预计跑道 { $runway } 通场进近，初始点报告
atc-service-terminated = { $callsign }，雷达服务终止
atc-break = { $callsign }，跑道 { $runway }，跑道号上空解散，四边报告起落架放下
atc-break-number-two = { $callsign }，跑道 { $runway }，第二个落地，跑道号上空解散，四边报告起落架放下
atc-go-around-gear = { $callsign }，复飞，复飞，起落架没有放下
atc-check-gear = { $callsign }，检查起落架放下
atc-missed-approach = { $callsign }，复飞，保持跑道航向，上升到 2,000 英尺保持
atc-re-enter = { $callsign }，重新加入初始点
atc-continue = { $callsign }，继续进近，跑道上有飞机
atc-cleared-land = { $callsign }，{ $wind }，跑道 { $runway }，可以落地
atc-go-around-traffic = { $callsign }，复飞，跑道上有飞机
atc-welcome = { $callsign }，欢迎回家
atc-welcome-taxi = { $callsign }，欢迎回家，滑行到停机位
atc-turn-right = { $callsign }，右转航向 { $heading }
atc-turn-left = { $callsign }，左转航向 { $heading }
atc-established = { $callsign }，航向道上，距接地点 { $miles } 海里，起落架应已放下，切入下滑道开始下降
atc-too-far = { $callsign }，偏离航道太远，上升到 2,000 英尺保持
atc-decision-height = { $callsign }，到达决断高度，看到跑道没有？
atc-too-low = { $callsign }，太低，立即爬升

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = 距接地点 { $miles } 海里
atc-on-course = 航向好
atc-slightly-right = 稍偏右，转航向 { $heading }
atc-right = 偏右，转航向 { $heading }
atc-slightly-left = 稍偏左，转航向 { $heading }
atc-left = 偏左，转航向 { $heading }
atc-on-glidepath = 下滑道好
atc-well-above = 远高于下滑道
atc-slightly-above = 稍高于下滑道
atc-slightly-below = 稍低于下滑道
atc-below = 低于下滑道，调整下降率
atc-check-wheels = 检查起落架放下
atc-continue-traffic = 继续进近，跑道上有飞机
atc-cleared-runway = { $wind }，可以在跑道 { $runway } 落地

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = 请求态势
awacs-request-bogey-dope = 请求最近敌机
awacs-request-support = 请求战斗机支援
awacs-request-base = 请求最近的友军机场
awacs-divert = { $callsign }，{ $station }，改派：{ $mission }，是否收到
awacs-wilco = { $station }，{ $callsign }，照办，正在改道

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = 机群方位 { $bearing }，{ $miles } 海里
awacs-low = 低空
awacs-angels = 高度 { $angels } 千英尺
awacs-hot = 迎头
awacs-flank = 斜向
awacs-beam = 正侧向
awacs-cold = 背离
awacs-hostile = 敌机
awacs-hostile-helicopters = 敌直升机
awacs-contacts = { $count } 个目标
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = 空域无敌情
awacs-single = 单一{ $group }
awacs-groups = { $count } 个机群
awacs-nearest = 最近{ $group }
awacs-next = 下一{ $group }
awacs-third = 第三{ $group }
awacs-bogey-dope = 请求最近敌机
awacs-clean = 无目标
awacs-field = 最近的友军机场 { $base }，方位 { $bearing }，{ $miles } 海里
awacs-deck = 最近的友军舰艇 { $base }，方位 { $bearing }，{ $miles } 海里
awacs-no-field = 否定，没有开放的友军机场
awacs-primary-destroyed = 效果良好，主要目标摧毁
awacs-secondary-destroyed = 效果良好，次要目标摧毁
awacs-splash = 收到，击落一架
awacs-splash-clean = 击落一架，空域无敌情

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count } 架 { $aircraft }
awacs-scrambling-from = 收到，{ $fighters }正从 { $base } 紧急起飞，距你 { $miles } 海里
awacs-scrambling = 收到，{ $fighters }正在紧急起飞
awacs-committing = 收到，{ $fighters }正向你靠拢，距离 { $miles } 海里
awacs-en-route = 增援已在路上
awacs-unable = 否定，没有可用的战斗机

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }，Paddles 看到你了，报告光球。
lso-ball = { $callsign }，看到光球，{ $fuel }。
lso-roger = 收到，光球。
lso-wave-off = 复飞，复飞。
lso-wave-off-gear = 复飞，复飞。起落架。
lso-wave-off-foul-deck = 复飞，复飞。甲板不净。
lso-power = 加油门。
lso-low = 低了。
lso-high = 高了。
lso-come-left = 向左修。
lso-right-lineup = 向右对中。
lso-fast = 快了。
lso-slow = 慢了。

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = 击落
notice-kill = 击毁
