# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = nanpa wan ({ $model })
composer-model-default-note = lawa sona nanpa wan pi ilo Claude Code. ona li pona
composer-model-opus-note = tawa pali suli, tawa pali ale
composer-model-fable-note = tawa pali pi wawa mute
composer-model-sonnet-note = tawa pali lili pona
composer-model-haiku-note = tawa toki seme lili. ona li tawa wawa
composer-model-now = lawa sona pi tenpo ni
composer-model-api-note = lawa sona API (sina ken ala ante e ona)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = lawa sona ante
composer-switches-on-send = sina pana la mi ante
composer-switches-on-send-simplify = sina pana la mi ante (toki lili pi jan ilo: open)
# { $names }: the model and the effort level picked, or one of them.
composer-switches-on-send-to = sina pana la mi ante tawa { $names }
composer-effort-low = tenpo lili li pona
composer-effort-medium = o sona
composer-effort-high = o sona suli
composer-effort-xhigh = o sona suli mute
composer-effort-max = o sona pi suli ale
composer-effort-and-ultracode = Effort en Ultracode
composer-tools-heading = ilo luka
composer-tools-both = Ultracode en Fast
composer-tools-simplify = toki lili pi jan ilo
composer-tools-simplify-on = toki lili pi jan ilo (open)
composer-tools-goal = pini wile
composer-tools-goal-about = toki kama sina li kama pini wile

## The message box

composer-placeholder = o sitelen e wile tawa jan ilo…
composer-chat-placeholder = o sitelen e toki…
# In place of the text field, in a session that Gasho did not start.
composer-read-only = ilo Gasho la sina ken ala sitelen
# A badge: what is written is a shell command.
composer-shell = nimi lawa
composer-shell-tip = sitelen li open kepeken “!” la ona li nimi lawa. ilo Claude Code li pali e ona
# The send button, under the pointer.
composer-send = o pana
composer-send-run = o pali
composer-send-schedule = o pana lon tenpo kama
composer-send-stop = o pini e pali (Esc)
composer-session-starting = tenpo pali li kama open…
composer-session-ended = tenpo pali ni li pini

## The line under the message box

# { $keys }: the keys that do it, drawn as keys.
composer-hint-send = { $keys }: o pana
composer-hint-run = { $keys }: o pali e nimi lawa
composer-hint-break = { $keys }: linja sin
composer-hint-not-started-here = ilo Gasho li open ala e tenpo pali ni. tan ni la sina ken ala pana
composer-too-long = toki li suli ike. ona li ken jo e sitelen 20,000 taso.
composer-waiting-to-send = pana kama { $count }. pali li pini la mi pana e ona kepeken nasin.
composer-waiting-elsewhere = sina ken ala pana e sona lon ilo Gasho. o pana e ona lon ilo sitelen anu ilo Anthropic.
composer-unsent = linja li pakala. mi sona ala e ni: wile pini sina li kama ala kama.
# After it, the button that does so.
composer-unsent-put-back = o tawa poki sitelen
composer-unsent-put-back-of = o tawa poki sitelen (awen { $count })
# After /model, /effort, /ultracode or /fast, where there is none to switch.
composer-session-no-model = tenpo pali ni la sina ken ala ante e lawa sona.
composer-session-no-effort = tenpo pali ni la sina ken ala ante e Effort.
composer-session-no-ultracode = tenpo pali ni la sina ken ala kepeken e Ultracode.
composer-session-no-fast = tenpo pali ni la sina ken ala kepeken e Fast.
composer-model-no-model = lawa sona pi tenpo ni la sina ken ala ante e lawa sona.
composer-model-no-effort = lawa sona pi tenpo ni la sina ken ala ante e Effort.
composer-model-no-ultracode = lawa sona pi tenpo ni la sina ken ala kepeken e Ultracode.
composer-model-no-fast = lawa sona pi tenpo ni la sina ken ala kepeken e Fast.

## Attachments (src/attachment.rs)

