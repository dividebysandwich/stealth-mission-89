## The TOOLS screen and the recordings (src/recordings)

menu-tools = 도구
    .facts = 도색 편집기, 레퍼런스, 비행 기록
rec-title = 비행 기록
    .facts = 자신의 비행을 어느 기체에서든 다시 볼 수 있습니다
menu-auto-record = 모든 비행 기록
    .facts =
        비행마다 Tacview 기록(.acmi)을 저장합니다
        위치: 도구 > 비행 기록
rec-none = 아직 기록이 없습니다. 비행하면 여기에 표시됩니다.
rec-play = 재생
    .facts = 기록을 게임 세계에서 재생합니다
rec-delete-all = 모두 삭제
    .facts = 모든 기록 삭제
rec-delete-all-ask = 모든 기록을 삭제할까요?
rec-count = 기록: { $count }
rec-reading = 기록을 읽는 중...
rec-not-in-vr = 기록은 모니터에서만 재생되며 VR에서는 재생되지 않습니다.
rec-error-read = 파일을 읽을 수 없습니다: { $error }
rec-error-format = ACMI 텍스트 파일이 아닙니다.
rec-error-theater = 게임의 전역에서 만든 기록이 아닙니다.
rec-error-empty = 이 기록에는 볼 것이 없습니다.

## The bar while one plays

rec-bar =
    .play = 재생 (스페이스)
    .pause = 일시 정지 (스페이스)
    .back = 10초 뒤로 (왼쪽 화살표)
    .forward = 10초 앞으로 (오른쪽 화살표)
    .previous = 이전 기체 (Page Up)
    .next = 다음 기체 (Page Down)
rec-speed = 속도
rec-free-camera = 자유 카메라
    .facts = { KEY("FreeCamera") }로 이동, Shift: 빠르게, Ctrl: 느리게
rec-hide = 숨기기
    .facts = Esc를 누르면 막대가 다시 나타납니다
rec-gone = 사라짐
fm-end-playback = 비행 기록으로 돌아가기
