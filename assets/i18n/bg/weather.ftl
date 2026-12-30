# Времето в брифингите и на екрана Ops на кампанията (crates/stealth-mission weather.rs).
# Имената на облаците са международните.

wx-cumulus = cumulus
wx-cumulonimbus = cumulonimbus
wx-altostratus = altostratus
wx-stratus = stratus
wx-stratocumulus = stratocumulus
wx-cirrus = cirrus
wx-cirrocumulus = cirrocumulus
wx-cirrostratus = cirrostratus
wx-altocumulus = altocumulus
wx-nimbostratus = nimbostratus
wx-clear = Време: ясно, видимост { $vis } km.
wx-layer = { $name } { $cover }% от { $base } ft
wx-layer-top = { $name } { $cover }% { $base }-{ $top } ft
wx-line = Време: { $sky } - { $layers }, видимост { $vis } km.
wx-sky-clear = ясно
wx-sky-scattered = разкъсана облачност
wx-sky-broken = значителна облачност
wx-sky-overcast = обложено
wx-sky-storm = гръмотевични бури
wx-wind-calm = Вятър: тихо.
wx-wind = Вятър: { $dir }°, { $kt } kt.
wx-wind-gusts = Вятър: { $dir }°, { $kt } kt, пориви { $gust } kt.
