# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } conversa está aberta fora do Gasho
   *[other] { $count } conversas estão abertas fora do Gasho
}
tabs-outside-move = Mover para o Gasho

## The tabs

tabs-header-hide = Ocultar cabeçalho
tabs-header-show = Mostrar cabeçalho
tabs-launch = Iniciar uma nova sessão nesta worktree
tabs-delete-asks = Eliminar…
tabs-session-of-account = { $session } ({ $account })
tabs-account = Conta: { $account }
tabs-background = { $count ->
    [one] { $count } tarefa em execução em segundo plano
   *[other] { $count } tarefas em execução em segundo plano
}
tabs-order-not-saved = Não foi possível guardar a ordem dos separadores. { $error }
tabs-not-pinned = Não foi possível afixar o separador.
tabs-not-unpinned = Não foi possível desafixar o separador.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Reabrir uma conversa anterior
tabs-history = Conversas anteriores
tabs-history-agent-account = Conta do { $agent }
tabs-history-own-account = A mesma de antes
tabs-history-loading = A carregar…
tabs-history-untitled = (Conversa sem título)
tabs-history-empty = Não há conversas anteriores para reabrir.
tabs-history-open = Abrir

## The header

tabs-home = Início
tabs-session-account = Conta desta sessão (não é a predefinida)
tabs-session-api = Ligação API desta sessão ({ $model })
tabs-header-account = Conta: { $account }
tabs-files = Ficheiros
tabs-files-tip = Abrir os ficheiros da pasta desta sessão
tabs-last-active = Última atividade: { $ago }
tabs-cost = Custo: ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Vários repositórios…
tabs-repos-tip = Escolher um repositório para abrir no GitHub
tabs-repos-count = Repositórios ({ $count })
tabs-repo-on-github = Abrir no GitHub
tabs-repo-without-github = Não está no GitHub
tabs-repo-without-github-tip = Não tem um repositório remoto no GitHub (origin)
tabs-branches = Ramos…
tabs-branches-tip = Abrir o gráfico de ramos e alternar entre repositórios
tabs-branch-tip = Abrir o gráfico de ramos
tabs-branch-on-github = Abrir no GitHub

tabs-island-more = Painéis de plugins
tabs-island-close = Recolher cabeçalho
