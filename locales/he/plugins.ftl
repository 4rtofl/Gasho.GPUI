# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = תוספים
plugins-search = חיפוש לפי שם או יכולת
plugins-tab-installed = מותקנים
plugins-tab-find = קטלוג
plugins-tab-updates = עדכונים
plugins-none-match = לא נמצאו תוספים תואמים.
plugins-none-to-update = אין תוספים לעדכון.
plugins-none-installed = עדיין לא הותקנו תוספים.
# GashoPlugins is the repository whose plugins the catalog lists.
plugins-no-catalog = אין קטלוג של GashoPlugins.
plugins-catalog-loading = טוען את הקטלוג…
plugins-catalog-empty = אין תוספים ב-GashoPlugins.
plugins-catalog-not-loaded = הקטלוג עדיין לא נטען.
# Under the title, with no catalog.
plugins-on-server = התוספים שמותקנים בשרת Gasho.
# { $why }: what the Gasho server says.
plugins-catalog-failed = טעינת הקטלוג נכשלה: { $why }

## Updating them all

plugins-update-all = עדכון הכול ({ $count })
# { $name }: the plugin being updated, the { $index }th of { $total }.
plugins-updating-all = מעדכן ({ "\u2066" }{ $index }/{ $total }{ "\u2069" }): { $name }
plugins-update-all-ask = { $count ->
    [one] לעדכן תוסף אחד?
    [two] לעדכן 2 תוספים?
   *[other] לעדכן { $count } תוספים?
}
plugins-update-all-how = הגרסאות החדשות יורדות מ-GashoPlugins ומחליפות את הקיימות בזו אחר זו. כל גרסה חדשה מתחילה לפעול מיד, במסכים הפתוחים וב-gasho-daemon.
plugins-update-all-failed-one = תוסף שהעדכון שלו נכשל יישאר כפי שהוא, והשאר ימשיכו.
plugins-update-all-leaving = אם עוזבים את המסך הזה, העדכון של התוסף הנוכחי יושלם, אבל התוספים שאחריו לא יתעדכנו.
plugins-confirm-update = עדכון

## A card and its button

# { $count }: how many kinds of things it asks Gasho to do, beside a lock.
plugins-actions = { $count ->
    [one] פעולה אחת
    [two] 2 פעולות
   *[other] { $count } פעולות
}
plugins-asks = מה הוא מבקש מ-Gasho לעשות
plugins-runs = הפקודות שהוא מריץ
plugins-install = התקנה
plugins-installing = מתקין…
# Said for 2 seconds once it is done, as plugins-updated is.
plugins-installed = הותקן
# It is installed: the button opens its detail.
plugins-is-installed = מותקן
plugins-update = עדכון
plugins-updating = מעדכן…
plugins-updated = עודכן

## What a plugin may do, one to a line

plugins-may-input = שליחת הודעות לסשנים
plugins-may-launch = התחלת סשנים
plugins-may-remove-session = מחיקת סשנים
plugins-may-remove-worktree = מחיקת worktrees
plugins-may-notification = קבלת התראות על סשנים
plugins-may-terminal = פתיחת מסופים
plugins-may-process = הרצת פקודות
plugins-may-github-read = קריאה מ-GitHub
plugins-may-github-write = כתיבה ל-GitHub
plugins-may-files-read = קריאת קבצים במאגרים
plugins-may-session-read = קריאת שיחות של סשנים
plugins-may-session-ask = שליחת שאלות לעותק של סשן
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = הרשאות: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = יש שרת עבודה שבו הוא לא פועל.
plugins-old-daemon = יש שרת עבודה עם גרסה ישנה של gasho-daemon.
plugins-not-in-catalog = הוא לא מופיע בקטלוג של GashoPlugins.
plugins-absorbed = הוא כבר חלק מ-Gasho. יש להסיר את התוסף.
plugins-two-themes = שתי ערכות נושא או יותר מופעלות, וזו שבשימוש היא { $theme }. יש להשבית את אלה שלא בשימוש.
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = גרסה { $version } דורשת API { $api }.
plugins-needs-api = לא ניתן להשתמש בו בגרסה הזאת של Gasho (נדרשת גרסה { $api } של ה-API של התוספים).
plugins-disabled = הוא מושבת.
plugins-in-development = בפיתוח (מקושר מתיקייה)
plugins-web-part = מה שהוא מוסיף למסכים לא פועל באפליקציית שולחן העבודה של Gasho (אפשר להשתמש בזה ב-Gasho בדפדפן).

## Its detail

plugins-asks-nothing = לא מבצע פעולות בסשנים או ב-worktrees
plugins-where = היכן הוא פועל
plugins-where-everywhere = באפליקציה ובכל שרתי העבודה
plugins-where-app = רק באפליקציה
plugins-where-hub = באפליקציה ובשרת Gasho
plugins-where-hub-and-everywhere = באפליקציה, בשרת Gasho ובכל שרתי העבודה
plugins-where-unknown = ייתכן שהוא פועל גם מחוץ לאפליקציה
plugins-open-settings = פתיחת ההגדרות של התוסף הזה
plugins-enabled-at-once = הוא מופעל מיד עם ההתקנה.
plugins-detail-installing = מתקין…
plugins-detail-updating = מעדכן…
plugins-detail-changing = משנה…
plugins-update-to = עדכון לגרסה { $version }
plugins-enable = הפעלה
plugins-disable = השבתה
plugins-remove = הסרה
# Of one linked from a folder being developed: the folder stays.
plugins-remove-link = הסרה (מחיקת הקישור)
plugins-disabled-everywhere = הוא מושבת, ולכן הוא לא פועל באף שרת עבודה.
plugins-no-working-servers = עדיין לא נרשמו שרתי עבודה.

