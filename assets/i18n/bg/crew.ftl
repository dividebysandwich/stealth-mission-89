## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Екипаж
crew-name-pilot = Пилот
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Стрелец

## The menu's lines: what the player says

radio-crew-route = Маршрут...
radio-crew-altitude = Височина...
radio-crew-pattern = Начин на атака...
radio-crew-next-waypoint = Следващ waypoint
radio-crew-prev-waypoint = Предишен waypoint
radio-crew-direct-primary = Направо към основната цел
radio-crew-direct-secondary = Направо към второстепенната цел
radio-crew-home = Води ни към базата
radio-crew-orbit = Кръжи тук
radio-crew-noe = Свали ни на NOE
radio-crew-low = Слез ниско
radio-crew-medium = Мини на средна височина
radio-crew-high = Качи се високо
radio-crew-level = Атака от хоризонтален полет
radio-crew-dive = Атака с пикиране
radio-crew-popup = Pop-up атака
radio-crew-laydown = Laydown атака
radio-crew-loft = Loft атака
radio-crew-abort = Прекрати атаката
radio-crew-attack-primary = Атакувай основната цел
radio-crew-attack-secondary = Атакувай второстепенната цел
radio-crew-engage-air = Атакувай най-близката въздушна заплаха
radio-crew-engage-ground = Атакувай най-близката наземна заплаха
radio-crew-hold-fire = Не стреляй
radio-crew-resume = Продължи

## The AI pilot's answers and calls

crew-ack-waypoint = Прието, курс към waypoint { $waypoint }
crew-ack-direct-primary = Прието, направо към основната цел
crew-ack-direct-secondary = Прието, направо към второстепенната цел
crew-ack-home = Прието, курс към базата
crew-ack-orbit = Прието, кръжа тук
crew-ack-noe = Прието, слизаме до самата земя
crew-ack-low = Прието, слизам ниско
crew-ack-medium = Прието, набирам до средна височина
crew-ack-high = Прието, качвам се високо
crew-ack-level = Прието, атака от хоризонтален полет
crew-ack-dive = Прието, ще пикираме върху нея
crew-ack-popup = Прието, pop-up атака
crew-ack-laydown = Прието, laydown от малка височина
crew-ack-loft = Прието, ще хвърлим с loft
crew-ack-abort = Прието, излизам от атака, обратно по маршрута
crew-ack-resume = Прието, продължавам
crew-unable-no-point = Невъзможно, няма такава точка по маршрута
crew-unable-no-attack = Няма текуща атака
crew-say-reached = Waypoint { $waypoint }, продължавам по маршрута
crew-say-taking-off = Излитам
crew-say-landing = Заход за кацане
crew-say-run-in = На боен курс към целта
crew-say-bombs-away = Бомбите са пуснати
crew-say-shrike-away = Shrike е пуснат
crew-say-again = Няма пускане, правя нов заход
crew-say-off-target = Излязох от целта, обратно по маршрута
crew-say-target-destroyed = Целта е унищожена, обратно по маршрута
crew-say-engaging = Атакувам противника
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Ракета, отвличам наляво
crew-say-break-right = Ракета, отвличам надясно
crew-say-rolling-in = Влизам в атака
crew-say-popping-up = Набирам за pop-up
crew-say-pulling-up = Изтеглям

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Прието, работя по основната цел
crew-ack-attack-secondary = Прието, работя по второстепенната цел
crew-ack-engage-air = Прието, противник на { $clock } часа, { $miles } мили
crew-ack-engage-ground = Прието, заплаха на { $clock } часа, { $miles } мили
crew-ack-hold-fire = Не стрелям
crew-unable-primary-done = Основната цел е унищожена
crew-unable-secondary-done = Второстепенната цел е унищожена
crew-unable-no-bandit = Няма противник на екрана
crew-unable-no-threat = Не виждам наземна заплаха
crew-say-designated = Целта е указана, { $clock } часа, { $miles } мили
crew-say-locked = Захват, { $clock } часа, { $miles } мили
crew-say-primary-destroyed = Основната цел е унищожена
crew-say-secondary-destroyed = Второстепенната цел е унищожена
crew-say-splash = Splash one
crew-say-threat-destroyed = Целта е унищожена
crew-say-good-kill = Добро сваляне
crew-say-good-hits = Добри попадения
wing-say-splash = Splash one, добър изстрел, водач
wing-say-good-hits = Добри попадения, водач
crew-say-resuming = Продължавам
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Извън обхвата на окачването, завий наляво
crew-say-bandit = Противник, { $clock } часа, { $miles } мили
crew-say-spike = Spike, { $label }, { $clock } часа
crew-say-launch = Пуск, { $clock } часа
crew-say-contact = Контакт, { $clock } часа, { $miles } мили, запитвам
crew-say-friendly = IFF показва свой, оставям го
