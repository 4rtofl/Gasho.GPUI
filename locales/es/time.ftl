# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = ahora mismo
time-minutes-ago = { $count ->
    [one] hace { $count } minuto
   *[other] hace { $count } minutos
}
time-hours-ago = { $count ->
    [one] hace { $count } hora
   *[other] hace { $count } horas
}
time-days-ago = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
}
time-minutes-later = { $count ->
    [one] en { $count } minuto
   *[other] en { $count } minutos
}
time-hours-later = { $count ->
    [one] en { $count } hora
   *[other] en { $count } horas
}
time-days-later = { $count ->
    [one] en { $count } día
   *[other] en { $count } días
}
time-today = hoy
time-yesterday = ayer
time-two-days-ago = anteayer
time-tomorrow = mañana
time-in-two-days = pasado mañana

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } día
   *[other] { $count } días
}

## Dates

time-months = ene feb mar abr may jun jul ago sept oct nov dic
time-weekdays = dom lun mar mié jue vie sáb
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday }, { $day } { $month } { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date }, { $time }
