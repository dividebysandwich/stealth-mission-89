# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = ВЛАСНА МІСІЯ
    .facts =
        Місії, які ви створюєте самі в редакторі місій
        Розставте юніти, задайте їхні маршрути, оберіть цілі
        Зберігайте, експортуйте та імпортуйте їх як файли

## The list

cust-list-note = ВАШІ МІСІЇ
cust-none = Власних місій ще немає. Натисніть НОВА, щоб створити місію.
cust-unnamed = (без назви)
cust-row = { $theater } · { $date } { $time } · юнітів: { $units }
cust-row-issues = { $count ->
    [one] Перед вильотом треба виправити { $count } пункт
    [few] Перед вильотом треба виправити { $count } пункти
    [many] Перед вильотом треба виправити { $count } пунктів
   *[other] Перед вильотом треба виправити { $count } пункту
}
cust-unreadable = Не вдалося прочитати: { $error }
cust-new = НОВА
    .facts =
        Нова місія в редакторі
cust-edit = ЗМІНИТИ
    .facts =
        Відкриває місію в редакторі
cust-copy = КОПІЮВАТИ
    .facts =
        Зберігає копію місії під новою назвою
cust-delete = ВИДАЛИТИ
    .facts =
        Видаляє місію (спершу запитає)
cust-delete-confirm = ТОЧНО ВИДАЛИТИ
cust-export = ЕКСПОРТ
    .facts =
        Записує місію у файл JSON, щоб поділитися нею
cust-import = ІМПОРТ
    .facts =
        Читає місію з файлу JSON
        На комп'ютері: з теки експорту, або перетягніть файл у вікно
cust-fly = ВИЛІТ
    .facts =
        Починає місію
    .issues = Спершу виправте те, що перелічує редактор
cust-exported = Експортовано до { $path }
cust-downloaded = Експортовано: файл збереже браузер
cust-copied = Скопійовано в буфер обміну
cust-import-none = У { $path } немає файлів JSON для імпорту
cust-import-pick = Оберіть файл для імпорту:
cust-paste = Вставте JSON місії:
cust-imported = Імпортовано: «{ $name }»
cust-import-failed = Не вдалося імпортувати: { $error }

## The editor

cust-editor = РЕДАКТОР МІСІЙ
cust-unsaved = НЕ ЗБЕРЕЖЕНО
cust-name = Назва
    .hint = Назва місії
cust-save = ЗБЕРЕГТИ
    .facts =
        Зберігає місію серед ваших місій
    .unnamed = Спершу дайте місії назву
cust-saved = Збережено
cust-leave-unsaved = У місії є незбережені зміни.
cust-leave = ВИЙТИ БЕЗ ЗБЕРЕЖЕННЯ
cust-theater-clears = Інший театр воєнних дій або епоха прибирає юніти, сторони аеродромів і цілі.
cust-change-theater = ЗМІНИТИ
cust-page-mission = МІСІЯ
cust-page-units = ЮНІТИ
cust-date = Дата
cust-year = Р
cust-month = М
cust-day = Д
cust-defences = ППО театру
    .switch = ППО ТЕАТРУ
    .facts =
        Власні позиції SAM театру та зенітки навколо об'єктів противника
        Кожна позиція на боці найближчого аеродрому
cust-briefing = Брифінг
    .hint = Що пілотові кажуть перед вильотом
