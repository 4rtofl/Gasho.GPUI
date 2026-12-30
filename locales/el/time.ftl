# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = μόλις τώρα
time-minutes-ago = { $count ->
    [one] πριν από { $count } λεπτό
   *[other] πριν από { $count } λεπτά
}
time-hours-ago = { $count ->
    [one] πριν από { $count } ώρα
   *[other] πριν από { $count } ώρες
}
time-days-ago = { $count ->
    [one] πριν από { $count } ημέρα
   *[other] πριν από { $count } ημέρες
}
time-minutes-later = { $count ->
    [one] σε { $count } λεπτό
   *[other] σε { $count } λεπτά
}
time-hours-later = { $count ->
    [one] σε { $count } ώρα
   *[other] σε { $count } ώρες
}
time-days-later = { $count ->
    [one] σε { $count } ημέρα
   *[other] σε { $count } ημέρες
}
time-today = σήμερα
time-yesterday = χθες
time-two-days-ago = προχθές
time-tomorrow = αύριο
time-in-two-days = μεθαύριο

## How long something has taken so far, in little room

time-seconds = { $count } δευτ.
time-minutes = { $count } λεπ.
time-hours = { $count } ώρ.
time-hours-minutes = { $hours } ώρ. { $minutes } λεπ.
time-days = { $count ->
    [one] { $count } ημέρα
   *[other] { $count } ημέρες
}

## Dates

time-months = Ιαν Φεβ Μαρ Απρ Μαΐ Ιουν Ιουλ Αυγ Σεπ Οκτ Νοε Δεκ
time-weekdays = Κυρ Δευ Τρί Τετ Πέμ Παρ Σάβ
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday }, { $day } { $month } { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date }, { $time }
