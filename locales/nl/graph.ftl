# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Branchgrafiek
graph-branches-not-kept = Kon niet opslaan of de lijst met branches open is. { $error }

## The folder as it is now, under the title

graph-detached = Niet op een branch (detached HEAD)
graph-read-at = Geladen om { $time }
graph-changes = Niet-gecommitte wijzigingen: { $changes }
graph-staged = { $count } gestaged
graph-unstaged = { $count } niet gestaged
graph-untracked = { $count } niet gevolgd
graph-no-changes = Geen niet-gecommitte wijzigingen

## Branches

graph-branches = Branches ({ $count })
graph-checked-out = Uitgecheckt
graph-open-on-github = Openen op GitHub
graph-no-upstream = Geen upstream
graph-upstream-gone = Upstream verwijderd
graph-upstream-gone-tip = { $upstream } is verwijderd
graph-in-sync = Gesynchroniseerd
graph-in-sync-tip = Gelijk aan { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit nog niet gepusht naar { $upstream }
   *[other] { $count } commits nog niet gepusht naar { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit op { $upstream } nog niet gepulld
   *[other] { $count } commits op { $upstream } nog niet gepulld
}

## Commits

graph-commits = Commits
graph-no-commits = Nog geen commits.
graph-truncated = De nieuwste { $count } worden getoond.
graph-open-commit = De commit openen op GitHub
graph-head-detached = HEAD (niet op een branch)
graph-ref-checked-out = { $name } (uitgecheckt)
graph-ref-synced = { $name }. Zelfde commit als { $upstream }
graph-ref-checked-out-synced = { $name } (uitgecheckt). Zelfde commit als { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Tag { $name }
