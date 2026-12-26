vd-title = HANGOK
vd-back = Vissza a beállításokhoz
vd-radio-voices = Rádióhangok
vd-none-yet = Még nincs hang: tölts le egyet lent. Addig a hívások szövegesek.
vd-pilot = PILÓTA
vd-controllers = IRÁNYÍTÓK
vd-none = Nincs (csak szöveg)
vd-speaker = beszélő
    .one = A hang egyik beszélője (húzd, vagy kattints és írd be)
    .corpus = { $corpus } a felvételeken
    .preview = Előnézet a meghallgatáshoz
vd-preview = ELŐNÉZET
    .facts = Hallgasd meg a rádión
vd-vary = Más irányító minden állomáson
    .facts =
        A torony, a megközelítés, az indulás és a GCA mind a hang más-más beszélőjével beszél
        A toronyé a fent kiválasztott
vd-installed = Telepítve
vd-licence-unknown = Ismeretlen licenc: lásd a hang MODEL_CARD fájlját
vd-speakers = Beszélők: { $count }
vd-beside-game = a játék mellett
    .facts = A játék melletti hangmappában található: ott távolítsd el
vd-keep = MEGTART
vd-delete =
    .facts = Törli a fájljait (újra rákérdez)
vd-deleted = { $name } törölve
vd-download = Letöltés
vd-no-folder = Nincs mappa a hangok tárolásához (nincs saját könyvtár)
vd-download-button = LETÖLTÉS
    .facts =
        Innen: huggingface.co/rhasspy/piper-voices
        Használat előtt ellenőrizve
vd-open = MEGNYITÁS
    .facts =
        Megnyitja a hangok mappáját
        Az ide tett Piper-hangok (.onnx a .onnx.json-nal) is megtalálhatók
vd-folder = Hangok mappája: { $path }
vd-downloading = { $name } letöltése
vd-installed-ok = { $name } telepítve
vd-cancelled = { $name }: a letöltés megszakítva
vd-failed = { $name }: a letöltés sikertelen: { $error }
vr-pilot = Pilóta { $id }
vr-on-radio = { $name } a rádión
vr-transmitting = Sugároz
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Figyelek...
vo-not-an-order = Hang: ez nem parancs
vo-heard = Hang: „{ $words }” nem parancs
vo-nothing-heard = Hang: nem hallatszott semmi
vo-unavailable = Hang: „{ $order }” most nem hívható
vo-no-model = Hangparancsok: töltsd le a beszédmodellt itt: BEÁLLÍTÁSOK > HANG
vo-error = Hangparancsok: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Torony
# OPTIONS > SOUND.
vo-section = Hangparancsok
vo-privacy = A saját számítógépeden történik a felismerés: a hangodat nem küldjük sehova
vo-installed = Beszédmodell: Whisper tiny
vo-download = BESZÉDMODELL LETÖLTÉSE ({ $size } MB)
    .facts =
        Az OpenAI Whisper tiny modellje innen: huggingface.co/onnx-community
        Használat előtt ellenőrizve
vo-downloading = A beszédmodell letöltése
vo-failed = A letöltés sikertelen: { $error }
vo-delete =
    .facts = Törli a beszédmodell fájljait (újra rákérdez)
vo-mode-off = Ki
    .facts = Hang nélkül: csak a rádiómenü és a billentyűk
vo-mode-key = Nyomd és beszélj
    .facts =
        Tartsd lenyomva a hangparancs gombját ({ $key }, vagy egy hozzárendelt joystick- vagy VR-gomb), mondd a parancsot, majd engedd el
        Mondd a rádiómenü sorát magában vagy a hívott fél neve után: „Kettes, fedezz”
        A pilótafülke parancsai is mondhatók: "Futómű"
vo-mode-auto = Automatikus
    .facts =
        Bármikor mondhatod a parancsot: akkor veszi át, amikor szünetet tartasz
        Fejhallgatós mikrofon ajánlott; amíg a rádió szól, nem figyel
        A hangparancs gombja is működik
vo-english = Hangparancsok angolul
    .facts = A parancsokat angolul mondd, bármi is a játék nyelve
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = PARANCSOK LISTÁJA
    .facts = Minden kimondható mondat a felismert nyelven
vo-list-intro = Mondjon egy mondatot önmagában, vagy a hívott neve után. Az elérhető parancsok a géptől és a helyzettől függenek.
vo-list-language = A parancsok nyelve: { $language }
vo-list-callers = Kezdheti így: { $names }
vo-list-to-pilot = Személyzet: a pilótája
vo-list-to-seat = Személyzet: a másik ülés
