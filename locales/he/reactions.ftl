# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = אוטומציות
# Over the automations; those they ran are under reactions-history.
reactions-automations-list = כל האוטומציות
reactions-automations-none = אין אוטומציות. כדי ליצור אוטומציה, מבקשים אותה בסשן, למשל "כשמתקבלת סקירה על PR, להריץ { "\u2066/auto-review-triage\u2069" }".
reactions-with-chrome = עם Chrome
reactions-with-chrome-tip = הסשנים שיתחילו כוללים את Claude in Chrome
reactions-draft = טיוטה (עדיין לא נקבע מה לעשות ומתי)
# { $conditions }: the conditions below, with common-comma between them.
reactions-conditions = תנאים: { $conditions }
reactions-folder-undecided = עדיין לא נקבע
# The text sent to the session it starts.
reactions-prompt = הנחיה
reactions-working-server = שרת עבודה
reactions-last-run = ריצה אחרונה
reactions-never-ran = עדיין לא

## The list of the Reactions

reactions-new = יצירת Reaction
# The groups, and the badges of the automations: 停止中 is one paused.
reactions-group-draft = טיוטות
reactions-enabled = פעיל
reactions-paused = מושהה
reactions-none-yet = אין עדיין Reactions
reactions-none-yet-how = כדי ליצור, בוחרים אימוג׳י ושם, ואז קובעים בשיחה מה לעשות ומתי.
# { $names }: working servers, with reactions-side-by-side between them.
reactions-older-daemon = הגרסה של gasho-daemon ב-{ $names } ישנה, ולכן האוטומציות שם לא מופיעות כאן. אחרי עדכון של gasho-daemon הן יופיעו כ-Reactions.

## A Reaction and its conversation

reactions-not-found = ה-Reaction הזה לא נמצא. הוא נמחק, או ששרת העבודה שלו לא מחובר.
reactions-chat-preparing = מכין את השיחה…
reactions-chat-failed = הכנת השיחה נכשלה.
reactions-offline = { $server } לא מחובר. אחרי שהחיבור יחזור, אפשר יהיה להמשיך את השיחה.
reactions-intro-draft = בשיחה הזאת קובעים מה לעשות ומתי. למשל, אפשר לכתוב "כשסקירה מבקשת שינויים ב-PR של 4rtofl/Gasho.Epic, להריץ { "\u2066/auto-review-triage\u2069" } ב-worktree שלו".
reactions-intro = בשיחה הזאת אפשר לשנות את האירוע, את התנאים ואת ההנחיה, או להשהות. התוצאה של כל ריצה מתפרסמת כאן.
reactions-pause = השהיה
reactions-resume = המשך
reactions-resume-undecided = אפשר להפעיל אחרי שנקבע מה לעשות ומתי
reactions-run-now = הרצה עכשיו
reactions-run-undecided = אפשר להריץ אחרי שנקבע מה לעשות ומתי
reactions-run-needs-pr = ה-Reaction הזה רץ ב-worktree של ענף של PR, ולכן לא ניתן להריץ אותו עכשיו בלי PR
reactions-run-needs-session = ה-Reaction הזה רץ בתיקייה של סשן שנעצר, ולכן לא ניתן להריץ אותו עכשיו בלי סשן כזה
reactions-edit = שינוי השם והאימוג׳י
# Beside 削除する and やめる, in little room.
reactions-delete-note = גם השיחה תימחק.

## Its dialog

reactions-new-note = כאן בוחרים את האימוג׳י והשם שיופיעו בסרגל הצד וברשימה. אחרי היצירה קובעים בשיחה מה לעשות ומתי.
reactions-edit-note = כאן משנים את האימוג׳י והשם שמופיעים בסרגל הצד וברשימה.
reactions-emoji = האימוג׳י של הסמל
reactions-no-emoji = ללא אימוג׳י (ראשי התיבות של השם)
reactions-create = יצירה
reactions-creating = יוצר…
reactions-name-empty = יש להזין שם.
reactions-name-long = השם יכול להכיל עד { $max } תווים.
reactions-name-taken = בשרת העבודה הזה כבר יש Reaction בשם הזה.
reactions-not-created = היצירה נכשלה.
reactions-not-run = ההרצה נכשלה.

## What starts it (src/automation.rs)

