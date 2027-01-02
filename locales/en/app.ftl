# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

# The titles say what the Gasho server says in Japanese. { $session }: a session's name.
app-notification-done = { $session } has finished
app-notification-error = { $session } stopped with an error
app-notification-question = { $session } has a question for you
app-notification-plan = { $session } is waiting for you to approve its plan
app-notification-permission = { $session } is waiting for your permission
app-notification-idle = { $session } is ready for input
# What a desktop notification says under the session’s name.
app-notice-done = Finished
app-notice-permission = Waiting for you
app-notice-idle = Ready for input
app-notice-error = Stopped with an error
app-notification-open = Open

## Before the connection (src/ui/auth.rs)

app-connecting = Connecting to the Gasho server…
app-connect-failed = Can’t connect to the Gasho server
app-connect-failed-note = Trying again automatically. If you changed the URL, press “Reconnect”.
app-server-url = Server URL
app-reconnect = Reconnect
app-register-again = Register again
app-register-title = Register this device
app-register-note = To use Gasho, register this device with a registration code.
app-registration-code = Registration code
app-device-name = This device’s name
app-code-how = Get a registration code in either of these ways. A code can be used once, within 10 minutes.
# { $command }: gasho-hub pair.
app-code-by-command = Run { $command } on the Gasho server
app-code-by-device = On a registered device, open Gasho’s Devices screen
app-connects-to = Server: { $url }
# Opens the field of the server's URL.
app-change-server = Change

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = The Gasho server (gasho-hub) is older than this app, so some things won’t work properly. Update the Gasho server on the Devices screen.
app-outdated = The GPUI app (gasho-gpui) is older than the Gasho server, so some things won’t work properly. Update the GPUI app.
app-open-devices = Open Devices
app-open-releases = Open the GPUI app’s releases
# Over the page too: a list the Gasho server sent could not be read. An earlier one stays in the first, and nothing in
# the second.
app-list-unread-newer = Couldn’t read the new list from the Gasho server (gasho-hub). The list shown here is the previous one, so parts of it are out of date.
app-list-unread-first = Couldn’t read the list from the Gasho server (gasho-hub), so working servers and sessions can’t be shown.
# { $told }: one of the two above.
app-list-unread-update = { $told } Update the GPUI app and the Gasho server to their latest versions.
# In place of the list.
app-list-unread = Couldn’t read the list.

## A newer version of the app, on its card in the 端末 screen (src/ui/app_update.rs)

# Where the app can't replace itself: as it was installed by a package manager, for one.
app-update-by-hand = { $version } is available. Update it the same way you installed it.
# Over the command of the package manager that keeps the app.
app-update-by-package = { $version } is available. Update it with this command.
app-update-move-app = { $version } is available. To update from here, move { $app }.app to the Applications folder and reopen it.
app-update-downloading = Downloading { $version } ({ $percent }%)
app-update-checking = Checking { $version }…
# Drawn with the button app-update-leave.
app-update-ready = { $version } is ready. If you reopen the app, text you haven’t sent will be lost.
app-update-ready-unsaved = { $version } is ready. If you reopen the app, text you haven’t sent and file changes you haven’t saved will be lost.
app-update-leave = Reopen
app-update-leaving = Reopening with { $version }…
# { $why }: one of the errors of the app's own updates, below. Drawn with the button app-update-again.
app-update-failed = Couldn’t update to { $version }. { $why }.
app-update-again = Try again
app-update-open-release = Open the release
# Once the app is open again. { $version }: the one that did not go through. { $this }: the one that is open.
app-update-did-not-start = { $version } didn’t start, so the app went back to { $this }.
app-update-not-put = Couldn’t replace the app with { $version }, so it reopened as { $this }.

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

