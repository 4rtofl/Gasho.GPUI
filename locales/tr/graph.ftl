# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Dal grafiği
graph-branches-not-kept = Dal listesinin açık olup olmadığı kaydedilemedi. { $error }

## The folder as it is now, under the title

graph-detached = Bir dalda değil (detached HEAD)
graph-read-at = Yüklendi: { $time }
graph-changes = Commit edilmemiş değişiklikler: { $changes }
graph-staged = { $count } hazırlanmış
graph-unstaged = { $count } hazırlanmamış
graph-untracked = { $count } izlenmeyen
graph-no-changes = Commit edilmemiş değişiklik yok

## Branches

graph-branches = Dallar ({ $count })
graph-checked-out = Checkout edilmiş
graph-open-on-github = GitHub’da aç
graph-no-upstream = Upstream yok
graph-upstream-gone = Upstream silinmiş
graph-upstream-gone-tip = { $upstream } silinmiş
graph-in-sync = Eşitlenmiş
graph-in-sync-tip = { $upstream } ile aynı
graph-ahead = { $upstream } dalına henüz push edilmemiş { $count } commit
graph-behind = { $upstream } dalında olup henüz pull edilmemiş { $count } commit

## Commits

graph-commits = Commit’ler
graph-no-commits = Henüz commit yok.
graph-truncated = En yeni { $count } commit gösteriliyor.
graph-open-commit = Commit’i GitHub’da aç
graph-head-detached = HEAD (bir dalda değil)
graph-ref-checked-out = { $name } (checkout edilmiş)
graph-ref-synced = { $name }. { $upstream } ile aynı commit
graph-ref-checked-out-synced = { $name } (checkout edilmiş). { $upstream } ile aynı commit
graph-ref-remote = { $name } (uzak)
graph-ref-tag = Etiket: { $name }
