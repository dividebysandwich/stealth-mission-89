## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Экипаж
crew-name-pilot = Лётчик
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Стрелок

## The menu's lines: what the player says

radio-crew-route = Маршрут...
radio-crew-altitude = Высота...
radio-crew-pattern = Способ атаки...
radio-crew-next-waypoint = Следующий ППМ
radio-crew-prev-waypoint = Предыдущий ППМ
radio-crew-direct-primary = Иди прямо на основную цель
radio-crew-direct-secondary = Иди прямо на запасную цель
radio-crew-home = Веди нас домой
radio-crew-orbit = Встань в круг здесь
radio-crew-noe = Снижайся до NOE
radio-crew-low = Иди на малую высоту
radio-crew-medium = Иди на среднюю высоту
radio-crew-high = Иди на большую высоту
radio-crew-level = Атака с горизонта
radio-crew-dive = Атака с пикирования
radio-crew-popup = Атака с горки
radio-crew-laydown = Атака с бреющего
radio-crew-loft = Атака с кабрирования
radio-crew-abort = Прекрати атаку
radio-crew-attack-primary = Атакуй основную цель
radio-crew-attack-secondary = Атакуй запасную цель
radio-crew-engage-air = Атакуй ближайшую воздушную угрозу
radio-crew-engage-ground = Атакуй ближайшую наземную угрозу
radio-crew-hold-fire = Огонь не открывать
radio-crew-resume = Продолжай

## The AI pilot's answers and calls

crew-ack-waypoint = Понял, иду на ППМ { $waypoint }
crew-ack-direct-primary = Понял, прямо на основную цель
crew-ack-direct-secondary = Понял, прямо на запасную цель
crew-ack-home = Понял, идём домой
crew-ack-orbit = Понял, встаю в круг здесь
crew-ack-noe = Понял, снижаемся к самой земле
crew-ack-low = Понял, иду на малую
crew-ack-medium = Понял, набираю среднюю высоту
crew-ack-high = Понял, иду на большую
crew-ack-level = Понял, атака с горизонта
crew-ack-dive = Понял, зайдём с пикирования
crew-ack-popup = Понял, атака с горки
crew-ack-laydown = Понял, сброс с бреющего
crew-ack-loft = Понял, бросаем с кабрирования
crew-ack-abort = Понял, ухожу от цели, возвращаюсь на маршрут
crew-ack-resume = Понял, продолжаю
crew-unable-no-point = Не могу, такой точки на маршруте нет
crew-unable-no-attack = Атака не выполняется
crew-say-reached = ППМ { $waypoint }, дальше по маршруту
crew-say-taking-off = Взлетаем
crew-say-landing = Заходим на посадку
crew-say-run-in = На боевом курсе
crew-say-bombs-away = Сброс, бомбы пошли
crew-say-shrike-away = Пуск, Shrike пошёл
crew-say-again = Сброса нет, захожу повторно
crew-say-off-target = Ушёл от цели, возвращаюсь на маршрут
crew-say-target-destroyed = Цель уничтожена, возвращаюсь на маршрут
crew-say-engaging = Атакую противника
crew-say-fox-one = Пуск, радийная
crew-say-fox-two = Пуск, тепловая
crew-say-fox-three = Пуск, активная
crew-say-break-left = Ракета, манёвр влево
crew-say-break-right = Ракета, манёвр вправо
crew-say-rolling-in = Ввожу в пикирование
crew-say-popping-up = Горка
crew-say-pulling-up = Вывожу

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Понял, работаю по основной цели
crew-ack-attack-secondary = Понял, работаю по запасной цели
crew-ack-engage-air = Понял, противник на { $clock } часов, дальность { $miles } миль
crew-ack-engage-ground = Понял, угроза на { $clock } часов, дальность { $miles } миль
crew-ack-hold-fire = Огонь не открываю
crew-unable-primary-done = Основная цель уже отработана
crew-unable-secondary-done = Запасная цель уже отработана
crew-unable-no-bandit = Противника на экране нет
crew-unable-no-threat = Наземных угроз не вижу
crew-say-designated = Цель обозначена, на { $clock } часов, дальность { $miles } миль
crew-say-locked = Захват, на { $clock } часов, дальность { $miles } миль
crew-say-primary-destroyed = Основная цель уничтожена
crew-say-secondary-destroyed = Запасная цель уничтожена
crew-say-splash = Сбил
crew-say-threat-destroyed = Цель уничтожена
crew-say-good-kill = Цель сбита
crew-say-good-hits = Хорошие попадания
wing-say-splash = Сбил, отличный выстрел, ведущий
wing-say-good-hits = Хорошие попадания, ведущий
crew-say-resuming = Продолжаю
crew-say-rifle = Пуск
crew-say-guns = Пушка
crew-say-winchester = Пусто
crew-say-no-gimbal = Вне углов прокачки, доверни влево
crew-say-bandit = Противник, на { $clock } часов, дальность { $miles } миль
crew-say-spike = Облучение, { $label }, на { $clock } часов
crew-say-launch = Пуск ракеты, на { $clock } часов
crew-say-contact = Контакт, на { $clock } часов, дальность { $miles } миль, запрашиваю
crew-say-friendly = По IFF свой, бросаю его
