# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The server setup.

## The first page, and the one to choose how to set Gasho up on

setup-start = התחלה
setup-method = אופן ההגדרה
setup-method-note = אפשר לבצע את הגדרת השרת בכל עת.
setup-quick = הגדרה מהירה
setup-quick-note-mac = הגדרת Gasho ב-Mac הזה.
setup-quick-note-pc = הגדרת Gasho ב-PC הזה.
setup-servers = הגדרת שרת
setup-servers-note = חיבור לשרתים שלך ב-SSH והגדרת Gasho בהם.
setup-have-server = כבר יש לך שרת Gasho?
setup-daemon-stopped = { "\u200F" }Daemon לא פועל
setup-daemon-not-ready = הכנת Daemon נכשלה.
setup-back = חזרה להגדרה

## The machines

setup-step-machines = מחשבים
setup-step-software = תוכנות נלוות
setup-machines-title = המחשבים שיריצו סוכנים
setup-machines-note = יש להוסיף ב-SSH את המחשבים שבהם הסוכנים יעבדו.
setup-machines-none = לא נמצאו מחשבים שהיה אליהם חיבור בעבר.
setup-machine-add = הוספת מחשב
setup-os-unknown = מערכת הפעלה לא ידועה
setup-connecting = מתחבר
setup-ssh-unreachable = לא ניתן להתחבר ל-{ $host }. יש לבדוק את הכתובת ולוודא ששרת SSH פועל שם.
setup-next = הבא

## Adding a machine

setup-add-title = הוספת מחשב
setup-add-name = שם תצוגה
setup-add-host = שם מארח
setup-add-more = הגדרות מתקדמות
setup-add-port = יציאה (לא חובה)
setup-add = הוספה
setup-add-required = יש להזין שם תצוגה ושם מארח.
setup-port-invalid = יש להזין מספר יציאה מ-1 עד 65535.
setup-add-already = { $host } כבר נוסף.

## Editing how a machine is connected to

setup-edit = עריכת החיבור
setup-edit-user = שם משתמש
setup-edit-address = כתובת המחשב
setup-edit-port = יציאה
setup-edit-rejoins = אחרי השמירה, החיבור ייווצר מחדש עם הפרטים החדשים.
setup-edit-required = יש להזין שם משתמש ואת כתובת המחשב.
setup-edit-listed = { $host } כבר מופיע ברשימה.

## Connecting to a machine

setup-connect-title = חיבור למחשב
setup-ssh-going = מתחבר ב-SSH…
setup-trust = זה החיבור הראשון למחשב הזה. יש לבדוק את טביעת האצבע שלו. להמשיך בחיבור?
setup-trust-yes = כן
setup-trust-no = לא
setup-checking = בודק
setup-print-write = הזנת טביעת האצבע
setup-print-label = טביעת האצבע שנמצאה במחשב
setup-print-match = השוואה וחיבור
setup-print-required = יש להזין את טביעת האצבע.
setup-print-differs = טביעות האצבע לא תואמות.
setup-password = סיסמה
setup-connect = חיבור
setup-password-required = יש להזין את הסיסמה.
setup-password-wrong = הסיסמה שגויה. יש להזין אותה שוב.
setup-refused = החיבור עם מפתח SSH נכשל, והמחשב לא מאפשר כניסה עם סיסמה.
setup-refused-mac = יש לרשום את המפתח הציבורי של ה-Mac הזה במחשב היעד, ואז להתחבר שוב.
setup-refused-pc = יש לרשום את המפתח הציבורי של ה-PC הזה במחשב היעד, ואז להתחבר שוב.

## What is to be installed, before it is

