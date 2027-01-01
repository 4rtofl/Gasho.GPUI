# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = ilo lawa Gasho
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = ilo pali { $count }
together-names-senju = ilo Senju { $count }
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } li lon
# { $names }: the list above, which ends in Latin letters…
together-summary-can = sina ken sin e { $names }
# …or does not.
together-summary-can-close = sina ken sin e { $names }

## The dialog that asks before the updates start

# The last line of the dialog of one card's update.
together-ask-lock = ona li pini ala la sina ken ala kepeken e ilo Gasho.
# Under a working server in the list, where something waits on it.
together-ask-inputs = wile { $count } li awen e tenpo pana. mi pana e ona, li ante. 5 min li pini la ona li awen la mi sin ala e ilo pali ni.
together-ask-requests = wile ken { $count } li awen e sina. ilo li open sin la sina ken ala pana e sona tan ilo Gasho. tan ni la o pana e sona lon ilo sitelen anu ilo Anthropic.
together-ask-run = o sin

## The panel over the whole window while the updates run

together-lock-sub = ona li pini ala la sina ken ala kepeken e ilo Gasho. tenpo pali li awen pali.
together-lock-leaving = mi open sin kepeken nanpa { $version }…
together-lock-failed = ijo li ken ala kama { $version }
together-lock-failed-sub = ijo { $count } li awen kepeken nanpa pini
together-lock-ready = nanpa { $version } li ken open
together-lock-ready-sub = sina open sin la toki pi pana ala li weka.
together-lock-ready-sub-files = sina open sin la toki pi pana ala en ante lipu pi awen ala li weka.
together-lock-done = { $version } li lon tenpo ni
together-lock-later = tenpo kama
together-lock-reopen = o open sin
together-lock-close = o len

## A line of the panel: the step one update is at

together-step-starting = mi open e sin…
together-step-install = mi kama jo e nanpa sin…
together-step-check = mi lukin e ni: ona li ken ala ken open…
together-step-check-hub = mi lukin e ni: ona li ken ala ken open, li ken ala ken open e poki sona…
together-step-wait = wile li awen e tenpo pana. mi awen e pini ona…
together-step-drain = nimi lawa li pali. mi awen e pini ona…
together-step-restart = mi ante, li open sin…
together-step-restart-hub = mi ante, li open sin…
together-step-trial = mi lukin e nanpa sin…
# A step this version of the app does not know.
together-step-other = mi pali…
together-step-download = mi kama jo e nanpa { $version }… ({ $percent }%)
together-step-checking = mi lukin e nanpa { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = sin ante li pali. mi awen e pini ona…
together-step-ready = nanpa { $version } li ken open
together-step-leaving = mi open sin kepeken nanpa { $version }…
together-step-done = mi sin e ona

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = mi ken ala sin tawa { $version } ({ $error }). ala li ante.
together-failed-plain = mi ken ala sin tawa { $version }. ala li ante.
together-rolled-back = { $from } li ken ala open. tan ni la mi kepeken sin e { $to }.
together-timed-out = 10 min la sin tawa { $version } li pini ala. tan ni la mi awen ala e ona.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = mi ken ala open e sin tawa { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } li lon. o pali sin.
together-not-answered = mi kute ala e ona.
together-gone = mi jo ala e ilo ni lon tenpo ni. tan ni la mi ken ala sin e ona.

## A Senju's card

# In its 「…」.
together-senju-update = o sin tawa { $version }
together-senju-cannot = ilo Gasho li ken ala sin e ona.
