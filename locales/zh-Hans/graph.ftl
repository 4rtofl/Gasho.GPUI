# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = 分支图
graph-branches-not-kept = 无法保存分支列表的展开状态。{ $error }

## The folder as it is now, under the title

graph-detached = 不在任何分支上（detached HEAD）
graph-read-at = 加载于 { $time }
graph-changes = 未提交的更改：{ $changes }
graph-staged = { $count } 个已暂存
graph-unstaged = { $count } 个未暂存
graph-untracked = { $count } 个未跟踪
graph-no-changes = 没有未提交的更改

## Branches

graph-branches = 分支（{ $count }）
graph-checked-out = 已检出
graph-open-on-github = 在 GitHub 上打开
graph-no-upstream = 无上游
graph-upstream-gone = 上游已删除
graph-upstream-gone-tip = { $upstream } 已被删除
graph-in-sync = 已同步
graph-in-sync-tip = 与 { $upstream } 相同
graph-ahead = { $count } 个提交尚未推送到 { $upstream }
graph-behind = { $upstream } 上有 { $count } 个提交尚未拉取

## Commits

graph-commits = 提交
graph-no-commits = 还没有提交。
graph-truncated = 仅显示最新的 { $count } 个。
graph-open-commit = 在 GitHub 上打开此提交
graph-head-detached = HEAD（不在任何分支上）
graph-ref-checked-out = { $name }（已检出）
graph-ref-synced = { $name }。与 { $upstream } 是同一提交
graph-ref-checked-out-synced = { $name }（已检出）。与 { $upstream } 是同一提交
graph-ref-remote = { $name }（远程）
graph-ref-tag = 标签 { $name }
