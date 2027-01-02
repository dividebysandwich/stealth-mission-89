## The TOOLS screen and the recordings (src/recordings)

menu-tools = TOOLS
    .facts = The livery editor, the reference and your recordings
rec-title = RECORDINGS
    .facts = Watch your flights again, from any aircraft in them
menu-auto-record = Record every flight
    .facts =
        Saves every flight as a Tacview recording (.acmi)
        You find them under: TOOLS > RECORDINGS
rec-none = No recordings yet. Your flights will be listed here.
rec-play = PLAY
    .facts = Plays the recording in the game's world
rec-delete-all = DELETE ALL
    .facts = Delete all the recordings
rec-delete-all-ask = DELETE ALL THE RECORDINGS?
rec-count = Recordings: { $count }
rec-reading = Reading the recording...
rec-not-in-vr = Recordings play on the monitor only, not in VR.
rec-error-read = The file cannot be read: { $error }
rec-error-format = This is not an ACMI text file.
rec-error-theater = This recording is not of one of the game's theaters.
rec-error-empty = There is nothing to see in this recording.

## The bar while one plays

rec-bar =
    .play = Play (Space)
    .pause = Pause (Space)
    .back = 10 seconds back (left arrow)
    .forward = 10 seconds on (right arrow)
    .previous = Previous aircraft (Page Up)
    .next = Next aircraft (Page Down)
rec-speed = Speed
rec-free-camera = Free camera
    .facts = Fly it with { KEY("FreeCamera") }, Shift: faster, Ctrl: slower
rec-hide = HIDE
    .facts = Esc brings the bar back
rec-gone = gone
fm-end-playback = BACK TO RECORDINGS
