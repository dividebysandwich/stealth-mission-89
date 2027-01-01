# 메인 메뉴와 단일 임무 화면 (src/menu.rs).

## 전역 (stealth_host::theater::THEATERS)

theater-libya = 리비아 (1986)
    .facts =
        시드라 만과 리비아 해안
        엘 도라도 캐니언 작전 시대
        대부분 맑은 사막 하늘
theater-persian_gulf = 페르시아 만 (1984)
    .facts =
        이란-이라크 유조선 전쟁 시대
        바다와 해안 사막 상공
        모든 전역 중 가장 맑은 날씨
theater-north_cape = 노르카프
    .facts =
        북극권 노르웨이와 콜라 반도
        소련 북방함대의 본거지
        낮게 깔린 구름이 잦음
theater-central_europe = 중부 유럽
    .facts =
        독일 상공의 NATO 대 바르샤바 조약기구
        맑은 하늘은 15 %에 불과
theater-vietnam = 베트남
    .facts =
        하노이와 하이퐁 지역
        정글과 산악 지형
        임무의 30 %에서 뇌우
theater-middle_east = 중동
    .facts =
        동부 지중해와 레반트
        대체로 맑은 하늘
theater-desert_storm = 사막의 폭풍
    .facts =
        쿠웨이트와 이라크, 1991년
        F-117A의 실제 첫 실전
        대체로 맑은 사막 하늘
theater-cuba = 쿠바
    .facts =
        카리브 해의 섬 전역
        해상 및 지상 표적
        열대: 임무의 15 %에서 폭풍
theater-korea = 한국
    .facts =
        비무장지대 이북의 한반도
        산악 지형
        변덕스러운 날씨, 어떤 하늘이든 가능
theater-ukraine = 우크라이나 (2026)
    .facts =
        우크라이나 동부, 크림 반도와 러시아 남부
        하르키우에서 헤르손까지 전선이 불타고 있음
        탁 트인 농경지, 전선의 폐허가 된 마을
theater-gulf_of_finland = 핀란드만 (2027)
    .facts =
        핀란드 남부, 에스토니아, 상트페테르부르크 지역
        핀란드와 에스토니아 국경에서 전쟁이 발발
        북방림, 호수, 회색빛 북쪽 바다
theater-suwalki = 수바우키 회랑 (2027)
    .facts =
        칼리닌그라드, 폴란드 북동부, 리투아니아, 벨라루스 서부
        러시아군의 협공이 수바우키 회랑을 조여 온다
        호수, 숲, 농지

## 상황 (교전 규칙)

roe-0 = 냉전
    .facts =
        평시의 비밀 작전
        들키지 않는 것이 가장 중요
        초계 중인 적기가 적음
        정확한 교전 규칙은 브리핑에 있음
roe-1 = 제한전
    .facts =
        지역 무력 충돌
        적 방공망 경계 태세
        냉전보다 적기가 많음
roe-2 = 재래식 전쟁
    .facts =
        전면전
        모든 적 전력이 활동 중
        냉전보다 적기가 많음

## 임무 종류

kind-strike = 타격
    .facts =
        지상 표적을 파괴, 촬영 또는 도달
        주 목표와 부 목표
        공대지 무장
kind-air = 공대공
    .facts =
        적기 요격
        수송기, 폭격기 또는 전투기 초계
        공대공 미사일 무장
kind-strike-training = 타격 훈련
    .facts =
        연습용 타격 임무
        무기와 항법 익히기
kind-air-training = 공중전 훈련
    .facts =
        연습용 공대공 임무
        요격과 미사일 익히기
kind-drone-defense = 드론 방어
    .facts =
        우크라이나, 핀란드만, 수바우키 회랑 전용
        도시나 원자력 발전소를 타격하기 전에 게란 공격 드론 무리를 저지
        이후 발사 기지를 폭격
kind-cap = 전투 공중 초계
    .facts =
        비행장이나 거점을 공격기로부터 몇 분간 방어
        지상 목표 없음, 공대공 미사일
kind-intercept = 요격
    .facts =
        공격기가 목표에 도달하기 전에 격추
        지상 목표 없음, 공대공 미사일
