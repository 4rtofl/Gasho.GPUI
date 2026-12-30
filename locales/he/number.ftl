# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Numbers at a glance (src/dashboard.rs, src/reply_visual.rs).

# Between the digits in threes, as in 1,234, and before the decimals, as in 1.5.
number-group = ,
number-decimal = .

# How large numbers are cut short: how many digits a unit takes, then the units, the smallest first, with a space
# between. 「4 万 億」 writes 12,345 as 1.2万, and "3 K M" as 12.3K.
number-units = 3 K M B T
number-in-units = { "\u200F" }{ "\u2066" }{ $number }{ $unit }{ "\u2069" }
# A share of a whole, too small for a decimal.
number-under-a-tenth-percent = פחות מ-0.1%

number-bytes = { "\u200F" }{ "\u2066" }{ $number } B{ "\u2069" }
number-kilobytes = { "\u200F" }{ "\u2066" }{ $number } KB{ "\u2069" }
number-megabytes = { "\u200F" }{ "\u2066" }{ $number } MB{ "\u2069" }
number-gigabytes = { "\u200F" }{ "\u2066" }{ $number } GB{ "\u2069" }
