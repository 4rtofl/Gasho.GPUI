# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = az önce
time-minutes-ago = { $count } dakika önce
time-hours-ago = { $count } saat önce
time-days-ago = { $count } gün önce
time-minutes-later = { $count } dakika sonra
time-hours-later = { $count } saat sonra
time-days-later = { $count } gün sonra
time-today = bugün
time-yesterday = dün
time-two-days-ago = 2 gün önce
time-tomorrow = yarın
time-in-two-days = 2 gün sonra

## How long something has taken so far, in little room

time-seconds = { $count } sn
time-minutes = { $count } dk
time-hours = { $count } sa
time-hours-minutes = { $hours } sa { $minutes } dk
time-days = { $count } gün

## Dates

time-months = Oca Şub Mar Nis May Haz Tem Ağu Eyl Eki Kas Ara
time-weekdays = Paz Pzt Sal Çar Per Cum Cmt
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $day } { $month } { $year } { $weekday }
time-month-day-figures = { $day }.{ $month }
time-year-month-day-figures = { $day }.{ $month }.{ $year }
time-date-time = { $date } { $time }
