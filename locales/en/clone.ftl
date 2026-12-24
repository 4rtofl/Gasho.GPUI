# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = Start a new session
clone-launch-note = Starts a session on a working server. You can type to it from Gasho.
# { $command }: claude --remote-control, in the font of code.
clone-launch-note-claude = Starts { $command } on a working server. You can type to it from Gasho, and use it from the official app too.
clone-launch-no-server = No working server can start a session. You need one that’s connected and can open terminals for sessions (see the line about terminals in gasho-daemon doctor).
# Over the field that picks one.
clone-launch-server = Working server
clone-launch-name = Name (optional)
clone-launch-name-claude = Name (optional, shown in the official app)
# In the empty field of the name, as the two after it.
clone-launch-name-by-codex = If empty, Codex names it
clone-launch-name-by-message = If empty, uses the first message
clone-launch-name-example = Example: Bobert research
clone-launch-agent = Agent
# { $name }: an account.
clone-launch-account-default = { $name } (default)
# The last of the folders to pick from.
clone-launch-other-folder = Enter another folder…
clone-launch-folder-example = /home/rg/repos/… (absolute path)
clone-launch-folders-note = The list has the folders Claude Code trusts and their parent folders. If Claude Code doesn’t trust a folder yet, you’re asked whether to trust it before the session starts there.
clone-launch-folders-note-old = The list has the folders Claude Code already trusts. To use another folder, start claude there once in a terminal and trust it.
clone-launch-start = Start
clone-launch-starting = Starting… (up to 30 seconds)
# With a warning under it, and the next as its button.
clone-launch-started = The session started.
clone-launch-open = Open session

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = Update gasho-daemon on { $server } to 0.10.0 or later to create folders and clone repositories.
clone-launch-new-folder = New folder
clone-launch-from-github = Clone from GitHub
clone-launch-new-folder-name = Name of the folder to create in the selected one
clone-launch-make = Create
clone-launch-making = Creating…
clone-launch-made = Created the folder and selected it
clone-launch-not-made = Couldn’t create the folder.
clone-launch-repo = Repository (owner/name or a GitHub URL)
clone-launch-repo-example = Example: owner/repo
clone-launch-clone-name = Folder name (optional; if empty, the repository’s name)
clone-launch-clone-name-empty = Enter a name for the folder to clone into.
# { $command }: gh repo clone, in the font of code.
clone-launch-clone-note = Runs { $command } with the GitHub CLI on { $server }. gh has to be logged in. Large repositories take a few minutes.
clone-launch-clone = Clone
clone-launch-cloning = Cloning…
clone-launch-cloned = Cloned { $repo }
clone-launch-pick-made = Use this folder

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code doesn’t trust this folder yet
clone-trust-note = If you trust it, Claude Code can read and write the files in this folder and run commands. The settings in the folder are used too (such as the permissions and hooks in .claude/settings.json). Only trust what you made yourself and repositories you know well. Claude Code remembers your choice, and you won’t be asked again.
clone-trust-warnings = Warnings from Claude Code
clone-trust-mcp = If the folder’s .mcp.json has MCP servers, Gasho doesn’t enable them (the session starts with them turned off).
clone-trust-start = Trust and start

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = Enter a folder name.
clone-folder-name-spaces = The folder name can’t start or end with a space.
clone-folder-name-reserved = Can’t use this name.
clone-folder-name-slash = Can’t use / in a folder name.
clone-folder-name-control = Can’t use line breaks or control characters in a folder name.
clone-folder-name-dash = The name can’t start with “-”.
clone-folder-name-long = The folder name is too long.
clone-repo-empty = Enter a repository to clone.
clone-repo-long = The repository’s name or URL is too long.
clone-repo-form = Enter the repository as “owner/name” or its GitHub URL.
clone-parent-empty = Enter a folder to clone into.
clone-parent-not-absolute = Enter the absolute path of the folder to clone into.

## The clone dialog: its box, and the steps under its list

clone-search-repo = Repository to clone (owner/name or URL)
clone-search-place = Find a folder, or type a path starting with /
clone-search-name = Folder name
clone-step-repo = Repository
clone-step-place = Location
clone-step-name = Name
clone-step-clone = Clone
# In place of the box once the clone has started, as the three after it and clone-failed.
clone-status-cloning = Cloning
clone-status-registering = Adding to the sidebar
clone-status-done = Done
clone-status-not-registered = Couldn’t add it

## Its list where no working server can clone

clone-no-server = No working server can clone
clone-no-server-note = You need a connected working server with gasho-daemon 0.10.0 or later.
# The heading over the working servers.
clone-servers = Working servers
clone-server-old = gasho-daemon is older than 0.10.0

## Its list of the repositories

