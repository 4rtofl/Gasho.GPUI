# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5h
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
# { $name }: the model it is of alone.
usage-span-limit-of = { $span } limit ({ $name })

## When a limit starts again

usage-reset-done = Reset
usage-reset-at = Resets at { $time }
# { $date } is time-month-day, and { $weekday } one of time-weekdays.
usage-reset-on = Resets { $weekday }, { $date } at { $time }
# In the footer: { $time } is how long until it, such as 2:00.
usage-reset-in = in { $time }
# In the footer: { $time } is a time (17:00) or a day (11/29).
usage-reset-until = until { $time }
# How much of a week's limit's week has passed: 1 for its first day.
usage-week-day = Now: day { $day } of 7

## The footer

usage-reconnecting = Reconnecting…
usage-connected-tip = Connected to the Gasho server
usage-reconnecting-tip = Reconnecting to the Gasho server
usage-context = Context
# { $machine }: a working server's name.
usage-machine-memory = { $machine } memory
# In place of the memory's percent, where gasho-daemon does not tell it.
usage-memory-unsupported = Not supported

## The details the footer opens on

usage-memory-of = Memory of { $machine }
# { $used } of { $size }, such as 64,000 / 200,000.
usage-context-tokens = { $used } / { $size } tokens
# Where the values above are from: { $when } is how long ago, such as time-minutes-ago.
usage-from-reply = As of the last reply ({ $when })
usage-from-claude = Read from Claude.ai ({ $when })
usage-from-agy = Read from agy usage ({ $when })
usage-from-codex = Received from Codex ({ $when })
# { $plan }: the plan's name, such as Plus.
usage-from-codex-plan = Received from Codex, { $plan } plan ({ $when })
usage-offline = The working server is offline. Showing the last values received.
usage-reading = Reading the usage limits…
usage-reading-models = Reading each model’s weekly limit…
usage-none-yet = On a Claude.ai plan, the usage limits appear after the first reply.
usage-no-plan = Claude Code on this working server isn’t using a Claude.ai plan, so there are no usage limits.
usage-models-by-login = Each model’s weekly limit can’t be read with this working server’s Claude Code login.
usage-models-outdated = The gasho-daemon on this working server is too old to read each model’s weekly limit.
# { $problem }: why the limits could not be read, a sentence of its own.
usage-models-not-shown = { $problem } Each model’s weekly limit can’t be shown.
usage-read-again = Try again

## While the Gasho server cannot write its records, on the devices' screen

# { $since }: how long it has been so, such as time-minutes. { $last }: when it last failed, such as time-minutes-ago.
# { $error }: what the database said.
usage-db-not-written = Couldn’t write to the database (hub.db) for { $since } (last failed { $last }). Screens still update and you can keep working, but events, notifications, and actions during this time aren’t recorded. Check the free disk space on the Gasho server’s machine, and whether hub.db can be written to. { $error }
