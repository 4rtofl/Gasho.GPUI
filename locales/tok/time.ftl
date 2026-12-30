# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = tenpo ni
time-minutes-ago = { $count } min pini
time-hours-ago = { $count } h pini
time-days-ago = suno { $count } pini
time-minutes-later = { $count } min kama
time-hours-later = { $count } h kama
time-days-later = suno { $count } kama
time-today = tenpo suno ni
time-yesterday = tenpo suno pini
time-two-days-ago = suno 2 pini
time-tomorrow = tenpo suno kama
time-in-two-days = suno 2 kama

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = suno { $count }

## Dates

# The months as the dates below have them, January first, with a space between.
time-months = 1 2 3 4 5 6 7 8 9 10 11 12
# The days of the week, Sunday first, with a space between.
time-weekdays = suno mun seli telo kasi mani ma
# { $month } is one of time-months, and { $weekday } of time-weekdays.
time-month-day = mun { $month } suno { $day }
time-year-month = sike { $year } mun { $month }
time-year-month-day = sike { $year } mun { $month } suno { $day }
time-year-month-day-weekday = sike { $year } mun { $month } suno { $day } ({ $weekday })
time-month-day-figures = { $month }/{ $day }
time-year-month-day-figures = { $year }/{ $month }/{ $day }
# { $date } is time-month-day, and { $time } such as 9:05.
time-date-time = { $date }, { $time }
