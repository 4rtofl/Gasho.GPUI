# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = ברירת מחדל ({ $model })
composer-model-default-note = מודל ברירת המחדל (המומלץ) של Claude Code
composer-model-opus-note = לעבודה מורכבת ולמשימות יומיומיות
composer-model-fable-note = לבעיות הקשות ביותר
composer-model-sonnet-note = יעיל למשימות פשוטות
composer-model-haiku-note = התשובות המהירות ביותר לשאלות קצרות
composer-model-now = המודל הנוכחי
composer-model-api-note = המודל של חיבור ה-API (לא ניתן להחלפה)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = מודלים אחרים
composer-switches-on-send = יוחלף בשליחה
composer-switches-on-send-simplify = יוחלף בשליחה (פישוט התשובות: פועל)
# { $names }: the model and the effort level picked, or one of them.
composer-switches-on-send-to = יוחלף ל-{ $names } בשליחה
composer-effort-low = המהירות קודמת
composer-effort-medium = רגיל
composer-effort-high = חשיבה מעמיקה
composer-effort-xhigh = חשיבה מעמיקה עוד יותר
composer-effort-max = החשיבה המעמיקה ביותר
composer-effort-and-ultracode = { "\u200F" }Effort ו-Ultracode
composer-tools-heading = כלים
composer-tools-both = { "\u200F" }Ultracode ו-Fast
composer-tools-simplify = פישוט התשובות
composer-tools-simplify-on = פישוט התשובות (פועל)
composer-tools-goal = יעד
composer-tools-goal-about = ההודעה הבאה תהיה היעד

## The message box

composer-placeholder = כתיבת הנחיה לסוכן…
composer-chat-placeholder = כתיבת הודעה…
# In place of the text field, in a session that Gasho did not start.
composer-read-only = לא ניתן לכתוב לסשן הזה מ-Gasho
# A badge: what is written is a shell command.
composer-shell = פקודת shell
composer-shell-tip = קלט שמתחיל ב-"!" מופעל ישירות כפקודת shell, במצב shell של Claude Code
# The send button, under the pointer.
composer-send = שליחה
composer-send-run = הרצה
composer-send-schedule = תזמון
composer-send-stop = עצירה (Esc)
composer-session-starting = ממתין להתחלת הסשן…
composer-session-ended = הסשן הזה הסתיים

## The line under the message box

# { $keys }: the keys that do it, drawn as keys.
composer-hint-send = { $keys } לשליחה
composer-hint-run = { $keys } להרצת פקודת ה-shell
composer-hint-break = { $keys } לשורה חדשה
composer-hint-not-started-here = הסשן הזה לא הותחל מ-Gasho, ולכן לא ניתן לשלוח לו
composer-too-long = ההודעה ארוכה מדי. אפשר לכתוב עד 20,000 תווים.
composer-waiting-to-send = { $count ->
    [one] הודעה אחת ממתינה לשליחה. היא תישלח כשהעבודה תסתיים.
    [two] 2 הודעות ממתינות לשליחה. הן יישלחו לפי הסדר כשהעבודה תסתיים.
   *[other] { $count } הודעות ממתינות לשליחה. הן יישלחו לפי הסדר כשהעבודה תסתיים.
}
composer-waiting-elsewhere = לא ניתן לענות על הבקשה הזאת מ-Gasho. יש לענות במסוף או באפליקציה הרשמית.
composer-unsent = החיבור נותק, וייתכן שההנחיה האחרונה לא הגיעה.
# After it, the button that does so.
composer-unsent-put-back = החזרה לתיבת ההודעה
composer-unsent-put-back-of = החזרה לתיבת ההודעה (עוד { $count })
# After /model, /effort, /ultracode or /fast, where there is none to switch.
composer-session-no-model = לא ניתן להחליף מודל בסשן הזה.
composer-session-no-effort = לא ניתן לשנות את ה-Effort בסשן הזה.
composer-session-no-ultracode = לא ניתן להשתמש ב-Ultracode בסשן הזה.
composer-session-no-fast = לא ניתן להשתמש ב-Fast בסשן הזה.
composer-model-no-model = לא ניתן לעבור מהמודל הנוכחי למודל אחר.
composer-model-no-effort = לא ניתן לשנות את ה-Effort במודל הנוכחי.
composer-model-no-ultracode = לא ניתן להשתמש ב-Ultracode במודל הנוכחי.
composer-model-no-fast = לא ניתן להשתמש ב-Fast במודל הנוכחי.

## Attachments (src/attachment.rs)

