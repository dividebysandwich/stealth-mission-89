## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Torre
atc-station-ground = { $base } Ground
atc-station-approach = { $base } Avvicinamento
atc-station-departure = { $base } Partenze
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = vento calmo
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vento { $from } a { $knots }
atc-wind-gusting = vento { $from } a { $knots }, raffiche { $gust }
atc-visibility-good = visibilità 10 chilometri o più
atc-visibility = visibilità { $km } { $km ->
        [one] chilometro
       *[other] chilometri
    }
# $feet: cloud base.
atc-ceiling = base nubi { $feet }
atc-sky-clear = cielo sereno
atc-field-ifr = campo IFR
atc-field-vfr = campo VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = a nord
atc-northeast = a nord-est
atc-east = a est
atc-southeast = a sud-est
atc-south = a sud
atc-southwest = a sud-ovest
atc-west = a ovest
atc-northwest = a nord-ovest

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = A tutte le stazioni, { $callsign }, prova radio
atc-request-weather = { $station }, { $callsign }, richiedo meteo
atc-request-approach = { $station }, { $callsign }, richiedo avvicinamento
atc-request-vectors = { $station }, { $callsign }, richiedo vettori
atc-ready-taxi = { $station }, { $callsign }, pronto al rullaggio
atc-ready-pad = { $station }, { $callsign }, pronto alla partenza dalla piazzola
atc-ready-runway = { $station }, { $callsign }, pronto alla partenza, pista { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    } { $direction }, in arrivo
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    } { $direction }, in arrivo per l'atterraggio
atc-straight-in = { $station }, { $callsign }, finale diretto a { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    }, carrello giù
atc-initial = { $station }, { $callsign }, iniziale, pista { $runway }
atc-base = { $callsign }, in base, carrello giù
atc-runway-in-sight = { $callsign }, pista in vista

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, siete a terra, richiamate quando in volo
atc-radar-contact = { $callsign }, contatto radar, proseguite
atc-vectors = { $callsign }, contatto radar, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    } { $direction } di { $base }, prua { $heading }, riportate a { $report } { $report ->
        [one] miglio
       *[other] miglia
    }
