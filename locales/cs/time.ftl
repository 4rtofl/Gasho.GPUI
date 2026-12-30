# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = právě teď
time-minutes-ago = { $count ->
    [one] před { $count } minutou
    [few] před { $count } minutami
   *[other] před { $count } minutami
}
time-hours-ago = { $count ->
    [one] před { $count } hodinou
    [few] před { $count } hodinami
   *[other] před { $count } hodinami
}
time-days-ago = { $count ->
    [one] před { $count } dnem
    [few] před { $count } dny
   *[other] před { $count } dny
}
time-minutes-later = { $count ->
    [one] za { $count } minutu
    [few] za { $count } minuty
   *[other] za { $count } minut
}
time-hours-later = { $count ->
    [one] za { $count } hodinu
    [few] za { $count } hodiny
   *[other] za { $count } hodin
}
time-days-later = { $count ->
    [one] za { $count } den
    [few] za { $count } dny
   *[other] za { $count } dní
}
time-today = dnes
time-yesterday = včera
time-two-days-ago = předevčírem
time-tomorrow = zítra
time-in-two-days = pozítří

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } den
    [few] { $count } dny
   *[other] { $count } dní
}

## Dates

time-months = led úno bře dub kvě čvn čvc srp zář říj lis pro
time-weekdays = ne po út st čt pá so
time-month-day = { $day }. { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day }. { $month } { $year }
time-year-month-day-weekday = { $weekday } { $day }. { $month } { $year }
time-month-day-figures = { $day }. { $month }.
time-year-month-day-figures = { $day }. { $month }. { $year }
time-date-time = { $date } { $time }
