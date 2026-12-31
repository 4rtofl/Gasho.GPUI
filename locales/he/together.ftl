# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = שרת Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] שרת עבודה אחד
    [two] 2 שרתי עבודה
   *[other] { $count } שרתי עבודה
}
together-names-senju = { $count ->
    [one] מכשיר Senju אחד
    [two] 2 מכשירי Senju
   *[other] { $count } מכשירי Senju
}
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = גרסה { $version } זמינה
# { $names }: the list above, which ends in Latin letters…
together-summary-can = אפשר לעדכן: { $names }
# …or does not.
together-summary-can-close = אפשר לעדכן: { $names }

## The dialog that asks before the updates start

together-ask-all-to = { $count ->
    [one] לעדכן פריט אחד לגרסה { $version }?
    [two] לעדכן 2 פריטים לגרסה { $version }?
   *[other] לעדכן { $count } פריטים לגרסה { $version }?
}
# Where they do not all go to one version.
together-ask-all = { $count ->
    [one] לעדכן פריט אחד?
    [two] לעדכן 2 פריטים?
   *[other] לעדכן { $count } פריטים?
}
together-ask-together = כולם מתעדכנים בו-זמנית. לא ניתן להשתמש ב-Gasho עד שהעדכון יסתיים (דקה או שתיים). הסשנים ממשיכים לפעול.
together-ask-back = מה שלא יעלה כראוי יחזור אוטומטית לגרסה הקודמת שלו.
# Only when this app is one of them.
together-ask-app-last = האפליקציה הזאת תיפתח מחדש בסוף. אם יש טקסט שעדיין לא נשלח, תופיע קודם שאלה.
# The last line of the dialog of one card's update.
together-ask-lock = לא ניתן להשתמש ב-Gasho עד שהעדכון יסתיים.
together-ask-senju = לעדכן את gasho-senju ב-"{ $name }" לגרסה { $version }?
together-ask-senju-does = מתקין את גרסה { $version }, עובר אליה ומפעיל מחדש את gasho-senju. אם זה לא יצליח, דבר לא ישתנה.
together-ask-senju-meanwhile = במהלך ההפעלה מחדש (כמה שניות), הסשנים לא יכולים לשלוט ב-Senju הזה.
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] הנחיה אחת ממתינה לשליחה. המעבר יתבצע אחרי שהיא תישלח. אם היא עדיין תמתין אחרי 5 דקות, העדכון של שרת העבודה הזה יבוטל.
    [two] 2 הנחיות ממתינות לשליחה. המעבר יתבצע אחרי שהן יישלחו. אם חלק מהן עדיין ימתינו אחרי 5 דקות, העדכון של שרת העבודה הזה יבוטל.
   *[other] { $count } הנחיות ממתינות לשליחה. המעבר יתבצע אחרי שהן יישלחו. אם חלק מהן עדיין ימתינו אחרי 5 דקות, העדכון של שרת העבודה הזה יבוטל.
}
together-ask-requests = { $count ->
    [one] בקשת הרשאה אחת ממתינה. אחרי ההפעלה מחדש לא ניתן יהיה לענות עליה מ-Gasho, ולכן יש לענות עליה במסוף או באפליקציה הרשמית.
    [two] 2 בקשות הרשאה ממתינות. אחרי ההפעלה מחדש לא ניתן יהיה לענות עליהן מ-Gasho, ולכן יש לענות עליהן במסוף או באפליקציה הרשמית.
   *[other] { $count } בקשות הרשאה ממתינות. אחרי ההפעלה מחדש לא ניתן יהיה לענות עליהן מ-Gasho, ולכן יש לענות עליהן במסוף או באפליקציה הרשמית.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = הצגת השינויים ב-GitHub
together-ask-run = עדכון

## The panel over the whole window while the updates run

together-lock-title = { $count ->
    [one] מעדכן פריט אחד
    [two] מעדכן 2 פריטים
   *[other] מעדכן { $count } פריטים
}
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = מעדכן את { $name }
# …or does not.
together-lock-title-one-close = מעדכן את { $name }
together-lock-sub = לא ניתן להשתמש ב-Gasho עד שהעדכון יסתיים. הסשנים ממשיכים לפעול.
together-lock-leaving = פותח מחדש בגרסה { $version }…
together-lock-failed = חלק מהעדכונים לגרסה { $version } נכשלו
together-lock-failed-sub = { $count ->
    [one] אחד עדיין בגרסה הקודמת
    [two] 2 עדיין בגרסה הקודמת
   *[other] { $count } עדיין בגרסה הקודמת
}
together-lock-ready = גרסה { $version } מוכנה
together-lock-ready-sub = בפתיחה מחדש יימחק טקסט שעדיין לא נשלח.
together-lock-ready-sub-files = בפתיחה מחדש יימחקו טקסט שעדיין לא נשלח ושינויים בקבצים שלא נשמרו.
together-lock-done = העדכון לגרסה { $version } הושלם
together-lock-later = אחר כך
together-lock-reopen = פתיחה מחדש
together-lock-close = סגירה

## A line of the panel: the step one update is at

together-step-starting = מתחיל את העדכון
together-step-install = מתקין את הגרסה החדשה
together-step-check = בודק שאפשר להפעיל את הגרסה החדשה
together-step-check-hub = בודק שאפשר להפעיל את הגרסה החדשה ולפתוח את מסד הנתונים
together-step-wait = ממתין לשליחת ההנחיות שבתור
together-step-drain = ממתין לסיום הפקודות שבביצוע
together-step-restart = עובר לגרסה החדשה ומפעיל מחדש
together-step-restart-hub = עובר לגרסה החדשה ומפעיל מחדש
together-step-trial = בודק את הגרסה החדשה בפעולה
# A step this version of the app does not know.
together-step-other = בתהליך
together-step-download = מוריד את גרסה { $version } ({ "\u2066" }{ $percent }%{ "\u2069" })
together-step-checking = בודק את גרסה { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = ממתין לסיום שאר העדכונים
together-step-ready = גרסה { $version } מוכנה
together-step-leaving = פותח מחדש בגרסה { $version }…
together-step-done = העדכון הושלם

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = העדכון לגרסה { $version } נכשל ({ $error }). דבר לא השתנה.
together-failed-plain = העדכון לגרסה { $version } נכשל. דבר לא השתנה.
together-rolled-back = גרסה { $from } לא עלתה, ולכן גרסה { $to } הוחזרה אוטומטית.
together-timed-out = העדכון לגרסה { $version } לא הסתיים אחרי 10 דקות, ולכן Gasho הפסיק להמתין לו.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = התחלת העדכון לגרסה { $version } נכשלה. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = גרסה { $version } זמינה עכשיו. יש לעדכן שוב.
together-not-answered = לא התקבלה תשובה.
together-gone = לא ניתן היה לעדכן אותו כי הרישום שלו בוטל.

## A Senju's card

# In its 「…」.
together-senju-update = עדכון לגרסה { $version }
together-senju-cannot = לא ניתן לעדכן אותו מ-Gasho.
