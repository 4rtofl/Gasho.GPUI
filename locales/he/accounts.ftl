# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The accounts and their dialogs.

## The list (src/ui/accounts.rs, src/ui/accounts/unified.rs)

accounts-title = חשבונות
# Under the title, on the accounts' screen.
accounts-note = החשבונות בכל שרת עבודה: Claude Code, Codex, Antigravity וחיבורי API.
accounts-note-two-agents = החשבונות של Claude Code ושל Codex בכל שרת עבודה.
accounts-no-machines = אין עדיין שרתי עבודה.
accounts-awaiting-machines = ממתין לרשימת שרתי העבודה…
accounts-no-agents = לא נמצאו Claude Code או Codex.
accounts-agents-untold = הגרסה הזאת של gasho-daemon לא מדווחת על מצב הסוכנים.
accounts-daemon-too-old = הגרסה הזאת של gasho-daemon לא תומכת בהתחברות ובהחלפת חשבון מהמסך הזה. כדי להשתמש בהן, יש לעדכן אותה.
# Over the command that logs in.
accounts-log-in-by-command = כדי להתחבר, יש להריץ את הפקודה הזאת בשרת העבודה.
accounts-none = אין חשבונות.
# { "+" } is the button by the working server's name.
accounts-none-add = אין חשבונות. אפשר להוסיף חשבון בלחצן +.

## The kinds of accounts, and how one is added (under its kind, in the menu)

accounts-api = חיבור API
accounts-how-claude = התחברות בדפדפן והדבקת קוד
accounts-how-codex = הזנת קוד מכשיר בדפדפן
accounts-how-antigravity = התחברות עם Google והדבקת קוד
accounts-how-api = רישום URL, מודל ומפתח API

## An account

# What an account is called that has no address to call it by; it may be in a sentence.
accounts-home = ההתחברות הקיימת במחשב הזה
accounts-no-address = חשבון שכתובתו לא ידועה
accounts-this-one = החשבון הזה
accounts-state-ready = מוכן לשימוש
accounts-state-logged-out = נדרשת התחברות
accounts-state-unchecked = לא ניתן היה לבדוק את המצב
accounts-state-unknown = המצב לא ידוע
accounts-no-limits = זה לא מסלול של Claude.ai, ולכן אין מגבלות שימוש
accounts-reading-usage = טוען את נתוני השימוש…

## The buttons of the list

accounts-add = הוספת חשבון
accounts-log-in = התחברות
accounts-log-out = התנתקות
accounts-make-default = הגדרה כברירת מחדל

## What is asked before it is done

accounts-ask-switch = { $count ->
    [one] סבב אחד של Codex פועל עכשיו. ההחלפה מפעילה את Codex מחדש, ולכן הסבב הזה ייעצר. להחליף בכל זאת?
    [two] 2 סבבים של Codex פועלים עכשיו. ההחלפה מפעילה את Codex מחדש, ולכן הסבבים האלה ייעצרו. להחליף בכל זאת?
   *[other] { $count } סבבים של Codex פועלים עכשיו. ההחלפה מפעילה את Codex מחדש, ולכן הסבבים האלה ייעצרו. להחליף בכל זאת?
}
accounts-ask-log-out = להתנתק מ-"{ $name }"?
accounts-ask-log-out-default = להתנתק מ-"{ $name }"? זה חשבון ברירת המחדל, ולכן ברירת המחדל תחזור להתחברות הקיימת במחשב הזה.
# { $provider }: the kind, such as Claude Code.
accounts-ask-log-out-of = להתנתק מ-"{ $name }" ({ $provider })?
# Over the list of the sessions.
accounts-ask-log-out-in-use = הסשנים שלמטה משתמשים ב-"{ $name }". אחרי ההתנתקות הם לא יוכלו להמשיך עם החשבון הזה. להתנתק בכל זאת?
accounts-ask-remove-api = להסיר את חיבור ה-API "{ $name }"? גם המפתח שלו יימחק מהמחשב הזה.
# Over the list of the sessions.
accounts-ask-remove-api-in-use = הסשנים שלמטה משתמשים בחיבור ה-API "{ $name }". אחרי ההסרה הם לא יוכלו להמשיך איתו. להסיר בכל זאת?
accounts-switch-now = עצירה והחלפה
accounts-log-out-now = התנתקות
accounts-remove-now = הסרה

## What was done, under the accounts

accounts-logged-in = ההתחברות הושלמה.
accounts-logged-out = בוצעה התנתקות מ-"{ $name }".
accounts-removed = "{ $name }" הוסר.
accounts-added = "{ $name }" נוסף.
accounts-cvp-on = { "\u200F" }CVP הופעל עבור "{ $name }". בסשנים של Opus, Sonnet ו-Mythos בחשבון הזה יופיע "CVP" ליד שם המודל.
accounts-cvp-off = { "\u200F" }CVP הושבת עבור "{ $name }".
accounts-switched = בוצעה החלפה ל-"{ $name }". סשנים חדשים ישתמשו בחשבון הזה.
# { $count }: how many of Codex's turns stopped.
accounts-switched-stopped = { $count ->
    [one] בוצעה החלפה ל-"{ $name }". סבב אחד של Codex נעצר.
    [two] בוצעה החלפה ל-"{ $name }". 2 סבבים של Codex נעצרו.
   *[other] בוצעה החלפה ל-"{ $name }". { $count } סבבים של Codex נעצרו.
}
# { $provider }: the kind it is now the default of, such as Codex.
accounts-default-set = ברירת המחדל של { $provider } היא עכשיו "{ $name }". סשנים חדשים ישתמשו בחשבון הזה.
accounts-default-set-stopped = { $count ->
    [one] ברירת המחדל של { $provider } היא עכשיו "{ $name }". סבב אחד של Codex נעצר.
    [two] ברירת המחדל של { $provider } היא עכשיו "{ $name }". 2 סבבים של Codex נעצרו.
   *[other] ברירת המחדל של { $provider } היא עכשיו "{ $name }". { $count } סבבים של Codex נעצרו.
}
accounts-failed = הפעולה נכשלה.

