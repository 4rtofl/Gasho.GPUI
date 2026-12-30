# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Graful ramurilor
graph-branches-not-kept = Nu s-a putut salva dacă lista de ramuri este deschisă. { $error }

## The folder as it is now, under the title

graph-detached = Pe nicio ramură (detached HEAD)
graph-read-at = Încărcat la { $time }
graph-changes = Modificări fără commit: { $changes }
graph-staged = { $count } în staging
graph-unstaged = { $count } fără staging
graph-untracked = { $count ->
    [one] { $count } neurmărită
    [few] { $count } neurmărite
   *[other] { $count } neurmărite
}
graph-no-changes = Nicio modificare fără commit

## Branches

graph-branches = Ramuri ({ $count })
graph-checked-out = Curentă
graph-open-on-github = Deschide pe GitHub
graph-no-upstream = Fără upstream
graph-upstream-gone = Upstream șters
graph-upstream-gone-tip = Ramura { $upstream } a fost ștearsă
graph-in-sync = Sincronizată
graph-in-sync-tip = La fel ca { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit încă fără push în { $upstream }
    [few] { $count } commituri încă fără push în { $upstream }
   *[other] { $count } de commituri încă fără push în { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit din { $upstream } încă nepreluat cu pull
    [few] { $count } commituri din { $upstream } încă nepreluate cu pull
   *[other] { $count } de commituri din { $upstream } încă nepreluate cu pull
}

## Commits

graph-commits = Commituri
graph-no-commits = Niciun commit deocamdată.
graph-truncated = Se afișează cele mai noi { $count }.
graph-open-commit = Deschide commitul pe GitHub
graph-head-detached = HEAD (pe nicio ramură)
graph-ref-checked-out = { $name } (curentă)
graph-ref-synced = { $name }. Același commit ca { $upstream }
graph-ref-checked-out-synced = { $name } (curentă). Același commit ca { $upstream }
graph-ref-remote = { $name } (la distanță)
graph-ref-tag = Eticheta { $name }
