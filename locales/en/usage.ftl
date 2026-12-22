# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5-hour
usage-week = Week
# { $model }: a model's name, such as Fable.
usage-model-week = { $model } week
usage-limit = Limit
# The length of a limit's window, before the word limit: a window of 5 hours, of 30 days.
usage-span-minutes = { $count }-minute
usage-span-hours = { $count }-hour
usage-span-days = { $count }-day

## The limits' names where there is room

usage-five-hour-limit = 5-hour limit
usage-week-limit = Weekly limit
usage-week-limit-all = Weekly limit (all models)
# { $name }: a model, or a group of them.
usage-week-limit-of = Weekly limit ({ $name })
usage-five-hour-limit-of = 5-hour limit ({ $name })
usage-plan-limit = Usage limit
# { $span }: one of usage-week and usage-span-….
usage-span-limit = { $span } limit

## When a limit starts again

usage-reset-done = Reset
usage-reset-at = Resets at { $time }
# { $date } is time-month-day, and { $weekday } one of time-weekdays.
usage-reset-on = Resets { $weekday }, { $date } at { $time }
# In the footer: { $time } is how long until it, such as 2:00.
usage-reset-in = in { $time }
# In the footer: { $time } is a time (17:00) or a day (11/29).
usage-reset-until = until { $time }
