# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The cards of a reply (g2rusl)

## Around a card (src/ui/g2rusl.rs)

g2rusl-show-words = o lukin e toki
g2rusl-hide-words = o len e toki
# G2RUSL is the language a card is written in.
g2rusl-copy = o pali sama e G2RUSL
# { $why }: one of the last texts of this file.
g2rusl-stopped = nanpa ni la mi ken ala awen pali. { $why }

## The parts of a card (src/ui/g2rusl/parts.rs, controls.rs, picture.rs)

# Beside the label of a control, while its value is one the agent guessed.
g2rusl-guess = ken la ni
# Under a list or a chart: how many more there are than are shown.
g2rusl-omitted = ante { $count } li lon
# The last of a card's options, to write an answer not among them; the next one is in its empty field.
g2rusl-other = ante
g2rusl-other-answer = o sitelen kepeken nimi sina
# A value that is true or false, on the axis of a chart.
g2rusl-yes = lon
g2rusl-no = lon ala

## The buttons that send a message from a card (src/ui/g2rusl/send.rs, pull.rs)

# Over the button: what is sent when it is pressed.
g2rusl-send-text = toki pana: { $text }
# On a track whose handle is pulled to its end to send. { $label }: what that does, as the agent wrote it, such as Start.
g2rusl-pull = o tawa e ni: { $label }
g2rusl-sent = mi pana
# Under the button: why the message was not sent.
g2rusl-not-connected = linja li lon ala. tan ni la mi ken ala pana.
g2rusl-maybe-sent = ken la ona li kama, ken la ona li kama ala. ona li lon ala toki la o pana sin.
# The next three: a message Claude Code or another agent would not take as words.
g2rusl-refused-shell = toki li open kepeken “!” la ona li pali sama nimi lawa pi ilo sitelen. tan ni la lipu ni li ken ala pana e ona.
g2rusl-refused-command = toki li open kepeken “/” la ona li pali sama nimi lawa pi jan ilo. tan ni la lipu ni li ken ala pana e ona.
# Files, and the other things an agent reads by “@”.
g2rusl-refused-file = jan ilo li lukin e lipu anu ijo pi nimi “@”. tan ni la lipu ni li ken ala pana e ona.

## A pull request a card shows the state of (src/ui/g2rusl/live.rs)

# The working server's gasho-daemon is too old.
g2rusl-pr-not-here = ilo pali ni li ken ala lukin e lipu PR lon tenpo ni.
g2rusl-pr-not-connected = linja li lon ala. tan ni la mi ken ala lukin e lipu PR lon tenpo ni.
g2rusl-pr-missing = mi lukin ala e lipu PR.
# { $why }: a sentence, such as that gh isn’t logged in.
g2rusl-pr-unread = mi ken ala lukin e lipu PR lon tenpo ni. { $why }
g2rusl-pr-failed = mi ken ala lukin e lipu PR. 1 min kama la mi lukin sin.

g2rusl-unheard = mi ken ala kalama. { $why }
g2rusl-sound-no-answer = ilo kalama li toki ala.

## Why a card cannot go on with a value, after g2rusl-stopped (src/ui/g2rusl/says.rs)

# The names in the texts, such as range( ), are of the language the card is written in.
g2rusl-stop-steps = pali nanpa li mute ike (selo li { $most }).
g2rusl-stop-calls = insa pi pali nanpa li mute ike.
g2rusl-stop-range = range( ) li ken pali e ijo { $most } taso.
g2rusl-stop-scan = { ".scan( )" } li ken pali sin lon tenpo { $most } taso.
g2rusl-stop-unit = nimi pi nasin nanpa li suli ike (sitelen { $most } li selo).
g2rusl-stop-nesting = ijo li lon insa ijo lon tenpo mute ike (selo li { $most }).
g2rusl-stop-text = sitelen toki li mute ike (ale la { $most } KB li selo).
g2rusl-stop-parts = wan li mute ike (selo li { $most }).
# A part: a slider, a text, a button and so on. The card has functions that make them.
g2rusl-stop-part-calls = pali pi pana wan li mute ike (tenpo { $most } li selo).
g2rusl-stop-sends = nena pi pana toki li ken { $most } taso.
g2rusl-stop-bounds = selo nanpa li suli ike (-{ $most } tawa { $most } li ken).
# { $name }: the value, as it is named in the card.
g2rusl-stop-shared-input = wan 2 li linja tawa “{ $name }”.
g2rusl-stop-shapes = ijo sitelen li mute ike (selo li { $most }).
g2rusl-stop-sound = kalama li suli ike (kalama { $notes } en { $seconds } s li selo).
