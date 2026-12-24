## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Toranj
atc-station-ground = { $base } Zemlja
atc-station-approach = { $base } Prilaz
atc-station-departure = { $base } Odlazak
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = vjetar: tišina
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vjetar { $from }, brzina { $knots }
atc-wind-gusting = vjetar { $from }, brzina { $knots }, na mahove { $gust }
atc-visibility-good = vidljivost 10 kilometara ili više
atc-visibility = vidljivost { $km } { $km ->
        [one] kilometar
        [few] kilometra
       *[other] kilometara
    }
# $feet: cloud base.
atc-ceiling = baza oblaka { $feet }
atc-sky-clear = vedro
atc-field-ifr = na aerodromu IFR uvjeti
atc-field-vfr = na aerodromu VFR uvjeti
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = sjeverno
atc-northeast = sjeveroistočno
atc-east = istočno
atc-southeast = jugoistočno
atc-south = južno
atc-southwest = jugozapadno
atc-west = zapadno
atc-northwest = sjeverozapadno

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Bilo koja postaja, { $callsign }, provjera veze
atc-request-weather = { $station }, { $callsign }, tražim vremenske podatke
atc-request-approach = { $station }, { $callsign }, tražim prilaz
atc-request-vectors = { $station }, { $callsign }, tražim vektoriranje
atc-ready-taxi = { $station }, { $callsign }, spreman za vožnju
atc-ready-pad = { $station }, { $callsign }, spreman za polijetanje s helidroma
atc-ready-runway = { $station }, { $callsign }, spreman za polijetanje, staza { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    } { $direction }, u dolasku
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    } { $direction }, dolazim na slijetanje
atc-straight-in = { $station }, { $callsign }, izravni prilaz, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    }, podvozje spušteno
atc-initial = { $station }, { $callsign }, initial, staza { $runway }
atc-base = { $callsign }, bazna dionica, podvozje spušteno
atc-runway-in-sight = { $callsign }, vidim stazu

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, na zemlji ste, javite se ponovno kad budete u zraku
atc-radar-contact = { $callsign }, radarski kontakt, nastavite
atc-vectors = { $callsign }, radarski kontakt, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    } { $direction } od baze { $base }, letite smjer { $heading }, javite { $report } { $report ->
        [one] milju
        [few] milje
       *[other] milja
    }
