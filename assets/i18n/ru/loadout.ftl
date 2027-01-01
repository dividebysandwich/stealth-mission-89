# Редактор вооружения (src/loadout.rs). Названия оружия настоящие, без перевода.

loadout-none = Нет
loadout-briefed = ПО БРИФИНГУ
    .facts = Подвеска, предусмотренная брифингом миссии
loadout-own = Ваше собственное вооружение: оно вернётся в следующих миссиях такого типа на этом самолёте. { loadout-briefed } возвращает вооружение миссии.
loadout-clear = ОЧИСТИТЬ
    .facts = Все точки подвески пусты
loadout-sync = СИНХР. ЗВЕНО
    .facts = Остальные в этой миссии, ещё находящиеся на брифинге, получают этот самолёт и это вооружение
loadout-synced = Самолёт и вооружение от { $name }, планировщика миссии
loadout-done = ГОТОВО
loadout-no-hardpoints = Нет точек подвески
loadout-no-stores = Этот летательный аппарат не несёт подвески
loadout-fantasy = Нет на настоящем самолёте
loadout-empty = Пусто
loadout-out-of-stock = Нет на складе для этой миссии
loadout-mirror = Одинаково с обеих сторон
    .facts = Также загружает: { $station }
loadout-stores = Подвеска
loadout-stations = Точки подвески
loadout-click-drawing = Или щёлкните точку на схеме
loadout-needs-equipment = Миссии нужна камера или специальное оборудование

## Назначение каждого оружия (типы оружия от 0 до 20)

# AIM-9M Sidewinder
weapon-role-0 = «Воздух-воздух», ИК-наведение, малая дальность
# AIM-120A AMRAAM
weapon-role-1 = «Воздух-воздух», радиолокационное наведение, средняя дальность
# AGM-88A HARM
weapon-role-2 = Противорадиолокационная ракета: радары и позиции SAM
# Penguin 3 ASM
weapon-role-3 = Противокорабельная ракета
# AGM-84A Harpoon
weapon-role-4 = Противокорабельная ракета большой дальности
# AGM-65 Maverick
weapon-role-5 = Ракета с телевизионным наведением: техника, бункеры, здания
# GBU-12 Paveway
weapon-role-6 = Управляемая авиабомба с лазерным наведением: защищённые цели
# Mk 20 Rockeye
weapon-role-7 = Кассетная бомба: незащищённые и площадные цели
# Durandal
weapon-role-8 = Бетонобойная бомба для разрушения ВПП
# Mk 82 LDGP
weapon-role-9 = Свободнопадающая бомба 500 lb
# Mk 82 Snakeye
weapon-role-10 = Тормозная бомба 500 lb для сброса с малой высоты
# Mk 20 Rockeye II
weapon-role-11 = Кассетная бомба: бронетехника и площадные цели
# Mk 122 Fireye
weapon-role-12 = Зажигательная бомба
# CBU-72 FAE
weapon-role-13 = Объёмно-детонирующая бомба: площадные цели
# Mk 35 incendiary
weapon-role-14 = Зажигательная кассетная бомба
# ISCB-1 mines
weapon-role-15 = Мины для минирования местности
# IR/optical camera
weapon-role-16 = Разведывательная съёмка цели
# 1900 lb fuel tank
weapon-role-17 = Дополнительное топливо, перекачивается до сброса бака
# Special cargo
weapon-role-18 = Снабжение или груз для миссии
# 20 mm cannon
weapon-role-19 = Пушка (не подвеска)
# AGM-114 Hellfire
weapon-role-20 = Противотанковая ракета с лазерным наведением: летит туда, куда смотрит прицельный контейнер

## Применение каждого оружия (дальности в км HUD, высоты в футах)

employment-0 = Дальность: 1-12 км, больше на встречном курсе
employment-1 = Дальность: 1-38 км, больше на встречном курсе
employment-2 =
    Дальность: 9-50 км
    Пуск: 5 000-20 000 ft
employment-3 =
    Дальность: 6-14 км (классическое наведение: 13-14 км)
    Пуск: 100-500 ft
employment-4 =
    Дальность: 6-41 км
    Пуск: 2 000-5 000 ft
employment-5 =
    Дальность: 5-10 км
    Пуск: 2 000-5 000 ft
employment-6 =
    Дальность: от 1,5 км до 2,5 высоты, LOCK горит постоянно (14 км с 15 000 ft, 18 км с 25 000 ft)
    Сброс: 15 000-25 000 ft
employment-8 =
    Дальность: 0,9-1,3 км до ВПП
    Сброс: 200-500 ft
