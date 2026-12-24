# Съобщенията на играта на HUD и 2D наслагванията на полета (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). Думите на авиониката (CCIP, THR, KM, MAX...) остават на
# английски.

hud-no-ejection-seat = НЯМА КАТАПУЛТНА СЕДАЛКА
hud-catapult-power = ПЪЛНА МОЩНОСТ ЗА ИЗСТРЕЛВАНЕ
hud-catapult-wait = ИЗЧАКВАНЕ НА КАТАПУЛТ
hud-waypoint-reached = Waypoint { $waypoint } е достигнат
hud-crew-landing = Пилот: заход за кацане
hud-crew-takeoff = Пилот: излитане
hud-select-camera = ИЗБЕРЕТЕ КАМЕРА
hud-open-bay = ОТВОРЕТЕ ОТСЕКА
hud-camera-page = СТРАНИЦА { $page }
hud-target-in-view-shoot = ЦЕЛ В ЗРЕНИЕ - СНИМАЙТЕ
hud-target-in-view = ЦЕЛ В ЗРЕНИЕ
hud-aim-at-target = ЦЕЛЕТЕ СЕ В ЦЕЛТА
hud-photo = СНИМКА { $state }
hud-rearmed = Превъоръжен и зареден
hud-jett-select = Изберете точка за аварийно изхвърляне
hud-jettisoned = Точка { $station } изхвърлена
hud-jett-off = Избирателно изхвърляне изключено
hud-jett-station = Изхвърляне: точка { $station } { $store }
hud-iff = IFF запитване
hud-observing = Наблюдение - завършете мисията от менюто
hud-landed-rearm = Кацнал - превъоръжете или завършете полета
hud-divert-accept = Пренасочване: { $title } - { $key } за приемане
hud-objective-achieved = Целта е постигната

## Екран за край на мисията

end-accomplished = изпълнена
end-not-accomplished = неизпълнена
end-primary = Основна цел: { $result }
end-secondary = Второстепенна цел: { $result }
end-kills = Поразени: { $air } самолета, { $ground } наземни цели
end-time = Време на мисията { $time }
end-damage = Повреди: { $hits } попадения
end-training = Тренировъчна мисия

## Панелът на сваления пилот

csar-flare = СИГНАЛНА РАКЕТА
csar-faster = ПО-БЪРЗО
csar-normal = НОРМАЛНО ВРЕМЕ
csar-skip = ПРОПУСНИ ЕВАКУАЦИЯТА
csar-parachute = ПАРАШУТЪТ Е ОТВОРЕН
csar-on-ground = НА ЗЕМЯТА
csar-down = СВАЛЕН ВЪВ ВРАЖЕСКА ТЕРИТОРИЯ
csar-pickup = СПАСЯВАНЕ   UH-60 НАД ВАС - ВЗИМАНЕ
csar-inbound = СПАСЯВАНЕ   UH-60 { $km } KM { $direction } - ПРИБЛИЖАВА
csar-fire-flare = СПАСЯВАНЕ   UH-60 { $km } KM { $direction } - ПУСНЕТЕ СИГНАЛНА РАКЕТА, КОГАТО Е БЛИЗО
csar-enemy = ВРАГ    { $count } HIND, НАЙ-БЛИЗО { $km } KM
csar-flares = РАКЕТИ   { $count }      НА ЗЕМЯТА { $time }

## Известия в коопа на панела (src/player_notices.rs), бележка на конзолата за противовъздушна отбрана

notice-joined = { $pilot } се присъедини
notice-left = { $pilot } напусна
notice-lost-connection = { $pilot } загуби връзка
st-select-track = Първо изберете следа
hud-auto-hover = АВТОМАТИЧНО ВИСЕНЕ
hud-auto-start-on = АВТОМАТИЧЕН ПУСК
hud-auto-start-off = АВТОМАТИЧЕН ПУСК ИЗКЛ
hud-auto-start-done = ДВИГАТЕЛИТЕ РАБОТЯТ
hud-hover-too-fast = ПРЕКАЛЕНО БЪРЗО ЗА ВИСЕНЕ (НАД { $knots } KT)
csar-abort = ПРЕКРАТИ
radio-wing-title = ВОДОМИЙ
radio-wing-engage = Атакувай целта ми
radio-wing-sams = Атакувай ЗРК
radio-wing-cover = Прикривай ме
radio-wing-rejoin = Присъедини се
radio-wing-rtb = Връщане в базата
radio-wing-trail = В колона
radio-wing-spread = До мен
radio-wing-ground = Атакувай наземни цели
radio-wing-air = Атакувай въздушни цели
radio-wing-type = Атакувай този тип цели
radio-wing-callsign = Втори
radio-menu-title = РАДИО
radio-station-wingman = Водомий
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Поискай обстановка
radio-awacs-bogey-dope = Най-близък противник
radio-awacs-reinforce = Поискай подкрепления
radio-awacs-nearest-base = Най-близка своя база
radio-atc-title = ATC
radio-atc-approach = Поискай подход
radio-atc-weather = Поискай времето
radio-station-ground = Наземен екипаж
radio-ground-power = Включете наземно захранване
radio-ground-air = Включете въздух за пуск
radio-ground-disconnect = Изключете
hud-ground-power = НАЗЕМЕН: ЗАХРАНВАНЕ
hud-ground-air = НАЗЕМЕН: ВЪЗДУХ
hud-ground-disconnected = НАЗЕМЕН: ИЗКЛЮЧЕНО
radio-panel-hint = ДОКОСНИ + СПУСЪК, ИЛИ СТИК: ГОРЕ/ДОЛУ, ДЯСНО = ПОВИКВАНЕ, ЛЯВО = НАЗАД