composer-attach = o jo e lipu
# The ＋ button, under the pointer.
composer-plus-tip = o jo e lipu, o ante
composer-drop = o pana e lipu tawa ni
composer-attach-not-to-shell = nimi lawa li ken ala jo e lipu
composer-attach-shell = nimi lawa li ken ala jo e lipu.
composer-attach-shell-remove = nimi lawa li ken ala jo e lipu. o weka e lipu.
composer-attach-too-many = sina ken jo e lipu { $count } taso
# { $size }: in MB, as below.
composer-attach-too-large = { $name } li suli ike: selo li { $size } MB
composer-attach-too-large-together = lipu ale li ken { $size } MB taso
composer-attach-too-large-to-send = lipu ale li ken { $size } MB taso.
composer-attach-unreadable = mi ken ala lukin e { $name }: { $error }
composer-attach-folder = { $name } li poki. mi ken ala jo e ona
composer-attach-not-a-file = { $name } li lipu pona ala. mi ken ala jo e ona
# { $first }: one of the texts above. { $count }: how many more of them there are.
composer-attach-problems = { $first } (ante { $count })

## What was sent and waits, at the top of the message box

composer-waiting-heading = wile pana { $count }
composer-waiting-cancel = o pana ala
composer-waiting-sending = mi pana…
composer-waiting-until-done = pali li pini la mi pana
# { $turn }: the number of the turn it will begin.
composer-waiting-until-done-turn = pali li pini la mi pana · ona li kama nanpa { $turn }
composer-waiting-for-step = wan pali ni li pini la ona li kama · sina ken ala weka e ona
composer-waiting-until-step = wan pali ni li pini la ona li kama
composer-waiting-for-answer = sina pana e sona la ona li kama
composer-waiting-to-join = ona li kama lon pali pi wile pini

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

# An item of the ＋ menu.
composer-schedule = o pana lon tenpo kama
# { $date }: a month and a day (time-month-day). This is the { $time } of the texts below.
composer-schedule-at = { $date }, { $hour }:{ $minute }
# A message kept: { $left } is how long until it goes, one of the texts after it.
composer-schedule-sending = mi pana lon { $time } ({ $left })
composer-schedule-soon = tenpo kama lili
composer-schedule-in-minutes = { $count } min kama
composer-schedule-in-hours = { $count } h kama
composer-schedule-in-hours-minutes = { $hours } h { $minutes } min kama
composer-schedule-in-days = suno { $count } kama
composer-schedule-in-days-hours = suno { $days } en { $hours } h kama
composer-schedule-sends-note = { $sending }. sina len e ilo Gasho la mi awen pana.
composer-schedule-failed = mi ken ala pana lon { $time }
composer-schedule-change = o ante
composer-schedule-cancel = o pana ala
# Takes away a message that failed.
composer-schedule-dismiss = o weka
# The message being written is to be sent at once again.
composer-schedule-no-files = toki li jo e lipu la ona li ken ala awen e tenpo kama. o weka e lipu, anu o weka e tenpo kama.
composer-schedule-no-goal = pini wile li ken ala awen e tenpo kama. o lape e pini wile, anu o weka e tenpo kama.
composer-schedule-past = tenpo ni li pini. o wile e tenpo ante.
composer-schedule-not-kept = mi ken ala awen e tenpo kama.
composer-schedule-not-canceled = mi ken ala weka e ona.
# The dialog that picks the time.
composer-schedule-heading = pana lon tenpo kama
composer-schedule-edit-heading = o ante e tenpo pana
composer-schedule-time = tenpo
composer-schedule-pick-later = sina ken ala wile e tenpo pini.
composer-schedule-confirm = o pona
composer-schedule-not-changed = mi ken ala ante e tenpo.

## The cards of what the agent asks, over the message box or in its place

# { $heading }: one of the headings below, with the number of the turn that asks before it.
composer-heading-of-turn = nanpa { $turn } · { $heading }
composer-next-if-stopped = sina pini e pali li pana ala e sona la wile pana nanpa 1 li kama wile sin
composer-next-if-denied = sina ken ala la wile pana nanpa 1 li kama wile sin
# Shows the message box in the card’s place.

## A permission request

