# Повідомлення гри на HUD та 2D-накладках польоту (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). HUD малює їх великими літерами; власні слова
# авіоніки (CCIP, THR, KM, MAX...) залишаються англійською.

hud-no-ejection-seat = НЕМАЄ КАТАПУЛЬТНОГО КРІСЛА
hud-catapult-power = ПОВНА ПОТУЖНІСТЬ ДЛЯ ЗЛЬОТУ
hud-catapult-wait = ОЧІКУВАННЯ КАТАПУЛЬТИ
hud-waypoint-reached = Waypoint { $waypoint } досягнуто
hud-crew-landing = Пілот: захід на посадку
hud-crew-takeoff = Пілот: зліт
hud-select-camera = ОБЕРІТЬ КАМЕРУ
hud-open-bay = ВІДКРИЙТЕ ВІДСІК
hud-camera-page = СТОРІНКА { $page }
hud-target-in-view-shoot = ЦІЛЬ У ПОЛІ ЗОРУ - ЗНІМАЙТЕ
hud-target-in-view = ЦІЛЬ У ПОЛІ ЗОРУ
hud-aim-at-target = НАВЕДІТЬ НА ЦІЛЬ
hud-photo = ФОТО { $state }
hud-rearmed = Переозброєно та заправлено
hud-jett-select = Виберіть точку підвіски для скидання
hud-jettisoned = Підвіску { $station } скинуто
hud-jett-off = Вибіркове скидання вимкнено
hud-jett-station = Скидання: підвіска { $station } { $store }
hud-iff = Запит розпізнавання
hud-observing = Спостереження - завершіть місію через меню
hud-landed-rearm = Посадка виконана - переозброюйтесь або завершіть вильот
hud-divert-accept = Перенацілювання: { $title } - { $key }, щоб прийняти
hud-objective-achieved = Завдання виконано

## Екран завершення місії

end-accomplished = виконано
end-not-accomplished = не виконано
end-primary = Основне завдання: { $result }
end-secondary = Додаткове завдання: { $result }
end-kills = Знищено: літаків { $air }, наземних цілей { $ground }
end-time = Час місії { $time }
end-damage = Пошкодження: влучань { $hits }
end-training = Навчальна місія

## Панель збитого пілота

csar-flare = СИГНАЛЬНА РАКЕТА
csar-faster = ШВИДШЕ
csar-normal = НОРМАЛЬНИЙ ЧАС
csar-skip = ПРОПУСТИТИ ЕВАКУАЦІЮ
csar-parachute = ПАРАШУТ РОЗКРИТО
csar-on-ground = НА ЗЕМЛІ
csar-down = НА ЗЕМЛІ НА ВОРОЖІЙ ТЕРИТОРІЇ
csar-pickup = РЯТУВАННЯ   UH-60 НАД ВАМИ - ПІДБІР
csar-inbound = РЯТУВАННЯ   UH-60 { $km } KM { $direction } - ПРЯМУЄ ДО ВАС
csar-fire-flare = РЯТУВАННЯ   UH-60 { $km } KM { $direction } - ВИПУСТІТЬ РАКЕТУ, КОЛИ БУДЕ БЛИЗЬКО
csar-enemy = ВОРОГ    { $count } HIND, НАЙБЛИЖЧИЙ { $km } KM
csar-flares = РАКЕТИ   { $count }      НА ЗЕМЛІ { $time }

## Сповіщення кооперативу на панелі, примітка консолі протиповітряної оборони

notice-joined = { $pilot } приєднався
notice-left = { $pilot } вийшов
notice-lost-connection = { $pilot } втратив з'єднання
st-select-track = Спершу оберіть трек
hud-auto-hover = АВТОЗАВИСАННЯ
hud-auto-start-on = АВТОЗАПУСК
hud-auto-start-off = АВТОЗАПУСК ВИМК
hud-auto-start-done = ДВИГУНИ ПРАЦЮЮТЬ
hud-hover-too-fast = ЗАНАДТО ШВИДКО ДЛЯ ЗАВИСАННЯ (ПОНАД { $knots } KT)
csar-abort = ПЕРЕРВАТИ
radio-wing-title = ВЕДЕНИЙ
radio-wing-engage = Атакуй мою ціль
radio-wing-sams = Атакуй ЗРК
radio-wing-cover = Прикрий мене
radio-wing-rejoin = Прилаштовуйся
radio-wing-rtb = Повертайся на базу
radio-wing-trail = У колону
radio-wing-spread = У пеленг
radio-wing-ground = Атакуй наземні цілі
radio-wing-air = Атакуй повітряні цілі
radio-wing-type = Атакуй цілі цього типу
radio-wing-callsign = Другий
radio-menu-title = РАДІО
radio-station-wingman = Ведений
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Запитати обстановку
radio-awacs-bogey-dope = Найближчий противник
radio-awacs-reinforce = Запитати підкріплення
radio-awacs-nearest-base = Найближча своя база
radio-atc-title = ATC
radio-atc-approach = Запитати захід
radio-atc-weather = Запитати погоду
radio-station-ground = Наземний персонал
radio-ground-power = Під'єднати аеродромне живлення
radio-ground-air = Під'єднати повітря запуску
radio-ground-disconnect = Від'єднати
hud-ground-power = ЗЕМЛЯ: ЖИВЛЕННЯ
hud-ground-air = ЗЕМЛЯ: ПОВІТРЯ
hud-ground-disconnected = ЗЕМЛЯ: ВІД'ЄДНАНО
radio-panel-hint = ДОТИК + КУРОК, АБО СТІК: ВГОРУ/ВНИЗ, ВПРАВО = ВИКЛИК, ВЛІВО = НАЗАД
