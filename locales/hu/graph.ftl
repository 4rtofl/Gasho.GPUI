# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Ágak gráfja
graph-branches-not-kept = Nem sikerült menteni, hogy nyitva van-e az ágak listája. { $error }

## The folder as it is now, under the title

graph-detached = Nem ágon áll (detached HEAD)
graph-read-at = Betöltve: { $time }
graph-changes = Nem commitolt módosítások: { $changes }
graph-staged = { $count } előkészített
graph-unstaged = { $count } nem előkészített
graph-untracked = { $count } nem követett
graph-no-changes = Minden módosítás commitolva

## Branches

graph-branches = Ágak ({ $count })
graph-checked-out = Aktuális
graph-open-on-github = Megnyitás a GitHubon
graph-no-upstream = Nincs upstream
graph-upstream-gone = Törölt upstream
graph-upstream-gone-tip = Ezt az ágat törölték: { $upstream }
graph-in-sync = Szinkronban
graph-in-sync-tip = Azonos ezzel: { $upstream }
graph-ahead = { $count } commit még nincs pusholva ide: { $upstream }
graph-behind = { $count } commit még nincs letöltve innen: { $upstream }

## Commits

graph-commits = Commitok
graph-no-commits = Még nincs commit.
graph-truncated = A legújabb { $count } látható.
graph-open-commit = Commit megnyitása a GitHubon
graph-head-detached = HEAD (nem ágon áll)
graph-ref-checked-out = { $name } (aktuális)
graph-ref-synced = { $name }. Ugyanaz a commit, mint itt: { $upstream }
graph-ref-checked-out-synced = { $name } (aktuális). Ugyanaz a commit, mint itt: { $upstream }
graph-ref-remote = { $name } (távoli)
graph-ref-tag = Címke: { $name }
