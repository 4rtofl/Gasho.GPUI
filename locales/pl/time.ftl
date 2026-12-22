# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = przed chwilą
time-minutes-ago = { $count ->
    [one] { $count } minutę temu
    [few] { $count } minuty temu
    [many] { $count } minut temu
   *[other] { $count } minut temu
}
time-hours-ago = { $count ->
    [one] { $count } godzinę temu
    [few] { $count } godziny temu
    [many] { $count } godzin temu
   *[other] { $count } godzin temu
}
time-days-ago = { $count ->
    [one] { $count } dzień temu
    [few] { $count } dni temu
    [many] { $count } dni temu
   *[other] { $count } dni temu
}
time-minutes-later = { $count ->
    [one] za { $count } minutę
    [few] za { $count } minuty
    [many] za { $count } minut
   *[other] za { $count } minut
}
time-hours-later = { $count ->
    [one] za { $count } godzinę
    [few] za { $count } godziny
    [many] za { $count } godzin
   *[other] za { $count } godzin
}
time-days-later = { $count ->
    [one] za { $count } dzień
    [few] za { $count } dni
    [many] za { $count } dni
   *[other] za { $count } dni
}
time-today = dzisiaj
time-yesterday = wczoraj
time-two-days-ago = przedwczoraj
time-tomorrow = jutro
time-in-two-days = pojutrze

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } dzień
    [few] { $count } dni
    [many] { $count } dni
   *[other] { $count } dni
}

## Dates

time-months = sty lut mar kwi maj cze lip sie wrz paź lis gru
time-weekdays = nd. pn. wt. śr. czw. pt. sob.
time-month-day = { $day } { $month }
time-year-month = { $month } { $year }
time-year-month-day = { $day } { $month } { $year }
time-year-month-day-weekday = { $weekday }, { $day } { $month } { $year }
time-month-day-figures = { $day }.{ $month }
time-year-month-day-figures = { $day }.{ $month }.{ $year }
time-date-time = { $date }, { $time }