composer-attach = צירוף קבצים
# The ＋ button, under the pointer.
composer-plus-tip = צירוף קבצים ועוד
composer-drop = לשחרר כאן כדי לצרף
composer-attach-not-to-shell = לא ניתן לצרף קבצים לפקודת shell
composer-attach-shell = לא ניתן לצרף קבצים לפקודת shell.
composer-attach-shell-remove = לא ניתן לצרף קבצים לפקודת shell. יש להסיר את הקבצים המצורפים.
composer-attach-too-many = { $count ->
    [one] אפשר לצרף רק קובץ אחד
    [two] אפשר לצרף עד 2 קבצים
   *[other] אפשר לצרף עד { $count } קבצים
}
# { $size }: in MB, as below.
composer-attach-too-large = { $name } גדול מ-{ $size } MB
composer-attach-too-large-together = הגודל הכולל של הקבצים המצורפים מוגבל ל-{ $size } MB
composer-attach-too-large-to-send = הגודל הכולל של הקבצים המצורפים מוגבל ל-{ $size } MB.
composer-attach-unreadable = קריאת { $name } נכשלה: { $error }
composer-attach-folder = לא ניתן לצרף את { $name }, כי זו תיקייה
composer-attach-not-a-file = לא ניתן לצרף את { $name }, כי זה לא קובץ רגיל
# { $first }: one of the texts above. { $count }: how many more of them there are.
composer-attach-problems = { $first } (ועוד { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] הנחיה אחת נשלחה
    [two] 2 הנחיות נשלחו
   *[other] { $count } הנחיות נשלחו
}
composer-waiting-cancel = ביטול
composer-waiting-sending = שולח…
composer-waiting-until-done = תישלח כשהעבודה תסתיים
# { $turn }: the number of the turn it will begin.
composer-waiting-until-done-turn = תישלח כשהעבודה תסתיים · תפתח את סבב { $turn }
composer-waiting-for-step = תגיע אחרי השלב הנוכחי · לא ניתן לבטל
composer-waiting-until-step = תגיע אחרי שהשלב הנוכחי יסתיים
composer-waiting-for-answer = תגיע אחרי המענה לבקשה
composer-waiting-to-join = תצטרף לעבודה על ההנחיה הקודמת

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

# An item of the ＋ menu.
composer-schedule = תזמון הודעה
# { $date }: a month and a day (time-month-day). This is the { $time } of the texts below.
composer-schedule-at = { $date } בשעה { "\u2066" }{ $hour }:{ $minute }{ "\u2069" }
# A message kept: { $left } is how long until it goes, one of the texts after it.
composer-schedule-sending = תישלח ב-{ $time } ({ $left })
composer-schedule-soon = בעוד רגע
composer-schedule-in-minutes = בעוד { $count } דק׳
composer-schedule-in-hours = בעוד { $count } שע׳
composer-schedule-in-hours-minutes = בעוד { $hours } שע׳ { $minutes } דק׳
composer-schedule-in-days = { $count ->
    [one] בעוד יום
    [two] בעוד יומיים
   *[other] בעוד { $count } ימים
}
composer-schedule-in-days-hours = { $days ->
    [one] בעוד יום ו-{ $hours } שע׳
    [two] בעוד יומיים ו-{ $hours } שע׳
   *[other] בעוד { $days } ימים ו-{ $hours } שע׳
}
composer-schedule-sends-note = { $sending }, גם אם Gasho יהיה סגור.
composer-schedule-failed = שליחת ההודעה שתוזמנה ל-{ $time } נכשלה
composer-schedule-change = שינוי
composer-schedule-cancel = ביטול
# Takes away a message that failed.
composer-schedule-dismiss = הסרה
# The message being written is to be sent at once again.
composer-schedule-no-files = לא ניתן לתזמן הודעה עם קבצים מצורפים. יש להסיר אותם, או לוותר על התזמון.
composer-schedule-no-goal = לא ניתן לתזמן יעד. יש לכבות את היעד, או לוותר על התזמון.
composer-schedule-past = מועד השליחה כבר עבר. יש לבחור מועד אחר.
composer-schedule-not-kept = התזמון נכשל.
composer-schedule-not-canceled = הביטול נכשל.
# The dialog that picks the time.
composer-schedule-heading = תזמון הודעה
composer-schedule-edit-heading = שינוי מועד השליחה
composer-schedule-time = שעה
composer-schedule-pick-later = לא ניתן לבחור מועד שכבר עבר.
composer-schedule-confirm = אישור
composer-schedule-not-changed = שינוי המועד נכשל.

## The cards of what the agent asks, over the message box or in its place