# Goes back to the home.
app-home = Home
app-worktree-not-listed = This worktree isn’t in the sidebar.
app-worktree-empty = This worktree has no sessions. Start one with the + to the right of the tabs, or reopen a past conversation from the history on the left.
app-worktree-empty-without-tabs = This worktree has no sessions. Start one, or reopen a past conversation from the history at the left of the row above.
app-worktree-of-registered = This is a worktree of a repository you added, so it stays in the sidebar as long as Git lists it.
app-worktree-of-registered-named = This is a worktree of a repository you added ({ $repo }), so it stays in the sidebar as long as Git lists it.
app-worktree-forget = Remove from sidebar
app-session-starting = Starting the session. It will appear shortly.
app-session-not-gasho = This session isn’t shown because it wasn’t started from Gasho.
app-session-missing = This session can’t be found. It has ended, or gasho-daemon on this working server isn’t connected.
# { $server }: a working server's name.
app-session-missing-on = This session can’t be found. It has ended, or gasho-daemon on { $server } isn’t connected.

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = Search worktrees, sessions, and actions
app-palette-none = Nothing matches “{ $query }”
# What the keys beside each do: ↑↓, Enter and Ctrl+K.
app-palette-move = Move
app-palette-run = Run
app-palette-toggle = Open or close
# The headings of its rows. No two of them may be the same.
app-palette-actions = Actions
app-palette-pages = Pages
app-palette-worktrees = Worktrees
app-palette-sessions = Sessions
app-palette-open-sidebar = Open the sidebar
app-palette-fold-sidebar = Collapse the sidebar
app-palette-next = Go to the next worktree
app-palette-no-next = This is the last worktree in the sidebar.
app-palette-previous = Go to the previous worktree
app-palette-no-previous = This is the first worktree in the sidebar.
# In place of the worktrees', while the sidebar lists the sessions under a plugin's categories.
app-palette-next-session = Go to the next session
app-palette-no-next-session = This is the last session in the sidebar.
app-palette-previous-session = Go to the previous session
app-palette-no-previous-session = This is the first session in the sidebar.
app-palette-delete-session = Delete the open session…
app-palette-no-session = Available while a session is open.
app-palette-new-session = New session…
app-palette-repos = Add or remove repositories…
app-palette-clone = Clone a repository…
app-palette-settings = Settings
app-palette-accounts = Accounts
# Beside a worktree given a name: what the name stands in for.
app-palette-branch = Branch { $branch }
app-palette-folder = Folder { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-heading-name = New heading’s name
app-heading-name = Heading’s name
app-filter-conversations = Filter by prompt or first line
app-search-settings = Search settings
# The code to log in to an account with.
app-login-code = Code
# The name of an API connection.
app-api-name = Example: Company inference server
app-reaction-name = Example: epic-review
app-folder-name = Example: my-workspace
app-clone-repo = owner/name or a GitHub URL
app-clone-folder = The repository’s name if empty
app-other-answer = Other (answer in your own words)
app-plan-feedback = Say what to change, and Claude will plan again
# { $agent }: an agent's name.
app-screen-feedback = Tell { $agent } why, or what to do instead (optional)

## Starting a session (src/launch.rs, src/ui/mod.rs)

# { $server }: a working server's name.
app-agent-needs-model = To use it, set a model and an API key in ~/.qwen/ on { $server }.
app-agent-needs-login = To use it, run { $command } on { $server }.
app-agent-not-checked = Can’t check { $agent } on { $server }.
# { $action }: what the + does, such as 「この worktree で新しいセッションを起動」.
app-launch-tip = { $action }: { $agent } (right-click or long-press to choose an agent)
app-folder-missing = Enter a folder.
app-launched = Started
app-launched-warning = Started ({ $warning })
app-not-launched = Couldn’t start it.
# { $worktree }: its name. { $why }: a sentence.
app-not-launched-in = New session in “{ $worktree }”: { $why }
# After what failed: 「起動できませんでした: 理由は不明です」.
app-unknown-reason = unknown reason
# Where cloning says that the folder could not be registered: in Gasho Canary, and in Gasho.
app-register-folder-in-panel = You can add this folder from “Add repository” in the sidebar.
app-register-folder-in-menu = You can add this folder from “Add or remove repositories…” in the filter menu.

## The open session (src/ui/mod.rs)

app-send-failed = Couldn’t send it
app-not-sent = Couldn’t send it.
app-task-not-stopped = Couldn’t stop it.
app-not-answered = Couldn’t send the answer.
app-cancel-failed = Couldn’t cancel it.
app-background-not-kept = Couldn’t save whether the background list is open. { $error }
app-skills-outdated = This working server’s gasho-daemon is too old to suggest skills. Update gasho-daemon.
app-skills-failed = Couldn’t load the skills: { $error }
# { $error } of the text above, where the reason is not known.
app-skills-not-loaded = unknown reason
app-skills-loading = Loading skills…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = Can’t attach files in this session.
app-attach-remove = Can’t attach files in this session. Remove the attachments.
# In the OS's window where files are picked.
app-attach-pick = Choose files to attach
app-attach-pick-failed = Couldn’t open the file picker: { $error }
app-save-where-failed = Couldn’t open the save dialog: { $error }
app-file-saved = Saved: { $path }
app-file-not-saved = Couldn’t save it: { $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = Couldn’t load the past conversations.
app-history-not-reopened = Couldn’t reopen the conversation.

## Told over the page (src/ui/mod.rs)

app-log-out-failed = Couldn’t log out: { $error }
# { $worktree }: its name. { $reason } may be app-unknown-reason.
app-worktree-not-moved = Couldn’t move { $worktrees } ({ $reason }).
# The { $worktrees } above: the first of them, and one after others.
app-worktree-not-moved-first = “{ $worktree }”
app-worktree-not-moved-next = { $worktrees }, “{ $worktree }”
app-sidebar-not-kept = Couldn’t save the state of the sidebar. { $error }

## An agent on a working server (src/state.rs)

app-agent-available = Available
app-agent-logged-out = Not logged in
app-agent-unknown = Couldn’t check it
app-agy-missing = Can’t find agy (put it on the PATH, or point GASHO_AGY_BIN to it)
app-agy-hub-outdated = Update the Gasho server to { $version } or later to use it

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

# The state of the issue or the pull request: open, or a draft.
app-ref-open = Open
app-ref-draft = Draft
app-ref-done = Done
app-ref-not-planned = Not planned
app-ref-merged = Merged
app-ref-closed = Closed
# After the name of who opened it, in bold. { $date }: such as Dec 20, 17:22.
app-ref-issue-opened = opened this on { $date }
app-ref-pr-opened = opened this on { $date }
app-ref-pr-merged = · closed on { $date }
app-ref-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
app-ref-no-changes = No changes
app-ref-sub-issues = Sub-issues { $done }/{ $total }
app-ref-no-sub-issues = No sub-issues
app-ref-comments = { $count ->
    [one] { $count } comment
   *[other] { $count } comments
}
app-ref-closed-on = Closed on { $date }
app-ref-missing = Can’t find #{ $number }
app-ref-failed = Couldn’t load it from GitHub
app-ref-gh-logged-out = gh isn’t logged in on this machine. Run gh auth login in a terminal to see it.
app-ref-rate-limit = The API’s limit was reached. Try again in a while.
app-ref-gh-missing = gh isn’t installed on this machine.

## Small parts

# An edge dragged to change a width (src/ui/resize_edge.rs).
app-resize-tip = Drag to resize (double-click to reset)
app-undo = Undo
# What a screen reader says of the badge on the app's icon (src/app_badge.rs).
app-badge = { $count ->
    [one] { $count } session waiting for you
   *[other] { $count } sessions waiting for you
}
# What the desktop says of the app (src/app_icon.rs). { $name }: Gasho or Gasho Canary.
app-desktop-comment = The native app of { $name }

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = Can’t tell where the settings file goes (set { $variable })
app-config-failed = Can’t read or write the settings file: { $error }
# { $why }: why, as a sentence.
app-settings-not-kept = Couldn’t save the settings. { $why }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = This device isn’t registered.
app-hub-shuts-out = The Gasho server doesn’t allow connections from this device’s network. Check the server’s settings (GASHO_ALLOW_NETS), or use an https:// URL.
app-hub-too-old = This gasho-hub is too old. Its protocol is { $protocol }, and this app works with { $from }–{ $to }.
app-hub-too-new = This GPUI app is too old. The protocol of gasho-hub is { $protocol }, and this app works with { $from }–{ $to }.
app-hub-url = The URL must start with http:// or https://: { $url }
# { $why } and { $then } are other errors of this list.
app-hub-not-there = { $url } doesn’t answer as a Gasho server ({ $why }). { $then }
# { $url }: the address given, which said that gasho-hub is at { $hub }.
app-hub-not-where-told = { $hub }, which { $url } points to, doesn’t answer as a Gasho server ({ $why })
app-hub-unreachable = Can’t connect to the Gasho server.
# { $what }: a path, such as /api/health, or gasho-hub. { $status }: such as 502.
app-hub-status = { $path } returned { $status }
app-hub-status-alone = The Gasho server returned { $status }
app-hub-status-why = The Gasho server returned { $status }: { $why }
app-hub-odd-answer = The answer from { $path } isn’t one of a Gasho server’s
app-hub-not-ok = { $path } returned ok: false
app-hub-not-json = The answer from { $path } isn’t JSON with { "{" }"hub"{ "}" }
app-hub-not-url = The hub in { $path } isn’t a URL: { $value }
# { $path }: such as /.well-known/gasho.json, by which the server at the saved URL says where it is now.
app-hub-redirect-not-followed = This app doesn’t switch by itself to where { $path } redirects. If you moved the server, register again with the new URL.
app-hub-not-followed = This app doesn’t switch by itself to { $hub }, which { $path } points to. If you moved the server, register again with the new URL.
app-hub-no-cookie = The Gasho server’s answer has no gasho_device cookie
# Why this device could not be registered.
app-hub-refused-too-often = Too many attempts. Wait a few minutes, then enter the code again.
app-hub-refused-code = The code is wrong, already used, or expired.
app-hub-refused = Error ({ $status }): { $why }
app-hub-answer-unread = Can’t read the answer: { $error }
app-hub-file-unread = Couldn’t read the file ({ $status })
app-hub-file-unread-why = Couldn’t read the file ({ $status }): { $why }
app-hub-file-cut = Couldn’t read the whole file: { $error }
# After “Couldn’t read the whole file: ” and the like: gasho-hub closed the connection.
app-hub-file-cut-or-changed = The connection was lost partway, or the file changed while it was being read
app-hub-file-size-unknown = Couldn’t find out how large the file is
app-hub-file-refused = The working server couldn’t read this file (403)
app-hub-file-gone = The file isn’t there (it was deleted or moved)
app-hub-file-offline = Couldn’t read the file, because the working server is offline (503)
app-hub-file-no-answer = The working server didn’t answer (504)
app-hub-file-too-large = The file is too large (limit: { $limit } MiB)
app-hub-image-failed = Couldn’t read the image: { $error }
app-hub-image-unread = Couldn’t read the image ({ $status })
app-hub-download-failed = Couldn’t download the file ({ $status })
app-hub-download-failed-why = Couldn’t download the file ({ $status }): { $why }
app-hub-save-cut = Couldn’t save the whole file: { $error }
app-hub-save-not-placed = Couldn’t put the file where it was to be saved: { $error }
app-hub-no-temporary = Couldn’t create a temporary file
app-hub-no-temporary-why = Couldn’t create a temporary file: { $error }
app-hub-no-connection = Can’t connect to gasho-hub: { $error }
# The component: of a plugin, the part of it that runs in the app.
app-hub-component-refused = Couldn’t download the component ({ $status })
app-hub-component-refused-why = Couldn’t download the component ({ $status }): { $why }
app-hub-component-failed = Couldn’t download the component: { $error }

## Errors of the app's own updates (src/self_update/, src/hub.rs)

app-update-busy = Another update is in progress. Wait until it finishes.
# Of where the app's releases are downloaded from.
app-update-unreachable = Can’t connect to the download site: { $error }
app-update-status = The download site returned { $status }
app-update-answer-unread = Can’t read the answer from the download site: { $error }
app-update-cut = The download was cut off: { $error }
app-update-no-folder = Can’t create a folder for the update: { $error }
app-update-no-lock = Can’t get the lock for the update: { $error }
app-update-not-written = Can’t save the download: { $error }
# { $file }: the archive's name. { $came }, { $told }: numbers of bytes.
app-update-wrong-size = { $file } is { $came } B, but the download site says { $told } B
app-update-wrong-sha256 = The SHA-256 of { $file } doesn’t match the one the download site gives
# { $error }: such as app-update-bad-path.
app-update-not-unpacked = Can’t unpack { $file }: { $error }
app-update-bad-path = The archive has a link, or a path that leads outside it: { $path }
app-update-without-app = { $file } doesn’t contain this app
app-update-no-program = The archive has no program that can be run
app-update-not-run = Can’t run the new version: { $error }
app-update-run-failed = Can’t run the new version ({ $status })
# The new version is asked which app it is, and of which version.
app-update-says-nothing = The new version doesn’t say which app it is
app-update-says-unread = Can’t read the new version’s answer
# { $found }, { $told }: an app's id and its version, such as gasho-gpui 1.2.3.
app-update-other-app = The archive contains { $found }, not { $told }
app-update-not-started = Can’t start the update process: { $error }

## Errors of the connection to gasho-hub (src/ws/)

app-ws-url = Can’t connect to { $url }: { $error }
app-ws-cookie = Can’t put the saved token in a cookie
app-ws-no-wait = Can’t set up the wait for the WebSocket: { $error }
app-ws-no-thread = Can’t start the WebSocket’s thread: { $error }
app-ws-handshake = The handshake timed out
app-ws-ping = gasho-hub doesn’t answer pings
app-ws-closed = gasho-hub closed the connection
app-ws-closed-code = gasho-hub closed the connection ({ $code })
app-ws-closed-why = gasho-hub closed the connection ({ $code }: { $reason })
app-ws-cut = The connection to gasho-hub was lost
app-ws-kind = Can’t wait on this kind of connection
app-ws-address = Can’t find an address for { $host }
# Too much waits to be sent.
app-ws-full = Couldn’t send it, as gasho-hub isn’t taking messages
app-ws-too-large = Couldn’t send the message, as it’s too large

## Errors of the page the app is in, on the web (src/web_host.rs)

# gashoHost: what the page gives the app, by its name in JavaScript.
app-page-no-host = The page has no gashoHost
# { $page }: a number, or common-unknown.
app-page-version = The versions of gashoHost don’t match (the page: { $page }, this app: { $app })
app-page-stopped = The app stopped: { $error }
app-page-no-reason = The page gave no reason
app-page-no-answer = The page didn’t answer

## On gasho-daemon’s direct way, with no Gasho server (4rtofl/Gasho.Epic#2164)

app-direct-registers-both = This also registers gasho-daemon on this machine and keeps your headings and settings.
app-direct-back = Use without registering
app-direct-moved = gasho-daemon on this machine was registered with a Gasho server. Register this device too to pick up where you left off.
app-direct-not-registered = Couldn’t register gasho-daemon on this machine: { $error }

## Errors of the app of Android that holds this app (src/android_host.rs)

# The host: what the app of Android gives this app, to keep the settings and to show the notifications.
app-shell-no-host = The Android app gave no host
