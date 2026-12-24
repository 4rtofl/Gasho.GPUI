# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The dialogs.

## Several of the dialogs

# { $name }: a working server.
dialogs-daemon-too-old = Update gasho-daemon on { $name } to 0.9.0 or later to use this.
# Beside a working server's name, as common-folder is beside a folder.
dialogs-working-server = Working server
# Beside a worktree's name, or in dialogs-repo-unregister-staying.
dialogs-sessions = { $count ->
    [one] { $count } session
   *[other] { $count } sessions
}
# The button of a dialog that renames, and the same while it does.
dialogs-rename-run = Rename
dialogs-renaming = Renaming…
# Before a colon and why, as dialogs-not-deleted and dialogs-end-outside-failed.
dialogs-not-renamed = Couldn’t rename it
dialogs-not-deleted = Couldn’t delete it
# At the top of the window: the session or the worktree { $name } was not deleted, for { $error }, a sentence.
dialogs-not-removed = “{ $name }”: { $error }
dialogs-session-gone = Couldn’t find the session

## Registering repositories

dialogs-repos-title = Add or remove repositories
dialogs-repos-note = The worktrees of a repository you add show in the sidebar even without a conversation in Gasho. Each working server has its own repositories.
dialogs-repos-no-server = There are no working servers.
dialogs-repos-old = gasho-daemon on this working server is too old to add repositories. Update gasho-daemon.
dialogs-repos-offline = The repositories you added show here once it’s connected.
dialogs-repos-none = No repositories have been added.
# Beside a repository.
dialogs-repos-worktrees = { $count ->
    [one] { $count } worktree
   *[other] { $count } worktrees
}
# Takes a repository off the list; its folder stays.
dialogs-repos-unregister = Remove
dialogs-repos-unregistering = Removing…
dialogs-repos-not-unregistered = Couldn’t remove it.
dialogs-repos-offered = Repositories to add
dialogs-repos-search = Filter by repository name or path
dialogs-repos-no-match = No matching repositories.
dialogs-repos-offers-old = gasho-daemon on this working server is too old to suggest repositories. Update gasho-daemon to see suggestions.
dialogs-repos-none-trusted = There are no Git repositories in the folders Claude Code trusts.
dialogs-repos-all-registered = All the repositories in the folders Claude Code trusts have been added.
# Over the field of the folder's path.
dialogs-repos-other-folder = Add a folder that isn’t listed (for a worktree, or a folder of worktrees, this adds their repository)
dialogs-repos-register = Add
dialogs-repos-not-absolute = Enter the folder’s absolute path.
dialogs-repos-registered = Added { $path }
dialogs-repos-not-registered = Couldn’t add it.

## Taking a repository off, from its heading's menu

dialogs-repo-unregister-title = Remove this repository?
dialogs-repo-unregister-does = Removes { $name } from the repositories added on { $server }. Its folders and files aren’t deleted.
# { $sessions } is dialogs-sessions.
dialogs-repo-unregister-staying = { $count ->
    [one] { $count } worktree with sessions ({ $sessions }) stays in the list after this.
   *[other] { $count } worktrees with sessions ({ $sessions }) stay in the list after this.
}
dialogs-repo-unregister-leaving = { $count ->
    [one] { $count } worktree without sessions leaves the list.
   *[other] { $count } worktrees without sessions leave the list.
}
dialogs-repo-unregister-run = Remove
dialogs-repo-unregister-running = Removing…
dialogs-repo-unregister-failed = Couldn’t remove the repository.

## Naming a worktree, and several at once

dialogs-worktree-name-note = The sidebar shows this name instead of the branch, on every device. Clear the name to go back to the branch.
dialogs-worktree-name-clear = Clear name
dialogs-worktree-names-title = { $count ->
    [one] Rename { $count } worktree
   *[other] Rename { $count } worktrees
}
dialogs-worktree-names-note = Replaces the text you search for everywhere in the current names (or the branch, where there’s no name).
dialogs-worktree-names-search = Search for
dialogs-worktree-names-replace = Replace with
# What a worktree is called after: its name becomes empty, and its branch shows.
dialogs-worktree-names-cleared = { $branch } (name cleared)
dialogs-worktree-names-unchanged = No change
dialogs-worktree-names-run = Rename { $count }