# { $heading }: one of the headings below, with the number of the turn that asks before it.
composer-heading-of-turn = סבב { $turn } · { $heading }
composer-next-if-stopped = אם עוצרים בלי לענות, ההנחיה הראשונה ששלחת תהיה הבאה בתור
composer-next-if-denied = אם דוחים, ההנחיה הראשונה ששלחת תהיה הבאה בתור
# Shows the message box in the card’s place.

## A permission request

composer-permission-heading = בקשת הרשאה
# Unfolds what the tool is given.
composer-permission-input = קלט
composer-permission-allow = אישור
# { $what }: what is allowed from now on, such as Bash(npm test:*).
composer-permission-always = אישור קבוע ({ $what })
composer-permission-always-tip = מעכשיו זה יאושר בלי לשאול: { $what }
composer-permission-deny = דחייה
composer-permission-deny-claude = { "\u200F" }Claude יפסיק לעבוד וימתין להנחיה הבאה שלך
composer-permission-deny-agent = { $agent } יקבל הודעה שהבקשה נדחתה ויגיב בהתאם
composer-permission-old-daemon = לא ניתן לענות מ-Gasho, כי הגרסה של gasho-daemon בשרת העבודה הזה ישנה מדי. יש לענות במסוף או באפליקציה הרשמית.

## A question

composer-question-from = שאלה מ-{ $agent }
composer-question-many = אפשר לבחור יותר מתשובה אחת
composer-question-as-message = לא ניתן לענות על השאלה הזאת ישירות מ-Gasho. אחרי המענה, השאלה שבמסוף תיסגר, והתשובה תישלח ל-Claude בתור ההודעה הבאה.
composer-question-answered = נענו { $answered } מתוך { $total }
composer-question-sent = נשלח
composer-question-answer = מענה
composer-question-answer-all = יש לענות על כל השאלות
composer-question-stop = עצירה ללא מענה
composer-question-stop-claude = עוצר את Claude בלי לענות. Claude ימתין להנחיה הבאה שלך.
composer-question-stop-agent = חוזר ל-{ $agent } בלי תשובה
# The bubble under a session’s tab when the session asks.
composer-question-bubble = ✋ שאלה

## A question to answer in the terminal

composer-terminal-badge = מענה במסוף
composer-terminal-expired = הזמן למענה על השאלה תם, ולכן כבר לא ניתן לענות עליה מ-Gasho. יש לענות במסוף.
composer-terminal-undelivered = השאלה הזאת לא הגיעה ל-Gasho, ולכן לא ניתן לענות עליה מכאן. יש לענות במסוף.
composer-terminal-unanswerable = כבר לא ניתן לענות על השאלה הזאת מ-Gasho. יש לענות במסוף.
# Over the command.
composer-terminal-attach = כדי לפתוח את המסוף של הסשן הזה, יש להריץ את הפקודה הזאת בשרת העבודה ({ "\u2066Ctrl+]\u2069" } ליציאה).
composer-terminal-list = כדי לראות את רשימת המסופים של הסשנים, יש להריץ את הפקודה הזאת בשרת העבודה.
# { $command }: composer-terminal-pick-command, in the monospaced font.
composer-terminal-pick = יש למצוא ברשימה את השם שמתאים לתיקייה של הסשן הזה ({ $folder }), ולפתוח אותו עם { $command } ({ "\u2066Ctrl+]\u2069" } ליציאה).
composer-terminal-pick-command = { "\u2066" }gasho-daemon attach <שם>{ "\u2069" }
composer-open-official-app = פתיחה באפליקציה הרשמית

## A plan to approve

composer-plan-heading = אישור תוכנית
composer-plan-question = { $agent } הכין תוכנית. להמשיך לפיה?
composer-plan-auto = כן, במצב auto
composer-plan-edits = כן, עם אישור לכל עריכה
composer-plan-edits-tip = בקשת הרשאה תופיע בכל עריכה של קובץ
composer-plan-revise = בקשת שינויים
composer-plan-send = שליחה
composer-plan-stop = עצירה
composer-plan-stop-tip = עוצר את Claude בלי לאשר את התוכנית. Claude ימתין להנחיה הבאה שלך.

## The work running in the background

composer-background-heading = פועל ברקע
composer-background-show = הצגת מה שפועל ברקע
composer-background-hide = הסתרת מה שפועל ברקע
composer-background-stop = עצירה
composer-background-stop-tip = עוצר ברשימת המשימות של Claude Code. Claude יקבל הודעה על העצירה.
composer-background-stop-all = עצירת הכול
composer-background-stop-all-tip = עוצר את כל מה שפועל ברקע
composer-background-stopping = עוצר…

## A paused session coming back

composer-resuming = הסשן של { $agent } חוזר לפעולה.
composer-not-resumed = המשך הסשן נכשל: { $error }
composer-resume-again = ניסיון נוסף
