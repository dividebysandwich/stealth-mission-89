# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = СВОЯ МИССИЯ
    .facts =
        Миссии, которые вы создаёте сами в редакторе миссий
        Расставьте юниты, задайте их маршруты, выберите цели
        Сохраняйте, экспортируйте и импортируйте их как файлы

## The list

cust-list-note = ВАШИ МИССИИ
cust-none = Своих миссий пока нет. Нажмите НОВАЯ, чтобы создать миссию.
cust-unnamed = (без названия)
cust-row = { $theater } · { $date } { $time } · юнитов: { $units }
cust-row-issues = { $count ->
    [one] Перед вылетом нужно исправить { $count } пункт
    [few] Перед вылетом нужно исправить { $count } пункта
    [many] Перед вылетом нужно исправить { $count } пунктов
   *[other] Перед вылетом нужно исправить { $count } пункта
}
cust-unreadable = Не удалось прочитать: { $error }
cust-new = НОВАЯ
    .facts =
        Новая миссия в редакторе
cust-edit = ИЗМЕНИТЬ
    .facts =
        Открывает миссию в редакторе
cust-copy = КОПИРОВАТЬ
    .facts =
        Сохраняет копию миссии под новым названием
cust-delete = УДАЛИТЬ
    .facts =
        Удаляет миссию (сначала спросит)
cust-delete-confirm = ТОЧНО УДАЛИТЬ
cust-export = ЭКСПОРТ
    .facts =
        Записывает миссию в файл JSON, чтобы поделиться ею
cust-import = ИМПОРТ
    .facts =
        Читает миссию из файла JSON
        На компьютере: из папки экспорта, или перетащите файл в окно
cust-fly = ВЫЛЕТ
    .facts =
        Начинает миссию
    .issues = Сначала исправьте то, что перечисляет редактор
cust-exported = Экспортировано в { $path }
cust-downloaded = Экспортировано: файл сохранит браузер
cust-copied = Скопировано в буфер обмена
cust-import-none = В { $path } нет файлов JSON для импорта
cust-import-pick = Выберите файл для импорта:
cust-paste = Вставьте JSON миссии:
cust-imported = Импортировано: «{ $name }»
cust-import-failed = Не удалось импортировать: { $error }

## The editor

cust-editor = РЕДАКТОР МИССИЙ
cust-unsaved = НЕ СОХРАНЕНО
cust-name = Название
    .hint = Название миссии
cust-save = СОХРАНИТЬ
    .facts =
        Сохраняет миссию в ваших миссиях
    .unnamed = Сначала дайте миссии название
cust-saved = Сохранено
cust-leave-unsaved = В миссии есть несохранённые изменения.
cust-leave = ВЫЙТИ БЕЗ СОХРАНЕНИЯ
cust-theater-clears = Другой ТВД или эпоха убирает юниты, стороны аэродромов и цели.
cust-change-theater = СМЕНИТЬ
cust-page-mission = МИССИЯ
cust-page-units = ЮНИТЫ
cust-date = Дата
cust-year = Г
cust-month = М
cust-day = Д
cust-defences = ПВО ТВД
    .switch = ПВО ТВД
    .facts =
        Собственные позиции SAM ТВД и зенитки вокруг объектов противника
        Каждая позиция на стороне ближайшего аэродрома
cust-briefing = Брифинг
    .hint = Что пилоту сообщают перед вылетом
cust-help-mission = Задайте здесь ТВД, дату и погоду, затем расставьте юниты на странице ЮНИТЫ. Щёлкните аэродром на карте, чтобы задать его сторону.
cust-blue = СИНИЕ
cust-red = КРАСНЫЕ
cust-cat-player = Ваш самолёт
cust-cat-aircraft = Самолёты
cust-cat-helicopters = Вертолёты
cust-cat-air-defence = ПВО
cust-cat-armour = Бронетехника
cust-cat-ships = Корабли
cust-cat-structures = Здания
cust-player-placed = Ваш самолёт уже размещён: второй придётся убрать.
cust-other-side-types = Типы другой стороны:
cust-battery = Батарея { $system }
cust-red-sam-sites = Батарея из этого списка может стоять где угодно, пусковые установки вокруг радара. Собственные позиции ЗРК театра тоже можно включить: щёлкните по одной на карте.
cust-help-place = Щёлкните по карте, чтобы разместить.
cust-help-units = Выберите юнит, затем щёлкните по карте, чтобы разместить его.
cust-in-water = Это стоит в воде: его место на суше.
cust-ship-aground = Этот корабль или часть его маршрута на суше: кораблям нужна вода.
cust-help-route = Щёлкайте по карте, чтобы добавить точки маршрута. ESC — закончить.
cust-help-pick = Щёлкните цель на карте.
cust-help-select = Щёлкните юнит, аэродром, позицию SAM или населённый пункт на карте. Перетаскивайте юниты и точки маршрута, чтобы переместить их.
cust-nothing-selected = Ничего не выбрано
cust-primary = ОСНОВНАЯ
cust-secondary-optional = ВТОРИЧНАЯ (НЕОБЯЗАТЕЛЬНО)
cust-defend = ОБОРОНЯТЬ
    .facts =
        Цель должна уцелеть, а не быть уничтожена
        Выполнено через столько минут или когда нападающих не останется