# { $repo }: such as 4rtofl/Gasho.Epic.
reactions-when-review = כשמתקבלת סקירה על PR ב-{ $repo }
reactions-when-checks = כשה-CI מסתיים על PR ב-{ $repo }
reactions-when-comment-issue = כשנוספת תגובה ל-issue ב-{ $repo }
reactions-when-comment-pr = כשנוספת תגובה ל-PR ב-{ $repo }
reactions-when-comment = כשנוספת תגובה ל-issue או ל-PR ב-{ $repo }
reactions-when-review-request = כשמתבקשת סקירה על PR ב-{ $repo }
# { $time }: such as 09:00. { $days }: of time-weekdays, with reactions-side-by-side between them.
reactions-when-days = בכל יום { $days } בשעה { $time }
reactions-when-every-day = בכל יום בשעה { $time }
# Of the sessions in a folder.
reactions-when-stopped-question = כשסשן נעצר כדי לשאול שאלה
reactions-when-stopped-ended = כשסשן מסיים סבב
reactions-when-stopped-either = כשסשן נעצר כדי לשאול שאלה או מסיים סבב
# How it stops is one this app does not know.
reactions-when-stopped = כשסשן נעצר
reactions-when-unknown = טריגר שהגרסה הזאת של Gasho לא יכולה לקרוא
# Between days of the week, or working servers: { $before } is one or more of them, and { $next } the next.
reactions-side-by-side = { "\u200F" }{ $before }, { $next }
reactions-worktree-of-pr = ה-worktree של הענף של ה-PR
reactions-folder-of-stopped = התיקייה של הסשן שנעצר

## The conditions on it, listed after reactions-conditions

# { $author }, { $reviewer }: logins on GitHub.
reactions-if-reviewed-by = סקירה מאת { $author }
reactions-if-approved = הסקירה מאשרת
reactions-if-changes-requested = הסקירה מבקשת שינויים
reactions-if-commented = הסקירה היא תגובה בלבד
# A verdict this app has no words for, as GitHub names it.
reactions-if-verdict = תוצאת הסקירה היא { $state }
reactions-if-body = הטקסט מכיל "{ $body }"
reactions-if-success = הבדיקות עברו
reactions-if-failure = הבדיקות נכשלו
reactions-if-result = התוצאה היא { $state }
reactions-if-comment-by = תגובה מאת { $author }
# Also in an event, with the next two: of whom the review was requested, and whose PR it is.
reactions-requested-of = בקשה אל { $reviewer }
reactions-requested-of-me = בקשה אליך
reactions-pr-of = ה-PR מאת { $author }
# { $folder }: its path.
reactions-if-session-in = סשן בתוך { $folder }
# Of the question the session asks, or of its last reply.
reactions-if-question = השאלה מכילה "{ $body }"
reactions-if-last-reply = התשובה האחרונה מכילה "{ $body }"
reactions-if-question-or-reply = השאלה או התשובה האחרונה מכילה "{ $body }"

## The event that ran it

reactions-event-review = סקירה
reactions-event-checks = ה-CI הסתיים
reactions-event-comment = תגובה
reactions-event-review-request = בקשת סקירה
reactions-event-question = שאלה מסשן
reactions-event-turn-ended = הסבב הסתיים
reactions-event-stopped = הסשן נעצר
reactions-event-schedule = תזמון: { $time }
# By ▷.
reactions-event-manual = הרצה ידנית
# { $kind }: one of the first four above. { $what }: the number and title of what it was on, such as #12 Fix it.
reactions-event = { "\u200F" }{ $kind }: { $what }
# { $detail }: who, and the verdict or the result, with common-dot between them.
reactions-event-detail = { "\u200F" }{ $event } ({ $detail })
reactions-verdict-approved = אושר
reactions-verdict-changes-requested = התבקשו שינויים
reactions-verdict-commented = תגובה
reactions-result-success = הצלחה
reactions-result-failure = כישלון

## What came of a run

reactions-skipped-no-worktree = דולג כי אין worktree
reactions-skipped-daily-limit = דולג כי הסתיימה המכסה היומית
reactions-not-started = ההתחלה נכשלה
reactions-running = רץ
reactions-no-reply = אין טקסט בתשובה
reactions-open-session = פתיחת הסשן
reactions-session-ended = הסשן הסתיים

## The records of the runs

reactions-history = היסטוריה
reactions-history-note = מה עשו ה-Reactions בכל ריצה
reactions-filter-automations = סינון אוטומציות לפי שם או אירוע
reactions-filter = סינון Reactions לפי שם או אירוע
reactions-runs = { $count ->
    [one] ריצה אחת
    [two] 2 ריצות
   *[other] { $count } ריצות
}
reactions-no-runs = אין עדיין ריצות.
reactions-runs-shown = מוצגות { $shown } מתוך { $total }
reactions-runs-more = הצגת עוד { $count }
# The headings of the columns; the name is under 自動処理, or Reaction as it is.
reactions-column-time = זמן
reactions-column-automation = אוטומציה
reactions-column-event = אירוע
reactions-column-result = תוצאה
reactions-sort-none = מיון: סדר ברירת המחדל
reactions-sort-time = מיון: זמן
reactions-sort-automation = מיון: אוטומציה
reactions-sort-reaction = מיון: Reaction
reactions-name-deleted = { $name } (נמחק)
reactions-history-not-loaded = טעינת ההיסטוריה נכשלה.
# { $server }: the working server whose records could not be read, and { $why } such as the text above.
reactions-history-failed = { "\u200F" }{ $server }: { $why }

## A post in its conversation

# Before the event, on its line.
reactions-post-event = אירוע:{ " " }
reactions-post-skipped = דולג
reactions-post-done = הסתיים
reactions-post-working = בעבודה…
reactions-post-no-reply = אין טקסט בתשובה.
