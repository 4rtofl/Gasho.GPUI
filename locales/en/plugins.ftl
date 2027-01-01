# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = Plugins
plugins-search = Search by name or feature
plugins-tab-installed = Installed
plugins-tab-find = Browse
plugins-tab-updates = Updates
plugins-none-match = No plugins match.
plugins-none-to-update = There are no plugins to update.
plugins-none-installed = No plugins are installed yet.
# GashoPlugins is the repository whose plugins the catalog lists.
plugins-no-catalog = There’s no GashoPlugins catalog.
plugins-catalog-loading = Loading the catalog…
plugins-catalog-empty = GashoPlugins has no plugins.
plugins-catalog-not-loaded = The catalog hasn’t been loaded yet.
# Under the title, with no catalog.
plugins-on-server = The plugins installed on the Gasho server.
# { $why }: what the Gasho server says.
plugins-catalog-failed = Couldn’t load the catalog: { $why }

## Updating them all

plugins-update-all = Update all ({ $count })
# { $name }: the plugin being updated, the { $index }th of { $total }.
plugins-updating-all = Updating ({ $index }/{ $total }): { $name }
plugins-update-all-ask = { $count ->
    [one] Update { $count } plugin?
   *[other] Update { $count } plugins?
}
plugins-update-all-how = The new versions are downloaded from GashoPlugins and swapped in one at a time. Each one starts running right away, on open screens and in gasho-daemon.
plugins-update-all-failed-one = A plugin that can’t be updated is left as it is, and the rest go on.
plugins-update-all-leaving = If you leave this screen, the plugin being updated finishes, but the ones after it aren’t updated.
plugins-confirm-update = Update

## A card and its button

# { $count }: how many kinds of things it asks Gasho to do, beside a lock.
plugins-actions = { $count ->
    [one] { $count } action
   *[other] { $count } actions
}
plugins-asks = What it asks Gasho to do
plugins-runs = Commands it runs
plugins-install = Install
plugins-installing = Installing…
# Said for 2 seconds once it is done, as plugins-updated is.
plugins-installed = Installed
# It is installed: the button opens its detail.
plugins-is-installed = Installed
plugins-update = Update
plugins-updating = Updating…
plugins-updated = Updated

## What a plugin may do, one to a line

plugins-may-input = Send messages to sessions
plugins-may-launch = Start sessions
plugins-may-remove-session = Delete sessions
plugins-may-remove-worktree = Delete worktrees
plugins-may-notification = Receive session notifications
plugins-may-terminal = Open terminals
plugins-may-process = Run commands
plugins-may-github-read = Read from GitHub
plugins-may-github-write = Write to GitHub
plugins-may-files-read = Read files in repositories
plugins-may-session-read = Read session conversations
plugins-may-session-ask = Ask questions in a copy of a session
# { $name }: plugins-may-process. { $commands }: the commands it may run, with common-dot between them.
plugins-may-process-only = { $name } ({ $commands })
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = Permissions: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = It isn’t running on a working server.
plugins-old-daemon = A working server has an outdated gasho-daemon.
# Before one, or all of them, are updated. { $servers }: working servers. { $plugins }: the plugins’ names.
plugins-old-daemons = gasho-daemon is too old on { $servers }, so this version won’t run there. Update gasho-daemon first.
plugins-old-daemons-of-all = gasho-daemon is too old on { $servers }, so the new versions of these plugins won’t run there: { $plugins }. Update gasho-daemon first.
plugins-not-in-catalog = It isn’t in the GashoPlugins catalog.
plugins-absorbed = This is now part of Gasho. Remove the plugin.
plugins-two-themes = Two or more themes are enabled, and { $theme } is the one in use. Disable the ones you don’t use.
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = { $version } needs API { $api }.
plugins-needs-api = This Gasho can’t use it (it needs plugin API { $api }).
plugins-disabled = It’s disabled.
plugins-in-development = In development (linked from a folder)
plugins-web-part = What it adds to the screens doesn’t run in the Gasho desktop app (use Gasho in a browser for it).
plugins-component-views = What it adds to the screens doesn’t run in this Gasho (it works in Gasho Canary).

