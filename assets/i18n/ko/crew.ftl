## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = 승무원
crew-name-pilot = 조종사
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = 사수

## The menu's lines: what the player says

radio-crew-route = 경로...
radio-crew-altitude = 고도...
radio-crew-pattern = 공격 패턴...
radio-crew-next-waypoint = 다음 웨이포인트
radio-crew-prev-waypoint = 이전 웨이포인트
radio-crew-direct-primary = 주 목표로 직행
radio-crew-direct-secondary = 부 목표로 직행
radio-crew-home = 기지로 복귀하라
radio-crew-orbit = 여기서 선회 대기
radio-crew-noe = NOE로 강하
radio-crew-low = 저고도로
radio-crew-medium = 중고도로
radio-crew-high = 고고도로
radio-crew-level = 수평 폭격
radio-crew-dive = 강하 폭격
radio-crew-popup = 팝업 공격
radio-crew-laydown = 레이다운 공격
radio-crew-loft = 로프트 공격
radio-crew-abort = 공격 중지
radio-crew-attack-primary = 주 목표 공격
radio-crew-attack-secondary = 부 목표 공격
radio-crew-engage-air = 가장 가까운 공중 위협과 교전
radio-crew-engage-ground = 가장 가까운 지상 위협과 교전
radio-crew-hold-fire = 사격 중지
radio-crew-resume = 재개

## The AI pilot's answers and calls

crew-ack-waypoint = 알았다, 웨이포인트 { $waypoint }(으)로 향한다
crew-ack-direct-primary = 알았다, 주 목표로 직행
crew-ack-direct-secondary = 알았다, 부 목표로 직행
crew-ack-home = 알았다, 복귀한다
crew-ack-orbit = 알았다, 여기서 선회 대기
crew-ack-noe = 알았다, 초저공으로 강하
crew-ack-low = 알았다, 저고도로
crew-ack-medium = 알았다, 중고도로 상승
crew-ack-high = 알았다, 고고도로
crew-ack-level = 알았다, 수평 폭격
crew-ack-dive = 알았다, 강하 폭격으로 간다
crew-ack-popup = 알았다, 팝업 공격
crew-ack-laydown = 알았다, 저공 레이다운
crew-ack-loft = 알았다, 로프트로 투하한다
crew-ack-abort = 알았다, 표적 이탈, 경로로 복귀
crew-ack-resume = 알았다, 재개한다
crew-unable-no-point = 불가, 경로에 그런 지점 없음
crew-unable-no-attack = 진행 중인 공격 없음
crew-say-reached = 웨이포인트 { $waypoint }, 경로 계속 진행
crew-say-taking-off = 이륙한다
crew-say-landing = 착륙 접근 중
crew-say-run-in = 표적으로 진입 중
crew-say-bombs-away = 폭탄 투하
crew-say-shrike-away = Shrike 발사
crew-say-again = 투하 실패, 재진입한다
crew-say-off-target = 표적 이탈, 경로로 복귀
crew-say-target-destroyed = 표적 파괴, 경로로 복귀
crew-say-engaging = 밴딧과 교전
crew-say-fox-one = 폭스 원
crew-say-fox-two = 폭스 투
crew-say-fox-three = 폭스 쓰리
crew-say-break-left = 미사일, 좌로 브레이크
crew-say-break-right = 미사일, 우로 브레이크
crew-say-rolling-in = 롤인
crew-say-popping-up = 팝업
crew-say-pulling-up = 기수 올린다

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = 알았다, 주 목표 작업 중
crew-ack-attack-secondary = 알았다, 부 목표 작업 중
crew-ack-engage-air = 알았다, 밴딧 { $clock }시 방향, { $miles }마일
crew-ack-engage-ground = 알았다, 위협 { $clock }시 방향, { $miles }마일
crew-ack-hold-fire = 사격 중지
crew-unable-primary-done = 주 목표는 이미 끝났다
crew-unable-secondary-done = 부 목표는 이미 끝났다
crew-unable-no-bandit = 스코프에 밴딧 없음
crew-unable-no-threat = 지상 위협 안 보임
crew-say-designated = 표적 지정, { $clock }시 방향, { $miles }마일
crew-say-locked = 락온, { $clock }시 방향, { $miles }마일
crew-say-primary-destroyed = 주 목표 파괴
crew-say-secondary-destroyed = 부 목표 파괴
crew-say-splash = 스플래시 원
crew-say-threat-destroyed = 표적 파괴
crew-say-good-kill = 격추 확인
crew-say-good-hits = 명중 양호
wing-say-splash = 스플래시 원, 나이스 샷, 리드
wing-say-good-hits = 명중 양호, 리드
crew-say-resuming = 재개한다
crew-say-rifle = 라이플
crew-say-guns = 건즈
crew-say-winchester = 윈체스터
crew-say-no-gimbal = 짐벌 한계 밖, 좌로 선회하라
crew-say-bandit = 밴딧, { $clock }시 방향, { $miles }마일
crew-say-spike = 스파이크, { $label }, { $clock }시 방향
crew-say-launch = 미사일 발사, { $clock }시 방향
crew-say-contact = 접촉, { $clock }시 방향, { $miles }마일, IFF 질문 중
crew-say-friendly = IFF 아군, 공격 중지
