# Teachtaireachtaí an chluiche ar an HUD agus ar fholeagáin 2T na heitilte (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). Taispeánann an HUD iad i gcaipitil; fanann focail na n-araonaice
# féin (CCIP, THR, KM, MAX...) i mBéarla.

hud-no-ejection-seat = GAN SUÍOCHÁN EJECT
hud-catapult-power = LÁNCHUMHACHT DON LAINSEÁIL
hud-catapult-wait = AG FANACHT AR AN GCATAPULT
hud-waypoint-reached = Waypoint { $waypoint } bainte amach
hud-crew-landing = Píolóta: ag druidim isteach le tuirlingt
hud-crew-takeoff = Píolóta: ag éirí de thalamh
hud-select-camera = ROGHNAIGH AN CHAMERA
hud-open-bay = OSCAIL AN BHAIE
hud-camera-page = LEATHANACH { $page }
hud-target-in-view-shoot = SPRIOC I RADHARC - GRIANGHRAF
hud-target-in-view = SPRIOC I RADHARC
hud-aim-at-target = DIRIGH AR AN SPRIOC
hud-photo = GRIANGHRAF { $state }
hud-rearmed = Athairmthe agus athbhreoslaithe
hud-jett-select = Roghnaigh stáisiún le caitheamh uait
hud-jettisoned = Stáisiún { $station } caite uait
hud-jett-off = Caitheamh roghnach as
hud-jett-station = Caitheamh: stáisiún { $station } { $store }
hud-iff = Fiafraí IFF
hud-observing = Ag breathnú - críochnaigh an misean ón roghchlár
hud-landed-rearm = Tuirlingthe - athairm nó cuir deireadh leis an eitilt
hud-divert-accept = Atreorú: { $title } - { $key } le glacadh leis
hud-objective-achieved = Cuspóir bainte amach

## Scáileán deiridh na misean

end-accomplished = baineadh amach
end-not-accomplished = níor baineadh amach
end-primary = An príomhchuspóir: { $result }
end-secondary = An cuspóir tánaisteach: { $result }
end-kills = Scriosadh: { $air } aerárthach, { $ground } sprioc talún
end-time = Fad na misean: { $time }
end-damage = Damáiste: { $hits } buille
end-training = Misean traenála

## Painéal an phíolóta a scaoileadh anuas

csar-flare = SOLAS FLARE
csar-faster = NÍOS TAPA
csar-normal = AM GNÁTH
csar-skip = SEACHAIN AN TARRTHÁIL
csar-parachute = PARAISIÚID OSCAILTE
csar-on-ground = AR AN TALAMH
csar-down = ANUAS I DTERITÓIR AN NAMHAD
csar-pickup = TARRTHÁIL   UH-60 THUASA - AG BAINT AMACH
csar-inbound = TARRTHÁIL   UH-60 { $km } KM { $direction } - AG TEACHT
csar-fire-flare = TARRTHÁIL   UH-60 { $km } KM { $direction } - SCAOIL SOLAS NUAIR ATÁ SÉ GAR
csar-enemy = NAMHAD    { $count } HIND, AN CEANN IS GAIRE { $km } KM
csar-flares = FLARES   { $count }      AR AN TALAMH { $time }

## Fógraí chomhoibríoch ar an bpainéal (src/player_notices.rs), nóta chonsól na haerchosanta

notice-joined = Tháinig { $pilot } isteach
notice-left = D'imigh { $pilot }
notice-lost-connection = Cailleadh nasc { $pilot }
st-select-track = Roghnaigh rian ar dtús
hud-auto-hover = FLOSCADH UATHOIBRÍOCH
hud-auto-start-on = TOSÚ UATHOIBRÍOCH
hud-auto-start-off = TOSÚ UATHOIBRÍOCH MÚCHTA
hud-auto-start-done = INNILL AG RITH
hud-hover-too-fast = RÓ-MHAITH LE FLOSCADH (OS CIONN { $knots } KT)
csar-abort = CEALAIGH
radio-wing-title = SCIATHÁNAÍ
radio-wing-engage = Ionsaigh mo sprioc
radio-wing-sams = Ionsaigh na SAManna
radio-wing-cover = Clúdaigh mé
radio-wing-rejoin = Tar ar ais
radio-wing-rtb = Ar ais chuig an mbonn
radio-wing-trail = I líne i mo dhiaidh
radio-wing-spread = Le m'ais
radio-wing-ground = Ionsaigh spriocanna talún
radio-wing-air = Ionsaigh spriocanna aeir
radio-wing-type = Ionsaigh an cineál seo sprice
radio-wing-callsign = A Dó
radio-menu-title = RAIDIÓ
radio-station-wingman = Sciathánaí
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Iarr an pictiúr
radio-awacs-bogey-dope = An namhaid is gaire
radio-awacs-reinforce = Iarr treisithe
radio-awacs-nearest-base = An bunáit chairdiúil is gaire
radio-atc-title = ATC
radio-atc-approach = Iarr cur chuige
radio-atc-weather = Iarr an aimsir
radio-station-ground = Criú talún
radio-ground-power = Ceangail cumhacht talún
radio-ground-air = Ceangail aer tosaithe
radio-ground-disconnect = Dícheangail
hud-ground-power = TALAMH: CUMHACHT AR SIÚL
hud-ground-air = TALAMH: AER AR SIÚL
hud-ground-disconnected = TALAMH: DÍCHEANGAILTE
radio-panel-hint = TEAGMHÁIL + TRUICEAR, NÓ BATA: SUAS/SÍOS, DEIS = GLAO, CLÉ = SIAR
