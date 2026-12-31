# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = Default ({ $model })
composer-model-default-note = Claude Code’s default (recommended) model
composer-model-opus-note = For complex work and everyday tasks
composer-model-fable-note = For the hardest problems
composer-model-sonnet-note = Efficient for simple tasks
composer-model-haiku-note = The fastest answers to short questions
composer-model-now = Current model
composer-model-api-note = The API connection’s model (can’t be switched)

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = Other models
composer-switches-on-send = Switches when you send
# The same, with the tool composer-tools-simplify on.
composer-switches-on-send-simplify = Switches when you send (Simplify replies: on)
# { $names }: the model and the effort level picked, or one of them.
composer-switches-on-send-to = Switches to { $names } when you send
composer-effort-low = Puts speed first
composer-effort-medium = Standard
composer-effort-high = Thinks carefully
composer-effort-xhigh = Thinks even more carefully
composer-effort-max = Thinks as carefully as it can
composer-effort-and-ultracode = Effort and Ultracode
composer-tools-heading = Tools
composer-tools-both = Ultracode and Fast
# A switch: the agent writes shorter replies, with no cards in them.
composer-tools-simplify = Simplify replies
composer-tools-simplify-on = Simplify replies (on)
# What the agent goes on until it reaches: under its name, that the next message sent is it, that one alone.
composer-tools-goal = Goal
composer-tools-goal-about = Makes your next message the goal

## The message box

composer-placeholder = Write a prompt for the agent…
composer-chat-placeholder = Write a message…
# In place of the text field, in a session that Gasho did not start.
composer-read-only = Can’t write to this session from Gasho
# A badge: what is written is a shell command.
composer-shell = Shell
composer-shell-tip = Input that starts with “!” runs as a shell command, in Claude Code’s shell mode
# The send button, under the pointer.
composer-send = Send
composer-send-run = Run
composer-send-schedule = Schedule
composer-send-stop = Stop (Esc)
composer-session-starting = Waiting for the session to start…
composer-session-ended = This session has ended

## The line under the message box

# { $keys }: the keys that do it, drawn as keys.
composer-hint-send = { $keys } to send
composer-hint-run = { $keys } to run the shell command
composer-hint-break = { $keys } for a new line
composer-hint-not-started-here = This session wasn’t started from Gasho, so you can’t send to it
composer-too-long = Your message is too long. Keep it to 20,000 characters or fewer.
composer-waiting-to-send = { $count ->
    [one] { $count } message waiting. It will be sent when the work is done.
   *[other] { $count } messages waiting. They will be sent in order when the work is done.
}
composer-waiting-elsewhere = You can’t answer this from Gasho. Answer it in the terminal or the official app.
composer-unsent = The connection was lost, so your last prompt may not have arrived.
# After it, the button that does so.
composer-unsent-put-back = Put it back in the message box
composer-unsent-put-back-of = Put it back in the message box ({ $count } left)
# After /model, /effort, /ultracode or /fast, where there is none to switch.
composer-session-no-model = You can’t switch models in this session.
composer-session-no-effort = You can’t change the Effort in this session.
composer-session-no-ultracode = You can’t use Ultracode in this session.
composer-session-no-fast = You can’t use Fast in this session.
composer-model-no-model = You can’t switch models with the current model.
composer-model-no-effort = You can’t change the Effort with the current model.
composer-model-no-ultracode = You can’t use Ultracode with the current model.
composer-model-no-fast = You can’t use Fast with the current model.

## Attachments (src/attachment.rs)

composer-attach = Attach files
# The ＋ button, under the pointer.
composer-plus-tip = Attach files and more
composer-drop = Drop to attach
composer-attach-not-to-shell = Can’t attach files to a shell command
composer-attach-shell = Can’t attach files to a shell command.
composer-attach-shell-remove = Can’t attach files to a shell command. Remove the attachments.
composer-attach-too-many = { $count ->
    [one] You can attach only { $count } file
   *[other] You can attach up to { $count } files
}
# { $size }: in MB, as below.
composer-attach-too-large = { $name } is over { $size } MB
composer-attach-too-large-together = Attachments can be up to { $size } MB in total
composer-attach-too-large-to-send = Attachments can be up to { $size } MB in total.
composer-attach-unreadable = Couldn’t read { $name }: { $error }
composer-attach-folder = Can’t attach { $name } because it’s a folder
composer-attach-not-a-file = Can’t attach { $name } because it isn’t a regular file
# { $first }: one of the texts above. { $count }: how many more of them there are.
composer-attach-problems = { $first } (and { $count } more)

## What was sent and waits, at the top of the message box

composer-waiting-heading = { $count ->
    [one] { $count } prompt sent
   *[other] { $count } prompts sent
}
composer-waiting-cancel = Cancel
composer-waiting-sending = Sending…
composer-waiting-until-done = Will be sent when the work is done
# { $turn }: the number of the turn it will begin.
composer-waiting-until-done-turn = Will be sent when the work is done · becomes turn { $turn }
composer-waiting-for-step = Will arrive after the current step · can’t be canceled
composer-waiting-until-step = Will arrive after the current step
composer-waiting-for-answer = Will arrive when you answer the request
composer-waiting-to-join = Will join the work on the prompt before it

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

