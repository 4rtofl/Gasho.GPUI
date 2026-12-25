# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### How numbers are written (src/i18n.rs, src/dashboard.rs, src/reply_visual.rs).

# Between the digits in threes, as in 1,234, and before the decimals, as in 1.5. A space is { "\u00A0" }.
number-group = ,
number-decimal = .

# How large numbers are cut short: how many digits a unit takes, then the units, the smallest first, with a space
# between. 「4 万 億」 writes 12,345 as 1.2万, and "3 K M" as 12.3K. A space inside a unit is \u00A0, with the unit in
# { "…" }.
number-units = 3 K M B T
# { $number } is such as 12.3, and { $unit } one of the units.
number-in-units = { $number }{ $unit }
# A share of a whole, too small for a decimal.
number-under-a-tenth-percent = Under 0.1%

# How big files and the memory are, { $number } such as 1.5, or "17.0 / 32.0" of the memory.
number-bytes = { $number } B
number-kilobytes = { $number } KB
number-megabytes = { $number } MB
number-gigabytes = { $number } GB
