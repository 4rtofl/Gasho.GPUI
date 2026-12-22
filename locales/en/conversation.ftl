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
# Over what a tool gave back where its length is not said: it has not come yet, or a skill began.
conversation-tool-result-label = Result
conversation-tool-no-result = (None yet)
conversation-tool-no-output = (No output)
# At the end of a call's line, when it failed.
conversation-tool-failed = Error
# At the end of the line the calls are folded into: how many failed.
conversation-tools-failed = { $count ->
    [one] { $count } error
   *[other] { $count } errors
}
# Over what a subagent was told, and what it did.
conversation-subagent = Subagent
# The button over a block of code, and what it says once pressed.
conversation-copy = Copy
conversation-copied = Copied

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = The working server is offline, so the conversation can’t be loaded. It will load once the server is connected.
conversation-not-loaded = Couldn’t load the conversation: { $error }
conversation-empty = No messages yet
conversation-loading-older = Loading earlier messages…

## Lines of the conversation

# In place of what cannot be read.
conversation-unreadable = Can’t show this line
conversation-interrupted = Interrupted
# Claude Code put a summary in place of the conversation before it.
conversation-summarized = Conversation summarized
# On a link that is not opened.
conversation-link-disabled = Link turned off for safety

## What the person sent

# Over the list of the messages sent.
conversation-sent = Messages you sent
# In place of an image that was sent.
conversation-image = Image
# Under a message, or a shell command, that waits or is on its way.
conversation-pending-command = Waiting to run (when the work is done)
conversation-pending-running = Running…
conversation-pending-message = Waiting to send (when the work is done)
conversation-pending-step = Waiting to send (after the current step)

## Files and images

# On a file or an image, by its name or its path.
conversation-press-to-show = { $name } (click to view)
conversation-press-to-save = { $name } (click to save)
conversation-press-to-enlarge = { $name } (click to enlarge)
conversation-files-offline = The working server is offline, so files can’t be saved.
conversation-media-offline = The working server is offline, so images and videos can’t be shown.
conversation-media-files-offline = The working server is offline, so images and videos can’t be shown and files can’t be saved.
# Why the files Claude sent did not come. { $error }: what the tool said, or conversation-no-reason.
conversation-files-not-sent = Couldn’t send: { $error }
conversation-no-reason = (no reason was recorded)
# An image that is a link in the text. { $name }: what it shows, or its address.
conversation-image-named = Image: { $name }
# In an image's place, { $name } in bold. { $type }: image/heic, or conversation-type-unknown.
conversation-image-unsupported = { $name }: This format can’t be shown ({ $type })
conversation-image-missing = { $name }: Can’t be shown (the file may have been deleted or moved)
conversation-type-unknown = unknown type

## An image over the whole window

conversation-viewer-previous = Previous (←)
conversation-viewer-next = Next (→)
conversation-viewer-unsupported = This format can’t be shown ({ $type })
conversation-viewer-missing = Can’t be shown (the file may have been deleted or moved)
conversation-viewer-unreadable = Couldn’t read the image. The file may be gone, or the working server may not be connected.
# On how large the image is shown, such as 80%.
conversation-viewer-scale = Zoom
conversation-viewer-fit = Fit
conversation-viewer-fit-tip = Fit the whole image in view
