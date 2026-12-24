# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

# { $name }: a working server.
dialogs-daemon-too-old = sina sin e ilo gasho-daemon lon { $name } tawa 0.9.0 anu sin la sina ken kepeken e ona.
# Beside a working server's name, as common-folder is beside a folder.
dialogs-working-server = ilo pali
# Beside a worktree's name, or in dialogs-repo-unregister-staying.
dialogs-sessions = tenpo pali { $count }
# The button of a dialog that renames, and the same while it does.
dialogs-rename-run = o ante
dialogs-renaming = mi ante e nimi…
# Before a colon and why, as dialogs-not-deleted and dialogs-end-outside-failed.
dialogs-not-renamed = mi ken ala ante e nimi
dialogs-not-deleted = mi ken ala weka
# At the top of the window: the session or the worktree { $name } was not deleted, for { $error }, a sentence.
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = tenpo pali li lon ala

## Registering repositories

dialogs-repos-title = kulupu pi poki pali
dialogs-repos-note = ilo Gasho li jo e poki pali la worktree ona li lon poka. toki ala li lon la ona li awen lon. ilo pali ale li jo e kulupu ona.
dialogs-repos-no-server = ilo pali li lon ala.
dialogs-repos-old = ilo gasho-daemon lon ilo pali ni li sin ala. tan ni la mi ken ala kama jo e poki pali. o sin e ilo gasho-daemon.
dialogs-repos-offline = ilo pali li linja la poki pali ona li kama lon ni.
dialogs-repos-none = poki pali li lon ala.
# Beside a repository.
dialogs-repos-worktrees = worktree { $count }
# Takes a repository off the list; its folder stays.
dialogs-repos-unregister = o jo ala
dialogs-repos-unregistering = mi jo ala e ona…
dialogs-repos-not-unregistered = pakala. mi awen jo e ona.
dialogs-repos-offered = poki pali ken
dialogs-repos-search = o alasa kepeken nimi anu nasin
dialogs-repos-no-match = poki pali ala li sama.
dialogs-repos-offers-old = ilo gasho-daemon lon ilo pali ni li sin ala. tan ni la mi ken ala pana e poki pali ken. o sin e ilo gasho-daemon.
dialogs-repos-none-trusted = ilo Claude Code li pilin pona tawa poki, taso poki pali git li lon ala ona.
dialogs-repos-all-registered = ilo Claude Code li pilin pona tawa poki la mi jo e poki pali ale lon ona.
# Over the field of the folder's path.
dialogs-repos-other-folder = o kama jo e poki ante (poki li worktree anu poki mama worktree la mi kama jo e poki pali ona)
dialogs-repos-register = o kama jo
dialogs-repos-not-absolute = o pana e nasin ale tawa poki.
dialogs-repos-registered = mi kama jo e ona: { $path }
dialogs-repos-not-registered = mi ken ala kama jo e ona.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = sina wile ala wile e ni: mi jo ala e poki pali?
dialogs-repo-unregister-does = { $name } li weka tan kulupu pi { $server }. poki en lipu li awen lon.
# { $sessions } is dialogs-sessions.
dialogs-repo-unregister-staying = worktree { $count } li jo e tenpo pali ({ $sessions }). ona li awen lon kulupu.
dialogs-repo-unregister-leaving = worktree { $count } li jo ala e tenpo pali. ona li weka tan kulupu.
dialogs-repo-unregister-run = o jo ala
dialogs-repo-unregister-running = mi jo ala e ona…
dialogs-repo-unregister-failed = pakala. mi awen jo e ona.

## Naming a worktree, and several at once