employment-9 =
    Дальность: 5-11 км до цели
    Сброс: 3 000-20 000 ft
employment-12 =
    Дальность: 0,9-2,2 км до цели
    Сброс: 100-500 ft
employment-16 = Дальность: съёмка с 2-8 км (чем больше противников, тем ближе), нос на цель
employment-18 = Дальность: сброс по команде «Drop supplies now», не далее 4 км от зоны выброски
employment-20 =
    Дальность: 4-8 км
    Пуск: 2 000-3 000 ft
employment-guided-cluster =
    Дальность: от 1,5 км до 2,5 высоты, LOCK горит постоянно (3,7 км с 3 000 ft, 6 км с 5 000 ft)
    Сброс: 3 000-5 000 ft
employment-medium-retarded =
    Дальность: 1,1-1,6 км до цели
    Сброс: 300-1 000 ft
employment-low-retarded =
    Дальность: 0,9-1,3 км до цели
    Сброс: 200-500 ft

## Точки подвески

hardpoint-left-bay = Левый отсек
hardpoint-right-bay = Правый отсек
hardpoint-left-wing-bay = Отсек левого крыла
hardpoint-right-wing-bay = Отсек правого крыла
hardpoint-station-1-left-wingtip = Точка 1, законцовка левого крыла
hardpoint-station-2-left-outer-wing = Точка 2, левое крыло, внешняя
hardpoint-station-3-left-wing = Точка 3, левое крыло
hardpoint-station-4-left-inner-wing = Точка 4, левое крыло, внутренняя
hardpoint-station-5-centreline = Точка 5, подфюзеляжная
hardpoint-station-6-right-inner-wing = Точка 6, правое крыло, внутренняя
hardpoint-station-7-right-wing = Точка 7, правое крыло
hardpoint-station-8-right-outer-wing = Точка 8, правое крыло, внешняя
hardpoint-station-9-right-wingtip = Точка 9, законцовка правого крыла
hardpoint-station-1-left-wingtip-rail = Точка 1, направляющая на левой законцовке
hardpoint-station-2-left-outer-pylon = Точка 2, левый внешний пилон
hardpoint-station-3-left-inner-pylon = Точка 3, левый внутренний пилон
hardpoint-station-4-right-inner-pylon = Точка 4, правый внутренний пилон
hardpoint-station-5-right-outer-pylon = Точка 5, правый внешний пилон
hardpoint-station-6-right-wingtip-rail = Точка 6, направляющая на правой законцовке
hardpoint-tornado-left-wing-rail = Левое крыло, направляющая Sidewinder
hardpoint-tornado-left-wing-pylon = Пилон левого крыла
hardpoint-tornado-left-shoulder-forward = Левое «плечо», передняя
hardpoint-tornado-left-shoulder-aft = Левое «плечо», задняя
hardpoint-tornado-right-shoulder-aft = Правое «плечо», задняя
hardpoint-tornado-right-shoulder-forward = Правое «плечо», передняя
hardpoint-tornado-right-wing-pylon = Пилон правого крыла
hardpoint-tornado-right-wing-rail = Правое крыло, направляющая Sidewinder
hardpoint-a10-1-left-outer-wing = Точка 1, левое крыло, внешняя
hardpoint-a10-2-left-wing = Точка 2, левое крыло
hardpoint-a10-3-left-wing = Точка 3, левое крыло
hardpoint-a10-4-left-centre-wing = Точка 4, левое крыло, центральная
hardpoint-a10-5-left-fuselage = Точка 5, левая сторона фюзеляжа
hardpoint-a10-6-centreline = Точка 6, подфюзеляжная
hardpoint-a10-7-right-fuselage = Точка 7, правая сторона фюзеляжа
hardpoint-a10-8-right-centre-wing = Точка 8, правое крыло, центральная
hardpoint-a10-9-right-wing = Точка 9, правое крыло
hardpoint-a10-10-right-wing = Точка 10, правое крыло
hardpoint-a10-11-right-outer-wing = Точка 11, правое крыло, внешняя
hardpoint-av8b-1-left-rail = Точка 1, левая направляющая Sidewinder
hardpoint-av8b-3-left-middle-wing = Точка 3, левое крыло, середина
hardpoint-av8b-4-left-inboard-wing = Точка 4, левое крыло, у фюзеляжа
hardpoint-av8b-6-right-inboard-wing = Точка 6, правое крыло, у фюзеляжа
hardpoint-av8b-7-right-middle-wing = Точка 7, правое крыло, середина
hardpoint-av8b-9-right-rail = Точка 9, правая направляющая Sidewinder
hardpoint-f22-left-side-bay = Левый боковой отсек (Sidewinder)
hardpoint-f22-left-main-bay = Главный отсек, левая половина
hardpoint-f22-right-main-bay = Главный отсек, правая половина
hardpoint-f22-right-side-bay = Правый боковой отсек (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Точка 4, левый отсек, внешняя
hardpoint-f35c-5-left-inner-bay = Точка 5, левый отсек, внутренняя (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Точка 7, правый отсек, внутренняя (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Точка 8, правый отсек, внешняя
hardpoint-fa18e-8-right-inner-wing = Точка 8, правое крыло, внутренняя
hardpoint-fa18e-10-right-outer-wing = Точка 10, правое крыло, внешняя
hardpoint-fa18e-11-right-wingtip = Точка 11, законцовка правого крыла
hardpoint-a6-1-left-outer-wing = Точка 1, левое крыло, внешняя
hardpoint-a6-2-left-inner-wing = Точка 2, левое крыло, внутренняя
hardpoint-a6-4-right-inner-wing = Точка 4, правое крыло, внутренняя
hardpoint-a6-5-right-outer-wing = Точка 5, правое крыло, внешняя
hardpoint-f14-1a-left-shoulder = Точка 1A, левая плечевая направляющая
hardpoint-f14-1b-left-glove = Точка 1B, левый пилон наплыва крыла
hardpoint-f14-2-left-nacelle = Точка 2, левая мотогондола
hardpoint-f14-3-left-front-tunnel = Точка 3, передний тоннель, слева
hardpoint-f14-4-left-rear-tunnel = Точка 4, задний тоннель, слева
hardpoint-f14-5-right-rear-tunnel = Точка 5, задний тоннель, справа
hardpoint-f14-6-right-front-tunnel = Точка 6, передний тоннель, справа
hardpoint-f14-7-right-nacelle = Точка 7, правая мотогондола
hardpoint-f14-8b-right-glove = Точка 8B, правый пилон наплыва крыла
hardpoint-f14-8a-right-shoulder = Точка 8A, правая плечевая направляющая
hardpoint-f111-3a-left-rail = Точка 3A, левая направляющая Sidewinder
hardpoint-f111-3-left-outer-wing = Точка 3, левое крыло, внешняя
hardpoint-f111-4-left-inner-wing = Точка 4, левое крыло, внутренняя
hardpoint-f111-5-right-inner-wing = Точка 5, правое крыло, внутренняя
hardpoint-f111-6-right-outer-wing = Точка 6, правое крыло, внешняя
hardpoint-f111-6a-right-rail = Точка 6A, правая направляющая Sidewinder
hardpoint-f4-1-left-outboard = Точка 1, левый внешний пилон
hardpoint-f4-2a-left-outer-rail = Точка 2A, левая внешняя направляющая Sidewinder
hardpoint-f4-2-left-inboard = Точка 2, левый внутренний пилон
hardpoint-f4-2b-left-inner-rail = Точка 2B, левая внутренняя направляющая Sidewinder
hardpoint-f4-3-left-forward-well = Точка 3, левая передняя ниша Sparrow
hardpoint-f4-4-left-aft-well = Точка 4, левая задняя ниша Sparrow
hardpoint-f4-5-centreline = Точка 5, подфюзеляжная
hardpoint-f4-6-right-aft-well = Точка 6, правая задняя ниша Sparrow
hardpoint-f4-7-right-forward-well = Точка 7, правая передняя ниша Sparrow
hardpoint-f4-8b-right-inner-rail = Точка 8B, правая внутренняя направляющая Sidewinder
hardpoint-f4-8-right-inboard = Точка 8, правый внутренний пилон
hardpoint-f4-8a-right-outer-rail = Точка 8A, правая внешняя направляющая Sidewinder
hardpoint-f4-9-right-outboard = Точка 9, правый внешний пилон
hardpoint-f15e-2a-left-outer-rail = Точка 2A, левая внешняя направляющая ракеты
hardpoint-f15e-2-left-wing = Точка 2, левый крыльевой пилон
hardpoint-f15e-2b-left-inner-rail = Точка 2B, левая внутренняя направляющая ракеты
hardpoint-f15e-lcft-outer = Левый конформный бак, внешний ряд
hardpoint-f15e-lcft-inner = Левый конформный бак, внутренний ряд
hardpoint-f15e-3c-left-forward-cft = Точка 3C, левый конформный бак, передняя ракета
hardpoint-f15e-4c-left-aft-cft = Точка 4C, левый конформный бак, задняя ракета
hardpoint-f15e-7c-right-aft-cft = Точка 7C, правый конформный бак, задняя ракета
hardpoint-f15e-6c-right-forward-cft = Точка 6C, правый конформный бак, передняя ракета
hardpoint-f15e-rcft-inner = Правый конформный бак, внутренний ряд
hardpoint-f15e-rcft-outer = Правый конформный бак, внешний ряд
hardpoint-f15e-8b-right-inner-rail = Точка 8B, правая внутренняя направляющая ракеты
hardpoint-f15e-8-right-wing = Точка 8, правый крыльевой пилон
hardpoint-f15e-8a-right-outer-rail = Точка 8A, правая внешняя направляющая ракеты
hardpoint-c5-hold = Грузовой отсек (поддоны для сброса)
hardpoint-ch47-cabin = Кабина (десантники)
weapon-role-21 = Воздух-воздух, ИК-наведение, очень малая дальность
employment-21 = Дальность: 1-6 км, больше при атаке в лоб
loadout-none-in-stock = (нет на складе)
loadout-empties = Освобождает станцию { $stations } при загрузке
loadout-empties-two = Освобождает станции { $first } и { $second } при загрузке
hardpoint-oh58-left-pylon = Левый пилон вооружения
hardpoint-oh58-right-pylon = Правый пилон вооружения
hardpoint-mh60r-left-outer = Левый внешний узел подвески (пусковая установка Hellfire)
hardpoint-mh60r-left-inner = Левый внутренний узел подвески
hardpoint-mh60r-right-inner = Правый внутренний узел подвески
hardpoint-typhoon-5-left-front-fuselage = Точка 5, левая сторона фюзеляжа, спереди
hardpoint-typhoon-6-left-rear-fuselage = Точка 6, левая сторона фюзеляжа, сзади
hardpoint-typhoon-7-centreline = Точка 7, подфюзеляжная
hardpoint-typhoon-8-right-rear-fuselage = Точка 8, правая сторона фюзеляжа, сзади
hardpoint-typhoon-9-right-front-fuselage = Точка 9, правая сторона фюзеляжа, спереди
hardpoint-typhoon-10-right-inner-wing = Точка 10, правое крыло, внутренняя
hardpoint-typhoon-11-right-wing = Точка 11, правое крыло
hardpoint-typhoon-12-right-wing = Точка 12, правое крыло
hardpoint-typhoon-13-right-outer-wing = Точка 13, правое крыло, внешняя
weapon-role-22 = Пулемётный контейнер: стреляет как пушка, вдоль носа
employment-22 = Дальность: до 1,5 км, 500 патронов на контейнер
weapon-role-23 = Боеприпас с сенсорным взрывателем: сорок скитов стреляют вниз по технике
employment-23 =
    Наводится на точку, отмеченную прицельным контейнером при сбросе
    Сброс: выше высоты раскрытия на странице SMS (500-3000 ft)
weapon-role-24 = Лёгкая торпеда: спускается на парашюте, ищет под водой и наводится на подлодку
employment-24 =
    Программируется на странице WPN оператора датчиков: курс, задержка включения, схема поиска
    Сброс: над водой, ниже 300 ft и 100 kt
weapon-role-25 = Ракета для ударов по наземным целям с дальней дистанции: летит к цели, затем пилот наводит её по изображению головки
employment-25 =
    Программируется на странице SLAM: высота полёта, дальность включения головки, основная или запасная цель
    Дальность: до 250 км, четыре в полёте одновременно
weapon-role-26 = Планирующая бомба: планирует к заданной точке; дальность растёт с высотой и скоростью сброса
employment-26 =
    Наводится на точку контейнера или наземный захват, иначе на основную цель
    Дальность: около 20 км с малой высоты, до 130 км с большой; ПВО может её сбить
weapon-role-27 = Авиационная ловушка: летит в зону ПВО с сигнатурой самолёта и отвлекает её ракеты
employment-27 =
    Летит к заданной точке, затем прямо до 10 минут
    Безвредна для целей
weapon-role-28 = Десантники: группа солдат для выброски над местом, которое они займут
employment-28 =
    Через двери C-5 (две группы) или рампу CH-47 (одна группа) над площадкой приземления
    Прыжок от 500 до 1500 ft над землёй, медленнее 150 kt; бо́льшая часть группы должна приземлиться в зоне
weapon-role-29 = Тактический контейнер помех: сокращает подавляемые радары до их дальности прожига
employment-29 =
    Настраивается на странице JAM: для каждого контейнера радар или сектор, вкл. или выкл.
    Постановка помех делает тебя заметным издалека
weapon-role-30 = Контейнер для ударов по аэродромам: раскладывает на парашютах бетонобойные суббоеприпасы и противотанковые мины полосой 500 м
employment-30 =
    Остаётся на пилоне и сбрасывает две секунды; летите горизонтально и низко над целью
    С высоты не более 1000 ft над землёй; три воронки закрывают полосу, мины ждут технику
weapon-role-31 = Неуправляемые 70-мм ракеты в блоке: парами или залпами по технике и живой силе на открытой местности
employment-31 =
    Целься ракетным прицелом (CCIP): он показывает, куда упадёт ракета, пущенная сейчас
    Нажми для пары, держи для залпа; лучше всего с пологого пикирования ближе 4 km
weapon-role-32 = Управляемые лазером 70-мм ракеты: каждая наводится на лазерное пятно прицельного контейнера
employment-32 =
    Наведи прицельный контейнер на цель и стреляй по оси; ракеты довернут на пятно
    До 6 km; держи контейнер на цели до попадания
weapon-role-33 = Свободнопадающая бомба 1000 lb
weapon-role-34 = Свободнопадающая бомба 2000 lb
weapon-role-35 = Противорадиолокационная ракета: радары и позиции SAM, на малой дальности
employment-35 =
    Дальность: 9-20 км
    Пуск: 3 000-10 000 ft
weapon-role-36 = Неуправляемые 127-мм ракеты в блоке: парами или залпами по технике и живой силе на открытой местности
employment-36 =
    Целься ракетным прицелом (CCIP): он показывает, куда упадёт ракета, пущенная сейчас
    Нажми для пары, держи для залпа; лучше всего с пологого пикирования ближе 6 km
weapon-role-37 = Противорадиолокационная ракета на базе Sidewinder: радары и позиции SAM, с вертолёта или с малой высоты
employment-37 =
    Дальность: 1-10 км
    Ниже 1 000 ft она делает горку и пикирует на радар сверху
# AIM-54C Phoenix
weapon-role-38 = «Воздух-воздух», радиолокационное наведение, большая дальность: до шести целей сразу
employment-38 =
    Дальность: 2-76 км, больше на встречном курсе
    Радар ведёт её по трассе цели; своя ГСН с 10 морских миль (PH ACT: сразу с направляющей)
# AIM-7M Sparrow
weapon-role-39 = «Воздух-воздух», полуактивное радиолокационное самонаведение, средняя дальность
employment-39 =
    Дальность: 1-31 км, больше на встречном курсе
    Держите радар в сопровождении одной цели до попадания
# AIM-174B
weapon-role-40 = «Воздух-воздух», радиолокационное наведение, большая дальность
employment-40 = Дальность: 3-112 км, больше на встречном курсе
# ALARM
weapon-role-41 = Противорадиолокационная ракета с режимом ожидания: радары и позиции SAM
employment-41 =
    Дальность: 9-32 km по захваченному радару
    Иначе набирает высоту над точкой, 30 s висит на парашюте и пикирует на радар, включившийся внизу
# MICA IR
weapon-role-42 = «Воздух-воздух», ИК-наведение, средняя дальность
employment-42 = Дальность: 1-22 км, больше на встречном курсе
# MICA EM
weapon-role-43 = «Воздух-воздух», радиолокационное наведение, средняя дальность
employment-43 = Дальность: 1-36 км, больше на встречном курсе
# AASM Hammer
weapon-role-44 = Планирующая бомба: планирует к заданной точке; дальность растёт с высотой и скоростью сброса
employment-44 =
    Наводится на точку контейнера или наземный захват, иначе на основную цель
    Дальность: около 14 км с малой высоты, до 55 км с большой; ПВО может её сбить
# Meteor
weapon-role-45 = «Воздух-воздух», радиолокационное наведение, большая дальность
employment-45 = Дальность: 1-72 км, больше на встречном курсе
# ASRAAM
weapon-role-46 = «Воздух-воздух», ИК-наведение, малая дальность
employment-46 = Дальность: 1-27 км, больше на встречном курсе
loadout-wingmen = ВЕДОМЫЕ
    .facts = От 1 до 3 ведомых ИИ на таком же самолёте с тем же вооружением взлетают за вами с интервалом (или пристраиваются в воздухе) и летят клином; радиоменю ({ KEY("RadioMenu") }) отдаёт им команды

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Сбор разведданных о цели, сопровождаемой DLIR
employment-sigint =
    Выберите SIGINT POD; Enter включает и выключает сбор.
    Откройте отсек и держите цель разведки захваченной в DLIR, в пределах дальности сбора.
    Маскировка, память, потеря сопровождения, погода и закрытые створки приостанавливают сбор; прогресс сохраняется для каждой цели.
    Нужные дальность и время зависят от сложности; прогресс показан на среднем MFD.
