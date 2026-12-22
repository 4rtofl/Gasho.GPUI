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
home-reset-order = Restaurar layout
home-reset-order-tip = Devolve os blocos à ordem original
home-order-not-saved = Não foi possível salvar a ordem dos blocos. { $error }
home-tile-move = Arraste para mover (as setas do teclado também funcionam)

## The numbers at the top

home-busy = Trabalhando
home-waiting = Aguardando você
home-idle = Ociosas
home-sent = Prompts enviados
home-tokens = Tokens
home-names-more = { $names } e mais { $count }
home-names-none = Nenhuma
home-last-day = Últimas 24 horas
home-last-day-both = Últimas 24 h (Claude Code e Codex)
home-last-day-subagents = Últimas 24 h (com subagentes)
home-day-before = Em comparação com as 24 horas anteriores
home-time-range = { $from }–{ $to }
home-hour-range = { $from }h–{ $to }h

## The sessions

home-sessions = Sessões
home-sessions-none = Nenhuma sessão iniciada pelo Gasho ainda.
home-sessions-loading = Aguardando a lista…
home-start-session = Iniciar uma sessão
home-show-less = Mostrar menos
home-show-all = Mostrar todas ({ $count })
home-queued = { $count } na fila
home-session-tokens = { $total } tokens
home-session-tokens-with = Tokens que esta sessão usou até agora (incluindo subagentes)
home-session-tokens-without = Tokens que esta sessão usou até agora (sem incluir subagentes)
home-cost = US$ { $cost }
home-needs-permission = Solicitação de permissão
home-needs-answer = Aguardando resposta
home-waits-for-answer = Aguardando você responder a uma pergunta
home-waits-for-plan = Aguardando você aprovar o plano
home-waits = Aguardando você

## The notifications

home-notifications = Notificações
home-notifications-count = { " " }({ $count })
home-notifications-spread = Ver todas
home-notifications-stack = Empilhar
home-notifications-read = Marcar lidas
home-notifications-none = Nenhuma notificação nova

## The tokens

home-breakdown = Distribuição de tokens (últimas 24 horas)
home-breakdown-none = Nenhum token usado nas últimas 24 horas.
home-tokens-input = Entrada
home-tokens-output = Saída
home-tokens-cache-write = Gravações no cache
home-tokens-cache-read = Leituras do cache
home-tokens-cache-read-note = As leituras do cache são a conversa até ali, lida de novo a cada vez.
home-heatmap = Mapa de calor de tokens
home-heatmap-loading = Carregando…
home-heatmap-none = Nenhum token usado ainda. Quando uma sessão iniciada pelo Gasho usar tokens, a quantidade de cada dia aparecerá aqui.
home-heatmap-outdated = Nenhum gasho-daemon está enviando os tokens por dia. Atualize o gasho-daemon para vê-los aqui.
home-heatmap-note = Os dias seguem o horário do Japão. Os subagentes estão incluídos.
home-heatmap-note-both = Os dias seguem o horário do Japão. Os subagentes estão incluídos no Claude Code, mas não no Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = tokens
home-heatmap-less = Menos
home-heatmap-more = Mais
home-heatmap-best = Pico: { $date } ·{ " " }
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
    [one] { $count } arquivo enviado
   *[other] { $count } arquivos enviados
}
home-did-send-prompt = Prompt enviado
home-did-what = { $did }: { $what }
home-did-allow = Permitido
home-did-allow-always = Sempre permitido
home-did-deny = Negado
home-did-answer = Pergunta respondida
home-did-approve = Plano aprovado
home-did-revise = Alterações no plano solicitadas
home-did-answer-permission = Solicitação de permissão respondida
home-did-stop-at-question = Interrompido sem responder à pergunta
home-did-stop-at-plan = Interrompido sem aprovar o plano
home-did-screen = Ação na tela
home-did-screen-times = { $count ->
    [one] { $count } ação na tela
   *[other] { $count } ações na tela
}
home-did-screen-times-on = { $count ->
    [one] { $count } ação na tela · { $device }
   *[other] { $count } ações na tela · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } ação na tela · { $device } e outros
   *[other] { $count } ações na tela · { $device } e outros
}
home-did-enable-plugin = Plugin ativado
home-did-disable-plugin = Plugin desativado
home-did-move-plugin = Servidores de trabalho do plugin alterados
home-did-set-plugin = Configuração de plugin alterada
home-did-add-plugin = Plugin adicionado
home-did-update-plugin = Plugin atualizado
home-did-remove-plugin = Plugin removido
home-did-update-daemon = gasho-daemon atualizado
home-did-open-terminal = Terminal aberto
home-did-close-terminal = Terminal fechado
home-did-end-terminal = Terminal encerrado
home-did-create-folder = Pasta criada
home-did-start = Sessão iniciada
home-did-trust-and-start = Pasta marcada como confiável e sessão iniciada
home-did-clone = Repositório clonado
home-did-add-repo = Repositório adicionado
home-did-remove-repo = Repositório removido
home-did-create-file = Arquivo criado
home-did-save-file = Arquivo salvo
home-did-interrupt = Trabalho interrompido
home-did-stop-task = Tarefa em segundo plano interrompida
home-did-stop-tasks = Todas as tarefas em segundo plano interrompidas
home-did-rename = Renomeada
home-did-rename-unnamed = Sessão renomeada
home-did-fork = Fork criado
home-did-fork-unnamed = Fork de uma sessão criado
home-did-delete = Excluída
home-did-delete-unnamed = Sessão excluída
home-did-pin = Aba fixada
home-did-unpin = Aba desafixada
home-did-end-outside = Conversa fora do Gasho encerrada
home-did-delete-worktree = Worktree excluída
home-did-delete-worktree-force = Worktree excluída (com descarte das alterações)
home-operations = Ações recentes
home-operations-none = Nenhuma ação ainda.
home-operation-of-plugin = Plugin
home-operation-of-ended = Sessão encerrada

## The working servers

home-machines = Servidores de trabalho
home-machines-none = Nenhum servidor de trabalho registrado.
home-machine-sessions = { $count ->
    [one] { $count } sessão
   *[other] { $count } sessões
}
home-machine-can-update = { $facts } (atualização disponível)
home-machine-offline = Offline · Última conexão { $when }

## The memory

home-memory = Memória
home-memory-caution = Atenção
home-memory-warning = Alerta
home-memory-unsupported = Sem suporte
