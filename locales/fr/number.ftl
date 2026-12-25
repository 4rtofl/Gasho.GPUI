# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### How numbers are written (src/i18n.rs, src/dashboard.rs, src/reply_visual.rs).

number-group = { "\u202F" }
number-decimal = ,

number-units = 3 k M Md Bn
number-in-units = { $number }{ "\u00A0" }{ $unit }
number-under-a-tenth-percent = Moins de 0,1 %

number-bytes = { $number } o
number-kilobytes = { $number } Ko
number-megabytes = { $number } Mo
number-gigabytes = { $number } Go