kind-cas = 근접 항공 지원
    .facts =
        거점 주변의 전차 무리나 이동 중인 행렬을 파괴
        A-10, 헬리콥터와 모든 공격기용
quick-patriot = 패트리어트 포대
    .facts =
        패트리어트 포대의 콘솔을 맡는다
        적 공격기가 포대가 지키는 비행장으로 온다
quick-gepard = 게파르트
    .facts =
        게파르트 대공포를 맡는다
        헬기, 항공기, 공격 드론이 지키는 비행장으로 온다
quick-drones = 드론 지휘소
    .facts =
        전선에서 정찰·공격·요격 드론을 조종한다
        근처의 적 대공포와 SAM을 찾아 파괴한다

## 적 수준

opponents-0 = 초보
    .facts =
        미숙한 적 승무원
        가장 쉬운 설정
opponents-1 = 보통
    .facts =
        평균적인 적 승무원
        기본 설정
opponents-2 = 베테랑
    .facts =
        숙련된 적 승무원
        함정과 초계기가 더 많음
opponents-3 = 엘리트
    .facts =
        최고의 적 조종사와 SAM 승무원
        가장 어려운 설정
opponents-free = 자유 비행
    .facts =
        적 없음, 아군 항공기만
        무작위 지점을 도는 경로, 또는 원하는 곳으로
section-air-defences = 방공
air-defences-none = 없음
    .facts =
        SAM 기지와 대공포 없음
        위협은 적 전투기뿐
air-defences-low = 약함
    .facts =
        SAM 기지 약 절반, 구형
        대공포 절반
air-defences-normal = 보통
    .facts =
        상황과 적 수준에 따름
        기본 설정
air-defences-high = 강함
    .facts =
        모든 SAM 기지 가동, 신형
        대공포 두 배
section-enemy-aircraft = 적기
enemy-aircraft-none = 없음
    .facts =
        적 전투기 없음
        공중 임무의 목표기는 비행함
enemy-aircraft-low = 적음
    .facts =
        초계 절반
        긴급 출격 최대 2회
enemy-aircraft-normal = 보통
    .facts =
        상황과 적 수준에 따름
        기본 설정
enemy-aircraft-high = 많음
    .facts =
        초계마다 한 편대 더
        긴급 출격 두 배로 잦음
section-length = 임무 길이
length-short = 짧음
    .facts =
        기지 가까운 목표
        짧은 구간, 평소 경로의 절반 정도
length-medium = 보통
    .facts =
        평소 거리
        표준 설정
length-long = 김
    .facts =
        멀리 떨어진 기지와 목표
        긴 구간, 평소 경로의 1.5배 정도
section-support = 지원
support-none = 없음
    .facts =
        단독 비행
support-wingman = 윙맨
    .facts =
        같은 기종의 AI 윙맨 1~3기
        무전 지시를 따름
support-sead = SEAD 편대
    .facts =
        F-16이 먼저 이륙
        경로상의 SAM 기지에 HARM 발사
support-both = 윙맨 + SEAD
    .facts =
        AI 윙맨과 앞서가는 F-16
        경로상의 SAM 기지에 HARM 발사
ff-title = 자유 비행
ff-summary = 어디에도 적이 없습니다. 아군 항공기와 부대만 있습니다. 원하는 곳으로 비행하십시오.
ff-objective = 추천 경로: { $route }, 그 후 { $base }(으)로 귀환.

## 날씨

sky-random = 무작위
    .facts =
        전역의 기후에 따라 결정
        새 임무마다 바뀜
        구름은 양측의 시선을 가림
sky-clear = 맑음
    .facts =
        구름 없음
        시정 40 km
        고전 DOS 시대의 하늘
sky-scattered = 조금 흐림
    .facts =
        적운 20-45 %, 운저 2500-6000 ft
        가끔 높은 곳에 얇은 고적운
        시정 30 km
sky-broken = 구름 많음
    .facts =
        적운 45-70 %, 운저 2000-5000 ft
        위쪽에 층적운이 자주 깔림
        시정 25 km
sky-overcast = 흐림
    .facts =
        층운 80-100 %, 운저 1500-5000 ft
        아래에 적운 조각 몇 개
        시정 20 km
sky-storm = 폭풍
    .facts =
        최대 40000 ft까지 치솟는 적란운
        1000 ft부터 낮은 층운과 적운
        시정 8 km