atc-taxi = { $callsign }, rullate alla pista { $runway }, { $wind }
atc-line-up = { $callsign }, pista { $runway }, allineatevi e attendete, traffico in finale
atc-takeoff-pad = { $callsign }, { $wind }, autorizzato al decollo
atc-takeoff = { $callsign }, { $wind }, pista { $runway }, autorizzato al decollo
atc-frequency-change = { $callsign }, cambio frequenza approvato
atc-departed = { $callsign }, contatto radar, salite come da piano di volo, riprendete la navigazione autonoma
atc-closed-divert = { $callsign }, il campo { $base } è chiuso, dirottate su { $divert }, prua { $heading }, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    }
atc-closed-no-divert = { $callsign }, il campo { $base } è chiuso, nessun campo alternato, atterrate a vostra discrezione
atc-cleared-helipad = { $callsign }, autorizzato all'atterraggio sulla piazzola
atc-expect-gca = { $callsign }, contatto radar, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    } { $direction }, prevedete GCA pista { $runway }, prua { $heading }
atc-descend = scendete e mantenete 2.000
atc-expect-overhead = { $callsign }, contatto radar, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    } { $direction }, prevedete overhead pista { $runway }, riportate iniziale
atc-service-terminated = { $callsign }, servizio radar terminato
atc-break = { $callsign }, pista { $runway }, break in testata, riportate base, carrello giù
atc-break-number-two = { $callsign }, pista { $runway }, numero due, break in testata, riportate base, carrello giù
atc-go-around-gear = { $callsign }, riattaccate, riattaccate, avete il carrello su
atc-check-gear = { $callsign }, controllate carrello giù
atc-missed-approach = { $callsign }, mancato avvicinamento, mantenete prua pista, salite e mantenete 2.000
atc-re-enter = { $callsign }, rientrate all'iniziale
atc-continue = { $callsign }, continuate, traffico in pista
atc-cleared-land = { $callsign }, { $wind }, pista { $runway }, autorizzato all'atterraggio
atc-go-around-traffic = { $callsign }, riattaccate, traffico in pista
atc-welcome = { $callsign }, bentornato a casa
atc-welcome-taxi = { $callsign }, bentornato a casa, rullate al parcheggio
atc-turn-right = { $callsign }, virate a destra prua { $heading }
atc-turn-left = { $callsign }, virate a sinistra prua { $heading }
atc-established = { $callsign }, in asse, a { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    } dal punto di contatto, il carrello deve essere giù, iniziate la discesa sul sentiero
atc-too-far = { $callsign }, troppo fuori asse, salite e mantenete 2.000
atc-decision-height = { $callsign }, alla quota di decisione, confermate pista in vista?
atc-too-low = { $callsign }, troppo basso, salite immediatamente

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    } dal contatto
atc-on-course = in asse
atc-slightly-right = leggermente a destra dell'asse, virate prua { $heading }
atc-right = a destra dell'asse, virate prua { $heading }
atc-slightly-left = leggermente a sinistra dell'asse, virate prua { $heading }
atc-left = a sinistra dell'asse, virate prua { $heading }
atc-on-glidepath = sul sentiero
atc-well-above = molto sopra il sentiero
atc-slightly-above = leggermente sopra il sentiero
atc-slightly-below = leggermente sotto il sentiero
atc-below = sotto il sentiero, correggete il rateo di discesa
atc-check-wheels = controllate carrello giù
atc-continue-traffic = continuate, traffico in pista
atc-cleared-runway = { $wind }, autorizzato all'atterraggio pista { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = richiedo situazione
awacs-request-bogey-dope = bogey dope
awacs-request-support = richiedo supporto caccia
awacs-request-base = richiedo il campo amico più vicino
awacs-divert = { $callsign }, { $station }, dirottamento: { $mission }, confermate ricezione
awacs-wilco = { $station }, { $callsign }, wilco, dirotto

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = gruppo rilevamento { $bearing }, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    }
awacs-low = basso
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = ostile
awacs-hostile-helicopters = elicotteri ostili
awacs-contacts = { $count } { $count ->
        [one] contatto
       *[other] contatti
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = situazione pulita
awacs-single = un solo { $group }
awacs-groups = { $count } { $count ->
        [one] gruppo
       *[other] gruppi
    }
awacs-nearest = il più vicino: { $group }
awacs-next = prossimo { $group }
awacs-third = terzo { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = campo amico più vicino: { $base }, rilevamento { $bearing }, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    }
awacs-deck = ponte amico più vicino: { $base }, rilevamento { $bearing }, { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    }
awacs-no-field = negativo, nessun campo amico aperto
awacs-primary-destroyed = buon effetto, obiettivo primario distrutto
awacs-secondary-destroyed = buon effetto, obiettivo secondario distrutto
awacs-splash = ricevuto, splash one
awacs-splash-clean = splash one, situazione pulita

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] un { $aircraft }
        [2] una coppia di { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = ricevuto, decollo su allarme da { $base }: { $fighters }, a { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    } da voi
awacs-scrambling = ricevuto, decollo su allarme: { $fighters }
awacs-committing = ricevuto, in arrivo da voi: { $fighters }, a { $miles } { $miles ->
        [one] miglio
       *[other] miglia
    }
awacs-en-route = i rinforzi sono già in arrivo
awacs-unable = negativo, nessun caccia disponibile

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles, contatto, chiamate la palla.
lso-ball = { $callsign }, palla, { $fuel }.
lso-roger = Ricevuto, palla.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Carrello.
lso-wave-off-foul-deck = Wave off, wave off. Ponte occupato.
lso-power = Motore.
lso-low = Siete bassi.
lso-high = Siete alti.
lso-come-left = Venite a sinistra.
lso-right-lineup = A destra per l'allineamento.
lso-fast = Siete veloci.
lso-slow = Siete lenti.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = DISTRUTTO
