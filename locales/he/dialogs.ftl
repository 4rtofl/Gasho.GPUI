# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

# { $name }: a working server.
dialogs-daemon-too-old = כדי להשתמש בזה יש לעדכן את gasho-daemon ב-{ $name } לגרסה 0.9.0 ומעלה.
# Beside a working server's name, as common-folder is beside a folder.
dialogs-working-server = שרת עבודה
# Beside a worktree's name, or in dialogs-repo-unregister-staying.
dialogs-sessions = { $count ->
    [one] סשן אחד
    [two] 2 סשנים
   *[other] { $count } סשנים
}
# The button of a dialog that renames, and the same while it does.
dialogs-rename-run = שינוי שם
dialogs-renaming = משנה שם…
# Before a colon and why, as dialogs-not-deleted and dialogs-end-outside-failed.
dialogs-not-renamed = שינוי השם נכשל
dialogs-not-deleted = המחיקה נכשלה
# At the top of the window: the session or the worktree { $name } was not deleted, for { $error }, a sentence.
dialogs-not-removed = { "\u200F" }"{ $name }": { $error }
dialogs-session-gone = הסשן לא נמצא

## Registering repositories

dialogs-repos-title = הוספה והסרה של מאגרים
dialogs-repos-note = ה-worktrees של מאגר שהוספת מופיעים בסרגל הצד גם בלי שיחה ב-Gasho. לכל שרת עבודה יש מאגרים משלו.
dialogs-repos-no-server = אין שרתי עבודה.
dialogs-repos-old = הגרסה של gasho-daemon בשרת העבודה הזה ישנה מדי ולא מאפשרת להוסיף מאגרים. יש לעדכן את gasho-daemon.
dialogs-repos-offline = המאגרים שהוספת יופיעו כאן לאחר החיבור.
dialogs-repos-none = לא נוספו מאגרים.
# Beside a repository.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
    [two] 2 worktrees
   *[other] { $count } worktrees
}
# Takes a repository off the list; its folder stays.
dialogs-repos-unregister = הסרה
dialogs-repos-unregistering = מסיר…
dialogs-repos-not-unregistered = ההסרה נכשלה.
dialogs-repos-offered = מאגרים להוספה
dialogs-repos-search = סינון לפי שם מאגר או נתיב
dialogs-repos-no-match = לא נמצאו מאגרים תואמים.
dialogs-repos-offers-old = הגרסה של gasho-daemon בשרת העבודה הזה ישנה מדי ולא יכולה להציע מאגרים. כדי לראות הצעות, יש לעדכן את gasho-daemon.
dialogs-repos-none-trusted = אין מאגרי Git בתיקיות ש-Claude Code נותן בהן אמון.
dialogs-repos-all-registered = כל המאגרים בתיקיות ש-Claude Code נותן בהן אמון כבר נוספו.
# Over the field of the folder's path.
dialogs-repos-other-folder = הוספת תיקייה שאינה ברשימה (אם זו תיקייה של worktree, או תיקייה שמכילה worktrees, יתווסף המאגר שלהם)
dialogs-repos-register = הוספה
dialogs-repos-not-absolute = יש להזין נתיב מוחלט לתיקייה.
dialogs-repos-registered = נוסף: { $path }
dialogs-repos-not-registered = ההוספה נכשלה.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = להסיר את המאגר הזה?
dialogs-repo-unregister-does = { $name } יוסר מהמאגרים שנוספו ב-{ $server }. התיקיות והקבצים שלו לא יימחקו.
# { $sessions } is dialogs-sessions.
dialogs-repo-unregister-staying = { $count ->
    [one] גם אחרי ההסרה יישאר ברשימה worktree אחד שיש בו סשנים ({ $sessions }).
    [two] גם אחרי ההסרה יישארו ברשימה 2 worktrees שיש בהם סשנים ({ $sessions }).
   *[other] גם אחרי ההסרה יישארו ברשימה { $count } worktrees שיש בהם סשנים ({ $sessions }).
}
dialogs-repo-unregister-leaving = { $count ->
    [one] מהרשימה ייעלם worktree אחד ללא סשנים.
    [two] מהרשימה ייעלמו 2 worktrees ללא סשנים.
   *[other] מהרשימה ייעלמו { $count } worktrees ללא סשנים.
}
dialogs-repo-unregister-run = הסרה
dialogs-repo-unregister-running = מסיר…
dialogs-repo-unregister-failed = הסרת המאגר נכשלה.

