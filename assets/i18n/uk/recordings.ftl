## The TOOLS screen and the recordings (src/recordings)

menu-tools = ІНСТРУМЕНТИ
    .facts = Редактор фарбувань, довідник і ваші записи
rec-title = ЗАПИСИ
    .facts = Перегляньте свої польоти ще раз з будь-якого борту
menu-auto-record = Записувати кожен політ
    .facts =
        Зберігає кожен політ як запис Tacview (.acmi)
        Їх можна знайти в: ІНСТРУМЕНТИ > ЗАПИСИ
rec-none = Записів ще немає. Тут з'являться ваші польоти.
rec-play = ДИВИТИСЯ
    .facts = Відтворює запис у світі гри
rec-delete-all = ВИДАЛИТИ ВСІ
    .facts = Видалити всі записи
rec-delete-all-ask = ВИДАЛИТИ ВСІ ЗАПИСИ?
rec-count = Записів: { $count }
rec-reading = Читання запису...
rec-not-in-vr = Записи відтворюються лише на моніторі, не у VR.
rec-error-read = Не вдалося прочитати файл: { $error }
rec-error-format = Це не текстовий файл ACMI.
rec-error-theater = Цей запис не з театру дій гри.
rec-error-empty = У цьому записі нема на що дивитися.

## The bar while one plays

rec-bar =
    .play = Відтворити (пробіл)
    .pause = Пауза (пробіл)
    .back = 10 секунд назад (стрілка вліво)
    .forward = 10 секунд вперед (стрілка вправо)
    .previous = Попередній борт (Page Up)
    .next = Наступний борт (Page Down)
rec-speed = Швидкість
rec-free-camera = Вільна камера
    .facts = Керування: { KEY("FreeCamera") }, Shift: швидше, Ctrl: повільніше
rec-hide = СХОВАТИ
    .facts = Esc повертає панель
rec-gone = зник
fm-end-playback = НАЗАД ДО ЗАПИСІВ
