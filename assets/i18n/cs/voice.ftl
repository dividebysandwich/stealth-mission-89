vd-title = HLASY
vd-back = Zpět k možnostem
vd-radio-voices = Rádiové hlasy
vd-none-yet = Zatím žádný hlas: stáhněte si jeden níže. Do té doby jsou výzvy text.
vd-pilot = PILOT
vd-controllers = DISPEČEŘI
vd-none = Žádný (jen text)
vd-speaker = mluvčí
    .one = Jeden z mluvčích hlasu (přetáhněte, nebo klikněte a napište)
    .corpus = { $corpus } v nahrávkách
    .preview = Přehrát ukázku
vd-preview = UKÁZKA
    .facts = Poslechnout v rádiu
vd-vary = Jiný dispečer na každém stanovišti
    .facts =
        Věž, přiblížení, odlet a GCA mluví každý s jiným mluvčím hlasu
        Věž mluví hlasem zvoleným výše
vd-installed = Nainstalované
vd-licence-unknown = Licence neznámá: viz MODEL_CARD hlasu
vd-speakers = Mluvčí: { $count }
vd-beside-game = vedle hry
    .facts = Nalezeno ve složce hlasů vedle hry: odstraňte ho tam
vd-keep = ZACHOVAT
vd-delete =
    .facts = Odstraní jeho soubory (zeptá se znovu)
vd-deleted = { $name } smazán
vd-download = Stáhnout
vd-no-folder = Žádná složka pro uložení hlasů (žádný domovský adresář)
vd-download-button = STÁHNOUT
    .facts =
        Z huggingface.co/rhasspy/piper-voices
        Před použitím zkontrolováno
vd-open = OTEVŘÍT
    .facts =
        Otevře složku hlasů
        Hlasy Piper (.onnx s jeho .onnx.json) sem vložené se také najdou
vd-folder = Složka hlasů: { $path }
vd-downloading = Stahuje se { $name }
vd-installed-ok = { $name } nainstalován
vd-cancelled = { $name }: stahování zrušeno
vd-failed = { $name }: stahování selhalo: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } v rádiu
vr-transmitting = Vysílá
vr-microphone = Mikrofon: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Poslouchám...
vo-not-an-order = Hlas: to není rozkaz
vo-heard = Hlas: „{ $words }“ není rozkaz
vo-nothing-heard = Hlas: nic nebylo slyšet
vo-unavailable = Hlas: „{ $order }“ teď nelze zavolat
vo-no-model = Hlasové rozkazy: stáhněte model řeči v NASTAVENÍ > ZVUK
vo-error = Hlasové rozkazy: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Věž
# OPTIONS > SOUND.
vo-section = Hlasové rozkazy
vo-privacy = Rozpoznává se na vašem počítači: váš hlas se nikam neposílá
vo-installed = Model řeči: Whisper tiny
vo-download = STÁHNOUT MODEL ŘEČI ({ $size } MB)
    .facts =
        Whisper tiny od OpenAI, z huggingface.co/onnx-community
        Před použitím zkontrolováno
vo-downloading = Stahuje se model řeči
vo-failed = Stahování selhalo: { $error }
vo-delete =
    .facts = Odstraní soubory modelu řeči (zeptá se znovu)
vo-mode-off = Vypnuto
    .facts = Bez hlasu: jen rádiové menu a klávesy
vo-mode-key = Stiskni a mluv
    .facts =
        Podržte klávesu hlasových rozkazů ({ $key }, nebo k ní přiřazené tlačítko joysticku či VR), řekněte rozkaz a pusťte
        Řekněte řádek z rádiového menu, samotný nebo po oslovení toho, koho voláte: „Dvojka, kryj mě“
        Říkat lze i příkazy v kokpitu: "Podvozek"
vo-mode-auto = Automaticky
    .facts =
        Rozkaz řekněte kdykoli: přijme se, jakmile se odmlčíte
        Nejlepší je headset; dokud mluví rádio, neposlouchá se
        Klávesa hlasových rozkazů funguje také
vo-english = Hlasové rozkazy anglicky
    .facts = Rozkazy říkejte anglicky bez ohledu na jazyk hry
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = SEZNAM POVELŮ
    .facts = Všechny věty, které můžete říct, v rozpoznávaném jazyce
vo-list-intro = Řekněte větu samotnou, nebo po jménu toho, koho voláte. Nabízené rozkazy závisejí na letadle a situaci.
vo-list-language = Jazyk rozkazů: { $language }
vo-list-callers = Můžete začít slovem: { $names }
vo-list-to-pilot = Posádka: váš pilot
vo-list-to-seat = Posádka: druhé sedadlo
