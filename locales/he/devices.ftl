# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = מכשירים
# The headings over the cards of the working servers and over the list of the browsers.
devices-machines = שרתי עבודה
devices-browsers = דפדפנים
# The ＋ buttons beside those two headings, under the pointer.
devices-add-machine = רישום שרת עבודה
devices-add-browser = רישום דפדפן
devices-shown-once-connected = יוצג אחרי החיבור לשרת Gasho.
devices-no-machines = אין עדיין שרתי עבודה
devices-no-senju = אין עדיין Senju

## The sentence at the top, and what it offers

devices-see-changes = הצגת השינויים
devices-update-all = עדכון הכול ({ $count })
# { $index }: the place among { $total } of the one updated now.
devices-updating-all = מעדכן ({ "\u2066" }{ $index }/{ $total }{ "\u2069" })
# { $name }: the Gasho server or a working server, and { $step }: one of the steps of an update below.
devices-updating-step = { "\u200F" }{ $name }: { $step }
devices-updating-to = מעדכן לגרסה { $version }
# { $name }: a working server's.
devices-lost-machine = אין תקשורת עם { $name }
# For a name that ends in a Latin letter or a digit.
devices-lost-machine-latin = אין תקשורת עם { $name }
devices-lost-machine-since = הוא הופעל מחדש לפני יותר משתי דקות
devices-lost-hub = אין תקשורת עם שרת Gasho
devices-lost-hub-since = הוא הופעל מחדש לפני יותר משתי דקות
devices-offline = אין חיבור לשרת Gasho
devices-offline-note = המצב הנוכחי יוצג אחרי שהחיבור יחזור
devices-some-not-updated = חלק מהעדכונים נכשלו
devices-some-not-updated-to = חלק מהעדכונים לגרסה { $version } נכשלו
devices-still-previous = { $count ->
    [one] אחד עדיין בגרסה הקודמת
    [two] 2 עדיין בגרסה הקודמת
   *[other] { $count } עדיין בגרסה הקודמת
}
devices-not-logged-in = נדרשת התחברות ל-{ $agent }
devices-not-logged-in-note = ב-{ $machine } לא ניתן להשתמש ב-{ $agent }
devices-db-failing = שרת Gasho לא מצליח לכתוב למסד הנתונים שלו
devices-db-failing-note = בינתיים, אירועים, התראות ופעולות לא נרשמים
devices-checking = בודק אם יש גרסאות חדשות
devices-update-out = גרסה { $version } זמינה
# { $names }: "Gasho server · 2 working servers", or one of the two.
devices-can-update = אפשר לעדכן: { $names }
devices-update-by-command = עדכון בפקודה במחשב עצמו: { $names }
devices-machine-count = { $count ->
    [one] שרת עבודה אחד
    [two] 2 שרתי עבודה
   *[other] { $count } שרתי עבודה
}
devices-updated-to = העדכון לגרסה { $version } הושלם
devices-does-not-check = שרת Gasho הזה לא בודק אם יש גרסאות חדשות
devices-check-failed = הבדיקה אם יש גרסאות חדשות נכשלה
devices-latest-unknown = עדיין לא ידוע אם יש גרסאות חדשות
devices-all-latest = הכול מעודכן
# { $ago }: how long ago, such as 5 minutes ago.
devices-checked = נבדק { $ago }
# The button that checks, under the pointer.
devices-check-now = בדיקה עכשיו

## The steps of an update

devices-step-install = מתקין את הגרסה החדשה
devices-step-check = בודק שאפשר להפעיל את הגרסה החדשה
devices-step-wait = ממתין לשליחת ההנחיות שבתור
devices-step-restart = עובר לגרסה החדשה ומפעיל מחדש
devices-step-trial = בודק את הגרסה החדשה בפעולה
devices-step-unknown = בתהליך
devices-hub-step-check = בודק שאפשר להפעיל את הגרסה החדשה ולפתוח את מסד הנתונים
devices-hub-step-drain = ממתין לסיום הפקודות שבביצוע
devices-hub-step-restart = עובר לגרסה החדשה ומפעיל מחדש
devices-hub-step-trial = בודק את הגרסה החדשה בפעולה (בערך דקה; אם היא לא תעלה, הגרסה הקודמת תחזור אוטומטית)
devices-trial = בודק את הגרסה החדשה בפעולה (אם היא לא תעלה, הגרסה הקודמת תחזור אוטומטית)
# { $length }: devices-minutes or devices-seconds.
devices-trial-for = בודק את הגרסה החדשה בפעולה (בערך { $length }; אם היא לא תעלה, הגרסה הקודמת תחזור אוטומטית)
devices-minutes = { $count ->
    [one] דקה אחת
    [two] 2 דקות
   *[other] { $count } דקות
}
devices-seconds = { $count ->
    [one] שנייה אחת
    [two] 2 שניות
   *[other] { $count } שניות
}

