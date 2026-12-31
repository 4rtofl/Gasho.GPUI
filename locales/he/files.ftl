# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The files and the terminal beside a session.

## The heading of the files, and its buttons (src/ui/files_panel.rs)

files-title = קבצים
files-new = קובץ חדש
files-new-tip = יצירת קובץ חדש בתיקייה הזאת
files-edit = עריכה
files-edit-tip = עריכת הקובץ הזה
files-edit-read-only = לא ניתן לכתוב לקובץ הזה (לקריאה בלבד)
# Discards the unsaved edits, once asked.
files-stop-editing = ביטול
files-save-tip = שמירה (Ctrl+S, { "\u2066⌘S\u2069" })

## A new file

files-new-name = שם הקובץ החדש (ייווצר בתיקייה הזאת)
files-create = יצירה
files-creating = יוצר…
files-not-created = יצירת הקובץ נכשלה.
# Under the name, while it cannot be a file’s.
files-name-missing = יש להזין שם לקובץ.
files-name-spaces = שם של קובץ לא יכול להתחיל או להסתיים ברווח.
files-name-not-allowed = לא ניתן להשתמש בשם הזה.
files-name-slash = השם לא יכול להכיל /. כדי ליצור את הקובץ בתיקייה אחרת, יש לפתוח אותה קודם.
files-name-control = שם של קובץ לא יכול להכיל מעברי שורה או תווי בקרה.
files-name-long = שם הקובץ ארוך מדי.

## The files of a folder

files-empty-folder = התיקייה הזאת ריקה.
files-truncated = { $count ->
    [one] מוצג הפריט הראשון לפי שם.
    [two] מוצגים 2 הפריטים הראשונים לפי שם.
   *[other] מוצגים { $count } הפריטים הראשונים לפי שם.
}
# { $time }: a time of day.
files-read-at = נטען בשעה { $time }
# At the right of a file’s name, why it cannot be opened.
files-outside = מחוץ לתיקייה
files-outside-tip = לא ניתן לפתוח קישורים אל מחוץ לתיקייה של הסשן.
files-broken-link = קישור שבור
files-cannot-open = לא ניתן לפתוח
# At the right of a file’s name: it is being edited.
files-unsaved = לא נשמר

## A file

# { $time }: how long ago, such as 5 minutes ago.
files-changed = עודכן { $time }
files-lines = { $count ->
    [one] שורה אחת
    [two] 2 שורות
   *[other] { $count } שורות
}
files-crlf = מעברי השורה בקובץ הזה הם CRLF. הם יישארו CRLF גם בשמירה.
files-read-only = לקריאה בלבד
files-unsaved-changes = יש שינויים שלא נשמרו
# { $time }: a time of day.
files-saved = נשמר ({ $time })
# Two buttons side by side: the file as it is to look, and as it is written.
files-view = תצוגה
files-source = טקסט
files-wrap = גלישה
files-wrap-tip = גלישת שורות ארוכות
files-too-large = הקובץ הזה גדול מדי להצגה ({ $size }). אפשר להציג טקסט עד 1 MB ותמונות עד 5 MB.
files-not-text = זה לא קובץ טקסט (הוא בינארי, או שהקידוד שלו אינו UTF-8), ולכן הוא לא מוצג.
files-empty-file = הקובץ הזה ריק.

## The encoding a file is read in (src/ui/files_panel/encoding.rs)

# In the field where the encoding a file is read in is picked, beside names such as Shift_JIS: Gasho tells it itself.
files-encoding-auto = אוטומטי
# Of a file whose text is not UTF-8.
files-view-only = לצפייה בלבד
files-view-only-tip = עריכה ושמירה אפשריות רק בקבצים שנקראים נכון כ-UTF-8
# Over "CRLF", for a file that is only looked at.
files-crlf-view-only = מעברי השורה בקובץ הזה הם CRLF.
# In place of the text, while it is read in the one picked.
files-loading = טוען…
# "The field above" is where the encoding is picked.
files-line-too-long = יש שורה ארוכה מדי, ולכן הטקסט לא מוצג. אם הקידוד שגוי, אפשר לבחור קידוד אחר בשדה שלמעלה.
files-not-text-in-encoding = לא ניתן לקרוא את הקובץ כטקסט, ולכן הוא לא מוצג. אפשר לנסות לבחור קידוד אחר בשדה שלמעלה.

