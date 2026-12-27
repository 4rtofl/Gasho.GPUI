# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = pini
# The agent ended the turn by asking something.
turns-state-ask = wile e sina
# The agent waits for the person's answer.
turns-state-wait = wile e sina
turns-state-working = pali
# The agent ended the turn, and something still goes on.
turns-state-progress = pini ala
# A message a Reaction posted.
turns-state-post = pana

## What the message box says while it is empty

# In the conversation of a new Reaction: it is made from what is written.
turns-placeholder-reaction = o sitelen e ni: seme li pali lon tenpo seme
turns-placeholder-next = o pana e wile sin
turns-placeholder-next-number = sina pana la ona li kama nanpa { $turn }, sina tawa sin
turns-placeholder-interrupt = o pana e wile lon insa pali
turns-placeholder-interrupt-number = sina pana la ona li kama tawa pali nanpa { $turn }
turns-placeholder-after-work = pali li pini la mi pana e wile ni
turns-placeholder-after-work-number = pali li pini la ona li kama nanpa { $turn }

## The button to the latest turn, over the message box

turns-latest = o tawa sin (nanpa { $turn })
turns-latest-working = nanpa { $turn } li pali · o lukin
# It ended by asking something.
turns-latest-ask = nanpa { $turn } li wile e sina · o lukin
turns-latest-done = nanpa { $turn } li pini · o lukin

## The row of the turns, and what shows over one the pointer is on

turns-earlier = pini { $count }
turns-preview = nanpa { $turn } · { $from } → { $to }
# { $state }: one of turns-state-….
turns-preview-state = nanpa { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = sina: { $prompt }

## The list of the turns

# The button that opens it.
turns-list = kulupu
turns-list-all = ale { $count } · sin li sewi
# Those that have the words looked for.
turns-list-found = { $count }
turns-list-none = wan toki ala li sama
# Between two turns, an hour apart or more.
turns-list-gap = — tan { $from } tawa { $to } la ala li lon

## A turn's page

# Over what the person sent.
turns-heading = nanpa { $turn } · sina
turns-heading-at = nanpa { $turn } · sina · { $time }
# Over what a Reaction posted. { $name }: the Reaction's.
turns-heading-post = nanpa { $turn } · { $name } li pali · { $time }
# A Reaction's post in the list of the turns: what happened, and which Reaction it is of.
turns-post-event = ijo kama: { $event }
turns-post-ran = { $name } li pali
# To the page of the turn that asked.
turns-answers-ask = sona pana tawa nanpa { $turn }
# To the page of the turn that answers, { $prompt } its prompt.
turns-answered-by = sona pana: “{ $prompt }” (nanpa { $turn })
# When the turn ended, and how long it took.
turns-took = { $time } · { $minutes } min
# Over what the person sent while the agent worked.
turns-added = sin
turns-added-at = sin · ona li kama lon { $time }
# Between what the agent said before a Stop hook, and what it went on to say.
turns-stop-hook = hook Stop la ona li pali sin
# How much of the turn the page leaves out, and the button that shows it.
turns-steps-hidden = toki lili { $said } en ilo luka { $tools } li len
turns-steps-show = o lukin e toki lili
turns-steps-hide = o len

## A turn just sent, or under way

turns-sent-sending = mi pana…
turns-sent-starting = pali li open…
# { $call }: the number of the tool call under way, from 1.
turns-working-tool = pali · ilo luka nanpa { $call }
turns-answer-comes = pali li pini la toki li kama lon ni.
# How long follows, such as 1:05.

## The person's answers to the agent's requests, each after its time (src/turns.rs)

# { $what }: what the agent asked for, such as Bash git push.
turns-answer-allow = ken: { $what }
turns-answer-always = tenpo ale la ken: { $what }
turns-answer-deny = ken ala: { $what }
turns-answer-question = pana e sona: { $what }
turns-answer-approve = ken e nasin pali
turns-answer-revise = wile e ante lon nasin pali: { $what }

## Skills

# Before a skill's name and arguments, on the line of a step.
turns-skill = sona pali
turns-skill-started = { $skill } li open
# In place of the tool Claude Code asks for a plan to be approved with, where the calls of tools are listed.
turns-plan-presented = pana e nasin pali
# Before the names of those used in the turn.
turns-skills-used = sona pali kepeken
turns-skill-by-person = sina sitelen e ni
turns-skill-by-claude = ilo Claude li kepeken e ni
# Before the arguments the skill was given.
turns-skill-args = ijo pana
# From when the skill began until the next one, or the end of the turn.
turns-skill-tools = tenpo ni la ilo luka { $count }
# { $skill } is drawn as a tag.
turns-skill-using = ona li kepeken e { $skill }
turns-skill-using-since = ona li kepeken e { $skill } · tan { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = ona li sitelen
turns-reply-complete = pini
turns-reply-error = pakala
turns-reply-cancelled = sina pini e pali
# In a card's header while the agent waits: when it began to.
turns-working-since = pali · tan { $time }
# On the ✦ before a turn's heading.
turns-reply-haiku = Haiku li pana e nimi ni
turns-reply-regenerate = o sitelen sin
# { $error }: a sentence, such as turns-reply-not-sent.
turns-reply-not-regenerated = mi ken ala sitelen sin: { $error }
turns-reply-not-sent = mi ken ala pana.
turns-reply-maybe-sent = mi sona ala e ni: ona li pana ala pana. ona li lon ala toki la o luka sin.
# On the mark CVP by a model's name. { $tier }: Defense Access, for one.
turns-cvp = CVP ({ $tier })
turns-cvp-account = nasin pi nimi jan la CVP li pali
turns-cvp-on = CVP li pali

## What the agent does while it works

# Over what it said last, or what it waits for.
turns-now = tenpo ni
turns-awaiting-what = ona li awen e ni
# Over what the agent does once that is over.
turns-awaiting-then = ni li pini la
# Over what the agent wrote, where it has no first line to show.
turns-told = toki sitelen
turns-activity-empty = ona li pali ala
# The agent waits for something, not for the person.
turns-activity-waiting = awen
turns-activity-more = pali ante { $count }
turns-activity-less = o len

## Its steps, and the tool calls in them

turns-steps = wan pali
turns-steps-done = pini { $done } / { $count }
# Over the steps beside a card, and the step now of all of them where there is little room.
turns-waiting-steps = wan pali
turns-waiting-steps-at = wan pali { $step } / { $steps }
turns-step-tools = ilo luka { $count }
turns-step-errors = pakala { $count }
turns-step-running = pali
# Under way, while the session waits for an answer.
turns-step-asking = wile e sina
turns-step-success = pona
turns-step-error = pakala
turns-step-stopped = pini lon insa
turns-step-no-result = pana ala
# Over what the agent said on the way.
turns-step-said = toki lili lon pali
# Over a skill's arguments.
turns-step-args = ijo pana
turns-step-no-args = (ala)

## What runs in the background

turns-background = pali lon monsi
# Under the reply of a turn that is over.
turns-background-still = ni li awen pali
turns-task-monitor = lukin
turns-task-agent = jan ilo lili
turns-task-workflow = nasin pali
turns-task-shell = ilo sitelen
# After one of those: how long it has run.
turns-task-since = tan { $time } pini
turns-task-stop = o pini e pali
turns-task-stopping = mi pini e pali…
turns-task-stop-tip = mi pini e ona lon kulupu pali pi ilo Claude Code. ilo Claude li kama sona e ni