# An item of the ＋ menu.
composer-schedule = Schedule a message
# { $date }: a month and a day (time-month-day). This is the { $time } of the texts below.
composer-schedule-at = { $date } at { $hour }:{ $minute }
# A message kept: { $left } is how long until it goes, one of the texts after it.
composer-schedule-sending = Sends on { $time } ({ $left })
composer-schedule-soon = any moment now
composer-schedule-in-minutes = in { $count } min
composer-schedule-in-hours = in { $count } hr
composer-schedule-in-hours-minutes = in { $hours } hr { $minutes } min
composer-schedule-in-days = { $count ->
    [one] in { $count } day
   *[other] in { $count } days
}
composer-schedule-in-days-hours = { $days ->
    [one] in { $days } day { $hours } hr
   *[other] in { $days } days { $hours } hr
}
composer-schedule-sends-note = { $sending }, even with this screen closed.
composer-schedule-failed = The message for { $time } failed
composer-schedule-change = Change
composer-schedule-cancel = Cancel
# Takes away a message that failed.
composer-schedule-dismiss = Dismiss
# The message being written is to be sent at once again.
composer-schedule-no-files = Can’t schedule a message with attachments. Remove them, or don’t schedule it.
composer-schedule-no-goal = Can’t schedule a goal. Turn Goal off, or don’t schedule the message.
composer-schedule-past = The time to send it has passed. Choose another time.
composer-schedule-not-kept = Couldn’t schedule it.
composer-schedule-not-canceled = Couldn’t cancel it.
# The dialog that picks the time.
composer-schedule-heading = Schedule a message
composer-schedule-edit-heading = Change when it’s sent
composer-schedule-time = Time
composer-schedule-pick-later = Can’t choose a time in the past.
composer-schedule-confirm = Confirm
composer-schedule-not-changed = Couldn’t change the time.

## The cards of what the agent asks, over the message box or in its place

# { $heading }: one of the headings below, with the number of the turn that asks before it.
composer-heading-of-turn = Turn { $turn } · { $heading }
composer-next-if-stopped = If you stop without answering, the first prompt you sent comes next
composer-next-if-denied = If you deny it, the first prompt you sent comes next
# Shows the message box in the card’s place.

## A permission request

composer-permission-heading = Permission request
# Unfolds what the tool is given.
composer-permission-input = Input
composer-permission-allow = Allow
# { $what }: what is allowed from now on, such as Bash(npm test:*).
composer-permission-always = Always allow ({ $what })
composer-permission-always-tip = Allows this from now on without asking: { $what }
composer-permission-deny = Deny
composer-permission-deny-claude = Claude stops working and waits for your next prompt
composer-permission-deny-agent = Tells { $agent } that you denied it, and { $agent } responds to that
composer-permission-old-daemon = Can’t answer from Gasho because this working server’s gasho-daemon is too old. Answer in the terminal or the official app.

## A question

composer-question-from = Question from { $agent }
composer-question-many = Choose as many as you like
composer-question-as-message = Can’t answer this question directly from Gasho. When you answer, the question in the terminal is closed, and your answer is sent to Claude as the next message.
composer-question-answered = { $answered } of { $total } answered
composer-question-sent = Sent
composer-question-answer = Answer
composer-question-answer-all = Answer all the questions
composer-question-stop = Stop without answering
composer-question-stop-claude = Stops Claude without answering. Claude waits for your next prompt.
composer-question-stop-agent = Goes back to { $agent } without an answer
# The bubble under a session’s tab when the session asks.
composer-question-bubble = ✋ Question

## A question to answer in the terminal

composer-terminal-badge = Answer in terminal
composer-terminal-expired = The question timed out, so it can no longer be answered from Gasho. Answer it in the terminal.
composer-terminal-undelivered = This question didn’t reach Gasho, so it can’t be answered from here. Answer it in the terminal.
composer-terminal-unanswerable = This question can no longer be answered from Gasho. Answer it in the terminal.
# Over the command.
composer-terminal-attach = Run this command on the working server to open this session’s terminal (Ctrl+] to leave).
composer-terminal-list = Run this command on the working server to list the sessions’ terminals.
# { $command }: composer-terminal-pick-command, in the monospaced font.
composer-terminal-pick = Find the name for this session’s folder ({ $folder }) in the list, and open it with { $command } (Ctrl+] to leave).
composer-terminal-pick-command = gasho-daemon attach <name>
composer-open-official-app = Open in the official app

## A plan to approve

composer-plan-heading = Plan approval
composer-plan-question = { $agent } has made a plan. Go ahead with it?
composer-plan-auto = Yes, in auto mode
composer-plan-edits = Yes, and approve each edit
composer-plan-edits-tip = Asks for permission each time a file is edited
composer-plan-revise = Say what to change
composer-plan-send = Send
composer-plan-stop = Stop
composer-plan-stop-tip = Stops Claude without approving the plan. Claude waits for your next prompt.

## The work running in the background

composer-background-heading = Running in the background
composer-background-show = Show what’s running in the background
composer-background-hide = Hide what’s running in the background
composer-background-stop = Stop
composer-background-stop-tip = Stops it in Claude Code’s list of tasks. Claude is told that it was stopped.
composer-background-stop-all = Stop all
composer-background-stop-all-tip = Stops everything that’s running in the background
composer-background-stopping = Stopping…

## A paused session coming back

composer-resuming = Resuming { $agent }.
composer-not-resumed = Couldn’t resume: { $error }
composer-resume-again = Try again
