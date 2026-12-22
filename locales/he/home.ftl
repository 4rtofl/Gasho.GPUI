# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = בית
# The next two are put side by side: 「2 台の working server・5 セッション」.
home-server-count = { $count ->
    [one] שרת עבודה אחד
    [two] 2 שרתי עבודה
   *[other] { $count } שרתי עבודה
}
home-session-count = { $count ->
    [one] סשן אחד
    [two] 2 סשנים
   *[other] { $count } סשנים
}
home-new-session = סשן חדש
home-reset-order = איפוס הסידור
home-reset-order-tip = החזרת האריחים לסדר המקורי
home-order-not-saved = שמירת סדר האריחים נכשלה. { $error }
home-tile-move = אפשר להזיז בגרירה (וגם במקשי החיצים)

## The numbers at the top

home-busy = בעבודה
home-waiting = ממתין לך
home-idle = פנוי
home-sent = הנחיות שנשלחו
home-tokens = טוקנים
# Under the number of the sessions in a state, which: { $names } is two of them, { $count } how many more there are.
home-names-more = { $names } ועוד { $count }
home-last-day = 24 השעות האחרונות
home-last-day-both = 24 השעות האחרונות (Claude Code ו-Codex)
home-last-day-subagents = 24 השעות האחרונות (כולל תת־סוכנים)
home-day-before = בהשוואה ל-24 השעות שלפניהן
# What a point of a number's line is of: from a time to another, such as 9:05 and 11:05, and from an hour to another.
home-time-range = { "\u200F" }{ $from }–{ $to }
home-hour-range = בשעות { $from }–{ $to }

## The sessions

home-sessions = סשנים
home-sessions-none = עדיין אין סשנים שהותחלו מ-Gasho.
home-sessions-loading = ממתין לרשימה…
home-start-session = התחלת סשן
home-show-less = הצגת פחות
home-show-all = הצגת הכול ({ $count })
# The prompts that wait to be sent, in a chip.
home-queued = { $count } בתור
# { $total }: a number at a glance, such as 7.6万.
home-session-tokens = { $total } טוקנים
home-session-tokens-with = הטוקנים שהסשן הזה השתמש בהם עד כה (כולל תת־סוכנים)
home-session-tokens-without = הטוקנים שהסשן הזה השתמש בהם עד כה (לא כולל תת־סוכנים)
# What a waiting session waits for, where there is little room, and in words.
home-needs-permission = בקשת הרשאה
home-needs-answer = ממתין לתשובה
home-waits-for-answer = ממתין לתשובה שלך לשאלה
home-waits-for-plan = ממתין לאישור שלך לתוכנית
home-waits = ממתין לך

## The notifications

home-notifications = התראות
# How many, right after the word before.
home-notifications-count = { "\u200F" }{ " " }({ $count })
home-notifications-spread = הצגת הכול
home-notifications-stack = קיבוץ
home-notifications-read = סימון כנקראו
home-notifications-none = אין התראות חדשות

## The tokens

home-breakdown = פילוח הטוקנים (24 השעות האחרונות)
home-breakdown-none = לא נעשה שימוש בטוקנים ב-24 השעות האחרונות.
home-tokens-input = קלט
home-tokens-output = פלט
home-tokens-cache-write = כתיבה למטמון
home-tokens-cache-read = קריאה מהמטמון
home-tokens-cache-read-note = הקריאה מהמטמון היא השיחה עד כה, שנקראת מחדש בכל פעם.
home-heatmap = מפת חום של טוקנים
home-heatmap-loading = טוען…
home-heatmap-none = עדיין לא נעשה שימוש בטוקנים. כשסשן שהותחל מ-Gasho ישתמש בהם, הכמות של כל יום תופיע כאן.
home-heatmap-outdated = אין gasho-daemon ששולח את מספר הטוקנים לפי ימים. אחרי עדכון של gasho-daemon הם יופיעו כאן.
home-heatmap-note = הימים הם לפי שעון יפן. תת־סוכנים כלולים.
home-heatmap-note-both = הימים הם לפי שעון יפן. תת־סוכנים כלולים ב-Claude Code, אבל לא ב-Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

