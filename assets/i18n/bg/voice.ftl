vd-title = ГЛАСОВЕ
vd-back = Назад към настройките
vd-radio-voices = Гласове на радиото
vd-none-yet = Още няма глас: изтеглете един по-долу. Дотогава повикванията са текст.
vd-pilot = ПИЛОТ
vd-controllers = ДИСПЕЧЕРИ
vd-none = Няма (само текст)
vd-speaker = говорител
    .one = Един от говорителите на гласа (плъзнете или щракнете и въведете)
    .corpus = { $corpus } в записите
    .preview = Предварително прослушване
vd-preview = ПРОСЛУШВАНЕ
    .facts = Чуйте го в радиото
vd-vary = Различен диспечер на всяка станция
    .facts =
        Кулата, подходът, излитането и GCA говорят всеки с друг говорител на гласа
        Гласът на кулата е избраният по-горе
vd-installed = Инсталирани
vd-licence-unknown = Лицензът е неизвестен: вижте MODEL_CARD на гласа
vd-speakers = Говорители: { $count }
vd-beside-game = до играта
    .facts = Намерен в папка с гласове до играта: премахнете го там
vd-keep = ЗАПАЗИ
vd-delete =
    .facts = Премахва файловете му (пита отново)
vd-deleted = { $name } изтрит
vd-download = Изтегляне
vd-no-folder = Няма папка за съхранение на гласове (няма домашна папка)
vd-download-button = ИЗТЕГЛЯНЕ
    .facts =
        От huggingface.co/rhasspy/piper-voices
        Проверява се преди употреба
vd-open = ОТВОРИ
    .facts =
        Отваря папката с гласове
        Гласове Piper (.onnx с неговия .onnx.json), поставени тук, също се намират
vd-folder = Папка с гласове: { $path }
vd-downloading = Изтегля се { $name }
vd-installed-ok = { $name } инсталиран
vd-cancelled = { $name }: изтеглянето е отказано
vd-failed = { $name }: изтеглянето не успя: { $error }
vr-pilot = Пилот { $id }
vr-on-radio = { $name } в радиото
vr-transmitting = Предава
vr-microphone = Микрофон: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Слушам...
vo-not-an-order = Глас: това не е команда
vo-heard = Глас: „{ $words }“ не е команда
vo-nothing-heard = Глас: нищо не се чу
vo-unavailable = Глас: „{ $order }“ не може да се повика сега
vo-no-model = Гласови команди: изтеглете говорния модел от ОПЦИИ > ЗВУК
vo-error = Гласови команди: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Кула
# OPTIONS > SOUND.
vo-section = Гласови команди
vo-privacy = Разпознава се на вашия компютър: гласът ви не се изпраща никъде
vo-installed = Говорен модел: Whisper tiny
vo-download = ИЗТЕГЛЯНЕ НА ГОВОРНИЯ МОДЕЛ ({ $size } МБ)
    .facts =
        Whisper tiny на OpenAI, от huggingface.co/onnx-community
        Проверява се преди употреба
vo-downloading = Изтегля се говорният модел
vo-failed = Изтеглянето не успя: { $error }
vo-delete =
    .facts = Премахва файловете на говорния модел (пита отново)
vo-mode-off = Изключено
    .facts = Без глас: само радио менюто и клавишите
vo-mode-key = Натисни и говори
    .facts =
        Задръжте клавиша за гласови команди ({ $key } или зададен към него бутон на джойстик или VR), кажете командата и пуснете
        Кажете реда от радиоменюто, самостоятелно или след този, когото викате: „Втори, прикривай ме“
        Казват се и командите в кабината: "Колесник"
vo-mode-auto = Автоматично
    .facts =
        Кажете команда по всяко време: приема се, когато направите пауза
        Най-добре със слушалки с микрофон; докато радиото говори, не се слуша
        Клавишът за гласови команди също работи
vo-english = Гласови команди на английски
    .facts = Казвайте командите на английски, какъвто и да е езикът на играта
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = СПИСЪК С КОМАНДИ
    .facts = Всички фрази, които можете да кажете, на разпознавания език
vo-list-intro = Кажете фраза самостоятелно или след името на този, когото викате. Предлаганите команди зависят от самолета и обстановката.
vo-list-language = Език на командите: { $language }
vo-list-callers = Можете да започнете с: { $names }
vo-list-to-pilot = Екипаж: вашият пилот
vo-list-to-seat = Екипаж: другото място
