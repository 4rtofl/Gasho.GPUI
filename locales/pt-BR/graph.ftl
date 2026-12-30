# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Gráfico de branches
graph-branches-not-kept = Não foi possível salvar se a lista de branches fica aberta. { $error }

## The folder as it is now, under the title

graph-detached = Fora de um branch (detached HEAD)
graph-read-at = Carregado às { $time }
graph-changes = Alterações sem commit: { $changes }
graph-staged = { $count ->
    [one] { $count } preparada
   *[other] { $count } preparadas
}
graph-unstaged = { $count ->
    [one] { $count } não preparada
   *[other] { $count } não preparadas
}
graph-untracked = { $count ->
    [one] { $count } não rastreada
   *[other] { $count } não rastreadas
}
graph-no-changes = Nenhuma alteração sem commit

## Branches

graph-branches = Branches ({ $count })
graph-checked-out = Em checkout
graph-open-on-github = Abrir no GitHub
graph-no-upstream = Sem upstream
graph-upstream-gone = Upstream excluído
graph-upstream-gone-tip = { $upstream } foi excluído
graph-in-sync = Sincronizado
graph-in-sync-tip = Igual a { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit ainda sem push para { $upstream }
   *[other] { $count } commits ainda sem push para { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit de { $upstream } ainda sem pull
   *[other] { $count } commits de { $upstream } ainda sem pull
}

## Commits

graph-commits = Commits
graph-no-commits = Nenhum commit ainda.
graph-truncated = { $count ->
    [one] Mostrando { $count } commit, o mais recente.
   *[other] Mostrando os { $count } mais recentes.
}
graph-open-commit = Abrir o commit no GitHub
graph-head-detached = HEAD (fora de um branch)
graph-ref-checked-out = { $name } (em checkout)
graph-ref-synced = { $name }. Mesmo commit que { $upstream }
graph-ref-checked-out-synced = { $name } (em checkout). Mesmo commit que { $upstream }
graph-ref-remote = { $name } (remoto)
graph-ref-tag = Tag { $name }
