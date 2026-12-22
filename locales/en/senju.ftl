# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

# The levels: only looking at the screen, or using the mouse and the keyboard too; and one this app does not know.
senju-level-view = View
senju-level-operate = Control
senju-level-use = Use
senju-level-view-note = Takes screenshots and zooms in on them
senju-level-operate-note = Clicks, types, scrolls, and so on (includes viewing)
# { $session }: a session’s name, and { $machine } its working server’s.
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = Screen permission
senju-ask-view = View the screen of { $device }
senju-ask-operate = Control the screen of { $device }
senju-ask-use = Use the screen of { $device }
senju-ask-operate-note = Control includes viewing.
senju-ask-held = “{ $session }” is in control now. If you move control to this session, that one loses it.
# The answers, each with what it says under the pointer.
senju-answer-once = Just this once
senju-answer-once-tip = Allows it only this time
senju-answer-session = For this session
senju-answer-session-view-tip = View the screen for the rest of this session
senju-answer-session-operate-tip = Control the screen for the rest of this session
senju-answer-session-use-tip = Use the screen for the rest of this session
senju-answer-move = Move to this session
senju-answer-move-tip = Moves control to this session
senju-ask-refuse = Deny
senju-ask-refuse-tip = Denies it and doesn’t ask again in this session. { $agent } gets what you write with it.

## What a session is allowed, on its card on the home

senju-revoke = Revoke
# The button that opens the dialog below.
senju-grant = Allow a screen
senju-not-revoked = Couldn’t revoke it.
senju-connection-lost = The connection was lost, so the result is unknown.

## The dialog that allows a session a screen

senju-grant-heading = Allow a screen
senju-grant-note = Lets this session use the screen of the device you choose until the session ends. You can revoke this at any time on the session’s card.
senju-grant-device = Device
senju-grant-no-device = There are no devices with Senju.
# { $policy }: one of the settings below, such as senju-policy-off.
senju-grant-device-off = The device is set to “{ $policy }”
senju-grant-level = What it can do
senju-grant-moves = “{ $session }” is in control now. If you allow this, control moves to this session.
senju-grant-confirm = Allow
senju-grant-move = Move from { $session }
senju-not-granted = Couldn’t allow it.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
# How it stands, beside common-offline and common-connected.
senju-stopped = Stopped
senju-needs-human = Needs you at the device
senju-stopped-note = The stop switch is on. All calls to the screen tools are refused, and what was allowed no longer is.
# { $session } is drawn brighter.
senju-operator = Session in control: { $session }
senju-policy-heading = What sessions are allowed
senju-policy-off = Don’t allow
senju-policy-off-note = No session can use it, and none asks to
senju-policy-ask = Always ask
senju-policy-ask-note = Asks in each session, both to view and to control
senju-policy-view = Allow viewing
senju-policy-view-note = Allows viewing without asking, and asks to control
senju-policy-operate = Allow control
senju-policy-operate-note = Allows both viewing and control without asking
