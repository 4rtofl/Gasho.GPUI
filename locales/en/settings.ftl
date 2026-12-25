# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## 表示

settings-display = Display
# Under 「表示」 in the list of the settings.
settings-display-value = Conversation text { $size }px
# What 「設定を探す」 finds 「表示」 by, never shown.
settings-display-words = conversation text size font sample reset to default

settings-text-size = Conversation text size
# In the bubble of the 「i」 beside the title, as the other cards' descriptions are; last, where the setting is kept.
settings-text-size-description = The text of the conversation on the session screen. The message box stays the same. This setting is for this device only.
# Right after the size, such as 14px.
settings-text-size-standard = { " " }(default)
settings-text-size-reset = Reset to default
settings-text-size-smaller = Smaller
settings-text-size-larger = Larger
settings-text-size-sample = Sample
settings-text-size-not-saved = Couldn’t save the text size. { $error }

# The conversation shown as the sample, in Markdown: what a person asks an agent, and its answer.
settings-sample-request = The login button sometimes can’t be pressed. Find out why and fix it
settings-sample-cause = The cause was the condition that disables the button. An email address with **spaces** before or after it was taken as invalid.
settings-sample-trimmed = Spaces before and after the address are now removed before the check
settings-sample-tested = Added a test of `LoginForm`

## Errors

settings-file-missing = The settings file wasn’t found.