## The cards

devices-hub-version-unknown = { "\u200F" }gasho-hub · גרסה לא ידועה
# After "Connected · ".
devices-version-unknown = גרסה לא ידועה
devices-not-connected-yet = עדיין לא התחבר
devices-this-device = המכשיר הזה
# When a browser was last connected, under the pointer.
devices-last-seen = החיבור האחרון
# 「すべて更新」 updates it after the one it updates now.
devices-queued = בתור

## What a card says when something is to be done about it

devices-lost-machine-note = הוא הופעל מחדש לפני יותר משתי דקות, ועדיין אין איתו תקשורת. יש לבדוק את הלוג של שרת העבודה.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = הוא הופעל מחדש לפני יותר משתי דקות, ועדיין אין איתו תקשורת. יש לבדוק את הלוג במחשב של שרת Gasho.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
# Over the command that installs gasho-daemon.
devices-machine-install = לא ניתן לעדכן את הגרסה הזאת מ-Gasho. אחרי עדכון אחד בפקודה הזאת, אפשר יהיה לעדכן מ-Gasho.
devices-machine-install-to = לא ניתן לעדכן את הגרסה הזאת לגרסה { $version } מ-Gasho. אחרי עדכון אחד בפקודה הזאת, אפשר יהיה לעדכן מ-Gasho.
# Over the command that installs gasho-hub.
devices-hub-install = לא ניתן לעדכן את הגרסה הזאת מ-Gasho. אחרי הרצה אחת של הפקודה הזאת, אפשר יהיה לעדכן מ-Gasho.
devices-cannot-update = לא ניתן לעדכן אותו מ-Gasho.
devices-update-failed = העדכון לגרסה { $version } נכשל ({ $ago }). דבר לא השתנה.
devices-rolled-back = גרסה { $from } לא עלתה, ולכן גרסה { $to } הוחזרה אוטומטית ({ $ago }).
# { $elapsed }: how long, such as 1 hr 30 min.
devices-db-failed = לא ניתן לכתוב למסד הנתונים (hub.db) כבר { $elapsed } (הכישלון האחרון: { $ago }). המסכים ממשיכים להתעדכן ואפשר להמשיך לעבוד, אבל אירועים, התראות ופעולות לא נרשמים בינתיים. במחשב של שרת Gasho, יש לבדוק את המקום הפנוי בדיסק ואם אפשר לכתוב ל-hub.db.
devices-codex-old = גרסה ישנה מ-{ $version }, הגרסה שנבדקה עם Gasho
devices-agy-missing = { "\u200F" }agy לא נמצא (יש להוסיף אותו ל-PATH, או להגדיר את הנתיב שלו ב-GASHO_AGY_BIN)
devices-agy-needs-hub = כדי להשתמש בו, יש לעדכן את שרת Gasho לגרסה { $version } ומעלה

## The menu of a card

