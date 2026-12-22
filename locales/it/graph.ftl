# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Grafico dei branch
graph-branches-not-kept = Impossibile salvare lo stato (aperto o chiuso) dell’elenco dei branch. { $error }

## The folder as it is now, under the title

graph-detached = Non su un branch (detached HEAD)
graph-read-at = Caricato alle ore { $time }
graph-changes = Modifiche senza commit: { $changes }
graph-staged = { $count } in staging
graph-unstaged = { $count } non in staging
graph-untracked = { $count ->
    [one] { $count } non tracciata
   *[other] { $count } non tracciate
}
graph-no-changes = Nessuna modifica senza commit

## Branches

graph-branches = Branch ({ $count })
graph-checked-out = In checkout
graph-open-on-github = Apri su GitHub
graph-no-upstream = Senza upstream
graph-upstream-gone = Upstream eliminato
graph-upstream-gone-tip = { $upstream } è stato eliminato
graph-in-sync = Sincronizzato
graph-in-sync-tip = Uguale a { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit non ancora inviato a { $upstream } (push)
   *[other] { $count } commit non ancora inviati a { $upstream } (push)
}
graph-behind = { $count ->
    [one] { $count } commit in { $upstream } non ancora recuperato (pull)
   *[other] { $count } commit in { $upstream } non ancora recuperati (pull)
}

## Commits

graph-commits = Commit
graph-no-commits = Ancora nessun commit.
graph-truncated = Commit mostrati: gli ultimi { $count }.
graph-open-commit = Apri il commit su GitHub
graph-head-detached = HEAD (non su un branch)
graph-ref-checked-out = { $name } (in checkout)
graph-ref-synced = { $name }. Stesso commit di { $upstream }
graph-ref-checked-out-synced = { $name } (in checkout). Stesso commit di { $upstream }
graph-ref-remote = { $name } (remoto)
graph-ref-tag = Tag { $name }
