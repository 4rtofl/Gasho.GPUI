# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Graf gałęzi
graph-branches-not-kept = Nie udało się zapisać, czy lista gałęzi jest otwarta. { $error }

## The folder as it is now, under the title

graph-detached = Poza gałęzią (detached HEAD)
graph-read-at = Wczytano o { $time }
graph-changes = Niezatwierdzone zmiany: { $changes }
graph-staged = { $count ->
    [one] { $count } przygotowana
    [few] { $count } przygotowane
    [many] { $count } przygotowanych
   *[other] { $count } przygotowanych
}
graph-unstaged = { $count ->
    [one] { $count } nieprzygotowana
    [few] { $count } nieprzygotowane
    [many] { $count } nieprzygotowanych
   *[other] { $count } nieprzygotowanych
}
graph-untracked = { $count ->
    [one] { $count } nieśledzona
    [few] { $count } nieśledzone
    [many] { $count } nieśledzonych
   *[other] { $count } nieśledzonych
}
graph-no-changes = Brak niezatwierdzonych zmian

## Branches

graph-branches = Gałęzie ({ $count })
graph-checked-out = Bieżąca
graph-open-on-github = Otwórz w GitHub
graph-no-upstream = Brak upstreamu
graph-upstream-gone = Upstream usunięty
graph-upstream-gone-tip = Usunięto { $upstream }
graph-in-sync = Zsynchronizowana
graph-in-sync-tip = Taka sama jak { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit jeszcze niewypchnięty do { $upstream }
    [few] { $count } commity jeszcze niewypchnięte do { $upstream }
    [many] { $count } commitów jeszcze niewypchniętych do { $upstream }
   *[other] { $count } commitów jeszcze niewypchniętych do { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit jeszcze niepobrany z { $upstream }
    [few] { $count } commity jeszcze niepobrane z { $upstream }
    [many] { $count } commitów jeszcze niepobranych z { $upstream }
   *[other] { $count } commitów jeszcze niepobranych z { $upstream }
}

## Commits

graph-commits = Commity
graph-no-commits = Nie ma jeszcze commitów.
graph-truncated = { $count ->
    [one] Wyświetlono { $count } najnowszy commit.
    [few] Wyświetlono { $count } najnowsze commity.
    [many] Wyświetlono { $count } najnowszych commitów.
   *[other] Wyświetlono { $count } najnowszych commitów.
}
graph-open-commit = Otwórz commit w GitHub
graph-head-detached = HEAD (poza gałęzią)
graph-ref-checked-out = { $name } (bieżąca)
graph-ref-synced = { $name }. Ten sam commit co { $upstream }
graph-ref-checked-out-synced = { $name } (bieżąca). Ten sam commit co { $upstream }
graph-ref-remote = { $name } (zdalna)
graph-ref-tag = Tag { $name }
