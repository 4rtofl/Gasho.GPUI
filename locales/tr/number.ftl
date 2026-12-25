# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### How numbers are written (src/i18n.rs, src/dashboard.rs, src/reply_visual.rs).

number-group = .
number-decimal = ,

number-units = 3 B Mn Mr Tn
number-in-units = { $number }{ "\u00A0" }{ $unit }
number-under-a-tenth-percent = %0,1’den az

number-bytes = { $number } B
number-kilobytes = { $number } KB
number-megabytes = { $number } MB
number-gigabytes = { $number } GB
