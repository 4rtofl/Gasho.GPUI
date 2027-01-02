# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

# The titles say what the Gasho server says in Japanese. { $session }: a session's name.
app-notification-done = { $session }: העבודה הסתיימה
app-notification-error = { $session }: נעצר עקב שגיאה
app-notification-question = { $session }: יש שאלה אליך
app-notification-plan = { $session }: התוכנית ממתינה לאישור שלך
app-notification-permission = { $session }: בקשת הרשאה ממתינה לך
app-notification-idle = { $session }: מוכן לקלט
# What a desktop notification says under the session’s name.
app-notice-done = העבודה הסתיימה
app-notice-permission = ממתין לך
app-notice-idle = מוכן לקלט
app-notice-error = נעצר עקב שגיאה
app-notification-open = פתיחה

## Before the connection (src/ui/auth.rs)

app-connecting = מתחבר לשרת Gasho…
app-connect-failed = החיבור לשרת Gasho נכשל
app-connect-failed-note = החיבור מנוסה שוב באופן אוטומטי. אחרי שינוי ה-URL, יש ללחוץ על "חיבור מחדש".
app-server-url = { "\u200F" }URL של השרת
app-reconnect = חיבור מחדש
app-register-again = רישום מחדש
app-register-title = רישום המכשיר הזה
app-register-note = כדי להשתמש ב-Gasho, יש לרשום את המכשיר הזה בעזרת קוד רישום.
app-registration-code = קוד רישום
app-device-name = שם המכשיר הזה
app-code-how = אפשר לקבל קוד רישום באחת מהדרכים האלה. הקוד תקף ל-10 דקות ולשימוש חד־פעמי.
# { $command }: gasho-hub pair.
app-code-by-command = הרצת { $command } בשרת Gasho
app-code-by-device = פתיחת המסך "מכשירים" של Gasho במכשיר רשום
app-connects-to = שרת: { $url }
# Opens the field of the server's URL.
app-change-server = שינוי

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = הגרסה של שרת Gasho (gasho-hub) ישנה מהגרסה של האפליקציה הזאת, ולכן חלק מהדברים לא יפעלו כראוי. יש לעדכן את שרת Gasho במסך "מכשירים".
app-outdated = הגרסה של אפליקציית GPUI (gasho-gpui) ישנה מהגרסה של שרת Gasho, ולכן חלק מהדברים לא יפעלו כראוי. יש לעדכן את אפליקציית GPUI.
app-open-devices = פתיחת מסך המכשירים
app-open-releases = פתיחת דף הגרסאות של אפליקציית GPUI
# Over the page too: a list the Gasho server sent could not be read. An earlier one stays in the first, and nothing in
# the second.
app-list-unread-newer = קריאת הרשימה החדשה משרת Gasho (gasho-hub) נכשלה. מוצגת הרשימה הקודמת, ולכן חלק מהמידע בה לא עדכני.
app-list-unread-first = קריאת הרשימה משרת Gasho (gasho-hub) נכשלה, ולכן לא ניתן להציג את שרתי העבודה ואת הסשנים.
# { $told }: one of the two above.
app-list-unread-update = { $told } יש לעדכן את אפליקציית GPUI ואת שרת Gasho לגרסה האחרונה.
# In place of the list.
app-list-unread = קריאת הרשימה נכשלה.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

