# 사용자 임무: 메인 메뉴의 사용자 임무, 내 임무 목록과 임무 편집기
# (src/custom_mission/), 사용자 임무의 브리핑
# (crates/stealth-mission/src/custom.rs).

## 메인 메뉴

menu-custom-mission = 사용자 임무
    .facts =
        임무 편집기에서 직접 만드는 임무
        유닛을 배치하고 경로를 정하고 목표를 고른다
        파일로 저장, 내보내기, 가져오기

## 목록

cust-list-note = 내 임무
cust-none = 아직 사용자 임무가 없습니다. 새로 만들기를 눌러 만드십시오.
cust-unnamed = (이름 없음)
cust-row = { $theater } · { $date } { $time } · 유닛 { $units }개
cust-row-issues = 비행 전에 고칠 점 { $count }개
cust-unreadable = 읽을 수 없음: { $error }
cust-new = 새로 만들기
    .facts =
        편집기에서 새 임무를 만든다
cust-edit = 편집
    .facts =
        편집기에서 임무를 연다
cust-copy = 복사
    .facts =
        임무 사본을 새 이름으로 저장
cust-delete = 삭제
    .facts =
        임무를 삭제 (먼저 확인)
cust-delete-confirm = 정말 삭제
cust-export = 내보내기
    .facts =
        공유용 JSON 파일로 임무를 저장
cust-import = 가져오기
    .facts =
        JSON 파일에서 임무를 읽는다
        데스크톱: 내보내기 폴더에서, 또는 창에 파일을 끌어다 놓기
cust-fly = 비행
    .facts =
        임무를 비행한다
    .issues = 먼저 편집기가 표시한 문제를 고치십시오
cust-exported = { $path }(으)로 내보냈습니다
cust-downloaded = 내보냄: 브라우저가 파일을 저장합니다
cust-copied = 클립보드에 복사했습니다
cust-import-none = { $path }에 가져올 JSON 파일이 없습니다
cust-import-pick = 가져올 파일 선택:
cust-paste = 임무 JSON 붙여넣기:
cust-imported = "{ $name }" 가져옴
cust-import-failed = 가져올 수 없음: { $error }

## 편집기

cust-editor = 임무 편집기
cust-unsaved = 저장 안 됨
cust-name = 이름
    .hint = 임무 이름
cust-save = 저장
    .facts =
        임무를 내 임무에 저장
    .unnamed = 먼저 임무 이름을 정하십시오
cust-saved = 저장됨
cust-leave-unsaved = 저장하지 않은 변경 사항이 있습니다.
cust-leave = 저장하지 않고 나가기
cust-theater-clears = 전역이나 시대를 바꾸면 유닛, 비행장 소속, 목표가 사라집니다.
cust-change-theater = 변경
cust-page-mission = 임무
cust-page-units = 유닛
cust-date = 날짜
cust-year = 년
cust-month = 월
cust-day = 일
cust-defences = 전역 방공
    .switch = 전역 방공
    .facts =
        전역 고유의 SAM 기지와 적 거점 주변의 대공포
        각 기지는 가장 가까운 비행장과 같은 편
cust-briefing = 브리핑
    .hint = 비행 전에 파일럿이 듣는 내용
cust-help-mission = 여기서 전역, 날짜, 날씨를 정한 뒤 유닛 페이지에서 유닛을 배치하십시오. 지도에서 비행장을 클릭하면 소속을 정할 수 있습니다.
cust-blue = 청군
cust-red = 적군
cust-cat-player = 내 항공기
cust-cat-aircraft = 항공기
cust-cat-helicopters = 헬리콥터
cust-cat-air-defence = 방공
cust-cat-armour = 기갑
cust-cat-ships = 함선
cust-cat-structures = 건물
cust-player-placed = 내 항공기는 이미 배치되었습니다: 두 번째 것은 지워야 합니다.
cust-other-side-types = 상대편 기종:
cust-battery = { $system } 포대
cust-red-sam-sites = 이 목록의 포대는 어디에나 배치할 수 있으며 발사대가 레이더를 둘러쌉니다. 전역에 원래 있는 SAM 기지도 지도에서 클릭해 켤 수 있습니다.
cust-help-place = 지도를 클릭해 배치하십시오.
cust-help-units = 유닛을 고른 뒤 지도를 클릭해 배치하십시오.
cust-in-water = 물 위에 있습니다. 육지에 배치해야 합니다.
cust-ship-aground = 이 함선 또는 경로의 일부가 육지에 있습니다. 함선은 물 위에 있어야 합니다.
cust-help-route = 지도를 클릭해 웨이포인트를 추가하십시오. 끝나면 ESC.
cust-help-pick = 지도에서 목표를 클릭하십시오.
cust-help-select = 지도에서 유닛, 비행장, SAM 기지 또는 지점을 클릭하십시오. 유닛과 웨이포인트는 끌어서 옮깁니다.
cust-nothing-selected = 선택된 것 없음
cust-primary = 주 목표
cust-secondary-optional = 보조 목표 (선택)
cust-defend = 방어
    .facts =
        파괴하지 않고 지켜야 하는 목표
        이 시간이 지나거나 공격 부대가 없어지면 달성
