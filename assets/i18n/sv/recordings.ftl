## The TOOLS screen and the recordings (src/recordings)

menu-tools = VERKTYG
    .facts = Målningsredigeraren, referensen och dina inspelningar
rec-title = INSPELNINGAR
    .facts = Se dina flygningar igen från vilket flygplan som helst
menu-auto-record = Spela in varje flygning
    .facts =
        Sparar varje flygning som en Tacview-inspelning (.acmi)
        Du hittar dem under: VERKTYG > INSPELNINGAR
rec-none = Inga inspelningar än. Dina flygningar visas här.
rec-play = SPELA UPP
    .facts = Spelar upp inspelningen i spelets värld
rec-delete-all = RADERA ALLA
    .facts = Radera alla inspelningar
rec-delete-all-ask = RADERA ALLA INSPELNINGAR?
rec-count = Inspelningar: { $count }
rec-reading = Läser inspelningen...
rec-not-in-vr = Inspelningar visas bara på skärmen, inte i VR.
rec-error-read = Filen kan inte läsas: { $error }
rec-error-format = Det här är ingen ACMI-textfil.
rec-error-theater = Inspelningen är inte från någon av spelets krigsskådeplatser.
rec-error-empty = Det finns inget att se i inspelningen.

## The bar while one plays

rec-bar =
    .play = Spela upp (blanksteg)
    .pause = Paus (blanksteg)
    .back = 10 sekunder bakåt (vänsterpil)
    .forward = 10 sekunder framåt (högerpil)
    .previous = Föregående flygplan (Page Up)
    .next = Nästa flygplan (Page Down)
rec-speed = Hastighet
rec-free-camera = Fri kamera
    .facts = Styr med { KEY("FreeCamera") }, Skift: snabbare, Ctrl: långsammare
rec-hide = DÖLJ
    .facts = Esc tar tillbaka fältet
rec-gone = borta
fm-end-playback = TILLBAKA TILL INSPELNINGAR
