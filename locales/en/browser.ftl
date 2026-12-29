# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = Open IntegratedBrowser
browser-close = Close IntegratedBrowser
# While the panel is closed. { $agent }: who works in the session, "Claude".
browser-open-acting = Open IntegratedBrowser ({ $agent } is in control)

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = New tab
browser-close-tab = Close tab
# Makes the panel as wide as the conversation and itself together, over the conversation.
browser-widen = Expand over the conversation
browser-put-beside = Put back beside the conversation
# To the page after this one, beside common-back.
browser-go-forward = Forward
# Stops reading the page.
browser-stop-loading = Stop
# The button of the menu with the page's width and what is done with the page.
browser-more-actions = More
browser-address-hint = URL or port number

## The menu 「その他」

browser-page-width = Page width
# As wide as the panel is.
browser-width-of-panel = Panel width
browser-width-of-tablet = Tablet
browser-width-of-phone = Phone
browser-open-in-default = Open in default browser
browser-clear-site-data = Clear cookies and saved data

## The pages offered

browser-ports = Ports in use
# { $server }: a working server.
browser-ports-of = Ports in use on { $server }
browser-recent-pages = Recent pages

## Why there is no page

browser-starting = Opening the browser…
browser-not-opened = Couldn’t open the browser
browser-no-chromium = Chromium isn’t installed
# { $server }: a working server.
browser-needs-chromium = To use the browser, Chromium has to be downloaded to { $server }.
browser-fetch-chromium = Download Chromium
browser-fetching-chromium = Downloading Chromium
# { $place }: a host, with its port where the address has one.
browser-unreachable = Can’t connect to { $place }
# { $server }: a working server.
browser-port-unused = No program on { $server } is listening on this port.
# { $place }: a host with its port.
browser-open-place = Open { $place }
browser-reconnecting = Reconnecting to the Gasho server…
browser-server-unknown = Nothing is known about this working server.
browser-old-daemon = This working server’s gasho-daemon is too old to open a browser. Update gasho-daemon.
browser-session-gone = This session isn’t on the working server.

## Errors

browser-only-web = Only http and https addresses can be opened.
browser-address-unreadable = Can’t read this address.
browser-address-too-long = This address is too long.
# { $error }: why, a sentence.
browser-not-copied = Couldn’t copy. { $error }
browser-copied-in-part = The selected text is long, so only the first 100,000 characters were copied.
browser-paste-too-long = The text to paste is too long (64 KB at most).

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = { $count ->
    [one] Showing only the first option
   *[other] Showing only the first { $count } options
}

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

# The button that starts picking the elements to comment on.
browser-comment-add = Add comment
# Ends the picking, over the same button.
browser-comment-end = Finish (Esc)
browser-comment-hint = Write a comment
# The switch that sends each comment to the agent as it is written.
browser-comment-post-now = Post right away
# The bubble's button: sends the comment at once.
browser-comment-post = Post
# The bubble's button: puts the comment in the stack.
browser-comment-put = Add
browser-comment-delete = Delete
# The connection was lost before it was known whether the comment was sent.
browser-comment-maybe-sent = May not have been sent
# The stack: the list, beside the page, of the comments not sent yet.
browser-comments-show = Show comment stack
browser-comments-hide = Close comment stack
browser-comments-post-all = Post all comments
browser-comments-post-all-now = Post all
browser-comments-count = { $count ->
    [one] { $count } comment
   *[other] { $count } comments
}
browser-comments-none = There are no comments.
# What failed, before 「: 」 and why.
browser-comments-not-sent = Couldn’t send the comments
# { $why }: a sentence.
browser-comments-not-sent-why = Couldn’t send the comments. { $why }
browser-session-takes-none = Nothing can be sent to this session right now.
browser-comments-answer-first = Answer the question or permission request first, then post.
browser-comments-too-long = Up to { $max } characters can be sent at once. Remove some comments or shorten them.
# { $error }: why, a sentence.
browser-comment-post-now-not-kept = Couldn’t save the “Post right away” setting. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = Attach a screenshot to the conversation
browser-console-attach = Attach to conversation
browser-console-errors = { $count ->
    [one] Console ({ $count } error)
   *[other] Console ({ $count } errors)
}
browser-console-empty = Nothing here yet.
# The first line of the file. { $page }: the page's address.
browser-console-of = { $count ->
    [one] Console of { $page } ({ $count } entry)
   *[other] Console of { $page } ({ $count } entries)
}

## The agent that operates the browser (src/ui/browser_panel/agent.rs). { $agent }: "Claude"

browser-agent-acting = { $agent } is in control
browser-agent-held = You’re in control. { $agent } is waiting
# The button beside browser-agent-acting: the person operates the tab in the agent's place.
browser-agent-take = Take over
# The button beside browser-agent-held.
browser-agent-give = Give back to { $agent }

## What the agent's cursor says it does (crates/core/src/browser/cursor.rs). { $name }: what an element of the page is
## called, or, where there is none, the text without -of.

browser-cursor-move-of = Point at “{ $name }”
browser-cursor-click-of = Click “{ $name }”
browser-cursor-click = Click
browser-cursor-type-of = Type in “{ $name }”
browser-cursor-type = Type
browser-cursor-key-of = Press a key in “{ $name }”
browser-cursor-key = Press a key
browser-cursor-scroll-of = Scroll “{ $name }”
browser-cursor-scroll = Scroll
browser-cursor-navigate-of = Open “{ $name }”
browser-cursor-navigate = Open a page
browser-cursor-read-of = Read “{ $name }”
browser-cursor-read = Read the page
browser-cursor-console-of = Read the Console of “{ $name }”
browser-cursor-console = Read the Console
browser-cursor-screenshot-of = Take a screenshot of “{ $name }”
browser-cursor-screenshot = Take a screenshot

## A question of a session that asks for a site (src/ui/composer.rs). { $site }: its address. The rest of the card is of
## senju.ftl, which a question that asks for a screen has too

browser-ask-heading = Browser permission
browser-ask = Control { $site }
# What senju-answer-session says under the pointer.
browser-ask-session-tip = Open and control { $site } in the browser for the rest of this session

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = Clear cookies and saved data?
# { $session }: the name of a session.
browser-data-note = You’ll be logged out of the sites opened in the browser of “{ $session }”.
browser-data-clear-now = Clear
browser-data-clearing = Clearing…
browser-data-not-open = The browser isn’t open.
