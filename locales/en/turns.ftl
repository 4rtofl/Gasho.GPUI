# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = Done
# The agent ended the turn by asking something.
turns-state-ask = Question
# The agent waits for the person's answer.
turns-state-wait = Waiting
turns-state-working = Working
# The agent ended the turn, and something still goes on.
turns-state-progress = In progress
# A message a Reaction posted.
turns-state-post = Post

## What the message box says while it is empty

# In the conversation of a new Reaction: it is made from what is written.
turns-placeholder-reaction = Write what it should do, and when
turns-placeholder-next = Send a follow-up prompt
turns-placeholder-next-number = Sending starts turn { $turn } and takes you to the latest
turns-placeholder-interrupt = Send a prompt while it works
turns-placeholder-interrupt-number = Sending adds to the work in turn { $turn }
turns-placeholder-after-work = Prompt to send after this work
turns-placeholder-after-work-number = Sending starts turn { $turn } after this work

## The button to the latest turn, over the message box

turns-latest = Back to the latest (turn { $turn })
turns-latest-working = Working on turn { $turn } · View
# It ended by asking something.
turns-latest-ask = Turn { $turn } has a question for you · View
turns-latest-done = Turn { $turn } is done · View

## The row of the turns, and what shows over one the pointer is on

turns-earlier = { $count } earlier
turns-preview = Turn { $turn } · { $from } → { $to }
# { $state }: one of turns-state-….
turns-preview-state = Turn { $turn } · { $state } · { $from } → { $to }
turns-preview-prompt = You: { $prompt }

## The list of the turns

# The button that opens it.
turns-list = List
turns-list-all = { $count ->
    [one] { $count } turn, newest first
   *[other] { $count } turns, newest first
}
# Those that have the words looked for.
turns-list-found = { $count ->
    [one] { $count } turn
   *[other] { $count } turns
}
turns-list-none = No matching turns
# Between two turns, an hour apart or more.
turns-list-gap = — Nothing from { $from } to { $to }

## A turn's page

# Over what the person sent.
turns-heading = Turn { $turn } · You
turns-heading-at = Turn { $turn } · You · { $time }
# Over what a Reaction posted. { $name }: the Reaction's.
turns-heading-post = Turn { $turn } · { $name } ran · { $time }
# A Reaction's post in the list of the turns: what happened, and which Reaction it is of.
turns-post-event = Event: { $event }
turns-post-ran = { $name } ran
# To the page of the turn that asked.
turns-answers-ask = Answers the question in turn { $turn }
# To the page of the turn that answers, { $prompt } its prompt.
turns-answered-by = Your answer: “{ $prompt }” (turn { $turn })
# When the turn ended, and how long it took.
turns-took = { $time } · { $minutes } min
# Over what the person sent while the agent worked.
turns-added = Added
turns-added-at = Added · received at { $time }
# Between what the agent said before a Stop hook, and what it went on to say.
turns-stop-hook = Continued by the Stop hook
# How much of the turn the page leaves out, and the button that shows it.
turns-steps-hidden = Not shown: { $said ->
    [one] { $said } message along the way
   *[other] { $said } messages along the way
} and { $tools ->
    [one] { $tools } tool call
   *[other] { $tools } tool calls
}
turns-steps-show = Show them
turns-steps-hide = Hide

## A turn just sent, or under way

turns-sent-sending = Sending…
turns-sent-starting = Starting work…
# { $call }: the number of the tool call under way, from 1.
turns-working-tool = Working · tool call { $call }
turns-answer-comes = The answer will appear here when the work is done.
# How long follows, such as 1:05.

## The person's answers to the agent's requests, each after its time (src/turns.rs)

# { $what }: what the agent asked for, such as Bash git push.
turns-answer-allow = Allowed { $what }
turns-answer-always = Allowed { $what } from now on
turns-answer-deny = Denied { $what }
turns-answer-question = Answered a question: { $what }
turns-answer-approve = Approved the plan
turns-answer-revise = Asked for changes to the plan: { $what }

## Skills

# Before a skill's name and arguments, on the line of a step.
turns-skill = Skill
turns-skill-started = Started { $skill }
# In place of the tool Claude Code asks for a plan to be approved with, where the calls of tools are listed.
turns-plan-presented = Presented a plan
# Before the names of those used in the turn.
turns-skills-used = Skills used
turns-skill-by-person = Typed by you
turns-skill-by-claude = Used by Claude
# Before the arguments the skill was given.
turns-skill-args = Arguments
# From when the skill began until the next one, or the end of the turn.
turns-skill-tools = { $count ->
    [one] { $count } tool call while it ran
   *[other] { $count } tool calls while it ran
}
# { $skill } is drawn as a tag.
turns-skill-using = Using { $skill }
turns-skill-using-since = Using { $skill } · since { $time }

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = Generating
turns-reply-complete = Done
turns-reply-error = Error
turns-reply-cancelled = Interrupted
# In a card's header while the agent waits: when it began to.
turns-working-since = Working · since { $time }
# On the ✦ before a turn's heading.
turns-reply-haiku = Heading written by Haiku
turns-reply-regenerate = Regenerate
# { $error }: a sentence, such as turns-reply-not-sent.
turns-reply-not-regenerated = Couldn’t regenerate the reply: { $error }
turns-reply-not-sent = Couldn’t send the prompt.
turns-reply-maybe-sent = The prompt may not have been sent. If it isn’t in the conversation, try again.
# On the mark CVP by a model's name. { $tier }: Defense Access, for one.
turns-cvp = CVP ({ $tier })
turns-cvp-account = CVP is turned on in the account’s settings
turns-cvp-on = CVP is on

## What the agent does while it works

# Over what it said last, or what it waits for.
turns-now = Right now
turns-awaiting-what = Waiting for
# Over what the agent does once that is over.
turns-awaiting-then = After that
# Over what the agent wrote, where it has no first line to show.
turns-told = What it wrote
turns-activity-empty = Nothing done yet
# The agent waits for something, not for the person.
turns-activity-waiting = Standing by
turns-activity-more = { $count ->
    [one] { $count } more step
   *[other] { $count } more steps
}
turns-activity-less = Show less

## Its steps, and the tool calls in them

turns-steps = Steps
turns-steps-done = { $done } of { $count } done
# Over the steps beside a card, and the step now of all of them where there is little room.
turns-waiting-steps = Steps
turns-waiting-steps-at = Step { $step } / { $steps }
turns-step-tools = { $count ->
    [one] { $count } tool call
   *[other] { $count } tool calls
}
turns-step-errors = { $count ->
    [one] { $count } error
   *[other] { $count } errors
}
turns-step-running = Running
# Under way, while the session waits for an answer.
turns-step-asking = Waiting for you
turns-step-success = Succeeded
turns-step-error = Error
turns-step-stopped = Stopped
turns-step-no-result = No result
# Over what the agent said on the way.
turns-step-said = Message along the way
# Over a skill's arguments.
turns-step-args = Arguments
turns-step-no-args = (None)

## What runs in the background

turns-background = Running in the background
# Under the reply of a turn that is over.
turns-background-still = Still running
turns-task-monitor = Monitor
turns-task-agent = Subagent
turns-task-workflow = Workflow
turns-task-shell = Shell
# After one of those: how long it has run.
turns-task-since = for { $time }
turns-task-stop = Stop
turns-task-stopping = Stopping…
turns-task-stop-tip = Stops it in Claude Code’s list of tasks, and lets Claude know
