vd-title = VOZES
vd-back = Voltar às opções
vd-radio-voices = Vozes do rádio
vd-none-yet = Ainda sem voz: baixe uma abaixo. Até lá as chamadas são texto.
vd-pilot = PILOTO
vd-controllers = CONTROLADORES
vd-none = Nenhuma (só texto)
vd-speaker = locutor
    .one = Um dos locutores da voz (arraste, ou clique e digite)
    .corpus = { $corpus } nas gravações
    .preview = Pré-ouvir para escutá-lo
vd-preview = PRÉ-OUVIR
    .facts = Ouvi-lo no rádio
vd-vary = Um controlador diferente em cada estação
    .facts =
        Torre, aproximação, saída e GCA falam cada um com outro locutor da voz
        O da torre é o escolhido acima
vd-installed = Instaladas
vd-licence-unknown = Licença desconhecida: veja o MODEL_CARD da voz
vd-speakers = Locutores: { $count }
vd-beside-game = ao lado do jogo
    .facts = Encontrada numa pasta de vozes ao lado do jogo: remova-a lá
vd-keep = MANTER
vd-delete =
    .facts = Remove os seus arquivos (pergunta de novo)
vd-deleted = { $name } apagada
vd-download = Baixar
vd-no-folder = Nenhuma pasta para guardar as vozes (sem pasta pessoal)
vd-download-button = BAIXAR
    .facts =
        De huggingface.co/rhasspy/piper-voices
        Verificada antes de ser usada
vd-open = ABRIR
    .facts =
        Abre a pasta das vozes
        Vozes Piper (.onnx com o seu .onnx.json) colocadas aqui também são encontradas
vd-folder = Pasta das vozes: { $path }
vd-downloading = Baixando { $name }
vd-installed-ok = { $name } instalada
vd-cancelled = { $name }: download cancelado
vd-failed = { $name }: falha no download: { $error }
vr-pilot = Piloto { $id }
vr-on-radio = { $name } no rádio
vr-transmitting = Transmitindo
vr-microphone = Microfone: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = Ouvindo...
vo-not-an-order = Voz: não é uma ordem
vo-heard = Voz: "{ $words }" não é uma ordem
vo-nothing-heard = Voz: nada foi ouvido
vo-unavailable = Voz: "{ $order }" não é possível agora
vo-no-model = Ordens de voz: baixe o modelo de fala em Opções > Som
vo-error = Ordens de voz: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = Torre
# OPTIONS > SOUND.
vo-section = Ordens de voz
vo-privacy = Reconhecimento no seu computador: sua voz não é enviada a lugar nenhum
vo-installed = Modelo de fala: Whisper tiny
vo-download = BAIXAR O MODELO DE FALA ({ $size } MB)
    .facts =
        Whisper tiny da OpenAI, de huggingface.co/onnx-community
        Verificado antes de ser usado
vo-downloading = Baixando o modelo de fala
vo-failed = Falha no download: { $error }
vo-delete =
    .facts = Remove os arquivos do modelo de fala (pergunta de novo)
vo-mode-off = Desligado
    .facts = Sem voz: só o menu de rádio e as teclas
vo-mode-key = Aperte para falar
    .facts =
        Segure a tecla de ordem de voz ({ $key }, ou um botão de joystick ou VR atribuído a ela), diga a ordem, solte
        Diga a linha do menu de rádio, sozinha ou depois de quem você chama: "Dois, me cubra"
        Os comandos da cabine também podem ser ditos: "Trem de pouso"
vo-mode-auto = Automático
    .facts =
        Diga uma ordem a qualquer momento: ela é aceita quando você faz uma pausa
        O ideal é usar um headset; nada é ouvido enquanto o rádio fala
        A tecla de ordem de voz também funciona
vo-english = Ordens de voz em inglês
    .facts = Dizer as ordens em inglês, seja qual for o idioma do jogo
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = LISTA DE COMANDOS
    .facts = Todas as frases que você pode dizer, no idioma reconhecido
vo-list-intro = Diga uma frase sozinha ou depois do nome de quem você chama. As ordens disponíveis dependem da aeronave e da situação.
vo-list-language = Idioma das ordens: { $language }
vo-list-callers = Você pode começar com: { $names }
vo-list-to-pilot = Tripulação: seu piloto
vo-list-to-seat = Tripulação: o outro assento
