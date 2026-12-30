# Počasí v briefingech a na obrazovce operací kampaně (crates/stealth-mission
# weather.rs). Názvy oblaků jsou mezinárodní.

wx-cumulus = kumulus
wx-cumulonimbus = kumulonimbus
wx-altostratus = altostratus
wx-stratus = stratus
wx-stratocumulus = stratokumulus
wx-cirrus = cirrus
wx-cirrocumulus = cirrokumulus
wx-cirrostratus = cirrostratus
wx-altocumulus = altokumulus
wx-nimbostratus = nimbostratus
wx-clear = Počasí: jasno, dohlednost { $vis } km.
wx-layer = { $name } { $cover } % od { $base } ft
wx-layer-top = { $name } { $cover } % { $base }-{ $top } ft
wx-line = Počasí: { $sky } - { $layers }, dohlednost { $vis } km.
wx-sky-clear = jasno
wx-sky-scattered = polojasno
wx-sky-broken = oblačno
wx-sky-overcast = zataženo
wx-sky-storm = bouřky
wx-wind-calm = Vítr: bezvětří.
wx-wind = Vítr: { $dir }°, { $kt } kt.
wx-wind-gusts = Vítr: { $dir }°, { $kt } kt, v nárazech { $gust } kt.