menu-random-cover = 구름량 무작위
    .facts =
        주 구름층의 양을 날씨에 따라 결정
        직접 정하려면 체크 해제
        주 구름층: 흐림과 폭풍에서는 층운, 그 외에는 적운
menu-cover-slider =
    .facts =
        주 구름층이 하늘을 덮는 비율
        맑은 하늘에서는 효과 없음

## 달

moon-date = 임무 날짜
    .facts =
        브리핑 날짜의 실제 달
        시간대 스위치 필요 (모던)
moon-0 = 삭
    .facts =
        달빛 없음: 칠흑 같은 밤, 불빛과 별뿐
        적 조종사가 2 km에서 나를 봄
moon-1 = 초승달
    .facts = 저녁 하늘의 가는 달, 자정 전에 짐
moon-2 = 상현달
    .facts = 반달, 저녁에 떠 있다가 자정 무렵 짐
moon-3 = 차오르는 볼록달
    .facts = 밝고, 오후부터 자정 넘어서까지 떠 있음
moon-4 = 보름달
    .facts =
        밤새 떠 있고 자정에 가장 높음
        적 조종사가 4 km에서 나를 봄
moon-5 = 기우는 볼록달
    .facts = 밝고, 저녁에 떠서 아침까지 떠 있음
moon-6 = 하현달
    .facts = 반달, 자정 무렵 뜸
moon-7 = 그믐달
    .facts = 새벽 전에 뜨는 가는 달

## 항공기

aircraft-f117 =
    .facts =
        스텔스 공격기
        아음속, 7 g
        실제와 같이: 무장 베이 2개, 기관포 없음
aircraft-f117retro =
    .facts =
        클래식 게임의 F-117A
        클래식 조종석, 무장 베이 4개, 기관포
        공대공 미사일, 더 큰 레이더 반사
aircraft-f16 =
    .facts =
        다목적 전투기
        마하 2급, 9 g, 빠른 롤
        RWR이 있는 F-16 조종석
aircraft-f22 =
    .facts =
        스텔스 제공 전투기
        마하 2급, 초음속 순항, 9 g
        내부 무장창, 추력 편향
aircraft-fa18e =
    .facts =
        다목적 전투기, 항공모함에서 출격
        마하 1.6, 7.5 g
        글라스 콕핏, 터치스크린 UFC
aircraft-ea18g =
    .facts =
        전자공격기, 항공모함에서
        공격을 위해 적 레이더를 재밍한다
        복좌: 조종사와 전자전 장교
aircraft-f14 =
    .facts =
        항공모함 함대 방공 전투기, 탠덤 복좌
        마하 1.9, 가변익, 피닉스 미사일
        아날로그 조종석, RIO의 레이더 스코프
aircraft-f111 =
    .facts =
        장거리 저고도 침투 공격기, 병렬 복좌
        마하 2, 가변익, 지형 추적 레이더
        페이브 택 포드, MFD 2개를 갖춘 아날로그 조종석
aircraft-f4e =
    .facts =
        베트남 전쟁 시대의 전폭기, 조종사와 무장 시스템 장교
        마하 2.2, 기수 아래 M61 기관포
        동체 아래 네 개의 홈에 스패로, 사이드와인더
aircraft-f15e =
    .facts =
        이중 임무 전폭기, 조종사와 무장 시스템 장교
        마하 2.3, M61 기관포, 지형 추적 레이더
        컨포멀 탱크에 줄지어 단 폭탄, LANTIRN 포드
aircraft-f35c =
    .facts =
        함재 스텔스 다목적 전투기
        마하 1.6, 7.5 g, 파노라마 터치스크린 콕핏
        내부 무장창, 중량물 탑재용 날개 파일런
aircraft-rafale =
    .facts =
        카나드 델타익 다목적 전투기
        마하 1.8, 9 g, 30 mm 기관포, 지형 추종
        터치스크린 조종석, MICA 미사일, Hammer 폭탄
aircraft-typhoon =
    .facts =
        카나드 델타익의 민첩한 전투기
        마하 2, 9 g, 27 mm 기관포, 슈퍼크루즈
        도트 매트릭스 표시 키, Meteor·ASRAAM 미사일
