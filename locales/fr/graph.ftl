# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Graphe des branches
graph-branches-not-kept = Impossible d’enregistrer l’état de la liste des branches (ouverte ou fermée). { $error }

## The folder as it is now, under the title

graph-detached = Sur aucune branche (HEAD détachée)
graph-read-at = Chargé à { $time }
graph-changes = Modifications non commitées : { $changes }
graph-staged = { $count ->
    [one] { $count } indexée
   *[other] { $count } indexées
}
graph-unstaged = { $count ->
    [one] { $count } non indexée
   *[other] { $count } non indexées
}
graph-untracked = { $count ->
    [one] { $count } non suivie
   *[other] { $count } non suivies
}
graph-no-changes = Aucune modification non commitée

## Branches

graph-branches = Branches ({ $count })
graph-checked-out = Active
graph-open-on-github = Ouvrir sur GitHub
graph-no-upstream = Sans upstream
graph-upstream-gone = Upstream supprimé
graph-upstream-gone-tip = { $upstream } a été supprimé
graph-in-sync = Synchronisée
graph-in-sync-tip = Identique à { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit pas encore poussé vers { $upstream }
   *[other] { $count } commits pas encore poussés vers { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit sur { $upstream } pas encore récupéré
   *[other] { $count } commits sur { $upstream } pas encore récupérés
}

## Commits

graph-commits = Commits
graph-no-commits = Aucun commit pour le moment.
graph-truncated = { $count ->
    [one] Affichage du commit le plus récent ({ $count }).
   *[other] Affichage des { $count } commits les plus récents.
}
graph-open-commit = Ouvrir le commit sur GitHub
graph-head-detached = HEAD (sur aucune branche)
graph-ref-checked-out = { $name } (active)
graph-ref-synced = { $name }. Même commit que { $upstream }
graph-ref-checked-out-synced = { $name } (active). Même commit que { $upstream }
graph-ref-remote = { $name } (distante)
graph-ref-tag = Tag { $name }
