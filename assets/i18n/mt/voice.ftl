vd-title = ŻEWĠIEN
vd-back = Lura għall-opzjonijiet
vd-radio-voices = Vuċijiet tar-radju
vd-none-yet = Għad m'hemm l-ebda vuċi: niżżel waħda hawn taħt. Sa dakinhar it-telefonati huma test.
vd-pilot = PILOTA
vd-controllers = KONTROLLURI
vd-none = Xejn (test biss)
vd-speaker = kelliem
    .one = Wieħed mill-kelliema tal-vuċi (kaxxa, jew ikklikkja u ikteb)
    .corpus = { $corpus } fir-reġistrazzjonijiet
    .preview = Previżjoni biex tisimgħu
vd-preview = PREVIŻJONI
    .facts = Isimgħu fir-radju
vd-vary = Kontrollur differenti f'kull stazzjon
    .facts =
        It-torri, l-approċċ, it-tluq u l-GCA kull wieħed jitkellem ma' kelliem differenti tal-vuċi
        Dak tat-torri huwa dak magħżul hawn fuq
vd-installed = Installati
vd-licence-unknown = Liċenza mhux magħrufa: ara l-MODEL_CARD tal-vuċi
vd-speakers = Kelliema: { $count }
vd-beside-game = ħdejn il-logħba
    .facts = Misjuba f'folder tal-vuċijiet ħdejn il-logħba: neħħiha minn hemm
vd-keep = IŻŻOMM
vd-delete =
    .facts = Ineħħi l-fajls tagħha (jistaqsi mill-ġdid)
vd-deleted = { $name } imħassra
vd-download = Niżżel
vd-no-folder = L-ebda folder fejn iżżomm il-vuċijiet (l-ebda direttorju tad-dar)
vd-download-button = NIŻŻEL
    .facts =
        Minn huggingface.co/rhasspy/piper-voices
        Ċċekkjata qabel ma tintuża
vd-open = IFTAĦ
    .facts =
        Jiftaħ il-folder tal-vuċijiet
        Vuċijiet Piper (.onnx bil-.onnx.json tagħhom) li jitqiegħdu hawn jinstabu wkoll
vd-folder = Folder tal-vuċijiet: { $path }
vd-downloading = Qed jitniżżel { $name }
vd-installed-ok = { $name } installata
vd-cancelled = { $name }: it-tniżżil ġie kkanċellat
vd-failed = { $name }: it-tniżżil falla: { $error }
vr-pilot = Pilota { $id }
vr-on-radio = { $name } fir-radju
vr-transmitting = Jittrażmetti
vr-microphone = Mikrofonu: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Qed nisma'...
vo-not-an-order = Vuċi: mhux ordni
vo-heard = Vuċi: "{ $words }" mhux ordni
vo-nothing-heard = Vuċi: ma nstema' xejn
vo-unavailable = Vuċi: "{ $order }" ma tistax issir bħalissa
vo-no-model = Ordnijiet bil-vuċi: niżżel il-mudell tad-diskors minn Opzjonijiet > Żuna
vo-error = Ordnijiet bil-vuċi: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Torri
# OPTIONS > SOUND.
vo-section = Ordnijiet bil-vuċi
vo-privacy = Jiġi rikonoxxut fuq il-kompjuter tiegħek: il-vuċi tiegħek ma tintbagħat imkien
vo-installed = Mudell tad-diskors: Whisper tiny
vo-download = NIŻŻEL IL-MUDELL TAD-DISKORS ({ $size } MB)
    .facts =
        Whisper tiny ta' OpenAI, minn huggingface.co/onnx-community
        Jiġi ċċekkjat qabel ma jintuża
vo-downloading = Qed jitniżżel il-mudell tad-diskors
vo-failed = It-tniżżil falla: { $error }
vo-delete =
    .facts = Ineħħi l-fajls tal-mudell tad-diskors (jistaqsi mill-ġdid)
vo-mode-off = Mitfi
    .facts = Bla vuċi: il-menu tar-radju u ċ-ċwievet biss
vo-mode-key = Agħfas u kellem
    .facts =
        Żomm it-tasta tal-ordni bil-vuċi ({ $key }, jew buttuna ta' joystick jew VR assenjata għaliha), għid l-ordni, itlaq
        Għid il-linja tal-menu tar-radju, waħedha jew wara min qed issejjaħ: "Tnejn, kopri lili"
        Il-kmandi tal-kabina jistgħu jingħadu wkoll: "Karru tal-inżul"
vo-mode-auto = Awtomatiku
    .facts =
        Għid ordni meta trid: jittieħed meta tagħmel pawża
        L-aħjar b'headset; ma jinstema' xejn waqt li jkun qed jitkellem ir-radju
        It-tasta tal-ordni bil-vuċi taħdem ukoll
vo-english = Ordnijiet bil-vuċi bl-Ingliż
    .facts = Għid l-ordnijiet bl-Ingliż, tkun xi tkun il-lingwa tal-logħba
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LISTA TA' KMANDI
    .facts = Il-frażijiet kollha li tista' tgħid, fil-lingwa li tinstema'
vo-list-intro = Għid frażi waħidha, jew wara l-isem ta' min qed issejjaħ. L-ordnijiet offruti jiddependu mill-ajruplan u mis-sitwazzjoni.
vo-list-language = Lingwa tal-ordnijiet: { $language }
vo-list-callers = Tista' tibda bi: { $names }
vo-list-to-pilot = Ekwipaġġ: il-bdot tiegħek
vo-list-to-seat = Ekwipaġġ: is-sit l-ieħor