aircraft-a6 =
    .facts =
        항공모함 전천후 공격기, 병렬 복좌
        아음속, 6.5 g, 애프터버너 없음
        아날로그 조종석: VDI와 레이더 스코프
aircraft-tornado =
    .facts =
        저고도 타격기
        속도에 따라 가변익이 후퇴
        모던 조종석, MFD 세 개
aircraft-a10 =
    .facts =
        근접 항공 지원기
        느리지만 튼튼함, 30 mm 기관포
        A-10C 조종석, MFD 두 개
aircraft-av8b =
    .facts =
        V/STOL 공격기
        추력 편향: 호버링, 어디에나 착륙
        노즐 레버: R / F, Shift로 정지점
aircraft-uh60 =
    .facts =
        다목적 헬리콥터
        병력 침투: 표적 근처에 착륙
        사이클릭과 콜렉티브
aircraft-ah1z =
    .facts =
        공격 헬리콥터
        터릿 기관포, 헬파이어, AIM-9
        기관포와 헬파이어가 포드를 따라감
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        공격 헬리콥터, 2인승
        터릿 기관포, 헬파이어, 스팅어
        두 번째 플레이어가 사수로 탑승 가능
aircraft-mh60r =
    .facts =
        대잠 헬리콥터, 항공모함에서 출격
        소노부이, 디핑 소나, MAD, Mk 54
        두 번째 플레이어가 센서 운용사가 될 수 있음

## 구역과 그룹

section-theater = 전역
section-era = 시대
era-native = 전역 기본
    .facts =
        각 전역을 만들어진 그대로, 그 해에
        모든 항공기와 무장
era-vietnam = 베트남 전쟁기 (1960-1975)
    .facts =
        MiG-17, MiG-21, SA-2
        F-4, A-6, F-111: AMRAAM, HARM, 스텔스 없음
era-cold-war = 냉전기 (1976-1999)
    .facts =
        MiG-29, 플랭커, SA-10
        스텔스, 토네이도, F-16
era-modern = 현대 (2000-2030)
    .facts =
        Su-35, S-400, 판치르
        F-22, 슈퍼 호넷, NASAMS
era-any-aircraft = 모든 항공기
    .facts =
        어느 시대의 항공기와 무장이든 비행
        적과 방공망은 그 시대 그대로
section-opponents = 적 수준
section-situation = 상황
section-mission = 임무
section-moon = 달
section-start-time = 시작 시각
section-weather = 날씨
section-realism = 현실성
section-tacview = Tacview
section-mission-summary = 임무 요약
section-briefing = 브리핑
group-mission = 임무
group-conditions = 조건
group-vehicle = 기체
group-simulation = 시뮬레이션

## 임무 옵션

menu-start-random = 무작위
    .facts =
        클래식 모드처럼 새 임무마다 결정
        낮에는 06:00-08:00, 밤에는 18:00-20:00
        시각을 고르려면 체크 해제
menu-start-slider =
    .facts =
        이륙 시각
        밤은 18:00부터 06:00까지
        새 임무를 눌러도 유지됨
menu-crash-protection = 추락 방지
    .facts =
        지면 근처에서 자동으로 기수를 듦 (기어 올림 상태)
        지면 접촉과 충돌이 치명적이지 않음
        끔: 언제든 지면에 충돌할 수 있음
menu-tacview-real-time = 실시간 텔레메트리
    .facts =
        비행 중 Tacview로 비행 정보 전송
        Tacview에서: Record > Real-Time Telemetry
        주소 127.0.0.1, 포트 42674 (--tacview-address)
switch-game = 게임
switch-real = 실제
menu-damage = 피해
    .facts =
        무기 피해
        게임: 클래식 피해. 피격이 쌓여도 항공기가 추락하지 않음
        현실적: 미사일 피격으로 항공기가 파괴될 수 있고(탈출!), 더 많은 계통이 손상되며 화재가 자주 발생해 불이 꺼지거나 기체가 폭발함
        현실적: 손상된 조종면은 항공기의 트림을 어긋나게 하거나 진동하게 함