clone-repos-mine = Your GitHub repositories
clone-repos-loading = Loading
clone-repos-matching = Matching repositories
clone-repos-no-match = No matching repositories. Type owner/name or a URL to clone it as it is.
clone-repos-failed = Couldn’t get your repositories
clone-repos-failed-hint = Type owner/name or a URL to clone it as it is.
# Under the repository typed.
clone-repo-typed = Clones exactly what you typed

## Its list of the folders to clone into

clone-place-typed = Folder you typed
# Under a folder: why it is offered.
clone-place-repos = { $count ->
    [one] Has { $count } repository you added
   *[other] Has { $count } repositories you added
}
clone-place-holder = { $count ->
    [one] Has { $count } trusted folder
   *[other] Has { $count } trusted folders
}
clone-place-trusted = Trusted by Claude Code
clone-place-no-match = No matching folders. Type a path starting with / to clone into that folder.
# At the right of a working server's name.
clone-place-server-offline = Offline, so it can’t clone now
clone-place-server-old = Can’t clone now: gasho-daemon is older than 0.10.0

## Its folder's name

clone-name-at = Clone to
clone-name-does = Clones { $repo } to { $server }
clone-name-taken = This folder already exists. Use another name.
clone-name-server-offline = Can’t clone on { $server } now because it’s offline. Pick another location.
clone-name-server-old = Can’t clone on { $server } now because its gasho-daemon is older than 0.10.0. Pick another location.

## The clone as it goes, and how it ended

# The stage after gh repo clone.
clone-stage-register = Add it to the sidebar
clone-stage-wait = Large repositories can take up to 10 minutes. You can’t close this until it’s done.
clone-done-start = Start a session here
# Also before a colon and why.
clone-failed = Couldn’t clone it
# In place of why, as clone-not-registered-unknown.
clone-failed-unknown = Couldn’t clone it.
clone-failed-again = Pick another repository
clone-not-registered = Cloned it, but couldn’t add it
clone-not-registered-unknown = The reason isn’t known.
clone-not-registered-again = Try adding it again

## The clone whose end is not known: the connection was lost

clone-lost-cloning = It may not have been cloned
clone-lost-cloning-hub = The connection to the Gasho server was lost while cloning. The clone may still be running on the working server.
clone-lost-cloning-server = The working server lost its connection to the Gasho server while cloning. The clone may still be running there.
# { $register } here and below is app-register-folder-in-panel or app-register-folder-in-menu, a sentence.
clone-lost-cloning-hint = This folder will be there once the clone is done. { $register }
clone-lost-cloning-server-hint = This folder will be there once the clone is done. Wait until the working server is connected again. { $register }
clone-lost-registering = Cloned it, but it may not have been added
clone-lost-registering-hub = The connection to the Gasho server was lost while adding it.
clone-lost-registering-server = The working server lost its connection to the Gasho server while adding it.
clone-lost-registering-hint = Not in the sidebar’s list? { $register }
clone-lost-registering-server-hint = Still not in the sidebar’s list after the working server is connected again? { $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = Created the folder: { $path }
clone-left-folder-not-made = Couldn’t create the folder: { $why }
clone-left-cloned = Cloned it to { $path }
clone-left-not-cloned = Couldn’t clone it: { $why }
clone-left-needs-trust = Claude Code is asking whether you trust the folder. Start the session again to answer.

## The panel that adds a repository, beside the worktrees' title

clone-add = Add repository
clone-add-search = Search, or type a path starting with /
clone-add-from-github = Clone from GitHub…
clone-add-offered = Repositories to add
clone-add-typed = Folder you typed
# Over the repositories added that cannot be read, each with why and the next as its button.
clone-add-unreadable = Repositories that can’t be read
clone-add-unregister = Remove
# Beside a repository added just now, with the next as its button.
clone-add-done = Added
clone-add-start = Start session
# Beside a repository added before.
clone-add-registered = Already added
# In place of why.
clone-add-failed = Couldn’t add it.
# At the top of the window: the repository { $name } was not added, for { $why }, a sentence.
clone-add-refused = Adding { $name }: { $why }

## What the panel says in place of repositories

clone-add-no-server = There are no working servers.
clone-add-none-connected = No working server is connected.
clone-add-server-offline = { $server } is offline. You can add repositories once it’s connected.
clone-add-server-old = gasho-daemon on { $server } is too old to add repositories. Update gasho-daemon.
clone-add-offers-old = gasho-daemon on { $server } is too old to suggest repositories. Update gasho-daemon to see suggestions.
clone-add-no-match =
    No matching repositories.
    Type a path starting with / to add a folder that isn’t listed.
clone-add-none-trusted =
    There are no Git repositories in the folders Claude Code trusts.
    Type a path starting with / to add another folder.
clone-add-all-registered =
    All the repositories found have been added.
    Type a path starting with / to add another folder.

## The sidebar's list while it is empty

clone-add-none-yet = No repositories yet.
clone-add-none-shown = No repositories to show.
