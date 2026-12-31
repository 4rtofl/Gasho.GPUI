# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = এইমাত্র
time-minutes-ago = { $count } মিনিট আগে
time-hours-ago = { $count } ঘণ্টা আগে
time-days-ago = { $count } দিন আগে
time-minutes-later = { $count } মিনিট পরে
time-hours-later = { $count } ঘণ্টা পরে
time-days-later = { $count } দিন পরে
time-today = আজ
time-yesterday = গতকাল
time-two-days-ago = 2 দিন আগে
time-tomorrow = আগামীকাল
time-in-two-days = 2 দিন পরে

## How long something has taken so far, in little room

time-seconds = { $count } সেকেন্ড
time-minutes = { $count } মিনিট
time-hours = { $count } ঘণ্টা
time-hours-minutes = { $hours } ঘণ্টা { $minutes } মিনিট
time-days = { $count } দিন

## Dates

time-months = জানু ফেব মার্চ এপ্রিল মে জুন জুলাই আগস্ট সেপ্ট অক্টো নভে ডিসে
time-weekdays = রবি সোম মঙ্গল বুধ বৃহ শুক্র শনি
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month }, { $year }
time-year-month-day-weekday = { $weekday }, { $day } { $month }, { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date }, { $time }
