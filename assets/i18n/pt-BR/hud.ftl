# As mensagens do jogo no HUD e nos painéis 2D do voo (src/hud, src/combat.rs,
# src/csar_view.rs, src/campaign). O HUD as exibe em maiúsculas sem acentos; as palavras da
# própria aviônica (CCIP, THR, KM, MAX...) ficam em inglês.

hud-no-ejection-seat = SEM ASSENTO EJETÁVEL
hud-catapult-power = POTÊNCIA MÁXIMA PARA O LANÇAMENTO
hud-catapult-wait = AGUARDANDO CATAPULTA
hud-waypoint-reached = Waypoint { $waypoint } alcançado
hud-crew-landing = Piloto: aproximação para pouso
hud-crew-takeoff = Piloto: decolando
hud-select-camera = SELECIONAR CÂMERA
hud-open-bay = ABRIR COMPARTIMENTO
hud-camera-page = PÁGINA { $page }
hud-target-in-view-shoot = ALVO À VISTA - FOTOGRAFAR
hud-target-in-view = ALVO À VISTA
hud-aim-at-target = MIRAR NO ALVO
hud-photo = FOTO { $state }
hud-rearmed = Rearmado e reabastecido
hud-jett-select = Selecione uma estação para alijar
hud-jettisoned = Estação { $station } alijada
hud-jett-off = Alijamento seletivo desligado
hud-jett-station = Alijar: estação { $station } { $store }
hud-iff = Interrogação IFF
hud-observing = Observando - encerre a missão pelo menu
hud-landed-rearm = Pousado - rearme ou encerre a surtida
hud-divert-accept = Desvio: { $title } - { $key } para aceitar
hud-objective-achieved = Objetivo cumprido

## Tela de fim de missão

end-accomplished = cumprido
end-not-accomplished = não cumprido
end-primary = Objetivo principal { $result }
end-secondary = Objetivo secundário { $result }
end-kills = Abates: { $air } aeronaves, { $ground } alvos terrestres
end-time = Tempo de missão { $time }
end-damage = Danos: { $hits } impactos
end-training = Missão de treinamento

## O painel do piloto abatido

csar-flare = SINALIZADOR
csar-faster = MAIS RÁPIDO
csar-normal = TEMPO NORMAL
csar-skip = PULAR EXTRAÇÃO
csar-parachute = PARAQUEDAS ABERTO
csar-on-ground = NO SOLO
csar-down = ABATIDO EM TERRITÓRIO INIMIGO
csar-pickup = RESGATE   UH-60 SOBRE VOCÊ - RECOLHIMENTO
csar-inbound = RESGATE   UH-60 A { $km } KM { $direction } - SE APROXIMANDO
csar-fire-flare = RESGATE   UH-60 A { $km } KM { $direction } - DISPARE UM SINALIZADOR QUANDO ESTIVER PERTO
csar-enemy = INIMIGOS { $count } HIND, O MAIS PRÓXIMO A { $km } KM
csar-flares = SINALIZ. { $count }      NO SOLO HÁ { $time }

## Avisos da cooperação no painel (src/player_notices.rs), nota do console de defesa aérea

notice-joined = { $pilot } entrou
notice-left = { $pilot } saiu
notice-lost-connection = { $pilot } perdeu a conexão
st-select-track = Selecione uma trilha primeiro
hud-auto-hover = PAIRAR AUTOMÁTICO
hud-auto-start-on = PARTIDA AUTOMÁTICA
hud-auto-start-off = PARTIDA AUTOMÁTICA DESLIGADA
hud-auto-start-done = MOTORES FUNCIONANDO
hud-hover-too-fast = RÁPIDO DEMAIS PARA PAIRAR (ACIMA DE { $knots } KT)
csar-abort = ABORTAR
radio-wing-title = ALA
radio-wing-engage = Engaje meu alvo
radio-wing-sams = Engaje os SAM
radio-wing-cover = Me cubra
radio-wing-rejoin = Reagrupe
radio-wing-rtb = Volte à base
radio-wing-trail = Em fila
radio-wing-spread = Em linha
radio-wing-ground = Engaje alvos em terra
radio-wing-air = Engaje alvos aéreos
radio-wing-type = Engaje este tipo de alvo
radio-wing-callsign = Dois
radio-menu-title = RÁDIO
radio-station-wingman = Ala
radio-station-awacs = AWACS
radio-station-atc = ATC
radio-awacs-title = AWACS
radio-awacs-picture = Solicitar quadro
radio-awacs-bogey-dope = Inimigo mais próximo
radio-awacs-reinforce = Solicitar reforços
radio-awacs-nearest-base = Base amiga mais próxima
radio-atc-title = ATC
radio-atc-approach = Solicitar aproximação
radio-atc-weather = Solicitar meteorologia
radio-station-ground = Equipe de solo
radio-ground-power = Conectar energia de solo
radio-ground-air = Conectar ar de partida
radio-ground-disconnect = Desconectar
hud-ground-power = SOLO: ENERGIA LIGADA
hud-ground-air = SOLO: AR LIGADO
hud-ground-disconnected = SOLO: DESCONECTADO
radio-panel-hint = TOCAR + GATILHO, OU STICK: CIMA/BAIXO, DIREITA = CHAMAR, ESQUERDA = VOLTAR