# Where the app can't replace itself: as it was installed by a package manager, for one.
app-update-by-hand = גרסה { $version } זמינה. יש לעדכן באותה דרך שבה האפליקציה הותקנה.
app-update-by-package = גרסה { $version } זמינה. אפשר לעדכן את האפליקציה בפקודה הזאת.
app-update-move-app = גרסה { $version } זמינה. כדי לעדכן מכאן, יש להעביר את { "\u2066" }{ $app }.app{ "\u2069" } לתיקיית היישומים ולפתוח אותו מחדש.
app-update-downloading = מוריד את גרסה { $version } ({ "\u2066" }{ $percent }%{ "\u2069" })
app-update-checking = בודק את גרסה { $version }…
# Drawn with the button app-update-leave.
app-update-ready = גרסה { $version } מוכנה. בפתיחה מחדש יימחק טקסט שעדיין לא נשלח.
app-update-ready-unsaved = גרסה { $version } מוכנה. בפתיחה מחדש יימחקו טקסט שעדיין לא נשלח ושינויים בקבצים שלא נשמרו.
app-update-leave = פתיחה מחדש
app-update-leaving = פותח מחדש בגרסה { $version }…
# { $why }: one of the errors of the app's own updates, below. Drawn with the button app-update-again.
app-update-failed = העדכון לגרסה { $version } נכשל. { $why }.
app-update-again = ניסיון נוסף
app-update-open-release = פתיחת דף הגרסה
# Once the app is open again. { $version }: the one that did not go through. { $this }: the one that is open.
app-update-did-not-start = גרסה { $version } לא נפתחה, ולכן הוחזרה גרסה { $this }.
app-update-not-put = ההחלפה לגרסה { $version } נכשלה, ולכן האפליקציה נפתחה מחדש בגרסה { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

# Goes back to the home.
app-home = בית
app-worktree-not-listed = ה-worktree הזה לא מופיע בסרגל הצד.
app-worktree-empty = אין סשנים ב-worktree הזה. אפשר להתחיל סשן חדש בלחצן + שמשמאל לכרטיסיות, או לפתוח מחדש שיחה קודמת מתוך ההיסטוריה שמימין.
app-worktree-empty-without-tabs = אין סשנים ב-worktree הזה. אפשר להתחיל סשן חדש, או לפתוח מחדש שיחה קודמת מתוך ההיסטוריה שמימין בשורה שלמעלה.
app-worktree-of-registered = זה worktree של מאגר שהוספת, ולכן הוא מופיע בסרגל הצד כל עוד הוא ברשימה של Git.
app-worktree-of-registered-named = זה worktree של מאגר שהוספת ({ $repo }), ולכן הוא מופיע בסרגל הצד כל עוד הוא ברשימה של Git.
app-worktree-forget = הסרה מסרגל הצד
app-session-starting = הסשן מתחיל. הוא יופיע בעוד רגע.
app-session-not-gasho = הסשן הזה לא מוצג, כי הוא לא הותחל מ-Gasho.
app-session-missing = הסשן הזה לא נמצא. ייתכן שהוא הסתיים, או ש-gasho-daemon בשרת העבודה הזה לא מחובר.
# { $server }: a working server's name.
app-session-missing-on = הסשן הזה לא נמצא. ייתכן שהוא הסתיים, או ש-gasho-daemon ב-{ $server } לא מחובר.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = חיפוש worktrees, סשנים ופעולות
app-palette-none = לא נמצאו תוצאות עבור "{ $query }"
# What the keys beside each do: ↑↓, Enter and Ctrl+K.
app-palette-move = מעבר
app-palette-run = ביצוע
app-palette-toggle = פתיחה או סגירה
# The headings of its rows. No two of them may be the same.
app-palette-actions = פעולות
app-palette-pages = דפים
app-palette-worktrees = worktrees
app-palette-sessions = סשנים
app-palette-open-sidebar = פתיחת סרגל הצד
app-palette-fold-sidebar = כיווץ סרגל הצד
app-palette-next = מעבר ל-worktree הבא
app-palette-no-next = זה ה-worktree האחרון בסרגל הצד.
app-palette-previous = מעבר ל-worktree הקודם
app-palette-no-previous = זה ה-worktree הראשון בסרגל הצד.
# In place of the worktrees', while the sidebar lists the sessions under a plugin's categories.
app-palette-next-session = מעבר לסשן הבא
app-palette-no-next-session = זה הסשן האחרון בסרגל הצד.
app-palette-previous-session = מעבר לסשן הקודם
app-palette-no-previous-session = זה הסשן הראשון בסרגל הצד.
app-palette-delete-session = מחיקת הסשן הפתוח…
app-palette-no-session = זמין כשיש סשן פתוח.
app-palette-new-session = סשן חדש…
app-palette-repos = הוספה והסרה של מאגרים…
app-palette-clone = שכפול מאגר…
app-palette-settings = הגדרות
app-palette-accounts = חשבונות
# Beside a worktree given a name: what the name stands in for.
app-palette-branch = ענף { $branch }
app-palette-folder = תיקייה { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = שם הכותרת החדשה
app-heading-name = שם הכותרת
app-filter-conversations = סינון לפי הנחיה או שורה ראשונה
app-search-settings = חיפוש בהגדרות
# The code to log in to an account with.
app-login-code = קוד
# The name of an API connection.
app-api-name = לדוגמה: שרת ההסקה של החברה
app-reaction-name = לדוגמה: epic-review
app-folder-name = לדוגמה: my-workspace
app-clone-repo = { "\u200F" }owner/name או URL של GitHub
app-clone-folder = אם ריק, שם המאגר
app-other-answer = אחר (תשובה במילים שלך)
app-plan-feedback = יש לכתוב מה לשנות, ו-Claude יתכנן מחדש
# { $agent }: an agent's name.
app-screen-feedback = אפשר לכתוב ל-{ $agent } למה, או מה לעשות במקום זה (לא חובה)

## Starting a session (src/launch.rs, src/ui/mod.rs)

# { $server }: a working server's name.
app-agent-needs-model = כדי להשתמש בו, יש להגדיר מודל ומפתח API בתיקייה { "\u2066~/.qwen/\u2069" } ב-{ $server }.
app-agent-needs-login = כדי להשתמש בו, יש להריץ { $command } ב-{ $server }.
app-agent-not-checked = לא ניתן לבדוק את המצב של { $agent } ב-{ $server }.
# { $action }: what the + does, such as 「この worktree で新しいセッションを起動」.
app-launch-tip = { $action }: { $agent } (לבחירת סוכן: לחיצה ימנית או לחיצה ארוכה)
app-folder-missing = יש להזין תיקייה.
app-launched = הסשן התחיל
app-launched-warning = הסשן התחיל ({ $warning })
app-not-launched = התחלת הסשן נכשלה.
# { $worktree }: its name. { $why }: a sentence.
app-not-launched-in = סשן חדש ב-"{ $worktree }": { $why }
# After what failed: 「起動できませんでした: 理由は不明です」.
app-unknown-reason = סיבה לא ידועה
# Where cloning says that the folder could not be registered: in Gasho Canary, and in Gasho.
app-register-folder-in-panel = אפשר להוסיף את התיקייה הזאת דרך "הוספת מאגר" בסרגל הצד.
app-register-folder-in-menu = אפשר להוסיף את התיקייה הזאת דרך "הוספה והסרה של מאגרים…" בתפריט הסינון.

## The open session (src/ui/mod.rs)

app-send-failed = השליחה נכשלה
app-not-sent = השליחה נכשלה.
app-task-not-stopped = העצירה נכשלה.
app-not-answered = שליחת התשובה נכשלה.
app-cancel-failed = הביטול נכשל.
app-background-not-kept = לא ניתן היה לשמור אם רשימת הרקע פתוחה או סגורה. { $error }
app-skills-outdated = הגרסה של gasho-daemon בשרת העבודה הזה ישנה מדי ולא יכולה להציע מיומנויות. יש לעדכן את gasho-daemon.
app-skills-failed = טעינת המיומנויות נכשלה: { $error }
# { $error } of the text above, where the reason is not known.
app-skills-not-loaded = סיבה לא ידועה
app-skills-loading = טוען מיומנויות…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = לא ניתן לצרף קבצים בסשן הזה.
app-attach-remove = לא ניתן לצרף קבצים בסשן הזה. יש להסיר את הקבצים המצורפים.
# In the OS's window where files are picked.
app-attach-pick = בחירת קבצים לצירוף
app-attach-pick-failed = פתיחת החלון לבחירת קבצים נכשלה: { $error }
app-save-where-failed = פתיחת חלון השמירה נכשלה: { $error }
app-file-saved = נשמר: { $path }
app-file-not-saved = השמירה נכשלה: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = טעינת השיחות הקודמות נכשלה.
app-history-not-reopened = הפתיחה מחדש של השיחה נכשלה.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = ההתנתקות נכשלה: { $error }
# { $worktree }: its name. { $reason } may be app-unknown-reason.
app-worktree-not-moved = ההעברה של { $worktrees } נכשלה ({ $reason }).
# The { $worktrees } above: the first of them, and one after others.
app-worktree-not-moved-first = { "\u200F" }"{ $worktree }"
app-worktree-not-moved-next = { "\u200F" }{ $worktrees }, "{ $worktree }"
app-sidebar-not-kept = שמירת המצב של סרגל הצד נכשלה. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = זמין
app-agent-logged-out = נדרשת התחברות
app-agent-unknown = לא ניתן היה לבדוק את המצב
app-agy-missing = { "\u200F" }agy לא נמצא (יש להוסיף אותו ל-PATH, או להגדיר את הנתיב שלו ב-GASHO_AGY_BIN)
app-agy-hub-outdated = כדי להשתמש בו, יש לעדכן את שרת Gasho לגרסה { $version } ומעלה

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = פתוח
app-ref-draft = טיוטה
app-ref-done = הסתיים
app-ref-not-planned = לא מתוכנן
app-ref-merged = מוזג
app-ref-closed = נסגר
# After the name of who opened it, in bold. { $date }: such as Dec 20, 17:22.
app-ref-issue-opened = · נפתח ב-{ $date }
app-ref-pr-opened = · נפתח ב-{ $date }
app-ref-pr-merged = · נסגר ב-{ $date }
app-ref-files = { $count ->
    [one] קובץ אחד
    [two] 2 קבצים
   *[other] { $count } קבצים
}
app-ref-no-changes = אין שינויים
app-ref-sub-issues = sub-issues: { "\u2066" }{ $done }/{ $total }{ "\u2069" }
app-ref-no-sub-issues = אין sub-issues
app-ref-comments = { $count ->
    [one] תגובה אחת
    [two] 2 תגובות
   *[other] { $count } תגובות
}
app-ref-closed-on = נסגר ב-{ $date }
app-ref-missing = { "\u2066#" }{ $number }{ "\u2069" } לא נמצא
app-ref-failed = הטעינה מ-GitHub נכשלה
app-ref-gh-logged-out = ב-gh שבמחשב הזה נדרשת התחברות. כדי לראות את הפרטים, יש להריץ gh auth login במסוף.
app-ref-rate-limit = מגבלת ה-API נוצלה. אפשר לנסות שוב בעוד זמן מה.
app-ref-gh-missing = { "\u200F" }gh לא מותקן במחשב הזה.

## Small parts

# An edge dragged to change a width (src/ui/resize_edge.rs).
app-resize-tip = גרירה לשינוי הרוחב (לחיצה כפולה לאיפוס)
app-undo = ביטול הפעולה
# What a screen reader says of the badge on the app's icon (src/app_badge.rs).
app-badge = { $count ->
    [one] סשן אחד ממתין לך
    [two] 2 סשנים ממתינים לך
   *[other] { $count } סשנים ממתינים לך
}
# What the desktop says of the app (src/app_icon.rs). { $name }: Gasho or Gasho Canary.
app-desktop-comment = אפליקציית שולחן העבודה של { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = לא ניתן לקבוע את המיקום של קובץ ההגדרות (יש להגדיר את { $variable })
app-config-failed = לא ניתן לקרוא את קובץ ההגדרות או לכתוב בו: { $error }
# { $why }: why, as a sentence.
app-settings-not-kept = שמירת ההגדרות נכשלה. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = המכשיר הזה לא רשום.
app-hub-shuts-out = שרת Gasho לא מאפשר חיבורים מהרשת של המכשיר הזה. יש לבדוק את הגדרות השרת (GASHO_ALLOW_NETS) או להשתמש בכתובת URL שמתחילה ב-{ "\u2066https://\u2069" }.
app-hub-too-old = הגרסה של gasho-hub ישנה מדי. הפרוטוקול שלו הוא { $protocol }, והאפליקציה הזאת תומכת בפרוטוקולים { $from } עד { $to }.
app-hub-too-new = הגרסה הזאת של אפליקציית GPUI ישנה מדי. הפרוטוקול של gasho-hub הוא { $protocol }, והאפליקציה הזאת תומכת בפרוטוקולים { $from } עד { $to }.
app-hub-url = ה-URL חייב להתחיל ב-{ "\u2066http://\u2069" } או ב-{ "\u2066https://\u2069" }: { $url }
# { $why } and { $then } are other errors of this list.
app-hub-not-there = { $url } לא עונה כמו שרת Gasho ({ $why }). { $then }
# { $url }: the address given, which said that gasho-hub is at { $hub }.
app-hub-not-where-told = { $hub }, הכתובת שהתקבלה מ-{ $url }, לא עונה כמו שרת Gasho ({ $why })
app-hub-unreachable = החיבור לשרת Gasho נכשל.
# { $what }: a path, such as /api/health, or gasho-hub. { $status }: such as 502.
app-hub-status = { $path } החזיר { $status }
app-hub-status-alone = שרת Gasho החזיר { $status }
app-hub-status-why = שרת Gasho החזיר { $status }: { $why }
app-hub-odd-answer = התשובה של { $path } היא לא במבנה של שרת Gasho
app-hub-not-ok = { $path } החזיר ok: false
app-hub-not-json = התשובה של { $path } היא לא JSON עם { "\u2066{\"hub\"}\u2069" }
app-hub-not-url = הערך של hub ב-{ $path } הוא לא URL: { $value }
# { $path }: such as /.well-known/gasho.json, by which the server at the saved URL says where it is now.
app-hub-redirect-not-followed = האפליקציה לא עוברת באופן אוטומטי לכתובת ש-{ $path } מפנה אליה. אם השרת הועבר, יש לרשום את המכשיר מחדש עם ה-URL החדש.
app-hub-not-followed = האפליקציה לא עוברת באופן אוטומטי ל-{ $hub }, הכתובת שהתקבלה מ-{ $path }. אם השרת הועבר, יש לרשום את המכשיר מחדש עם ה-URL החדש.
app-hub-no-cookie = בתשובה של שרת Gasho אין Cookie בשם gasho_device
# Why this device could not be registered.
app-hub-refused-too-often = יותר מדי ניסיונות. יש להמתין כמה דקות ואז להזין את הקוד שוב.
app-hub-refused-code = הקוד שגוי, כבר נוצל או שפג תוקפו.
app-hub-refused = שגיאה ({ $status }): { $why }
app-hub-answer-unread = לא ניתן לקרוא את התשובה: { $error }
app-hub-file-unread = קריאת הקובץ נכשלה ({ $status })
app-hub-file-unread-why = קריאת הקובץ נכשלה ({ $status }): { $why }
app-hub-file-cut = קריאת הקובץ נקטעה באמצע: { $error }
app-hub-file-cut-or-changed = החיבור נקטע באמצע, או שהקובץ השתנה בזמן הקריאה
app-hub-file-size-unknown = לא ניתן לברר את גודל הקובץ
app-hub-file-refused = שרת העבודה לא הצליח לקרוא את הקובץ הזה (403)
app-hub-file-gone = הקובץ לא קיים (נמחק או הועבר)
app-hub-file-offline = קריאת הקובץ נכשלה כי שרת העבודה לא מחובר (503)
app-hub-file-no-answer = שרת העבודה לא הגיב (504)
app-hub-file-too-large = הקובץ גדול מדי (המגבלה: { $limit } MiB)
app-hub-image-failed = קריאת התמונה נכשלה: { $error }
app-hub-image-unread = קריאת התמונה נכשלה ({ $status })
app-hub-download-failed = הורדת הקובץ נכשלה ({ $status })
app-hub-download-failed-why = הורדת הקובץ נכשלה ({ $status }): { $why }
app-hub-save-cut = שמירת הקובץ נקטעה באמצע: { $error }
app-hub-save-not-placed = העברת הקובץ למיקום השמירה נכשלה: { $error }
app-hub-no-temporary = יצירת קובץ זמני נכשלה
app-hub-no-temporary-why = יצירת קובץ זמני נכשלה: { $error }
app-hub-no-connection = לא ניתן להתחבר ל-gasho-hub: { $error }
# The component: of a plugin, the part of it that runs in the app.
app-hub-component-refused = הורדת הרכיב נכשלה ({ $status })
app-hub-component-refused-why = הורדת הרכיב נכשלה ({ $status }): { $why }
app-hub-component-failed = הורדת הרכיב נכשלה: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = עדכון אחר מתבצע כעת. יש להמתין עד שיסתיים.
# Of where the app's releases are downloaded from.
app-update-unreachable = לא ניתן להתחבר לאתר ההורדות: { $error }
app-update-status = אתר ההורדות החזיר { $status }
app-update-answer-unread = לא ניתן לקרוא את התשובה של אתר ההורדות: { $error }
app-update-cut = ההורדה נקטעה באמצע: { $error }
app-update-no-folder = לא ניתן ליצור תיקייה לעדכון: { $error }
app-update-no-lock = לא ניתן לקבל את הנעילה של העדכון: { $error }
app-update-not-written = לא ניתן לשמור את מה שהורד: { $error }
# { $file }: the archive's name. { $came }, { $told }: numbers of bytes.
app-update-wrong-size = הגודל של { $file } הוא { $came } בתים, אבל באתר ההורדות הוא { $told } בתים
app-update-wrong-sha256 = ה-SHA-256 של { $file } לא תואם לזה שבאתר ההורדות
# { $error }: such as app-update-bad-path.
app-update-not-unpacked = לא ניתן לחלץ את { $file }: { $error }
app-update-bad-path = בארכיון יש קישור, או נתיב שמוביל אל מחוצה לו: { $path }
app-update-without-app = { $file } לא מכיל את האפליקציה הזאת
app-update-no-program = אין בארכיון קובץ הפעלה שניתן להריץ
app-update-not-run = לא ניתן להריץ את הגרסה החדשה: { $error }
app-update-run-failed = לא ניתן להריץ את הגרסה החדשה ({ $status })
# The new version is asked which app it is, and of which version.
app-update-says-nothing = הגרסה החדשה לא מציינת איזו אפליקציה היא
app-update-says-unread = לא ניתן לקרוא את התשובה של הגרסה החדשה
# { $found }, { $told }: an app's id and its version, such as gasho-gpui 1.2.3.
app-update-other-app = הארכיון מכיל את { $found }, ולא את { $told }
app-update-not-started = לא ניתן להתחיל את תהליך העדכון: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = החיבור ל-{ $url } נכשל: { $error }
app-ws-cookie = לא ניתן להכניס את הטוקן השמור ל-Cookie
app-ws-no-wait = לא ניתן ליצור את ההמתנה ל-WebSocket: { $error }
app-ws-no-thread = לא ניתן ליצור את ה-thread של ה-WebSocket: { $error }
app-ws-handshake = תם הזמן שהוקצב ל-handshake
app-ws-ping = { "\u200F" }gasho-hub לא עונה ל-ping
app-ws-closed = { "\u200F" }gasho-hub סגר את החיבור
app-ws-closed-code = { "\u200F" }gasho-hub סגר את החיבור ({ $code })
app-ws-closed-why = { "\u200F" }gasho-hub סגר את החיבור ({ $code }: { $reason })
app-ws-cut = החיבור ל-gasho-hub נותק
app-ws-kind = לא ניתן להמתין לחיבור מהסוג הזה
app-ws-address = לא נמצאה כתובת עבור { $host }
app-ws-full = השליחה נכשלה, כי gasho-hub לא מקבל הודעות
app-ws-too-large = שליחת ההודעה נכשלה, כי היא גדולה מדי

## Errors of the page the app is in, on the web (src/web_host.rs)

# gashoHost: what the page gives the app, by its name in JavaScript.
app-page-no-host = אין gashoHost בדף
# { $page }: a number, or common-unknown.
app-page-version = הגרסאות של gashoHost לא תואמות (הדף: { $page }, האפליקציה הזאת: { $app })
app-page-stopped = האפליקציה נעצרה: { $error }
app-page-no-reason = הדף לא ציין סיבה
app-page-no-answer = הדף לא ענה
app-direct-registers-both = גם gasho-daemon במחשב הזה יירשם, והכותרות וההגדרות יישמרו.
app-direct-back = שימוש בלי רישום
app-direct-moved = בשרת Gasho נרשם gasho-daemon שבמחשב הזה. אחרי רישום המכשיר הזה אפשר להמשיך מאותו מקום.
app-direct-not-registered = הרישום של gasho-daemon במחשב הזה נכשל: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = אפליקציית Android לא סיפקה מארח