## Deleting a worktree, and several at once

dialogs-worktree-remove-title = Delete this worktree?
# What deleting it does, or deleting several, by what is in them: no session, { $count }, or { $count } of Claude Code
# alone.
dialogs-worktree-remove-does = Deletes the files on disk (git worktree remove).
dialogs-worktree-remove-ends = { $count ->
    [one] Ends the { $count } session inside and deletes the files on disk (git worktree remove).
   *[other] Ends the { $count } sessions inside and deletes the files on disk (git worktree remove).
}
dialogs-worktree-remove-ends-claude = { $count ->
    [one] Quits Claude Code in the { $count } session inside and deletes the files on disk (git worktree remove).
   *[other] Quits Claude Code in the { $count } sessions inside and deletes the files on disk (git worktree remove).
}
# Right after one of the three above.
dialogs-worktree-remove-stops = { " " }Sessions still working stop partway.
dialogs-worktree-remove-kept = The conversations stay on { $server }.
dialogs-worktree-remove-branch = Also delete the local branch { $branch }
dialogs-worktree-remove-forced = Discard changes and delete
# In place of the branch's name.
dialogs-worktree-no-branch = (none)
# One of these two, or both listed, are the { $changes } of dialogs-worktree-kept and dialogs-bulk-remove-has.
dialogs-changes-uncommitted = { $count ->
    [one] { $count } uncommitted change
   *[other] { $count } uncommitted changes
}
dialogs-changes-unpushed = { $count ->
    [one] { $count } unpushed commit
   *[other] { $count } unpushed commits
}
dialogs-worktree-kept = It wasn’t deleted because it has { $changes }. Deleting it would lose them.
# Why it cannot be deleted now, as dialogs-worktree-server-gone.
dialogs-worktree-removing = It’s being deleted.
dialogs-worktree-server-gone = Its working server is no longer in the list.
dialogs-bulk-remove-title = { $count ->
    [one] Delete { $count } worktree?
   *[other] Delete { $count } worktrees?
}
dialogs-bulk-remove-kept = The conversations stay on their working servers.
dialogs-bulk-remove-left-out = Worktrees that won’t be deleted
dialogs-bulk-remove-branches = Also delete their local branches
# Under a worktree that was not deleted.
dialogs-bulk-remove-has = It has { $changes }
dialogs-bulk-remove-with-changes = { $count ->
    [one] { $count } worktree wasn’t deleted because it has uncommitted changes or unpushed commits. Deleting it would lose them.
   *[other] { $count } worktrees weren’t deleted because they have uncommitted changes or unpushed commits. Deleting them would lose those changes.
}
# Beside a worktree's name.
dialogs-bulk-remove-done = Deleted
dialogs-bulk-remove-run = { $count ->
    [one] Delete { $count } worktree
   *[other] Delete { $count } worktrees
}
dialogs-bulk-remove-running = Deleting… ({ $done }/{ $of })

## Ending the Claude Code of the conversations opened outside Gasho

dialogs-end-outside-title = Move this worktree’s conversations to Gasho?
dialogs-end-outside-note = Quits Claude Code in these conversations, open outside Gasho (in Orca or a terminal).
dialogs-end-outside-working = Quits Claude Code in these conversations, open outside Gasho (in Orca or a terminal). Conversations still working stop partway.
dialogs-end-outside-kept = The conversations stay on { $server }. You can reopen the ones you want to continue in Gasho, from the past conversations to the left of the tabs.
dialogs-end-outside-run = Quit Claude Code
dialogs-end-outside-running = Quitting…
dialogs-end-outside-failed = Couldn’t quit Claude Code
dialogs-end-outside-changed = The conversations, or whether they’re working, have changed. Check the list, then press “Quit Claude Code” again.
dialogs-end-outside-none-left = There are no sessions outside Gasho left to end.
dialogs-end-outside-no-server = Couldn’t find the working server.
dialogs-end-outside-offline = The working server is offline.
dialogs-end-outside-old = This working server can’t end sessions outside Gasho.