menu-guidance = 유도
    .facts =
        미사일 유도
        클래식: 미사일이 표적을 향해 직선 비행
        현실적: 충돌점으로의 비례 항법. 모터가 다 타면 미사일은 활공하며 선회할 때마다 속도를 잃음 (연기는 모터가 타는 동안만)
        현실적: SAM이 먼 표적에는 포물선으로 발사. AIM-120은 3초간 직선 비행 (기수를 들어 로브 발사)
menu-air-defence = 방공
    .facts =
        저고도 방공망
        클래식: SAM 사이트와 전투기만
        현실적: 레이더 조준 ZSU-23-4 대공포(그 레이더는 SAM처럼 나를 탐지)와 S-60 대공포 포대가 비행장과 표적을 방어하고, 마을의 MANPADS 팀이 눈에 보이는 것에 SA-14를 발사
        방어 지역 저공 비행이 위험해짐. 폭탄과 기관포로 대공포를 파괴 가능

## 메인 화면

menu-title = STEALTH MISSION 89
menu-subtitle = 임무 계획 시스템
menu-single-mission = 단일 임무
    .facts =
        원하는 전역에서 임무 한 번
        옵션을 고르고 경로와 무장을 계획
menu-career = 경력
    .facts =
        파일럿 기록: 계급, 훈장, 출격
        복무 기간: 한 전역에서 12회 출격
        파괴한 것은 계속 파괴된 상태로 남음
menu-campaign = 다이내믹 캠페인
    .facts =
        실시간 다이내믹 캠페인
        적의 도시와 비행장을 점령
        실시간 상황에 따른 임무
menu-multiplayer = 멀티플레이어
    .facts = 다이내믹 캠페인에서 협동
    .join = 공개 목록의 서버에 참가
    .host = 서버에 참가하거나 캠페인을 호스팅하여 비행
menu-reference = 레퍼런스
    .facts =
        양측의 모든 항공기, 차량, 함선, 방공 무기
        3D 모델을 돌리고 확대합니다
ref-helicopters = 헬리콥터
ref-vehicles = 지상 차량
ref-ships = 함선
ref-missiles = 미사일
ref-hint = 드래그로 회전, 스크롤로 확대
ref-view-external = 외부 시점
ref-view-front = 앞좌석 시점
ref-view-back = 뒷좌석 시점
ref-view-side = 옆좌석 시점
ref-fishing-boat = 무장 어선
ref-trawler = 트롤선
ref-submarine = 잠수함
menu-options = 옵션
    .facts =
        게임: 조종석, HUD, 항전 스타일, 자동 트림
        그래픽, 볼륨, 키와 조이스틱 설정
        다음 비행을 위해 저장됨
    .short = 게임, 그래픽, 사운드, 조작
menu-download = 다운로드
    .facts =
        Windows, Linux, macOS용 데스크톱 게임
        VR과 멀티플레이어 지원
        Steam Deck과 Steam Frame: Linux AppImage
menu-discord = DISCORD
    .facts =
        함께 비행하고, 버그를 제보하고, 임무를 공유
        개발 소식 팔로우
menu-quit = 종료
    .facts = 바탕 화면으로 나가기
menu-quit-confirm = 게임을 종료합니까?
    .text = 바탕 화면으로 돌아갑니다.
menu-version = 버전 { $version }
menu-new-version = 새 버전 { $version } 사용 가능
    .facts = 다운로드 페이지를 엽니다

## 단일 임무 화면

menu-career-sortie = 경력 출격
menu-tour-sortie = { $pilot }  //  복무 출격 { $sortie } / { $length }
menu-msn = 임무 계획 시스템  //  MSN { $seed }
menu-no-targets = 이번 복무 기간에 남은 표적이 없습니다
menu-plan-route = 경로 계획
    .facts =
        적 레이더와 SAM 탐지 범위가 표시된 전역 지도
        항법 지점 추가, 이동, 제거
        표적과 착륙 기지는 고정
menu-loadout = 무장
    .facts =
        각 베이나 파일런의 무장 선택
        브리핑된 무기로 시작
menu-generating = 생성 중...
menu-back-records = 파일럿 기록으로 돌아가기
menu-back-main = 메인 메뉴로 돌아가기
menu-new-sortie = 새 출격
menu-new-mission = 새 임무
    .facts =
        다른 목표를 새로 정함
        모든 옵션과 시작 시각 유지
