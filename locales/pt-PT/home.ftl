# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Início
home-server-count = { $count ->
    [one] { $count } servidor de trabalho
   *[other] { $count } servidores de trabalho
}
home-session-count = { $count ->
    [one] { $count } sessão
   *[other] { $count } sessões
}
home-new-session = Nova sessão
home-reset-order = Repor disposição
home-reset-order-tip = Volta a colocar os mosaicos na ordem original
home-order-not-saved = Não foi possível guardar a ordem dos mosaicos. { $error }
home-tile-move = Arrastar para mover (as teclas de seta também funcionam)

## The numbers at the top

home-busy = A trabalhar
home-waiting = À sua espera
home-idle = Inativas
home-sent = Prompts enviados
home-tokens = Tokens
home-names-more = { $names } e mais { $count }
home-names-none = Nenhuma
home-last-day = Últimas 24 horas
home-last-day-both = Últimas 24 h (Claude Code e Codex)
home-last-day-subagents = Últimas 24 horas (com subagentes)
home-day-before = Em comparação com as 24 horas anteriores
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sessões
home-sessions-none = Ainda não há sessões iniciadas a partir do Gasho.
home-sessions-loading = À espera da lista…
home-start-session = Iniciar uma nova sessão
home-show-less = Mostrar menos
home-show-all = Mostrar tudo ({ $count })
home-queued = { $count } em fila
home-session-tokens = { $total } tokens
home-session-tokens-with = Tokens que esta sessão usou até agora (incluindo subagentes)
home-session-tokens-without = Tokens que esta sessão usou até agora (sem contar os subagentes)
home-cost = ${ $cost }
home-needs-permission = Pedido de permissão
home-needs-answer = À espera de resposta
home-waits-for-answer = À espera de que responda a uma pergunta
home-waits-for-plan = À espera de que aprove o plano
home-waits = À sua espera

## The notifications

home-notifications = Notificações
home-notifications-count = { " " }({ $count })
home-notifications-spread = Ver todas
home-notifications-stack = Empilhar
home-notifications-read = Marcar lidas
home-notifications-none = Não há novas notificações

## The tokens

home-breakdown = Repartição dos tokens (últimas 24 horas)
home-breakdown-none = Não foram usados tokens nas últimas 24 horas.
home-tokens-input = Entrada
home-tokens-output = Saída
home-tokens-cache-write = Escritas na cache
home-tokens-cache-read = Leituras da cache
home-tokens-cache-read-note = As leituras da cache são a conversa até esse ponto, relida de cada vez.
home-heatmap = Mapa de calor dos tokens
home-heatmap-loading = A carregar…
home-heatmap-none = Ainda não foram usados tokens. Quando uma sessão iniciada a partir do Gasho usar tokens, a quantidade de cada dia aparece aqui.
home-heatmap-outdated = Nenhum gasho-daemon está a enviar os tokens por dia. Atualize o gasho-daemon para os ver aqui.
home-heatmap-note = Os dias seguem a hora do Japão. Inclui os subagentes.
home-heatmap-note-both = Os dias seguem a hora do Japão. Inclui os subagentes do Claude Code, mas não os do Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokens
home-heatmap-less = Menos
home-heatmap-more = Mais
home-heatmap-best = Máximo: { $date } ·{ " " }
home-heatmap-year = { $total } { $unit } no último ano
home-heatmap-months = { $count ->
    [one] { $total } { $unit } em { $count } mês
   *[other] { $total } { $unit } nos últimos { $count } meses
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } em { $count } semana
   *[other] { $total } { $unit } nas últimas { $count } semanas
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] { $count } ficheiro enviado
   *[other] { $count } ficheiros enviados
}
home-did-send-prompt = Prompt enviado
home-did-what = { $did }: { $what }
home-did-allow = Permitido
home-did-allow-always = Permitido sempre
home-did-deny = Recusado
home-did-answer = Pergunta respondida
home-did-approve = Plano aprovado
home-did-revise = Alterações ao plano pedidas
home-did-answer-permission = Pedido de permissão respondido
home-did-stop-at-question = Parado sem responder à pergunta
home-did-stop-at-plan = Parado sem aprovar o plano
home-did-screen = Ação no ecrã
home-did-screen-times = { $count ->
    [one] { $count } ação no ecrã
   *[other] { $count } ações no ecrã
}
home-did-screen-times-on = { $count ->
    [one] { $count } ação no ecrã · { $device }
   *[other] { $count } ações no ecrã · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } ação no ecrã · { $device } e outros
   *[other] { $count } ações no ecrã · { $device } e outros
}
home-did-enable-plugin = Plugin ativado
home-did-disable-plugin = Plugin desativado
home-did-move-plugin = Servidores de trabalho de um plugin alterados
home-did-set-plugin = Definição de um plugin alterada
home-did-add-plugin = Plugin adicionado
home-did-update-plugin = Plugin atualizado
home-did-remove-plugin = Plugin removido
home-did-update-daemon = gasho-daemon atualizado
home-did-open-terminal = Terminal aberto
home-did-close-terminal = Terminal fechado
home-did-end-terminal = Terminal terminado
home-did-create-folder = Pasta criada
home-did-start = Nova sessão iniciada
home-did-trust-and-start = Confiança dada e nova sessão iniciada
home-did-clone = Clonado
home-did-add-repo = Repositório adicionado
home-did-remove-repo = Repositório removido
home-did-create-file = Ficheiro criado
home-did-save-file = Ficheiro guardado
home-did-interrupt = Trabalho interrompido
home-did-stop-task = Tarefa em segundo plano parada
home-did-stop-tasks = Todas as tarefas em segundo plano paradas
home-did-rename = Nome alterado
home-did-rename-unnamed = Nome de uma sessão alterado
home-did-fork = Fork criado
home-did-fork-unnamed = Fork de uma sessão criado
home-did-delete = Sessão eliminada
home-did-delete-unnamed = Sessão eliminada
home-did-pin = Separador afixado
home-did-unpin = Separador desafixado
home-did-end-outside = Conversa fora do Gasho terminada
home-did-delete-worktree = Worktree eliminada
home-did-delete-worktree-force = Worktree eliminada (alterações rejeitadas)
home-operations = Ações recentes
home-operations-none = Ainda não há ações.
home-operation-of-plugin = Plugin
home-operation-of-ended = Sessão terminada

## The working servers

home-machines = Servidores de trabalho
home-machines-none = Nenhum servidor de trabalho registado.
home-machine-sessions = { $count ->
    [one] { $count } sessão
   *[other] { $count } sessões
}
home-machine-can-update = { $facts } (atualização disponível)
home-machine-offline = Offline · Última ligação: { $when }

## The memory

home-memory = Memória
home-memory-caution = Atenção
home-memory-warning = Alerta
home-memory-unsupported = Não suportado
