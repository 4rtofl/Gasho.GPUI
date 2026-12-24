# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = התחלת סשן חדש
clone-launch-note = מתחיל סשן בשרת עבודה. אפשר לכתוב לו מ-Gasho.
# { $command }: claude --remote-control, in the font of code.
clone-launch-note-claude = מפעיל { $command } בשרת עבודה. אפשר לכתוב לו מ-Gasho, וגם להשתמש בו מהאפליקציה הרשמית.
clone-launch-no-server = אין שרת עבודה שיכול להתחיל סשן. נדרש שרת עבודה מחובר שיכול לפתוח מסופים לסשנים (פרטים בשורה על המסוף ב-gasho-daemon doctor).
# Over the field that picks one.
clone-launch-server = שרת עבודה
clone-launch-name = שם (לא חובה)
clone-launch-name-claude = שם (לא חובה, יופיע באפליקציה הרשמית)
# In the empty field of the name, as the two after it.
clone-launch-name-by-codex = אם ריק, Codex ייתן שם
clone-launch-name-by-message = אם ריק, לפי ההודעה הראשונה
clone-launch-name-example = לדוגמה: מחקר על Bobert
clone-launch-agent = סוכן
# { $name }: an account.
clone-launch-account-default = { $name } (ברירת מחדל)
# The last of the folders to pick from.
clone-launch-other-folder = הזנת תיקייה אחרת…
clone-launch-folder-example = { "\u2066/home/rg/repos/…\u2069" } (נתיב מוחלט)
clone-launch-folders-note = ברשימה מופיעות התיקיות ש-Claude Code נותן בהן אמון ותיקיות האב שלהן. אם Claude Code עדיין לא נותן אמון בתיקייה, תופיע שאלה אם לתת בה אמון לפני שהסשן יתחיל בה.
clone-launch-folders-note-old = ברשימה מופיעות התיקיות ש-Claude Code כבר נותן בהן אמון. כדי להשתמש בתיקייה אחרת, יש להפעיל בה פעם אחת את claude במסוף ולתת בה אמון.
clone-launch-start = התחלה
clone-launch-starting = מתחיל… (עד 30 שניות)
# With a warning under it, and the next as its button.
clone-launch-started = הסשן התחיל.
clone-launch-open = פתיחת הסשן

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = כדי ליצור תיקיות ולשכפל מאגרים, יש לעדכן את gasho-daemon ב-{ $server } לגרסה 0.10.0 ומעלה.
clone-launch-new-folder = תיקייה חדשה
clone-launch-from-github = שכפול מ-GitHub
clone-launch-new-folder-name = שם התיקייה שתיווצר בתוך התיקייה שנבחרה
clone-launch-make = יצירה
clone-launch-making = יוצר…
clone-launch-made = התיקייה נוצרה ונבחרה
clone-launch-not-made = יצירת התיקייה נכשלה.
clone-launch-repo = מאגר (owner/name או URL של GitHub)
clone-launch-repo-example = לדוגמה: owner/repo
clone-launch-clone-name = שם התיקייה (לא חובה; אם ריק, שם המאגר)
clone-launch-clone-name-empty = יש להזין שם לתיקייה שאליה ישוכפל המאגר.
# { $command }: gh repo clone, in the font of code.
clone-launch-clone-note = מריץ { $command } באמצעות GitHub CLI ב-{ $server }. נדרשת התחברות ב-gh. שכפול של מאגר גדול נמשך כמה דקות.
clone-launch-clone = שכפול
clone-launch-cloning = משכפל…
clone-launch-cloned = { $repo } שוכפל
clone-launch-pick-made = שימוש בתיקייה הזאת

## Claude Code's question whether to trust the folder

