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

settings-theme = Theme
settings-theme-description = The colors of the whole screen. Until you pick a theme, the colors are those of the theme plugin you have enabled. This setting is for this device only.
# Gasho's own themes. The others go by their names, the same in every language.
settings-theme-gasho = Gasho (default)
settings-theme-light = Light
settings-theme-not-saved = Couldn’t save the theme. { $error }
# What 「設定を探す」 finds 「表示」 by where it has 「テーマ」, besides the themes' names, never shown.
settings-theme-words = theme color scheme colors

settings-text-size = Conversation text size
# In the bubble of the 「i」 beside the title, as the other cards' descriptions are; last, where the setting is kept.
settings-text-size-description = The text of the conversation on the session screen. The message box stays the same. This setting is for this device only.
# In its place in Gasho Canary, which has the screens of the plugins.
settings-text-size-description-plugins = The text of the conversation on the session screen, and the text you read on plugin screens. The message box and buttons stay the same. This setting is for this device only.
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

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

# What it is read out as.
settings-about = About { $title }

## Errors

settings-file-missing = The settings file wasn’t found.