## Naming a worktree, and several at once

dialogs-worktree-name-note = השם הזה יופיע בסרגל הצד במקום שם הענף, בכל המכשירים. ניקוי השם מחזיר את שם הענף.
dialogs-worktree-name-clear = ניקוי השם
dialogs-worktree-names-title = { $count ->
    [one] שינוי השם של worktree אחד
    [two] שינוי השמות של 2 worktrees
   *[other] שינוי השמות של { $count } worktrees
}
dialogs-worktree-names-note = בשמות הנוכחיים (או בשם הענף, כשאין שם), כל מופע של הטקסט לחיפוש יוחלף בטקסט החדש.
dialogs-worktree-names-search = הטקסט לחיפוש
dialogs-worktree-names-replace = הטקסט החדש
# What a worktree is called after: its name becomes empty, and its branch shows.
dialogs-worktree-names-cleared = { $branch } (השם נוקה)
dialogs-worktree-names-unchanged = ללא שינוי
dialogs-worktree-names-run = { $count ->
    [one] שינוי שם אחד
    [two] שינוי 2 שמות
   *[other] שינוי { $count } שמות
}

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = למחוק את ה-worktree הזה?
# What deleting it does, or deleting several, by what is in them: no session, { $count }, or { $count } of Claude Code
# alone.
dialogs-worktree-remove-does = תיקיית ה-worktree תימחק מהדיסק (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] הסשן שבפנים יסתיים, ותיקיית ה-worktree תימחק מהדיסק (git worktree remove).
    [two] 2 הסשנים שבפנים יסתיימו, ותיקיית ה-worktree תימחק מהדיסק (git worktree remove).
   *[other] { $count } הסשנים שבפנים יסתיימו, ותיקיית ה-worktree תימחק מהדיסק (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] הפעולה סוגרת את Claude Code בסשן שבפנים ומוחקת את תיקיית ה-worktree מהדיסק (git worktree remove).
    [two] הפעולה סוגרת את Claude Code ב-2 הסשנים שבפנים ומוחקת את תיקיית ה-worktree מהדיסק (git worktree remove).
   *[other] הפעולה סוגרת את Claude Code ב-{ $count } הסשנים שבפנים ומוחקת את תיקיית ה-worktree מהדיסק (git worktree remove).
}
# Right after one of the three above.
dialogs-worktree-remove-stops = { " " }סשנים שעדיין בעבודה ייעצרו באמצע.
dialogs-worktree-remove-kept = השיחות יישארו ב-{ $server }.
dialogs-worktree-remove-branch = למחוק גם את הענף המקומי { $branch }
dialogs-worktree-remove-forced = מחיקה כולל השינויים
# In place of the branch's name.
dialogs-worktree-no-branch = (ללא)
# One of these two, or both listed, are the { $changes } of dialogs-worktree-kept and dialogs-bulk-remove-has.
dialogs-changes-uncommitted = { $count ->
    [one] שינוי אחד שלא נכנס ל-commit
    [two] 2 שינויים שלא נכנסו ל-commit
   *[other] { $count } שינויים שלא נכנסו ל-commit
}
dialogs-changes-unpushed = { $count ->
    [one] עבודה שלא נדחפה (commit אחד)
    [two] עבודה שלא נדחפה (2 commits)
   *[other] עבודה שלא נדחפה ({ $count } commits)
}
dialogs-worktree-kept = ה-worktree לא נמחק, כי יש בו { $changes }. המחיקה תגרום לאיבוד העבודה הזאת.
# Why it cannot be deleted now, as dialogs-worktree-server-gone.
dialogs-worktree-removing = המחיקה כבר מתבצעת.
dialogs-worktree-server-gone = שרת העבודה כבר לא מופיע ברשימה.
dialogs-bulk-remove-title = { $count ->
    [one] למחוק worktree אחד?
    [two] למחוק 2 worktrees?
   *[other] למחוק { $count } worktrees?
}
dialogs-bulk-remove-kept = השיחות יישארו בשרתי העבודה שלהן.
dialogs-bulk-remove-left-out = ה-worktrees שלא יימחקו
dialogs-bulk-remove-branches = למחוק גם את הענפים המקומיים שלהם
# Under a worktree that was not deleted.
dialogs-bulk-remove-has = יש בו { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] לא נמחק worktree אחד, כי יש בו שינויים שלא נכנסו ל-commit או commits שלא נדחפו. המחיקה תגרום לאיבוד העבודה הזאת.
    [two] לא נמחקו 2 worktrees, כי יש בהם שינויים שלא נכנסו ל-commit או commits שלא נדחפו. המחיקה תגרום לאיבוד העבודה הזאת.
   *[other] לא נמחקו { $count } worktrees, כי יש בהם שינויים שלא נכנסו ל-commit או commits שלא נדחפו. המחיקה תגרום לאיבוד העבודה הזאת.
}
# Beside a worktree's name.
dialogs-bulk-remove-done = נמחק
dialogs-bulk-remove-run = { $count ->
    [one] מחיקת worktree אחד
    [two] מחיקת 2 worktrees
   *[other] מחיקת { $count } worktrees
}
dialogs-bulk-remove-running = מוחק… ({ $done } מתוך { $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = להעביר את השיחות של ה-worktree הזה ל-Gasho?
dialogs-end-outside-note = הפעולה סוגרת את Claude Code בשיחות הבאות, שפתוחות מחוץ ל-Gasho (ב-Orca או במסוף).
dialogs-end-outside-working = הפעולה סוגרת את Claude Code בשיחות הבאות, שפתוחות מחוץ ל-Gasho (ב-Orca או במסוף). שיחות שעדיין בעבודה ייעצרו באמצע.
dialogs-end-outside-kept = השיחות יישארו ב-{ $server }. שיחות שרוצים להמשיך אפשר לפתוח מחדש ב-Gasho, מתוך השיחות הקודמות שמימין לכרטיסיות.
dialogs-end-outside-run = סגירת Claude Code
dialogs-end-outside-running = סוגר…
dialogs-end-outside-failed = סגירת Claude Code נכשלה
dialogs-end-outside-changed = השיחות, או מצב העבודה שלהן, השתנו. יש לבדוק את הרשימה וללחוץ שוב על "סגירת Claude Code".
dialogs-end-outside-none-left = לא נותרו סשנים מחוץ ל-Gasho שאפשר לסיים.
dialogs-end-outside-no-server = שרת העבודה לא נמצא.
dialogs-end-outside-offline = שרת העבודה לא מחובר.
dialogs-end-outside-old = שרת העבודה הזה לא תומך בסיום סשנים מחוץ ל-Gasho.

## Forking a session

dialogs-fork-title = פיצול
dialogs-fork-note = סשן חדש יתחיל באותה תיקייה, עם השיחה עד כאן. אפשר להמשיך להשתמש גם בסשן המקורי.
dialogs-fork-name = שם הסשן החדש (יופיע גם באפליקציה הרשמית)
dialogs-fork-name-codex = שם הסשן החדש (יופיע גם ב-Codex)
# The name a fork of the session { $name } gets unless another is typed, kept with the session.
dialogs-fork-name-of = { $name } (פיצול)
dialogs-fork-name-empty = יש להזין שם.
dialogs-fork-name-long = השם יכול להכיל עד 60 תווים.
dialogs-fork-name-control = השם לא יכול להכיל מעברי שורה או תווי בקרה.
# { $name }: an account.
dialogs-fork-account-own = { $name } (כמו בסשן המקורי)
dialogs-fork-run = פיצול
dialogs-fork-running = מתחיל…
dialogs-fork-failed = פיצול הסשן נכשל.
dialogs-fork-opened = הסשן המפוצל נפתח.

## Renaming a session

dialogs-session-rename-claude = השם ישתנה ב-Gasho ובאפליקציה הרשמית. השינוי נמסר ל-Claude Code באמצעות { "\u2066/rename\u2069" } (אם הוא בעבודה, אחרי שהיא תסתיים).
dialogs-session-rename-codex = השם ישתנה ב-Gasho וב-Codex.
dialogs-session-rename-antigravity = השם ישתנה ב-Gasho. כותרת השיחה ב-Antigravity תישאר כפי שהיא.
dialogs-session-rename-qwen = השם ישתנה ב-Gasho. כותרת השיחה ב-Qwen Code תישאר כפי שהיא.
dialogs-session-renamed = השם שונה.
dialogs-session-not-renamed = שינוי השם נכשל.

## Deleting a session

dialogs-session-remove-title = למחוק את הסשן הזה?
dialogs-session-remove-does = הסשן "{ $name }" יוסר מהרשימה של Gasho.
dialogs-session-remove-does-claude = הפעולה סוגרת את Claude Code בסשן "{ $name }" ומסירה את הסשן מהרשימה של Gasho.
# This and the next come right after one of the two above.
dialogs-session-remove-stops = { " " }העבודה שלו תיעצר באמצע.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }הודעה אחת שממתינה לשליחה לא תישלח.
    [two] { " " }2 הודעות שממתינות לשליחה לא יישלחו.
   *[other] { " " }{ $count } הודעות שממתינות לשליחה לא יישלחו.
}
dialogs-session-remove-kept = השיחה תישאר ב-{ $server }. אפשר לפתוח אותה מחדש מתוך השיחות הקודמות שמימין לכרטיסיות.
dialogs-session-remove-kept-terminal = השיחה תישאר ב-{ $server }. אפשר לפתוח אותה מחדש במסוף באמצעות { $command }.
dialogs-session-remove-kept-codex = השיחה תישאר ב-Codex. אפשר לפתוח אותה באמצעות codex resume ב-{ $server }.
dialogs-session-remove-kept-agent = השיחה תישאר ב-{ $agent } שב-{ $server }. אפשר לפתוח אותה מחדש מתוך השיחות הקודמות שמימין לכרטיסיות (ללא התמונות שנשלחו).

