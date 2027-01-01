# O menu principal e a tela de missão avulsa (src/menu.rs).

## Teatros de operações

theater-libya = Líbia (1986)
    .facts =
        Golfo de Sidra e costa líbia
        Época da Operação El Dorado Canyon
        Céu desértico limpo na maioria dos dias
theater-persian_gulf = Golfo Pérsico (1984)
    .facts =
        Época da Guerra dos Petroleiros Irã-Iraque
        Sobre o mar e o deserto costeiro
        O tempo mais limpo de todos os teatros
theater-north_cape = Cabo Norte
    .facts =
        Noruega ártica e Península de Kola
        Base da Frota do Norte soviética
        Nebulosidade baixa frequente
theater-central_europe = Europa Central
    .facts =
        OTAN contra Pacto de Varsóvia sobre a Alemanha
        Céu limpo só 15% do tempo
theater-vietnam = Vietnã
    .facts =
        Região de Hanói e Haiphong
        Selva e terreno montanhoso
        Trovoadas em 30% das missões
theater-middle_east = Oriente Médio
    .facts =
        Mediterrâneo Oriental e Levante
        Céu limpo na maior parte do tempo
theater-desert_storm = Tempestade no Deserto
    .facts =
        Kuwait e Iraque, 1991
        A verdadeira estreia em combate do F-117A
        Céu desértico limpo na maior parte do tempo
theater-cuba = Cuba
    .facts =
        Teatro insular do Caribe
        Alvos no mar e em terra
        Tropical: tempestades em 15% das missões
theater-korea = Coreia
    .facts =
        Península Coreana ao norte da DMZ
        Terreno montanhoso
        Tempo instável, qualquer céu é possível
theater-ukraine = Ucrânia (2026)
    .facts =
        Leste da Ucrânia, Crimeia e sul da Rússia
        A linha de frente arde de Kharkiv a Kherson
        Campos abertos, cidades em ruínas na frente
theater-gulf_of_finland = Golfo da Finlândia (2027)
    .facts =
        Sul da Finlândia, Estônia e a região de São Petersburgo
        A guerra eclode nas fronteiras da Finlândia e da Estônia
        Floresta boreal, lagos e um mar cinzento do norte
theater-suwalki = Corredor de Suwałki (2027)
    .facts =
        Kaliningrado, nordeste da Polônia, Lituânia e oeste de Belarus
        Pinças russas se fecham sobre o corredor de Suwałki
        Lagos, florestas e terras agrícolas

## Situações (regras de engajamento)

roe-0 = Guerra Fria
    .facts =
        Operação secreta em tempo de paz
        Não ser detectado é o que mais importa
        Menos aeronaves inimigas em patrulha
        As regras de engajamento exatas estão no briefing
roe-1 = Guerra limitada
    .facts =
        Conflito armado regional
        Defesas aéreas inimigas em alerta
        Mais aeronaves inimigas que na Guerra Fria
roe-2 = Guerra convencional
    .facts =
        Guerra total
        Todas as forças inimigas ativas
        Mais aeronaves inimigas que na Guerra Fria

## Tipos de missão

kind-strike = Ataque
    .facts =
        Destruir, fotografar ou alcançar um alvo em terra
        Objetivo primário e secundário
        Armamento ar-solo
kind-air = Ar-ar
    .facts =
        Interceptar uma aeronave inimiga
        Transportes, bombardeiros ou patrulhas de caças
        Armamento de mísseis ar-ar
kind-strike-training = Treino de ataque
    .facts =
        Missão de ataque de treinamento
        Aprender as armas e a navegação
kind-air-training = Treino ar-ar
    .facts =
        Missão ar-ar de treinamento
        Aprender interceptações e mísseis
kind-drone-defense = Defesa antidrone
    .facts =
        Somente Ucrânia, Golfo da Finlândia e corredor de Suwałki
        Deter uma onda de drones de ataque Geran antes que atinja uma cidade ou uma usina nuclear
        Depois bombardear o local de lançamento
kind-cap = Patrulha aérea de combate
    .facts =
        Defenda um aeródromo ou local por alguns minutos contra aviões de ataque
        Sem alvo em terra; mísseis ar-ar
kind-intercept = Interceptação
    .facts =
        Abata os aviões de ataque antes que cheguem ao alvo
        Sem alvo em terra; mísseis ar-ar
