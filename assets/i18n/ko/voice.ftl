vd-title = 음성
vd-back = 옵션으로 돌아갑니다
vd-radio-voices = 무선 음성
vd-none-yet = 아직 음성이 없습니다. 아래에서 내려받으십시오. 그때까지 호출은 텍스트입니다.
vd-pilot = 조종사
vd-controllers = 관제사
vd-none = 없음 (텍스트만)
vd-speaker = 화자
    .one = 음성의 화자 중 하나 (끌거나, 클릭 후 입력)
    .corpus = 녹음 속 { $corpus }
    .preview = 미리 들어 보기
vd-preview = 미리 듣기
    .facts = 무선으로 듣기
vd-vary = 스테이션마다 다른 관제사
    .facts =
        관제탑, 접근, 출발, GCA가 각각 음성의 다른 화자로 말합니다
        관제탑은 위에서 고른 화자입니다
vd-installed = 설치됨
vd-licence-unknown = 라이선스 알 수 없음: 음성의 MODEL_CARD 참조
vd-speakers = 화자: { $count }
vd-beside-game = 게임 옆
    .facts = 게임 옆 음성 폴더에서 발견됨: 그곳에서 제거하십시오
vd-keep = 유지
vd-delete =
    .facts = 파일을 삭제합니다 (다시 확인합니다)
vd-deleted = { $name } 삭제됨
vd-download = 내려받기
vd-no-folder = 음성을 보관할 폴더가 없습니다 (홈 디렉터리 없음)
vd-download-button = 다운로드
    .facts =
        huggingface.co/rhasspy/piper-voices에서
        사용하기 전에 검증됩니다
vd-open = 열기
    .facts =
        음성 폴더를 엽니다
        여기에 둔 Piper 음성 (.onnx와 .onnx.json)도 찾아집니다
vd-folder = 음성 폴더: { $path }
vd-downloading = { $name } 내려받는 중
vd-installed-ok = { $name } 설치됨
vd-cancelled = { $name }: 내려받기 취소됨
vd-failed = { $name }: 내려받기 실패: { $error }
vr-pilot = 조종사 { $id }
vr-on-radio = { $name } 무선 중
vr-transmitting = 송신 중
vr-microphone = 마이크: { $error }

# Voice orders (src/voice_command): the radio menu's calls said instead of picked.
# The cockpit's notices panel.
vo-listening = 듣는 중...
vo-not-an-order = 음성: 명령이 아닙니다
vo-heard = 음성: "{ $words }"은(는) 명령이 아닙니다
vo-nothing-heard = 음성: 아무것도 들리지 않았습니다
vo-unavailable = 음성: "{ $order }"은(는) 지금 호출할 수 없습니다
vo-no-model = 음성 명령: 옵션 > 사운드에서 음성 인식 모델을 내려받으십시오
vo-error = 음성 명령: { $error }
# Said before a call to the controllers ("Tower, request approach").
voice-call-tower = 타워
# OPTIONS > SOUND.
vo-section = 음성 명령
vo-privacy = 이 컴퓨터에서 인식합니다: 목소리는 어디에도 전송되지 않습니다
vo-installed = 음성 인식 모델: Whisper tiny
vo-download = 음성 인식 모델 내려받기 ({ $size } MB)
    .facts =
        OpenAI의 Whisper tiny, huggingface.co/onnx-community에서
        사용하기 전에 검증됩니다
vo-downloading = 음성 인식 모델 내려받는 중
vo-failed = 내려받기 실패: { $error }
vo-delete =
    .facts = 음성 인식 모델의 파일을 삭제합니다 (다시 확인합니다)
vo-mode-off = 끔
    .facts = 음성 없음: 무전 메뉴와 키만 사용
vo-mode-key = 눌러서 말하기
    .facts =
        음성 명령 키 ({ $key } 또는 여기에 할당한 조이스틱/VR 버튼)를 누른 채 명령을 말하고 놓으십시오
        무선 메뉴의 문구를 그대로, 또는 호출 대상 뒤에 말하십시오: "2번기, 엄호하라"
        조종석 명령도 말할 수 있습니다: "기어"
vo-mode-auto = 자동
    .facts =
        언제든지 명령을 말하십시오: 말을 멈추면 접수됩니다
        헤드셋을 권장합니다. 무선이 말하는 동안에는 듣지 않습니다
        음성 명령 키도 작동합니다
vo-english = 영어 음성 명령
    .facts = 게임 언어와 관계없이 명령을 영어로 말합니다
# LIST OF COMMANDS (OPTIONS > SOUND): the button, then its window.
vo-list = 명령 목록
    .facts = 인식하는 언어로 말할 수 있는 모든 명령
vo-list-intro = 명령만 말하거나 호출 대상의 이름을 먼저 말하세요. 사용할 수 있는 명령은 기체와 상황에 따라 다릅니다.
vo-list-language = 명령 언어: { $language }
vo-list-callers = 먼저 말할 수 있는 이름: { $names }
vo-list-to-pilot = 승무원: 조종사
vo-list-to-seat = 승무원: 다른 좌석
