# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App can be updated
# { $count }: the machines, without this app.
machines-can-update-both =
    { $count ->
        [one] Gasho App and { $count } machine can be updated
       *[other] Gasho App and { $count } machines can be updated
    }
machines-can-update =
    { $count ->
        [one] { $count } machine can be updated
       *[other] { $count } machines can be updated
    }
machines-update-all = Update all
machines-checking = Checking for the latest versions
machines-all-latest = Everything is up to date
machines-updating = Updating
machines-restarting = Restarting
# The state of a machine being added.
machines-coming = Installing Daemon

## The page of a machine

# Under the name of a machine that is not connected.
machines-not-reached = If the power and the network are fine, restart Daemon.
machines-restart = Restart Daemon
machines-software = Software
# The heading over whether the sessions may use the screen of the machine (Senju).
machines-screen = Screen control
machines-connection = Connection and versions
machines-edit = Edit
# { $name }: a machine’s or a device’s.
machines-unregister-title = Unregister “{ $name }”?

## The devices that are no machine

# The heading over the devices that are registered and are no machine.
machines-devices = Other devices
machines-device-add = Add a device
machines-devices-none = No devices are registered.
machines-device-add-title = Add a device
machines-device-add-note = Open Gasho on the new device and enter the relay server address and this code.
# The label over the address of the Gasho server.
machines-device-address = Address
machines-device-code = Registration code

## Updating (src/ui/trial/update_together.rs)

machines-update-to = Update to { $version }?
machines-update-one = Update { $name } to { $version }?
# For a name that does not end in a Latin letter or a digit.
machines-update-one-close = Update { $name } to { $version }?
machines-update-lock = You can’t use Gasho until it’s done (1–2 minutes).
machines-update-goes-on = Sessions keep running.
machines-update-app-last = Gasho App reopens last.

## The category of the settings (src/ui/settings/nav.rs)

# What the category is found by in the search of the settings, besides its name.
machines-words = machines update Gasho App Daemon Senju agents log in login registration code

## What the shared texts of devices.ftl say, in the words of this screen (devices_text of crates/core/src/trial/canary.rs)

machines-shown-once-connected = Shown once connected to the relay server.
machines-none = No machines yet
# The machines, in a list of what can be updated.
machines-count = { $count ->
    [one] { $count } machine
   *[other] { $count } machines
}
machines-lost-relay = Can’t reach the relay server
machines-offline = Not connected to the relay server
machines-db-failing = The relay server can’t write to its database
machines-does-not-check = This relay server doesn’t check for the latest versions
# Of a machine.
machines-lost-note = It restarted over 2 minutes ago and still can’t be reached. Check the machine’s log.
machines-lost-relay-note = It restarted over 2 minutes ago and still can’t be reached. Check the log on the relay server’s machine.
machines-db-failed = The database (hub.db) hasn’t been writable for { $elapsed } (last failure: { $ago }). The screens keep updating and still work, but events, notifications, and actions aren’t recorded meanwhile. On the relay server’s machine, check the free disk space and whether hub.db can be written to.
machines-agy-needs-relay = Update the relay server to { $version } or later to use it
machines-update-relay-title = Update the relay server to { $version }?
machines-revert-relay-title = Revert the relay server to { $version }?
# In the dialog of going back to an earlier version of a machine’s Daemon.
machines-restart-note = Sessions keep running. During the restart (about 10 seconds), Gasho hears nothing from this machine.

# Shown in the card of “Gasho App” while Gassho mode (agents use no emoji but 🙏) is on; “Turn off” is the button beside it
machines-gassho-on = Gassho mode on
machines-gassho-turn-off = Turn off
machines-gassho-switched-on = Gassho mode is on. 🙏 is the only emoji in replies.
machines-gassho-switched-off = Gassho mode is off.
machines-gassho-not-saved = Couldn’t save the Gassho mode setting. { $error }