dialogs-worktree-name-note = nimi ni li lon poka. nimi palisa li len. nimi li sama lon ilo ale. nimi li weka la nimi palisa li kama sin.
dialogs-worktree-name-clear = o weka e nimi
dialogs-worktree-names-title = o ante e nimi pi worktree { $count }
dialogs-worktree-names-note = toki alasa li lon nimi la toki sin li kama lon ma ona (nimi li lon ala la mi lukin e nimi palisa).
dialogs-worktree-names-search = toki alasa
dialogs-worktree-names-replace = toki sin
# What a worktree is called after: its name becomes empty, and its branch shows.
dialogs-worktree-names-cleared = { $branch } (nimi li weka)
dialogs-worktree-names-unchanged = ante ala
dialogs-worktree-names-run = o ante e nimi { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = sina wile ala wile weka e worktree?
# What deleting it does, or deleting several, by what is in them: no session, { $count }, or { $count } of Claude Code
# alone.
dialogs-worktree-remove-does = mi weka e poki worktree (git worktree remove).
dialogs-worktree-remove-ends = mi pini e tenpo pali { $count } lon insa, li weka e poki worktree (git worktree remove).
dialogs-worktree-remove-ends-claude = mi pini e ilo Claude Code pi tenpo pali { $count } lon insa, li weka e poki worktree (git worktree remove).
# Right after one of the three above.
dialogs-worktree-remove-stops = { " " }tenpo pali li pali la pali ona li pini lon insa.
dialogs-worktree-remove-kept = lipu toki li awen lon { $server }.
dialogs-worktree-remove-branch = o weka e palisa { $branch } pi ilo pali ni
dialogs-worktree-remove-forced = o weka e poki e ante ona
# In place of the branch's name.
dialogs-worktree-no-branch = (ala)
# One of these two, or both listed, are the { $changes } of dialogs-worktree-kept and dialogs-bulk-remove-has.
dialogs-changes-uncommitted = ante pi awen ala { $count }
dialogs-changes-unpushed = ante awen pi push ala { $count }
dialogs-worktree-kept = { $changes } li lon. tan ni la mi weka ala. sina weka la ona li weka sama.
# Why it cannot be deleted now, as dialogs-worktree-server-gone.
dialogs-worktree-removing = mi weka e ona.
dialogs-worktree-server-gone = ilo pali li lon ala kulupu.
dialogs-bulk-remove-title = sina wile ala wile weka e worktree { $count }?
dialogs-bulk-remove-kept = lipu toki li awen lon ilo pali ona.
dialogs-bulk-remove-left-out = worktree ni li awen
dialogs-bulk-remove-branches = o weka e palisa ona lon ilo pali
# Under a worktree that was not deleted.
dialogs-bulk-remove-has = { $changes } li lon
dialogs-bulk-remove-with-changes = worktree { $count } li jo e ante pi awen ala, anu ante awen pi push ala. tan ni la mi weka ala e ona. sina weka la ante ni li weka sama.
# Beside a worktree's name.
dialogs-bulk-remove-done = mi weka e ona
dialogs-bulk-remove-run = o weka e poki { $count }
dialogs-bulk-remove-running = mi weka… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = toki pi worktree ni la sina wile ala wile e ni: ona li tawa ilo Gasho?
dialogs-end-outside-note = toki ni li open lon ilo Gasho ala (ilo Orca anu ilo sitelen). mi pini e ilo Claude Code ona.
dialogs-end-outside-working = toki ni li open lon ilo Gasho ala (ilo Orca anu ilo sitelen). mi pini e ilo Claude Code ona. toki li pali la pali ona li pini lon insa.
dialogs-end-outside-kept = lipu toki li awen lon { $server }. toki pini lon poka pi lipu lili li ken open sin e ona lon ilo Gasho.
dialogs-end-outside-run = o pini e toki
dialogs-end-outside-running = mi pini e toki…
dialogs-end-outside-failed = mi ken ala pini e toki
dialogs-end-outside-changed = toki anu pali li ante. o lukin e kulupu. ni li pini la o luka sin e “o pini e toki”.
dialogs-end-outside-none-left = toki ante ala li ken pini.
dialogs-end-outside-no-server = ilo pali ona li lon ala.
dialogs-end-outside-offline = ilo pali ona li linja ala.
dialogs-end-outside-old = ilo pali ni li ken ala pini e toki pi ilo Gasho ala.

## Forking a session

dialogs-fork-title = o kama tu
dialogs-fork-note = tenpo pali sin li open lon poki sama, li jo e toki ale pi tenpo pini. tenpo pali nanpa 1 li awen, sina ken awen toki lon ona.
dialogs-fork-name = nimi pi tenpo pali sin (ona li lon ilo Anthropic)
dialogs-fork-name-codex = nimi pi tenpo pali sin (ona li lon ilo Codex)
# The name a fork of the session { $name } gets unless another is typed, kept with the session.
dialogs-fork-name-of = { $name } (sin)
dialogs-fork-name-empty = o pana e nimi.
dialogs-fork-name-long = nimi li ken jo e sitelen 60 taso.
dialogs-fork-name-control = nimi li ken ala jo e linja sin e sitelen len.
# { $name }: an account.
dialogs-fork-account-own = { $name } (sama tenpo pali nanpa 1)
dialogs-fork-run = o kama tu
dialogs-fork-running = mi open…
dialogs-fork-failed = ona li ken ala kama tu.
dialogs-fork-opened = mi open e tenpo pali sin.

## Renaming a session

dialogs-session-rename-claude = ni li ante e nimi lon ilo Gasho, lon ilo Anthropic. mi toki e ona tawa ilo Claude Code kepeken /rename (ona li pali la mi awen e pini pali).
dialogs-session-rename-codex = ni li ante e nimi lon ilo Gasho, lon ilo Codex.
dialogs-session-rename-antigravity = ni li ante e nimi lon ilo Gasho. nimi toki lon ilo Antigravity li ante ala.
dialogs-session-rename-qwen = ni li ante e nimi lon ilo Gasho. nimi toki lon ilo Qwen Code li ante ala.
dialogs-session-renamed = nimi li ante.
dialogs-session-not-renamed = mi ken ala ante e nimi.

## Deleting a session

dialogs-session-remove-title = sina wile ala wile weka e tenpo pali?
dialogs-session-remove-does = “{ $name }” li weka tan kulupu Gasho.
dialogs-session-remove-does-claude = ilo Claude Code pi “{ $name }” li pini, li weka tan kulupu Gasho.
# This and the next come right after one of the two above.
dialogs-session-remove-stops = { " " }pali li pini lon insa.
dialogs-session-remove-unsent = { " " }pana kama { $count } li weka.
dialogs-session-remove-kept = lipu toki li awen lon { $server }. toki pini lon poka pi lipu lili li ken open sin e ona.
dialogs-session-remove-kept-terminal = lipu toki li awen lon { $server }. { $command } lon ilo sitelen li ken open sin e ona.
dialogs-session-remove-kept-codex = toki li awen lon ilo Codex. codex resume lon { $server } li ken open e ona.
dialogs-session-remove-kept-agent = toki li awen lon ilo { $agent } lon { $server }. toki pini lon poka pi lipu lili li ken open sin e ona (sitelen pana li kama sin ala).

## The menus a right click opens

dialogs-menu-rename = o ante e nimi…
dialogs-menu-delete = o weka…
# Takes a repository off the list; its folder stays. The next names it, in the menu of its worktree.
dialogs-menu-unregister = o jo ala…
dialogs-menu-unregister-named = o jo ala e { $name }…
dialogs-menu-worktrees = worktree { $count } pi wile sina
dialogs-menu-worktrees-kept = worktree ni ale li ken ala weka.
dialogs-menu-fork = o kama tu…
dialogs-menu-pin = o awen lon open
dialogs-menu-unpin = o awen ala lon open
# Over the kinds of accounts to add.
dialogs-menu-account-add = o kama jo lon { $server }
dialogs-menu-account-add-old = sina sin e ilo gasho-daemon la sina ken kepeken e ni
# { $provider }: a kind of accounts, such as Codex.
dialogs-menu-account-default = o nanpa wan pi ilo { $provider }
# Checked while the account is in the Cyber Verification Program.
dialogs-menu-account-cvp = CVP li pali
dialogs-menu-account-cvp-note = tenpo pali Opus en Sonnet en Mythos la “CVP” li lon nimi pi lawa sona
# Of an API connection.
dialogs-menu-account-remove = o weka…
dialogs-menu-account-logout = o tawa selo…

## Before a button of a plugin's view does what it does

# The title and the button, for one that has no text of its own.
dialogs-plugin-button-title = sina wile ala wile?
dialogs-plugin-button-yes = o pali
