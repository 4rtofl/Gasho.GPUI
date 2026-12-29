# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The HTML an agent puts in its reply: its card in the conversation, and the panel beside the conversation with its
### pages.

## The card (src/ui/reply_html/card.rs)

# { $name }: the page, as the agent's call names it.
html-being-made-named = Preparing the HTML… ({ $name })
html-being-made = Preparing the HTML…
# In the card's place while its pages are in the panel beside the conversation.
html-beside = Shown in the side panel
html-open-beside = Open in side panel
# Takes the pages back from the panel into the card.
html-put-back = Put back here
# Between light and dark, of the page alone.
html-turn-theme = Switch the page between light and dark
# Shows all of a tall page.
html-show-rest = Show more
# Shows the start of a tall page alone again.
html-fold = Show less
html-show-source = View source
html-hide-source = Hide source
html-source-loading = Loading…
html-copy = Copy HTML

## What a page was kept from

# On the line that opens the list of the addresses.
html-blocked = { $count ->
    [one] Blocked { $count } outside request
   *[other] Blocked { $count } outside requests
}
html-blocked-many = Blocked { $count } or more outside requests
html-blocked-note = Pages in replies can’t connect to the outside.
# Under the addresses, how many more there are.
html-blocked-more = { $count } more

## Why there is no page

# { $path }: the file or the folder the HTML came from.
html-not-opened = Couldn’t open the HTML ({ $path })
html-page-not-opened = Couldn’t open the page ({ $path })
html-open-again = Open again
# { $server }: a working server.
html-offline = { $server } is offline. The page will show here once it’s connected.
# { $error }: why, a sentence.
html-source-not-read = Couldn’t read the source. { $error }
