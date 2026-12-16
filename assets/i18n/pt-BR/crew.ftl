## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Tripulação
crew-name-pilot = Piloto
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Artilheiro

## The menu's lines: what the player says

radio-crew-route = Rota...
radio-crew-altitude = Altitude...
radio-crew-pattern = Perfil de ataque...
radio-crew-next-waypoint = Próximo waypoint
radio-crew-prev-waypoint = Waypoint anterior
radio-crew-direct-primary = Vá direto ao objetivo principal
radio-crew-direct-secondary = Vá direto ao objetivo secundário
radio-crew-home = Leve a gente para casa
radio-crew-orbit = Orbite aqui
radio-crew-noe = Desça para NOE
radio-crew-low = Vá baixo
radio-crew-medium = Vá para média altitude
radio-crew-high = Vá alto
radio-crew-level = Ataque nivelado
radio-crew-dive = Ataque em mergulho
radio-crew-popup = Ataque pop-up
radio-crew-laydown = Ataque laydown
radio-crew-loft = Ataque loft
radio-crew-abort = Aborte o ataque
radio-crew-attack-primary = Ataque o objetivo principal
radio-crew-attack-secondary = Ataque o objetivo secundário
radio-crew-engage-air = Engaje a ameaça aérea mais próxima
radio-crew-engage-ground = Engaje a ameaça terrestre mais próxima
radio-crew-hold-fire = Não atire
radio-crew-resume = Retomar

## The AI pilot's answers and calls

crew-ack-waypoint = Copiado, rumo ao waypoint { $waypoint }
crew-ack-direct-primary = Copiado, direto ao objetivo principal
crew-ack-direct-secondary = Copiado, direto ao objetivo secundário
crew-ack-home = Copiado, voltando para casa
crew-ack-orbit = Copiado, orbitando aqui
crew-ack-noe = Copiado, descendo rente ao chão
crew-ack-low = Copiado, descendo para baixa altitude
crew-ack-medium = Copiado, subindo para média altitude
crew-ack-high = Copiado, subindo alto
crew-ack-level = Copiado, ataque nivelado
crew-ack-dive = Copiado, vamos mergulhar nele
crew-ack-popup = Copiado, ataque pop-up
crew-ack-laydown = Copiado, laydown baixo
crew-ack-loft = Copiado, vamos lançar em loft
crew-ack-abort = Copiado, saindo do alvo, de volta à rota
crew-ack-resume = Copiado, retomando
crew-unable-no-point = Negativo, não existe esse ponto na rota
crew-unable-no-attack = Nenhum ataque em andamento
crew-say-reached = Waypoint { $waypoint }, seguindo a rota
crew-say-taking-off = Decolando
crew-say-landing = Na aproximação para pouso
crew-say-run-in = Na corrida para o alvo
crew-say-bombs-away = Bombas lançadas
crew-say-shrike-away = Shrike lançado
crew-say-again = Sem lançamento, dando outra volta
crew-say-off-target = Saindo do alvo, de volta à rota
crew-say-target-destroyed = Alvo destruído, de volta à rota
crew-say-engaging = Engajando o bandido
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Míssil, quebrando à esquerda
crew-say-break-right = Míssil, quebrando à direita
crew-say-rolling-in = Entrando no ataque
crew-say-popping-up = Subindo no pop-up
crew-say-pulling-up = Recuperando

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Copiado, trabalhando o objetivo principal
crew-ack-attack-secondary = Copiado, trabalhando o objetivo secundário
crew-ack-engage-air = Copiado, bandido às { $clock } horas, { $miles } milhas
crew-ack-engage-ground = Copiado, ameaça às { $clock } horas, { $miles } milhas
crew-ack-hold-fire = Segurando o fogo
crew-unable-primary-done = O objetivo principal já foi cumprido
crew-unable-secondary-done = O objetivo secundário já foi cumprido
crew-unable-no-bandit = Nenhum bandido na tela
crew-unable-no-threat = Nenhuma ameaça terrestre à vista
crew-say-designated = Alvo designado, { $clock } horas, { $miles } milhas
crew-say-locked = Travado, { $clock } horas, { $miles } milhas
crew-say-primary-destroyed = Objetivo principal destruído
crew-say-secondary-destroyed = Objetivo secundário destruído
crew-say-splash = Splash one
crew-say-threat-destroyed = Alvo destruído
crew-say-good-kill = Boa abatida
crew-say-good-hits = Bons impactos
wing-say-splash = Splash one, belo tiro, líder
wing-say-good-hits = Bons impactos, líder
crew-say-resuming = Retomando
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Fora do gimbal, vire para a esquerda
crew-say-bandit = Bandido, { $clock } horas, { $miles } milhas
crew-say-spike = Spike, { $label }, { $clock } horas
crew-say-launch = Lançamento, { $clock } horas
crew-say-contact = Contato, { $clock } horas, { $miles } milhas, interrogando
crew-say-friendly = IFF diz amigo, largando ele