## Its detail

plugins-asks-nothing = Doesn’t act on sessions or worktrees
plugins-where = Where it runs
plugins-where-everywhere = In the app and on every working server
plugins-where-app = Only in the app
plugins-where-hub = In the app and on the Gasho server
plugins-where-hub-and-everywhere = In the app, on the Gasho server, and on every working server
plugins-where-unknown = It may also run outside the app
plugins-open-settings = Open this plugin’s settings
plugins-enabled-at-once = It’s enabled as soon as it’s installed.
plugins-detail-installing = Installing…
plugins-detail-updating = Updating…
plugins-detail-changing = Changing…
plugins-update-to = Update to v{ $version }
plugins-enable = Enable
plugins-disable = Disable
plugins-remove = Remove
# Of one linked from a folder being developed: the folder stays.
plugins-remove-link = Remove (delete the link)
plugins-disabled-everywhere = It’s disabled, so it isn’t running on any working server.
plugins-no-working-servers = No working servers are registered yet.

## How its part on a working server stands

plugins-state-running = Running
plugins-state-stopped = Starting
plugins-state-off = Off
plugins-state-old = gasho-daemon is outdated
plugins-state-failed = Failed

## Before it is installed

plugins-install-ask = Install { $name }?
# { $version }: such as v1.2.0.
plugins-version-description = { $version } · { $description }
plugins-install-note = It’s enabled as soon as it’s installed. Plugins run with the same permissions as Gasho’s own screens.
plugins-install-servers = The part that runs on working servers runs on all of them, including any you register later.

## Removing it, with 元に戻す

plugins-removed = Removed { $name }
# 元に戻す was pressed: it was kept.
plugins-restored = Restored { $name }

## Its settings

plugins-setting-shared = Shared by all devices
plugins-not-a-number = Enter a number.

## Errors

plugins-not-installed-now = Couldn’t install it.
plugins-not-updated = Couldn’t update it.
plugins-not-updated-to = Couldn’t update to { $version }.
plugins-not-removed = Couldn’t remove it.
# { $failed }: one of the texts above, or common-not-changed. { $why }: why, as a sentence.
plugins-failed-why = { $failed } { $why }
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = The plugin isn’t installed.
plugins-is-disabled = The plugin is disabled.
plugins-api-unsupported = This version of the plugin API isn’t supported.

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

