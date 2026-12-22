# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = Devices
# The headings over the cards of the working servers and over the list of the browsers.
devices-machines = Working servers
devices-browsers = Browsers
# The ＋ buttons beside those two headings, under the pointer.
devices-add-machine = Register a working server
devices-add-browser = Register a browser
devices-shown-once-connected = Shown once connected to the Gasho server.
devices-no-machines = No working servers yet
devices-no-senju = No Senju yet

## The sentence at the top, and what it offers

devices-see-changes = See changes
devices-update-all = Update all ({ $count })
# { $index }: the place among { $total } of the one updated now.
devices-updating-all = Updating ({ $index }/{ $total })
# { $name }: the Gasho server or a working server, and { $step }: one of the steps of an update below.
devices-updating-step = { $name }: { $step }
devices-updating-to = Updating to { $version }
# { $name }: a working server's.
devices-lost-machine = Can’t reach { $name }
# For a name that ends in a Latin letter or a digit.
devices-lost-machine-latin = Can’t reach { $name }
devices-lost-machine-since = It restarted over 2 minutes ago
devices-lost-hub = Can’t reach the Gasho server
devices-lost-hub-since = It restarted over 2 minutes ago
devices-offline = Not connected to the Gasho server
devices-offline-note = The current state will show once it’s connected again
devices-some-not-updated = Some couldn’t be updated
devices-some-not-updated-to = Some couldn’t be updated to { $version }
devices-still-previous = { $count ->
    [one] { $count } is still on the previous version
   *[other] { $count } are still on the previous version
}
devices-not-logged-in = Not logged in to { $agent }
devices-not-logged-in-note = Can’t use { $agent } on { $machine }
devices-db-failing = The Gasho server can’t write to its database
devices-db-failing-note = Meanwhile, events, notifications, and actions aren’t recorded
devices-checking = Checking for the latest versions
devices-update-out = { $version } is available
# { $names }: "Gasho server · 2 working servers", or one of the two.
devices-can-update = Ready to update: { $names }
devices-update-by-command = Update with a command on the machine itself: { $names }
devices-machine-count = { $count ->
    [one] { $count } working server
   *[other] { $count } working servers
}
devices-updated-to = Updated to { $version }
devices-does-not-check = This Gasho server doesn’t check for the latest versions
devices-check-failed = Couldn’t check for the latest versions
devices-latest-unknown = The latest versions aren’t known yet
devices-all-latest = Everything is up to date
# { $ago }: how long ago, such as 5 minutes ago.
devices-checked = Checked { $ago }
# The button that checks, under the pointer.
devices-check-now = Check now

## The steps of an update

devices-step-install = Installing the new version
devices-step-check = Checking that it can start
devices-step-wait = Waiting for queued prompts to be sent
devices-step-restart = Switching over and restarting
devices-step-trial = Trying out the new version
devices-step-unknown = In progress
devices-hub-step-check = Checking that it can start and open the database
devices-hub-step-drain = Waiting for commands in progress to finish
devices-hub-step-restart = Switching over and restarting
devices-hub-step-trial = Trying out the new version (about 1 minute; if it can’t start, the previous version comes back automatically)
devices-trial = Trying out the new version (if it can’t start, the previous version comes back automatically)
# { $length }: devices-minutes or devices-seconds.
devices-trial-for = Trying out the new version (about { $length }; if it can’t start, the previous version comes back automatically)
devices-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
devices-seconds = { $count ->
    [one] { $count } second
   *[other] { $count } seconds
}

## The cards

devices-hub-version-unknown = gasho-hub · version unknown
# After "Connected · ".
devices-version-unknown = version unknown
devices-not-connected-yet = Not connected yet
devices-this-device = This device
# When a browser was last connected, under the pointer.
devices-last-seen = Last connected
# 「すべて更新」 updates it after the one it updates now.
devices-queued = Queued

## What a card says when something is to be done about it

devices-lost-machine-note = It restarted over 2 minutes ago and still can’t be reached. Check the working server’s log.
devices-lost-machine-log = Ubuntu: journalctl --user -u gasho-daemon · Mac: ~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = It restarted over 2 minutes ago and still can’t be reached. Check the log on the Gasho server’s machine.
devices-lost-hub-log = Ubuntu: journalctl --user -u gasho-hub · Mac: ~/Library/Logs/gasho-hub.log
# Over the command that installs gasho-daemon.
devices-machine-install = This version can’t be updated from Gasho. Update it once with this command, and Gasho can update it from then on.
devices-machine-install-to = This version can’t be updated to { $version } from Gasho. Update it once with this command, and Gasho can update it from then on.
# Over the command that installs gasho-hub.
devices-hub-install = This version can’t be updated from Gasho. Run this command once, and Gasho can update it from then on.
devices-cannot-update = It can’t be updated from Gasho.
devices-update-failed = Couldn’t update to { $version } ({ $ago }). Nothing was changed.
devices-rolled-back = { $from } didn’t start, so { $to } was brought back automatically ({ $ago }).
# { $elapsed }: how long, such as 1 hr 30 min.
devices-db-failed = The database (hub.db) hasn’t been writable for { $elapsed } (last failure: { $ago }). The screens keep updating and still work, but events, notifications, and actions aren’t recorded meanwhile. On the Gasho server’s machine, check the free disk space and whether hub.db can be written to.
devices-codex-old = Older than { $version }, the version tested with Gasho
devices-agy-missing = Can’t find agy (put it on the PATH, or point GASHO_AGY_BIN to it)
devices-agy-needs-hub = Update the Gasho server to { $version } or later to use it

