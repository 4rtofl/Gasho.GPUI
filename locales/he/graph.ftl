# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The branch graph.

## The panel (src/ui/graph_panel.rs)

graph-title = גרף הענפים
graph-branches-not-kept = לא ניתן היה לשמור אם רשימת הענפים פתוחה או סגורה. { $error }

## The folder as it is now, under the title

# In place of the name of the branch.
graph-detached = לא על ענף (detached HEAD)
# { $time }: a time of day.
graph-read-at = נטען בשעה { $time }
# { $changes }: the ones of the next three there are.
graph-changes = שינויים שלא נכנסו ל-commit: { $changes }
graph-staged = { $count } ב-stage
graph-unstaged = { $count } לא ב-stage
graph-untracked = { $count } לא במעקב
graph-no-changes = אין שינויים שלא נכנסו ל-commit

## Branches

graph-branches = ענפים ({ $count })
# Beside the name of the branch.
graph-checked-out = הענף הנוכחי
graph-open-on-github = פתיחה ב-GitHub
# At the right of a branch, how it stands to its upstream. { $upstream }: a branch, such as origin/main.
graph-no-upstream = אין upstream
graph-upstream-gone = ה-upstream נמחק
graph-upstream-gone-tip = { $upstream } נמחק
graph-in-sync = מסונכרן
graph-in-sync-tip = זהה ל-{ $upstream }
graph-ahead = { $count ->
    [one] עדיין לא נדחף ל-{ $upstream }: commit אחד
    [two] עדיין לא נדחפו ל-{ $upstream }: 2 commits
   *[other] עדיין לא נדחפו ל-{ $upstream }: { $count } commits
}
graph-behind = { $count ->
    [one] עדיין לא נמשך מ-{ $upstream }: commit אחד
    [two] עדיין לא נמשכו מ-{ $upstream }: 2 commits
   *[other] עדיין לא נמשכו מ-{ $upstream }: { $count } commits
}

## Commits

graph-commits = היסטוריית commits
graph-no-commits = אין עדיין commits.
graph-truncated = { $count ->
    [one] מוצג ה-commit האחרון.
    [two] מוצגים 2 ה-commits האחרונים.
   *[other] מוצגים { $count } ה-commits האחרונים.
}
graph-open-commit = פתיחת ה-commit ב-GitHub
# Tooltips of the names beside a commit. { $name }: a branch or a tag. { $upstream }: a branch, such as origin/main.
graph-head-detached = { "\u200F" }HEAD (לא על ענף)
graph-ref-checked-out = { $name } (הענף הנוכחי)
graph-ref-synced = { $name }. אותו commit כמו { $upstream }
graph-ref-checked-out-synced = { $name } (הענף הנוכחי). אותו commit כמו { $upstream }
graph-ref-remote = { $name } (מרוחק)
graph-ref-tag = תגית { $name }
