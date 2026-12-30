# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = just now
time-minutes-ago = { $count ->
    [one] { $count } minute ago
   *[other] { $count } minutes ago
}
time-hours-ago = { $count ->
    [one] { $count } hour ago
   *[other] { $count } hours ago
}
time-days-ago = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}
time-minutes-later = { $count ->
    [one] in { $count } minute
   *[other] in { $count } minutes
}
time-hours-later = { $count ->
    [one] in { $count } hour
   *[other] in { $count } hours
}
time-days-later = { $count ->
    [one] in { $count } day
   *[other] in { $count } days
}
time-today = today
time-yesterday = yesterday
time-two-days-ago = 2 days ago
time-tomorrow = tomorrow
time-in-two-days = in 2 days

## How long something has taken so far, in little room

time-seconds = { $count } sec
time-minutes = { $count } min
time-hours = { $count } hr
time-hours-minutes = { $hours } hr { $minutes } min
time-days = { $count ->
    [one] { $count } day
   *[other] { $count } days
}

## Dates

# The months as the dates below have them, January first, with a space between.
time-months = Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec
# The days of the week, Sunday first, with a space between.
time-weekdays = Sun Mon Tue Wed Thu Fri Sat
# { $month } is one of time-months, and { $weekday } of time-weekdays.
time-month-day = { $month } { $day }
time-year-month = { $month } { $year }
time-year-month-day = { $month } { $day }, { $year }
time-year-month-day-weekday = { $weekday }, { $month } { $day }, { $year }
# The same in figures alone, where there is little room; { $day } may be 06.
time-month-day-figures = { $month }/{ $day }
time-year-month-day-figures = { $month }/{ $day }/{ $year }
# { $date } is time-month-day, and { $time } such as 9:05.
time-date-time = { $date }, { $time }
