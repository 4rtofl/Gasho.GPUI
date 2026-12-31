# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = только что
time-minutes-ago = { $count ->
    [one] { $count } минуту назад
    [few] { $count } минуты назад
    [many] { $count } минут назад
   *[other] { $count } минут назад
}
time-hours-ago = { $count ->
    [one] { $count } час назад
    [few] { $count } часа назад
    [many] { $count } часов назад
   *[other] { $count } часов назад
}
time-days-ago = { $count ->
    [one] { $count } день назад
    [few] { $count } дня назад
    [many] { $count } дней назад
   *[other] { $count } дней назад
}
time-minutes-later = { $count ->
    [one] через { $count } минуту
    [few] через { $count } минуты
    [many] через { $count } минут
   *[other] через { $count } минут
}
time-hours-later = { $count ->
    [one] через { $count } час
    [few] через { $count } часа
    [many] через { $count } часов
   *[other] через { $count } часов
}
time-days-later = { $count ->
    [one] через { $count } день
    [few] через { $count } дня
    [many] через { $count } дней
   *[other] через { $count } дней
}
time-today = сегодня
time-yesterday = вчера
time-two-days-ago = позавчера
time-tomorrow = завтра
time-in-two-days = послезавтра

## How long something has taken so far, in little room

time-seconds = { $count } с
time-minutes = { $count } мин
time-hours = { $count } ч
time-hours-minutes = { $hours } ч { $minutes } мин
time-days = { $count ->
    [one] { $count } день
    [few] { $count } дня
    [many] { $count } дней
   *[other] { $count } дней
}

## Dates

time-months = янв. февр. мар. апр. мая июн. июл. авг. сент. окт. нояб. дек.
time-weekdays = вс пн вт ср чт пт сб
time-month-day = { $day } { $month }
time-year-month = { $month } { $year } г.
time-year-month-day = { $day } { $month } { $year } г.
time-year-month-day-weekday = { $weekday }, { $day } { $month } { $year } г.
time-month-day-figures = { $day }.{ $month }
time-year-month-day-figures = { $day }.{ $month }.{ $year }
time-date-time = { $date }, { $time }