devices-menu-update = עדכון לגרסה { $version }
devices-menu-revert = חזרה לגרסה { $version }
devices-unregister = ביטול הרישום

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = לעדכן את gasho-daemon ב-"{ $name }" לגרסה { $version }?
devices-revert-machine-title = להחזיר את gasho-daemon ב-"{ $name }" לגרסה { $version }?
devices-update-hub-title = לעדכן את שרת Gasho לגרסה { $version }?
devices-revert-hub-title = להחזיר את שרת Gasho לגרסה { $version }?
devices-update-all-title = { $count ->
    [one] לעדכן פריט אחד?
    [two] לעדכן 2 פריטים?
   *[other] לעדכן { $count } פריטים?
}
# { $version }: the one all of them go to.
devices-update-all-title-to = { $count ->
    [one] לעדכן פריט אחד לגרסה { $version }?
    [two] לעדכן 2 פריטים לגרסה { $version }?
   *[other] לעדכן { $count } פריטים לגרסה { $version }?
}
devices-update-run = עדכון
devices-revert-run = חזרה לגרסה
devices-update-starting = מתחיל…
devices-changes-since = הצגת השינויים מאז { $version } ב-GitHub
devices-changes-tip = הצגת השינויים ב-GitHub
# { $version } is already on the machine.
devices-machine-switches = עובר לגרסה { $version }, שכבר מותקנת, ומפעיל מחדש את gasho-daemon.
devices-machine-installs = מתקין את גרסה { $version }, בודק שאפשר להפעיל אותה, ואז עובר אליה ומפעיל מחדש את gasho-daemon. אם זה לא יצליח, דבר לא ישתנה.
devices-machine-restart = הסשנים ממשיכים לפעול. במהלך ההפעלה מחדש (כ-10 שניות), Gasho לא מקבל מידע משרת העבודה הזה.
# { $length }: devices-minutes or devices-seconds.
devices-machine-goes-back = אם הגרסה החדשה לא תעלה כראוי (תיעצר תוך { $length }), הגרסה הקודמת תחזור אוטומטית.
devices-inputs-wait = { $count ->
    [one] הנחיה אחת ממתינה לשליחה. המעבר יתבצע אחרי שהיא תישלח. אם היא עדיין תמתין אחרי 5 דקות, העדכון יבוטל.
    [two] 2 הנחיות ממתינות לשליחה. המעבר יתבצע אחרי שהן יישלחו. אם חלק מהן עדיין ימתינו אחרי 5 דקות, העדכון יבוטל.
   *[other] { $count } הנחיות ממתינות לשליחה. המעבר יתבצע אחרי שהן יישלחו. אם חלק מהן עדיין ימתינו אחרי 5 דקות, העדכון יבוטל.
}
# As devices-inputs-wait, of one of the working servers 「すべて更新」 updates.
devices-inputs-wait-one = { $count ->
    [one] הנחיה אחת ממתינה לשליחה. המעבר יתבצע אחרי שהיא תישלח. אם היא עדיין תמתין אחרי 5 דקות, העדכון של שרת העבודה הזה יבוטל.
    [two] 2 הנחיות ממתינות לשליחה. המעבר יתבצע אחרי שהן יישלחו. אם חלק מהן עדיין ימתינו אחרי 5 דקות, העדכון של שרת העבודה הזה יבוטל.
   *[other] { $count } הנחיות ממתינות לשליחה. המעבר יתבצע אחרי שהן יישלחו. אם חלק מהן עדיין ימתינו אחרי 5 דקות, העדכון של שרת העבודה הזה יבוטל.
}
devices-requests-wait = { $count ->
    [one] בקשת הרשאה אחת ממתינה. אחרי ההפעלה מחדש לא ניתן יהיה לענות עליה מ-Gasho, ולכן יש לענות עליה במסוף או באפליקציה הרשמית.
    [two] 2 בקשות הרשאה ממתינות. אחרי ההפעלה מחדש לא ניתן יהיה לענות עליהן מ-Gasho, ולכן יש לענות עליהן במסוף או באפליקציה הרשמית.
   *[other] { $count } בקשות הרשאה ממתינות. אחרי ההפעלה מחדש לא ניתן יהיה לענות עליהן מ-Gasho, ולכן יש לענות עליהן במסוף או באפליקציה הרשמית.
}
devices-hub-switches = עובר לגרסה { $version }, שכבר מותקנת, ומפעיל מחדש את שרת Gasho.
devices-hub-installs = מתקין את גרסה { $version }, בודק שאפשר להפעיל אותה ולפתוח את מסד הנתונים (בעותק שלו), ואז עובר אליה ומפעיל מחדש את שרת Gasho. אם זה לא יצליח, דבר לא ישתנה.
devices-hub-drains = לפני ההפעלה מחדש, השרת ממתין לסיום הפקודות שבביצוע (שליחה לסשן, התחלת סשן, הוספת תוסף ועוד). בינתיים הוא לא מקבל פקודות חדשות, ואם הפקודות שבביצוע לא יסתיימו תוך 2 דקות, העדכון יבוטל.
devices-hub-restart = במהלך ההפעלה מחדש (כמה שניות) לא ניתן להתחבר ל-Gasho. הסשנים ממשיכים לפעול בשרתי העבודה.
devices-hub-goes-back = אם הגרסה החדשה לא תעלה כראוי (תיעצר תוך דקה), הגרסה הקודמת תחזור אוטומטית.
devices-hub-reloads = דפים פתוחים ייטענו מחדש עם המסכים החדשים אחרי שהחיבור יחזור. בדף שיש בו טיוטה שלא נשלחה בתיבת ההודעה, תופיע שאלה לפני הטעינה מחדש.
devices-update-all-note = העדכונים מתבצעים מלמעלה למטה. הסשנים לא נעצרים. אם עוזבים את המסך הזה, השאר לא יתעדכנו.

