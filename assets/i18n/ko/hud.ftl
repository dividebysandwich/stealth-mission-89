# HUD와 비행 중 2D 오버레이에 표시되는 게임 메시지 (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD는 이 메시지를 영어로 표시한다. 항전 장비 용어
# (CCIP, THR, KM, MAX...)는 영어로 유지한다.

hud-no-ejection-seat = 사출좌석 없음
hud-catapult-power = 발함을 위해 최대 출력
hud-catapult-wait = 캐터펄트 대기 중
hud-waypoint-reached = 웨이포인트 { $waypoint } 도달
hud-crew-landing = 조종사: 착륙 접근
hud-crew-takeoff = 조종사: 이륙
hud-select-camera = 카메라 선택
hud-open-bay = 무장창 열기
hud-camera-page = { $page } 페이지
hud-target-in-view-shoot = 표적 확인 - 촬영
hud-target-in-view = 표적 확인
hud-aim-at-target = 표적 조준
hud-photo = 사진 { $state }
hud-rearmed = 재무장 및 재급유 완료
hud-jett-select = 투하할 스테이션을 선택하십시오
hud-jettisoned = 스테이션 { $station } 투하됨
hud-jett-off = 선택 투하 끔
hud-jett-station = 투하: 스테이션 { $station } { $store }
hud-iff = IFF 질의
hud-observing = 관전 중 - 메뉴에서 임무를 종료하십시오
hud-landed-rearm = 착륙 완료 - 재무장하거나 출격을 종료하십시오
hud-divert-accept = 임무 전환: { $title } - { $key }로 수락
hud-objective-achieved = 목표 달성

## 임무 종료 오버레이

end-accomplished = 달성
end-not-accomplished = 미달성
end-primary = 주 목표: { $result }
end-secondary = 부 목표: { $result }
end-kills = 격추: 항공기 { $air }대, 지상 표적 { $ground }개
end-time = 임무 시간: { $time }
end-damage = 피해: 피격 { $hits }회
end-training = 훈련 임무

## 격추된 조종사 패널

csar-flare = 신호 플레어
csar-faster = 빠르게
csar-normal = 정상 속도
csar-skip = 구조 건너뛰기
csar-parachute = 낙하산 전개
csar-on-ground = 지상
csar-down = 적지에 추락
csar-pickup = 구조   UH-60 상공 - 탑승 중
csar-inbound = 구조   UH-60 { $km } KM { $direction } - 접근 중
csar-fire-flare = 구조   UH-60 { $km } KM { $direction } - 가까워지면 플레어 발사
csar-enemy = 적   Hind { $count }기, 최근접 { $km } KM
csar-flares = 플레어   { $count }      지상 체류 { $time }

## 패널의 협동 알림 (src/player_notices.rs), 방공 콘솔의 안내

notice-joined = { $pilot }: 참가
notice-left = { $pilot }: 퇴장
notice-lost-connection = { $pilot }: 연결 끊김
st-select-track = 먼저 트랙을 선택하십시오
hud-auto-hover = 자동 정지 비행
hud-auto-start-on = 자동 시동
hud-auto-start-off = 자동 시동 끔
hud-auto-start-done = 엔진 작동 중
hud-hover-too-fast = 정지 비행하기엔 너무 빠릅니다 ({ $knots } KT 초과)
csar-abort = 중단
radio-wing-title = 윙맨
radio-wing-engage = 내 표적 공격
radio-wing-sams = SAM 공격
radio-wing-cover = 엄호하라
radio-wing-rejoin = 편대 복귀
radio-wing-rtb = 기지 귀환
radio-wing-trail = 트레일 대형
radio-wing-spread = 스프레드 대형
radio-wing-ground = 지상 표적 공격
radio-wing-air = 공중 표적 공격
radio-wing-type = 같은 종류 표적 공격
radio-wing-callsign = 2번기
radio-menu-title = 무선
radio-station-wingman = 윙맨
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = 상황 요청
radio-awacs-bogey-dope = 가장 가까운 적기
radio-awacs-reinforce = 증원 요청
radio-awacs-nearest-base = 가장 가까운 아군 기지
radio-atc-title = ATC
radio-atc-approach = 접근 요청
radio-atc-weather = 기상 요청
radio-station-ground = 지상 요원
radio-ground-power = 지상 전원 연결
radio-ground-air = 시동 공기 연결
radio-ground-disconnect = 분리
hud-ground-power = 지상: 전원 연결
hud-ground-air = 지상: 공기 연결
hud-ground-disconnected = 지상: 분리됨
radio-panel-hint = 터치 + 트리거, 또는 스틱: 위/아래, 오른쪽 = 호출, 왼쪽 = 뒤로
