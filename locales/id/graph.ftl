# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Grafik branch
graph-branches-not-kept = Gagal menyimpan status buka-tutup daftar branch. { $error }

## The folder as it is now, under the title

graph-detached = Tidak berada di branch (detached HEAD)
graph-read-at = Dimuat pukul { $time }
graph-changes = Perubahan yang belum di-commit: { $changes }
graph-staged = { $count } staged
graph-unstaged = { $count } unstaged
graph-untracked = { $count } untracked
graph-no-changes = Tidak ada perubahan yang belum di-commit

## Branches

graph-branches = Branch ({ $count })
graph-checked-out = Di-checkout
graph-open-on-github = Buka di GitHub
graph-no-upstream = Tanpa upstream
graph-upstream-gone = Upstream dihapus
graph-upstream-gone-tip = { $upstream } sudah dihapus
graph-in-sync = Sinkron
graph-in-sync-tip = Sama dengan { $upstream }
graph-ahead = { $count } commit belum di-push ke { $upstream }
graph-behind = { $count } commit di { $upstream } belum di-pull

## Commits

graph-commits = Commit
graph-no-commits = Belum ada commit.
graph-truncated = Menampilkan { $count } commit terbaru.
graph-open-commit = Buka commit di GitHub
graph-head-detached = HEAD (tidak berada di branch)
graph-ref-checked-out = { $name } (di-checkout)
graph-ref-synced = { $name }. Commit yang sama dengan { $upstream }
graph-ref-checked-out-synced = { $name } (di-checkout). Commit yang sama dengan { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Tag { $name }
