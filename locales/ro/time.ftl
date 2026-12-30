# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = chiar acum
time-minutes-ago = { $count ->
    [one] acum { $count } minut
    [few] acum { $count } minute
   *[other] acum { $count } de minute
}
time-hours-ago = { $count ->
    [one] acum { $count } oră
    [few] acum { $count } ore
   *[other] acum { $count } de ore
}
time-days-ago = { $count ->
    [one] acum { $count } zi
    [few] acum { $count } zile
   *[other] acum { $count } de zile
}
time-minutes-later = { $count ->
    [one] peste { $count } minut
    [few] peste { $count } minute
   *[other] peste { $count } de minute
}
time-hours-later = { $count ->
    [one] peste { $count } oră
    [few] peste { $count } ore
   *[other] peste { $count } de ore
}
time-days-later = { $count ->
    [one] peste { $count } zi
    [few] peste { $count } zile
   *[other] peste { $count } de zile
}
time-today = azi
time-yesterday = ieri
time-two-days-ago = alaltăieri
time-tomorrow = mâine
time-in-two-days = poimâine

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } zi
    [few] { $count } zile
   *[other] { $count } de zile
}

## Dates

time-months = ian. feb. mar. apr. mai iun. iul. aug. sept. oct. nov. dec.
time-weekdays = du. lu. ma. mi. joi vi. sâ.
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday }, { $day } { $month } { $year }
time-month-day-figures = { $day }.{ $month }
time-year-month-day-figures = { $day }.{ $month }.{ $year }
time-date-time = { $date }, { $time }
