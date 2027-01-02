## The TOOLS screen and the recordings (src/recordings)

menu-tools = ИНСТРУМЕНТИ
    .facts = Редакторът на окраски, справочникът и вашите записи
rec-title = ЗАПИСИ
    .facts = Гледайте полетите си отново от всеки самолет
menu-auto-record = Записвай всеки полет
    .facts =
        Запазва всеки полет като запис на Tacview (.acmi)
        Намират се в: ИНСТРУМЕНТИ > ЗАПИСИ
rec-none = Още няма записи. Полетите ви ще се появят тук.
rec-play = ПУСНИ
    .facts = Възпроизвежда записа в света на играта
rec-delete-all = ИЗТРИЙ ВСИЧКИ
    .facts = Изтриване на всички записи
rec-delete-all-ask = ИЗТРИВАНЕ НА ВСИЧКИ ЗАПИСИ?
rec-count = Записи: { $count }
rec-reading = Четене на записа...
rec-not-in-vr = Записите се гледат само на монитора, не във VR.
rec-error-read = Файлът не може да бъде прочетен: { $error }
rec-error-format = Това не е текстов файл ACMI.
rec-error-theater = Този запис не е от театър на играта.
rec-error-empty = В този запис няма нищо за гледане.

## The bar while one plays

rec-bar =
    .play = Пусни (интервал)
    .pause = Пауза (интервал)
    .back = 10 секунди назад (стрелка наляво)
    .forward = 10 секунди напред (стрелка надясно)
    .previous = Предишна машина (Page Up)
    .next = Следваща машина (Page Down)
rec-speed = Скорост
rec-free-camera = Свободна камера
    .facts = Управление с { KEY("FreeCamera") }, Shift: по-бързо, Ctrl: по-бавно
rec-hide = СКРИЙ
    .facts = Esc връща лентата
rec-gone = изчезнал
fm-end-playback = ОБРАТНО КЪМ ЗАПИСИТЕ
