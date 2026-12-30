# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = baru saja
time-minutes-ago = { $count } menit lalu
time-hours-ago = { $count } jam lalu
time-days-ago = { $count } hari lalu
time-minutes-later = { $count } menit lagi
time-hours-later = { $count } jam lagi
time-days-later = { $count } hari lagi
time-today = hari ini
time-yesterday = kemarin
time-two-days-ago = 2 hari lalu
time-tomorrow = besok
time-in-two-days = lusa

## How long something has taken so far, in little room

time-seconds = { $count } dtk
time-minutes = { $count } mnt
time-hours = { $count } jam
time-hours-minutes = { $hours } jam { $minutes } mnt
time-days = { $count } hari

## Dates

time-months = Jan Feb Mar Apr Mei Jun Jul Agu Sep Okt Nov Des
time-weekdays = Min Sen Sel Rab Kam Jum Sab
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday }, { $day } { $month } { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date }, { $time }
