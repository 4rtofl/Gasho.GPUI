# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = 刚刚
time-minutes-ago = { $count } 分钟前
time-hours-ago = { $count } 小时前
time-days-ago = { $count } 天前
time-minutes-later = { $count } 分钟后
time-hours-later = { $count } 小时后
time-days-later = { $count } 天后
time-today = 今天
time-yesterday = 昨天
time-two-days-ago = 前天
time-tomorrow = 明天
time-in-two-days = 后天

## How long something has taken so far, in little room

time-seconds = { $count } 秒
time-minutes = { $count } 分钟
time-hours = { $count } 小时
time-hours-minutes = { $hours } 小时 { $minutes } 分
time-days = { $count } 天

## Dates

time-months = 1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月
time-weekdays = 周日 周一 周二 周三 周四 周五 周六
time-month-day = { $month }{ $day }日
time-year-month = { $year }年{ $month }
time-year-month-day = { $year }年{ $month }{ $day }日
time-year-month-day-weekday = { $year }年{ $month }{ $day }日（{ $weekday }）
time-month-day-figures = { $month }/{ $day }
time-year-month-day-figures = { $year }/{ $month }/{ $day }
time-date-time = { $date } { $time }
