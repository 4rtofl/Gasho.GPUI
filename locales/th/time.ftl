# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = เมื่อสักครู่
time-minutes-ago = { $count } นาทีที่แล้ว
time-hours-ago = { $count } ชั่วโมงที่แล้ว
time-days-ago = { $count } วันที่แล้ว
time-minutes-later = อีก { $count } นาที
time-hours-later = อีก { $count } ชั่วโมง
time-days-later = อีก { $count } วัน
time-today = วันนี้
time-yesterday = เมื่อวาน
time-two-days-ago = เมื่อวานซืน
time-tomorrow = พรุ่งนี้
time-in-two-days = มะรืนนี้

## How long something has taken so far, in little room

time-seconds = { $count } วิ
time-minutes = { $count } นาที
time-hours = { $count } ชม.
time-hours-minutes = { $hours } ชม. { $minutes } นาที
time-days = { $count } วัน

## Dates

time-months = ม.ค. ก.พ. มี.ค. เม.ย. พ.ค. มิ.ย. ก.ค. ส.ค. ก.ย. ต.ค. พ.ย. ธ.ค.
time-weekdays = อา. จ. อ. พ. พฤ. ศ. ส.
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday } { $day } { $month } { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date } { $time }
