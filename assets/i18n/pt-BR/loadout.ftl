# O editor de armamento (src/loadout.rs). Os nomes das armas são os reais, sem tradução.

loadout-none = Nenhum
loadout-briefed = BRIEFING
    .facts = As cargas previstas no briefing da missão
loadout-own = Seu próprio armamento: ele volta nas próximas missões deste tipo com esta aeronave. { loadout-briefed } devolve o da missão.
loadout-clear = LIMPAR
    .facts = Todos os pontos de fixação vazios
loadout-sync = SINCRONIZAR ESQUADRILHA
    .facts = Os outros desta missão ainda no briefing recebem esta aeronave e este armamento
loadout-synced = Aeronave e armamento de { $name }, o planejador da missão
loadout-done = OK
loadout-no-hardpoints = Nenhum ponto de fixação
loadout-no-stores = Esta aeronave não leva cargas
loadout-fantasy = Não existe na aeronave real
loadout-empty = Vazio
loadout-out-of-stock = Nenhum em estoque para esta missão
loadout-mirror = Igual nos dois lados
    .facts = Carrega também { $station }
loadout-stores = Cargas
loadout-stations = Estações
loadout-click-drawing = Ou clique numa estação no desenho
loadout-needs-equipment = A missão precisa de sua câmera ou de seu equipamento especial

## Para que serve cada arma

# AIM-9M Sidewinder
weapon-role-0 = Ar-ar, guiagem infravermelha, curto alcance
# AIM-120A AMRAAM
weapon-role-1 = Ar-ar, guiagem por radar, médio alcance
# AGM-88A HARM
weapon-role-2 = Míssil antirradiação: radares e sítios SAM
# Penguin 3 ASM
weapon-role-3 = Míssil antinavio
# AGM-84A Harpoon
weapon-role-4 = Míssil antinavio de longo alcance
# AGM-65 Maverick
weapon-role-5 = Míssil guiado por TV: veículos, bunkers, edifícios
# GBU-12 Paveway
weapon-role-6 = Bomba guiada a laser: alvos reforçados
# Mk 20 Rockeye
weapon-role-7 = Bomba de fragmentação: alvos leves e de área
# Durandal
weapon-role-8 = Bomba antipista
# Mk 82 LDGP
weapon-role-9 = Bomba de queda livre de 500 lb
# Mk 82 Snakeye
weapon-role-10 = Bomba retardada de 500 lb para lançamentos baixos
# Mk 20 Rockeye II
weapon-role-11 = Bomba de fragmentação: blindados e alvos de área
# Mk 122 Fireye
weapon-role-12 = Bomba incendiária
# CBU-72 FAE
weapon-role-13 = Explosivo ar-combustível: alvos de área
# Mk 35 incendiary
weapon-role-14 = Bomba de fragmentação incendiária
# ISCB-1 mines
weapon-role-15 = Minas de negação de área
# IR/optical camera
weapon-role-16 = Fotos de reconhecimento do alvo
# 1900 lb fuel tank
weapon-role-17 = Combustível extra, transferido ao ser lançado
# Special cargo
weapon-role-18 = Suprimentos ou carga para a missão
# 20 mm cannon
weapon-role-19 = O canhão (não é uma carga)
# AGM-114 Hellfire
weapon-role-20 = Míssil anticarro guiado a laser: voa até onde o pod de designação aponta

## Emprego de cada arma (alcances em km do HUD, alturas em pés)

employment-0 = Alcance: 1-12 km, mais de frente
employment-1 = Alcance: 1-38 km, mais de frente
employment-2 =
    Alcance: 9-50 km
    Disparo: 5.000-20.000 ft
employment-3 =
    Alcance: 6-14 km (guiagem clássica: 13-14 km)
    Disparo: 100-500 ft
employment-4 =
    Alcance: 6-41 km
    Disparo: 2.000-5.000 ft
employment-5 =
    Alcance: 5-10 km
    Disparo: 2.000-5.000 ft
employment-6 =
    Alcance: de 1,5 km a 2,5 vezes a altura, LOCK fixo (14 km a 15.000 ft, 18 km a 25.000 ft)
    Lançamento: 15.000-25.000 ft
employment-8 =
    Alcance: 0,9-1,3 km antes da pista
    Lançamento: 200-500 ft
employment-9 =
    Alcance: 5-11 km antes do alvo
    Lançamento: 3.000-20.000 ft
employment-12 =
    Alcance: 0,9-2,2 km antes do alvo
    Lançamento: 100-500 ft
