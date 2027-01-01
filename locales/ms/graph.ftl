# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Graf cawangan
graph-branches-not-kept = Tidak dapat menyimpan sama ada senarai cawangan dibuka. { $error }

## The folder as it is now, under the title

graph-detached = Tidak berada pada mana-mana cawangan (detached HEAD)
graph-read-at = Dimuatkan pada { $time }
graph-changes = Perubahan belum di-commit: { $changes }
graph-staged = { $count } di-stage
graph-unstaged = { $count } belum di-stage
graph-untracked = { $count } tidak dijejaki
graph-no-changes = Tiada perubahan yang belum di-commit

## Branches

graph-branches = Cawangan ({ $count })
graph-checked-out = Di-checkout
graph-open-on-github = Buka di GitHub
graph-no-upstream = Tiada upstream
graph-upstream-gone = Upstream dipadamkan
graph-upstream-gone-tip = { $upstream } telah dipadamkan
graph-in-sync = Disegerakkan
graph-in-sync-tip = Sama dengan { $upstream }
graph-ahead = { $count } commit belum di-push ke { $upstream }
graph-behind = { $count } commit pada { $upstream } belum di-pull

## Commits

graph-commits = Commit
graph-no-commits = Belum ada commit.
graph-truncated = Memaparkan { $count } yang terkini.
graph-open-commit = Buka commit di GitHub
graph-head-detached = HEAD (tidak berada pada mana-mana cawangan)
graph-ref-checked-out = { $name } (di-checkout)
graph-ref-synced = { $name }. Commit yang sama dengan { $upstream }
graph-ref-checked-out-synced = { $name } (di-checkout). Commit yang sama dengan { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Tag { $name }
