# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

devices-hub-name = Gasho server
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
devices-names-daemons = { $count ->
    [one] { $count } working server
   *[other] { $count } working servers
}
devices-names-senju = { $count ->
    [one] { $count } Senju
   *[other] { $count } Senjus
}
# Between the names of that list.
devices-names-separator = ,{ " " }
devices-summary-out = { $version } is available
# { $names }: the list above, which ends in Latin letters…
devices-summary-can = You can update { $names }
# …or does not.
devices-summary-can-close = You can update { $names }

## The dialog that asks before the updates start

devices-ask-all-to = Update { $count } to { $version }?
# Where they do not all go to one version.
devices-ask-all = Update { $count }?
devices-ask-together = They’re updated at the same time. You can’t use Gasho until it’s done (1–2 minutes). Sessions keep running.
devices-ask-back = Anything that doesn’t start properly goes back to its previous version automatically.
# Only when this app is one of them.
devices-ask-app-last = This app reopens last. If you have unsent text, you’re asked first.
# The last line of the dialog of one card's update.
devices-ask-lock = You can’t use Gasho until it’s done.
devices-ask-senju = Update gasho-senju on “{ $name }” to { $version }?
devices-ask-senju-does = Gasho downloads { $version }, switches to it, and restarts gasho-senju. If that fails, nothing is changed.
devices-ask-senju-meanwhile = Sessions can’t control this Senju while it restarts (a few seconds).
# Under a working server in the list, where something waits on it.
devices-ask-inputs = { $count ->
    [one] { $count } input is waiting to be sent. It’s sent before the switch. If it’s still waiting after 5 minutes, this working server isn’t updated.
   *[other] { $count } inputs are waiting to be sent. They’re sent before the switch. If any are still waiting after 5 minutes, this working server isn’t updated.
}
devices-ask-requests = { $count ->
    [one] { $count } permission request is waiting. After the restart you can’t answer it from Gasho, so answer it in the terminal or the official app.
   *[other] { $count } permission requests are waiting. After the restart you can’t answer them from Gasho, so answer them in the terminal or the official app.
}
# The tooltip of the versions in the list, which open the changes.
devices-ask-changes = See the changes on GitHub
devices-ask-run = Update

## The panel over the whole window while the updates run

devices-lock-title = Updating { $count }
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
devices-lock-title-one = Updating { $name }
# …or does not.
devices-lock-title-one-close = Updating { $name }
devices-lock-sub = You can’t use Gasho until it’s done. Sessions keep running.
devices-lock-leaving = Reopening as { $version }…
devices-lock-failed = Some couldn’t be updated to { $version }
devices-lock-failed-sub = { $count ->
    [one] { $count } is still on its previous version
   *[other] { $count } are still on their previous versions
}
devices-lock-ready = { $version } is ready
devices-lock-ready-sub = Reopening discards your unsent text.
devices-lock-ready-sub-files = Reopening discards your unsent text and unsaved file changes.
devices-lock-done = Updated to { $version }
devices-lock-later = Later
devices-lock-reopen = Reopen
devices-lock-close = Close

## A line of the panel: the step one update is at

devices-step-starting = Starting the update
devices-step-install = Downloading the new version
devices-step-check = Checking that it starts
devices-step-check-hub = Checking that it starts and can open the database
devices-step-wait = Waiting for inputs to be sent
devices-step-drain = Waiting for commands in progress to finish
devices-step-restart = Switching and restarting
devices-step-restart-hub = Switching and restarting
devices-step-trial = Checking the new version
# A step this version of the app does not know.
devices-step-other = Working
devices-step-download = Downloading { $version } ({ $percent }%)
devices-step-checking = Checking { $version }…
# This app, downloaded and checked, while the others are still updated.
devices-step-waiting = Waiting for the other updates to finish
devices-step-ready = { $version } is ready
devices-step-leaving = Reopening as { $version }…
devices-step-done = Updated

## Why one was not updated

# { $error }: what the program said went wrong.
devices-failed = Couldn’t update to { $version } ({ $error }). Nothing was changed.
devices-failed-plain = Couldn’t update to { $version }. Nothing was changed.
devices-rolled-back = { $from } didn’t start, so it went back to { $to } automatically.
devices-timed-out = The update to { $version } didn’t finish in 10 minutes, so Gasho stopped waiting.
# { $error }: why, a sentence of its own, or nothing.
devices-not-started = Couldn’t start the update to { $version }. { $error }
devices-not-answered = There was no response.
devices-gone = Couldn’t update it because its registration was revoked.

## A Senju's card

# In its 「…」.
devices-senju-update = Update to { $version }
devices-senju-cannot = Can’t be updated from Gasho.
