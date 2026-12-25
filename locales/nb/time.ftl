# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = akkurat nå
time-minutes-ago = for { $count } min siden
time-hours-ago = { $count ->
    [one] for { $count } time siden
   *[other] for { $count } timer siden
}
time-days-ago = { $count ->
    [one] for { $count } dag siden
   *[other] for { $count } dager siden
}
time-minutes-later = om { $count } min
time-hours-later = { $count ->
    [one] om { $count } time
   *[other] om { $count } timer
}
time-days-later = { $count ->
    [one] om { $count } dag
   *[other] om { $count } dager
}
time-today = i dag
time-yesterday = i går
time-two-days-ago = i forgårs
time-tomorrow = i morgen
time-in-two-days = i overmorgen

## How long something has taken so far, in little room

time-seconds = { $count } sek
time-minutes = { $count } min
time-hours = { $count } t
time-hours-minutes = { $hours } t { $minutes } min
time-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dager
}

## Dates

time-months = jan. feb. mars apr. mai juni juli aug. sep. okt. nov. des.
time-weekdays = søn. man. tir. ons. tor. fre. lør.
time-month-day = { $day }. { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day }. { $month } { $year }
time-year-month-day-weekday = { $weekday } { $day }. { $month } { $year }
time-month-day-figures = { $day }.{ $month }.
time-year-month-day-figures = { $day }.{ $month }.{ $year }
time-date-time = { $date } kl. { $time }
