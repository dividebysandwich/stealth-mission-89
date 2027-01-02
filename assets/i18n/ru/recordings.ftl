## The TOOLS screen and the recordings (src/recordings)

menu-tools = ИНСТРУМЕНТЫ
    .facts = Редактор окрасок, справочник и ваши записи
rec-title = ЗАПИСИ
    .facts = Посмотрите свои полёты ещё раз с любого борта
menu-auto-record = Записывать каждый полёт
    .facts =
        Сохраняет каждый полёт как запись Tacview (.acmi)
        Они находятся в: ИНСТРУМЕНТЫ > ЗАПИСИ
rec-none = Записей пока нет. Здесь появятся ваши полёты.
rec-play = СМОТРЕТЬ
    .facts = Воспроизводит запись в мире игры
rec-delete-all = УДАЛИТЬ ВСЕ
    .facts = Удалить все записи
rec-delete-all-ask = УДАЛИТЬ ВСЕ ЗАПИСИ?
rec-count = Записей: { $count }
rec-reading = Чтение записи...
rec-not-in-vr = Записи воспроизводятся только на мониторе, не в VR.
rec-error-read = Не удалось прочитать файл: { $error }
rec-error-format = Это не текстовый файл ACMI.
rec-error-theater = Эта запись не с театра действий игры.
rec-error-empty = В этой записи нечего смотреть.

## The bar while one plays

rec-bar =
    .play = Воспроизвести (пробел)
    .pause = Пауза (пробел)
    .back = 10 секунд назад (стрелка влево)
    .forward = 10 секунд вперёд (стрелка вправо)
    .previous = Предыдущий борт (Page Up)
    .next = Следующий борт (Page Down)
rec-speed = Скорость
rec-free-camera = Свободная камера
    .facts = Управление: { KEY("FreeCamera") }, Shift: быстрее, Ctrl: медленнее
rec-hide = СКРЫТЬ
    .facts = Esc возвращает панель
rec-gone = исчез
fm-end-playback = НАЗАД К ЗАПИСЯМ
