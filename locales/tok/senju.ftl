# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Senju and what its screens are used for.

## What a session may do with a screen (src/senju.rs)

# The levels: only looking at the screen, or using the mouse and the keyboard too; and one this app does not know.
senju-level-view = lukin
senju-level-operate = lawa
senju-level-use = kepeken
senju-level-view-note = ona li sitelen e sitelen ilo, li suli e ona, li lukin
senju-level-operate-note = ona li luka, li sitelen, li tawa e sitelen ilo (ona li ken lukin)
# { $session }: a session’s name, and { $machine } its working server’s.
senju-session-on = { $session } ({ $machine })

## A question of a session that asks for a screen

senju-ask-heading = ken pi sitelen ilo
senju-ask-view = ona li wile lukin e sitelen ilo { $device }
senju-ask-operate = ona li wile lawa e sitelen ilo { $device }
senju-ask-use = ona li wile kepeken e sitelen ilo { $device }
senju-ask-operate-note = ona li lawa la ona li ken lukin.
senju-ask-held = tenpo ni la “{ $session }” li lawa. sina pana e ken tawa tenpo pali ni la ona li ken ala awen lawa.
# The answers, each with what it says under the pointer.
senju-answer-once = tenpo 1 taso la o ken
senju-answer-once-tip = tenpo 1 ni taso la ona li ken
senju-answer-session = tenpo pali ni la o ken
senju-answer-session-view-tip = tenpo pali ni la ona li ken lukin e sitelen ilo
senju-answer-session-operate-tip = tenpo pali ni la ona li ken lawa e sitelen ilo
senju-answer-session-use-tip = tenpo pali ni la ona li ken kepeken e sitelen ilo
senju-answer-move = o pana e ken tawa tenpo pali ni
senju-answer-move-tip = ken lawa li tawa tenpo pali ni
senju-ask-refuse = o ken ala
senju-ask-refuse-tip = ona li ken ala. tenpo pali ni la ona li wile sona sin ala. toki sina li tawa { $agent }

## What a session is allowed, on its card on the home

senju-revoke = o pini e ken
# The button that opens the dialog below.
senju-grant = o ken e sitelen ilo
senju-not-revoked = mi ken ala pini e ken.
senju-connection-lost = linja li pakala. tan ni la mi sona ala e pini.

## The dialog that allows a session a screen

senju-grant-heading = o ken e sitelen ilo
senju-grant-note = tenpo pali ni la ona li ken kepeken e sitelen ilo pi ilo ni. tenpo ale la sina ken pini e ken ni lon lipu pi tenpo pali.
senju-grant-device = ilo
senju-grant-no-device = ilo Senju li lon ala.
# { $policy }: one of the settings below, such as senju-policy-off.
senju-grant-device-off = nasin pi ilo ni li “{ $policy }”
senju-grant-level = ken
senju-grant-moves = tenpo ni la “{ $session }” li lawa. sina ken la lawa li tawa tenpo pali ni.
senju-grant-confirm = o ken
senju-grant-move = o tawa e ken tan { $session }
senju-not-granted = mi ken ala pana e ken.

## A Senju’s card on the devices’ screen

senju-platform-x11 = Linux (X11)
senju-platform-wayland = Linux (Wayland)
# How it stands, beside common-offline and common-connected.
senju-stopped = pali li pini
senju-needs-human = jan o pali
senju-stopped-note = nena pini li open. wile ale pi sitelen ilo li ken ala. ken ale li weka.
# { $session } is drawn brighter.
senju-operator = tenpo pali ni li lawa: { $session }
senju-policy-heading = ken pi tenpo pali
senju-policy-off = ken ala
senju-policy-off-note = tenpo pali ala li ken kepeken e ona. ona li wile sona ala
senju-policy-ask = wile sona
senju-policy-ask-note = tenpo pali li wile lukin, li wile lawa la ona li wile sona
senju-policy-view = lukin li ken
senju-policy-view-note = lukin li ken. tenpo pali li wile lawa la ona li wile sona
senju-policy-operate = ale li ken
senju-policy-operate-note = lukin li ken, lawa li ken. ona li wile sona ala
