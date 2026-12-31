# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 שעות
usage-week = שבוע
# { $model }: a model's name, such as Fable.
usage-model-week = { $model } שבועי
usage-limit = מגבלה
# The length of a limit's window, before the word limit: a window of 5 hours, of 30 days.
usage-span-minutes = { $count ->
    [one] דקה
    [two] 2 דקות
   *[other] { $count } דקות
}
usage-span-hours = { $count ->
    [one] שעה
    [two] שעתיים
   *[other] { $count } שעות
}
usage-span-days = { $count ->
    [one] יום
    [two] יומיים
   *[other] { $count } ימים
}

## The limits' names where there is room

usage-five-hour-limit = מגבלה של 5 שעות
usage-week-limit = מגבלה שבועית
usage-week-limit-all = מגבלה שבועית (כל המודלים)
# { $name }: a model, or a group of them.
usage-week-limit-of = מגבלה שבועית ({ $name })
usage-five-hour-limit-of = מגבלה של 5 שעות ({ $name })
usage-plan-limit = מגבלת שימוש
# { $span }: one of usage-week and usage-span-….
usage-span-limit = מגבלה של { $span }
# { $name }: the model it is of alone.
usage-span-limit-of = מגבלה של { $span } ({ $name })

## When a limit starts again

usage-reset-done = התאפס
usage-reset-at = מתאפס ב-{ $time }
# { $date } is time-month-day, and { $weekday } one of time-weekdays.
usage-reset-on = מתאפס ביום { $weekday }, { $date }, ב-{ $time }
# In the footer: { $time } is how long until it, such as 2:00.
usage-reset-in = בעוד { $time }
# In the footer: { $time } is a time (17:00) or a day (11/29).
usage-reset-until = עד { $time }
# How much of a week's limit's week has passed: 1 for its first day.
usage-week-day = עכשיו: יום { $day } מתוך 7

## The footer

usage-reconnecting = מתחבר מחדש…
usage-connected-tip = מחובר לשרת Gasho
usage-reconnecting-tip = מתחבר מחדש לשרת Gasho
usage-context = הקשר
# { $machine }: a working server's name.
usage-machine-memory = זיכרון { $machine }
# In place of the memory's percent, where gasho-daemon does not tell it.
usage-memory-unsupported = לא נתמך

## The details the footer opens on

usage-memory-of = הזיכרון של { $machine }
# { $used } of { $size }, such as 64,000 / 200,000.
usage-context-tokens = { $used } מתוך { $size } טוקנים
# Where the values above are from: { $when } is how long ago, such as time-minutes-ago.
usage-from-reply = נכון לתשובה האחרונה ({ $when })
usage-from-claude = נקרא מ-Claude.ai ({ $when })
usage-from-agy = נקרא מ-agy usage ({ $when })
usage-from-codex = התקבל מ-Codex ({ $when })
# { $plan }: the plan's name, such as Plus.
usage-from-codex-plan = התקבל מ-Codex, מסלול { $plan } ({ $when })
usage-offline = שרת העבודה לא מחובר. מוצגים הערכים האחרונים שהתקבלו.
usage-reading = קורא את מגבלות השימוש…
usage-reading-models = קורא את המגבלה השבועית של כל מודל…
usage-none-yet = במסלול של Claude.ai, מגבלות השימוש מופיעות אחרי התשובה הראשונה.
usage-no-plan = { "\u200F" }Claude Code בשרת העבודה הזה לא משתמש במסלול של Claude.ai, ולכן אין מגבלות שימוש.
usage-models-by-login = לא ניתן לקרוא את המגבלה השבועית של כל מודל עם ההתחברות של Claude Code בשרת העבודה הזה.
usage-models-outdated = הגרסה של gasho-daemon בשרת העבודה הזה ישנה מדי ולא יכולה לקרוא את המגבלה השבועית של כל מודל.
# { $problem }: why the limits could not be read, a sentence of its own.
usage-models-not-shown = { $problem } לא ניתן להציג את המגבלה השבועית של כל מודל.
usage-read-again = ניסיון נוסף

## While the Gasho server cannot write its records, on the devices' screen

# { $since }: how long it has been so, such as time-minutes. { $last }: when it last failed, such as time-minutes-ago.
# { $error }: what the database said.
usage-db-not-written = לא ניתן לכתוב למסד הנתונים (hub.db) כבר { $since } (הכישלון האחרון: { $last }). המסכים ממשיכים להתעדכן ואפשר להמשיך לעבוד, אבל אירועים, התראות ופעולות לא נרשמים בינתיים. במחשב של שרת Gasho, יש לבדוק את המקום הפנוי בדיסק ואם אפשר לכתוב ל-hub.db. { $error }