clone-trust-title = { "\u200F" }Claude Code עדיין לא נותן אמון בתיקייה הזאת
clone-trust-note = אחרי מתן האמון, Claude Code יוכל לקרוא את הקבצים בתיקייה הזאת, לכתוב בהם ולהריץ פקודות. גם ההגדרות שבתיקייה ייכנסו לשימוש (כמו ההרשאות וה-hooks שב-{ "\u2066.claude/settings.json\u2069" }). יש לתת אמון רק במה שיצרת בעצמך ובמאגרים שמוכרים לך היטב. Claude Code זוכר את הבחירה, והשאלה לא תופיע שוב.
clone-trust-warnings = אזהרות מ-Claude Code
clone-trust-mcp = גם אם יש שרתי MCP בקובץ { "\u2066.mcp.json\u2069" } של התיקייה, Gasho לא מפעיל אותם (הסשן מתחיל כשהם מושבתים).
clone-trust-start = מתן אמון והתחלה

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = יש להזין שם תיקייה.
clone-folder-name-spaces = שם התיקייה לא יכול להתחיל או להסתיים ברווח.
clone-folder-name-reserved = לא ניתן להשתמש בשם הזה.
clone-folder-name-slash = לא ניתן להשתמש ב-/ בשם תיקייה.
clone-folder-name-control = לא ניתן להשתמש במעברי שורה או בתווי בקרה בשם תיקייה.
clone-folder-name-dash = השם לא יכול להתחיל בתו "-".
clone-folder-name-long = שם התיקייה ארוך מדי.
clone-repo-empty = יש להזין מאגר לשכפול.
clone-repo-long = השם או ה-URL של המאגר ארוך מדי.
clone-repo-form = יש להזין את המאגר בצורה "owner/name", או את ה-URL שלו ב-GitHub.
clone-parent-empty = יש להזין תיקייה שאליה ישוכפל המאגר.
clone-parent-not-absolute = יש להזין את הנתיב המוחלט של התיקייה שאליה ישוכפל המאגר.

## The clone dialog: its box, and the steps under its list

clone-search-repo = מאגר לשכפול (owner/name או URL)
clone-search-place = חיפוש תיקייה, או הזנת נתיב שמתחיל ב-/
clone-search-name = שם התיקייה
clone-step-repo = מאגר
clone-step-place = מיקום
clone-step-name = שם
clone-step-clone = שכפול
# In place of the box once the clone has started, as the three after it and clone-failed.
clone-status-cloning = משכפל
clone-status-registering = מוסיף לסרגל הצד
clone-status-done = הסתיים
clone-status-not-registered = ההוספה נכשלה

## Its list where no working server can clone

clone-no-server = אין שרת עבודה שיכול לשכפל
clone-no-server-note = נדרש שרת עבודה מחובר עם gasho-daemon בגרסה 0.10.0 ומעלה.
# The heading over the working servers.
clone-servers = שרתי עבודה
clone-server-old = הגרסה של gasho-daemon ישנה מ-0.10.0

## Its list of the repositories

clone-repos-mine = המאגרים שלך ב-GitHub
clone-repos-loading = טוען
clone-repos-matching = מאגרים תואמים
clone-repos-no-match = לא נמצאו מאגרים תואמים. אפשר להזין owner/name או URL ולשכפל אותו ישירות.
clone-repos-failed = טעינת המאגרים שלך נכשלה
clone-repos-failed-hint = אפשר להזין owner/name או URL ולשכפל אותו ישירות.
# Under the repository typed.
clone-repo-typed = ישוכפל בדיוק מה שהוזן

## Its list of the folders to clone into

clone-place-typed = התיקייה שהוזנה
# Under a folder: why it is offered.
clone-place-repos = { $count ->
    [one] יש בה מאגר אחד שהוספת
    [two] יש בה 2 מאגרים שהוספת
   *[other] יש בה { $count } מאגרים שהוספת
}
clone-place-holder = { $count ->
    [one] יש בה תיקייה מהימנה אחת
    [two] יש בה 2 תיקיות מהימנות
   *[other] יש בה { $count } תיקיות מהימנות
}
clone-place-trusted = { "\u200F" }Claude Code נותן בה אמון
clone-place-no-match = לא נמצאו תיקיות תואמות. אפשר להזין נתיב של תיקייה, שמתחיל ב-/, ולשכפל אליה.
# At the right of a working server's name.
clone-place-server-offline = לא מחובר, ולכן לא ניתן לשכפל עכשיו
clone-place-server-old = לא ניתן לשכפל עכשיו: הגרסה של gasho-daemon ישנה מ-0.10.0

## Its folder's name

clone-name-at = יעד השכפול
clone-name-does = { $repo } ישוכפל ל-{ $server }
clone-name-taken = התיקייה הזאת כבר קיימת. יש לבחור שם אחר.
clone-name-server-offline = לא ניתן לשכפל עכשיו ב-{ $server }, כי הוא לא מחובר. יש לבחור מיקום אחר.
clone-name-server-old = לא ניתן לשכפל עכשיו ב-{ $server }, כי הגרסה של gasho-daemon בו ישנה מ-0.10.0. יש לבחור מיקום אחר.

## The clone as it goes, and how it ended

