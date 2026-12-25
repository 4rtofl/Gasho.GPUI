# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = poco fa
time-minutes-ago = { $count ->
    [one] { $count } minuto fa
   *[other] { $count } minuti fa
}
time-hours-ago = { $count ->
    [one] { $count } ora fa
   *[other] { $count } ore fa
}
time-days-ago = { $count ->
    [one] { $count } giorno fa
   *[other] { $count } giorni fa
}
time-minutes-later = { $count ->
    [one] tra { $count } minuto
   *[other] tra { $count } minuti
}
time-hours-later = { $count ->
    [one] tra { $count } ora
   *[other] tra { $count } ore
}
time-days-later = { $count ->
    [one] tra { $count } giorno
   *[other] tra { $count } giorni
}
time-today = oggi
time-yesterday = ieri
time-two-days-ago = l’altro ieri
time-tomorrow = domani
time-in-two-days = dopodomani

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } giorno
   *[other] { $count } giorni
}

## Dates

time-months = gen feb mar apr mag giu lug ago set ott nov dic
time-weekdays = dom lun mar mer gio ven sab
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday } { $day } { $month } { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date }, { $time }
