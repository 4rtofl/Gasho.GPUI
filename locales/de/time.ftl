# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = gerade eben
time-minutes-ago = { $count ->
    [one] vor { $count } Minute
   *[other] vor { $count } Minuten
}
time-hours-ago = { $count ->
    [one] vor { $count } Stunde
   *[other] vor { $count } Stunden
}
time-days-ago = { $count ->
    [one] vor { $count } Tag
   *[other] vor { $count } Tagen
}
time-minutes-later = { $count ->
    [one] in { $count } Minute
   *[other] in { $count } Minuten
}
time-hours-later = { $count ->
    [one] in { $count } Stunde
   *[other] in { $count } Stunden
}
time-days-later = { $count ->
    [one] in { $count } Tag
   *[other] in { $count } Tagen
}
time-today = heute
time-yesterday = gestern
time-two-days-ago = vorgestern
time-tomorrow = morgen
time-in-two-days = übermorgen

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } Tag
   *[other] { $count } Tage
}

## Dates

time-months = Jan. Feb. März Apr. Mai Juni Juli Aug. Sept. Okt. Nov. Dez.
time-weekdays = So Mo Di Mi Do Fr Sa
time-month-day = { $day }. { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day }. { $month } { $year }
time-year-month-day-weekday = { $weekday }, { $day }. { $month } { $year }
time-month-day-figures = { $day }.{ $month }.
time-year-month-day-figures = { $day }.{ $month }.{ $year }
time-date-time = { $date }, { $time }
