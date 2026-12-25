## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Torre
atc-station-ground = { $base } Rodadura
atc-station-approach = { $base } Aproximación
atc-station-departure = { $base } Salidas
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = viento en calma
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = viento { $from } a { $knots }
atc-wind-gusting = viento { $from } a { $knots }, rachas de { $gust }
atc-visibility-good = visibilidad 10 kilómetros o más
atc-visibility = visibilidad { $km } { $km ->
        [one] kilómetro
       *[other] kilómetros
    }
# $feet: cloud base.
atc-ceiling = techo { $feet }
atc-sky-clear = cielo despejado
atc-field-ifr = campo en IFR
atc-field-vfr = campo en VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = al norte
atc-northeast = al noreste
atc-east = al este
atc-southeast = al sureste
atc-south = al sur
atc-southwest = al suroeste
atc-west = al oeste
atc-northwest = al noroeste

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Cualquier estación, { $callsign }, prueba de radio
atc-request-weather = { $station }, { $callsign }, solicito meteorología
atc-request-approach = { $station }, { $callsign }, solicito aproximación
atc-request-vectors = { $station }, { $callsign }, solicito vectores
atc-ready-taxi = { $station }, { $callsign }, listo para rodar
atc-ready-pad = { $station }, { $callsign }, listo para salir del helipuerto
atc-ready-runway = { $station }, { $callsign }, listo para salir, pista { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milla
       *[other] millas
    } { $direction }, de regreso
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milla
       *[other] millas
    } { $direction }, de regreso para aterrizar
atc-straight-in = { $station }, { $callsign }, final directa a { $miles } { $miles ->
        [one] milla
       *[other] millas
    }, tren abajo
atc-initial = { $station }, { $callsign }, inicial, pista { $runway }
atc-base = { $callsign }, en base, tren abajo
atc-runway-in-sight = { $callsign }, pista a la vista

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, está en tierra, repita cuando esté en el aire
atc-radar-contact = { $callsign }, contacto radar, continúe
atc-vectors = { $callsign }, contacto radar, { $miles } { $miles ->
        [one] milla
       *[other] millas
    } { $direction } de { $base }, vuele rumbo { $heading }, notifique a { $report } { $report ->
        [one] milla
       *[other] millas
    }
atc-taxi = { $callsign }, ruede a pista { $runway }, { $wind }
atc-line-up = { $callsign }, pista { $runway }, alinee y mantenga, tráfico en final
atc-takeoff-pad = { $callsign }, { $wind }, autorizado a despegar
atc-takeoff = { $callsign }, { $wind }, pista { $runway }, autorizado a despegar
atc-frequency-change = { $callsign }, cambio de frecuencia aprobado
atc-departed = { $callsign }, contacto radar, ascienda según plan de vuelo, reanude navegación propia
atc-closed-divert = { $callsign }, el campo { $base } está cerrado, desvíese a { $divert }, rumbo { $heading }, { $miles } { $miles ->
        [one] milla
       *[other] millas
    }
atc-closed-no-divert = { $callsign }, el campo { $base } está cerrado, no hay campo alternativo, aterrice a su discreción
atc-cleared-helipad = { $callsign }, autorizado a aterrizar en el helipuerto
atc-expect-gca = { $callsign }, contacto radar, { $miles } { $miles ->
        [one] milla
       *[other] millas
    } { $direction }, espere GCA pista { $runway }, vuele rumbo { $heading }
atc-descend = descienda y mantenga 2000
atc-expect-overhead = { $callsign }, contacto radar, { $miles } { $miles ->
        [one] milla
       *[other] millas
    } { $direction }, espere overhead pista { $runway }, notifique inicial
