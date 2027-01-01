# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The sidebar and the worktrees in it.

## Its rows for the screens

sidebar-home = tomo
sidebar-devices = ilo
# Beside 端末: a gasho-daemon or the Gasho server can be updated.
sidebar-devices-update = sin
sidebar-plugins = ilo sin
sidebar-automations = pali ilo
sidebar-more = ilo ante
# { $name }: the plugin a row above it is of.
sidebar-more-plugin = ilo sin { $name }
sidebar-more-settings = o ante e ijo poka
sidebar-settings = nasin ilo
sidebar-accounts = nimi jan
# Beside アカウント: an account has to be logged in to again.
sidebar-accounts-login = o kama insa
# What the mark on an item tells while the items show as icons alone, after the item's name.
sidebar-mark-updates = ijo { $count } li ken sin
sidebar-mark-notices = toki kama { $count } li lon
sidebar-mark-update = nanpa sin li lon
# At the top of a narrow window, while the Gasho server is not connected.
sidebar-reconnecting = mi linja sin…

## The Reactions

sidebar-reactions-none = Reaction li lon ala
sidebar-reactions-unfold = o open
sidebar-reactions-fold = o len
# The title of those left out of the row, the one that ran last first.
sidebar-reactions-by-run = pali sin li sewi
# In place of when a Reaction ran last.
sidebar-reactions-not-run = ona li pali ala

## The list of worktrees

sidebar-worktrees = worktree
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-worktrees-of = worktree · { $repos }
# The buttons at the title's right, under the pointer.
sidebar-clone = o clone e poki pali
sidebar-order-reset = o tawa nasin pi kepeken pini
# The list of the sessions a plugin makes in the sidebar, where it cannot be shown. { $why }: why, such as the first of them.
sidebar-list-not-started = ona li open ala
sidebar-list-not-shown = mi ken ala pana e kulupu pi { $plugin }. tan ni la worktree li lon ni (tan li lon lipu pi ilo sin ni).
sidebar-list-trouble = kulupu pi tenpo pali lon poka: { $why }
# At a worktree's right, in little room: it is being deleted, or a session in it waits for the person.
sidebar-worktree-deleting = mi weka
sidebar-worktree-waiting = wile e sina
# The mark that shows the worktrees nested under one, or hides them.
sidebar-worktree-unfold = o open
sidebar-worktree-fold = o len
# What a worktree with a name of its own is: its branch, or its folder.
sidebar-worktree-branch = palisa { $branch }
sidebar-worktree-folder = poki { $folder }

## Its menu: which worktrees it shows, and how

sidebar-filter-repos = o alasa kepeken poki pali
sidebar-filter-grouping = nasin kulupu
sidebar-filter-flat = kulupu ala
sidebar-filter-by-repo = kulupu pi poki pali
sidebar-filter-by-status = pali anu awen
# Under headings the person makes, each worktree put there by hand.
sidebar-filter-by-hand = kulupu pi wile sina
sidebar-filter-view = lukin
sidebar-filter-nest = worktree lon insa
sidebar-filter-manage = o ante e kulupu pi poki pali…
# The button that opens it, under the pointer; { $states } is the two after it, with common-comma between.
sidebar-filter-button = alasa en nasin kulupu
sidebar-filter-button-on = alasa en nasin kulupu ({ $states })
# { $repos }: the repositories the list is narrowed to, with common-comma between.
sidebar-filter-on-repos = alasa: { $repos }
# { $grouping }: such as sidebar-filter-by-repo.
sidebar-filter-on-grouping = nasin kulupu: { $grouping }

## The headings the worktrees are grouped under, and what each gathers

sidebar-group-waiting = wile e sina
sidebar-group-waiting-tip = worktree la tenpo pali li wile e sina: ona li wile ken, li wile sona, li wile e ni: sina ken e nasin pali
sidebar-group-busy = pali
sidebar-group-busy-tip = worktree la ilo Claude li pali lon tenpo pali
sidebar-group-idle = awen
sidebar-group-idle-tip = worktree la ilo Claude li awen e wile sina
sidebar-group-offline-tip = worktree la tenpo pali li lon, taso ilo pali li linja ala
sidebar-group-none = tenpo pali ala
sidebar-group-none-tip = worktree la tenpo pali li lon ala (tenpo pali li pini, anu ona li poki pali pi jo sina. ilo pali li linja ala la ona li ken lon ni)
sidebar-group-other = ante
sidebar-group-outside = poki pali ala
sidebar-group-outside-tip = { $machine } · poki li lon ala poki pali
# Beside a repository's name, where another has the same and the folder of this one is not known.
sidebar-group-folder-unknown = mi sona ala e poki
# At a folded heading's right: how many of its worktrees wait for the person.
sidebar-group-waiting-count = wile e sina { $count }

## Starting a session from a heading

# { $group }: the heading, such as a repository's name.
sidebar-launch-in = o open e tenpo pali sin lon { $group }
sidebar-launch-with-agent = o wile e jan ilo, o open
sidebar-launch-with-account = o wile e jan ilo e nimi jan, o open
sidebar-launch-failed = mi ken ala open.

## A session's state in a badge (src/ui/badge.rs)

sidebar-state-resuming = kama pali
sidebar-state-waiting = wile e sina
sidebar-state-failed = pakala
sidebar-failed-tip-reason = { $name }: { $reason }
sidebar-failed-tip-more = ante { $count }

## Why a worktree cannot be named so, or deleted, or a repository removed (src/worktree.rs)

sidebar-name-empty = o pana e nimi.
sidebar-name-too-long = nimi li ken jo e sitelen { $count } taso.
sidebar-name-control = nimi li ken ala jo e linja sin e sitelen len.
sidebar-delete-outside = poki li lon ala poki pali git la ilo Gasho li ken ala weka e ona.
sidebar-delete-main = worktree main li poki pali a. mi ken ala weka e ona.
sidebar-delete-outdated = ilo gasho-daemon lon { $machine } li sin ala. tan ni la mi ken ala weka e worktree. o sin e ilo gasho-daemon.
sidebar-remove-outdated = ilo gasho-daemon lon { $machine } li sin ala. tan ni la poki pali li ken ala weka tan kulupu. o sin e ilo gasho-daemon.
sidebar-remove-not-added = { $machine } li jo ala e poki pali ni.
