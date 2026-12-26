vd-title = ГОЛОСИ
vd-back = Назад до параметрів
vd-radio-voices = Голоси радіо
vd-none-yet = Голосу поки немає: завантажте його нижче. До того виклики - текст.
vd-pilot = ПІЛОТ
vd-controllers = ДИСПЕТЧЕРИ
vd-none = Немає (лише текст)
vd-speaker = диктор
    .one = Один із дикторів голосу (перетягніть або клацніть і введіть)
    .corpus = { $corpus } у записах
    .preview = Попередньо прослухати
vd-preview = ПРОСЛУХАТИ
    .facts = Почути в радіо
vd-vary = Свій диспетчер на кожній станції
    .facts =
        Вежа, підхід, виліт і GCA говорять кожен з іншим диктором голосу
        Голос вежі - вибраний вище
vd-installed = Установлені
vd-licence-unknown = Ліцензія невідома: див. MODEL_CARD голосу
vd-speakers = Дикторів: { $count }
vd-beside-game = поруч з грою
    .facts = Знайдено в теці голосів поруч з грою: видаліть його там
vd-keep = ЗАЛИШИТИ
vd-delete =
    .facts = Видаляє його файли (запитає ще раз)
vd-deleted = { $name } видалено
vd-download = Завантажити
vd-no-folder = Немає теки для зберігання голосів (немає домашнього каталогу)
vd-download-button = ЗАВАНТАЖИТИ
    .facts =
        З huggingface.co/rhasspy/piper-voices
        Перевіряється перед використанням
vd-open = ВІДКРИТИ
    .facts =
        Відкриває теку голосів
        Голоси Piper (.onnx з його .onnx.json), покладені сюди, також знаходяться
vd-folder = Тека голосів: { $path }
vd-downloading = Завантаження { $name }
vd-installed-ok = { $name } установлено
vd-cancelled = { $name }: завантаження скасовано
vd-failed = { $name }: завантаження не вдалося: { $error }
vr-pilot = Пілот { $id }
vr-on-radio = { $name } у радіо
vr-transmitting = Передача
vr-microphone = Мікрофон: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Слухаю...
vo-not-an-order = Голос: це не команда
vo-heard = Голос: «{ $words }» - не команда
vo-nothing-heard = Голос: нічого не чути
vo-unavailable = Голос: «{ $order }» зараз викликати не можна
vo-no-model = Голосові команди: завантажте модель мовлення в ПАРАМЕТРИ > ЗВУК
vo-error = Голосові команди: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Вежа
# OPTIONS > SOUND.
vo-section = Голосові команди
vo-privacy = Розпізнається на вашому комп'ютері: ваш голос нікуди не надсилається
vo-installed = Модель мовлення: Whisper tiny
vo-download = ЗАВАНТАЖИТИ МОДЕЛЬ МОВЛЕННЯ ({ $size } МБ)
    .facts =
        Whisper tiny від OpenAI, з huggingface.co/onnx-community
        Перевіряється перед використанням
vo-downloading = Завантаження моделі мовлення
vo-failed = Завантаження не вдалося: { $error }
vo-delete =
    .facts = Видаляє файли моделі мовлення (запитає ще раз)
vo-mode-off = Вимкнено
    .facts = Без голосу: лише радіоменю та клавіші
vo-mode-key = Натисни і говори
    .facts =
        Утримуйте клавішу голосових команд ({ $key } або призначену на неї кнопку джойстика чи VR), скажіть команду і відпустіть
        Скажіть рядок радіоменю, окремо або після того, кого викликаєте: «Другий, прикрий мене»
        Можна промовляти й команди кабіни: "Шасі"
vo-mode-auto = Автоматично
    .facts =
        Кажіть команду будь-коли: її буде прийнято, щойно ви зробите паузу
        Найкраще з гарнітурою; поки говорить радіо, гра не слухає
        Клавіша голосових команд теж працює
vo-english = Голосові команди англійською
    .facts = Кажіть команди англійською, хоч якою є мова гри
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = СПИСОК КОМАНД
    .facts = Усі фрази, які можна сказати, мовою розпізнавання
vo-list-intro = Скажіть фразу окремо або після імені того, кого викликаєте. Доступні команди залежать від літака та обстановки.
vo-list-language = Мова команд: { $language }
vo-list-callers = Можна почати з: { $names }
vo-list-to-pilot = Екіпаж: ваш пілот
vo-list-to-seat = Екіпаж: друге крісло
