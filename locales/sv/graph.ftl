# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Branchgraf
graph-branches-not-kept = Kunde inte spara om branchlistan är öppen eller stängd. { $error }

## The folder as it is now, under the title

graph-detached = Inte på någon branch (detached HEAD)
graph-read-at = Laddades kl. { $time }
graph-changes = Ocommittade ändringar: { $changes }
graph-staged = { $count ->
    [one] { $count } stagad
   *[other] { $count } stagade
}
graph-unstaged = { $count ->
    [one] { $count } ej stagad
   *[other] { $count } ej stagade
}
graph-untracked = { $count ->
    [one] { $count } ospårad
   *[other] { $count } ospårade
}
graph-no-changes = Inga ocommittade ändringar

## Branches

graph-branches = Brancher ({ $count })
graph-checked-out = Utcheckad
graph-open-on-github = Öppna på GitHub
graph-no-upstream = Ingen upstream
graph-upstream-gone = Upstream raderad
graph-upstream-gone-tip = { $upstream } har raderats
graph-in-sync = Synkad
graph-in-sync-tip = Samma som { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit som inte har pushats till { $upstream } än
   *[other] { $count } commits som inte har pushats till { $upstream } än
}
graph-behind = { $count ->
    [one] { $count } commit på { $upstream } som inte har pullats än
   *[other] { $count } commits på { $upstream } som inte har pullats än
}

## Commits

graph-commits = Commits
graph-no-commits = Inga commits än.
graph-truncated = Visar de senaste { $count }.
graph-open-commit = Öppna commiten på GitHub
graph-head-detached = HEAD (inte på någon branch)
graph-ref-checked-out = { $name } (utcheckad)
graph-ref-synced = { $name }. Samma commit som { $upstream }
graph-ref-checked-out-synced = { $name } (utcheckad). Samma commit som { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Tagg { $name }
