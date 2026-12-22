# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = ブランチグラフ
graph-branches-not-kept = ブランチの一覧の開閉を保存できませんでした。{ $error }

## The folder as it is now, under the title

# In place of the name of the branch.
graph-detached = 特定のブランチを指していません（detached HEAD）
# { $time }: a time of day.
graph-read-at = { $time } に読み込み
# { $changes }: the ones of the next three there are.
graph-changes = 未コミットの変更：{ $changes }
graph-staged = ステージ済み { $count }
graph-unstaged = 未ステージ { $count }
graph-untracked = 未追跡 { $count }
graph-no-changes = 未コミットの変更なし

## Branches

graph-branches = ブランチ（{ $count }）
# Beside the name of the branch.
graph-checked-out = チェックアウト中
graph-open-on-github = GitHub で開く
# At the right of a branch, how it stands to its upstream. { $upstream }: a branch, such as origin/main.
graph-no-upstream = 上流なし
graph-upstream-gone = 上流は削除済み
graph-upstream-gone-tip = { $upstream } は削除されています
graph-in-sync = 同期済み
graph-in-sync-tip = { $upstream } と同じ
graph-ahead = { $upstream } にまだ push していないコミット { $count } 件
graph-behind = { $upstream } にあって、まだ取り込んでいないコミット { $count } 件

## Commits

graph-commits = コミット
graph-no-commits = コミットはまだありません。
graph-truncated = 新しいものから { $count } 件を表示しています。
graph-open-commit = GitHub でコミットを開く
# Tooltips of the names beside a commit. { $name }: a branch or a tag. { $upstream }: a branch, such as origin/main.
graph-head-detached = HEAD（特定のブランチを指していません）
graph-ref-checked-out = { $name }（チェックアウト中）
graph-ref-synced = { $name }。{ $upstream } と同じコミット
graph-ref-checked-out-synced = { $name }（チェックアウト中）。{ $upstream } と同じコミット
graph-ref-remote = { $name }（リモート）
graph-ref-tag = タグ { $name }