## Saving a file

files-not-saved = שמירת הקובץ נכשלה.
# The connection was lost while a file was being created or saved.
files-conflict = הקובץ השתנה מאז תחילת העריכה (ייתכן ש-Claude שינה אותו). דריסת הקובץ תגרום לאיבוד השינויים האלה.
# The same, as it is said after it was not saved for that.
files-conflict-refused = הקובץ לא נשמר. הוא השתנה מאז תחילת העריכה (ייתכן ש-Claude שינה אותו). דריסת הקובץ תגרום לאיבוד השינויים האלה.
files-overwrite = דריסת הקובץ
files-discard-and-reload = ויתור על העריכה וטעינה מחדש
# Questions, which OK and Cancel answer.
files-discard-and-reload-question = לוותר על העריכה ולטעון את הקובץ במצבו הנוכחי?
files-discard-question = לוותר על השינויים שלא נשמרו ולהפסיק את העריכה?
# What Chromium asks before a page with something unsaved is left.
files-leave-title = לצאת מהאתר?
files-leave-detail = ייתכן שהשינויים שביצעת לא יישמרו.
files-leave = יציאה
# Whether it is shown as text, and whether its lines wrap.
files-view-not-kept = שמירת אופן התצוגה של הקבצים נכשלה. { $error }

## A picture

files-image-loading = טוען את התמונה…
# { $type }: such as image/heic.
files-image-format = לא ניתן להציג תמונות בפורמט הזה ({ $type }).
files-image-unreadable = קריאת הנתונים של התמונה נכשלה.
files-image-not-decoded = פענוח התמונה נכשל. { $error }
files-image-not-read = לא ניתן היה לקרוא את הקובץ כתמונה, ולכן הוא לא מוצג.
files-image-too-large = התמונה הזאת גדולה מדי להצגה ({ $size }). אפשר להציג תמונות עד 5 MB.
files-image-previous = התמונה הקודמת (→)
files-image-next = התמונה הבאה (←)
# On a percentage, such as 50%.
files-image-scale = גודל התצוגה
files-image-fit = התאמה
files-image-fit-tip = חזרה לגודל שבו רואים את כל התמונה

## The panel beside a session, which shows its files, its branches or its terminal (src/ui/dock_panel.rs)

files-back-to-session = חזרה לסשן
files-panel-width-not-kept = שמירת רוחב החלונית נכשלה. { $error }
# { $name }: a working server.
files-session-not-found = הסשן הזה לא נמצא. הוא הסתיים, או ש-gasho-daemon ב-{ $name } לא מחובר.
files-session-not-found-unnamed = הסשן הזה לא נמצא. הוא הסתיים, או ש-gasho-daemon בשרת העבודה הזה לא מחובר.

## The terminal (src/ui/terminal.rs, src/terminal.rs)

files-terminal-title = מסוף
files-terminal-end = סיום ה-shell
files-terminal-opening = פותח…
files-terminal-reopen = פתיחה מחדש
files-terminal-reconnecting = מתחבר מחדש לשרת Gasho…
files-terminal-exited = ה-shell הסתיים.
# { $code }: a number, such as 130.
files-terminal-exited-code = ה-shell הסתיים (קוד יציאה { $code }).
files-terminal-exited-error = המסוף נסגר: { $error }
files-terminal-not-opened = פתיחת המסוף נכשלה.
# Why it cannot be opened. { $plugin }: the name of a plugin.
files-terminal-hub-old = הגרסה הזאת של gasho-hub לא תומכת במסופים. יש לעדכן את gasho-hub.
files-terminal-not-permitted = לתוסף { $plugin } אין הרשאה לפתוח מסוף (permissions בקובץ gasho-plugin.json).
files-terminal-server-unknown = שרת העבודה הזה לא מוכר.
files-terminal-daemon-old = הגרסה של gasho-daemon בשרת העבודה הזה ישנה מדי ולא מאפשרת לפתוח מסוף. יש לעדכן את gasho-daemon.
files-terminal-no-session = הסשן הזה לא נמצא בשרת העבודה.
