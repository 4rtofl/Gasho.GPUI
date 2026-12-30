# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = zojuist
time-minutes-ago = { $count ->
    [one] { $count } minuut geleden
   *[other] { $count } minuten geleden
}
time-hours-ago = { $count } uur geleden
time-days-ago = { $count ->
    [one] { $count } dag geleden
   *[other] { $count } dagen geleden
}
time-minutes-later = { $count ->
    [one] over { $count } minuut
   *[other] over { $count } minuten
}
time-hours-later = over { $count } uur
time-days-later = { $count ->
    [one] over { $count } dag
   *[other] over { $count } dagen
}
time-today = vandaag
time-yesterday = gisteren
time-two-days-ago = eergisteren
time-tomorrow = morgen
time-in-two-days = overmorgen

## How long something has taken so far, in little room

time-seconds = { $count } sec
time-minutes = { $count } min
time-hours = { $count } uur
time-hours-minutes = { $hours } uur { $minutes } min
time-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagen
}

## Dates

time-months = jan feb mrt apr mei jun jul aug sep okt nov dec
time-weekdays = zo ma di wo do vr za
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday } { $day } { $month } { $year }
time-month-day-figures = { $day }-{ $month }
time-year-month-day-figures = { $day }-{ $month }-{ $year }
time-date-time = { $date } { $time }
