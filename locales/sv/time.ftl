# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = nyss
time-minutes-ago = { $count ->
    [one] för { $count } minut sedan
   *[other] för { $count } minuter sedan
}
time-hours-ago = { $count ->
    [one] för { $count } timme sedan
   *[other] för { $count } timmar sedan
}
time-days-ago = { $count ->
    [one] för { $count } dag sedan
   *[other] för { $count } dagar sedan
}
time-minutes-later = { $count ->
    [one] om { $count } minut
   *[other] om { $count } minuter
}
time-hours-later = { $count ->
    [one] om { $count } timme
   *[other] om { $count } timmar
}
time-days-later = { $count ->
    [one] om { $count } dag
   *[other] om { $count } dagar
}
time-today = i dag
time-yesterday = i går
time-two-days-ago = i förrgår
time-tomorrow = i morgon
time-in-two-days = i övermorgon

## How long something has taken so far, in little room

time-seconds = { $count } sek
time-minutes = { $count } min
time-hours = { $count } tim
time-hours-minutes = { $hours } tim { $minutes } min
time-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagar
}

## Dates

time-months = jan. feb. mars apr. maj juni juli aug. sep. okt. nov. dec.
time-weekdays = sön mån tis ons tors fre lör
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday } { $day } { $month } { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month } { $year }
time-date-time = { $date } { $time }
