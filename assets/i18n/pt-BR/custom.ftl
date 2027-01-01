# Missões personalizadas: MISSÃO PERSONALIZADA do menu principal, a lista das missões do jogador e
# o editor de missões (src/custom_mission/), e o briefing de uma missão personalizada
# (crates/stealth-mission/src/custom.rs).

## Menu principal

menu-custom-mission = MISSÃO PERSONALIZADA
    .facts =
        Missões que você mesmo monta no editor de missões
        Posicione unidades, defina suas rotas, escolha os alvos
        Salve, exporte e importe as missões como arquivos

## A lista

cust-list-note = SUAS MISSÕES
cust-none = Nenhuma missão personalizada ainda. Pressione NOVA para montar uma.
cust-unnamed = (sem nome)
cust-row = { $theater } · { $date } { $time } · { $units } unidades
cust-row-issues = { $count ->
    [one] { $count } coisa a corrigir antes de poder voá-la
   *[other] { $count } coisas a corrigir antes de poder voá-la
}
cust-unreadable = Não foi possível ler: { $error }
cust-new = NOVA
    .facts =
        Uma nova missão no editor
cust-edit = EDITAR
    .facts =
        Abre a missão no editor
cust-copy = COPIAR
    .facts =
        Salva uma cópia da missão com um novo nome
cust-delete = EXCLUIR
    .facts =
        Exclui a missão (pergunta antes)
cust-delete-confirm = EXCLUIR MESMO
cust-export = EXPORTAR
    .facts =
        Grava a missão num arquivo JSON para compartilhar
cust-import = IMPORTAR
    .facts =
        Lê uma missão de um arquivo JSON
        No desktop: da pasta de exportações, ou solte um arquivo na janela
cust-fly = VOAR
    .facts =
        Inicia o voo da missão
    .issues = Corrija primeiro o que o editor lista
cust-exported = Exportada para { $path }
cust-downloaded = Exportada: o navegador salva o arquivo
cust-copied = Copiada para a área de transferência
cust-import-none = Nenhum arquivo JSON para importar em { $path }
cust-import-pick = Escolha um arquivo para importar:
cust-paste = Cole o JSON da missão:
cust-imported = "{ $name }" importada
cust-import-failed = Não foi possível importar: { $error }

## O editor

cust-editor = EDITOR DE MISSÕES
cust-unsaved = NÃO SALVA
cust-name = Nome
    .hint = Nome da missão
cust-save = SALVAR
    .facts =
        Salva a missão nas suas missões
    .unnamed = Dê um nome à missão primeiro
cust-saved = Salva
cust-leave-unsaved = A missão tem alterações que não foram salvas.
cust-leave = SAIR SEM SALVAR
cust-theater-clears = Outro teatro ou outra época remove as unidades, os lados dos aeródromos e os alvos.
cust-change-theater = TROCAR
cust-page-mission = MISSÃO
cust-page-units = UNIDADES
cust-date = Data
cust-year = A
cust-month = M
cust-day = D
cust-defences = Defesas do teatro
    .switch = DEFESAS DO TEATRO
    .facts =
        Os sítios SAM do próprio teatro e os canhões ao redor dos locais do inimigo
        Cada sítio do lado do seu aeródromo mais próximo
cust-briefing = Briefing
    .hint = O que é dito ao piloto antes do voo
cust-help-mission = Defina aqui o teatro, a data e a meteorologia, depois posicione as unidades na página UNIDADES. Clique num aeródromo do mapa para definir o lado dele.
cust-blue = AZUL
cust-red = VERMELHO
cust-cat-player = Sua aeronave
cust-cat-aircraft = Aeronaves
cust-cat-helicopters = Helicópteros
cust-cat-air-defence = Defesa aérea
cust-cat-armour = Blindados
cust-cat-ships = Navios
cust-cat-structures = Edifícios
cust-player-placed = Sua aeronave já está posicionada: a segunda tem de sair.
cust-other-side-types = Os tipos do outro lado:
cust-battery = Bateria { $system }
cust-red-sam-sites = Uma bateria desta lista pode ficar em qualquer lugar, com os lançadores em volta do radar. Os sítios SAM próprios do teatro também podem ser ligados: clique em um no mapa.
cust-help-place = Clique no mapa para posicioná-la.
cust-help-units = Escolha uma unidade e clique no mapa para posicioná-la.
cust-in-water = Isto está na água: o lugar dele é em terra.
cust-ship-aground = Este navio ou parte da sua rota está em terra: navios precisam de água.
cust-help-route = Clique no mapa para adicionar waypoints. ESC para terminar.
cust-help-pick = Clique no alvo no mapa.
cust-help-select = Clique numa unidade, num aeródromo, num sítio SAM ou num local do mapa. Arraste unidades e waypoints para movê-los.
cust-nothing-selected = Nada selecionado
cust-primary = PRIMÁRIO
cust-secondary-optional = SECUNDÁRIO (OPCIONAL)
cust-defend = DEFENDER
    .facts =
        Deve sobreviver em vez de ser destruído
        Cumprido após estes minutos ou quando não houver mais atacantes
