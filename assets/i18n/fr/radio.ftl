## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = { $base } Tour
atc-station-ground = { $base } Sol
atc-station-approach = { $base } Approche
atc-station-departure = { $base } Départ
atc-station-gca = { $base } GCA

## Wind, weather and directions (parts of other calls)

atc-wind-calm = vent calme
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vent { $from } pour { $knots }
atc-wind-gusting = vent { $from } pour { $knots }, rafales { $gust }
atc-visibility-good = visibilité 10 kilomètres ou plus
atc-visibility = visibilité { $km } { $km ->
        [one] kilomètre
       *[other] kilomètres
    }
# $feet: cloud base.
atc-ceiling = plafond { $feet }
atc-sky-clear = ciel clair
atc-field-ifr = terrain en IFR
atc-field-vfr = terrain en VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = au nord
atc-northeast = au nord-est
atc-east = à l'est
atc-southeast = au sud-est
atc-south = au sud
atc-southwest = au sud-ouest
atc-west = à l'ouest
atc-northwest = au nord-ouest

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = À toute station, { $callsign }, essai radio
atc-request-weather = { $station }, { $callsign }, demande la météo
atc-request-approach = { $station }, { $callsign }, demande l'approche
atc-request-vectors = { $station }, { $callsign }, demande des caps radar
atc-ready-taxi = { $station }, { $callsign }, prêt au roulage
atc-ready-pad = { $station }, { $callsign }, prêt au départ de l'hélisurface
atc-ready-runway = { $station }, { $callsign }, prêt au départ, piste { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    } { $direction }, en rapprochement
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    } { $direction }, en rapprochement pour atterrir
atc-straight-in = { $station }, { $callsign }, en finale directe à { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    }, train sorti
atc-initial = { $station }, { $callsign }, initiale, piste { $runway }
atc-base = { $callsign }, en base, train sorti
atc-runway-in-sight = { $callsign }, piste en vue

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, vous êtes au sol, rappelez une fois en vol
atc-radar-contact = { $callsign }, contact radar, poursuivez
atc-vectors = { $callsign }, contact radar, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    } { $direction } du terrain { $base }, prenez cap { $heading }, rappelez à { $report } { $report ->
        [one] nautique
       *[other] nautiques
    }
