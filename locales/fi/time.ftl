# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = juuri äsken
time-minutes-ago = { $count ->
    [one] { $count } minuutti sitten
   *[other] { $count } minuuttia sitten
}
time-hours-ago = { $count ->
    [one] { $count } tunti sitten
   *[other] { $count } tuntia sitten
}
time-days-ago = { $count ->
    [one] { $count } päivä sitten
   *[other] { $count } päivää sitten
}
time-minutes-later = { $count } minuutin kuluttua
time-hours-later = { $count } tunnin kuluttua
time-days-later = { $count } päivän kuluttua
time-today = tänään
time-yesterday = eilen
time-two-days-ago = toissapäivänä
time-tomorrow = huomenna
time-in-two-days = ylihuomenna

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } päivä
   *[other] { $count } päivää
}

## Dates

time-months = tammik. helmik. maalisk. huhtik. toukok. kesäk. heinäk. elok. syysk. lokak. marrask. jouluk.
time-weekdays = su ma ti ke to pe la
time-month-day = { $day }. { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day }. { $month } { $year }
time-year-month-day-weekday = { $weekday } { $day }. { $month } { $year }
time-month-day-figures = { $day }.{ $month }.
time-year-month-day-figures = { $day }.{ $month }.{ $year }
time-date-time = { $date } klo { $time }