## How its part on a working server stands

plugins-state-running = פועל
plugins-state-stopped = מתחיל
plugins-state-off = כבוי
plugins-state-old = הגרסה של gasho-daemon ישנה
plugins-state-failed = נכשל

## Before it is installed

plugins-install-ask = להתקין את { $name }?
# { $version }: such as v1.2.0.
plugins-version-description = { "\u200F" }{ $version } · { $description }
plugins-install-note = הוא מופעל מיד עם ההתקנה. תוספים פועלים עם אותן הרשאות כמו המסכים של Gasho עצמו.
plugins-install-servers = החלק שפועל בשרתי עבודה יפעל בכולם, גם באלה שיירשמו מאוחר יותר.

## Removing it, with 元に戻す

plugins-removed = { $name } הוסר
# 元に戻す was pressed: it was kept.
plugins-restored = { $name } הוחזר

## Its settings

plugins-setting-shared = משותף לכל המכשירים
plugins-not-a-number = יש להזין מספר.

## Errors

plugins-not-installed-now = ההתקנה נכשלה.
plugins-not-updated = העדכון נכשל.
plugins-not-updated-to = העדכון לגרסה { $version } נכשל.
plugins-not-removed = ההסרה נכשלה.
# { $failed }: one of the texts above, or common-not-changed. { $why }: why, as a sentence.
plugins-failed-why = { "\u200F" }{ $failed } { $why }
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = התוסף לא מותקן.
plugins-is-disabled = התוסף מושבת.
plugins-api-unsupported = הגרסה הזאת של ה-API של התוספים לא נתמכת.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

# app: what the plugin's manifest calls that part.
plugins-part-none = לתוסף הזה אין רכיב שפועל באפליקציה (app).
# { $api }, { $wanted }: such as 2.1.
plugins-part-newer-api = הגרסה הזאת של Gasho יכולה להריץ חלקי app עד גרסה { $api } של ה-API של התוספים (התוסף הזה דורש { $wanted }).
plugins-part-disabled = { $name } מושבת.
plugins-part-unavailable = לא ניתן להריץ חלקי app במחשב הזה.
plugins-part-not-here = לא ניתן להריץ חלקי app של תוספים במסך הזה.
plugins-part-no-wasmtime = הכנת wasmtime נכשלה: { $error }
plugins-part-no-thread = לא ניתן ליצור את ה-thread של התוסף: { $error }
plugins-part-no-runtime = לא ניתן להכין את סביבת ההרצה של התוסף: { $error }
plugins-part-stopped = התוסף נעצר.
# The app itself failed at running it.
plugins-part-panicked = התוסף נעצר בגלל בעיה ב-Gasho בזמן ההרצה שלו.
plugins-part-failed = משהו השתבש. הפרטים מופיעים ביומן של Gasho.
plugins-component-not-started = הפעלת הרכיב נכשלה: { $error }
plugins-component-wrong-shape = המבנה של הרכיב שגוי: { $error }
plugins-component-too-large = הרכיב גדול מדי ({ $size } בתים).
plugins-component-unread = קריאת הרכיב נכשלה: { $error }
# What the part asked the Gasho server.
plugins-call-no-answer = שרת Gasho לא ענה.
plugins-call-not-sent = השליחה לשרת Gasho נכשלה.
plugins-call-bad-json = הערך הוא לא JSON.
# In the operations log. { $name }: the plugin. { $method }: what its part called, by its name in the code.
plugins-log-call = { "\u200F" }{ $name }: { $method }
# The view is not one the part has open.
plugins-view-missing = התצוגה הזאת כבר לא קיימת. יש לפתוח אותה מחדש.
# In place of the part of a view that a newer Gasho draws, such as a button.
plugins-view-unknown-part = הגרסה הזאת של Gasho לא יכולה להציג את החלק הזה
plugins-view-bad-tree = המבנה של עץ התצוגה שגוי.
plugins-view-no-part = החלק של התוסף שמציג את המסך הזה לא פועל עכשיו.
plugins-view-server-missing = שרת העבודה של המסך הזה לא נמצא.
plugins-view-server-offline = אין חיבור ל-{ $server }, ולכן לא ניתן להציג את המסך הזה.
# { $why }: one of the two after it, plugins-state-off and the others like it, or what failed.
plugins-view-unusable = לא ניתן להציג את המסך הזה, כי לא ניתן להשתמש ב-{ $plugin } ב-{ $server } ({ $why }).
plugins-view-why-old = הגרסה שפועלת שם לא יכולה להציג אותו
plugins-view-why-not-there = לא מותקן שם
plugins-view-too-many = יותר מדי מסכים של תוספים פתוחים. יש לסגור את האחרים.
plugins-view-timed-out = הפעולה נמשכה זמן רב מדי, ולכן נעצרה.
# In a view, where a session's terminal, its conversation or its row is to be. { $id }: the session's.
plugins-view-session = סשן { $id }