atc-taxi = { $callsign }, roulez piste { $runway }, { $wind }
atc-line-up = { $callsign }, piste { $runway }, alignez-vous et attendez, trafic en finale
atc-takeoff-pad = { $callsign }, { $wind }, autorisé décollage
atc-takeoff = { $callsign }, { $wind }, piste { $runway }, autorisé décollage
atc-frequency-change = { $callsign }, changement de fréquence approuvé
atc-departed = { $callsign }, contact radar, montez selon le plan de vol, reprenez votre navigation
atc-closed-divert = { $callsign }, terrain { $base } fermé, déroutez-vous sur { $divert }, cap { $heading }, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    }
atc-closed-no-divert = { $callsign }, terrain { $base } fermé, aucun terrain de déroutement, atterrissez à votre discrétion
atc-cleared-helipad = { $callsign }, autorisé atterrissage sur l'hélisurface
atc-expect-gca = { $callsign }, contact radar, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    } { $direction }, prévoyez GCA piste { $runway }, prenez cap { $heading }
atc-descend = descendez et maintenez 2000
atc-expect-overhead = { $callsign }, contact radar, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    } { $direction }, prévoyez une arrivée break piste { $runway }, rappelez initiale
atc-service-terminated = { $callsign }, fin du service radar
atc-break = { $callsign }, piste { $runway }, break à l'entrée de piste, rappelez en base, train sorti
atc-break-number-two = { $callsign }, piste { $runway }, numéro deux, break à l'entrée de piste, rappelez en base, train sorti
atc-go-around-gear = { $callsign }, remettez les gaz, remettez les gaz, votre train est rentré
atc-check-gear = { $callsign }, vérifiez train sorti
atc-missed-approach = { $callsign }, approche interrompue, maintenez l'axe de piste, montez et maintenez 2000
atc-re-enter = { $callsign }, revenez en initiale
atc-continue = { $callsign }, continuez, trafic sur la piste
atc-cleared-land = { $callsign }, { $wind }, piste { $runway }, autorisé atterrissage
atc-go-around-traffic = { $callsign }, remettez les gaz, trafic sur la piste
atc-welcome = { $callsign }, bon retour parmi nous
atc-welcome-taxi = { $callsign }, bon retour, roulez au parking
atc-turn-right = { $callsign }, virez à droite cap { $heading }
atc-turn-left = { $callsign }, virez à gauche cap { $heading }
atc-established = { $callsign }, sur l'axe, à { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    } du toucher, train normalement sorti, débutez la descente sur le plan
atc-too-far = { $callsign }, trop loin de l'axe, montez et maintenez 2000
atc-decision-height = { $callsign }, à la hauteur de décision, confirmez piste en vue ?
atc-too-low = { $callsign }, trop bas, montez immédiatement

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    } du toucher
atc-on-course = sur l'axe
atc-slightly-right = légèrement à droite de l'axe, venez cap { $heading }
atc-right = à droite de l'axe, venez cap { $heading }
atc-slightly-left = légèrement à gauche de l'axe, venez cap { $heading }
atc-left = à gauche de l'axe, venez cap { $heading }
atc-on-glidepath = sur le plan
atc-well-above = très au-dessus du plan
atc-slightly-above = légèrement au-dessus du plan
atc-slightly-below = légèrement sous le plan
atc-below = sous le plan, ajustez le taux de descente
atc-check-wheels = vérifiez train sorti
atc-continue-traffic = continuez, trafic sur la piste
atc-cleared-runway = { $wind }, autorisé atterrissage piste { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = demande la situation
awacs-request-bogey-dope = bogey dope
awacs-request-support = demande le soutien de la chasse
awacs-request-base = demande le terrain ami le plus proche
awacs-divert = { $callsign }, { $station }, déroutement : { $mission }, collationnez
awacs-wilco = { $station }, { $callsign }, wilco, je me déroute

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = groupe relèvement { $bearing }, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    }
awacs-low = bas
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = hostile
awacs-hostile-helicopters = hélicoptères hostiles
awacs-contacts = { $count } { $count ->
        [one] contact
       *[other] contacts
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = situation claire
awacs-single = un seul { $group }
awacs-groups = { $count } { $count ->
        [one] groupe
       *[other] groupes
    }
awacs-nearest = le plus proche, { $group }
awacs-next = puis { $group }
awacs-third = troisième { $group }
awacs-bogey-dope = bogey dope
awacs-clean = clean
awacs-field = terrain ami le plus proche : { $base }, relèvement { $bearing }, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    }
awacs-deck = pont ami le plus proche : { $base }, relèvement { $bearing }, { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    }
awacs-no-field = négatif, aucun terrain ami ouvert
awacs-primary-destroyed = bon effet, objectif principal détruit
awacs-secondary-destroyed = bon effet, objectif secondaire détruit
awacs-splash = reçu, splash one
awacs-splash-clean = splash one, situation claire

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] un { $aircraft }
        [2] une paire de { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = reçu, décollage d'alerte depuis { $base } : { $fighters }, à { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    } de vous
awacs-scrambling = reçu, décollage d'alerte : { $fighters }
awacs-committing = reçu, en route vers vous : { $fighters }, à { $miles } { $miles ->
        [one] nautique
       *[other] nautiques
    }
awacs-en-route = les renforts sont déjà en route
awacs-unable = négatif, aucun chasseur disponible

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles, contact, annoncez la boule.
lso-ball = { $callsign }, boule, { $fuel }.
lso-roger = Reçu, boule.
lso-wave-off = Wave off, wave off.
lso-wave-off-gear = Wave off, wave off. Le train.
lso-wave-off-foul-deck = Wave off, wave off. Pont encombré.
lso-power = Les gaz.
lso-low = Vous êtes bas.
lso-high = Vous êtes haut.
lso-come-left = Venez à gauche.
lso-right-lineup = À droite pour l'axe.
lso-fast = Vous êtes rapide.
lso-slow = Vous êtes lent.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = DÉTRUIT
