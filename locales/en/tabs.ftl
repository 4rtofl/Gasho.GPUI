# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The tabs and the header of a session.

## The notice over the tabs: Claude Code started outside Gasho in the same worktree

tabs-outside = { $count ->
    [one] { $count } conversation is open outside Gasho
   *[other] { $count } conversations are open outside Gasho
}
tabs-outside-move = Move to Gasho

## The tabs

tabs-header-hide = Hide header
tabs-header-show = Show header
tabs-launch = Start a new session in this worktree
# On a tab's ×. The … is for the question asked first.
tabs-delete-asks = Delete…
# On a tab: the session, and the account it runs with.
tabs-session-of-account = { $session } ({ $account })
tabs-account = Account: { $account }
tabs-background = { $count ->
    [one] { $count } task running in the background
   *[other] { $count } tasks running in the background
}
tabs-order-not-saved = Couldn’t save the order of the tabs. { $error }
tabs-not-pinned = Couldn’t pin the tab.
tabs-not-unpinned = Couldn’t unpin the tab.
# The one tab of the sessions a Reaction started.
tabs-reaction = Reaction

## The past conversations, under the button before the tabs

tabs-history-tip = Reopen a past conversation
tabs-history = Past conversations
# { $agent }: Claude Code, Codex….
tabs-history-agent-account = { $agent } account
# Among the accounts to open them with: the one each conversation ran with.
tabs-history-own-account = Same as before
tabs-history-loading = Loading…
tabs-history-untitled = (Untitled conversation)
tabs-history-empty = There are no past conversations to reopen.
# The button under what is told of a conversation opened again: opens its session.
tabs-history-open = Open

## The header

# Back to the home.
tabs-home = Home
tabs-session-account = This session’s account (not the default)
# { $model }: the model asked for through an API key.
tabs-session-api = This session’s API connection ({ $model })
# Of a session whose account is not the default, after where it is.
tabs-header-account = Account: { $account }
tabs-files = Files
tabs-files-tip = Open the files in this session’s folder
# { $ago }: how long ago, such as 3 hours ago.
tabs-last-active = Last active { $ago }
# { $cost }: in US dollars, such as 1.25.
tabs-cost = Cost ${ $cost }

## The session's repositories and branches, in the header

tabs-repos = Several repositories…
tabs-repos-tip = Pick a repository to open on GitHub
# Over the list of them.
tabs-repos-count = Repositories ({ $count })
tabs-repo-on-github = Open on GitHub
tabs-repo-without-github = Not on GitHub
tabs-repo-without-github-tip = It has no GitHub remote (origin)
tabs-branches = Branches…
tabs-branches-tip = Open the branch graph and switch between repositories
tabs-branch-tip = Open the branch graph
tabs-branch-on-github = Open on GitHub

## The header as an island over the conversation

# The button that has the plugins' buttons where there is no room for them.
tabs-island-more = Plugin panels
tabs-island-close = Fold the header
