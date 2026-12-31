# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Haarakaavio
graph-branches-not-kept = Ei voitu tallentaa, onko haaraluettelo auki. { $error }

## The folder as it is now, under the title

graph-detached = Ei missään haarassa (detached HEAD)
graph-read-at = Ladattu klo { $time }
graph-changes = Commitoimattomat muutokset: { $changes }
graph-staged = { $count } indeksissä
graph-unstaged = { $count } ei indeksissä
graph-untracked = { $count } seuraamatta
graph-no-changes = Ei commitoimattomia muutoksia

## Branches

graph-branches = Haarat ({ $count })
graph-checked-out = Käytössä
graph-open-on-github = Avaa GitHubissa
graph-no-upstream = Ei etähaaraa
graph-upstream-gone = Etähaara poistettu
graph-upstream-gone-tip = { $upstream } on poistettu
graph-in-sync = Synkronoitu
graph-in-sync-tip = Sama kuin { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit, jota ei ole vielä pushattu haaraan { $upstream }
   *[other] { $count } committia, joita ei ole vielä pushattu haaraan { $upstream }
}
graph-behind = { $count ->
    [one] { $count } commit haarassa { $upstream }, ei vielä pullattu
   *[other] { $count } committia haarassa { $upstream }, ei vielä pullattu
}

## Commits

graph-commits = Commitit
graph-no-commits = Ei vielä committeja.
graph-truncated = Näytetään { $count } uusinta.
graph-open-commit = Avaa commit GitHubissa
graph-head-detached = HEAD (ei missään haarassa)
graph-ref-checked-out = { $name } (käytössä)
graph-ref-synced = { $name }. Sama commit kuin { $upstream }
graph-ref-checked-out-synced = { $name } (käytössä). Sama commit kuin { $upstream }
graph-ref-remote = { $name } (etähaara)
graph-ref-tag = Tagi { $name }
