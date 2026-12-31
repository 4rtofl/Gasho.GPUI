# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = à l’instant
time-minutes-ago = { $count ->
    [one] il y a { $count } minute
   *[other] il y a { $count } minutes
}
time-hours-ago = { $count ->
    [one] il y a { $count } heure
   *[other] il y a { $count } heures
}
time-days-ago = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}
time-minutes-later = { $count ->
    [one] dans { $count } minute
   *[other] dans { $count } minutes
}
time-hours-later = { $count ->
    [one] dans { $count } heure
   *[other] dans { $count } heures
}
time-days-later = { $count ->
    [one] dans { $count } jour
   *[other] dans { $count } jours
}
time-today = aujourd’hui
time-yesterday = hier
time-two-days-ago = avant-hier
time-tomorrow = demain
time-in-two-days = après-demain

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } jour
   *[other] { $count } jours
}

## Dates

time-months = janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc.
time-weekdays = dim. lun. mar. mer. jeu. ven. sam.
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday } { $day } { $month } { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date } à { $time }
