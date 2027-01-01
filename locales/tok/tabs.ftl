# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = toki { $count } li open lon ilo Gasho ala
tabs-outside-move = o tawa ilo Gasho

## The tabs

tabs-header-hide = o len e sewi
tabs-header-show = o lukin e sewi
tabs-launch = o open e tenpo pali sin lon worktree ni
# On a tab's ×. The … is for the question asked first.
tabs-delete-asks = o weka…
# On a tab: the session, and the account it runs with.
tabs-session-of-account = { $session } ({ $account })
tabs-account = nimi jan: { $account }
tabs-background = pali lon monsi: { $count }
tabs-order-not-saved = mi ken ala awen e nasin pi lipu lili. { $error }
tabs-not-pinned = mi ken ala awen e lipu lili lon open.
tabs-not-unpinned = lipu lili li awen lon open. mi ken ala ante e ni.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = o open sin e toki pini
tabs-history = toki pini
# { $agent }: Claude Code, Codex….
tabs-history-agent-account = nimi jan { $agent }
# Among the accounts to open them with: the one each conversation ran with.
tabs-history-own-account = nimi jan pi toki ona
tabs-history-loading = mi lukin…
tabs-history-untitled = (toki li jo ala e nimi)
tabs-history-empty = toki pini ala li lon.
# The button under what is told of a conversation opened again: opens its session.
tabs-history-open = o open

## The header

# Back to the home.
tabs-home = tomo
tabs-session-account = nimi jan pi tenpo pali ni (ona li nanpa wan ala)
# { $model }: the model asked for through an API key.
tabs-session-api = linja API pi tenpo pali ni ({ $model })
tabs-header-account = nimi jan: { $account }
tabs-files = lipu
tabs-files-tip = o open e lipu pi tenpo pali ni
# { $ago }: how long ago, such as 3 hours ago.
tabs-last-active = ante pini: { $ago }
# { $cost }: in US dollars, such as 1.25.
tabs-cost = mani ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = poki pali mute…
tabs-repos-tip = o wile e poki pali, o open e ona lon ilo GitHub
# Over the list of them.
tabs-repos-count = poki pali ({ $count })
tabs-repo-on-github = o open lon ilo GitHub
tabs-repo-without-github = GitHub ala
tabs-repo-without-github-tip = ilo GitHub (origin) li lon ala
tabs-branches = palisa…
tabs-branches-tip = o open e sitelen palisa, o ante e poki pali
tabs-branch-tip = o open e sitelen palisa
tabs-branch-on-github = o open lon ilo GitHub
tabs-island-more = supa pi ilo sin
tabs-island-close = o lili e sewi
