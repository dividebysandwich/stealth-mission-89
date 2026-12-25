vd-title = GLOTHA
vd-back = Ar ais chuig na roghanna
vd-radio-voices = Glotha raidió
vd-none-yet = Gan guth fós: íoslódáil ceann thíos. Go dtí sin tá na glaonna ina dtéacs.
vd-pilot = PÍOLÓTA
vd-controllers = RIALAITHEOIRÍ
vd-none = Aon cheann (téacs amháin)
vd-speaker = cainteoir
    .one = Duine de chainteoirí an ghutha (tarraing, nó cliceáil agus clóscríobh)
    .corpus = { $corpus } sna taifeadtaí
    .preview = Réamhamharc chun é a chloisteáil
vd-preview = RÉAMHAMHARC
    .facts = Éist leis ar an raidió
vd-vary = Rialaitheoir difriúil ag gach stáisiún
    .facts =
        Labhraíonn an túr, na cóngaracha, an imeacht agus GCA gach ceann le cainteoir difriúil den ghuth
        Is é a roghnaíodh thuas guth an túir
vd-installed = Suiteáilte
vd-licence-unknown = Ceadúnas anaithnid: féach MODEL_CARD an ghutha
vd-speakers = Cainteoirí: { $count }
vd-beside-game = in aice leis an gcluiche
    .facts = Aimsithe i bhfillteán glotha in aice leis an gcluiche: bain amach ansin é
vd-keep = COINNIGH
vd-delete =
    .facts = Baineann sé a chuid comhad (iarrann sé arís)
vd-deleted = { $name } scriosta
vd-download = Íoslódáil
vd-no-folder = Gan fillteán chun glotha a choinneáil (gan eolaire baile)
vd-download-button = ÍOSLÓDÁIL
    .facts =
        Ó huggingface.co/rhasspy/piper-voices
        Seiceáilte sula n-úsáidtear é
vd-open = OSCAIL
    .facts =
        Osclaíonn sé fillteán na nglotha
        Aimsítear glotha Piper (.onnx lena .onnx.json) a chuirtear anseo freisin
vd-folder = Fillteán na nglotha: { $path }
vd-downloading = Á íoslódáil { $name }
vd-installed-ok = { $name } suiteáilte
vd-cancelled = { $name }: cealaíodh an íoslódáil
vd-failed = { $name }: theip ar an íoslódáil: { $error }
vr-pilot = Píolótach { $id }
vr-on-radio = { $name } ar an raidió
vr-transmitting = Ag tarchur
vr-microphone = Micreafón: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Ag éisteacht...
vo-not-an-order = Guth: ní ordú é sin
vo-heard = Guth: ní ordú é "{ $words }"
vo-nothing-heard = Guth: níor chualathas faic
vo-unavailable = Guth: ní féidir "{ $order }" a ghlaoch anois
vo-no-model = Orduithe gutha: íoslódáil an tsamhail urlabhra i Roghanna > Fuaim
vo-error = Orduithe gutha: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Túr
# OPTIONS > SOUND.
vo-section = Orduithe gutha
vo-privacy = Aithnítear ar do ríomhaire é: ní sheoltar do ghuth áit ar bith
vo-installed = Samhail urlabhra: Whisper tiny
vo-download = ÍOSLÓDÁIL AN tSAMHAIL URLABHRA ({ $size } MB)
    .facts =
        Whisper tiny ó OpenAI, ó huggingface.co/onnx-community
        Seiceáiltear í sula n-úsáidtear í
vo-downloading = An tsamhail urlabhra á híoslódáil
vo-failed = Theip ar an íoslódáil: { $error }
vo-delete =
    .facts = Baineann sé comhaid na samhla urlabhra (iarrann sé arís)
vo-mode-off = As
    .facts = Gan ghuth: an roghchlár raidió agus na heochracha amháin
vo-mode-key = Brúigh agus labhair
    .facts =
        Coinnigh síos eochair an ordaithe ghutha ({ $key }, nó cnaipe joystick nó VR sannta di), abair an t-ordú i mBéarla, scaoil
        Abair leagan Béarla líne an roghchláir raidió, léi féin nó i ndiaidh an té a bhfuil tú ag glaoch air: "Two, cover me"
        Is féidir orduithe an chábáin a rá freisin: "Fearas tuirlingthe"
vo-mode-auto = Uathoibríoch
    .facts =
        Abair ordú i mBéarla am ar bith: glactar leis nuair a stadann tú
        Is fearr cluasán; ní chloistear faic fad is atá an raidió ag caint
        Oibríonn eochair an ordaithe ghutha freisin
vo-english = Orduithe gutha i mBéarla
    .facts = Níl Gaeilge ag Whisper: is i mBéarla a deirtear na horduithe
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LIOSTA ORDUITHE
    .facts = Gach líne is féidir leat a rá, sa teanga a n-éistear léi
vo-list-intro = Abair líne léi féin, nó tar éis ainm an té a bhfuil tú ag glaoch air. Braitheann na horduithe atá ar fáil ar an aerárthach agus ar an gcás.
vo-list-language = Teanga na n-orduithe: { $language }
vo-list-callers = Is féidir leat tosú le: { $names }
vo-list-to-pilot = Criú: do phíolóta
vo-list-to-seat = Criú: an suíochán eile