atc-taxi = { $callsign }, vozite do staze { $runway }, { $wind }
atc-line-up = { $callsign }, staza { $runway }, poravnajte se i čekajte, promet na finalu
atc-takeoff-pad = { $callsign }, { $wind }, polijetanje odobreno
atc-takeoff = { $callsign }, { $wind }, staza { $runway }, polijetanje odobreno
atc-frequency-change = { $callsign }, promjena frekvencije odobrena
atc-departed = { $callsign }, radarski kontakt, penjite prema planu leta, nastavite vlastitom navigacijom
atc-closed-divert = { $callsign }, baza { $base } je zatvorena, preusmjerite se na bazu { $divert }, smjer { $heading }, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    }
atc-closed-no-divert = { $callsign }, baza { $base } je zatvorena, nema zamjenskog aerodroma, sletite po vlastitoj procjeni
atc-cleared-helipad = { $callsign }, odobreno slijetanje na helidrom
atc-expect-gca = { $callsign }, radarski kontakt, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    } { $direction }, očekujte GCA na stazu { $runway }, letite smjer { $heading }
atc-descend = spustite se i držite 2.000
atc-expect-overhead = { $callsign }, radarski kontakt, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    } { $direction }, očekujte overhead prilaz, staza { $runway }, javite initial
atc-service-terminated = { $callsign }, radarska usluga završena
atc-break = { $callsign }, staza { $runway }, break iznad praga, javite baznu, podvozje spušteno
atc-break-number-two = { $callsign }, staza { $runway }, vi ste broj dva, break iznad praga, javite baznu, podvozje spušteno
atc-go-around-gear = { $callsign }, novi krug, novi krug, podvozje vam je uvučeno
atc-check-gear = { $callsign }, provjerite je li podvozje spušteno
atc-missed-approach = { $callsign }, neuspjeli prilaz, letite u smjeru staze, penjite i držite 2.000
atc-re-enter = { $callsign }, ponovno na initial
atc-continue = { $callsign }, nastavite, promet na stazi
atc-cleared-land = { $callsign }, { $wind }, staza { $runway }, slijetanje odobreno
atc-go-around-traffic = { $callsign }, novi krug, promet na stazi
atc-welcome = { $callsign }, dobro došli kući
atc-welcome-taxi = { $callsign }, dobro došli kući, vozite na stajanku
atc-turn-right = { $callsign }, skrenite desno, smjer { $heading }
atc-turn-left = { $callsign }, skrenite lijevo, smjer { $heading }
atc-established = { $callsign }, na kursu, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    } do dodira, podvozje treba biti spušteno, počnite spuštanje po putanji poniranja
atc-too-far = { $callsign }, previše ste izvan kursa, penjite i držite 2.000
atc-decision-height = { $callsign }, na visini odluke, javite vidite li stazu
atc-too-low = { $callsign }, prenisko, odmah penjite

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    } do dodira
atc-on-course = na kursu
atc-slightly-right = malo desno od kursa, skrenite na smjer { $heading }
atc-right = desno od kursa, skrenite na smjer { $heading }
atc-slightly-left = malo lijevo od kursa, skrenite na smjer { $heading }
atc-left = lijevo od kursa, skrenite na smjer { $heading }
atc-on-glidepath = na putanji poniranja
atc-well-above = znatno iznad putanje poniranja
atc-slightly-above = malo iznad putanje poniranja
atc-slightly-below = malo ispod putanje poniranja
atc-below = ispod putanje poniranja, prilagodite brzinu spuštanja
atc-check-wheels = provjerite je li podvozje spušteno
atc-continue-traffic = nastavite, promet na stazi
atc-cleared-runway = { $wind }, slijetanje odobreno, staza { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = tražim sliku
awacs-request-bogey-dope = bogey dope
awacs-request-support = tražim lovačku potporu
awacs-request-base = tražim najbliži prijateljski aerodrom
awacs-divert = { $callsign }, { $station }, preusmjeravanje: { $mission }, potvrdite prijam
awacs-wilco = { $station }, { $callsign }, wilco, preusmjeravam se

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = skupina, smjer { $bearing }, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    }
awacs-low = nisko
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = neprijateljska
awacs-hostile-helicopters = neprijateljski helikopteri
awacs-contacts = { $count } { $count ->
        [one] kontakt
        [few] kontakta
       *[other] kontakata
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = slika čista
awacs-single = jedina { $group }
awacs-groups = { $count } { $count ->
        [one] skupina
        [few] skupine
       *[other] skupina
    }
awacs-nearest = najbliža { $group }
awacs-next = sljedeća { $group }
awacs-third = treća { $group }
awacs-bogey-dope = bogey dope
awacs-clean = čisto
awacs-field = najbliži prijateljski aerodrom { $base }, smjer { $bearing }, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    }
awacs-deck = najbliža prijateljska paluba { $base }, smjer { $bearing }, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    }
awacs-no-field = negativno, nema otvorenog prijateljskog aerodroma
awacs-primary-destroyed = dobar učinak, glavni cilj uništen
awacs-secondary-destroyed = dobar učinak, sporedni cilj uništen
awacs-splash = primljeno, splash one
awacs-splash-clean = splash one, slika čista

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] jedan { $aircraft }
        [2] par { $aircraft }
        [one] { $count } zrakoplov { $aircraft }
       *[other] { $count } zrakoplova { $aircraft }
    }
awacs-scrambling-from = primljeno, iz baze { $base } dižemo { $fighters }, { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    } od vas
awacs-scrambling = primljeno, dižemo { $fighters }
awacs-committing = primljeno, prema vama šaljemo { $fighters }, udaljenost { $miles } { $miles ->
        [one] milja
        [few] milje
       *[other] milja
    }
awacs-en-route = pomoć je već na putu
awacs-unable = negativno, nema raspoloživih lovaca

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles kontakt, javi ball.
lso-ball = { $callsign }, ball, { $fuel }.
lso-roger = Roger ball.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Podvozje.
lso-wave-off-foul-deck = Wave off, wave off. Paluba zauzeta.
lso-power = Snaga.
lso-low = Nizak si.
lso-high = Visok si.
lso-come-left = Daj lijevo.
lso-right-lineup = Desno na os.
lso-fast = Brz si.
lso-slow = Spor si.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = UNIŠTEN
