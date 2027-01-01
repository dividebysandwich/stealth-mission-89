# Собствени мисии: точката СОБСТВЕНА МИСИЯ в главното меню, списъкът с мисиите на играча и
# редакторът на мисии (src/custom_mission/), както и брифингът на собствена мисия
# (crates/stealth-mission/src/custom.rs).

## Главно меню

menu-custom-mission = СОБСТВЕНА МИСИЯ
    .facts =
        Мисии, които сами създавате в редактора на мисии
        Разположете единиците, задайте маршрутите им, изберете целите
        Запазвайте, експортирайте и импортирайте ги като файлове

## Списъкът

cust-list-note = ВАШИТЕ МИСИИ
cust-none = Все още няма собствени мисии. Натиснете НОВА, за да създадете една.
cust-unnamed = (без име)
cust-row = { $theater } · { $date } { $time } · единици: { $units }
cust-row-issues = { $count ->
    [one] { $count } нещо за поправяне преди полета
   *[other] { $count } неща за поправяне преди полета
}
cust-unreadable = Не може да се прочете: { $error }
cust-new = НОВА
    .facts =
        Нова мисия в редактора
cust-edit = РЕДАКТИРАНЕ
    .facts =
        Отваря мисията в редактора
cust-copy = КОПИРАНЕ
    .facts =
        Запазва копие на мисията под ново име
cust-delete = ИЗТРИЙ
    .facts =
        Изтрива мисията (първо пита)
cust-delete-confirm = НАИСТИНА ИЗТРИЙ
cust-export = ЕКСПОРТ
    .facts =
        Записва мисията във файл JSON за споделяне
cust-import = ИМПОРТ
    .facts =
        Чете мисия от файл JSON
        На компютъра: от папката с експорти или пуснете файл върху прозореца
cust-fly = ПОЛЕТ
    .facts =
        Изпълнява мисията
    .issues = Първо поправете това, което редакторът изброява
cust-exported = Експортирано в { $path }
cust-downloaded = Експортирано: браузърът запазва файла
cust-copied = Копирано в клипборда
cust-import-none = Няма файлове JSON за импорт в { $path }
cust-import-pick = Изберете файл за импорт:
cust-paste = Поставете JSON на мисията:
cust-imported = Импортирано: „{ $name }“
cust-import-failed = Неуспешен импорт: { $error }

## Редакторът

cust-editor = РЕДАКТОР НА МИСИИ
cust-unsaved = НЕЗАПАЗЕНА
cust-name = Име
    .hint = Име на мисията
cust-save = ЗАПАЗВАНЕ
    .facts =
        Запазва мисията сред вашите мисии
    .unnamed = Първо дайте име на мисията
cust-saved = Запазено
cust-leave-unsaved = Мисията има незапазени промени.
cust-leave = ИЗХОД БЕЗ ЗАПАЗВАНЕ
cust-theater-clears = Друг театър или епоха премахва единиците, страните на летищата и целите.
cust-change-theater = СМЯНА
cust-page-mission = МИСИЯ
cust-page-units = ЕДИНИЦИ
cust-date = Дата
cust-year = Г
cust-month = М
cust-day = Д
cust-defences = Отбрана на театъра
    .switch = ОТБРАНА НА ТЕАТЪРА
    .facts =
        Собствените позиции SAM на театъра и оръдията около местата на противника
        Всяка позиция на страната на най-близкото летище
cust-briefing = Брифинг
    .hint = Какво научава пилотът преди полета
cust-help-mission = Тук задайте театъра, датата и времето, после разположете единиците на страницата ЕДИНИЦИ. Щракнете върху летище на картата, за да зададете страната му.
cust-blue = СИНИ
cust-red = ЧЕРВЕНИ
cust-cat-player = Вашият самолет
cust-cat-aircraft = Самолети
cust-cat-helicopters = Хеликоптери
cust-cat-air-defence = Противовъздушна отбрана
cust-cat-armour = Бронетехника
cust-cat-ships = Кораби
cust-cat-structures = Сгради
cust-player-placed = Вашият самолет вече е разположен: вторият трябва да се махне.
cust-other-side-types = Типовете на другата страна:
cust-battery = Батарея { $system }
cust-red-sam-sites = Батарея от този списък може да стои навсякъде, с пусковите си установки около радара. Собствените ЗРК на театъра също могат да се включат: щракнете върху обект на картата.
cust-help-place = Щракнете върху картата, за да я разположите.
cust-help-units = Изберете единица, после щракнете върху картата, за да я разположите.
cust-in-water = Това е във водата: мястото му е на сушата.
cust-ship-aground = Този кораб или част от маршрута му е на суша: корабите се нуждаят от вода.
cust-help-route = Щраквайте върху картата, за да добавяте waypoint-и. ESC за край.
cust-help-pick = Щракнете върху целта на картата.
cust-help-select = Щракнете върху единица, летище, позиция SAM или място на картата. Влачете единиците и waypoint-ите, за да ги местите.
cust-nothing-selected = Нищо не е избрано
cust-primary = ОСНОВНА
cust-secondary-optional = ВТОРИЧНА (ПО ИЗБОР)
cust-defend = ЗАЩИТА
    .facts =
        Трябва да оцелее, а не да бъде унищожена
        Изпълнено след тези минути или щом нападателите ги няма
