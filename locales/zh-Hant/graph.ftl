# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = 分支圖
graph-branches-not-kept = 無法儲存分支清單的展開狀態。{ $error }

## The folder as it is now, under the title

graph-detached = 未指向任何分支（detached HEAD）
graph-read-at = 載入時間：{ $time }
graph-changes = 未 commit 的變更：{ $changes }
graph-staged = 已暫存 { $count }
graph-unstaged = 未暫存 { $count }
graph-untracked = 未追蹤 { $count }
graph-no-changes = 沒有未 commit 的變更

## Branches

graph-branches = 分支（{ $count }）
graph-checked-out = 已簽出
graph-open-on-github = 在 GitHub 上開啟
graph-no-upstream = 無上游
graph-upstream-gone = 上游已刪除
graph-upstream-gone-tip = { $upstream } 已刪除
graph-in-sync = 已同步
graph-in-sync-tip = 與 { $upstream } 相同
graph-ahead = { $count } 個 commit 尚未 push 到 { $upstream }
graph-behind = { $upstream } 上有 { $count } 個 commit 尚未 pull

## Commits

graph-commits = Commit
graph-no-commits = 還沒有 commit。
graph-truncated = 只顯示最新的 { $count } 個。
graph-open-commit = 在 GitHub 上開啟這個 commit
graph-head-detached = HEAD（未指向任何分支）
graph-ref-checked-out = { $name }（已簽出）
graph-ref-synced = { $name }。與 { $upstream } 是同一個 commit
graph-ref-checked-out-synced = { $name }（已簽出）。與 { $upstream } 是同一個 commit
graph-ref-remote = { $name }（遠端）
graph-ref-tag = 標籤 { $name }