kind-cas = Apoio aéreo aproximado
    .facts =
        Destrua um grupo de tanques em volta de um local ou uma coluna em movimento
        Para o A-10, os helicópteros e qualquer avião de ataque
quick-patriot = Bateria Patriot
    .facts =
        Assuma o console de uma bateria Patriot
        Aviões de ataque inimigos vêm contra o aeródromo que ela protege
quick-gepard = Gepard
    .facts =
        Assuma um canhão antiaéreo Gepard
        Helicópteros, aviões e drones de ataque vêm contra o aeródromo que ele protege
quick-drones = Centro de comando de drones
    .facts =
        Pilote drones de reconhecimento, ataque e interceptação a partir do front
        Encontre e destrua os canhões e SAMs inimigos próximos

## Adversários

opponents-0 = Novato
    .facts =
        Tripulações inimigas inexperientes
        Nível mais fácil
opponents-1 = Regular
    .facts =
        Tripulações inimigas medianas
        Nível padrão
opponents-2 = Veterano
    .facts =
        Tripulações inimigas experientes
        Mais navios e patrulhas
opponents-3 = Elite
    .facts =
        Os melhores pilotos e operadores de SAM inimigos
        Nível mais difícil
opponents-free = Voo livre
    .facts =
        Sem forças inimigas, só aeronaves aliadas
        Voe uma rota sobre lugares aleatórios, ou para onde quiser
section-air-defences = Defesa aérea
air-defences-none = Nenhuma
    .facts =
        Nenhum sítio SAM nem canhões
        Só os caças inimigos são ameaça
air-defences-low = Leve
    .facts =
        Cerca de metade dos sítios SAM, tipos mais antigos
        Metade dos canhões
air-defences-normal = Normal
    .facts =
        Conforme a situação e os adversários
        Nível padrão
air-defences-high = Pesada
    .facts =
        Todos os sítios SAM ativos, tipos mais novos
        O dobro de canhões
section-enemy-aircraft = Aeronaves inimigas
enemy-aircraft-none = Nenhuma
    .facts =
        Nenhum caça inimigo
        O alvo de uma missão aérea ainda voa
enemy-aircraft-low = Poucas
    .facts =
        Metade das patrulhas
        No máximo duas decolagens de alerta
enemy-aircraft-normal = Normal
    .facts =
        Conforme a situação e os adversários
        Nível padrão
enemy-aircraft-high = Muitas
    .facts =
        Uma segunda patrulha ao lado de cada uma
        Decolagens de alerta duas vezes mais frequentes
section-length = Duração da missão
length-short = Curta
    .facts =
        Alvos perto das bases
        Pernas curtas, cerca de metade da rota habitual
length-medium = Média
    .facts =
        As distâncias habituais
        Configuração padrão
length-long = Longa
    .facts =
        Bases e alvos distantes
        Pernas longas, cerca de uma vez e meia a rota habitual
section-support = Apoio
support-none = Nenhuma
    .facts =
        Você voa sozinho
support-wingman = Alas
    .facts =
        De 1 a 3 alas de IA no seu tipo de aeronave
        Atendem às suas ordens de rádio
support-sead = Pacote SEAD
    .facts =
        F-16 decolam antes de você
        HARMs nos sítios SAM da sua rota
support-both = Alas + SEAD
    .facts =
        Alas de IA, e F-16 à sua frente
        HARMs nos sítios SAM da sua rota
ff-title = Voo livre
ff-summary = Nenhuma força inimiga em lugar algum: só aeronaves e unidades aliadas. Voe para onde quiser.
ff-objective = Rota sugerida: { $route }, depois volte para { $base }.

## Meteorologia

sky-random = Aleatório
    .facts =
        Sorteado a partir do clima do teatro
        Muda a cada nova missão
        As nuvens bloqueiam a visão dos dois lados
sky-clear = Limpo
    .facts =
        Sem nuvens
        Visibilidade 40 km
        O céu clássico da era DOS
sky-scattered = Esparso
    .facts =
        Cúmulos 20-45%, base 2500-6000 ft
        Às vezes um altostrato fino bem acima
        Visibilidade 30 km
sky-broken = Nublado
    .facts =
        Cúmulos 45-70%, base 2000-5000 ft
        Muitas vezes uma camada de estratocúmulos acima
        Visibilidade 25 km
sky-overcast = Encoberto
    .facts =
        Estratos 80-100%, base 1500-5000 ft
        Alguns fragmentos de cúmulos abaixo
        Visibilidade 20 km
