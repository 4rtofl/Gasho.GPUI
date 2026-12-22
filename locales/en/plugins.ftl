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
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = Permissions: { $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = It isn’t running on a working server.
plugins-old-daemon = A working server has an outdated gasho-daemon.
plugins-not-in-catalog = It isn’t in the GashoPlugins catalog.
plugins-absorbed = This is now part of Gasho. Remove the plugin.
plugins-two-themes = Two or more themes are enabled, and { $theme } is the one in use. Disable the ones you don’t use.
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = { $version } needs API { $api }.
plugins-needs-api = This Gasho can’t use it (it needs plugin API { $api }).
plugins-disabled = It’s disabled.
plugins-in-development = In development (linked from a folder)
plugins-web-part = What it adds to the screens doesn’t run in the Gasho desktop app (use Gasho in a browser for it).

## Its detail

plugins-asks-nothing = Doesn’t act on sessions or worktrees
plugins-where = Where it runs
plugins-where-everywhere = In the app and on every working server
plugins-where-app = Only in the app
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
plugins-waiting = Another change is still in progress.
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = The plugin isn’t installed.
plugins-is-disabled = The plugin is disabled.
plugins-api-unsupported = This version of the plugin API isn’t supported.
# What was asked of a plugin may have been done or not.
plugins-result-unknown = The connection to the Gasho server was lost, so the result is unknown.
