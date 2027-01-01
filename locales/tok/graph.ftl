# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = sitelen palisa
graph-branches-not-kept = mi ken ala awen e open pi kulupu palisa. { $error }

## The folder as it is now, under the title

# In place of the name of the branch.
graph-detached = palisa ala (detached HEAD)
# { $time }: a time of day.
graph-read-at = mi lukin lon { $time }
# { $changes }: the ones of the next three there are.
graph-changes = ante pi awen ala: { $changes }
graph-staged = kama awen { $count }
graph-unstaged = kama awen ala { $count }
graph-untracked = sona ala { $count }
graph-no-changes = ante ale li awen

## Branches

graph-branches = palisa ({ $count })
# Beside the name of the branch.
graph-checked-out = lon tenpo ni
graph-open-on-github = o open lon ilo GitHub
# At the right of a branch, how it stands to its upstream. { $upstream }: a branch, such as origin/main.
graph-no-upstream = palisa mama ala
graph-upstream-gone = palisa mama li weka
graph-upstream-gone-tip = { $upstream } li weka
graph-in-sync = sama mama
graph-in-sync-tip = sama { $upstream }
graph-ahead = ante awen { $count } li tawa ala { $upstream } (push ala)
graph-behind = ante awen { $count } li lon { $upstream }, li kama ala tawa ni

## Commits

graph-commits = ante awen
graph-no-commits = ante awen li lon ala.
graph-truncated = mi lukin e ante awen sin { $count }.
graph-open-commit = o open e ante awen lon ilo GitHub
# Tooltips of the names beside a commit. { $name }: a branch or a tag. { $upstream }: a branch, such as origin/main.
graph-head-detached = HEAD (palisa ala)
graph-ref-checked-out = { $name } (lon tenpo ni)
graph-ref-synced = { $name }. ona li lon ante awen sama { $upstream }
graph-ref-checked-out-synced = { $name } (lon tenpo ni). ona li lon ante awen sama { $upstream }
graph-ref-remote = { $name } (lon ma ante)
graph-ref-tag = nimi awen { $name }
