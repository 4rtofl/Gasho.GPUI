# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = vừa xong
time-minutes-ago = { $count } phút trước
time-hours-ago = { $count } giờ trước
time-days-ago = { $count } ngày trước
time-minutes-later = sau { $count } phút
time-hours-later = sau { $count } giờ
time-days-later = sau { $count } ngày
time-today = hôm nay
time-yesterday = hôm qua
time-two-days-ago = 2 ngày trước
time-tomorrow = ngày mai
time-in-two-days = sau 2 ngày

## How long something has taken so far, in little room

time-seconds = { $count } giây
time-minutes = { $count } phút
time-hours = { $count } giờ
time-hours-minutes = { $hours } giờ { $minutes } phút
time-days = { $count } ngày

## Dates

time-months = thg 1 thg 2 thg 3 thg 4 thg 5 thg 6 thg 7 thg 8 thg 9 thg 10 thg 11 thg 12
time-weekdays = CN T2 T3 T4 T5 T6 T7
time-month-day = { $day } { $month }
time-year-month = { $month }, { $year }
time-year-month-day = { $day } { $month }, { $year }
time-year-month-day-weekday = { $weekday }, { $day } { $month }, { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date }, { $time }