cust-defend-row = Оборонять: { $target } ({ $minutes } min)
cust-target = Цель
cust-owner = Сторона
cust-sam-site = Позиция SAM
cust-place = Населённый пункт
cust-sam-radar = Система SAM
cust-site-off = Выкл.
cust-site-theater = Как на ТВД
cust-site-help = В начале миссии здесь стоит позиция противника этой системы.
cust-player-unit = Ваш самолёт
cust-side = Сторона
cust-type = Тип
cust-waiting-soldier = Анимация солдата
cust-soldier-lookout = 1. Смотрит вдаль
cust-soldier-kneeling = 2. Стоит на колене и машет
cust-soldier-waving = 3. Стоит и машет
cust-cat-rescue = Спасение
cust-soldier = Ожидающий солдат
cust-soldier-placed = Солдат размещён: в миссии может быть только один.
cust-soldier-help = Свой солдат, которого нужно забрать: посадите вертолёт ближе 40 м от него и стойте неподвижно 10 секунд.
cust-soldier-only-target = Его эвакуация является единственной целью миссии.
cust-issue-two-soldiers = эвакуации может ждать только один солдат
cust-issue-soldier-target = солдат должен быть единственной целью
cust-issue-soldier-settings = удалите солдата и разместите его снова
cust-issue-soldier-helicopter = чтобы забрать солдата, нужен вертолёт
cust-aircraft = Самолёт
cust-count = самолётов
cust-wingmen = ведомых
cust-vehicles = машин
cust-start = Старт
cust-start-air = В ВОЗДУХЕ
cust-start-ground = АЭРОДРОМ
cust-start-carrier = АВИАНОСЕЦ
cust-starts-at = Старт: { $base }
cust-snap-other = Там нет базы его стороны: он стартует с базы другой стороны.
cust-snap-none = Такой базы на ТВД нет: он стартует в воздухе.
cust-heading = Курс
cust-delay = Старт через
cust-route = Маршрут
cust-add-waypoints = ДОБАВИТЬ ТОЧКИ
    .facts =
        Затем щёлкайте по карте, чтобы добавить точки маршрута
        Перетаскивайте точки, чтобы переместить их, правая кнопка удаляет точку
cust-adding-waypoints = ГОТОВО
cust-loop = ПО КРУГУ
    .facts =
        После последней точки он снова летит (едет) по маршруту
cust-action-continue = Продолжить
cust-action-attack = Атака
cust-action-cap = CAP
cust-action-armed-recon = Вооружённая разведка
cust-action-sead = SEAD
cust-action-hold = Ожидание
cust-action-land = Посадка
cust-remove-waypoint = Удалить точку
cust-no-target = Цель не выбрана
cust-pick = ВЫБРАТЬ
cust-lands-at = Посадка: { $base }
cust-altitude = Высота
cust-delete-unit = УДАЛИТЬ ЮНИТ
cust-ready = Готово к вылету.
cust-issues = Исправить:
cust-issue-no-player = разместите свой самолёт (ЮНИТЫ, Ваш самолёт)
cust-issue-two-players = вашим может быть только один самолёт
cust-issue-no-primary = выберите основную цель
cust-issue-missing-target = одной из целей больше нет
cust-issue-no-base = { $unit }: нет базы для старта
cust-issue-enemy-base = { $unit }: старт с базы другой стороны
cust-issue-player-loop = ваш маршрут не может идти по кругу
cust-issue-theater = неизвестный ТВД
cust-zoom-in = Приблизить
cust-zoom-out = Отдалить
cust-zoom-fit = Весь ТВД

## The briefing

cust-briefing-title = Своя миссия
cust-briefing-none = Нет
cust-briefing-primary = Уничтожить: { $targets }
cust-briefing-secondary = Вторичные цели: { $targets }
cust-briefing-defend = Оборонять: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Ожидается налёт ударных самолётов противника, цель: { $place }. Удерживайте небо, пока налёт не будет отбит: даже один прорвавшийся может вывести её из строя.
scen-intercept = Раннее предупреждение: { $aircraft }, направление — { $place }. Сбейте их, пока они не дошли.
scen-escorted = Их сопровождают истребители.
scen-cas-column = Колонна бронетехники противника ({ $count }) движется в районе: { $place }. Найдите и уничтожьте её.
scen-cas-group = Бронетехника противника ({ $count }) сосредоточилась в районе: { $place }. Уничтожьте её, пока она не двинулась дальше.
scen-armour = Бронетехника ({ $count }), район: { $place }
