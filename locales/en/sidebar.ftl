# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = Home
sidebar-devices = Devices
# Beside 端末: a gasho-daemon or the Gasho server can be updated.
sidebar-devices-update = Update
sidebar-plugins = Plugins
sidebar-automations = Automations
sidebar-more = More tools
# { $name }: the plugin a row above it is of.
sidebar-more-plugin = { $name } plugin
sidebar-more-settings = Customize the sidebar
sidebar-settings = Settings
sidebar-accounts = Accounts
# Beside アカウント: an account has to be logged in to again.
sidebar-accounts-login = Log in
# What the mark on an item tells while the items show as icons alone, after the item's name.
sidebar-mark-updates = { $count ->
    [one] { $count } update available
   *[other] { $count } updates available
}
sidebar-mark-notices = { $count ->
    [one] { $count } notification
   *[other] { $count } notifications
}
sidebar-mark-update = Update available
# At the top of a narrow window, while the Gasho server is not connected.
sidebar-reconnecting = Reconnecting…

## The Reactions

sidebar-reactions-none = No Reactions yet
sidebar-reactions-unfold = Expand
sidebar-reactions-fold = Collapse
# The title of those left out of the row, the one that ran last first.
sidebar-reactions-by-run = Last run first
# In place of when a Reaction ran last.
sidebar-reactions-not-run = Hasn’t run yet

## The list of worktrees

sidebar-worktrees = Worktrees
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-worktrees-of = Worktrees · { $repos }
# The buttons at the title's right, under the pointer.
sidebar-clone = Clone a repository
sidebar-order-reset = Restore last-used order
# The list of the sessions a plugin makes in the sidebar, where it cannot be shown. { $why }: why, such as the first of them.
sidebar-list-not-started = Hasn’t started yet
sidebar-list-not-shown = Showing worktrees because { $plugin }’s list can’t be shown (the plugin’s screen says why).
sidebar-list-trouble = Session list in the sidebar: { $why }
# At a worktree's right, in little room: it is being deleted, or a session in it waits for the person.
sidebar-worktree-deleting = Deleting
sidebar-worktree-waiting = Waiting
# The mark that shows the worktrees nested under one, or hides them.
sidebar-worktree-unfold = Expand
sidebar-worktree-fold = Collapse
# What a worktree with a name of its own is: its branch, or its folder.
sidebar-worktree-branch = Branch { $branch }
sidebar-worktree-folder = Folder { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = Filter by repository
sidebar-filter-grouping = Group by
sidebar-filter-flat = None
sidebar-filter-by-repo = Repository
sidebar-filter-by-status = Working or idle
# Under headings the person makes, each worktree put there by hand.
sidebar-filter-by-hand = Your own statuses
sidebar-filter-view = View
sidebar-filter-nest = Nest worktrees
sidebar-filter-manage = Add or remove repositories…
# The button that opens it, under the pointer; { $states } is the two after it, with common-comma between.
sidebar-filter-button = Filter and group
sidebar-filter-button-on = Filter and group ({ $states })
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-filter-on-repos = filter: { $repos }
# { $grouping }: such as sidebar-filter-by-repo.
sidebar-filter-on-grouping = group by: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = Waiting for you
sidebar-group-waiting-tip = Worktrees with a session waiting for you to answer a permission request or a question, or to approve a plan
sidebar-group-busy = Working
sidebar-group-busy-tip = Worktrees with a session where Claude is working
sidebar-group-idle = Idle
sidebar-group-idle-tip = Worktrees where Claude is ready for your next prompt
sidebar-group-offline-tip = Worktrees with sessions on a working server that isn’t connected
sidebar-group-none = No sessions
sidebar-group-none-tip = Worktrees without sessions (those whose sessions have ended, and those of added repositories, including ones on a working server that isn’t connected)
sidebar-group-other = Other
sidebar-group-outside = Outside repositories
sidebar-group-outside-tip = { $machine } · Folders outside repositories
# Beside a repository's name, where another has the same and the folder of this one is not known.
sidebar-group-folder-unknown = Unknown folder
# At a folded heading's right: how many of its worktrees wait for the person.
sidebar-group-waiting-count = { $count } waiting

## Starting a session from a heading

# { $group }: the heading, such as a repository's name.
sidebar-launch-in = Start a new session in { $group }
sidebar-launch-with-agent = Start with an agent
sidebar-launch-with-account = Start with an agent and account
sidebar-launch-failed = Couldn’t start the session.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = Resuming
sidebar-state-waiting = Waiting
sidebar-state-failed = Error
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = { $count } more

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = Enter a name.
sidebar-name-too-long = Names can be up to { $count } characters long.
sidebar-name-control = Names can’t contain line breaks or control characters.
sidebar-delete-outside = Folders outside a Git repository can’t be deleted from Gasho.
sidebar-delete-main = A repository’s main worktree (the repository’s folder itself) can’t be deleted.
sidebar-delete-outdated = The gasho-daemon on { $machine } is too old to delete worktrees. Update gasho-daemon.
sidebar-remove-outdated = The gasho-daemon on { $machine } is too old to remove repositories. Update gasho-daemon.
sidebar-remove-not-added = This repository hasn’t been added on { $machine }.