# What the tokens' counts, after a number.
home-heatmap-unit = טוקנים
# At the ends of the colors, from the days with the least to those with the most.
home-heatmap-less = פחות
home-heatmap-more = יותר
# The day with the most: its value comes right after.
home-heatmap-best = שיא: { $date } ·{ " " }
# { $total } is the sum of the days, and { $unit } what is counted, such as home-heatmap-unit.
home-heatmap-year = { $total } { $unit } בשנה האחרונה
home-heatmap-months = { $count ->
    [one] { $total } { $unit } בחודש האחרון
    [two] { $total } { $unit } בחודשיים האחרונים
   *[other] { $total } { $unit } ב-{ $count } החודשים האחרונים
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } בשבוע האחרון
    [two] { $total } { $unit } בשבועיים האחרונים
   *[other] { $total } { $unit } ב-{ $count } השבועות האחרונים
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] נשלח קובץ אחד
    [two] נשלחו 2 קבצים
   *[other] נשלחו { $count } קבצים
}
home-did-send-prompt = נשלחה הנחיה
# { $did }: one of the texts below. { $what }: what it was done to, such as a command.
home-did-what = { "\u200F" }{ $did }: { $what }
home-did-allow = אושר
home-did-allow-always = אושר תמיד
home-did-deny = נדחה
home-did-answer = ניתנה תשובה לשאלה
home-did-approve = התוכנית אושרה
home-did-revise = התבקשו שינויים בתוכנית
home-did-answer-permission = ניתנה תשובה לבקשת הרשאה
home-did-stop-at-question = נעצר בלי תשובה לשאלה
home-did-stop-at-plan = נעצר בלי אישור לתוכנית
home-did-screen = פעולה במסך
home-did-screen-times = { $count ->
    [one] פעולה אחת במסך
    [two] 2 פעולות במסך
   *[other] { $count } פעולות במסך
}
# { $device }: the name of the Senju used, and in the second, of the latest of several.
home-did-screen-times-on = { $count ->
    [one] פעולה אחת במסך · { $device }
    [two] 2 פעולות במסך · { $device }
   *[other] { $count } פעולות במסך · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] פעולה אחת במסך · { $device } ועוד
    [two] 2 פעולות במסך · { $device } ועוד
   *[other] { $count } פעולות במסך · { $device } ועוד
}
home-did-enable-plugin = הופעל תוסף
home-did-disable-plugin = הושבת תוסף
home-did-move-plugin = שונו שרתי העבודה של תוסף
home-did-set-plugin = שונתה הגדרה של תוסף
home-did-add-plugin = נוסף תוסף
home-did-update-plugin = עודכן תוסף
home-did-remove-plugin = הוסר תוסף
home-did-update-daemon = עודכן gasho-daemon
home-did-open-terminal = נפתח מסוף
home-did-close-terminal = נסגר מסוף
home-did-end-terminal = הסתיים מסוף
home-did-create-folder = נוצרה תיקייה
home-did-start = הותחל סשן
home-did-trust-and-start = ניתן אמון והותחל סשן
home-did-clone = שוכפל מאגר
home-did-add-repo = נוסף מאגר
home-did-remove-repo = הוסר מאגר
home-did-create-file = נוצר קובץ
home-did-save-file = נשמר קובץ
home-did-interrupt = העבודה נעצרה
home-did-stop-task = נעצרה משימת רקע
home-did-stop-tasks = נעצרו כל משימות הרקע
# Each of the next three: with the session's name after it, and where that is not known.
home-did-rename = השם שונה
home-did-rename-unnamed = שונה שם של סשן
home-did-fork = פוצל
home-did-fork-unnamed = פוצל סשן
home-did-delete = נמחק
home-did-delete-unnamed = נמחק סשן
home-did-pin = הוצמדה כרטיסייה
home-did-unpin = בוטלה הצמדת כרטיסייה
home-did-end-outside = הסתיימה שיחה מחוץ ל-Gasho
home-did-delete-worktree = נמחק worktree
home-did-delete-worktree-force = נמחק worktree (כולל השינויים)
home-operations = פעולות אחרונות
home-operations-none = אין עדיין פעולות.
# Where an operation was, under it: a plugin, and a session no longer there.
home-operation-of-plugin = תוסף
home-operation-of-ended = סשן שהסתיים

## The working servers

home-machines = שרתי עבודה
home-machines-none = אין שרתי עבודה רשומים.
# After common-connected, before gasho-daemon's version.
home-machine-sessions = { $count ->
    [one] סשן אחד
    [two] 2 סשנים
   *[other] { $count } סשנים
}
# { $facts }: what is told of a working server, ending in gasho-daemon's version.
home-machine-can-update = { $facts } (יש עדכון)
# { $when } is how long ago, such as time-minutes-ago, or - where it is not known.
home-machine-offline = לא מחובר · חיבור אחרון { $when }

## The memory

home-memory = זיכרון
# Beside a percent: from 80%, and from 90%.
home-memory-caution = זהירות
home-memory-warning = אזהרה
# In place of the percent, where gasho-daemon does not tell it.
home-memory-unsupported = לא נתמך