# app: what the plugin's manifest calls that part.
plugins-part-none = This plugin has no component that runs in the app (app).
# { $api }, { $wanted }: such as 2.1.
plugins-part-newer-api = This Gasho can run app parts for plugin API { $api } or earlier (this plugin’s is for { $wanted }).
plugins-part-disabled = { $name } is disabled.
plugins-part-unavailable = App parts can’t run on this computer.
plugins-part-not-here = Plugins’ app parts can’t run on this screen.
plugins-part-no-wasmtime = Couldn’t set up wasmtime: { $error }
plugins-part-no-thread = Can’t start the plugin’s thread: { $error }
plugins-part-no-runtime = Can’t set up what the plugin runs on: { $error }
plugins-part-stopped = The plugin stopped.
# The app itself failed at running it.
plugins-part-panicked = The plugin was stopped because Gasho had a problem running it.
plugins-part-failed = Something went wrong. See Gasho’s log for details.
plugins-component-wrong-shape = The component isn’t in the right form: { $error }
plugins-component-too-large = The component is too large ({ $size } bytes).
plugins-component-unread = Couldn’t read the component: { $error }
# What the part asked the Gasho server.
plugins-call-no-answer = The Gasho server didn’t answer.
plugins-call-not-sent = Couldn’t send it to the Gasho server.
plugins-call-bad-json = The value isn’t JSON.
# In the operations log. { $name }: the plugin. { $method }: what its part called, by its name in the code.
plugins-log-call = { $name }: { $method }
# The view is not one the part has open.
plugins-view-missing = This view no longer exists. Open it again.
# In place of the part of a view that a newer Gasho draws, such as a button.
plugins-view-unknown-part = This version of Gasho can’t show this part
plugins-view-bad-tree = The view’s tree isn’t in the right form.
plugins-view-no-part = The part of the plugin that shows this screen isn’t running.
plugins-view-starting = Starting…
plugins-view-old-daemon = gasho-daemon on this working server is too old to run this plugin. Update gasho-daemon.
plugins-view-part-failed = Couldn’t run the plugin.
plugins-view-server-missing = Can’t find the working server for this screen.
plugins-view-server-offline = Not connected to { $server }, so this screen can’t be shown.
# { $why }: one of the two after it, plugins-state-off and the others like it, or what failed.
plugins-view-unusable = This screen can’t be shown because { $plugin } can’t be used on { $server } ({ $why }).
plugins-view-why-old = the version running there can’t show it
plugins-view-why-not-there = it isn’t installed there
plugins-view-too-many = Too many plugin screens are open. Close the others.
plugins-view-timed-out = It took too long, so it was stopped.
# What was done in a view, and is not told to its part. { $why }: one of the texts here, as a sentence.
plugins-view-offline = The working server is offline. You can pick up where you left off once it’s connected.
plugins-view-still-loading = The screen is loading. Wait a moment, then try again.
plugins-view-not-sent-why = Couldn’t send it. { $why }
plugins-view-hub-lost-unsent = Couldn’t send it: the connection to the Gasho server was lost.
plugins-view-server-lost = The connection to the working server was lost, so the result is unknown.
plugins-view-server-lost-unsent = Couldn’t send it: the connection to the working server was lost.
plugins-view-part-lost = The plugin stopped, so the result is unknown.
plugins-view-part-lost-unsent = Couldn’t send it: the plugin stopped.
plugins-view-no-terminal = This session’s terminal isn’t open.
# Under a field of numbers.
plugins-number-between = Enter a number from { $min } to { $max }.
plugins-number-at-least = Enter a number of { $min } or more.
plugins-number-at-most = Enter a number of { $max } or less.
# The parts of a view.
plugins-view-board-keys = Move it with the arrow keys and drop it with Enter. Esc puts it back.
plugins-view-menu = Menu
plugins-view-details = Details
plugins-view-pick = Choose
plugins-view-choose = Choose one
plugins-view-option = { $option } ({ $hint })
plugins-view-remove = Remove { $name }
plugins-view-lines-before = { $count ->
    [one] Show { $count } earlier line
   *[other] Show { $count } earlier lines
}
plugins-view-lines-after = { $count ->
    [one] Show { $count } more line
   *[other] Show { $count } more lines
}
plugins-view-bad-image = Its format can’t be read
# The list to pick from, under a button of a view.
plugins-view-filter = Filter
plugins-view-create = Create “{ $name }”
plugins-view-picker-loading = Loading…
plugins-view-picker-none = No matches.
plugins-view-picker-more = There are more. Keep typing the name.
plugins-view-picker-apply = Apply
# The sessions, worktrees and conversations in a view.
plugins-view-unknown-server = Unknown working server: { $server }.
plugins-view-no-session = Couldn’t find this session ({ $id }). It has ended, or gasho-daemon on its working server isn’t connected.
plugins-view-no-worktree = Couldn’t find this worktree ({ $path }).
plugins-view-one-talk = A screen can show only one conversation.
plugins-view-not-managed = This session isn’t shown because it wasn’t started from Gasho.
plugins-view-may-not-send = { $plugin } isn’t allowed to send messages to sessions (permissions in gasho-plugin.json).
plugins-view-talk-unread = Couldn’t read the conversation: { $why }
plugins-view-talk-waits = Waiting for you. Answer on the session’s screen.
plugins-view-talk-works = Working…
# In place of what was to be opened: the plugin has none such.
plugins-no-page = This page doesn’t exist.
plugins-no-panel = This panel doesn’t exist.
plugins-no-settings = There’s no settings screen.
plugins-no-tile = This tile doesn’t exist.
plugins-no-view = This screen doesn’t exist.
plugins-not-on-server = This plugin isn’t installed on the Gasho server.
# At the top or the bottom of the screen. { $why }: what the plugin or the Gasho server says.
plugins-says = { $plugin }: { $why }
plugins-list-not-moved = Couldn’t move “{ $session }” ({ $why }).
