## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = Torre { $base }
atc-station-ground = Solo { $base }
atc-station-approach = Controle { $base }
atc-station-departure = Saída { $base }
atc-station-gca = GCA { $base }

## Wind, weather and directions (parts of other calls)

atc-wind-calm = vento calmo
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = vento { $from } com { $knots } { $knots ->
        [one] nó
       *[other] nós
    }
atc-wind-gusting = vento { $from } com { $knots } { $knots ->
        [one] nó
       *[other] nós
    }, rajadas de { $gust }
atc-visibility-good = visibilidade 10 quilômetros ou mais
atc-visibility = visibilidade { $km } { $km ->
        [one] quilômetro
       *[other] quilômetros
    }
# $feet: cloud base.
atc-ceiling = teto { $feet }
atc-sky-clear = céu claro
atc-field-ifr = aeródromo operando IFR
atc-field-vfr = aeródromo operando VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = ao norte
atc-northeast = a nordeste
atc-east = a leste
atc-southeast = a sudeste
atc-south = ao sul
atc-southwest = a sudoeste
atc-west = a oeste
atc-northwest = a noroeste

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Qualquer estação, { $callsign }, cheque de rádio
atc-request-weather = { $station }, { $callsign }, solicito meteorologia
atc-request-approach = { $station }, { $callsign }, solicito aproximação
atc-request-vectors = { $station }, { $callsign }, solicito vetores
atc-ready-taxi = { $station }, { $callsign }, pronto para o táxi
atc-ready-pad = { $station }, { $callsign }, pronto para decolar do heliponto
atc-ready-runway = { $station }, { $callsign }, pronto para decolar, pista { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    } { $direction }, chegando
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    } { $direction }, chegando para pouso
atc-straight-in = { $station }, { $callsign }, reta final de { $miles } { $miles ->
        [one] milha
       *[other] milhas
    }, trem baixado
atc-initial = { $station }, { $callsign }, inicial, pista { $runway }
atc-base = { $callsign }, perna base, trem baixado
atc-runway-in-sight = { $callsign }, pista à vista

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, você está no solo, chame novamente quando estiver em voo
atc-radar-contact = { $callsign }, contato radar, prossiga
atc-vectors = { $callsign }, contato radar, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    } { $direction } de { $base }, voe proa { $heading }, reporte a { $report } { $report ->
        [one] milha
       *[other] milhas
    }
atc-taxi = { $callsign }, taxie até a pista { $runway }, { $wind }
atc-line-up = { $callsign }, pista { $runway }, alinhe e aguarde, tráfego na final
atc-takeoff-pad = { $callsign }, { $wind }, autorizado decolagem
atc-takeoff = { $callsign }, { $wind }, pista { $runway }, autorizado decolagem
atc-frequency-change = { $callsign }, troca de frequência aprovada
atc-departed = { $callsign }, contato radar, suba conforme o plano de voo, reassuma a navegação própria
atc-closed-divert = { $callsign }, aeródromo { $base } fechado, prossiga para a alternativa { $divert }, proa { $heading }, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    }
atc-closed-no-divert = { $callsign }, aeródromo { $base } fechado, não há alternativa, pouse a seu critério
atc-cleared-helipad = { $callsign }, autorizado pouso no heliponto
atc-expect-gca = { $callsign }, contato radar, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    } { $direction }, espere GCA pista { $runway }, voe proa { $heading }
atc-descend = desça e mantenha 2.000
atc-expect-overhead = { $callsign }, contato radar, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    } { $direction }, espere circuito 360 pista { $runway }, reporte na inicial
atc-service-terminated = { $callsign }, serviço radar encerrado
atc-break = { $callsign }, pista { $runway }, break na cabeceira, reporte na perna base, trem baixado
atc-break-number-two = { $callsign }, pista { $runway }, número dois, break na cabeceira, reporte na perna base, trem baixado
atc-go-around-gear = { $callsign }, arremeta, arremeta, seu trem está recolhido
atc-check-gear = { $callsign }, confira trem baixado
atc-missed-approach = { $callsign }, aproximação perdida, mantenha a proa da pista, suba e mantenha 2.000
atc-re-enter = { $callsign }, reingresse na inicial
atc-continue = { $callsign }, prossiga, tráfego na pista
atc-cleared-land = { $callsign }, { $wind }, pista { $runway }, autorizado pouso
atc-go-around-traffic = { $callsign }, arremeta, tráfego na pista
atc-welcome = { $callsign }, bem-vindo de volta
atc-welcome-taxi = { $callsign }, bem-vindo de volta, taxie para o estacionamento
atc-turn-right = { $callsign }, curve à direita, proa { $heading }
atc-turn-left = { $callsign }, curve à esquerda, proa { $heading }
atc-established = { $callsign }, no eixo, a { $miles } { $miles ->
        [one] milha
       *[other] milhas
    } do toque, o trem deve estar baixado, inicie a descida na rampa