composer-permission-heading = wile ken
# Unfolds what the tool is given.
composer-permission-input = kama
composer-permission-allow = o ken
# { $what }: what is allowed from now on, such as Bash(npm test:*).
composer-permission-always = tenpo ale la o ken ({ $what })
composer-permission-always-tip = tenpo kama la ona li ken. mi wile sona ala tan sina: { $what }
composer-permission-deny = o ken ala
composer-permission-deny-claude = ilo Claude li pini e pali, li awen e wile sin
composer-permission-deny-agent = mi toki e ni tawa { $agent }: sina ken ala. { $agent } li toki tan ni
composer-permission-old-daemon = ilo gasho-daemon lon ilo pali ni li sin ala. tan ni la sina ken ala pana e sona lon ilo Gasho. o pana e ona lon ilo sitelen anu ilo Anthropic.

## A question

composer-question-from = toki seme tan { $agent }
composer-question-many = sina ken wile e mute
composer-question-as-message = ilo Gasho li ken ala pana e sona tawa toki seme ni. sina pana e sona la mi len e toki seme lon ilo sitelen, li pana e sona sina tawa ilo Claude sama toki sin.
composer-question-answered = sona pana { $answered } / { $total }
composer-question-sent = mi pana
composer-question-answer = o pana e sona
composer-question-answer-all = o pana e sona tawa toki seme ale
composer-question-stop = o pini e pali, o pana ala e sona
composer-question-stop-claude = sona li pana ala. ilo Claude li pini e pali, li awen e wile sin
composer-question-stop-agent = sona li pana ala. mi toki e ni tawa { $agent }
# The bubble under a session’s tab when the session asks.
composer-question-bubble = ✋toki seme

## A question to answer in the terminal

composer-terminal-badge = o pana e sona lon ilo sitelen
composer-terminal-expired = tenpo pi toki seme li pini. ilo Gasho li ken ala pana e sona. o pana e ona lon ilo sitelen.
composer-terminal-undelivered = toki seme ni li kama ala tawa ilo Gasho. tan ni la sina ken ala pana e sona lon ilo Gasho. o pana e ona lon ilo sitelen.
composer-terminal-unanswerable = ilo Gasho li ken ala pana e sona tawa toki seme ni. o pana e ona lon ilo sitelen.
# Over the command.
composer-terminal-attach = o pali e nimi lawa ni lon ilo pali. ilo sitelen pi tenpo pali ni li open (Ctrl+]: o tawa selo).
composer-terminal-list = o pali e nimi lawa ni lon ilo pali. kulupu pi ilo sitelen li kama.
# { $command }: composer-terminal-pick-command, in the monospaced font.
composer-terminal-pick = kulupu la o alasa e nimi poki pi tenpo pali ni ({ $folder }). o open e ona kepeken { $command } (Ctrl+]: o tawa selo).
composer-terminal-pick-command = gasho-daemon attach <nimi>
composer-open-official-app = o open lon ilo Anthropic

## A plan to approve

composer-plan-heading = nasin pali
composer-plan-question = { $agent } li pali e nasin pali. sina wile ala wile e ni: ona li pali kepeken nasin ni?
composer-plan-auto = pona, o pali kepeken nasin auto
composer-plan-edits = pona, ante lipu ale la o wile e ken
composer-plan-edits-tip = ona li ante e lipu la wile ken li kama
composer-plan-revise = o toki e ante wile
composer-plan-send = o pana
composer-plan-stop = o pini e pali
composer-plan-stop-tip = nasin pali li ken ala. ilo Claude li pini e pali, li awen e wile sin

## The work running in the background

composer-background-heading = pali lon monsi
composer-background-show = o lukin e kulupu pi pali monsi
composer-background-hide = o len e kulupu pi pali monsi
composer-background-stop = o pini e pali
composer-background-stop-tip = mi pini e ona lon kulupu pali pi ilo Claude Code. ilo Claude li kama sona e ni
composer-background-stop-all = o pini e pali ale
composer-background-stop-all-tip = mi pini e pali ale lon monsi
composer-background-stopping = mi pini e pali…

## A paused session coming back

composer-resuming = { $agent } li kama pali.
composer-not-resumed = ona li ken ala kama pali: { $error }
composer-resume-again = o kama pali sin