employment-16 = Alcance: fotos a 2-8 km (quanto mais adversários, mais perto), nariz no alvo
employment-18 = Alcance: lançar em "Drop supplies now", a menos de 4 km da zona de lançamento
employment-20 =
    Alcance: 4-8 km
    Disparo: 2.000-3.000 ft
employment-guided-cluster =
    Alcance: de 1,5 km a 2,5 vezes a altura, LOCK fixo (3,7 km a 3.000 ft, 6 km a 5.000 ft)
    Lançamento: 3.000-5.000 ft
employment-medium-retarded =
    Alcance: 1,1-1,6 km antes do alvo
    Lançamento: 300-1.000 ft
employment-low-retarded =
    Alcance: 0,9-1,3 km antes do alvo
    Lançamento: 200-500 ft

## Pontos de fixação

hardpoint-left-bay = Compartimento esquerdo
hardpoint-right-bay = Compartimento direito
hardpoint-left-wing-bay = Compartimento da asa esquerda
hardpoint-right-wing-bay = Compartimento da asa direita
hardpoint-station-1-left-wingtip = Estação 1, ponta da asa esquerda
hardpoint-station-2-left-outer-wing = Estação 2, asa esquerda externa
hardpoint-station-3-left-wing = Estação 3, asa esquerda
hardpoint-station-4-left-inner-wing = Estação 4, asa esquerda interna
hardpoint-station-5-centreline = Estação 5, linha central
hardpoint-station-6-right-inner-wing = Estação 6, asa direita interna
hardpoint-station-7-right-wing = Estação 7, asa direita
hardpoint-station-8-right-outer-wing = Estação 8, asa direita externa
hardpoint-station-9-right-wingtip = Estação 9, ponta da asa direita
hardpoint-station-1-left-wingtip-rail = Estação 1, trilho da ponta da asa esquerda
hardpoint-station-2-left-outer-pylon = Estação 2, pilone esquerdo externo
hardpoint-station-3-left-inner-pylon = Estação 3, pilone esquerdo interno
hardpoint-station-4-right-inner-pylon = Estação 4, pilone direito interno
hardpoint-station-5-right-outer-pylon = Estação 5, pilone direito externo
hardpoint-station-6-right-wingtip-rail = Estação 6, trilho da ponta da asa direita
hardpoint-tornado-left-wing-rail = Asa esquerda, trilho do Sidewinder
hardpoint-tornado-left-wing-pylon = Pilone da asa esquerda
hardpoint-tornado-left-shoulder-forward = Ombro esquerdo, dianteiro
hardpoint-tornado-left-shoulder-aft = Ombro esquerdo, traseiro
hardpoint-tornado-right-shoulder-aft = Ombro direito, traseiro
hardpoint-tornado-right-shoulder-forward = Ombro direito, dianteiro
hardpoint-tornado-right-wing-pylon = Pilone da asa direita
hardpoint-tornado-right-wing-rail = Asa direita, trilho do Sidewinder
hardpoint-a10-1-left-outer-wing = Estação 1, asa esquerda externa
hardpoint-a10-2-left-wing = Estação 2, asa esquerda
hardpoint-a10-3-left-wing = Estação 3, asa esquerda
hardpoint-a10-4-left-centre-wing = Estação 4, centro da asa esquerda
hardpoint-a10-5-left-fuselage = Estação 5, fuselagem esquerda
hardpoint-a10-6-centreline = Estação 6, linha central
hardpoint-a10-7-right-fuselage = Estação 7, fuselagem direita
hardpoint-a10-8-right-centre-wing = Estação 8, centro da asa direita
hardpoint-a10-9-right-wing = Estação 9, asa direita
hardpoint-a10-10-right-wing = Estação 10, asa direita
hardpoint-a10-11-right-outer-wing = Estação 11, asa direita externa
hardpoint-av8b-1-left-rail = Estação 1, trilho Sidewinder esquerdo
hardpoint-av8b-3-left-middle-wing = Estação 3, asa esquerda intermediária
hardpoint-av8b-4-left-inboard-wing = Estação 4, asa esquerda interna
hardpoint-av8b-6-right-inboard-wing = Estação 6, asa direita interna
hardpoint-av8b-7-right-middle-wing = Estação 7, asa direita intermediária
hardpoint-av8b-9-right-rail = Estação 9, trilho Sidewinder direito
hardpoint-f22-left-side-bay = Compartimento lateral esquerdo (Sidewinder)
hardpoint-f22-left-main-bay = Compartimento principal, metade esquerda
hardpoint-f22-right-main-bay = Compartimento principal, metade direita
hardpoint-f22-right-side-bay = Compartimento lateral direito (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Estação 4, compartimento esquerdo, externa
hardpoint-f35c-5-left-inner-bay = Estação 5, compartimento esquerdo, interna (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Estação 7, compartimento direito, interna (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Estação 8, compartimento direito, externa
hardpoint-fa18e-8-right-inner-wing = Estação 8, asa direita interna
hardpoint-fa18e-10-right-outer-wing = Estação 10, asa direita externa
hardpoint-fa18e-11-right-wingtip = Estação 11, ponta da asa direita
hardpoint-a6-1-left-outer-wing = Estação 1, asa esquerda externa
hardpoint-a6-2-left-inner-wing = Estação 2, asa esquerda interna
hardpoint-a6-4-right-inner-wing = Estação 4, asa direita interna
hardpoint-a6-5-right-outer-wing = Estação 5, asa direita externa
hardpoint-f14-1a-left-shoulder = Estação 1A, trilho de ombro esquerdo
hardpoint-f14-1b-left-glove = Estação 1B, pilone da raiz da asa esquerdo
hardpoint-f14-2-left-nacelle = Estação 2, nacele esquerda
hardpoint-f14-3-left-front-tunnel = Estação 3, túnel dianteiro, esquerda
hardpoint-f14-4-left-rear-tunnel = Estação 4, túnel traseiro, esquerda
hardpoint-f14-5-right-rear-tunnel = Estação 5, túnel traseiro, direita
hardpoint-f14-6-right-front-tunnel = Estação 6, túnel dianteiro, direita
hardpoint-f14-7-right-nacelle = Estação 7, nacele direita
hardpoint-f14-8b-right-glove = Estação 8B, pilone da raiz da asa direito
hardpoint-f14-8a-right-shoulder = Estação 8A, trilho de ombro direito
hardpoint-f111-3a-left-rail = Estação 3A, trilho Sidewinder esquerdo
hardpoint-f111-3-left-outer-wing = Estação 3, asa esquerda externa
hardpoint-f111-4-left-inner-wing = Estação 4, asa esquerda interna
hardpoint-f111-5-right-inner-wing = Estação 5, asa direita interna
hardpoint-f111-6-right-outer-wing = Estação 6, asa direita externa
hardpoint-f111-6a-right-rail = Estação 6A, trilho Sidewinder direito
hardpoint-f4-1-left-outboard = Estação 1, pilone externo esquerdo
hardpoint-f4-2a-left-outer-rail = Estação 2A, trilho Sidewinder externo esquerdo
hardpoint-f4-2-left-inboard = Estação 2, pilone interno esquerdo
hardpoint-f4-2b-left-inner-rail = Estação 2B, trilho Sidewinder interno esquerdo
hardpoint-f4-3-left-forward-well = Estação 3, alojamento Sparrow dianteiro esquerdo
hardpoint-f4-4-left-aft-well = Estação 4, alojamento Sparrow traseiro esquerdo
hardpoint-f4-5-centreline = Estação 5, linha central
hardpoint-f4-6-right-aft-well = Estação 6, alojamento Sparrow traseiro direito
hardpoint-f4-7-right-forward-well = Estação 7, alojamento Sparrow dianteiro direito
hardpoint-f4-8b-right-inner-rail = Estação 8B, trilho Sidewinder interno direito
hardpoint-f4-8-right-inboard = Estação 8, pilone interno direito
hardpoint-f4-8a-right-outer-rail = Estação 8A, trilho Sidewinder externo direito
hardpoint-f4-9-right-outboard = Estação 9, pilone externo direito
hardpoint-f15e-2a-left-outer-rail = Estação 2A, trilho de míssil externo esquerdo
hardpoint-f15e-2-left-wing = Estação 2, pilone da asa esquerda
hardpoint-f15e-2b-left-inner-rail = Estação 2B, trilho de míssil interno esquerdo
hardpoint-f15e-lcft-outer = Tanque conformal esquerdo, fileira externa
hardpoint-f15e-lcft-inner = Tanque conformal esquerdo, fileira interna
hardpoint-f15e-3c-left-forward-cft = Estação 3C, tanque conformal esquerdo, míssil dianteiro
hardpoint-f15e-4c-left-aft-cft = Estação 4C, tanque conformal esquerdo, míssil traseiro
hardpoint-f15e-7c-right-aft-cft = Estação 7C, tanque conformal direito, míssil traseiro
hardpoint-f15e-6c-right-forward-cft = Estação 6C, tanque conformal direito, míssil dianteiro
hardpoint-f15e-rcft-inner = Tanque conformal direito, fileira interna
hardpoint-f15e-rcft-outer = Tanque conformal direito, fileira externa
hardpoint-f15e-8b-right-inner-rail = Estação 8B, trilho de míssil interno direito
hardpoint-f15e-8-right-wing = Estação 8, pilone da asa direita
hardpoint-f15e-8a-right-outer-rail = Estação 8A, trilho de míssil externo direito
hardpoint-c5-hold = Compartimento de carga (paletes de lançamento)
hardpoint-ch47-cabin = Cabine (paraquedistas)
weapon-role-21 = Ar-ar, guiagem infravermelha, alcance muito curto
employment-21 = Alcance: 1-6 km, maior de frente
loadout-none-in-stock = (sem estoque)
loadout-empties = Esvazia a estação { $stations } ao carregar
loadout-empties-two = Esvazia as estações { $first } e { $second } ao carregar
hardpoint-oh58-left-pylon = Pilone de armas esquerdo
hardpoint-oh58-right-pylon = Pilone de armas direito
hardpoint-mh60r-left-outer = Estação externa esquerda (lançador Hellfire)
hardpoint-mh60r-left-inner = Estação interna esquerda
hardpoint-mh60r-right-inner = Estação interna direita
hardpoint-typhoon-5-left-front-fuselage = Estação 5, fuselagem esquerda, dianteira
hardpoint-typhoon-6-left-rear-fuselage = Estação 6, fuselagem esquerda, traseira
hardpoint-typhoon-7-centreline = Estação 7, linha central
hardpoint-typhoon-8-right-rear-fuselage = Estação 8, fuselagem direita, traseira
hardpoint-typhoon-9-right-front-fuselage = Estação 9, fuselagem direita, dianteira
hardpoint-typhoon-10-right-inner-wing = Estação 10, asa direita interna
hardpoint-typhoon-11-right-wing = Estação 11, asa direita
hardpoint-typhoon-12-right-wing = Estação 12, asa direita
hardpoint-typhoon-13-right-outer-wing = Estação 13, asa direita externa
weapon-role-22 = Casulo de metralhadora: dispara como o canhão, ao longo do nariz
employment-22 = Alcance: até 1,5 km, 500 tiros por casulo
weapon-role-23 = Arma de espoleta sensora: quarenta skeets disparam para baixo contra os veículos
employment-23 =
    Guiada ao ponto marcado com o pod de designação no lançamento
    Lançamento: acima da altitude de abertura definida na página SMS (500-3.000 ft)
weapon-role-24 = Torpedo leve: desce de paraquedas, busca debaixo d'água e se guia até um submarino
employment-24 =
    Programado na página WPN do operador de sensores: rumo, atraso de ativação, padrão de busca
    Lançamento: sobre a água, abaixo de 300 ft e 100 kt
weapon-role-25 = Míssil de ataque ao solo a distância: voa até o alvo e então o piloto o guia pela imagem do seu buscador
employment-25 =
    Programado na página SLAM: altitude de cruzeiro, distância do buscador, alvo primário ou secundário
    Alcance: até 250 km, quatro em voo ao mesmo tempo
weapon-role-26 = Bomba planadora: plana até o ponto designado; o alcance cresce com a altura e a velocidade de lançamento
employment-26 =
    Mira o ponto do pod ou o travamento no solo, senão o alvo primário
    Alcance: cerca de 20 km em baixa altitude, até 130 km do alto; a defesa aérea pode abatê-la
weapon-role-27 = Chamariz lançado do ar: mostra a assinatura de uma aeronave à defesa aérea e atrai seus mísseis
employment-27 =
    Voa até o ponto designado e segue reto por até 10 minutos
    Inofensivo para os alvos
weapon-role-28 = Paraquedistas: um grupo de soldados para lançar sobre um local que eles tomam
employment-28 =
    Pelas portas do C-5 (dois grupos) ou pela rampa do CH-47 (um grupo) sobre a zona de lançamento
    Salto entre 500 e 1500 ft acima do solo, abaixo de 150 kt; a maior parte do grupo deve pousar na zona
weapon-role-29 = Pod de interferência tática: reduz os radares interferidos ao seu alcance de penetração
employment-29 =
    Ajustado na página JAM: um radar ou setor por pod, ligado ou desligado
    Interferir faz você ser visto de mais longe
weapon-role-30 = Dispensador de ataque a aeródromos: espalha bombetas de cratera e minas anticarro com paraquedas numa faixa de 500 m
employment-30 =
    Fica no pilone e lança por dois segundos; voe nivelado e baixo sobre o alvo
    De no máximo 1000 ft acima do solo; três crateras fecham uma pista, as minas esperam os veículos
weapon-role-31 = Foguetes de 70 mm não guiados em casulo: em pares ou em salvas contra veículos e tropas a céu aberto
employment-31 =
    Mire com o retículo de foguetes (CCIP): mostra onde cai um foguete disparado agora
    Pressione para um par, segure para uma salva; melhor em mergulho raso a menos de 4 km
weapon-role-32 = Foguetes de 70 mm guiados a laser: cada um segue o ponto laser do pod de designação
employment-32 =
    Aponte o pod de designação para o alvo e dispare pelo nariz; eles curvam para o ponto
    Até 6 km; mantenha o pod no alvo até o impacto
weapon-role-33 = Bomba de queda livre de 1000 lb
weapon-role-34 = Bomba de queda livre de 2000 lb
weapon-role-35 = Míssil antirradiação: radares e sítios SAM, a curta distância
employment-35 =
    Alcance: 9-20 km
    Disparo: 3.000-10.000 ft
weapon-role-36 = Foguetes de 127 mm não guiados em casulo: em pares ou em salvas contra veículos e tropas a céu aberto
employment-36 =
    Mire com o retículo de foguetes (CCIP): mostra onde cai um foguete disparado agora
    Pressione para um par, segure para uma salva; melhor em mergulho raso a menos de 6 km
weapon-role-37 = Míssil antirradiação derivado do Sidewinder: radares e sítios SAM, de helicóptero ou em baixa altitude
employment-37 =
    Alcance: 1-10 km
    Abaixo de 1.000 ft ele sobe e mergulha sobre o radar por cima
# AIM-54C Phoenix
weapon-role-38 = Ar-ar, guiado por radar, longo alcance: até seis alvos de uma vez
employment-38 =
    Alcance: 2-76 km, mais de frente
    O radar o guia em sua trilha; seu próprio buscador a partir de 10 nmi (PH ACT: desde o trilho)
# AIM-7M Sparrow
weapon-role-39 = Ar-ar, guiagem por radar semiativa, médio alcance
employment-39 =
    Alcance: 1-31 km, mais de frente
    Mantenha o rastreio de alvo único do radar até o impacto
# AIM-174B
weapon-role-40 = Ar-ar, guiado por radar, longo alcance
employment-40 = Alcance: 3-112 km, mais de frente
# ALARM
weapon-role-41 = Míssil antirradiação com modo de espera: radares e sítios SAM
employment-41 =
    Alcance: 9-32 km contra um radar travado
    Senão sobe acima do ponto, fica 30 s pendurado no paraquedas e mergulha num radar que ligar abaixo
# MICA IR
weapon-role-42 = Ar-ar, guiagem infravermelha, médio alcance
employment-42 = Alcance: 1-22 km, mais de frente
# MICA EM
weapon-role-43 = Ar-ar, guiagem por radar, médio alcance
employment-43 = Alcance: 1-36 km, mais de frente
# AASM Hammer
weapon-role-44 = Bomba planadora: plana até o ponto designado; o alcance cresce com a altura e a velocidade de lançamento
employment-44 =
    Mira o ponto do pod ou o travamento no solo, senão o alvo primário
    Alcance: cerca de 14 km em baixa altitude, até 55 km do alto; a defesa aérea pode abatê-la
# Meteor
weapon-role-45 = Ar-ar, guiado por radar, longo alcance
employment-45 = Alcance: 1-72 km, mais de frente
# ASRAAM
weapon-role-46 = Ar-ar, guiagem infravermelha, curto alcance
employment-46 = Alcance: 1-27 km, mais de frente
loadout-wingmen = ALAS
    .facts = De 1 a 3 alas de IA na mesma aeronave e com o mesmo armamento decolam escalonados com você (ou se juntam a você no ar) e voam em V; o menu de rádio ({ KEY("RadioMenu") }) dá as ordens

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Coletar inteligência sobre um alvo rastreado no DLIR
employment-sigint =
    Selecione SIGINT POD; Enter liga e desliga a coleta.
    Abra o compartimento e mantenha o alvo de reconhecimento travado no DLIR, dentro do alcance de coleta.
    Mascaramento, memória, rastreio perdido, clima e portas fechadas pausam a coleta; o progresso é mantido por alvo.
    Alcance e tempo necessários dependem da dificuldade; veja o progresso no MFD central.
