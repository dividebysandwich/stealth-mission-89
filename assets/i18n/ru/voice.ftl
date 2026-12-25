vd-title = ГОЛОСА
vd-back = Назад к параметрам
vd-radio-voices = Голоса радио
vd-none-yet = Голоса пока нет: скачайте его ниже. До тех пор вызовы - текст.
vd-pilot = ПИЛОТ
vd-controllers = ДИСПЕТЧЕРЫ
vd-none = Нет (только текст)
vd-speaker = диктор
    .one = Один из дикторов голоса (перетащите либо щёлкните и введите)
    .corpus = { $corpus } в записях
    .preview = Прослушать предварительно
vd-preview = ПРОСЛУШАТЬ
    .facts = Услышать в радио
vd-vary = Свой диспетчер на каждой станции
    .facts =
        Вышка, подход, вылет и GCA говорят каждый с другим диктором голоса
        Голос вышки - выбранный выше
vd-installed = Установлены
vd-licence-unknown = Лицензия неизвестна: см. MODEL_CARD голоса
vd-speakers = Дикторов: { $count }
vd-beside-game = рядом с игрой
    .facts = Найден в папке голосов рядом с игрой: удалите его там
vd-keep = ОСТАВИТЬ
vd-delete =
    .facts = Удаляет его файлы (спросит ещё раз)
vd-deleted = { $name } удалён
vd-download = Скачать
vd-no-folder = Нет папки для хранения голосов (нет домашнего каталога)
vd-download-button = СКАЧАТЬ
    .facts =
        С huggingface.co/rhasspy/piper-voices
        Проверяется перед использованием
vd-open = ОТКРЫТЬ
    .facts =
        Открывает папку голосов
        Голоса Piper (.onnx с его .onnx.json), положенные сюда, тоже находятся
vd-folder = Папка голосов: { $path }
vd-downloading = Загрузка { $name }
vd-installed-ok = { $name } установлен
vd-cancelled = { $name }: загрузка отменена
vd-failed = { $name }: загрузка не удалась: { $error }
vr-pilot = Пилот { $id }
vr-on-radio = { $name } в радио
vr-transmitting = Передача
vr-microphone = Микрофон: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Слушаю...
vo-not-an-order = Голос: это не команда
vo-heard = Голос: "{ $words }" - не команда
vo-nothing-heard = Голос: ничего не слышно
vo-unavailable = Голос: "{ $order }" сейчас недоступно
vo-no-model = Голосовые команды: скачайте модель распознавания речи в Настройки > Звук
vo-error = Голосовые команды: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Вышка
# OPTIONS > SOUND.
vo-section = Голосовые команды
vo-privacy = Распознавание на вашем компьютере: ваш голос никуда не отправляется
vo-installed = Модель распознавания речи: Whisper tiny
vo-download = СКАЧАТЬ МОДЕЛЬ РАСПОЗНАВАНИЯ РЕЧИ ({ $size } МБ)
    .facts =
        Whisper tiny от OpenAI, с huggingface.co/onnx-community
        Проверяется перед использованием
vo-downloading = Загрузка модели распознавания речи
vo-failed = Загрузка не удалась: { $error }
vo-delete =
    .facts = Удаляет файлы модели распознавания речи (спросит ещё раз)
vo-mode-off = Выкл.
    .facts = Без голоса: только радиоменю и клавиши
vo-mode-key = Нажми и говори
    .facts =
        Удерживайте клавишу голосовой команды ({ $key } или назначенная на неё кнопка джойстика либо VR), произнесите команду, отпустите
        Произнесите строку радиоменю, отдельно или после того, кого вызываете: "Второй, прикрой меня"
        Можно произносить и команды кабины: "Шасси"
vo-mode-auto = Автоматически
    .facts =
        Произнесите команду в любой момент: она принимается, когда вы делаете паузу
        Лучше всего гарнитура; пока говорит радио, ничего не прослушивается
        Клавиша голосовой команды тоже работает
vo-english = Голосовые команды на английском
    .facts = Произносить команды по-английски независимо от языка игры
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = СПИСОК КОМАНД
    .facts = Все фразы, которые можно сказать, на распознаваемом языке
vo-list-intro = Скажите фразу отдельно или после имени того, кого вызываете. Доступные команды зависят от самолёта и обстановки.
vo-list-language = Язык команд: { $language }
vo-list-callers = Можно начать с: { $names }
vo-list-to-pilot = Экипаж: ваш пилот
vo-list-to-seat = Экипаж: второе кресло
