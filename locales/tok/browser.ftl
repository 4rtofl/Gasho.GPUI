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

## Clearing the data (src/ui/dialogs/browser_data.rs)

browser-data-title = sina wile ala wile weka e cookie e sona awen?
# { $session }: the name of a session.
browser-data-note = sina open e lipu lon ilo lipu pi “{ $session }” la sina tawa selo tan ona.
browser-data-clear-now = o weka
browser-data-clearing = mi weka e ni…
browser-data-not-open = ilo lipu li open ala.
