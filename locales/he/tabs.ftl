# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] שיחה אחת פתוחה מחוץ ל-Gasho
    [two] 2 שיחות פתוחות מחוץ ל-Gasho
   *[other] { $count } שיחות פתוחות מחוץ ל-Gasho
}
tabs-outside-move = העברה ל-Gasho

## The tabs

tabs-header-hide = הסתרת שורת הכותרת
tabs-header-show = הצגת שורת הכותרת
tabs-launch = התחלת סשן חדש ב-worktree הזה
# On a tab's ×. The … is for the question asked first.
tabs-delete-asks = מחיקה…
# On a tab: the session, and the account it runs with.
tabs-session-of-account = { "\u200F" }{ $session } ({ $account })
tabs-account = חשבון: { $account }
tabs-background = { $count ->
    [one] משימה אחת פועלת ברקע
    [two] 2 משימות פועלות ברקע
   *[other] { $count } משימות פועלות ברקע
}
tabs-order-not-saved = שמירת סדר הכרטיסיות נכשלה. { $error }
tabs-not-pinned = הצמדת הכרטיסייה נכשלה.
tabs-not-unpinned = ביטול הצמדת הכרטיסייה נכשל.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = פתיחה מחדש של שיחה קודמת
tabs-history = שיחות קודמות
# { $agent }: Claude Code, Codex….
tabs-history-agent-account = חשבון { $agent }
# Among the accounts to open them with: the one each conversation ran with.
tabs-history-own-account = החשבון של השיחה המקורית
tabs-history-loading = טוען…
tabs-history-untitled = (שיחה ללא שם)
tabs-history-empty = אין שיחות קודמות לפתיחה מחדש.
# The button under what is told of a conversation opened again: opens its session.
tabs-history-open = פתיחה

## The header

# Back to the home.
tabs-home = בית
tabs-session-account = החשבון של הסשן הזה (לא ברירת המחדל)
# { $model }: the model asked for through an API key.
tabs-session-api = חיבור ה-API של הסשן הזה ({ $model })
# Of a session whose account is not the default, after where it is.
tabs-header-account = חשבון: { $account }
tabs-files = קבצים
tabs-files-tip = פתיחת הקבצים שבתיקייה של הסשן הזה
# { $ago }: how long ago, such as 3 hours ago.
tabs-last-active = פעילות אחרונה { $ago }
# { $cost }: in US dollars, such as 1.25.
tabs-cost = עלות: { "\u200F" }{ "\u2066" }${ $cost }{ "\u2069" }

## The session's repositories and branches, in the header

tabs-repos = כמה מאגרים…
tabs-repos-tip = בחירת מאגר לפתיחה ב-GitHub
# Over the list of them.
tabs-repos-count = מאגרים ({ $count })
tabs-repo-on-github = פתיחה ב-GitHub
tabs-repo-without-github = לא ב-GitHub
tabs-repo-without-github-tip = אין למאגר remote ב-GitHub (origin)
tabs-branches = ענפים…
tabs-branches-tip = פתיחת גרף הענפים ומעבר בין מאגרים
tabs-branch-tip = פתיחת גרף הענפים
tabs-branch-on-github = פתיחה ב-GitHub

## The header as an island over the conversation

# The button that has the plugins' buttons where there is no room for them.
tabs-island-more = חלוניות של תוספים
tabs-island-close = כיווץ שורת הכותרת
