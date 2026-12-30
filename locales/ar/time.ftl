# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = الآن
time-minutes-ago = { $count ->
    [one] قبل دقيقة واحدة
    [two] قبل دقيقتين
    [few] قبل { $count } دقائق
    [many] قبل { $count } دقيقة
   *[other] قبل { $count } دقيقة
}
time-hours-ago = { $count ->
    [one] قبل ساعة واحدة
    [two] قبل ساعتين
    [few] قبل { $count } ساعات
    [many] قبل { $count } ساعة
   *[other] قبل { $count } ساعة
}
time-days-ago = { $count ->
    [one] قبل يوم واحد
    [two] قبل يومين
    [few] قبل { $count } أيام
    [many] قبل { $count } يومًا
   *[other] قبل { $count } يوم
}
time-minutes-later = { $count ->
    [one] بعد دقيقة واحدة
    [two] بعد دقيقتين
    [few] بعد { $count } دقائق
    [many] بعد { $count } دقيقة
   *[other] بعد { $count } دقيقة
}
time-hours-later = { $count ->
    [one] بعد ساعة واحدة
    [two] بعد ساعتين
    [few] بعد { $count } ساعات
    [many] بعد { $count } ساعة
   *[other] بعد { $count } ساعة
}
time-days-later = { $count ->
    [one] بعد يوم واحد
    [two] بعد يومين
    [few] بعد { $count } أيام
    [many] بعد { $count } يومًا
   *[other] بعد { $count } يوم
}
time-today = اليوم
time-yesterday = أمس
time-two-days-ago = أول أمس
time-tomorrow = غدًا
time-in-two-days = بعد غد

## How long something has taken so far, in little room

time-seconds = { $count } ث
time-minutes = { $count } د
time-hours = { $count } س
time-hours-minutes = { $hours } س { $minutes } د
time-days = { $count ->
    [one] يوم واحد
    [two] يومان
    [few] { $count } أيام
    [many] { $count } يومًا
   *[other] { $count } يوم
}

## Dates

# The months as the dates below have them, January first, with a space between.
time-months = يناير فبراير مارس أبريل مايو يونيو يوليو أغسطس سبتمبر أكتوبر نوفمبر ديسمبر
# The days of the week, Sunday first, with a space between.
time-weekdays = الأحد الاثنين الثلاثاء الأربعاء الخميس الجمعة السبت
# { $month } is one of time-months, and { $weekday } of time-weekdays.
time-month-day = { "\u200F" }{ $day } { $month }
time-year-month = { "\u200F" }{ $month } { $year }
time-year-month-day = { "\u200F" }{ $day } { $month } { $year }
time-year-month-day-weekday = { "\u200F" }{ $weekday }، { $day } { $month } { $year }
# { $date } is time-month-day, and { $time } such as 9:05.
time-month-day-figures = { "\u200F" }{ "\u2066" }{ $day }/{ $month }{ "\u2069" }
time-year-month-day-figures = { "\u200F" }{ "\u2066" }{ $day }/{ $month }/{ $year }{ "\u2069" }
time-date-time = { "\u200F" }{ $date }، { $time }