cust-defend-row = Defender: { $target } ({ $minutes } min)
cust-target = Alvo
cust-owner = Lado
cust-sam-site = Sítio SAM
cust-place = Local
cust-sam-radar = Sistema SAM
cust-site-off = Desativado
cust-site-theater = O do teatro
cust-site-help = Um sítio inimigo deste sistema fica aqui quando a missão começa.
cust-player-unit = Sua aeronave
cust-side = Lado
cust-type = Tipo
cust-waiting-soldier = Animação do soldado
cust-soldier-lookout = 1. Observa o horizonte
cust-soldier-kneeling = 2. Ajoelhado, acenando
cust-soldier-waving = 3. Em pé, acenando
cust-cat-rescue = Resgate
cust-soldier = Soldado à espera
cust-soldier-placed = O soldado já está posicionado: uma missão tem apenas um.
cust-soldier-help = Um soldado aliado a resgatar: pouse um helicóptero a menos de 40 m dele e fique parado por 10 segundos.
cust-soldier-only-target = O embarque dele é o único objetivo da missão.
cust-issue-two-soldiers = apenas um soldado pode esperar o resgate
cust-issue-soldier-target = o soldado deve ser o único objetivo
cust-issue-soldier-settings = exclua o soldado e posicione-o de novo
cust-issue-soldier-helicopter = é preciso um helicóptero para resgatar o soldado
cust-aircraft = Aeronave
cust-count = aeronaves
cust-wingmen = alas
cust-vehicles = veículos
cust-start = Partida
cust-start-air = NO AR
cust-start-ground = AERÓDROMO
cust-start-carrier = PORTA-AVIÕES
cust-starts-at = Partida: { $base }
cust-snap-other = Nenhuma base do seu lado ali: parte da base do outro lado.
cust-snap-none = Nenhuma base desse tipo no teatro: parte no ar.
cust-heading = Proa
cust-delay = Parte após
cust-route = Rota
cust-add-waypoints = ADICIONAR WAYPOINTS
    .facts =
        Depois clique no mapa para adicionar waypoints
        Arraste os waypoints para movê-los, o clique direito remove um
cust-adding-waypoints = CONCLUIR
cust-loop = CIRCUITO
    .facts =
        Depois do último waypoint, voa (percorre) a rota de novo
cust-action-continue = Prosseguir
cust-action-attack = Atacar
cust-action-cap = CAP
cust-action-armed-recon = Reconhecimento armado
cust-action-sead = SEAD
cust-action-hold = Espera
cust-action-land = Pousar
cust-remove-waypoint = Remover o waypoint
cust-no-target = Ainda sem alvo
cust-pick = ESCOLHER
cust-lands-at = Pouso: { $base }
cust-altitude = Altitude
cust-delete-unit = EXCLUIR UNIDADE
cust-ready = Pronta para voar.
cust-issues = A corrigir:
cust-issue-no-player = posicione sua aeronave (UNIDADES, Sua aeronave)
cust-issue-two-players = só uma aeronave pode ser a sua
cust-issue-no-primary = escolha um alvo primário
cust-issue-missing-target = um alvo sumiu
cust-issue-no-base = { $unit } não tem base de onde partir
cust-issue-enemy-base = { $unit } parte da base do outro lado
cust-issue-player-loop = sua rota não pode ser um circuito
cust-issue-theater = teatro desconhecido
cust-zoom-in = Aproximar
cust-zoom-out = Afastar
cust-zoom-fit = O teatro inteiro

## O briefing

cust-briefing-title = Missão personalizada
cust-briefing-none = Nenhum
cust-briefing-primary = Destruir: { $targets }
cust-briefing-secondary = Secundários: { $targets }
cust-briefing-defend = Defender: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Aviões de ataque inimigos são esperados sobre { $place }. Mantenha o céu até que sejam repelidos: um único que passe pode tirá-lo de ação.
scen-intercept = O alerta antecipado informa { $aircraft } a caminho de { $place }. Abata-os antes que cheguem.
scen-escorted = Caças os escoltam.
scen-cas-column = Uma coluna inimiga de { $count } veículos blindados está em movimento perto de { $place }. Encontre-a e destrua-a.
scen-cas-group = { $count } veículos blindados inimigos se reuniram em volta de { $place }. Destrua-os antes que sigam adiante.
scen-armour = { $count } veículos blindados perto de { $place }
