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
