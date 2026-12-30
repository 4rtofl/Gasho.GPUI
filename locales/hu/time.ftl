# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = az imént
time-minutes-ago = { $count } perce
time-hours-ago = { $count } órája
time-days-ago = { $count } napja
time-minutes-later = { $count } perc múlva
time-hours-later = { $count } óra múlva
time-days-later = { $count } nap múlva
time-today = ma
time-yesterday = tegnap
time-two-days-ago = tegnapelőtt
time-tomorrow = holnap
time-in-two-days = holnapután

## How long something has taken so far, in little room

time-seconds = { $count } mp
time-minutes = { $count } perc
time-hours = { $count } óra
time-hours-minutes = { $hours } óra { $minutes } perc
time-days = { $count } nap

## Dates

time-months = jan. febr. márc. ápr. máj. jún. júl. aug. szept. okt. nov. dec.
time-weekdays = V H K Sze Cs P Szo
time-month-day = { $month } { $day }.
time-year-month = { $year }. { $month }
time-year-month-day = { $year }. { $month } { $day }.
time-year-month-day-weekday = { $year }. { $month } { $day }., { $weekday }
time-month-day-figures = { $month }. { $day }.
time-year-month-day-figures = { $year }. { $month }. { $day }.
time-date-time = { $date } { $time }