## The menus a right click opens

dialogs-menu-rename = שינוי שם…
dialogs-menu-delete = מחיקה…
# Takes a repository off the list; its folder stays. The next names it, in the menu of its worktree.
dialogs-menu-unregister = הסרה…
dialogs-menu-unregister-named = הסרת { $name }…
dialogs-menu-worktrees = { $count ->
    [one] נבחר worktree אחד
    [two] נבחרו 2 worktrees
   *[other] נבחרו { $count } worktrees
}
dialogs-menu-worktrees-kept = לא ניתן למחוק אף אחד מה-worktrees שנבחרו.
dialogs-menu-fork = פיצול…
dialogs-menu-pin = הצמדת הכרטיסייה
dialogs-menu-unpin = ביטול ההצמדה
# Over the kinds of accounts to add.
dialogs-menu-account-add = הוספה ל-{ $server }
dialogs-menu-account-add-old = יש לעדכן את gasho-daemon כדי להשתמש בזה
# { $provider }: a kind of accounts, such as Codex.
dialogs-menu-account-default = הגדרה כברירת המחדל של { $provider }
# Checked while the account is in the Cyber Verification Program.
dialogs-menu-account-cvp = מצב CVP פעיל
dialogs-menu-account-cvp-note = הצגת "CVP" ליד שם המודל בסשנים של Opus, Sonnet ו-Mythos
# Of an API connection.
dialogs-menu-account-remove = הסרה…
dialogs-menu-account-logout = התנתקות…

## Before a button of a plugin's view does what it does

# The title and the button, for one that has no text of its own.
dialogs-plugin-button-title = אישור
dialogs-plugin-button-yes = המשך
