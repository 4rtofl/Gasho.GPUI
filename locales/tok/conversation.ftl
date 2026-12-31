# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

# On the line the calls of tools in a row are folded into.
conversation-tools = ilo luka { $count }
conversation-tool-input = kama
# Over what a tool gave back, and how long it is.
conversation-tool-result = pana (sitelen { $count })
conversation-tool-error = pakala (sitelen { $count })
# Over what a tool gave back where its length is not said: it has not come yet, or a skill began.
conversation-tool-result-label = pana
conversation-tool-no-result = (pana li kama ala)
conversation-tool-no-output = (pana ala)
# At the end of a call's line, when it failed.
conversation-tool-failed = pakala
# At the end of the line the calls are folded into: how many failed.
conversation-tools-failed = pakala { $count }
# Over what a subagent was told, and what it did.
conversation-subagent = jan ilo lili
# The button over a block of code, and what it says once pressed.
conversation-copy = o pali sama
conversation-copied = mi pali sama

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = ilo pali “{ $server }” li linja ala. ona li linja la mi lukin e toki ante.
conversation-not-loaded = mi ken ala lukin e toki: { $error }
conversation-empty = toki li lon ala
conversation-loading-older = mi lukin e toki pini…

## Lines of the conversation

# In place of what cannot be read.
conversation-unreadable = mi ken ala lukin e linja ni
conversation-interrupted = sina pini e pali
# Claude Code put a summary in place of the conversation before it.
conversation-summarized = mi lili e toki
# On a link that is not opened.
conversation-link-disabled = linja li ken ike. tan ni la mi lape e ona

## What the person sent

# Over the list of the messages sent.
conversation-sent = toki pana
# In place of an image that was sent.
conversation-image = sitelen
# Under a message, or a shell command, that waits or is on its way.
conversation-pending-command = pana kama (pali li pini la mi pali e ni)
conversation-pending-running = mi pali…
conversation-pending-message = pana kama (pali li pini la mi pana)
conversation-pending-step = pana kama (wan pali ni li pini la ona li kama)

## Files and images

# On a file or an image, by its name or its path.
conversation-press-to-show = { $name } (o luka: lukin)
conversation-press-to-save = { $name } (o luka: awen)
conversation-press-to-enlarge = { $name } (o luka: suli)
conversation-files-offline = ilo pali li linja ala. tan ni la mi ken ala awen e lipu.
conversation-media-offline = ilo pali li linja ala. tan ni la mi ken ala lukin e sitelen e sitelen tawa.
conversation-media-files-offline = ilo pali li linja ala. tan ni la mi ken ala lukin e sitelen e sitelen tawa, li ken ala awen e lipu.
# Why the files Claude sent did not come. { $error }: what the tool said, or conversation-no-reason.
conversation-files-not-sent = mi ken ala pana: { $error }
conversation-no-reason = (mi sona ala e tan)
# An image that is a link in the text. { $name }: what it shows, or its address.
conversation-image-named = sitelen: { $name }
# In an image's place, { $name } in bold. { $type }: image/heic, or conversation-type-unknown.
conversation-image-unsupported = { $name }: mi ken ala lukin e nasin ni ({ $type })
conversation-image-missing = { $name }: mi ken ala lukin (ken la lipu li weka anu tawa)
conversation-type-unknown = nasin li sona ala

## An image over the whole window

conversation-viewer-previous = pini (←)
conversation-viewer-next = kama (→)
conversation-viewer-unsupported = mi ken ala lukin e nasin ni ({ $type })
conversation-viewer-missing = mi ken ala lukin (ken la lipu li weka anu tawa)
conversation-viewer-unreadable = mi ken ala lukin e sitelen. ken la lipu li weka. ken la ilo pali li linja ala.
# On how large the image is shown, such as 80%.
conversation-viewer-scale = suli
conversation-viewer-fit = o lukin e ale
conversation-viewer-fit-tip = o ante e suli: sitelen ale li ken lon insa
conversation-subtasks = pali pana
conversation-subtask-open = o open
conversation-subtask-stop = o pini e pali
conversation-subtask-stopping = mi pini e pali…
conversation-subtask-stop-tip = ni li pini e pali ni. toki li awen. tenpo kama la sina ken open e ona
conversation-subtask-not-stopped = mi ken ala pini e pali
conversation-subtask-full = o open lon sitelen ale
conversation-subtasks-given = pali pana { $count }
conversation-subtask-working = pali
conversation-subtask-done = pini
conversation-subtask-stopped = pali li pini tan sina
conversation-subtask-unfinished = pali li pini ala
conversation-subtask-not-started = mi ken ala open: { $error }
conversation-subtasks-used = jan ilo pi pali pana
conversation-subtasks-more = ante { $count }
