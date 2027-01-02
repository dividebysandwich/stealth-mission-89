## The TOOLS screen and the recordings (src/recordings)

menu-tools = TYÖKALUT
    .facts = Maalauseditori, hakuteos ja tallenteesi
rec-title = TALLENTEET
    .facts = Katso lentosi uudelleen mistä tahansa koneesta
menu-auto-record = Tallenna jokainen lento
    .facts =
        Tallentaa jokaisen lennon Tacview-tallenteena (.acmi)
        Ne löytyvät kohdasta: TYÖKALUT > TALLENTEET
rec-none = Ei vielä tallenteita. Lentosi näkyvät täällä.
rec-play = TOISTA
    .facts = Toistaa tallenteen pelin maailmassa
rec-delete-all = POISTA KAIKKI
    .facts = Poista kaikki tallenteet
rec-delete-all-ask = POISTETAANKO KAIKKI TALLENTEET?
rec-count = Tallenteet: { $count }
rec-reading = Luetaan tallennetta...
rec-not-in-vr = Tallenteet toistetaan vain näytöllä, ei VR:ssä.
rec-error-read = Tiedostoa ei voi lukea: { $error }
rec-error-format = Tämä ei ole ACMI-tekstitiedosto.
rec-error-theater = Tallenne ei ole mistään pelin sotanäyttämöstä.
rec-error-empty = Tallenteessa ei ole mitään nähtävää.

## The bar while one plays

rec-bar =
    .play = Toista (välilyönti)
    .pause = Tauko (välilyönti)
    .back = 10 sekuntia taaksepäin (vasen nuoli)
    .forward = 10 sekuntia eteenpäin (oikea nuoli)
    .previous = Edellinen kone (Page Up)
    .next = Seuraava kone (Page Down)
rec-speed = Nopeus
rec-free-camera = Vapaa kamera
    .facts = Ohjaa näppäimillä { KEY("FreeCamera") }, Vaihto: nopeammin, Ctrl: hitaammin
rec-hide = PIILOTA
    .facts = Esc tuo palkin takaisin
rec-gone = poissa
fm-end-playback = TAKAISIN TALLENTEISIIN
