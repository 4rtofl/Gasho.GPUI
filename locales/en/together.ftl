# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho server
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count ->
    [one] { $count } working server
   *[other] { $count } working servers
}
together-names-senju = { $count ->
    [one] { $count } Senju
   *[other] { $count } Senjus
}
# Between the names of that list.
together-names-separator = ,{ " " }
together-summary-out = { $version } is available
# { $names }: the list above, which ends in Latin letters…
together-summary-can = You can update { $names }
# …or does not.
together-summary-can-close = You can update { $names }

## The dialog that asks before the updates start

together-ask-all-to = Update { $count } to { $version }?
# Where they do not all go to one version.
together-ask-all = Update { $count }?
together-ask-together = They’re updated at the same time. You can’t use Gasho until it’s done (1–2 minutes). Sessions keep running.
together-ask-back = Anything that doesn’t start properly goes back to its previous version automatically.
# Only when this app is one of them.
together-ask-app-last = This app reopens last. If you have unsent text, you’re asked first.
# The last line of the dialog of one card's update.
together-ask-lock = You can’t use Gasho until it’s done.
together-ask-senju = Update gasho-senju on “{ $name }” to { $version }?
together-ask-senju-does = Gasho downloads { $version }, switches to it, and restarts gasho-senju. If that fails, nothing is changed.
together-ask-senju-meanwhile = Sessions can’t control this Senju while it restarts (a few seconds).
# Under a working server in the list, where something waits on it.
together-ask-inputs = { $count ->
    [one] { $count } input is waiting to be sent. It’s sent before the switch. If it’s still waiting after 5 minutes, this working server isn’t updated.
   *[other] { $count } inputs are waiting to be sent. They’re sent before the switch. If any are still waiting after 5 minutes, this working server isn’t updated.
}
together-ask-requests = { $count ->
    [one] { $count } permission request is waiting. After the restart you can’t answer it from Gasho, so answer it in the terminal or the official app.
   *[other] { $count } permission requests are waiting. After the restart you can’t answer them from Gasho, so answer them in the terminal or the official app.
}
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = See the changes on GitHub
together-ask-run = Update

## The panel over the whole window while the updates run

together-lock-title = Updating { $count }
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = Updating { $name }
# …or does not.
together-lock-title-one-close = Updating { $name }
together-lock-sub = You can’t use Gasho until it’s done. Sessions keep running.
together-lock-leaving = Reopening as { $version }…
together-lock-failed = Some couldn’t be updated to { $version }
together-lock-failed-sub = { $count ->
    [one] { $count } is still on its previous version
   *[other] { $count } are still on their previous versions
}
together-lock-ready = { $version } is ready
together-lock-ready-sub = Reopening discards your unsent text.
together-lock-ready-sub-files = Reopening discards your unsent text and unsaved file changes.
together-lock-done = Updated to { $version }
together-lock-later = Later
together-lock-reopen = Reopen
together-lock-close = Close

## A line of the panel: the step one update is at

together-step-starting = Starting the update
together-step-install = Downloading the new version
together-step-check = Checking that it starts
together-step-check-hub = Checking that it starts and can open the database
together-step-wait = Waiting for inputs to be sent
together-step-drain = Waiting for commands in progress to finish
together-step-restart = Switching and restarting
together-step-restart-hub = Switching and restarting
together-step-trial = Checking the new version
# A step this version of the app does not know.
together-step-other = Working
together-step-download = Downloading { $version } ({ $percent }%)
together-step-checking = Checking { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = Waiting for the other updates to finish
together-step-ready = { $version } is ready
together-step-leaving = Reopening as { $version }…
together-step-done = Updated

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = Couldn’t update to { $version } ({ $error }). Nothing was changed.
together-failed-plain = Couldn’t update to { $version }. Nothing was changed.
together-rolled-back = { $from } didn’t start, so it went back to { $to } automatically.
together-timed-out = The update to { $version } didn’t finish in 10 minutes, so Gasho stopped waiting.
# { $error }: why, a sentence of its own, or nothing.
together-not-started = Couldn’t start the update to { $version }. { $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } is out now. Update again.
together-not-answered = There was no response.
together-gone = Couldn’t update it because its registration was revoked.

## A Senju's card

# In its 「…」.
together-senju-update = Update to { $version }
together-senju-cannot = Can’t be updated from Gasho.
