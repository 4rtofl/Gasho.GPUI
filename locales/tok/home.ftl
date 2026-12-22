# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = tomo
# The next two are put side by side: 「2 台の working server・5 セッション」.
home-server-count = ilo pali { $count }
home-session-count = tenpo pali { $count }
home-new-session = tenpo pali sin
home-reset-order = o tawa nasin open
home-reset-order-tip = supa ale li tawa nasin open
home-order-not-saved = mi ken ala awen e nasin tomo. { $error }
home-tile-move = o tawa e ni kepeken luka (nena palisa li ken sama)

## The numbers at the top

home-busy = pali
home-waiting = wile e sina
home-idle = awen
home-sent = wile pana
home-tokens = nimi lili
# Under the number of the sessions in a state, which: { $names } is two of them, { $count } how many more there are.
home-names-more = { $names }, ante { $count }
home-last-day = 24 h pini
home-last-day-both = 24 h pini (ilo Claude Code en ilo Codex)
home-last-day-subagents = 24 h pini (jan ilo lili li lon)
home-day-before = ante tan 24 h pi tenpo pini
# What a point of a number's line is of: from a time to another, such as 9:05 and 11:05, and from an hour to another.
home-time-range = { $from } – { $to }
home-hour-range = { $from }:00 – { $to }:00

## The sessions

home-sessions = tenpo pali
home-sessions-none = ilo Gasho li open ala e tenpo pali.
home-sessions-loading = mi awen e kulupu…
home-start-session = o open e tenpo pali
home-show-less = o lukin e lili
home-show-all = o lukin e ale ({ $count })
# The prompts that wait to be sent, in a chip.
home-queued = pana kama { $count }
# { $total }: a number at a glance, such as 7.6万.
home-session-tokens = nimi lili { $total }
home-session-tokens-with = tenpo pali ni li kepeken e nimi lili ni (jan ilo lili li lon)
home-session-tokens-without = tenpo pali ni li kepeken e nimi lili ni (jan ilo lili li lon ala)
# What a waiting session waits for, where there is little room, and in words.
home-needs-permission = wile ken
home-needs-answer = wile sona
home-waits-for-answer = ona li awen e sona pana sina
home-waits-for-plan = ona li wile e ni: sina ken e nasin pali
home-waits = ona li wile e sina

## The notifications

home-notifications = toki kama
# How many, right after the word before.
home-notifications-count = { " " }({ $count })
home-notifications-spread = o lukin e ale
home-notifications-stack = o wan
home-notifications-read = o awen e ni: sina lukin e ale
home-notifications-none = toki kama sin li lon ala

## The tokens

home-breakdown = wan pi nimi lili (24 h pini)
home-breakdown-none = 24 h pini la jan ilo li kepeken ala e nimi lili.
home-tokens-input = kama
home-tokens-output = pana
home-tokens-cache-write = pana tawa poki awen
home-tokens-cache-read = lukin tan poki awen
home-tokens-cache-read-note = lukin tan poki awen li ni: tenpo ale la jan ilo li lukin sin e toki pini.
home-heatmap = sitelen pi nimi lili
home-heatmap-loading = mi lukin…
home-heatmap-none = jan ilo li kepeken ala e nimi lili. sina kepeken e ona lon tenpo pali Gasho la mute pi tenpo suno ale li kama lon ni.
home-heatmap-outdated = ilo gasho-daemon ala li pana e mute pi nimi lili. sina sin e ilo gasho-daemon la ona li kama lon ni.
home-heatmap-note = tenpo suno li open sama ma Nijon (jan ilo lili li lon).
home-heatmap-note-both = tenpo suno li open sama ma Nijon. ilo Claude Code la jan ilo lili li lon insa. ilo Codex la ona li lon ala.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