sky-storm = Tempestade
    .facts =
        Torres de cumulonimbus até 40000 ft
        Estratos e cúmulos baixos a partir de 1000 ft
        Visibilidade 8 km
menu-random-cover = Cobertura aleatória
    .facts =
        Cobertura da camada principal sorteada com a meteorologia
        Desmarque para ajustá-la você mesmo
        Camada principal: estratos com céu encoberto e tempestade, cúmulos nos demais casos
menu-cover-slider =
    .facts =
        Parte do céu coberta pela camada principal
        Sem efeito com céu limpo

## Lua

moon-date = Data da missão
    .facts =
        A lua real da data do briefing
        Requer a opção de hora do dia (moderno)
moon-0 = Lua nova
    .facts =
        Sem luar: noite escura, só luzes e estrelas
        Os pilotos inimigos veem você a 2 km
moon-1 = Lua crescente
    .facts = Uma lua fina no céu do anoitecer, se põe antes da meia-noite
moon-2 = Quarto crescente
    .facts = Metade iluminada, visível ao anoitecer, se põe por volta da meia-noite
moon-3 = Crescente gibosa
    .facts = Brilhante, visível da tarde até depois da meia-noite
moon-4 = Lua cheia
    .facts =
        Visível a noite toda, alta à meia-noite
        Os pilotos inimigos veem você a 4 km
moon-5 = Minguante gibosa
    .facts = Brilhante, nasce ao anoitecer, visível até a manhã
moon-6 = Quarto minguante
    .facts = Metade iluminada, nasce por volta da meia-noite
moon-7 = Lua minguante
    .facts = Uma lua fina que nasce antes do amanhecer

## Aeronaves

aircraft-f117 =
    .facts =
        Aeronave de ataque furtiva
        Subsônica, 7 g
        Como o real: 2 compartimentos, sem canhão
aircraft-f117retro =
    .facts =
        O F-117A do jogo clássico
        Cockpit clássico, 4 compartimentos, canhão
        Mísseis ar-ar, assinatura de radar maior
aircraft-f16 =
    .facts =
        Caça multifunção
        Classe Mach 2, 9 g, rolamento rápido
        Cockpit de F-16 com RWR
aircraft-f22 =
    .facts =
        Caça furtivo de superioridade aérea
        Classe Mach 2, supercruzeiro, 9 g
        Compartimentos internos de armas, empuxo vetorado
aircraft-fa18e =
    .facts =
        Caça multifunção, a partir dos porta-aviões
        Mach 1,6 – 7,5 g
        Cabine digital, UFC sensível ao toque
aircraft-ea18g =
    .facts =
        Ataque eletrônico, dos porta-aviões
        Interfere nos radares inimigos para o ataque
        Dois assentos: piloto e oficial de guerra eletrônica
aircraft-f14 =
    .facts =
        Caça embarcado de defesa da frota, dois tripulantes em tandem
        Mach 1,9, asas de geometria variável, mísseis Phoenix
        Cabine analógica, as telas de radar do RIO
aircraft-f111 =
    .facts =
        Avião de ataque de longo alcance a baixa altitude, dois tripulantes lado a lado
        Mach 2, asas de geometria variável, radar de acompanhamento do terreno
        Pod Pave Tack, cabine analógica com dois MFDs
aircraft-f4e =
    .facts =
        Caça-bombardeiro da era do Vietnã, piloto e oficial de sistemas de armas
        Mach 2,2, canhão M61 sob o nariz
        Sparrows em quatro alojamentos sob a fuselagem, Sidewinders
aircraft-f15e =
    .facts =
        Caça de ataque de dupla função, piloto e oficial de sistemas de armas
        Mach 2,3, canhão M61, radar de acompanhamento do terreno
        Bombas em fileiras nos tanques conformais, pods LANTIRN
aircraft-f35c =
    .facts =
        Caça furtivo multifunção embarcado
        Mach 1,6, 7,5 g, cabine panorâmica com tela sensível ao toque
        Compartimentos internos de armas, pilones nas asas para cargas pesadas
aircraft-rafale =
    .facts =
        Caça multimissão de asa delta com canards
        Mach 1,8, 9 g, canhão de 30 mm, acompanhamento do terreno
        Cabine com telas sensíveis ao toque; mísseis MICA, bombas Hammer
