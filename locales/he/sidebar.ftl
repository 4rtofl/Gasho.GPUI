# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = בית
sidebar-devices = מכשירים
# Beside 端末: a gasho-daemon or the Gasho server can be updated.
sidebar-devices-update = עדכון
sidebar-plugins = תוספים
sidebar-automations = אוטומציות
sidebar-more = כלים נוספים
# { $name }: the plugin a row above it is of.
sidebar-more-plugin = תוסף { $name }
sidebar-more-settings = התאמת סרגל הצד
sidebar-settings = הגדרות
sidebar-accounts = חשבונות
# Beside アカウント: an account has to be logged in to again.
sidebar-accounts-login = נדרשת התחברות
# What the mark on an item tells while the items show as icons alone, after the item's name.
sidebar-mark-updates = { $count ->
    [one] עדכון אחד זמין
    [two] 2 עדכונים זמינים
   *[other] { $count } עדכונים זמינים
}
sidebar-mark-notices = { $count ->
    [one] התראה אחת
    [two] 2 התראות
   *[other] { $count } התראות
}
sidebar-mark-update = יש עדכון זמין
# At the top of a narrow window, while the Gasho server is not connected.
sidebar-reconnecting = מתחבר מחדש…

## The Reactions

sidebar-reactions-none = אין עדיין Reactions
sidebar-reactions-unfold = הרחבה
sidebar-reactions-fold = כיווץ
# The title of those left out of the row, the one that ran last first.
sidebar-reactions-by-run = לפי הריצה האחרונה
# In place of when a Reaction ran last.
sidebar-reactions-not-run = עדיין לא רץ

## The list of worktrees

sidebar-worktrees = worktrees
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-worktrees-of = worktrees · { $repos }
# The buttons at the title's right, under the pointer.
sidebar-clone = שכפול מאגר
sidebar-order-reset = חזרה לסדר לפי השימוש האחרון
# The list of the sessions a plugin makes in the sidebar, where it cannot be shown. { $why }: why, such as the first of them.
sidebar-list-not-started = עדיין לא התחיל
sidebar-list-not-shown = מוצגים worktrees, כי לא ניתן להציג את הרשימה של { $plugin } (הסיבה מופיעה במסך התוסף).
sidebar-list-trouble = רשימת הסשנים בסרגל הצד: { $why }
# At a worktree's right, in little room: it is being deleted, or a session in it waits for the person.
sidebar-worktree-deleting = במחיקה
sidebar-worktree-waiting = ממתין
# The mark that shows the worktrees nested under one, or hides them.
sidebar-worktree-unfold = הרחבה
sidebar-worktree-fold = כיווץ
# What a worktree with a name of its own is: its branch, or its folder.
sidebar-worktree-branch = ענף { $branch }
sidebar-worktree-folder = תיקייה { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = סינון לפי מאגר
sidebar-filter-grouping = קיבוץ לפי
sidebar-filter-flat = ללא קיבוץ
sidebar-filter-by-repo = מאגר
sidebar-filter-by-status = בעבודה או פנוי
# Under headings the person makes, each worktree put there by hand.
sidebar-filter-by-hand = סטטוסים משלך
sidebar-filter-view = תצוגה
sidebar-filter-nest = קינון של worktrees
sidebar-filter-manage = הוספה והסרה של מאגרים…
# The button that opens it, under the pointer; { $states } is the two after it, with common-comma between.
sidebar-filter-button = סינון וקיבוץ
sidebar-filter-button-on = סינון וקיבוץ ({ $states })
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-filter-on-repos = סינון: { $repos }
# { $grouping }: such as sidebar-filter-by-repo.
sidebar-filter-on-grouping = קיבוץ לפי: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = ממתין לך
sidebar-group-waiting-tip = ה-worktrees עם סשן שממתין לתשובה שלך לבקשת הרשאה או לשאלה, או לאישור שלך לתוכנית
sidebar-group-busy = בעבודה
sidebar-group-busy-tip = ה-worktrees עם סשן ש-Claude עובד בו
sidebar-group-idle = פנוי
sidebar-group-idle-tip = ה-worktrees שבהם Claude מוכן להנחיה הבאה שלך
sidebar-group-offline-tip = ה-worktrees עם סשנים בשרת עבודה לא מחובר
sidebar-group-none = ללא סשנים
sidebar-group-none-tip = ה-worktrees ללא סשנים (כאלה שהסשנים שלהם הסתיימו וכאלה של מאגרים שנוספו, כולל בשרת עבודה לא מחובר)
sidebar-group-other = אחר
sidebar-group-outside = מחוץ למאגרים
sidebar-group-outside-tip = { $machine } · תיקיות מחוץ למאגרים
# Beside a repository's name, where another has the same and the folder of this one is not known.
sidebar-group-folder-unknown = תיקייה לא ידועה
# At a folded heading's right: how many of its worktrees wait for the person.
sidebar-group-waiting-count = { $count ->
    [one] { $count } ממתין
    [two] 2 ממתינים
   *[other] { $count } ממתינים
}

## Starting a session from a heading

# { $group }: the heading, such as a repository's name.
sidebar-launch-in = התחלת סשן חדש ב-{ $group }
sidebar-launch-with-agent = התחלה עם סוכן לבחירה
sidebar-launch-with-account = התחלה עם סוכן וחשבון לבחירה
sidebar-launch-failed = התחלת הסשן נכשלה.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = ממשיך
sidebar-state-waiting = ממתין
sidebar-state-failed = שגיאה
sidebar-failed-tip-reason = { "\u200F" }{ $name }: { $reason }
sidebar-failed-tip-more = עוד { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = יש להזין שם.
sidebar-name-too-long = השם יכול להכיל עד { $count } תווים.
sidebar-name-control = השם לא יכול להכיל מעברי שורה או תווי בקרה.
sidebar-delete-outside = לא ניתן למחוק מ-Gasho תיקיות שמחוץ למאגר Git.
sidebar-delete-main = לא ניתן למחוק את ה-worktree הראשי של מאגר (התיקייה של המאגר עצמו).
sidebar-delete-outdated = הגרסה של gasho-daemon ב-{ $machine } ישנה מדי ולא מאפשרת למחוק worktrees. יש לעדכן את gasho-daemon.
sidebar-remove-outdated = הגרסה של gasho-daemon ב-{ $machine } ישנה מדי ולא מאפשרת להסיר מאגרים. יש לעדכן את gasho-daemon.
sidebar-remove-not-added = המאגר הזה לא נוסף ב-{ $machine }.
