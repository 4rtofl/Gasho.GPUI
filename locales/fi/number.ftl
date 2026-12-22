# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### How numbers are written (src/i18n.rs, src/dashboard.rs, src/reply_visual.rs).

number-group = { "\u00A0" }
number-decimal = ,

number-units = 3 t. milj. mrd. bilj.
number-in-units = { $number }{ "\u00A0" }{ $unit }
number-under-a-tenth-percent = Alle 0,1{ "\u00A0" }%

number-bytes = { $number }{ "\u00A0" }t
number-kilobytes = { $number }{ "\u00A0" }kt
number-megabytes = { $number }{ "\u00A0" }Mt
number-gigabytes = { $number }{ "\u00A0" }Gt
