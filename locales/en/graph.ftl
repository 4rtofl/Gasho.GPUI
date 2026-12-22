# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = Branch graph
graph-branches-not-kept = Couldn’t save whether the list of branches is open. { $error }

## The folder as it is now, under the title

# In place of the name of the branch.
graph-detached = Not on a branch (detached HEAD)
# { $time }: a time of day.
graph-read-at = Loaded at { $time }
# { $changes }: the ones of the next three there are.
graph-changes = Uncommitted changes: { $changes }
graph-staged = { $count } staged
graph-unstaged = { $count } unstaged
graph-untracked = { $count } untracked
graph-no-changes = No uncommitted changes

## Branches

graph-branches = Branches ({ $count })
# Beside the name of the branch.
graph-checked-out = Checked out
graph-open-on-github = Open on GitHub
# At the right of a branch, how it stands to its upstream. { $upstream }: a branch, such as origin/main.
graph-no-upstream = No upstream
graph-upstream-gone = Upstream deleted
graph-upstream-gone-tip = { $upstream } was deleted
graph-in-sync = In sync
graph-in-sync-tip = Same as { $upstream }
graph-ahead = { $count ->
    [one] { $count } commit not pushed to { $upstream } yet
   *[other] { $count } commits not pushed to { $upstream } yet
}
graph-behind = { $count ->
    [one] { $count } commit on { $upstream } not pulled yet
   *[other] { $count } commits on { $upstream } not pulled yet
}

## Commits

graph-commits = Commits
graph-no-commits = No commits yet.
graph-truncated = Showing the latest { $count }.
graph-open-commit = Open the commit on GitHub
# Tooltips of the names beside a commit. { $name }: a branch or a tag. { $upstream }: a branch, such as origin/main.
graph-head-detached = HEAD (not on a branch)
graph-ref-checked-out = { $name } (checked out)
graph-ref-synced = { $name }. Same commit as { $upstream }
graph-ref-checked-out-synced = { $name } (checked out). Same commit as { $upstream }
graph-ref-remote = { $name } (remote)
graph-ref-tag = Tag { $name }