aircraft-typhoon =
    .facts =
        Caça ágil de asa delta com canards
        Mach 2, 9 g, canhão de 27 mm, supercruzeiro
        Teclas com visores de matriz de pontos; mísseis Meteor e ASRAAM
aircraft-a6 =
    .facts =
        Aeronave de ataque embarcada para qualquer tempo, dois tripulantes lado a lado
        Subsônica, 6,5 g, sem pós-combustor
        Cockpit analógico: VDI e telas de radar
aircraft-tornado =
    .facts =
        Aeronave de ataque em baixa altitude
        Asas de geometria variável conforme a velocidade
        Cockpit moderno, três MFDs
aircraft-a10 =
    .facts =
        Aeronave de apoio aéreo aproximado
        Lenta e robusta, canhão de 30 mm
        Cockpit do A-10C, dois MFDs
aircraft-av8b =
    .facts =
        Aeronave de ataque V/STOL
        Empuxo vetorado: voo pairado, pousa em qualquer lugar
        Alavanca dos bocais: R / F, Shift para os batentes
aircraft-uh60 =
    .facts =
        Helicóptero utilitário
        Infiltra tropas: pouse perto do alvo
        Cíclico e coletivo
aircraft-ah1z =
    .facts =
        Helicóptero de ataque
        Canhão em torreta, Hellfire, AIM-9
        O canhão e os Hellfire seguem o pod
aircraft-humvee =
    .facts =
        Armoured ground vehicle, two seats
        M2 .50 cal in a 360° turret
        Drive, or man the turret while the AI drives
aircraft-ah64 =
    .facts =
        Helicóptero de ataque biposto
        Canhão em torreta, Hellfire, Stinger
        Um segundo jogador pode voar como artilheiro
aircraft-mh60r =
    .facts =
        Helicóptero antissubmarino, a partir dos porta-aviões
        Sonoboias, sonar de imersão, MAD, Mk 54
        Um segundo jogador pode ser o operador de sensores

## Seções e grupos

section-theater = Teatro
section-era = Época
era-native = A do teatro
    .facts =
        Cada teatro como foi construído, no seu ano
        Todas as aeronaves e armas
era-vietnam = Era do Vietnã (1960-1975)
    .facts =
        MiG-17, MiG-21 e SA-2
        F-4, A-6 e F-111: sem AMRAAM, HARM ou furtividade
era-cold-war = Guerra Fria (1976-1999)
    .facts =
        MiG-29, Flankers e o SA-10
        A furtividade, o Tornado e o F-16
era-modern = Era moderna (2000-2030)
    .facts =
        Su-35, S-400 e Pantsir
        O F-22, o Super Hornet e o NASAMS
era-any-aircraft = Qualquer aeronave
    .facts =
        Voe aeronaves e armas de qualquer época
        O inimigo e sua defesa aérea ficam na época
section-opponents = Adversários
section-situation = Situação
section-mission = Missão
section-moon = Lua
section-start-time = Hora de partida
section-weather = Meteorologia
section-realism = Realismo
section-tacview = Tacview
section-mission-summary = Resumo da missão
section-briefing = Briefing
group-mission = Missão
group-conditions = Condições
group-vehicle = Aeronave
group-simulation = Simulação

## Opções da missão

menu-start-random = Aleatória
    .facts =
        Sorteada a cada nova missão, como no modo clássico
        06:00-08:00 de dia ou 18:00-20:00 à noite
        Desmarque para escolher a hora
menu-start-slider =
    .facts =
        Hora da decolagem
        Noite das 18:00 às 06:00
        Mantida por NOVA MISSÃO
menu-crash-protection = Proteção contra colisão
    .facts =
        Arremete automaticamente perto do solo (trem recolhido)
        Contato com o solo e colisões não são fatais
        Desligada: o solo sempre pode ser atingido
menu-tacview-real-time = Telemetria em tempo real
    .facts =
        Envia o voo ao Tacview enquanto você voa
        No Tacview: Record > Real-Time Telemetry
        Endereço 127.0.0.1, porta 42674 (--tacview-address)
switch-game = JOGO
switch-real = REAL
menu-damage = Danos
    .facts =
        Danos das armas
        Jogo: danos clássicos; os impactos se somam, mas nunca derrubam a aeronave
        Realista: um míssil pode destruir a aeronave (ejete!), danifica mais sistemas e muitas vezes causa um incêndio, que se apaga ou explode a aeronave
        Realista: superfícies de controle danificadas tiram a aeronave do trim ou a fazem oscilar