atc-service-terminated = { $callsign }, servicio radar terminado
atc-break = { $callsign }, pista { $runway }, break en cabecera, notifique base, tren abajo
atc-break-number-two = { $callsign }, pista { $runway }, número dos, break en cabecera, notifique base, tren abajo
atc-go-around-gear = { $callsign }, motor y al aire, motor y al aire, tiene el tren arriba
atc-check-gear = { $callsign }, compruebe tren abajo
atc-missed-approach = { $callsign }, aproximación frustrada, mantenga rumbo de pista, ascienda y mantenga 2000
atc-re-enter = { $callsign }, vuelva a inicial
atc-continue = { $callsign }, continúe, tráfico en la pista
atc-cleared-land = { $callsign }, { $wind }, pista { $runway }, autorizado a aterrizar
atc-go-around-traffic = { $callsign }, motor y al aire, tráfico en la pista
atc-welcome = { $callsign }, bienvenido a casa
atc-welcome-taxi = { $callsign }, bienvenido a casa, ruede al aparcamiento
atc-turn-right = { $callsign }, vire a la derecha rumbo { $heading }
atc-turn-left = { $callsign }, vire a la izquierda rumbo { $heading }
atc-established = { $callsign }, en el eje, a { $miles } { $miles ->
        [one] milla
       *[other] millas
    } del punto de toma, el tren debe estar abajo, inicie el descenso en la senda
atc-too-far = { $callsign }, demasiado desviado del eje, ascienda y mantenga 2000
atc-decision-height = { $callsign }, en altura de decisión, ¿pista a la vista?
atc-too-low = { $callsign }, demasiado bajo, ascienda inmediatamente

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] milla
       *[other] millas
    } para la toma
atc-on-course = en el eje
atc-slightly-right = ligeramente a la derecha del eje, vire rumbo { $heading }
atc-right = a la derecha del eje, vire rumbo { $heading }
atc-slightly-left = ligeramente a la izquierda del eje, vire rumbo { $heading }
atc-left = a la izquierda del eje, vire rumbo { $heading }
atc-on-glidepath = en la senda
atc-well-above = muy por encima de la senda
atc-slightly-above = ligeramente por encima de la senda
atc-slightly-below = ligeramente por debajo de la senda
atc-below = por debajo de la senda, ajuste el régimen de descenso
atc-check-wheels = compruebe tren abajo
atc-continue-traffic = continúe, tráfico en la pista
atc-cleared-runway = { $wind }, autorizado a aterrizar pista { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = solicito panorama
awacs-request-bogey-dope = bogey dope
awacs-request-support = solicito apoyo de cazas
awacs-request-base = solicito el campo amigo más cercano
awacs-divert = { $callsign }, { $station }, desvío: { $mission }, ¿me copia?
awacs-wilco = { $station }, { $callsign }, wilco, desviándome

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grupo marcación { $bearing }, { $miles } { $miles ->
        [one] milla
       *[other] millas
    }
awacs-low = bajo
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = hostil
awacs-hostile-helicopters = helicópteros hostiles
awacs-contacts = { $count } { $count ->
        [one] contacto
       *[other] contactos
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = panorama limpio
awacs-single = un solo { $group }
awacs-groups = { $count } { $count ->
        [one] grupo
       *[other] grupos
    }
awacs-nearest = el más cercano: { $group }
awacs-next = siguiente { $group }
awacs-third = tercer { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = campo amigo más cercano: { $base }, marcación { $bearing }, { $miles } { $miles ->
        [one] milla
       *[other] millas
    }
awacs-deck = cubierta amiga más cercana: { $base }, marcación { $bearing }, { $miles } { $miles ->
        [one] milla
       *[other] millas
    }
awacs-no-field = negativo, ningún campo amigo abierto
awacs-primary-destroyed = buen efecto, objetivo principal destruido
awacs-secondary-destroyed = buen efecto, objetivo secundario destruido
awacs-splash = recibido, splash one
awacs-splash-clean = splash one, panorama limpio

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] un { $aircraft }
        [2] una pareja de { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = recibido, despegue de alerta desde { $base }: { $fighters }, a { $miles } { $miles ->
        [one] milla
       *[other] millas
    } de usted
awacs-scrambling = recibido, despegue de alerta: { $fighters }
awacs-committing = recibido, en camino hacia usted: { $fighters }, a { $miles } { $miles ->
        [one] milla
       *[other] millas
    }
awacs-en-route = la ayuda ya está en camino
awacs-unable = negativo, no hay cazas disponibles

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles, contacto, cante la bola.
lso-ball = { $callsign }, bola, { $fuel }.
lso-roger = Recibido, bola.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. El tren.
lso-wave-off-foul-deck = Wave off, wave off. Cubierta ocupada.
lso-power = Motor.
lso-low = Va bajo.
lso-high = Va alto.
lso-come-left = Venga a la izquierda.
lso-right-lineup = A la derecha, al eje.
lso-fast = Va rápido.
lso-slow = Va lento.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = DESTRUIDO