# What the tokens' counts, after a number.
home-heatmap-unit = nimi lili
# At the ends of the colors, from the days with the least to those with the most.
home-heatmap-less = lili
home-heatmap-more = mute
# The day with the most: its value comes right after.
home-heatmap-best = mute nanpa wan: { $date } ·{ " " }
# { $total } is the sum of the days, and { $unit } what is counted, such as home-heatmap-unit.
home-heatmap-year = tenpo sike 1 pini la { $unit } { $total }
home-heatmap-months = tenpo mun { $count } pini la { $unit } { $total }
home-heatmap-weeks = tenpo esun { $count } pini la { $unit } { $total }

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = pana e lipu { $count }
home-did-send-prompt = pana e wile
# { $did }: one of the texts below. { $what }: what it was done to, such as a command.
home-did-what = { $did }: { $what }
home-did-allow = ken
home-did-allow-always = ken lon tenpo ale
home-did-deny = ken ala
home-did-answer = pana e sona tawa toki seme
home-did-approve = ken e nasin pali
home-did-revise = wile e ante lon nasin pali
home-did-answer-permission = pana e sona tawa wile ken
home-did-stop-at-question = pini e pali, pana ala e sona
home-did-stop-at-plan = pini e pali, ken ala e nasin pali
home-did-screen = lawa e sitelen ilo
home-did-screen-times = lawa e sitelen ilo · { $count }
# { $device }: the name of the Senju used, and in the second, of the latest of several.
home-did-screen-times-on = lawa e sitelen ilo · { $count } · { $device }
home-did-screen-times-on-others = lawa e sitelen ilo · { $count } · { $device } en ante
home-did-enable-plugin = open e pali pi ilo sin
home-did-disable-plugin = lape e ilo sin
home-did-move-plugin = ante e ilo pali pi ilo sin
home-did-set-plugin = ante e nasin pi ilo sin
home-did-add-plugin = kama jo e ilo sin
home-did-update-plugin = sin e ilo sin
home-did-remove-plugin = weka e ilo sin
home-did-update-daemon = sin e ilo gasho-daemon
home-did-open-terminal = open e ilo sitelen
home-did-close-terminal = len e ilo sitelen
home-did-end-terminal = pini e ilo sitelen
home-did-create-folder = pali e poki
home-did-start = open
home-did-trust-and-start = pilin pona, open
home-did-clone = clone
home-did-add-repo = kama jo e poki pali
home-did-remove-repo = jo ala e poki pali
home-did-create-file = pali e lipu
home-did-save-file = awen e lipu
home-did-interrupt = pini e pali
home-did-stop-task = pini e pali lon monsi
home-did-stop-tasks = pini e pali ale lon monsi
# Each of the next three: with the session's name after it, and where that is not known.
home-did-rename = ante e nimi
home-did-rename-unnamed = ante e nimi
home-did-fork = kama tu
home-did-fork-unnamed = kama tu
home-did-delete = weka
home-did-delete-unnamed = weka e tenpo pali
home-did-pin = awen e lipu lili lon open
home-did-unpin = awen ala e lipu lili lon open
home-did-end-outside = pini e toki pi ilo Gasho ala
home-did-delete-worktree = weka e poki worktree
home-did-delete-worktree-force = weka e poki worktree e ante ona
home-operations = pali pini
home-operations-none = pali li lon ala.
# Where an operation was, under it: a plugin, and a session no longer there.
home-operation-of-plugin = ilo sin
home-operation-of-ended = tenpo pali pini

## The working servers

home-machines = ilo pali
home-machines-none = mi jo ala e ilo pali.
# After common-connected, before gasho-daemon's version.
home-machine-sessions = tenpo pali { $count }
# { $facts }: what is told of a working server, ending in gasho-daemon's version.
home-machine-can-update = { $facts } (sina ken sin e ona)
# { $when } is how long ago, such as time-minutes-ago, or - where it is not known.
home-machine-offline = linja ala · linja pini: { $when }

## The memory

home-memory = sona ilo
# Beside a percent: from 80%, and from 90%.
home-memory-caution = suli
home-memory-warning = suli ike
# In place of the percent, where gasho-daemon does not tell it.
home-memory-unsupported = ken ala
