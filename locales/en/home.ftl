# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = Home
# The next two are put side by side: 「2 台の working server・5 セッション」.
home-server-count = { $count ->
    [one] { $count } working server
   *[other] { $count } working servers
}
home-session-count = { $count ->
    [one] { $count } session
   *[other] { $count } sessions
}
home-new-session = New session
home-reset-order = Reset layout
home-reset-order-tip = Puts the tiles back in their original order
home-order-not-saved = Couldn’t save the order of the tiles. { $error }
home-tile-move = Drag to move (the arrow keys work too)

## The numbers at the top

home-busy = Working
home-waiting = Waiting for you
home-idle = Idle
home-sent = Prompts sent
home-tokens = Tokens
# Under the number of the sessions in a state, which: { $names } is two of them, { $count } how many more there are.
home-names-more = { $names } and { $count } more
# In place of the names of the sessions, where none is in the state.
home-names-none = None
home-last-day = Last 24 hours
home-last-day-both = Last 24 hours (Claude Code and Codex)
home-last-day-subagents = Last 24 hours (including subagents)
home-day-before = Compared with the 24 hours before
# What a point of a number's line is of: from a time to another, such as 9:05 and 11:05, and from an hour to another.
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = Sessions
home-sessions-none = No sessions started from Gasho yet.
home-sessions-loading = Waiting for the list…
home-start-session = Start a session
home-show-less = Show less
home-show-all = Show all ({ $count })
# The prompts that wait to be sent, in a chip.
home-queued = { $count } queued
# { $total }: a number at a glance, such as 7.6万.
home-session-tokens = { $total } tokens
home-session-tokens-with = Tokens this session has used so far (including subagents)
home-session-tokens-without = Tokens this session has used so far (not including subagents)
# What a session has cost, on its card. { $cost }: US dollars, such as 1.27.
home-cost = ${ $cost }
# What a waiting session waits for, where there is little room, and in words.
home-needs-permission = Permission request
home-needs-answer = Waiting for an answer
home-waits-for-answer = Waiting for you to answer a question
home-waits-for-plan = Waiting for you to approve the plan
home-waits = Waiting for you

## The notifications

home-notifications = Notifications
# How many, right after the word before.
home-notifications-count = { " " }({ $count })
home-notifications-spread = Show all
home-notifications-stack = Stack
home-notifications-read = Mark all read
home-notifications-none = No new notifications

## The tokens

home-breakdown = Token breakdown (last 24 hours)
home-breakdown-none = No tokens used in the last 24 hours.
home-tokens-input = Input
home-tokens-output = Output
home-tokens-cache-write = Cache writes
home-tokens-cache-read = Cache reads
home-tokens-cache-read-note = Cache reads are the conversation so far, read again each time.
home-heatmap = Token heatmap
home-heatmap-loading = Loading…
home-heatmap-none = No tokens used yet. Once a session started from Gasho uses some, the amount for each day appears here.
home-heatmap-outdated = No gasho-daemon is sending tokens by day. Update gasho-daemon to see them here.
home-heatmap-note = Days are in Japan time. Subagents are included.
home-heatmap-note-both = Days are in Japan time. Subagents are included for Claude Code, but not for Codex.

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

# What the tokens' counts, after a number.
home-heatmap-unit = tokens
# At the ends of the colors, from the days with the least to those with the most.
home-heatmap-less = Less
home-heatmap-more = More
# The day with the most: its value comes right after.
home-heatmap-best = Peak: { $date } ·{ " " }
# { $total } is the sum of the days, and { $unit } what is counted, such as home-heatmap-unit.
home-heatmap-year = { $total } { $unit } in the last year
home-heatmap-months = { $count ->
    [one] { $total } { $unit } in the last { $count } month
   *[other] { $total } { $unit } in the last { $count } months
}
home-heatmap-weeks = { $count ->
    [one] { $total } { $unit } in the last { $count } week
   *[other] { $total } { $unit } in the last { $count } weeks
}

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = { $count ->
    [one] Sent { $count } file
   *[other] Sent { $count } files
}
home-did-send-prompt = Sent a prompt
# { $did }: one of the texts below. { $what }: what it was done to, such as a command.
home-did-what = { $did }: { $what }
home-did-allow = Allowed
home-did-allow-always = Always allowed
home-did-deny = Denied
home-did-answer = Answered a question
home-did-approve = Approved the plan
home-did-revise = Asked for changes to the plan
home-did-answer-permission = Answered a permission request
home-did-stop-at-question = Stopped without answering the question
home-did-stop-at-plan = Stopped without approving the plan
home-did-screen = Screen action
home-did-screen-times = { $count ->
    [one] { $count } screen action
   *[other] { $count } screen actions
}
# { $device }: the name of the Senju used, and in the second, of the latest of several.
home-did-screen-times-on = { $count ->
    [one] { $count } screen action · { $device }
   *[other] { $count } screen actions · { $device }
}
home-did-screen-times-on-others = { $count ->
    [one] { $count } screen action · { $device } and others
   *[other] { $count } screen actions · { $device } and others
}
home-did-enable-plugin = Enabled a plugin
home-did-disable-plugin = Disabled a plugin
home-did-move-plugin = Changed a plugin’s working servers
home-did-set-plugin = Changed a plugin setting
home-did-add-plugin = Added a plugin
home-did-update-plugin = Updated a plugin
home-did-remove-plugin = Removed a plugin
home-did-update-daemon = Updated gasho-daemon
home-did-open-terminal = Opened a terminal
home-did-close-terminal = Closed a terminal
home-did-end-terminal = Ended a terminal
home-did-create-folder = Created a folder
home-did-start = Started
home-did-trust-and-start = Trusted and started
home-did-clone = Cloned
home-did-add-repo = Added a repository
home-did-remove-repo = Removed a repository
home-did-create-file = Created a file
home-did-save-file = Saved a file
home-did-interrupt = Stopped the work
home-did-stop-task = Stopped a background task
home-did-stop-tasks = Stopped all background tasks
# Each of the next three: with the session's name after it, and where that is not known.
home-did-rename = Renamed
home-did-rename-unnamed = Renamed a session
home-did-fork = Forked
home-did-fork-unnamed = Forked a session
home-did-delete = Deleted
home-did-delete-unnamed = Deleted a session
home-did-pin = Pinned a tab
home-did-unpin = Unpinned a tab
home-did-end-outside = Ended a conversation outside Gasho
home-did-delete-worktree = Deleted a worktree
home-did-delete-worktree-force = Deleted a worktree (discarding its changes)
home-operations = Recent actions
home-operations-none = No actions yet.
# Where an operation was, under it: a plugin, and a session no longer there.
home-operation-of-plugin = Plugin
home-operation-of-ended = Ended session

## The working servers

home-machines = Working servers
home-machines-none = No working servers registered.
# After common-connected, before gasho-daemon's version.
home-machine-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessions
}
# { $facts }: what is told of a working server, ending in gasho-daemon's version.
home-machine-can-update = { $facts } (update available)
# { $when } is how long ago, such as time-minutes-ago, or - where it is not known.
home-machine-offline = Offline · Last connected { $when }

## The memory

home-memory = Memory
# Beside a percent: from 80%, and from 90%.
home-memory-caution = Caution
home-memory-warning = Warning
# In place of the percent, where gasho-daemon does not tell it.
home-memory-unsupported = Not supported
