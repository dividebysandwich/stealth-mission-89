# Das Wetter in den Briefings und auf dem Einsatzbildschirm der Kampagne (crates/stealth-mission
# weather.rs). Die Wolkennamen sind die internationalen.

wx-cumulus = Cumulus
wx-cumulonimbus = Cumulonimbus
wx-altostratus = Altostratus
wx-stratus = Stratus
wx-stratocumulus = Stratocumulus
wx-cirrus = Cirrus
wx-cirrocumulus = Cirrocumulus
wx-cirrostratus = Cirrostratus
wx-altocumulus = Altocumulus
wx-nimbostratus = Nimbostratus
wx-clear = Wetter: klar, Sicht { $vis } km.
wx-layer = { $name } { $cover } % ab { $base } ft
wx-layer-top = { $name } { $cover } % { $base }-{ $top } ft
wx-line = Wetter: { $sky } - { $layers }, Sicht { $vis } km.
wx-sky-clear = klar
wx-sky-scattered = aufgelockert
wx-sky-broken = durchbrochen
wx-sky-overcast = bedeckt
wx-sky-storm = Gewitter
wx-wind-calm = Wind: still.
wx-wind = Wind: { $dir }° mit { $kt } kt.
wx-wind-gusts = Wind: { $dir }° mit { $kt } kt, Böen { $gust } kt.
