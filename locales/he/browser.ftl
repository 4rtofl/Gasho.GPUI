# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = פתיחת IntegratedBrowser
browser-close = סגירת IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = כרטיסייה חדשה
browser-close-tab = סגירת הכרטיסייה
browser-widen = הרחבה על פני השיחה
browser-put-beside = החזרה לצד השיחה
browser-go-forward = קדימה
browser-stop-loading = עצירה
browser-more-actions = עוד
browser-address-hint = כתובת URL או מספר פורט

## The menu

browser-page-width = רוחב הדף
browser-width-of-panel = רוחב הלוח
browser-width-of-tablet = טאבלט
browser-width-of-phone = טלפון
browser-open-in-default = פתיחה בדפדפן ברירת המחדל
browser-clear-site-data = מחיקת קובצי cookie ונתונים שמורים

## The pages offered

browser-ports = פורטים בשימוש
browser-ports-of = פורטים בשימוש ב-{ $server }
browser-recent-pages = דפים אחרונים

## Why there is no page

browser-starting = הדפדפן נפתח…
browser-not-opened = לא ניתן היה לפתוח את הדפדפן
browser-no-chromium = { "\u200F" }Chromium לא מותקן
browser-needs-chromium = כדי להשתמש בדפדפן, צריך להוריד את Chromium אל { $server }.
browser-fetch-chromium = הורדת Chromium
browser-fetching-chromium = { "\u200F" }Chromium בהורדה
browser-unreachable = אין אפשרות להתחבר אל { $place }
browser-port-unused = אין ב-{ $server } תוכנה שמאזינה לפורט הזה.
browser-open-place = פתיחת { $place }
browser-reconnecting = מתבצע חיבור מחדש לשרת Gasho…
browser-server-unknown = אין מידע על שרת העבודה הזה.
browser-old-daemon = { "\u200F" }gasho-daemon בשרת העבודה הזה ישן מדי ולא יכול לפתוח דפדפן. יש לעדכן את gasho-daemon.
browser-session-gone = הסשן הזה לא נמצא בשרת העבודה.

## Errors

browser-only-web = אפשר לפתוח רק כתובות http ו-https.
browser-address-unreadable = אי אפשר לקרוא את הכתובת הזו.
browser-address-too-long = הכתובת הזו ארוכה מדי.
browser-not-copied = ההעתקה נכשלה. { $error }
browser-copied-in-part = הטקסט שנבחר ארוך, ולכן הועתקו רק 100,000 התווים הראשונים.
browser-paste-too-long = הטקסט להדבקה ארוך מדי (עד { "\u2066" }64 KB{ "\u2069" }).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] מוצגת רק האפשרות הראשונה
    [two] מוצגות רק שתי האפשרויות הראשונות
   *[other] מוצגות רק { $count } האפשרויות הראשונות
}

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = למחוק קובצי cookie ונתונים שמורים?
browser-data-note = תתבצע התנתקות מהאתרים שנפתחו בדפדפן של הסשן "{ $session }".
browser-data-clear-now = מחיקה
browser-data-clearing = מתבצעת מחיקה…
browser-data-not-open = הדפדפן לא פתוח.