menu-load = 불러오기
    .facts =
        비행 중 저장한 임무 (메뉴: 임무 저장)
        저장한 지점부터 이어서 비행
menu-fly = 비행
    .facts = 브리핑된 임무로 이륙
menu-lined-up = 활주로에서 시작
    .facts =
        켬: 활주로에서 이륙 준비가 된 상태로 시작
        끔: 계류장에서 시작해 활주로까지 지상 활주한다. 윙맨이 뒤따라 활주한다
menu-cold-start = 콜드 스타트
    .facts =
        켬: 주기장에서 모든 것이 꺼져 있음: 엔진을 시동하고 항전 장비를 켜고 INS를 정렬
        꺼짐: 모두 켜지고 정렬됨
menu-fly-vr = VR로 비행
    .facts =
        VR 헤드셋에서 게임을 다시 시작
        바로 이 임무로 비행
    .no-mission = 먼저 임무를 생성하세요
    .no-runtime = 활성화된 OpenXR 런타임이 없습니다 (Monado, WiVRn, SteamVR)
menu-vr-failed = VR로 시작할 수 없습니다: { $error }

## 임무 요약

summary-theater = 전역
summary-situation = 상황
summary-mission = 임무
summary-opponents = 적 수준
summary-time = 시각
summary-weather = 날씨
summary-fuel = 연료
summary-night = 밤
summary-day = 낮
summary-time-value = { $daytime }  출발 { $depart }
summary-weather-value = { $sky }  시정 { $vis } km
summary-fuel-value = { $fuel } lbs
summary-armament = 무장: { $stores }
summary-intelligence = 정보
aircraft-rah66 =
    .facts =
        스텔스 정찰 헬리콥터
        베이: 헬파이어 또는 스팅어
        레이더에서 보기 어려움, 저속 또는 정지 비행
menu-ai-flight = AI 비행
    .facts =
        AI 항공기
        클래식: AI 제트기는 일정한 속도로 레일 위를 달리듯 비행하며 자신을 향해 발사된 미사일을 무시합니다
        현실적: 당신과 같은 비행 모델(추력, 항력, G 제한): 급선회와 상승은 속도를 잃게 합니다
        현실적: 알아챈 미사일에 맞서 방어합니다: 먼 사격에는 좌우로 크랭크, 가까운 사격에는 플레어나 채프를 뿌리며 급강하
menu-terrain = 지형
    .facts =
        지형 고도
        클래식: 원작 게임의 평평한 지면입니다 (산은 그대로)
        사실적: 완만한 언덕과 높은 고원. 지상 부대, SAM 기지, 조종사가 그 뒤에 숨을 수 있습니다
aircraft-oh58 =
    .facts =
        무장 정찰 헬리콥터, 민첩함
        파일론: 헬파이어, 스팅어 또는 12.7 mm 포드
        마스트 장착 조준기, 헬멧 디스플레이
aircraft-ch47 =
    .facts =
        탠덤 로터 화물 헬리콥터
        보급과 군수 화물을 매달아 운반합니다
        상쇄할 토크 없음: 로터가 서로 상쇄됩니다
aircraft-c5 =
    .facts =
        4발 전략 수송기
        공군 기지 사이로 탄약을 수송
        무거움: 롤과 기수 들기가 느림
aircraft-ac130 =
    .facts =
        측면 사격 건십
        포드로 조준하는 40mm 및 105mm 포
        좌선회 궤도로 포를 겨눔

menu-wind = 바람
wind-random = 무작위
    .facts =
        날씨에 따라: 폭풍우가 가장 세게 붑니다
        새 임무마다 바뀝니다
wind-calm = 무풍
    .facts =
        0-3 kt
        잔잔한 공기, 거울 같은 바다
wind-light = 약함
    .facts =
        5-10 kt
        작은 파도
wind-moderate = 보통
    .facts =
        12-18 kt, 돌풍 최대 25 kt
        흰 파도, 함선이 약간 흔들림
wind-strong = 강함
    .facts =
        20-30 kt, 돌풍 최대 45 kt
        저고도 난기류, 거친 바다
wind-gale = 폭풍
    .facts =
        32-45 kt, 돌풍 최대 65 kt
        심한 난기류, 높은 파도, 흔들리는 항공모함 갑판
