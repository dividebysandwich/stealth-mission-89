## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } 타워
atc-station-ground = { $base } 지상 관제
atc-station-approach = { $base } 접근 관제
atc-station-departure = { $base } 출발 관제
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = 무풍
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = 바람 { $from }도 { $knots }노트
atc-wind-gusting = 바람 { $from }도 { $knots }노트, 돌풍 { $gust }노트
atc-visibility-good = 시정 10킬로미터 이상
atc-visibility = 시정 { $km }킬로미터
# $feet: cloud base.
atc-ceiling = 운고 { $feet }피트
atc-sky-clear = 구름 없음
atc-field-ifr = 비행장 IFR
atc-field-vfr = 비행장 VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = 북쪽
atc-northeast = 북동쪽
atc-east = 동쪽
atc-southeast = 남동쪽
atc-south = 남쪽
atc-southwest = 남서쪽
atc-west = 서쪽
atc-northwest = 북서쪽

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = 모든 관제소, { $callsign }, 무선 점검
atc-request-weather = { $station }, { $callsign }, 기상 정보 요청
atc-request-approach = { $station }, { $callsign }, 접근 요청
atc-request-vectors = { $station }, { $callsign }, 레이더 유도 요청
atc-ready-taxi = { $station }, { $callsign }, 지상 활주 준비 완료
atc-ready-pad = { $station }, { $callsign }, 패드에서 출발 준비 완료
atc-ready-runway = { $station }, { $callsign }, 출발 준비 완료, 활주로 { $runway }
atc-inbound = { $station }, { $callsign }, { $direction } { $miles }마일, 귀환 중
atc-inbound-land = { $station }, { $callsign }, { $direction } { $miles }마일, 착륙하러 접근 중
atc-straight-in = { $station }, { $callsign }, { $miles }마일 직선 접근, 기어 다운
atc-initial = { $station }, { $callsign }, 이니셜, 활주로 { $runway }
atc-base = { $callsign }, 베이스, 기어 다운
atc-runway-in-sight = { $callsign }, 활주로 육안 확인

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, 아직 지상입니다, 이륙 후 다시 호출하십시오
atc-radar-contact = { $callsign }, 레이더 접촉, 계속하십시오
atc-vectors = { $callsign }, 레이더 접촉, { $base } { $direction } { $miles }마일, 헤딩 { $heading } 비행, { $report }마일에서 보고하십시오
atc-taxi = { $callsign }, 활주로 { $runway }까지 지상 활주하십시오, { $wind }
atc-line-up = { $callsign }, 활주로 { $runway }, 진입 후 대기, 최종 접근 중인 항공기 있음
atc-takeoff-pad = { $callsign }, { $wind }, 이륙을 허가합니다
atc-takeoff = { $callsign }, { $wind }, 활주로 { $runway }, 이륙을 허가합니다
atc-frequency-change = { $callsign }, 주파수 변경을 승인합니다
atc-departed = { $callsign }, 레이더 접촉, 비행 계획대로 상승, 자체 항법을 재개하십시오
atc-closed-divert = { $callsign }, { $base } 폐쇄, 대체 비행장 { $divert }, 헤딩 { $heading }, { $miles }마일
atc-closed-no-divert = { $callsign }, { $base } 폐쇄, 대체 비행장 없음, 착륙은 조종사 판단에 맡깁니다
atc-cleared-helipad = { $callsign }, 헬기장 착륙을 허가합니다
atc-expect-gca = { $callsign }, 레이더 접촉, { $direction } { $miles }마일, 활주로 { $runway } GCA 예정, 헤딩 { $heading } 비행하십시오
atc-descend = 2,000피트까지 강하 후 유지하십시오
atc-expect-overhead = { $callsign }, 레이더 접촉, { $direction } { $miles }마일, 활주로 { $runway } 오버헤드 접근 예정, 이니셜에서 보고하십시오
atc-service-terminated = { $callsign }, 레이더 서비스를 종료합니다
atc-break = { $callsign }, 활주로 { $runway }, 활주로 번호 상공에서 브레이크, 베이스에서 기어 다운 보고하십시오
atc-break-number-two = { $callsign }, 활주로 { $runway }, 착륙 순서 2번, 활주로 번호 상공에서 브레이크, 베이스에서 기어 다운 보고하십시오
atc-go-around-gear = { $callsign }, 복행, 복행, 기어가 올라가 있습니다
atc-check-gear = { $callsign }, 기어 다운을 확인하십시오
atc-missed-approach = { $callsign }, 실패 접근, 활주로 방향 유지, 2,000피트까지 상승 후 유지하십시오
atc-re-enter = { $callsign }, 이니셜로 재진입하십시오
atc-continue = { $callsign }, 계속 접근, 활주로에 항공기 있음
atc-cleared-land = { $callsign }, { $wind }, 활주로 { $runway }, 착륙을 허가합니다
atc-go-around-traffic = { $callsign }, 복행, 활주로에 항공기 있음
atc-welcome = { $callsign }, 귀환을 환영합니다
atc-welcome-taxi = { $callsign }, 귀환을 환영합니다, 주기장으로 지상 활주하십시오
atc-turn-right = { $callsign }, 우선회, 헤딩 { $heading }
atc-turn-left = { $callsign }, 좌선회, 헤딩 { $heading }
atc-established = { $callsign }, 코스 정상, 접지점까지 { $miles }마일, 기어는 내려져 있어야 합니다, 활공각에서 강하를 시작하십시오
atc-too-far = { $callsign }, 코스를 너무 벗어났습니다, 2,000피트까지 상승 후 유지하십시오
atc-decision-height = { $callsign }, 결심 고도, 활주로가 보입니까?
atc-too-low = { $callsign }, 너무 낮습니다, 즉시 상승하십시오

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = 접지점까지 { $miles }마일
atc-on-course = 코스 정상
atc-slightly-right = 코스 약간 우측, 헤딩 { $heading } 선회
atc-right = 코스 우측, 헤딩 { $heading } 선회
atc-slightly-left = 코스 약간 좌측, 헤딩 { $heading } 선회
atc-left = 코스 좌측, 헤딩 { $heading } 선회
atc-on-glidepath = 활공각 정상
atc-well-above = 활공각보다 훨씬 높음
atc-slightly-above = 활공각보다 약간 높음
atc-slightly-below = 활공각보다 약간 낮음
atc-below = 활공각보다 낮음, 강하율을 조절하십시오
atc-check-wheels = 기어 다운을 확인하십시오
atc-continue-traffic = 계속 접근, 활주로에 항공기 있음
atc-cleared-runway = { $wind }, 활주로 { $runway } 착륙을 허가합니다

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = 상황 요청
awacs-request-bogey-dope = 보기 도프
awacs-request-support = 전투기 지원 요청
awacs-request-base = 가장 가까운 아군 비행장 요청
awacs-divert = { $callsign }, { $station }, 임무 전환: { $mission }, 수신 확인 바람
awacs-wilco = { $station }, { $callsign }, 윌코, 전환한다

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = 그룹, 방위 { $bearing }, { $miles }마일
awacs-low = 저고도
awacs-angels = 엔젤 { $angels }
awacs-hot = 핫
awacs-flank = 플랭크
awacs-beam = 빔
awacs-cold = 콜드
awacs-hostile = 적기
awacs-hostile-helicopters = 적 헬기
awacs-contacts = { $count }기
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = 픽처 클린
awacs-single = 단일 { $group }
awacs-groups = 그룹 { $count }개
awacs-nearest = 가장 가까운 { $group }
awacs-next = 다음 { $group }
awacs-third = 세 번째 { $group }
awacs-bogey-dope = 보기 도프
awacs-clean = 클린
awacs-field = 가장 가까운 아군 비행장 { $base }, 방위 { $bearing }, { $miles }마일
awacs-deck = 가장 가까운 아군 함정 { $base }, 방위 { $bearing }, { $miles }마일
awacs-no-field = 불가, 사용 가능한 아군 비행장 없음
awacs-primary-destroyed = 효과 양호, 주 목표 파괴
awacs-secondary-destroyed = 효과 양호, 부 목표 파괴
awacs-splash = 알았다, 스플래시 원
awacs-splash-clean = 스플래시 원, 픽처 클린

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $aircraft } { $count }기
awacs-scrambling-from = 알았다, { $fighters }가 { $base }에서 긴급 발진 중, 귀기로부터 { $miles }마일
awacs-scrambling = 알았다, { $fighters }가 긴급 발진 중
awacs-committing = 알았다, { $fighters }가 그쪽으로 향한다, 거리 { $miles }마일
awacs-en-route = 지원 전력이 이미 가고 있다
awacs-unable = 불가, 가용 전투기 없음

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles 접촉, 볼 콜 하라.
lso-ball = { $callsign }, 볼, { $fuel }.
lso-roger = 로저 볼.
lso-wave-off = 웨이브 오프, 웨이브 오프.
lso-wave-off-gear = 웨이브 오프, 웨이브 오프. 기어.
lso-wave-off-foul-deck = 웨이브 오프, 웨이브 오프. 파울 덱.
lso-power = 파워.
lso-low = 낮다.
lso-high = 높다.
lso-come-left = 좌로.
lso-right-lineup = 라인업, 우로.
lso-fast = 빠르다.
lso-slow = 느리다.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = 격추
notice-kill = 격파
