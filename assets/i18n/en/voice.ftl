# The radio voices (src/voice_dialog.rs) and the coop radio's notices (src/voice).

vd-title = VOICES
vd-back = Back to the options
vd-radio-voices = Radio voices
vd-none-yet = No voice yet: download one below. Until then the calls are text.
vd-pilot = PILOT
vd-controllers = CONTROLLERS
vd-none = None (text only)
vd-speaker = speaker
    .one = One of the voice's speakers (drag, or click and type)
    .corpus = { $corpus } in the recordings
    .preview = Preview to hear it
vd-preview = PREVIEW
    .facts = Hear it on the radio
vd-vary = A different controller at each station
    .facts =
        Tower, approach, departure and GCA each talk with another of the voice's speakers
        The tower's is the one chosen above
vd-installed = Installed
vd-licence-unknown = Licence unknown: see the voice's MODEL_CARD
vd-speakers = Speakers: { $count }
vd-beside-game = beside the game
    .facts = Found in a voices folder next to the game: remove it there
vd-keep = KEEP
vd-delete =
    .facts = Removes its files (asks again)
vd-deleted = { $name } deleted
vd-download = Download
vd-no-folder = No folder to keep voices in (no home directory)
vd-download-button = DOWNLOAD
    .facts =
        From huggingface.co/rhasspy/piper-voices
        Checked before it is used
vd-open = OPEN
    .facts =
        Opens the voices folder
        Piper voices (.onnx with its .onnx.json) put here are found too
vd-folder = Voices folder: { $path }
vd-downloading = Downloading { $name }
vd-installed-ok = { $name } installed
vd-cancelled = { $name }: download cancelled
vd-failed = { $name }: download failed: { $error }
vr-pilot = Pilot { $id }
vr-on-radio = { $name } on the radio
vr-transmitting = Transmitting
vr-microphone = Microphone: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Listening...
vo-not-an-order = Voice: not an order
vo-heard = Voice: "{ $words }" is not an order
vo-nothing-heard = Voice: nothing heard
vo-unavailable = Voice: "{ $order }" can't be called now
vo-no-model = Voice orders: download the speech model in Options > Sound
vo-error = Voice orders: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Tower
# OPTIONS > SOUND.
vo-section = Voice orders
vo-privacy = Recognized on your computer: your voice is not sent anywhere
vo-installed = Speech model: Whisper tiny
vo-download = DOWNLOAD THE SPEECH MODEL ({ $size } MB)
    .facts =
        OpenAI's Whisper tiny, from huggingface.co/onnx-community
        Checked before it is used
vo-downloading = Downloading the speech model
vo-failed = Download failed: { $error }
vo-delete =
    .facts = Removes the speech model's files (asks again)
vo-mode-off = Off
    .facts = No voice: the radio menu and the keys only
vo-mode-key = Push-to-talk
    .facts =
        Hold the voice order key ({ $key }, or a joystick or VR button mapped to it), say the order, let go
        Say the radio menu's line, alone or after who you call: "Two, cover me"
        The cockpit's commands can be said too: "Gear"
vo-mode-auto = Automatic
    .facts =
        Give an order at any time: it is taken when you pause
        A headset is best; nothing is heard while the radio talks
        The voice order key works too
vo-english = Voice orders in English
    .facts = Say the orders in English whatever the game's language
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LIST OF COMMANDS
    .facts = Every line you can say, in the language listened for
vo-list-intro = Say a line alone, or after the name of who you call. Which orders are offered depends on the aircraft and the situation.
vo-list-language = Language of the orders: { $language }
vo-list-callers = You can start with: { $names }
vo-list-to-pilot = Crew: your pilot
vo-list-to-seat = Crew: the other seat