## Why an update did not go

devices-already-starting = העדכון כבר מתחיל
devices-start-unconfirmed = לא ניתן היה לוודא שהעדכון התחיל.
devices-start-failed = התחלת העדכון נכשלה.
# Before ": " and the reason.
devices-start-failed-why = התחלת העדכון נכשלה
# { $why }: a sentence, such as common-result-lost.
devices-not-started = התחלת העדכון לגרסה { $version } נכשלה. { $why }
devices-gave-up = העדכון לגרסה { $version } לא הסתיים אחרי 10 דקות, ולכן השאר המשיכו בלי להמתין לו.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = משנה את השם שמופיע ברשימת המכשירים ובסרגל הצד. אותו שם מופיע בכל המכשירים.
devices-rename-note = משנה את השם שמופיע ברשימת המכשירים. אותו שם מופיע בכל המכשירים.
devices-unregistering = מבטל את הרישום…
devices-unregister-this-title = לבטל את הרישום של המכשיר הזה?
devices-unregister-this-note = זה המכשיר שנמצא עכשיו בשימוש ("{ $name }"). אחרי הביטול יופיע מסך הרישום, ולא ניתן יהיה להשתמש כאן ב-Gasho עד לרישום מחדש.
# { $device }: devices-named.
devices-unregister-title = לבטל את הרישום של { $device }?
devices-unregister-note = לא ניתן יהיה להשתמש בו עד לרישום מחדש.
# In a sentence. { $kind }: devices-kind-machine, devices-kind-browser or Senju.
devices-named = { "\u200F" }{ $kind } "{ $name }"
devices-kind-machine = שרת העבודה
devices-kind-browser = הדפדפן

## Registering a device (src/ui/devices/register.rs)

devices-register-title = רישום מכשיר
devices-tab-browser = דפדפן
devices-tab-machine = שרת עבודה
devices-code-new = קבלת קוד
devices-code-issuing = מקבל קוד…
devices-code-failed = קבלת הקוד נכשלה.
# { $time }: such as 9:05.
devices-code-left = נותרו { $time }
devices-code-expired = פג תוקף
devices-code-again = קבלת קוד חדש
devices-register-browser = יש לפתוח את Gasho במכשיר החדש ולהזין את הקוד הזה.
devices-register-machine = יש להריץ את הפקודה הזאת במחשב שרוצים לרשום.
# The button beside the code, under the pointer.
devices-register-copy = העתקת קוד הרישום

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] { "\u200F" }Claude Code נסגר בשיחה אחת. אפשר לפתוח אותה מחדש ב-Gasho, מתוך השיחות הקודמות שמימין לכרטיסיות.
    [two] { "\u200F" }Claude Code נסגר ב-2 שיחות. אפשר לפתוח אותן מחדש ב-Gasho, מתוך השיחות הקודמות שמימין לכרטיסיות.
   *[other] { "\u200F" }Claude Code נסגר ב-{ $count } שיחות. אפשר לפתוח אותן מחדש ב-Gasho, מתוך השיחות הקודמות שמימין לכרטיסיות.
}