cust-defend-row = 방어: { $target } ({ $minutes } min)
cust-target = 목표
cust-owner = 소속
cust-sam-site = SAM 기지
cust-place = 지점
cust-sam-radar = SAM 체계
cust-site-off = 끔
cust-site-theater = 전역 기본
cust-site-help = 임무가 시작될 때 이 체계의 적 기지가 여기에 있습니다.
cust-player-unit = 내 항공기
cust-side = 소속
cust-type = 종류
cust-waiting-soldier = 병사 동작
cust-soldier-lookout = 1. 주변을 살핌
cust-soldier-kneeling = 2. 무릎을 꿇고 손 흔들기
cust-soldier-waving = 3. 서서 손 흔들기
cust-cat-rescue = 구조
cust-soldier = 대기 중인 병사
cust-soldier-placed = 병사가 배치되었습니다. 임무당 한 명만 가능합니다.
cust-soldier-help = 구출해야 할 아군 병사입니다. 40 m 이내에 헬리콥터를 착륙시키고 10초 동안 정지하십시오.
cust-soldier-only-target = 병사 구출이 이 임무의 유일한 목표입니다.
cust-issue-two-soldiers = 구출을 기다리는 병사는 한 명만 가능합니다
cust-issue-soldier-target = 병사가 유일한 목표여야 합니다
cust-issue-soldier-settings = 병사를 삭제하고 다시 배치하십시오
cust-issue-soldier-helicopter = 병사를 구출하려면 헬리콥터가 필요합니다
cust-aircraft = 항공기
cust-count = 대수
cust-wingmen = 윙맨
cust-vehicles = 차량
cust-start = 시작
cust-start-air = 공중
cust-start-ground = 비행장
cust-start-carrier = 항공모함
cust-starts-at = { $base }에서 시작
cust-snap-other = 그곳에 같은 편 기지가 없음: 상대편 기지에서 시작합니다.
cust-snap-none = 전역에 그런 기지가 없음: 공중에서 시작합니다.
cust-heading = 방위
cust-delay = 시작 지연
cust-route = 경로
cust-add-waypoints = 웨이포인트 추가
    .facts =
        그다음 지도를 클릭해 웨이포인트 추가
        웨이포인트는 끌어서 옮기고 오른쪽 클릭으로 지움
cust-adding-waypoints = 추가 완료
cust-loop = 반복
    .facts =
        마지막 웨이포인트 뒤에 경로를 다시 비행(주행)함
cust-action-continue = 계속
cust-action-attack = 공격
cust-action-cap = CAP
cust-action-armed-recon = 무장 정찰
cust-action-sead = SEAD
cust-action-hold = 대기
cust-action-land = 착륙
cust-remove-waypoint = 웨이포인트 삭제
cust-no-target = 아직 목표 없음
cust-pick = 선택
cust-lands-at = { $base }에 착륙
cust-altitude = 고도
cust-delete-unit = 유닛 삭제
cust-ready = 비행 준비 완료.
cust-issues = 고칠 점:
cust-issue-no-player = 내 항공기 배치 (유닛, 내 항공기)
cust-issue-two-players = 내 항공기는 하나만 가능
cust-issue-no-primary = 주 목표 선택
cust-issue-missing-target = 목표 하나가 없어짐
cust-issue-no-base = { $unit }: 시작할 기지가 없음
cust-issue-enemy-base = { $unit }: 상대편 기지에서 시작함
cust-issue-player-loop = 내 경로는 반복할 수 없음
cust-issue-theater = 알 수 없는 전역
cust-zoom-in = 확대
cust-zoom-out = 축소
cust-zoom-fit = 전역 전체

## 브리핑

cust-briefing-title = 사용자 임무
cust-briefing-none = 없음
cust-briefing-primary = 파괴: { $targets }
cust-briefing-secondary = 보조: { $targets }
cust-briefing-defend = 방어: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = { $place } 상공에 적 공격기가 올 것으로 보인다. 격퇴할 때까지 상공을 지켜라. 한 대만 통과해도 기능을 잃을 수 있다.
scen-intercept = 조기 경보: { $aircraft } 이동 중, 목표 { $place }. 도착하기 전에 격추하라.
scen-escorted = 전투기가 호위한다.
scen-cas-column = 적 장갑 차량 { $count }대의 행렬이 { $place } 부근에서 이동 중이다. 찾아서 파괴하라.
scen-cas-group = 적 장갑 차량 { $count }대가 { $place } 주변에 모여 있다. 이동하기 전에 파괴하라.
scen-armour = { $place } 부근의 장갑 차량 { $count }대
