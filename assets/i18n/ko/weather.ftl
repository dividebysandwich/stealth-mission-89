# 브리핑과 전역 작전 화면의 기상 정보 (crates/stealth-mission weather.rs). 구름 이름은
# 국제 표준 명칭이다.

wx-cumulus = 적운
wx-cumulonimbus = 적란운
wx-altostratus = 고층운
wx-stratus = 층운
wx-stratocumulus = 층적운
wx-cirrus = 권운
wx-cirrocumulus = 권적운
wx-cirrostratus = 권층운
wx-altocumulus = 고적운
wx-nimbostratus = 난층운
wx-clear = 기상: 맑음, 시정 { $vis } km.
wx-layer = { $name } { $cover }% { $base } ft부터
wx-layer-top = { $name } { $cover }% { $base }-{ $top } ft
wx-line = 기상: { $sky } - { $layers }, 시정 { $vis } km.
wx-sky-clear = 맑음
wx-sky-scattered = 구름 조금
wx-sky-broken = 구름 많음
wx-sky-overcast = 흐림
wx-sky-storm = 뇌우
wx-wind-calm = 바람: 무풍.
wx-wind = 바람: { $dir }° { $kt } kt.
wx-wind-gusts = 바람: { $dir }° { $kt } kt, 돌풍 { $gust } kt.
