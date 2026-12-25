# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### How numbers are written (src/i18n.rs, src/dashboard.rs, src/reply_visual.rs).

number-group = { "\u00A0" }
number-decimal = ,

number-units = 3 тис. млн млрд трлн
number-in-units = { $number }{ "\u00A0" }{ $unit }
number-under-a-tenth-percent = Менше 0,1%

number-bytes = { $number } Б
number-kilobytes = { $number } КБ
number-megabytes = { $number } МБ
number-gigabytes = { $number } ГБ
