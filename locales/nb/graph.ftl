# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Grengraf
graph-branches-not-kept = Kunne ikke lagre om listen over grener er åpen. { $error }

## The folder as it is now, under the title

graph-detached = Ikke på en gren (detached HEAD)
graph-read-at = Lastet inn kl. { $time }
graph-changes = Ucommittede endringer: { $changes }
graph-staged = { $count } staget
graph-unstaged = { $count } ikke staget
graph-untracked = { $count } usporet
graph-no-changes = Ingen ucommittede endringer

## Branches

graph-branches = Grener ({ $count })
graph-checked-out = Utsjekket
graph-open-on-github = Åpne på GitHub
graph-no-upstream = Ingen upstream
graph-upstream-gone = Upstream slettet
graph-upstream-gone-tip = { $upstream } er slettet
graph-in-sync = Synkronisert
graph-in-sync-tip = Samme som { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit er ikke pushet til { $upstream } ennå
   *[other] { $count } commits er ikke pushet til { $upstream } ennå
}
graph-behind = { $count ->
    [one] { $count } commit på { $upstream } er ikke hentet inn ennå
   *[other] { $count } commits på { $upstream } er ikke hentet inn ennå
}

## Commits

graph-commits = Commits
graph-no-commits = Ingen commits ennå.
graph-truncated = Viser de { $count } nyeste.
graph-open-commit = Åpne commiten på GitHub
graph-head-detached = HEAD (ikke på en gren)
graph-ref-checked-out = { $name } (utsjekket)
graph-ref-synced = { $name }. Samme commit som { $upstream }
graph-ref-checked-out-synced = { $name } (utsjekket). Samme commit som { $upstream }
graph-ref-remote = { $name } (ekstern)
graph-ref-tag = Tagg { $name }
