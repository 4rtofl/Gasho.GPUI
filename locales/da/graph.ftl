# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Branchgraf
graph-branches-not-kept = Kunne ikke gemme, om branchlisten er åben. { $error }

## The folder as it is now, under the title

graph-detached = Ikke på en branch (detached HEAD)
graph-read-at = Indlæst kl. { $time }
graph-changes = Ucommittede ændringer: { $changes }
graph-staged = { $count } staged
graph-unstaged = { $count } ikke staged
graph-untracked = { $count } ikke sporet
graph-no-changes = Ingen ucommittede ændringer

## Branches

graph-branches = Branches ({ $count })
graph-checked-out = Checket ud
graph-open-on-github = Åbn på GitHub
graph-no-upstream = Ingen upstream
graph-upstream-gone = Upstream slettet
graph-upstream-gone-tip = { $upstream } er slettet
graph-in-sync = Synkroniseret
graph-in-sync-tip = Samme som { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit er endnu ikke pushet til { $upstream }
   *[other] { $count } commits er endnu ikke pushet til { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit på { $upstream } er endnu ikke hentet
   *[other] { $count } commits på { $upstream } er endnu ikke hentet
}

## Commits

graph-commits = Commits
graph-no-commits = Ingen commits endnu.
graph-truncated = Viser de seneste { $count }.
graph-open-commit = Åbn dette commit på GitHub
graph-head-detached = HEAD (ikke på en branch)
graph-ref-checked-out = { $name } (checket ud)
graph-ref-synced = { $name }. Samme commit som { $upstream }
graph-ref-checked-out-synced = { $name } (checket ud). Samme commit som { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Tag { $name }
