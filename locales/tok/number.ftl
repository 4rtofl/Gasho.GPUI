# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Numbers at a glance (src/dashboard.rs, src/reply_visual.rs).

# How large numbers are cut short: how many digits a unit takes, then the units, the smallest first, with a space
# between. 「4 万 億」 writes 12,345 as 1.2万, and "3 K M" as 12.3K.
number-group = ,
number-decimal = .
number-units = 3 K M B T
number-in-units = { $number }{ $unit }
# A share of a whole, too small for a decimal.
number-under-a-tenth-percent = anpa 0.1%
number-bytes = { $number } B
number-kilobytes = { $number } KB
number-megabytes = { $number } MB
number-gigabytes = { $number } GB
