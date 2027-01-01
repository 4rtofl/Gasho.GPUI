# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The IntegratedBrowser: the browser of a session, which runs on its working server, in the panel beside the
### conversation.

## The button of the session's header

browser-open = o open e IntegratedBrowser
browser-close = o len e IntegratedBrowser

## The tabs and the bar (src/ui/browser_panel/look.rs)

browser-new-tab = lipu lili sin
browser-close-tab = o len e lipu lili
# Makes the panel as wide as the conversation and itself together, over the conversation.
browser-widen = o suli tawa ma toki
browser-put-beside = o tawa poka toki
# To the page after this one, beside common-back.
browser-go-forward = o tawa sinpin
# Stops reading the page.
browser-stop-loading = o pini e lukin
# The button of the menu with the page's width and what is done with the page.
browser-more-actions = ante
browser-address-hint = URL anu nanpa lupa

## The menu 「その他」

browser-page-width = suli lipu
# As wide as the panel is.
browser-width-of-panel = suli supa
browser-width-of-tablet = ilo supa
browser-width-of-phone = ilo toki
browser-open-in-default = o open lon ilo lipu nanpa wan
browser-clear-site-data = o weka e cookie e sona awen

## The pages offered

browser-ports = lupa pali
# { $server }: a working server.
browser-ports-of = lupa pali lon { $server }
browser-recent-pages = lipu pi tenpo poka

## Why there is no page

browser-starting = mi open e ilo lipu…
browser-not-opened = mi ken ala open e ilo lipu
browser-no-chromium = ilo Chromium li lon ala
# { $server }: a working server.
browser-needs-chromium = ilo lipu li wile e ilo Chromium. o kama jo e ona lon { $server }.
browser-fetch-chromium = o kama jo e Chromium
browser-fetching-chromium = mi kama jo e ilo Chromium…
# { $place }: a host, with its port where the address has one.
browser-unreachable = mi ken ala linja tawa { $place }
# { $server }: a working server.
browser-port-unused = ilo ala lon { $server } li kepeken e lupa ni.
# { $place }: a host with its port.
browser-open-place = o open e { $place }
browser-reconnecting = mi linja sin tawa ilo lawa Gasho…
browser-server-unknown = mi sona ala e ilo pali ni.
browser-old-daemon = ilo gasho-daemon lon ilo pali ni li sin ala. tan ni la mi ken ala open e ilo lipu. o sin e ilo gasho-daemon.
browser-session-gone = ilo pali li jo ala e tenpo pali ni.

## Errors

browser-only-web = mi ken open e nimi ma http anu https taso.
browser-address-unreadable = mi ken ala lukin e nimi ma ni.
browser-address-too-long = nimi ma ni li suli ike.
# { $error }: why, a sentence.
browser-not-copied = mi ken ala pali sama. { $error }
browser-copied-in-part = sitelen wile li suli. tan ni la mi pali sama e sitelen open 100,000 taso.
browser-paste-too-long = sitelen ni li suli ike. ona li ken 64 KB taso.

## The list of a page's <select> (src/ui/browser_panel/select.rs)

browser-options-cut = mi pana e ijo open { $count } taso

## The comments on the page's elements (src/ui/browser_panel/bubble.rs, stack.rs)

# The button that starts picking the elements to comment on.
browser-comment-add = o sitelen e toki lili
# Ends the picking, over the same button.
browser-comment-end = o pini (Esc)
browser-comment-hint = toki lili sina
# The switch that sends each comment to the agent as it is written.
browser-comment-post-now = pana lon tenpo ni
# The bubble's button: sends the comment at once.
browser-comment-post = o pana
# The bubble's button: puts the comment in the stack.
browser-comment-put = o kama jo
browser-comment-delete = o weka
# The connection was lost before it was known whether the comment was sent.
browser-comment-maybe-sent = mi sona ala e ni: mi pana ala pana e ona
# The stack: the list, beside the page, of the comments not sent yet.
browser-comments-show = o lukin e kulupu pi toki lili
browser-comments-hide = o len e kulupu pi toki lili
browser-comments-post-all = o pana e toki lili ale
browser-comments-post-all-now = o pana e ale
browser-comments-count = toki lili { $count }
browser-comments-none = toki lili li lon ala.
# What failed, before 「: 」 and why.
browser-comments-not-sent = mi ken ala pana e toki lili
# { $why }: a sentence.
browser-comments-not-sent-why = mi ken ala pana e toki lili. { $why }
browser-session-takes-none = tenpo ni la mi ken ala pana tawa tenpo pali ni.
browser-comments-answer-first = o pana e sona tawa toki seme anu wile ken. ni li pini la o pana e toki lili.
browser-comments-too-long = mi ken pana e sitelen { $max } taso lon tenpo wan. o weka e toki lili, anu o lili e ona.
# { $error }: why, a sentence.
browser-comment-post-now-not-kept = mi ken ala awen e nasin pi pana lon tenpo ni. { $error }

## The page's image and its Console, for the conversation (src/ui/browser_panel/attach.rs, console.rs)

browser-attach-image = o sitelen e lipu, o jo e ona lon toki
browser-console-attach = o jo e ni lon toki
browser-console-errors = Console (pakala { $count })
browser-console-empty = ijo ala li lon.

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = sina wile ala wile weka e cookie e sona awen?
# { $session }: the name of a session.
browser-data-note = sina open e lipu lon ilo lipu pi “{ $session }” la sina tawa selo tan ona.
browser-data-clear-now = o weka
browser-data-clearing = mi weka e ni…
browser-data-not-open = ilo lipu li open ala.