# The stage after gh repo clone.
clone-stage-register = הוספה לסרגל הצד
clone-stage-wait = שכפול של מאגר גדול יכול להימשך עד 10 דקות. לא ניתן לסגור את החלון הזה עד לסיום.
clone-done-start = התחלת סשן כאן
# Also before a colon and why.
clone-failed = השכפול נכשל
# In place of why, as clone-not-registered-unknown.
clone-failed-unknown = השכפול נכשל.
clone-failed-again = בחירת מאגר אחר
clone-not-registered = המאגר שוכפל, אבל ההוספה נכשלה
clone-not-registered-unknown = הסיבה לא ידועה.
clone-not-registered-again = ניסיון הוספה נוסף

## The clone whose end is not known: the connection was lost

clone-lost-cloning = לא ידוע אם השכפול הושלם
clone-lost-cloning-hub = החיבור לשרת Gasho נותק במהלך השכפול. ייתכן שהשכפול עדיין נמשך בשרת העבודה.
clone-lost-cloning-server = החיבור בין שרת העבודה לשרת Gasho נותק במהלך השכפול. ייתכן שהשכפול עדיין נמשך בשרת העבודה.
# { $register } here and below is app-register-folder-in-panel or app-register-folder-in-menu, a sentence.
clone-lost-cloning-hint = התיקייה הזאת תיווצר כשהשכפול יסתיים. { $register }
clone-lost-cloning-server-hint = התיקייה הזאת תיווצר כשהשכפול יסתיים. יש להמתין עד ששרת העבודה יתחבר שוב. { $register }
clone-lost-registering = המאגר שוכפל, אבל לא ידוע אם הוא נוסף
clone-lost-registering-hub = החיבור לשרת Gasho נותק במהלך ההוספה.
clone-lost-registering-server = החיבור בין שרת העבודה לשרת Gasho נותק במהלך ההוספה.
clone-lost-registering-hint = המאגר לא מופיע ברשימה שבסרגל הצד? { $register }
clone-lost-registering-server-hint = המאגר עדיין לא מופיע ברשימה שבסרגל הצד אחרי ששרת העבודה התחבר שוב? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = התיקייה נוצרה: { $path }
clone-left-folder-not-made = יצירת התיקייה נכשלה: { $why }
clone-left-cloned = המאגר שוכפל: { $path }
clone-left-not-cloned = השכפול נכשל: { $why }
clone-left-needs-trust = { "\u200F" }Claude Code שואל אם לתת אמון בתיקייה. כדי לענות, יש להתחיל שוב את הסשן.

## The panel that adds a repository, beside the worktrees' title

clone-add = הוספת מאגר
clone-add-search = חיפוש, או הזנת נתיב שמתחיל ב-/
clone-add-from-github = שכפול מ-GitHub…
clone-add-offered = מאגרים להוספה
clone-add-typed = התיקייה שהוזנה
# Over the repositories added that cannot be read, each with why and the next as its button.
clone-add-unreadable = מאגרים שלא ניתן לקרוא
clone-add-unregister = הסרה
# Beside a repository added just now, with the next as its button.
clone-add-done = נוסף
clone-add-start = התחלת סשן
# Beside a repository added before.
clone-add-registered = כבר נוסף
# In place of why.
clone-add-failed = ההוספה נכשלה.
# At the top of the window: the repository { $name } was not added, for { $why }, a sentence.
clone-add-refused = הוספת { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = אין שרתי עבודה.
clone-add-none-connected = אין שרת עבודה מחובר.
clone-add-server-offline = { $server } לא מחובר. אפשר יהיה להוסיף מאגרים אחרי שהוא יתחבר.
clone-add-server-old = הגרסה של gasho-daemon ב-{ $server } ישנה מדי ולא מאפשרת להוסיף מאגרים. יש לעדכן את gasho-daemon.
clone-add-offers-old = הגרסה של gasho-daemon ב-{ $server } ישנה מדי ולא יכולה להציע מאגרים. כדי לראות הצעות, יש לעדכן את gasho-daemon.
clone-add-no-match =
    לא נמצאו מאגרים תואמים.
    אפשר להזין נתיב שמתחיל ב-/ כדי להוסיף תיקייה שלא מופיעה ברשימה.
clone-add-none-trusted =
    אין מאגרי Git בתיקיות ש-Claude Code נותן בהן אמון.
    אפשר להזין נתיב שמתחיל ב-/ כדי להוסיף תיקייה אחרת.
clone-add-all-registered =
    כל המאגרים שנמצאו כבר נוספו.
    אפשר להזין נתיב שמתחיל ב-/ כדי להוסיף תיקייה אחרת.

## The sidebar's list while it is empty

clone-add-none-yet = אין עדיין מאגרים.
clone-add-none-shown = אין מאגרים להצגה.
