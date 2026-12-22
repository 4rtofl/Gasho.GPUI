# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = щойно
time-minutes-ago = { $count ->
    [one] { $count } хвилину тому
    [few] { $count } хвилини тому
    [many] { $count } хвилин тому
   *[other] { $count } хвилин тому
}
time-hours-ago = { $count ->
    [one] { $count } годину тому
    [few] { $count } години тому
    [many] { $count } годин тому
   *[other] { $count } годин тому
}
time-days-ago = { $count ->
    [one] { $count } день тому
    [few] { $count } дні тому
    [many] { $count } днів тому
   *[other] { $count } днів тому
}
time-minutes-later = { $count ->
    [one] через { $count } хвилину
    [few] через { $count } хвилини
    [many] через { $count } хвилин
   *[other] через { $count } хвилин
}
time-hours-later = { $count ->
    [one] через { $count } годину
    [few] через { $count } години
    [many] через { $count } годин
   *[other] через { $count } годин
}
time-days-later = { $count ->
    [one] через { $count } день
    [few] через { $count } дні
    [many] через { $count } днів
   *[other] через { $count } днів
}
time-today = сьогодні
time-yesterday = вчора
time-two-days-ago = позавчора
time-tomorrow = завтра
time-in-two-days = післязавтра

## How long something has taken so far, in little room

time-seconds = { $count } с
time-minutes = { $count } хв
time-hours = { $count } год
time-hours-minutes = { $hours } год { $minutes } хв
time-days = { $count ->
    [one] { $count } день
    [few] { $count } дні
    [many] { $count } днів
   *[other] { $count } днів
}

## Dates

time-months = січ. лют. бер. квіт. трав. черв. лип. серп. вер. жовт. лист. груд.
time-weekdays = нд пн вт ср чт пт сб
time-month-day = { $day } { $month }
time-year-month = { $month } { $year } р.
time-year-month-day = { $day } { $month } { $year } р.
time-year-month-day-weekday = { $weekday }, { $day } { $month } { $year } р.
time-month-day-figures = { $day }.{ $month }
time-year-month-day-figures = { $day }.{ $month }.{ $year }
time-date-time = { $date }, { $time }