## Forking a session

dialogs-fork-title = Fork
dialogs-fork-note = Starts a new session in the same folder with the conversation so far. You can keep using the original session.
dialogs-fork-name = Name of the new session (also shown in the official app)
dialogs-fork-name-codex = Name of the new session (also shown in Codex)
# The name a fork of the session { $name } gets unless another is typed, kept with the session.
dialogs-fork-name-of = { $name } (fork)
dialogs-fork-name-empty = Enter a name.
dialogs-fork-name-long = The name can have up to 60 characters.
dialogs-fork-name-control = Can’t use line breaks or control characters in the name.
# { $name }: an account.
dialogs-fork-account-own = { $name } (same as the original session)
dialogs-fork-run = Fork
dialogs-fork-running = Starting…
dialogs-fork-failed = Couldn’t fork the session.
dialogs-fork-opened = The fork is open.

## Renaming a session

dialogs-session-rename-claude = Changes the name in Gasho and the official app. Claude Code is told with /rename (if it’s working, once it’s done).
dialogs-session-rename-codex = Changes the name in Gasho and Codex.
dialogs-session-rename-antigravity = Changes the name in Gasho. The conversation’s title in Antigravity stays as it is.
dialogs-session-rename-qwen = Changes the name in Gasho. The conversation’s title in Qwen Code stays as it is.
dialogs-session-renamed = The name was changed.
dialogs-session-not-renamed = Couldn’t change the name.

## Deleting a session

dialogs-session-remove-title = Delete this session?
dialogs-session-remove-does = Removes “{ $name }” from Gasho’s list.
dialogs-session-remove-does-claude = Quits Claude Code in “{ $name }” and removes it from Gasho’s list.
# This and the next come right after one of the two above.
dialogs-session-remove-stops = { " " }It stops partway through its work.
dialogs-session-remove-unsent = { $count ->
    [one] { " " }{ $count } message waiting to be sent won’t be sent.
   *[other] { " " }{ $count } messages waiting to be sent won’t be sent.
}
dialogs-session-remove-kept = The conversation stays on { $server }. You can reopen it from the past conversations to the left of the tabs.
dialogs-session-remove-kept-terminal = The conversation stays on { $server }. You can reopen it with { $command } in a terminal.
dialogs-session-remove-kept-codex = The conversation stays in Codex. You can open it with codex resume on { $server }.
dialogs-session-remove-kept-agent = The conversation stays in { $agent } on { $server }. You can reopen it from the past conversations to the left of the tabs (without the images you sent).

## The menus a right click opens

dialogs-menu-rename = Rename…
dialogs-menu-delete = Delete…
# Takes a repository off the list; its folder stays. The next names it, in the menu of its worktree.
dialogs-menu-unregister = Remove…
dialogs-menu-unregister-named = Remove { $name }…
dialogs-menu-worktrees = { $count ->
    [one] { $count } worktree selected
   *[other] { $count } worktrees selected
}
dialogs-menu-worktrees-kept = None of the selected worktrees can be deleted.
dialogs-menu-fork = Fork…
dialogs-menu-pin = Pin tab
dialogs-menu-unpin = Unpin tab
# Over the kinds of accounts to add.
dialogs-menu-account-add = Add to { $server }
dialogs-menu-account-add-old = Update gasho-daemon to use this
# { $provider }: a kind of accounts, such as Codex.
dialogs-menu-account-default = Make default for { $provider }
# Checked while the account is in the Cyber Verification Program.
dialogs-menu-account-cvp = CVP enabled
dialogs-menu-account-cvp-note = Show “CVP” by the model name of Opus, Sonnet, and Mythos sessions
# Of an API connection.
dialogs-menu-account-remove = Remove…
dialogs-menu-account-logout = Log out…

## Before a button of a plugin's view does what it does

# The title and the button, for one that has no text of its own.
dialogs-plugin-button-title = Confirm
dialogs-plugin-button-yes = Continue