setup-confirm-title = אישור ההתקנה
setup-confirm-daemon = המחשבים שבהם יותקן Daemon
setup-confirm-daemon-note = האפליקציה Daemon פועלת כל הזמן, כדי ש-Gasho יוכל לשלוט בסוכנים.
setup-confirm-windows = לא ניתן להתקין את Daemon ב-SSH במחשבי Windows.
setup-relay = שרת הממסר
setup-relay-note = ל-Gasho נדרש שרת ממסר שמקשר בין ה-Daemon בכל המחשבים.
setup-relay-windows = במחשב Windows מתקינים את שרת הממסר ידנית. יש לפתוח את הקובץ הזה במחשב שנבחר. כדי שמחשבים אחרים יוכלו להתחבר, יש לאפשר בו את יציאת TCP מספר 7742 בחומת האש של Windows.
setup-relay-windows-off = שרת הממסר לא פועל ב-{ $machine }. יש לפתוח במחשב ההוא את הקובץ שהורד ולנסות שוב.
setup-relay-best = מומלץ
setup-relay-find = חיפוש מחשב
setup-relay-none = לא נמצאו מחשבים.
setup-install = התקנה
setup-terminal-run = יש להריץ את הפקודה הבאה במסוף ב-{ $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = התקנת תוכנות נלוות
setup-software-none = נדרש לפחות אחד מאלה: Claude Code, Codex, Antigravity, Qwen Code.
setup-install-all = התקנה בכולם
setup-login = התחברות
setup-git-set = הגדרה
setup-choose-machine = בחירת מחשב עבור { $product }
setup-do-install = התקנה ב-{ $machine }
setup-do-login = התחברות ב-{ $machine }
setup-do-git = הגדרה ב-{ $machine }
setup-waiting = בהמתנה
setup-installing = מתקין
setup-failed = נכשל
setup-logged-in = מחובר לחשבון
setup-git-done = הוגדר
setup-optional = לא חובה
setup-left = { $count ->
    [one] נותר מחשב אחד
    [two] נותרו 2 מחשבים
   *[other] נותרו { $count } מחשבים
}
setup-installing-on = מתקין ב-{ $machines }
setup-core-installing = מתקין את שרת הממסר ואת Daemon
setup-not-installed = ההתקנה ב-{ $machine } נכשלה: { $product }
setup-relay-unreachable = לא ניתן להתחבר ל-{ $host }. יש לבדוק את הכתובת ולוודא ששרת הממסר פועל.
setup-relay-shut-out = שרת הממסר ב-{ $host } לא מקבל חיבורים מ-Tailscale. יש להוסיף { "\u2066GASHO_ALLOW_NETS=lan,tailscale\u2069" } לקובץ { "\u2066~/.config/gasho/hub.env\u2069" } במחשב ההוא ולהפעיל מחדש את gasho-hub.
setup-relay-another = { $server } אינו שרת הממסר שנבחר. יש לבדוק את הכתובת.
setup-daemon-left = לא ניתן היה לבטל את הרישום של Daemon ב-{ $machine }. יש לעצור שם את Daemon במסוף.
setup-open = פתיחת Gasho
setup-quick-title-mac = { "\u200F" }Gasho ב-Mac הזה
setup-quick-title-pc = { "\u200F" }Gasho ב-PC הזה
setup-quick-installing-mac = מתקין ב-Mac הזה
setup-quick-installing-pc = מתקין ב-PC הזה
setup-quick-agent = התקנת סוכן
setup-quick-failed = { $count ->
    [one] ההתקנה של פריט אחד נכשלה
    [two] ההתקנה של 2 פריטים נכשלה
   *[other] ההתקנה של { $count } פריטים נכשלה
}

## The terms agreed to before a product is installed

setup-terms-title = התקנת { $product }
setup-terms-note = ההתקנה מהווה הסכמה לתנאים הבאים.
setup-terms-on = התקנה ב: { $machines }
setup-terms-use = תנאי שימוש
setup-terms-commercial = תנאי שימוש מסחריים
setup-terms-consumer = תנאי שימוש לצרכנים
setup-terms-open = פתיחת { $terms } ({ $maker })
setup-agree = הסכמה והתקנה

## Logging in, and Git

setup-login-title = התחברות ל-{ $product } ב-{ $machine }
setup-quick-login = התחברות ל-{ $product }
setup-login-next = השלב הבא: התחברות ב-{ $machines }.
setup-git-title = הגדרת Git
setup-git-note = השם וכתובת האימייל האלה נרשמים ב-commits שלך.
setup-git-on = מחשבים: { $machines }
setup-git-name = שם
setup-git-email = כתובת אימייל
setup-git-required = יש להזין שם וכתובת אימייל.
setup-git-email-invalid = יש לבדוק את המבנה של כתובת האימייל.

## The server the person has already

setup-hub-title = חיבור לשרת הממסר
setup-hub-address = כתובת שרת הממסר
setup-hub-required = יש להזין את כתובת שרת הממסר.
setup-hub-invalid = יש לבדוק את המבנה של הכתובת.
