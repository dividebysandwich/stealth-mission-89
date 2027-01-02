## The TOOLS screen and the recordings (src/recordings)

menu-tools = ALATI
    .facts = Uređivač bojanja, pregled i vaše snimke
rec-title = SNIMKE
    .facts = Pogledajte svoje letove ponovno iz bilo koje letjelice
menu-auto-record = Snimaj svaki let
    .facts =
        Sprema svaki let kao Tacview snimku (.acmi)
        Nalaze se u: ALATI > SNIMKE
rec-none = Još nema snimki. Vaši letovi pojavit će se ovdje.
rec-play = PUSTI
    .facts = Prikazuje snimku u svijetu igre
rec-delete-all = OBRIŠI SVE
    .facts = Obriši sve snimke
rec-delete-all-ask = OBRISATI SVE SNIMKE?
rec-count = Snimke: { $count }
rec-reading = Čitanje snimke...
rec-not-in-vr = Snimke se prikazuju samo na monitoru, ne u VR-u.
rec-error-read = Datoteka se ne može pročitati: { $error }
rec-error-format = Ovo nije ACMI tekstualna datoteka.
rec-error-theater = Ova snimka nije s bojišta igre.
rec-error-empty = U ovoj snimci nema ništa za vidjeti.

## The bar while one plays

rec-bar =
    .play = Pusti (razmaknica)
    .pause = Pauza (razmaknica)
    .back = 10 sekundi natrag (strelica lijevo)
    .forward = 10 sekundi naprijed (strelica desno)
    .previous = Prethodna letjelica (Page Up)
    .next = Sljedeća letjelica (Page Down)
rec-speed = Brzina
rec-free-camera = Slobodna kamera
    .facts = Upravljanje s { KEY("FreeCamera") }, Shift: brže, Ctrl: sporije
rec-hide = SAKRIJ
    .facts = Esc vraća traku
rec-gone = nestao
fm-end-playback = NATRAG NA SNIMKE
