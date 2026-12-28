# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

# On the line the calls of tools in a row are folded into.
conversation-tools = { $count ->
    [one] { $count } tool call
   *[other] { $count } tool calls
}
conversation-tool-input = Input
# Over what a tool gave back, and how long it is.
conversation-tool-result = { $count ->
    [one] Result ({ $count } character)
   *[other] Result ({ $count } characters)
}
conversation-tool-error = { $count ->
    [one] Error ({ $count } character)
   *[other] Error ({ $count } characters)
}
# The button over a block of code, and what it says once pressed.
conversation-copy = Copy
conversation-copied = Copied

## The sessions an orchestrator handed work to (src/ui/trial/subtasks.rs).

# Over the list of those at work, in the orchestrator's conversation.
conversation-subtasks = Delegated work
# The buttons of one of them: its conversation in the panel beside, and its work stopped.
conversation-subtask-open = Open
conversation-subtask-stop = Stop
conversation-subtask-stopping = Stopping…
conversation-subtask-stop-tip = Interrupts this work. Its conversation stays, and you can open it later
# Why one goes on, where nothing more is told.
conversation-subtask-not-stopped = Couldn’t stop it
# In the panel: opens its conversation over the whole window.
conversation-subtask-full = Open full screen
# On the line of where they were handed out.
conversation-subtasks-given = { $count ->
    [one] Delegated { $count } task
   *[other] Delegated { $count } tasks
}
# How each goes, at the end of its row.
conversation-subtask-working = Working
conversation-subtask-done = Done
conversation-subtask-stopped = Stopped
# It failed, or was stopped.
conversation-subtask-unfinished = Not completed
conversation-subtask-not-started = Couldn’t start: { $error }
