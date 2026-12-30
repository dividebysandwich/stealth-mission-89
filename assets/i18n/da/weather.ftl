# Vejret i briefingerne og på kampagnens Ops-skærm (crates/stealth-mission
# weather.rs). Skynavnene er de internationale.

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
wx-clear = Vejr: klart, sigtbarhed { $vis } km.
wx-layer = { $name } { $cover } % fra { $base } ft
wx-layer-top = { $name } { $cover } % { $base }-{ $top } ft
wx-line = Vejr: { $sky } - { $layers }, sigtbarhed { $vis } km.
wx-sky-clear = klart
wx-sky-scattered = spredte skyer
wx-sky-broken = opbrudt skydække
wx-sky-overcast = overskyet
wx-sky-storm = tordenvejr
wx-wind-calm = Vind: stille.
wx-wind = Vind: { $dir }° med { $kt } kt.
wx-wind-gusts = Vind: { $dir }° med { $kt } kt, vindstød { $gust } kt.