menu-guidance = Guiagem
    .facts =
        Guiagem dos mísseis
        Clássico: os mísseis voam direto para o alvo
        Realista: navegação proporcional até o ponto de colisão; os motores se apagam e os mísseis seguem planando, perdendo velocidade a cada curva (fumaça só com o motor aceso)
        Realista: os SAM ganham altura contra alvos distantes; o AIM-120 voa reto por 3 s (cabre para lançá-lo em arco)
menu-air-defence = Defesa aérea
    .facts =
        Defesas aéreas a baixa altitude
        Clássico: só os sítios SAM e os caças
        Realista: canhões ZSU-23-4 guiados por radar (o radar deles vê você como o de um SAM) e baterias antiaéreas S-60 guardam os aeródromos e os alvos; equipes MANPADS nas cidades disparam SA-14 contra o que veem
        Voar baixo sobre locais defendidos fica perigoso; bombas e canhão destroem as peças antiaéreas

## Tela principal

menu-title = STEALTH MISSION 89
menu-subtitle = SISTEMA DE PLANEJAMENTO DE MISSÃO
menu-single-mission = MISSÃO AVULSA
    .facts =
        Uma missão no teatro de sua escolha
        Escolha as opções, planeje a rota e o armamento
menu-career = CARREIRA
    .facts =
        Fichas dos pilotos: posto, condecorações, surtidas
        Período de serviço: 12 surtidas em um teatro
        O que você destrói continua destruído
menu-campaign = CAMPANHA DINÂMICA
    .facts =
        Campanha dinâmica em tempo real
        Tome as cidades e os aeródromos do inimigo
        Missões tiradas da situação em curso
menu-multiplayer = MULTIJOGADOR
    .facts = Cooperativo na campanha dinâmica
    .join = Entrar em um servidor da lista pública
    .host = Entrar em um servidor, ou hospedar uma campanha e voar nela
menu-reference = REFERÊNCIA
    .facts =
        Todas as aeronaves, veículos, navios e defesas antiaéreas dos dois lados
        Gire e amplie seus modelos 3D
ref-helicopters = HELICÓPTEROS
ref-vehicles = VEÍCULOS TERRESTRES
ref-ships = NAVIOS
ref-missiles = MÍSSEIS
ref-hint = Arraste para girar, role para ampliar
ref-view-external = VISTA EXTERNA
ref-view-front = VISTA DO ASSENTO DIANTEIRO
ref-view-back = VISTA DO ASSENTO TRASEIRO
ref-view-side = VISTA DO ASSENTO LATERAL
ref-fishing-boat = Barco de pesca armado
ref-trawler = Traineira
ref-submarine = Submarino
menu-options = OPÇÕES
    .facts =
        Jogo: estilo do cockpit, do HUD e dos aviônicos, trim automático
        Gráficos, volumes de som, teclas e joystick
        Salvas para os próximos voos
    .short = Jogo, gráficos, som e controles
menu-download = BAIXAR
    .facts =
        O jogo para desktop Windows, Linux e macOS
        Com VR e multijogador
        Steam Deck e Steam Frame: a AppImage para Linux
menu-discord = DISCORD
    .facts =
        Voe com outros pilotos, relate bugs e compartilhe missões
        Acompanhe o desenvolvimento
menu-quit = SAIR
    .facts = Voltar à área de trabalho
menu-quit-confirm = SAIR DO JOGO?
    .text = Voltar para a área de trabalho.
menu-version = VERSÃO { $version }
menu-new-version = NOVA VERSÃO { $version } DISPONÍVEL
    .facts = Abre a página de download

## Tela de missão avulsa

menu-career-sortie = SURTIDA DE CARREIRA
menu-tour-sortie = { $pilot }  //  SURTIDA { $sortie } DE { $length } DO PERÍODO
menu-msn = SISTEMA DE PLANEJAMENTO DE MISSÃO  //  MSN { $seed }
menu-no-targets = Nenhum alvo de pé neste período de serviço
menu-plan-route = PLANEJAR ROTA
    .facts =
        O mapa do teatro com a cobertura dos radares e dos SAM inimigos
        Adicione, mova e remova pontos de navegação
        Os alvos e a base de pouso ficam fixos
menu-loadout = ARMAMENTO
    .facts =
        Escolha as cargas de cada compartimento ou pilone
        Começa com as armas do briefing
