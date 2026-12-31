# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = 방금
time-minutes-ago = { $count }분 전
time-hours-ago = { $count }시간 전
time-days-ago = { $count }일 전
time-minutes-later = { $count }분 후
time-hours-later = { $count }시간 후
time-days-later = { $count }일 후
time-today = 오늘
time-yesterday = 어제
time-two-days-ago = 그저께
time-tomorrow = 내일
time-in-two-days = 모레

## How long something has taken so far, in little room

time-seconds = { $count }초
time-minutes = { $count }분
time-hours = { $count }시간
time-hours-minutes = { $hours }시간 { $minutes }분
time-days = { $count }일

## Dates

time-months = 1월 2월 3월 4월 5월 6월 7월 8월 9월 10월 11월 12월
time-weekdays = 일 월 화 수 목 금 토
time-month-day = { $month } { $day }일
time-year-month = { $year }년 { $month }
time-year-month-day = { $year }년 { $month } { $day }일
time-year-month-day-weekday = { $year }년 { $month } { $day }일({ $weekday })
time-month-day-figures = { $month }/{ $day }
time-year-month-day-figures = { $year }/{ $month }/{ $day }
time-date-time = { $date } { $time }