atc-too-far = { $callsign }, muito afastado do eixo, suba e mantenha 2.000
atc-decision-height = { $callsign }, na altura de decisão, confirma pista à vista?
atc-too-low = { $callsign }, muito baixo, suba imediatamente

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = a { $miles } { $miles ->
        [one] milha
       *[other] milhas
    } do toque
atc-on-course = no eixo
atc-slightly-right = levemente à direita do eixo, curve proa { $heading }
atc-right = à direita do eixo, curve proa { $heading }
atc-slightly-left = levemente à esquerda do eixo, curve proa { $heading }
atc-left = à esquerda do eixo, curve proa { $heading }
atc-on-glidepath = na rampa
atc-well-above = bem acima da rampa
atc-slightly-above = levemente acima da rampa
atc-slightly-below = levemente abaixo da rampa
atc-below = abaixo da rampa, ajuste a razão de descida
atc-check-wheels = confira trem baixado
atc-continue-traffic = prossiga, tráfego na pista
atc-cleared-runway = { $wind }, autorizado pouso pista { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = solicito quadro
awacs-request-bogey-dope = bogey dope
awacs-request-support = solicito apoio de caças
awacs-request-base = solicito a base amiga mais próxima
awacs-divert = { $callsign }, { $station }, desvio: { $mission }, como copiou?
awacs-wilco = { $station }, { $callsign }, wilco, desviando

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = grupo na marcação { $bearing }, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    }
awacs-low = baixo
awacs-angels = angels { $angels }
awacs-hot = hot
awacs-flank = flank
awacs-beam = beam
awacs-cold = cold
awacs-hostile = hostil
awacs-hostile-helicopters = helicópteros hostis
awacs-contacts = { $count } { $count ->
        [one] contato
       *[other] contatos
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = quadro limpo
awacs-single = um só { $group }
awacs-groups = { $count } { $count ->
        [one] grupo
       *[other] grupos
    }
awacs-nearest = mais próximo: { $group }
awacs-next = próximo { $group }
awacs-third = terceiro { $group }
awacs-bogey-dope = bogey dope
awacs-clean = limpo
awacs-field = base amiga mais próxima: { $base }, marcação { $bearing }, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    }
awacs-deck = convoo amigo mais próximo: { $base }, marcação { $bearing }, { $miles } { $miles ->
        [one] milha
       *[other] milhas
    }
awacs-no-field = negativo, nenhuma base amiga aberta
awacs-primary-destroyed = bom efeito, alvo principal destruído
awacs-secondary-destroyed = bom efeito, alvo secundário destruído
awacs-splash = copiado, splash one
awacs-splash-clean = splash one, quadro limpo

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] um { $aircraft }
        [2] uma parelha de { $aircraft }
       *[other] { $count } { $aircraft }
    }
awacs-scrambling-from = copiado, { $fighters } decolando de { $base }, a { $miles } { $miles ->
        [one] milha
       *[other] milhas
    } de você
awacs-scrambling = copiado, { $fighters } decolando em alerta
awacs-committing = copiado, { $fighters } indo até você, a { $miles } { $miles ->
        [one] milha
       *[other] milhas
    }
awacs-en-route = o apoio já está a caminho
awacs-unable = negativo, nenhum caça disponível

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles na escuta, chame a bola.
lso-ball = { $callsign }, bola, { $fuel }.
lso-roger = Ciente, bola.
lso-wave-off = Arremeta, arremeta.
lso-wave-off-gear = Arremeta, arremeta. Trem.
lso-wave-off-foul-deck = Arremeta, arremeta. Convoo obstruído.
lso-power = Potência.
lso-low = Está baixo.
lso-high = Está alto.
lso-come-left = Venha para a esquerda.
lso-right-lineup = Direita para o eixo.
lso-fast = Está rápido.
lso-slow = Está lento.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = SPLASH
notice-kill = ABATE
