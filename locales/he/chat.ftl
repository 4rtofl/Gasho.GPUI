# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Just Chat.

## The list of the chats

chat-new-chat = צ׳אט חדש
chat-today = היום
chat-yesterday = אתמול
chat-earlier = קודם לכן
chat-none = אין עדיין צ׳אטים.
# { $name }: a working server or an agent. { $problem }: a sentence.
chat-problem-of = { "\u200F" }{ $name }: { $problem }

## In place of a chat

chat-unavailable = המסך המובנה של Just Chat לא זמין.
chat-connecting = ממתין לחיבור לשרת Gasho…
chat-missing = הצ׳אט הזה לא נמצא. ייתכן שהוא נמחק, או ששרת העבודה שלו לא מחובר.

## The first screen of a new chat

# { $agent }: such as Claude or GPT.
chat-start-with = צ׳אט עם { $agent }
chat-starting = מתחיל…
# { $server }: a working server's name. A link follows on the line: chat-change-server.
chat-runs-on = פועל ב-{ $server } ·{ " " }
chat-change-server = שינוי בהגדרות

## The chat open

chat-saving-name = שומר…
chat-rename-tip = שינוי שם
chat-delete-ends = גם הסשן יסתיים.
# { $server }: a working server's name.
chat-offline = { $server } לא מחובר. אחרי שהחיבור יחזור, אפשר יהיה להמשיך מאותה נקודה.
chat-not-started = הסשן של הצ׳אט הזה עדיין לא התחיל.
chat-start = התחלה
chat-not-reopened = הפתיחה מחדש של השיחה בצ׳אט הזה נכשלה.
chat-open-again = ניסיון נוסף
chat-start-another = התחלת צ׳אט חדש
chat-waiting-session = ממתין לסשן…
chat-reopening = פותח מחדש את השיחה…
# Tries again to keep the session with its chat in the list.
chat-keep-session = שמירת הסשן ברשימה

## Why no chat can be started

# { $server }: a working server's name.
chat-server-outdated = { "\u200F" }gasho-daemon ב-{ $server } לא יכול להתחיל צ׳אטים. יש לעדכן את gasho-daemon.
chat-server-part-stopped = { "\u200F" }Just Chat לא פועל ב-{ $server }.
# The button beside it, in the band over the page.
chat-open-plugins = פתיחת התוספים
chat-server-cannot = לא ניתן להתחיל צ׳אטים בשרת העבודה הזה.
chat-no-server = אין שרת עבודה שיכול להתחיל צ׳אט. יש לעדכן לגרסה של gasho-daemon שתומכת בצ׳אטים.
chat-daemon-cannot = הגרסה הזאת של gasho-daemon לא יכולה להתחיל צ׳אטים.
chat-part-stopped = הרכיב של Just Chat ב-daemon לא פועל.
# After an agent's name (chat-problem-of).
chat-agent-outdated = { "\u200F" }gasho-daemon בשרת העבודה הזה לא יכול להפעיל את הסוכן הזה.
chat-agent-not-installed = לא מותקן בשרת העבודה הזה.
chat-agent-logged-out = נדרשת התחברות.
chat-agent-cannot = לא ניתן להפעיל אותו בשרת העבודה הזה.
chat-agent-no-chats = { "\u200F" }gasho-daemon בשרת העבודה הזה לא תומך בצ׳אטים עם הסוכן הזה.

## What went wrong

chat-unknown-reason = הסיבה לא ידועה.
chat-no-session-id = לא התקבל מזהה סשן.
chat-session-missing = הסשן שנפתח מחדש לא נמצא.
chat-session-ended = הסשן של הצ׳אט הסתיים.
chat-session-not-ended = סיום הסשן נכשל: { $error }
chat-session-not-kept = שמירת הסשן ברשימת הצ׳אטים נכשלה: { $error }
chat-launched-not-kept = הסשן התחיל, אבל שמירתו ברשימת הצ׳אטים נכשלה: { $error }
chat-resumed-not-kept = השיחה התחדשה, אבל שמירתה ברשימת הצ׳אטים נכשלה: { $error }
# A setting of Just Chat. { $why } may be chat-value-not-saved.
chat-setting-not-kept = השמירה נכשלה: { $why }
chat-value-not-saved = שמירת הערך נכשלה.
chat-answer-unread = קריאת התשובה של Just Chat נכשלה. { $error }

## What gasho-daemon's log of operations says was done

chat-log-create = יצירת צ׳אט
chat-log-attach = שמירת הסשן של צ׳אט
chat-log-rename = שינוי שם של צ׳אט
chat-log-delete = מחיקת צ׳אט

## Just Chat's settings

chat-settings-server = שרת עבודה
chat-settings-server-note = צ׳אטים חדשים יתחילו בשרת העבודה הזה. צ׳אטים קיימים ימשיכו לפעול בשרת העבודה שבו נוצרו.
# { $server }: a working server's name.
chat-settings-offline = { $server } (לא מחובר)
