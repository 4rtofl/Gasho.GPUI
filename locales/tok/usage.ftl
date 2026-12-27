# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 h
usage-week = tenpo esun
# { $model }: a model's name, such as Fable.
usage-model-week = { $model } tenpo esun
usage-limit = selo
# The length of a limit's window, before the word limit: a window of 5 hours, of 30 days.
usage-span-minutes = { $count } min
usage-span-hours = { $count } h
usage-span-days = suno { $count }

## The limits' names where there is room

usage-five-hour-limit = selo pi 5 h
usage-week-limit = selo pi tenpo esun
usage-week-limit-all = selo pi tenpo esun (lawa sona ale)
# { $name }: a model, or a group of them.
usage-week-limit-of = selo pi tenpo esun ({ $name })
usage-five-hour-limit-of = selo pi 5 h ({ $name })
usage-plan-limit = selo kepeken
# { $span }: one of usage-week and usage-span-….
usage-span-limit = selo pi { $span }
# { $name }: the model it is of alone.
usage-span-limit-of = selo pi { $span } ({ $name })

## When a limit starts again

usage-reset-done = open sin li pini
usage-reset-at = open sin: { $time }
# { $date } is time-month-day, and { $weekday } one of time-weekdays.
usage-reset-on = open sin: { $date } ({ $weekday }) { $time }
# In the footer: { $time } is how long until it, such as 2:00.
usage-reset-in = { $time } kama
# In the footer: { $time } is a time (17:00) or a day (11/29).
usage-reset-until = tawa { $time }
# How much of a week's limit's week has passed: 1 for its first day.
usage-week-day = tenpo ni: suno { $day } / 7

## The footer

usage-reconnecting = mi linja sin…
usage-connected-tip = mi linja tawa ilo lawa Gasho
usage-reconnecting-tip = mi linja sin tawa ilo lawa Gasho
usage-context = poki toki
# { $machine }: a working server's name.
usage-machine-memory = { $machine } sona ilo
# In place of the memory's percent, where gasho-daemon does not tell it.
usage-memory-unsupported = ken ala

## The details the footer opens on

usage-memory-of = sona ilo { $machine }
# { $used } of { $size }, such as 64,000 / 200,000.
usage-context-tokens = nimi lili { $used } / { $size }
# Where the values above are from: { $when } is how long ago, such as time-minutes-ago.
usage-from-reply = tan toki pini pi jan ilo ({ $when })
usage-from-claude = tan ilo Claude.ai ({ $when })
usage-from-agy = tan agy usage ({ $when })
usage-from-codex = tan ilo Codex ({ $when })
# { $plan }: the plan's name, such as Plus.
usage-from-codex-plan = tan ilo Codex (esun { $plan }) ({ $when })
usage-offline = ilo pali li linja ala. ni li nanpa pini tan ona.
usage-reading = mi lukin e selo kepeken…
usage-reading-models = mi lukin e selo pi tenpo esun pi lawa sona ale…
usage-none-yet = esun Claude.ai la selo kepeken li kama lon ni. jan ilo li toki lon tenpo nanpa 1 la ona li kama.
usage-no-plan = ilo Claude Code lon ilo pali ni li kepeken ala e esun Claude.ai. tan ni la selo kepeken li lon ala.
usage-models-by-login = nimi jan pi ilo Claude Code lon ilo pali ni la mi ken ala lukin e selo pi tenpo esun pi lawa sona ale.
usage-models-outdated = ilo gasho-daemon lon ilo pali ni li sin ala. tan ni la mi ken ala lukin e selo pi tenpo esun pi lawa sona ale.
# { $problem }: why the limits could not be read, a sentence of its own.
usage-models-not-shown = { $problem } mi ken ala pana e selo pi tenpo esun pi lawa sona ale.
usage-read-again = o lukin sin

## While the Gasho server cannot write its records, on the devices' screen

# { $since }: how long it has been so, such as time-minutes. { $last }: when it last failed, such as time-minutes-ago.
# { $error }: what the database said.
usage-db-not-written = mi ken ala sitelen lon poki sona (hub.db) (tan { $since } pini. pakala pini: { $last }). sina ken awen lukin, li ken awen pali. taso ijo kama en toki kama en lipu pali pi tenpo ni li awen ala. ilo pi ilo lawa Gasho la o lukin e ni: ona li jo ala jo e ma, ona li ken ala ken sitelen lon hub.db. { $error }