## A login under way

accounts-open-login-page = פתיחת דף ההתחברות
accounts-copy-url = העתקת ה-URL
accounts-login-page = 1. יש לפתוח את דף ההתחברות ולהתחבר.
accounts-login-enter-code = 2. יש להזין את הקוד הזה בדף.
accounts-login-paste-code = 2. יש להדביק את הקוד שמופיע בדף אחרי ההתחברות.
# In the empty field.
accounts-code = קוד
accounts-send-code = שליחה
accounts-login-waiting = ממתין לסיום ההתחברות…
accounts-cancel-login = ביטול

## The dialog that adds an account (src/ui/dialogs/account_add.rs)

# { $provider }: Claude Code, Codex or Antigravity.
accounts-add-title = הוספת חשבון { $provider }
accounts-add-api-title = רישום חיבור API
# { $machine }: the working server's name.
accounts-add-saved-on = יישמר ב-{ $machine }
# { $detail }: the kind and the plan or the model, such as Claude Code · Max.
accounts-add-done = נוסף: { $detail }
accounts-step-page = לפתוח את דף ההתחברות ולהתחבר
accounts-step-google = להתחבר עם חשבון Google
accounts-step-enter-code = להזין את הקוד הזה בדף
accounts-step-paste-code = להדביק את הקוד שמופיע בדף אחרי ההתחברות
accounts-step-paste-code-google = להדביק את קוד ההרשאה שמופיע בדף
accounts-step-wait = להמתין לסיום ההתחברות
accounts-login-starting = מתחיל את ההתחברות…
accounts-login-again = התחלה מחדש
accounts-login-not-started = התחלת ההתחברות נכשלה.
accounts-code-refused = הקוד לא התקבל.

## An API connection's form, and what is wrong with what is typed (src/api_account.rs)

accounts-api-url = ה-URL של API תואם Anthropic
accounts-api-model = שם המודל
accounts-api-context = הקשר (לא חובה)
accounts-api-key = מפתח API
accounts-api-key-note = נשמר רק בשרת העבודה הזה. שרת Gasho לא שומר אותו.
accounts-api-key-show = הצגת המפתח
accounts-api-key-hide = הסתרת המפתח
accounts-api-name-wrong = השם צריך להיות באורך של 1 עד { $max } תווים, ללא תווי בקרה.
accounts-api-model-wrong = שם המודל צריך להיות באורך של 1 עד { $max } תווים, ללא תווי בקרה.
accounts-api-context-wrong = ההקשר צריך להיות בגודל של 1 עד { $max } טוקנים.
accounts-api-key-wrong = מפתח ה-API צריך להיות שורה אחת של 1 עד { $max } בייטים, ללא רווחים או תווי בקרה.
accounts-api-url-wrong = ה-URL לא תקין.
accounts-api-url-scheme = ה-URL חייב להתחיל ב-{ "\u2066https://\u2069" } או ב-{ "\u2066http://\u2069" }.
accounts-api-url-login = ה-URL לא יכול להכיל שם משתמש או סיסמה.
accounts-api-url-far = כתובת URL עם http מתאימה רק למחשב הזה, לכתובת פרטית או לכתובת Tailscale. בכל מקרה אחר יש להשתמש ב-https.

## Switching a session to another account (src/ui/dialogs/switch_account.rs)

accounts-switch-title = החלפת חשבון
accounts-switch-about = הסשן הזה יושהה, ואותה שיחה תמשיך עם החשבון שייבחר. מטמון ההנחיות (prompt cache) יאבד, ולכן התשובה הבאה תיקח יותר זמן ותנצל חלק גדול יותר מהמגבלה.
accounts-switch-about-paused = הסשן הזה מושהה. כשהוא ימשיך, הוא ישתמש בחשבון שייבחר.
accounts-switch-current = החשבון הנוכחי: { $name }
accounts-switch-run = החלפה
accounts-switch-running = מחליף…
accounts-switch-failed = החלפת החשבון נכשלה.
# Why the session cannot be switched, in the words gasho-daemon refuses with.
accounts-switch-not-claude = אפשר להחליף חשבון רק בסשנים של Claude Code.
accounts-switch-api-stays = לא ניתן להחליף חשבון בשיחה שפועלת בחיבור API (כדי שהתוכן שלה לא יישלח לשירות אחר).
accounts-switch-in-turn = לא ניתן להחליף חשבון באמצע סבב. אפשר להחליף כשהסשן מוכן לקלט.
accounts-switch-input-waits = יש הנחיה שממתינה לתורה להישלח. אפשר להחליף אחרי שהיא תישלח והסשן יהיה מוכן לקלט.
accounts-switch-background = יש עבודה שפועלת ברקע. אפשר להחליף אחרי שהיא תסתיים או תיעצר.
accounts-switch-no-target = אין חשבון שאפשר להחליף אליו. יש להתחבר במסך החשבונות.
