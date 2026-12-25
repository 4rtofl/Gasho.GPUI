# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Graf větví
graph-branches-not-kept = Nepodařilo se uložit, jestli je seznam větví rozbalený. { $error }

## The folder as it is now, under the title

graph-detached = Mimo větev (detached HEAD)
graph-read-at = Načteno: { $time }
graph-changes = Změny bez commitu: { $changes }
graph-staged = připravené { $count }
graph-unstaged = nepřipravené { $count }
graph-untracked = nesledované { $count }
graph-no-changes = Žádné změny bez commitu

## Branches

graph-branches = Větve ({ $count })
graph-checked-out = Aktuální
graph-open-on-github = Otevřít na GitHubu
graph-no-upstream = Bez upstreamu
graph-upstream-gone = Upstream smazán
graph-upstream-gone-tip = Větev { $upstream } byla smazána
graph-in-sync = Synchronizováno
graph-in-sync-tip = Stejné jako { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit ještě neodeslaný do { $upstream }
    [few] { $count } commity ještě neodeslané do { $upstream }
   *[other] { $count } commitů ještě neodeslaných do { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit v { $upstream } ještě nestažený
    [few] { $count } commity v { $upstream } ještě nestažené
   *[other] { $count } commitů v { $upstream } ještě nestažených
}

## Commits

graph-commits = Commity
graph-no-commits = Zatím žádné commity.
graph-truncated = Zobrazuje se { $count } nejnovějších.
graph-open-commit = Otevřít commit na GitHubu
graph-head-detached = HEAD (mimo větev)
graph-ref-checked-out = { $name } (aktuální)
graph-ref-synced = { $name }. Stejný commit jako { $upstream }
graph-ref-checked-out-synced = { $name } (aktuální). Stejný commit jako { $upstream }
graph-ref-remote = { $name } (vzdálená)
graph-ref-tag = Tag { $name }
