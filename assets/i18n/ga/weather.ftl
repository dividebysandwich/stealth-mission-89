# An aimsir sna mbriefinní agus ar scáileán Ops an fheachtais (crates/stealth-mission
# weather.rs). Is iad ainmneacha idirnáisiúnta na scamall atá ann.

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
wx-clear = Aimsir: glan, infheictheacht { $vis } km.
wx-layer = { $name } { $cover }% ó { $base } ft
wx-layer-top = { $name } { $cover }% { $base }-{ $top } ft
wx-line = Aimsir: { $sky } - { $layers }, infheictheacht { $vis } km.
wx-sky-clear = glan
wx-sky-scattered = scaipthe
wx-sky-broken = briste
wx-sky-overcast = clúdaithe
wx-sky-storm = stoirmeacha toirní
wx-wind-calm = Gaoth: ciúin.
wx-wind = Gaoth: { $dir }° ag { $kt } kt.
wx-wind-gusts = Gaoth: { $dir }° ag { $kt } kt, séideáin { $gust } kt.
