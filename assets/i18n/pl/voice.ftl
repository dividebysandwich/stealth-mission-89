vd-title = GŁOSY
vd-back = Wróć do opcji
vd-radio-voices = Głosy radiowe
vd-none-yet = Na razie brak głosu: pobierz jakiś poniżej. Do tego czasu komunikaty są tekstem.
vd-pilot = PILOT
vd-controllers = KONTROLERZY
vd-none = Brak (tylko tekst)
vd-speaker = mówca
    .one = Jeden z mówców głosu (przeciągnij lub kliknij i wpisz)
    .corpus = { $corpus } w nagraniach
    .preview = Podgląd, aby go usłyszeć
vd-preview = PODGLĄD
    .facts = Posłuchaj go w radiu
vd-vary = Inny kontroler na każdej stacji
    .facts =
        Wieża, podejście, odlot i GCA mówią każde innym mówcą głosu
        Wieża mówi tym wybranym powyżej
vd-installed = Zainstalowane
vd-licence-unknown = Licencja nieznana: zobacz MODEL_CARD głosu
vd-speakers = Mówcy: { $count }
vd-beside-game = obok gry
    .facts = Znaleziony w folderze głosów obok gry: usuń go tam
vd-keep = ZACHOWAJ
vd-delete =
    .facts = Usuwa jego pliki (zapyta ponownie)
vd-deleted = Usunięto { $name }
vd-download = Pobierz
vd-no-folder = Brak folderu na głosy (brak katalogu domowego)
vd-download-button = POBRAĆ
    .facts =
        Z huggingface.co/rhasspy/piper-voices
        Sprawdzany przed użyciem
vd-open = OTWÓRZ
    .facts =
        Otwiera folder głosów
        Głosy Piper (.onnx z jego .onnx.json) umieszczone tutaj też są znajdowane
vd-folder = Folder głosów: { $path }
vd-downloading = Pobieranie { $name }
vd-installed-ok = Zainstalowano { $name }
vd-cancelled = { $name }: pobieranie anulowane
vd-failed = { $name }: pobieranie nie powiodło się: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } w radiu
vr-transmitting = Nadawanie
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Słucham...
vo-not-an-order = Głos: to nie rozkaz
vo-heard = Głos: "{ $words }" to nie rozkaz
vo-nothing-heard = Głos: nic nie słychać
vo-unavailable = Głos: "{ $order }" nie można teraz nadać
vo-no-model = Rozkazy głosowe: pobierz model mowy w Opcje > Dźwięk
vo-error = Rozkazy głosowe: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Wieża
# OPTIONS > SOUND.
vo-section = Rozkazy głosowe
vo-privacy = Rozpoznawanie na twoim komputerze: twój głos nie jest nigdzie wysyłany
vo-installed = Model mowy: Whisper tiny
vo-download = POBIERZ MODEL MOWY ({ $size } MB)
    .facts =
        Whisper tiny od OpenAI, z huggingface.co/onnx-community
        Sprawdzany przed użyciem
vo-downloading = Pobieranie modelu mowy
vo-failed = Pobieranie nie powiodło się: { $error }
vo-delete =
    .facts = Usuwa pliki modelu mowy (zapyta ponownie)
vo-mode-off = Wył.
    .facts = Bez głosu: tylko menu radiowe i klawisze
vo-mode-key = Naciśnij i mów
    .facts =
        Przytrzymaj klawisz rozkazu głosowego ({ $key } lub przypisany do niego przycisk joysticka albo VR), wypowiedz rozkaz, puść
        Wypowiedz pozycję z menu radiowego, samą lub po tym, kogo wywołujesz: "Dwójka, osłaniaj mnie"
        Można też mówić komendy kokpitu: "Podwozie"
vo-mode-auto = Automatycznie
    .facts =
        Wypowiedz rozkaz w dowolnej chwili: zostanie przyjęty, gdy zrobisz pauzę
        Najlepiej używać słuchawek z mikrofonem; gdy mówi radio, nic nie jest nasłuchiwane
        Klawisz rozkazu głosowego też działa
vo-english = Rozkazy głosowe po angielsku
    .facts = Wypowiadaj rozkazy po angielsku niezależnie od języka gry
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LISTA KOMEND
    .facts = Wszystkie zdania, które można powiedzieć, w rozpoznawanym języku
vo-list-intro = Powiedz samo zdanie albo poprzedź je nazwą wywoływanego. Dostępne rozkazy zależą od samolotu i sytuacji.
vo-list-language = Język rozkazów: { $language }
vo-list-callers = Można zacząć od: { $names }
vo-list-to-pilot = Załoga: twój pilot
vo-list-to-seat = Załoga: drugie miejsce
