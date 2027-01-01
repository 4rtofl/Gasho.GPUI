# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The cards of a reply (g2rusl)

## Around a card (src/ui/g2rusl.rs)

g2rusl-show-words = Show as text
g2rusl-hide-words = Hide text
# G2RUSL is the language a card is written in.
g2rusl-copy = Copy G2RUSL
# { $why }: one of the last texts of this file.
g2rusl-stopped = Can’t go on with this value. { $why }

## The parts of a card (src/ui/g2rusl/parts.rs, controls.rs, picture.rs)

# Beside the label of a control, while its value is one the agent guessed.
g2rusl-guess = Assumed value
# Under a list or a chart: how many more there are than are shown.
g2rusl-omitted = { $count } more
# The last of a card's options, to write an answer not among them; the next one is in its empty field.
g2rusl-other = Other
g2rusl-other-answer = Write it in your own words
# A value that is true or false, on the axis of a chart.
g2rusl-yes = Yes
g2rusl-no = No

## The buttons that send a message from a card (src/ui/g2rusl/send.rs, pull.rs)

# Over the button: what is sent when it is pressed.
g2rusl-send-text = Message to send: { $text }
# On a track whose handle is pulled to its end to send. { $label }: what that does, as the agent wrote it, such as Start.
g2rusl-pull = Slide: { $label }
g2rusl-sent = Sent
# Under the button: why the message was not sent.
g2rusl-not-connected = Not connected, so it couldn’t be sent.
g2rusl-maybe-sent = It may not have been delivered. If it isn’t in the conversation, send it again.
# The next three: a message Claude Code or another agent would not take as words.
g2rusl-refused-shell = A message that starts with “!” runs as a shell command, so a card can’t send it.
g2rusl-refused-command = A message that starts with “/” runs as a command of the agent, so a card can’t send it.
# Files, and the other things an agent reads by “@”.
g2rusl-refused-file = The agent reads the file or other item named after “@”, so a card can’t send it.

## A pull request a card shows the state of (src/ui/g2rusl/live.rs)

# The working server's gasho-daemon is too old.
g2rusl-pr-not-here = This working server can’t read the PR’s current state.
g2rusl-pr-not-connected = Not connected, so the PR’s current state can’t be read.
g2rusl-pr-missing = The PR wasn’t found.
# { $why }: a sentence, such as that gh isn’t logged in.
g2rusl-pr-unread = Can’t read the PR’s current state. { $why }
g2rusl-pr-failed = Couldn’t read the PR’s current state. Trying again in a minute.

## A sound of a card that is not heard (src/ui/g2rusl/sound.rs)

# Under its button. { $why }: a sentence, the next text or one of viewer-sound-… (viewer.ftl), such as that there is no
# device.
g2rusl-unheard = Couldn’t play the sound. { $why }
# The audio output device: opened, it takes nothing. The Viewer says it too ({ $why } of viewer-sound-not-played and
# viewer-video-silent).
g2rusl-sound-no-answer = The audio output device isn’t responding.

## Why a card cannot go on with a value, after g2rusl-stopped (src/ui/g2rusl/says.rs)

# The names in the texts, such as range( ), are of the language the card is written in.
g2rusl-stop-steps = Too much to calculate (maximum steps: { $most }).
g2rusl-stop-calls = The expressions are too deeply nested.
g2rusl-stop-range = range( ) can make { $most } items at most.
g2rusl-stop-scan = { ".scan( )" } can repeat { $most } times at most.
g2rusl-stop-unit = A unit is too long (maximum characters: { $most }).
g2rusl-stop-nesting = Values are nested too deeply (maximum levels: { $most }).
g2rusl-stop-text = Too much text to show (maximum { $most } KB in all).
g2rusl-stop-parts = Too many parts (maximum: { $most }).
# A part: a slider, a text, a button and so on. The card has functions that make them.
g2rusl-stop-part-calls = Functions that return parts are called too often (maximum calls: { $most }).
g2rusl-stop-sends = Too many buttons that send to the conversation (maximum: { $most }).
g2rusl-stop-bounds = A range is too wide (from -{ $most } to { $most } at most).
# { $name }: the value, as it is named in the card.
g2rusl-stop-shared-input = Two parts are connected to “{ $name }”.
g2rusl-stop-shapes = Too many shapes in a drawing (maximum: { $most }).
g2rusl-stop-sound = The sound is too long (maximum notes: { $notes }, seconds: { $seconds }).
