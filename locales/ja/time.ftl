# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = たった今
time-minutes-ago = { $count } 分前
time-hours-ago = { $count } 時間前
time-days-ago = { $count } 日前
time-minutes-later = { $count } 分後
time-hours-later = { $count } 時間後
time-days-later = { $count } 日後
time-today = 今日
time-yesterday = 昨日
time-two-days-ago = 一昨日
time-tomorrow = 明日
time-in-two-days = 明後日

## How long something has taken so far, in little room

time-seconds = { $count }秒
time-minutes = { $count }分
time-hours = { $count }時間
time-hours-minutes = { $hours }時間{ $minutes }分
time-days = { $count }日

## Dates

# The months as the dates below have them, January first, with a space between.
time-months = 1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月
# The days of the week, Sunday first, with a space between.
time-weekdays = 日 月 火 水 木 金 土
# { $month } is one of time-months, and { $weekday } of time-weekdays.
time-month-day = { $month }{ $day }日
time-year-month = { $year }年{ $month }
time-year-month-day = { $year }年{ $month }{ $day }日
time-year-month-day-weekday = { $year }年{ $month }{ $day }日({ $weekday })
# The same in figures alone, where there is little room; { $day } may be 06.
time-month-day-figures = { $month }/{ $day }
time-year-month-day-figures = { $year }/{ $month }/{ $day }
# { $date } is time-month-day, and { $time } such as 9:05.
time-date-time = { $date } { $time }