menu-generating = GERANDO...
menu-back-records = Voltar às fichas dos pilotos
menu-back-main = Voltar ao menu principal
menu-new-sortie = NOVA SURTIDA
menu-new-mission = NOVA MISSÃO
    .facts =
        Sorteia outros objetivos
        Mantém todas as opções e a hora de partida
menu-load = CARREGAR
    .facts =
        Missões salvas em voo (menu: SALVAR MISSÃO)
        Retome o voo de onde foi salvo
menu-fly = VOAR
    .facts = Decolar para a missão do briefing
menu-lined-up = INÍCIO NA PISTA
    .facts =
        Sim: você começa na pista, pronto para decolar
        Não: você começa no pátio e taxia até a pista; seus alas taxiam atrás de você
menu-cold-start = PARTIDA A FRIO
    .facts =
        Ligado: no pátio tudo está desligado: dê partida no motor, ligue a aviônica e alinhe o INS
        Desligado: tudo ligado e alinhado
menu-fly-vr = VOAR EM VR
    .facts =
        Reinicia o jogo no headset de VR
        Voa exatamente esta missão
    .no-mission = Gere uma missão primeiro
    .no-runtime = Nenhum runtime OpenXR (Monado, WiVRn, SteamVR) está ativo
menu-vr-failed = não foi possível iniciar em VR: { $error }

## Resumo da missão

summary-theater = TEATRO
summary-situation = SITUAÇÃO
summary-mission = MISSÃO
summary-opponents = ADVERSÁRIOS
summary-time = HORA
summary-weather = METEOROLOGIA
summary-fuel = COMBUSTÍVEL
summary-night = Noite
summary-day = Dia
summary-time-value = { $daytime }  part. { $depart }
summary-weather-value = { $sky }  vis. { $vis } km
summary-fuel-value = { $fuel } lb
summary-armament = Armamento: { $stores }
summary-intelligence = INTELIGÊNCIA
aircraft-rah66 =
    .facts =
        Helicóptero de reconhecimento furtivo
        Compartimentos: Hellfire ou Stinger
        Difícil de ver no radar, lento ou pairando
menu-ai-flight = Voo da IA
    .facts =
        Aeronaves da IA
        Clássico: os jatos da IA voam sobre trilhos em velocidade fixa e ignoram os mísseis disparados contra eles
        Realista: um modelo de voo como o seu (empuxo, arrasto, limites de g): curvas fechadas e subidas custam velocidade
        Realista: eles se defendem dos mísseis que percebem: crank de um lado para o outro contra disparos distantes, mergulho com flares ou chaff contra os próximos
menu-terrain = Terreno
    .facts =
        Relevo do terreno
        Clássico: o chão plano do jogo original (as montanhas ficam)
        Realista: colinas onduladas e planaltos mais altos; unidades terrestres, locais SAM e pilotos podem se esconder atrás deles
aircraft-oh58 =
    .facts =
        Helicóptero de reconhecimento armado, ágil
        Pilones: Hellfire, Stinger ou casulos de 12,7 mm
        Mira no mastro, visor do capacete
aircraft-ch47 =
    .facts =
        Helicóptero de carga com rotores em tandem
        Transporta cargas de reabastecimento e logística penduradas
        Sem torque a compensar: os rotores se anulam
aircraft-c5 =
    .facts =
        Avião de transporte estratégico quadrimotor
        Leva munição entre as bases aéreas
        Pesado: lento para rolar e rodar
aircraft-ac130 =
    .facts =
        Canhoneira de tiro lateral
        Canhões de 40 mm e 105 mm apontados pelo pod
        Orbite pela esquerda para apontar os canhões

menu-wind = Vento
wind-random = Aleatório
    .facts =
        Conforme o tempo: tempestades sopram mais forte
        Muda a cada nova missão
wind-calm = Calmo
    .facts =
        0-3 kt
        Ar calmo, mar espelhado
wind-light = Fraco
    .facts =
        5-10 kt
        Ondas pequenas
wind-moderate = Moderado
    .facts =
        12-18 kt, rajadas de até 25 kt
        Carneirinhos, os navios balançam um pouco
wind-strong = Forte
    .facts =
        20-30 kt, rajadas de até 45 kt
        Turbulência em baixa altitude, mar agitado
wind-gale = Ventania
    .facts =
        32-45 kt, rajadas de até 65 kt
        Turbulência severa, mar grosso, conveses de porta-aviões em movimento
