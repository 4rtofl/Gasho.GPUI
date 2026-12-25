# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Branch-Graph
graph-branches-not-kept = Es konnte nicht gespeichert werden, ob die Branch-Liste ausgeklappt ist. { $error }

## The folder as it is now, under the title

graph-detached = Auf keinem Branch (detached HEAD)
graph-read-at = Geladen um { $time }
graph-changes = Nicht committete Änderungen: { $changes }
graph-staged = { $count } vorgemerkt
graph-unstaged = { $count } nicht vorgemerkt
graph-untracked = { $count } unversioniert
graph-no-changes = Keine offenen Änderungen

## Branches

graph-branches = Branches ({ $count })
graph-checked-out = Ausgecheckt
graph-open-on-github = Auf GitHub öffnen
graph-no-upstream = Kein Upstream
graph-upstream-gone = Upstream gelöscht
graph-upstream-gone-tip = { $upstream } wurde gelöscht
graph-in-sync = Synchron
graph-in-sync-tip = Gleicher Stand wie { $upstream }
graph-ahead = { $count ->
    [one] { $count } Commit noch nicht nach { $upstream } gepusht
   *[other] { $count } Commits noch nicht nach { $upstream } gepusht
}
graph-behind = { $count ->
    [one] { $count } Commit von { $upstream } noch nicht gepullt
   *[other] { $count } Commits von { $upstream } noch nicht gepullt
}

## Commits

graph-commits = Commits
graph-no-commits = Noch keine Commits.
graph-truncated = Die neuesten { $count } werden angezeigt.
graph-open-commit = Commit auf GitHub öffnen
graph-head-detached = HEAD (auf keinem Branch)
graph-ref-checked-out = { $name } (ausgecheckt)
graph-ref-synced = { $name }. Gleicher Commit wie { $upstream }
graph-ref-checked-out-synced = { $name } (ausgecheckt). Gleicher Commit wie { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Tag { $name }