cust-defend-row = Защитете: { $target } ({ $minutes } min)
cust-target = Цел
cust-owner = Страна
cust-sam-site = Позиция SAM
cust-place = Място
cust-sam-radar = Система SAM
cust-site-off = Изключена
cust-site-theater = Според театъра
cust-site-help = В началото на мисията тук стои вражеска позиция от тази система.
cust-player-unit = Вашият самолет
cust-side = Страна
cust-type = Тип
cust-waiting-soldier = Анимация на войника
cust-soldier-lookout = 1. Оглежда хоризонта
cust-soldier-kneeling = 2. На коляно, маха
cust-soldier-waving = 3. Прав, маха
cust-cat-rescue = Спасяване
cust-soldier = Чакащ войник
cust-soldier-placed = Войникът е поставен: мисията има само един.
cust-soldier-help = Наш войник за прибиране: кацнете с хеликоптер на по-малко от 40 m от него и стойте неподвижно 10 секунди.
cust-soldier-only-target = Прибирането му е единствената цел на мисията.
cust-issue-two-soldiers = само един войник може да чака прибиране
cust-issue-soldier-target = войникът трябва да е единствената цел
cust-issue-soldier-settings = изтрийте войника и го поставете отново
cust-issue-soldier-helicopter = за прибирането на войника е нужен хеликоптер
cust-aircraft = Самолет
cust-count = самолети
cust-wingmen = водени
cust-vehicles = машини
cust-start = Старт
cust-start-air = ВЪВ ВЪЗДУХА
cust-start-ground = ЛЕТИЩЕ
cust-start-carrier = САМОЛЕТОНОСАЧ
cust-starts-at = Тръгва от: { $base }
cust-snap-other = Там няма база на неговата страна: тръгва от базата на другата страна.
cust-snap-none = Няма такава база в театъра: започва във въздуха.
cust-heading = Курс
cust-delay = Тръгва след
cust-route = Маршрут
cust-add-waypoints = ДОБАВЯНЕ НА WAYPOINT-И
    .facts =
        После щраквайте върху картата, за да добавяте waypoint-и
        Влачете waypoint-ите, за да ги местите, десен клик премахва един
cust-adding-waypoints = КРАЙ НА ДОБАВЯНЕТО
cust-loop = ЦИКЪЛ
    .facts =
        След последния waypoint лети (кара) отново по маршрута
cust-action-continue = Продължаване
cust-action-attack = Атака
cust-action-cap = CAP
cust-action-armed-recon = Въоръжено разузнаване
cust-action-sead = SEAD
cust-action-hold = Изчакване
cust-action-land = Кацане
cust-remove-waypoint = Премахване на waypoint-а
cust-no-target = Все още няма цел
cust-pick = ИЗБОР
cust-lands-at = Каца на: { $base }
cust-altitude = Височина
cust-delete-unit = ИЗТРИЙ ЕДИНИЦАТА
cust-ready = Готова за полет.
cust-issues = За поправяне:
cust-issue-no-player = разположете своя самолет (ЕДИНИЦИ, Вашият самолет)
cust-issue-two-players = само един самолет може да е ваш
cust-issue-no-primary = изберете основна цел
cust-issue-missing-target = една цел е изчезнала
cust-issue-no-base = { $unit }: няма база, от която да тръгне
cust-issue-enemy-base = { $unit }: тръгва от базата на другата страна
cust-issue-player-loop = вашият маршрут не може да е цикъл
cust-issue-theater = непознат театър
cust-zoom-in = Приближаване
cust-zoom-out = Отдалечаване
cust-zoom-fit = Целият театър

## Брифингът

cust-briefing-title = Собствена мисия
cust-briefing-none = Няма
cust-briefing-primary = Унищожете: { $targets }
cust-briefing-secondary = Вторични: { $targets }
cust-briefing-defend = Защитете: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Очакват се вражески ударни самолети над { $place }. Удържте небето над него, докато бъдат отблъснати: и един пробил може да го извади от строя.
scen-intercept = Ранното предупреждение съобщава: { $aircraft } летят към { $place }. Свалете ги, преди да стигнат.
scen-escorted = Ескортират ги изтребители.
scen-cas-column = Вражеска колона от { $count } бронирани машини се движи близо до { $place }. Открийте я и я унищожете.
scen-cas-group = Вражески бронирани машини ({ $count }) са се събрали около { $place }. Унищожете ги, преди да продължат.
scen-armour = { $count } бронирани машини край { $place }
