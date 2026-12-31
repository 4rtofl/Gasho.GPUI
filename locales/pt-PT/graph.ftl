# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Gráfico de ramos
graph-branches-not-kept = Não foi possível guardar o estado (aberta ou fechada) da lista de ramos. { $error }

## The folder as it is now, under the title

graph-detached = Fora de qualquer ramo (detached HEAD)
graph-read-at = Carregado às { $time }
graph-changes = Alterações sem commit: { $changes }
graph-staged = { $count ->
    [one] { $count } preparada
   *[other] { $count } preparadas
}
graph-unstaged = { $count } por preparar
graph-untracked = { $count ->
    [one] { $count } não monitorizada
   *[other] { $count } não monitorizadas
}
graph-no-changes = Não há alterações sem commit

## Branches

graph-branches = Ramos ({ $count })
graph-checked-out = Em checkout
graph-open-on-github = Abrir no GitHub
graph-no-upstream = Sem upstream
graph-upstream-gone = Upstream eliminado
graph-upstream-gone-tip = { $upstream } foi eliminado
graph-in-sync = Sincronizado
graph-in-sync-tip = Igual a { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit ainda sem push para { $upstream }
   *[other] { $count } commits ainda sem push para { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit em { $upstream } ainda sem pull
   *[other] { $count } commits em { $upstream } ainda sem pull
}

## Commits

graph-commits = Commits
graph-no-commits = Ainda não há commits.
graph-truncated = A mostrar os { $count } mais recentes.
graph-open-commit = Abrir o commit no GitHub
graph-head-detached = HEAD (fora de qualquer ramo)
graph-ref-checked-out = { $name } (em checkout)
graph-ref-synced = { $name }. Mesmo commit que { $upstream }
graph-ref-checked-out-synced = { $name } (em checkout). Mesmo commit que { $upstream }
graph-ref-remote = { $name } (remoto)
graph-ref-tag = Tag { $name }
