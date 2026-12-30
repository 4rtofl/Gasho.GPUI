# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = פתיחת IntegratedBrowser
browser-close = סגירת IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = פתיחת IntegratedBrowser (השליטה אצל { $agent })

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

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

browser-comment-add = הוספת תגובה
browser-comment-end = סיום (Esc)
browser-comment-hint = כתיבת תגובה
browser-comment-post-now = פרסום מיידי
browser-comment-post = פרסום
browser-comment-put = הוספה
browser-comment-delete = מחיקה
browser-comment-maybe-sent = ייתכן שלא נשלחה
browser-comments-show = הצגת רשימת התגובות
browser-comments-hide = סגירת רשימת התגובות
browser-comments-post-all = פרסום כל התגובות
browser-comments-post-all-now = פרסום הכול
browser-comments-count = { $count ->
    [one] תגובה אחת
    [two] 2 תגובות
   *[other] { $count } תגובות
}
browser-comments-none = אין תגובות.
browser-comments-not-sent = שליחת התגובות נכשלה
browser-comments-not-sent-why = שליחת התגובות נכשלה. { $why }
browser-session-takes-none = לא ניתן לשלוח כרגע לסשן הזה.
browser-comments-answer-first = יש לענות קודם על השאלה או על בקשת ההרשאה, ואז לפרסם.
browser-comments-too-long = ניתן לשלוח עד { $max } תווים בבת אחת. יש להסיר תגובות או לקצר אותן.
browser-comment-post-now-not-kept = שמירת ההגדרה "פרסום מיידי" נכשלה. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = צירוף צילום מסך לשיחה
browser-console-attach = צירוף לשיחה
browser-console-errors = { $count ->
    [one] מסוף (שגיאה אחת)
    [two] מסוף (2 שגיאות)
   *[other] מסוף ({ $count } שגיאות)
}
browser-console-empty = עדיין אין כאן כלום.

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = השליטה אצל { $agent }
browser-agent-held = השליטה אצלך. { $agent } בהמתנה
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = לקיחת השליטה
# The button beside browser-agent-held.
browser-agent-give = החזרת השליטה ל-{ $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = הצבעה על "{ $name }"
browser-cursor-click-of = לחיצה על "{ $name }"
browser-cursor-click = לחיצה
browser-cursor-type-of = הקלדה ב-"{ $name }"
browser-cursor-type = הקלדה
browser-cursor-key-of = הקשה על מקש ב-"{ $name }"
browser-cursor-key = הקשה על מקש
browser-cursor-scroll-of = גלילה של "{ $name }"
browser-cursor-scroll = גלילה
browser-cursor-navigate-of = פתיחת "{ $name }"
browser-cursor-navigate = פתיחת דף
browser-cursor-read-of = קריאת "{ $name }"
browser-cursor-read = קריאת הדף
browser-cursor-console-of = קריאת המסוף של "{ $name }"
browser-cursor-console = קריאת המסוף
browser-cursor-screenshot-of = צילום של "{ $name }"
browser-cursor-screenshot = צילום המסך

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = הרשאה לדפדפן
browser-ask = שליטה ב-{ $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = פתיחת { $site } בדפדפן ושליטה בו עד סוף הסשן הזה

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = למחוק קובצי cookie ונתונים שמורים?
browser-data-note = תתבצע התנתקות מהאתרים שנפתחו בדפדפן של הסשן "{ $session }".
browser-data-clear-now = מחיקה
browser-data-clearing = מתבצעת מחיקה…
browser-data-not-open = הדפדפן לא פתוח.
