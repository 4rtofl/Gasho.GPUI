# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = עכשיו
time-minutes-ago = { $count ->
    [one] לפני דקה
    [two] לפני 2 דקות
   *[other] לפני { $count } דקות
}
time-hours-ago = { $count ->
    [one] לפני שעה
    [two] לפני שעתיים
   *[other] לפני { $count } שעות
}
time-days-ago = { $count ->
    [one] לפני יום
    [two] לפני יומיים
   *[other] לפני { $count } ימים
}
time-minutes-later = { $count ->
    [one] בעוד דקה
    [two] בעוד 2 דקות
   *[other] בעוד { $count } דקות
}
time-hours-later = { $count ->
    [one] בעוד שעה
    [two] בעוד שעתיים
   *[other] בעוד { $count } שעות
}
time-days-later = { $count ->
    [one] בעוד יום
    [two] בעוד יומיים
   *[other] בעוד { $count } ימים
}
time-today = היום
time-yesterday = אתמול
time-two-days-ago = שלשום
time-tomorrow = מחר
time-in-two-days = מחרתיים

## How long something has taken so far, in little room

time-seconds = { $count } שנ׳
time-minutes = { $count } דק׳
time-hours = { $count } שע׳
time-hours-minutes = { $hours } שע׳ { $minutes } דק׳
time-days = { $count ->
    [one] יום אחד
    [two] יומיים
   *[other] { $count } ימים
}

## Dates

# The months as the dates below have them, January first, with a space between.
time-months = ינו׳ פבר׳ מרץ אפר׳ מאי יוני יולי אוג׳ ספט׳ אוק׳ נוב׳ דצמ׳
# The days of the week, Sunday first, with a space between.
time-weekdays = א׳ ב׳ ג׳ ד׳ ה׳ ו׳ שבת
# { $month } is one of time-months, and { $weekday } of time-weekdays.
time-month-day = { $day } ב{ $month }
time-year-month = { "\u200F" }{ $month } { $year }
time-year-month-day = { $day } ב{ $month } { $year }
time-year-month-day-weekday = { $weekday }, { $day } ב{ $month } { $year }
# { $date } is time-month-day, and { $time } such as 9:05.
time-month-day-figures = { "\u200F" }{ "\u2066" }{ $day }.{ $month }{ "\u2069" }
time-year-month-day-figures = { "\u200F" }{ "\u2066" }{ $day }.{ $month }.{ $year }{ "\u2069" }
time-date-time = { "\u200F" }{ $date }, { $time }