cust-help-mission = Задайте тут театр, дату й погоду, потім розставте юніти на сторінці ЮНІТИ. Клацніть аеродром на мапі, щоб задати його сторону.
cust-blue = СИНІ
cust-red = ЧЕРВОНІ
cust-cat-player = Ваш літак
cust-cat-aircraft = Літаки
cust-cat-helicopters = Гелікоптери
cust-cat-air-defence = ППО
cust-cat-armour = Бронетехніка
cust-cat-ships = Кораблі
cust-cat-structures = Будівлі
cust-player-placed = Ваш літак уже розміщено: другий доведеться прибрати.
cust-other-side-types = Типи іншої сторони:
cust-battery = Батарея { $system }
cust-red-sam-sites = Батарея з цього списку може стояти будь-де, пускові установки навколо радара. Власні позиції ЗРК театру теж можна ввімкнути: клацніть одну на карті.
cust-help-place = Клацніть на мапі, щоб розмістити.
cust-help-units = Оберіть юніт, потім клацніть на мапі, щоб розмістити його.
cust-in-water = Це стоїть у воді: його місце на суші.
cust-ship-aground = Цей корабель або частина його маршруту на суші: кораблям потрібна вода.
cust-help-route = Клацайте на мапі, щоб додати точки маршруту. ESC — завершити.
cust-help-pick = Клацніть ціль на мапі.
cust-help-select = Клацніть юніт, аеродром, позицію SAM або населений пункт на мапі. Перетягуйте юніти й точки маршруту, щоб перемістити їх.
cust-nothing-selected = Нічого не вибрано
cust-primary = ОСНОВНА
cust-secondary-optional = ДРУГОРЯДНА (НЕОБОВ'ЯЗКОВО)
cust-defend = ОБОРОНЯТИ
    .facts =
        Ціль має вціліти, а не бути знищеною
        Виконано через стільки хвилин або коли нападників не лишиться
cust-defend-row = Обороняти: { $target } ({ $minutes } min)
cust-target = Ціль
cust-owner = Сторона
cust-sam-site = Позиція SAM
cust-place = Населений пункт
cust-sam-radar = Система SAM
cust-site-off = Вимк.
cust-site-theater = Як у театрі
cust-site-help = На початку місії тут стоїть позиція противника цієї системи.
cust-player-unit = Ваш літак
cust-side = Сторона
cust-type = Тип
cust-waiting-soldier = Анімація солдата
cust-soldier-lookout = 1. Вдивляється в далечінь
cust-soldier-kneeling = 2. Стоїть на коліні й махає
cust-soldier-waving = 3. Стоїть і махає
cust-cat-rescue = Порятунок
cust-soldier = Солдат в очікуванні
cust-soldier-placed = Солдата розміщено: у місії може бути лише один.
cust-soldier-help = Свій солдат, якого треба забрати: посадіть гелікоптер ближче 40 м від нього й стійте нерухомо 10 секунд.
cust-soldier-only-target = Його евакуація є єдиною метою місії.
cust-issue-two-soldiers = на евакуацію може чекати лише один солдат
cust-issue-soldier-target = солдат має бути єдиною метою
cust-issue-soldier-settings = видаліть солдата й розмістіть його знову
cust-issue-soldier-helicopter = щоб забрати солдата, потрібен гелікоптер
cust-aircraft = Літак
cust-count = літаків
cust-wingmen = ведених
cust-vehicles = машин
cust-start = Старт
cust-start-air = У ПОВІТРІ
cust-start-ground = АЕРОДРОМ
cust-start-carrier = АВІАНОСЕЦЬ
cust-starts-at = Старт: { $base }
cust-snap-other = Там немає бази його сторони: він стартує з бази іншої сторони.
cust-snap-none = Такої бази в театрі немає: він стартує в повітрі.
cust-heading = Курс
cust-delay = Старт через
cust-route = Маршрут
cust-add-waypoints = ДОДАТИ ТОЧКИ
    .facts =
        Потім клацайте на мапі, щоб додати точки маршруту
        Перетягуйте точки, щоб перемістити їх, права кнопка видаляє точку
cust-adding-waypoints = ГОТОВО
cust-loop = ПО КОЛУ
    .facts =
        Після останньої точки він знову летить (їде) маршрутом
cust-action-continue = Продовжити
cust-action-attack = Атака
cust-action-cap = CAP
cust-action-armed-recon = Збройна розвідка
cust-action-sead = SEAD
cust-action-hold = Очікування
cust-action-land = Посадка
cust-remove-waypoint = Видалити точку
cust-no-target = Ціль не вибрано
cust-pick = ВИБРАТИ
cust-lands-at = Посадка: { $base }
cust-altitude = Висота
cust-delete-unit = ВИДАЛИТИ ЮНІТ
cust-ready = Готово до вильоту.
cust-issues = Виправити:
cust-issue-no-player = розмістіть свій літак (ЮНІТИ, Ваш літак)
cust-issue-two-players = вашим може бути лише один літак
cust-issue-no-primary = оберіть основну ціль
cust-issue-missing-target = однієї з цілей більше немає
cust-issue-no-base = { $unit }: немає бази для старту
cust-issue-enemy-base = { $unit }: старт з бази іншої сторони
cust-issue-player-loop = ваш маршрут не може йти по колу
cust-issue-theater = невідомий театр
cust-zoom-in = Наблизити
cust-zoom-out = Віддалити
cust-zoom-fit = Увесь театр

## The briefing

cust-briefing-title = Власна місія
cust-briefing-none = Немає
cust-briefing-primary = Знищити: { $targets }
cust-briefing-secondary = Другорядні цілі: { $targets }
cust-briefing-defend = Обороняти: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Очікується наліт ударних літаків противника, ціль: { $place }. Утримуйте небо, доки наліт не відбито: навіть один, що прорветься, може вивести її з ладу.
scen-intercept = Раннє попередження: { $aircraft }, напрямок — { $place }. Збийте їх, доки вони не дійшли.
scen-escorted = Їх супроводжують винищувачі.
scen-cas-column = Колона бронетехніки противника ({ $count }) рухається в районі: { $place }. Знайдіть і знищте її.
scen-cas-group = Бронетехніка противника ({ $count }) зосередилася в районі: { $place }. Знищте її, доки вона не рушила далі.
scen-armour = Бронетехніка ({ $count }), район: { $place }