## The menu of a card

devices-menu-update = Update to { $version }
devices-menu-revert = Revert to { $version }
devices-unregister = Unregister

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = Update gasho-daemon on “{ $name }” to { $version }?
devices-revert-machine-title = Revert gasho-daemon on “{ $name }” to { $version }?
devices-update-hub-title = Update the Gasho server to { $version }?
devices-revert-hub-title = Revert the Gasho server to { $version }?
devices-update-all-title = { $count ->
    [one] Update { $count } item?
   *[other] Update { $count } items?
}
# { $version }: the one all of them go to.
devices-update-all-title-to = { $count ->
    [one] Update { $count } item to { $version }?
   *[other] Update { $count } items to { $version }?
}
devices-update-run = Update
devices-revert-run = Revert
devices-update-starting = Starting…
devices-changes-since = See what changed since { $version } on GitHub
devices-changes-tip = See the changes on GitHub
# { $version } is already on the machine.
devices-machine-switches = Switches to { $version }, which is already installed, and restarts gasho-daemon.
devices-machine-installs = Installs { $version }, checks that it can start, then switches to it and restarts gasho-daemon. If that doesn’t work, nothing is changed.
devices-machine-restart = Sessions keep running. During the restart (about 10 seconds), Gasho hears nothing from this working server.
# { $length }: devices-minutes or devices-seconds.
devices-machine-goes-back = If the new version doesn’t start properly (stops within { $length }), the previous version comes back automatically.
devices-inputs-wait = { $count ->
    [one] { $count } prompt is waiting to be sent. The switch happens after it’s sent. If it’s still waiting after 5 minutes, the update is canceled.
   *[other] { $count } prompts are waiting to be sent. The switch happens after they’re sent. If any are still waiting after 5 minutes, the update is canceled.
}
# As devices-inputs-wait, of one of the working servers 「すべて更新」 updates.
devices-inputs-wait-one = { $count ->
    [one] { $count } prompt is waiting to be sent. The switch happens after it’s sent. If it’s still waiting after 5 minutes, this working server’s update is canceled.
   *[other] { $count } prompts are waiting to be sent. The switch happens after they’re sent. If any are still waiting after 5 minutes, this working server’s update is canceled.
}
devices-requests-wait = { $count ->
    [one] { $count } permission request is waiting. After the restart you can’t answer it from Gasho, so answer it in the terminal or the official app.
   *[other] { $count } permission requests are waiting. After the restart you can’t answer them from Gasho, so answer them in the terminal or the official app.
}
devices-hub-switches = Switches to { $version }, which is already installed, and restarts the Gasho server.
devices-hub-installs = Installs { $version }, checks that it can start and open the database (a copy of it), then switches to it and restarts the Gasho server. If that doesn’t work, nothing is changed.
devices-hub-drains = Before the restart, it waits for commands in progress to finish (sending to a session, starting one, adding a plugin, and so on). It takes no new commands meanwhile, and cancels the update if they aren’t finished after 2 minutes.
devices-hub-restart = During the restart (a few seconds), you can’t connect to Gasho. Sessions keep running on the working servers.
devices-hub-goes-back = If the new version doesn’t start properly (stops within 1 minute), the previous version comes back automatically.
devices-hub-reloads = Open pages reload to the new screens once they’re connected again. A page with an unsent draft in the message box asks before it reloads.
devices-update-all-note = They’re updated from top to bottom. Sessions don’t stop. If you leave this screen, the rest aren’t updated.

## Why an update did not go

devices-already-starting = The update is already starting
devices-start-unconfirmed = Couldn’t confirm that the update started.
devices-start-failed = Couldn’t start the update.
# Before ": " and the reason.
devices-start-failed-why = Couldn’t start the update
# { $why }: a sentence, such as common-result-lost.
devices-not-started = Couldn’t start the update to { $version }. { $why }
devices-gave-up = The update to { $version } wasn’t done after 10 minutes, so the rest went on without waiting for it.

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = Changes the name shown in the device list and the sidebar. Every device shows the same name.
devices-rename-note = Changes the name shown in the device list. Every device shows the same name.
devices-unregistering = Unregistering…
devices-unregister-this-title = Unregister this device?
devices-unregister-this-note = This is the device you’re using now (“{ $name }”). Unregistering takes you back to the registration screen, and you can’t use Gasho here until you register again.
# { $device }: devices-named.
devices-unregister-title = Unregister { $device }?
devices-unregister-note = It can’t be used again until it’s registered again.
# In a sentence. { $kind }: devices-kind-machine, devices-kind-browser or Senju.
devices-named = { $kind } “{ $name }”
devices-kind-machine = working server
devices-kind-browser = browser

## Registering a device (src/ui/devices/register.rs)

devices-register-title = Register a device
devices-tab-browser = Browser
devices-tab-machine = Working server
devices-code-new = Get a code
devices-code-issuing = Getting a code…
devices-code-failed = Couldn’t get a code.
# { $time }: such as 9:05.
devices-code-left = { $time } left
devices-code-expired = Expired
devices-code-again = Get a new code
devices-register-browser = Open Gasho on the new device and enter this code.
devices-register-machine = Run this command on the machine you want to register.
# The button beside the code, under the pointer.
devices-register-copy = Copy the registration code

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count ->
    [one] Ended Claude Code in { $count } conversation. You can reopen it in Gasho from the past conversations, to the left of the tabs.
   *[other] Ended Claude Code in { $count } conversations. You can reopen them in Gasho from the past conversations, to the left of the tabs.
}
