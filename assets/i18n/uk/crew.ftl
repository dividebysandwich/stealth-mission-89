## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Екіпаж
crew-name-pilot = Пілот
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Стрілець

## The menu's lines: what the player says

radio-crew-route = Маршрут...
radio-crew-altitude = Висота...
radio-crew-pattern = Спосіб атаки...
radio-crew-next-waypoint = Наступний waypoint
radio-crew-prev-waypoint = Попередній waypoint
radio-crew-direct-primary = Прямо на основну ціль
radio-crew-direct-secondary = Прямо на додаткову ціль
radio-crew-home = Веди нас додому
radio-crew-orbit = Стань у коло тут
radio-crew-noe = Знижуйся на NOE
radio-crew-low = Іди низько
radio-crew-medium = Іди на середню висоту
radio-crew-high = Іди високо
radio-crew-level = Атака з горизонтального польоту
radio-crew-dive = Атака з пікірування
radio-crew-popup = Атака з гірки
radio-crew-laydown = Атака з бриючого польоту
radio-crew-loft = Атака з кабрування
radio-crew-abort = Припини атаку
radio-crew-attack-primary = Атакуй основну ціль
radio-crew-attack-secondary = Атакуй додаткову ціль
radio-crew-engage-air = Атакуй найближчу повітряну загрозу
radio-crew-engage-ground = Атакуй найближчу наземну загрозу
radio-crew-hold-fire = Не стріляти
radio-crew-resume = Продовжуй

## The AI pilot's answers and calls

crew-ack-waypoint = Зрозумів, іду на waypoint { $waypoint }
crew-ack-direct-primary = Зрозумів, прямо на основну ціль
crew-ack-direct-secondary = Зрозумів, прямо на додаткову ціль
crew-ack-home = Зрозумів, ідемо додому
crew-ack-orbit = Зрозумів, стаю в коло тут
crew-ack-noe = Зрозумів, знижуюсь до гранично малої
crew-ack-low = Зрозумів, іду низько
crew-ack-medium = Зрозумів, набираю середню висоту
crew-ack-high = Зрозумів, іду високо
crew-ack-level = Зрозумів, атака з горизонтального польоту
crew-ack-dive = Зрозумів, атакуємо з пікірування
crew-ack-popup = Зрозумів, атака з гірки
crew-ack-laydown = Зрозумів, скидання з бриючого
crew-ack-loft = Зрозумів, кидаємо з кабрування
crew-ack-abort = Зрозумів, виходжу з атаки, назад на маршрут
crew-ack-resume = Зрозумів, продовжую
crew-unable-no-point = Не можу, такої точки на маршруті немає
crew-unable-no-attack = Атака не виконується
crew-say-reached = Waypoint { $waypoint }, далі за маршрутом
crew-say-taking-off = Злітаю
crew-say-landing = Заходжу на посадку
crew-say-run-in = На бойовому курсі
crew-say-bombs-away = Бомби пішли
crew-say-shrike-away = Shrike пішов
crew-say-again = Скидання не було, заходжу повторно
crew-say-off-target = Вийшов з атаки, назад на маршрут
crew-say-target-destroyed = Ціль знищено, назад на маршрут
crew-say-engaging = Атакую противника
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Ракета, відвертаю вліво
crew-say-break-right = Ракета, відвертаю вправо
crew-say-rolling-in = Заходжу в атаку
crew-say-popping-up = Роблю гірку
crew-say-pulling-up = Виводжу

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Зрозумів, працюю по основній цілі
crew-ack-attack-secondary = Зрозумів, працюю по додатковій цілі
crew-ack-engage-air = Зрозумів, противник на { $clock } годин, { $miles } миль
crew-ack-engage-ground = Зрозумів, загроза на { $clock } годин, { $miles } миль
crew-ack-hold-fire = Вогонь не веду
crew-unable-primary-done = Основну ціль уже уражено
crew-unable-secondary-done = Додаткову ціль уже уражено
crew-unable-no-bandit = Противника на радарі немає
crew-unable-no-threat = Наземної загрози не бачу
crew-say-designated = Ціль позначено, на { $clock } годин, { $miles } миль
crew-say-locked = Захоплення, на { $clock } годин, { $miles } миль
crew-say-primary-destroyed = Основну ціль знищено
crew-say-secondary-destroyed = Додаткову ціль знищено
crew-say-splash = Один збитий
crew-say-threat-destroyed = Ціль знищено
crew-say-good-kill = Ціль збито
crew-say-good-hits = Гарні влучання
wing-say-splash = Один збитий, гарний постріл, ведучий
wing-say-good-hits = Гарні влучання, ведучий
crew-say-resuming = Продовжую
crew-say-rifle = Rifle
crew-say-guns = Гармата
crew-say-winchester = Порожньо
crew-say-no-gimbal = Поза кутами підвісу, довертай вліво
crew-say-bandit = Противник, на { $clock } годин, { $miles } миль
crew-say-spike = Опромінення, { $label }, на { $clock } годин
crew-say-launch = Пуск, на { $clock } годин
crew-say-contact = Контакт, на { $clock } годин, { $miles } миль, запитую
crew-say-friendly = IFF каже свій, облиш його
