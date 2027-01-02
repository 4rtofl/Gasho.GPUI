# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = Settings
# Under 「設定を探す」, where what was typed finds nothing.
settings-none-found = No matching settings.
# Over the agents, each with the model and Effort its new sessions start with.
settings-agents-heading = Defaults for new sessions
# The heading over 「既定」 and 「オーケストレーション」.
settings-agents = Agents

## 一般

settings-general = General
# Under 「一般」 in the list of the settings: whether Ctrl+Enter sends.
settings-general-value-on = Send with Ctrl+Enter: On
settings-general-value-off = Send with Ctrl+Enter: Off
# What 「設定を探す」 finds 「一般」 by, never shown.
settings-general-words = send with Ctrl+Enter new line break Return

settings-ctrl-enter-send = Send with Ctrl+Enter
settings-ctrl-enter-send-description = When on, Enter starts a new line in the message box, and Ctrl+Enter (⌘+Enter on macOS) sends. When off, Enter sends, and Shift+Enter starts a new line. This setting is for this device only.
settings-ctrl-enter-send-not-saved = Couldn’t save how messages are sent. { $error }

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
# On the card of a theme plugin, on the plugins screen.
settings-theme-plugin-note = You can pick a theme in Settings, under “Display”.
# What 「設定を探す」 finds 「表示」 by where it has 「テーマ」, besides the themes' names, never shown.
settings-theme-words = theme color scheme colors

settings-island-header = Show the header as a Dynamic Island
settings-island-header-description = The header of a session floats over the conversation as a Dynamic Island. It stays folded, and opens when you point at it. This setting is for this device only.
settings-island-header-not-saved = Couldn’t save the header setting. { $error }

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

## 通知

settings-notifications = Notifications
# Under 「通知」 in the list of the settings: how many kinds this device is notified of.
settings-notifications-on = { $count ->
    [one] On · { $count } kind
   *[other] On · { $count } kinds
}
settings-notifications-off = Off
# What 「設定を探す」 finds 「通知」 by, never shown.
settings-notifications-words = bell desktop notifications notify on this device notifications on Home done waiting for you ready for input error

settings-notify = Notify on this device
settings-notify-description = While Gasho is running, system notifications show only the session’s name and the kind of notification, never what the conversation says. This device isn’t notified while Gasho is in front. This setting is for this device only.
settings-notify-choose = Turn this on to choose what you’re notified about.
settings-notify-not-saved = Couldn’t save the notification settings. { $error }
# { $why }: what the OS says.
settings-notify-not-shown = Couldn’t show a notification on this device: { $why }

settings-home-notify = Notifications on Home
settings-home-notify-description = The kinds shown in the list on Home, in the number beside “Home”, and on the bells in the sidebar and the tabs. Notifications of the kinds you turn off are still kept. “Notify on this device” decides which ones reach this device. The same on every device.

# The kinds of notification, and when each comes (src/notify.rs).
settings-notify-done = Done
settings-notify-done-note = When the agent finishes its reply
settings-notify-permission = Waiting for you
settings-notify-permission-note = When a permission request, a question, or a plan needs your answer
settings-notify-idle = Ready for input
settings-notify-idle-note = When there’s no input for a while after a reply
settings-notify-error = Error
settings-notify-error-note = When a session stops with an error

## The agents' defaults

# Under an agent in the list of the settings, where neither a model nor an Effort is set.
settings-agent-default = { $agent } default
# There too, in place of the Effort: the model has no Effort levels.
settings-no-effort = No Effort
# What 「設定を探す」 finds Claude Code, Codex and Antigravity, and Qwen Code by, never shown.
settings-claude-words = default agent default model default Effort Opus Fable Sonnet Haiku
settings-agent-words = default agent model Effort
settings-qwen-words = default agent model Effort no thinking
# Of 「既定」, which has all of the agents' in one category.
settings-defaults-words = default agent model Effort prices

settings-default-agent = Make this the default agent
# 「＋」 is the button that starts a session.
settings-default-agent-claude = “+” starts Claude Code. This turns off when you make another agent the default. The same on every device.
settings-default-agent-other = “+” starts { $agent }, or Claude Code on a working server that can’t use { $agent }. Turn this off to go back to Claude Code. The same on every device.
# Of the settings in a window of their own, where the agents' defaults are in one category.
settings-defaults-agent = Default agent
settings-defaults-agent-description = The agent “+” starts. A working server that can’t use the agent you pick starts Claude Code. The same on every device.
settings-defaults-claude-description = The model and Effort for new Claude Code sessions, whether started from the screen, a plugin, or gasho-daemon session launch. If the model doesn’t have the Effort, the session starts with the closest one the model has. After a session starts, you can switch both in the message box. Not used when you reopen or fork a session. The same on every device.
settings-defaults-pick-model = Choose a model
settings-defaults-models = { $agent } models
settings-defaults-price = ${ $input } in · ${ $output } out
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = The model for new Claude Code sessions, whether started from the screen, a plugin, or gasho-daemon session launch. After a session starts, you can switch its model in the message box. Not used when you reopen or fork a session. The same on every device.
settings-claude-effort-description = The Effort for new Claude Code sessions. If the model doesn’t have it, the session starts with the closest one the model has. Not used when you reopen or fork a session. The same on every device.
# Of an agent whose gasho-daemon leaves out an Effort the model does not have (Codex).
settings-agent-model-description = The model and Effort for new { $agent } sessions, whether started from the screen, a plugin, or gasho-daemon session launch. If { $agent } on the working server doesn’t have one of them, the session starts without it and says so on the screen. Not used when you reopen or fork a session. The same on every device.
# Of one whose gasho-daemon takes a near one instead (Antigravity, Qwen Code).
settings-agent-model-description-near = The model and Effort for new { $agent } sessions, whether started from the screen, a plugin, or gasho-daemon session launch. If { $agent } on the working server doesn’t have the model, the session starts without it. If the model doesn’t have the Effort, the closest one is used. Either way, the screen says so. Not used when you reopen or fork a session. The same on every device.

# Under 「既定」 among the models: what the agent itself is set to is used.
settings-model-own = As set in { $agent } on the working server
# Under a model set as the default that is not in the list.
settings-model-not-listed = Not in the list
settings-model-not-anywhere = Not in any working server’s list
settings-model-not-on-pro = Not available on the Pro plan
# The last of the models: opens and closes the rest of them.
settings-more-models = Other models
settings-no-fable-on-pro = Fable can’t be used on a working server on the Pro plan. Even if Fable is the default model, sessions there start with Claude Code’s default model.
settings-no-models-yet = Open a { $agent } session, and you can choose from { $agent }’s models here.

# Under the Effort levels, where 「既定」 is picked.
settings-claude-effort-own = Starts as set in Claude Code on the working server (effortLevel).
settings-agent-effort-own = Starts as set in { $agent }.
settings-model-without-effort = { $model } has no Effort levels.
# The Effort levels that are not Claude Code's, and what each does. 「思考なし」 is one's name.
settings-effort-none = No thinking
settings-effort-none-note = Answers without thinking
settings-effort-minimal-note = Answers with hardly any thinking
settings-effort-ultra-note = Thinks the longest and splits up the work on its own

# Why what is set will not be used as it is.
settings-default-model-gone = The default model “{ $model }” isn’t in { $agent }’s list on any working server. Sessions start with { $agent }’s own default model instead.
settings-default-effort-without = { $model } has no Effort levels. Sessions start without the default Effort “{ $effort }”.
settings-default-effort-near = { $model } doesn’t have the default Effort “{ $effort }”. Sessions start with the closest one it has.
settings-default-effort-not-on-model = The default Effort “{ $effort }” can’t be used with { $model }. Sessions start with { $agent }’s own default Effort instead.
settings-default-effort-not-on-any = The default Effort “{ $effort }” can’t be used with any of { $agent }’s models. Sessions start with { $agent }’s own default Effort instead.

## サイドバー

settings-sidebar = Sidebar
# Under 「サイドバー」 in the list of the settings: the headings for the worktrees, or the items of the sidebar and those
# hidden from it.
settings-sidebar-value-no-headings = No worktree headings
settings-sidebar-value-headings = { $count ->
    [one] { $count } worktree heading
   *[other] { $count } worktree headings
}
settings-sidebar-value-items = { $count ->
    [one] { $count } item · { $hidden } hidden
   *[other] { $count } items · { $hidden } hidden
}
# What 「設定を探す」 finds 「サイドバー」 by, never shown.
settings-sidebar-words = worktree headings your own statuses sidebar items reorder more tools restore original order

# How the items show: with their names, or as tiles with their icon alone.
settings-item-look = How sidebar items show
settings-item-look-description = How the items at the top of the sidebar show, from Home to Settings. This setting is for this device only.
settings-item-look-names = With names
# Beside 名前も出す.
settings-item-look-standard = (default)
settings-item-look-tiles = Icons only
settings-item-look-not-saved = Couldn’t save how sidebar items show. { $error }
# What 「設定を探す」 finds 「サイドバー」 by too, never shown.
settings-item-look-words = how sidebar items show with names icons only tiles

settings-items = Sidebar items
settings-items-description = Drag or use ↑↓ to reorder. Turn off an item a plugin added to hide it from the sidebar; you can still open it from “More tools” above “Settings”. The same on every device.
settings-items-reset = Restore original order
settings-items-drag = Drag to reorder
# { $item }: the item's name.
settings-items-show = Show { $item } in the sidebar
# Under an item's name: whose it is, Gasho's or a plugin's, and whether it is hidden.
settings-items-of-gasho = Part of Gasho
settings-items-of-plugin = { $plugin } plugin
settings-items-of-plugin-hidden = { $plugin } plugin · In “More tools”
# The rows that stay last, 「その他のツール」 with the hidden items in it and 「設定」, and what is under their names.
settings-items-more = More tools
settings-items-more-holds = { $count ->
    [one] Holds { $count } hidden item. Always above “Settings”
   *[other] Holds { $count } hidden items. Always above “Settings”
}
settings-items-more-empty = Appears only when items are hidden
settings-items-last = Always last

settings-headings = Worktree headings
# 「手で決めた状態」 is one of the ways to group the worktrees, in the menu of their list in the sidebar, and 「その他」
# the last heading, of the worktrees put under none.
settings-headings-description = The headings used when the sidebar groups worktrees by “Your own statuses”. To see them in this order, open the ▤ menu of the sidebar’s worktree list and group by “Your own statuses”. Drag a worktree onto a heading to put it there. Worktrees you haven’t put under a heading, and those whose heading was deleted, are listed under “Other” at the end. The headings, and the worktrees under them, are the same on every device.
settings-headings-count = { $count ->
    [one] { $count } heading
   *[other] { $count } headings
}
settings-headings-none = No headings yet. Every worktree is listed under “Other”.
settings-headings-add = Add heading
settings-headings-delete = Delete
settings-headings-too-long = A heading’s name can have up to { $max } characters.
# Tooltips of the arrows that move a heading, or an item of the sidebar.
settings-move-up = Move up
settings-move-down = Move down

## プラグイン

settings-plugins = Plugins
# What 「設定を探す」 finds 「プラグイン」 by, besides the plugins' names and their settings', never shown.
settings-plugins-words = plugin settings
# Of 「オーケストレーション」.
settings-orchestration-words = lead roles models that take them candidates Effort add role low usage limits what models are good at restore defaults

## バージョン

settings-versions = Versions
# What 「設定を探す」 finds 「バージョン」 by, never shown.
settings-versions-words = versions gasho-hub gasho-daemon gasho-gpui plugin API copy update
settings-versions-hub = Gasho server (gasho-hub)
settings-versions-build = App build
settings-versions-plugin-api = Plugin API
# { $name }: a working server.
settings-versions-daemon = gasho-daemon ({ $name })
# Beside a working server's version.
settings-versions-plugin-api-of = Plugin API { $version }
# A line of what is copied: { $version } is such as gasho-hub: 1.82.0, and { $details } what is said beside it.
settings-versions-line = { $version } ({ $details })
settings-versions-copy = Copy versions
settings-versions-copied = Copied
# Beside a version: a newer one, which can be updated to from Gasho, or not.
settings-versions-update = Update to { $version }
settings-versions-newer = { $version } is out
# Their tooltip.
settings-versions-open-updates = Open the updates on the Devices screen

## ログ (src/ui/settings/logs.rs)

settings-logs = Logs
# What 「設定を探す」 finds 「ログ」 by, never shown.
settings-logs-words = log record error warning export
# The names of the fields, read aloud: whose log it is, and what is picked out of it.
settings-logs-source = Log to read
settings-logs-level = Level
settings-logs-level-all = All levels
# The lines of this level and of those graver.
settings-logs-level-info = Info and above
settings-logs-level-warn = Warnings and above
settings-logs-level-error = Errors only
settings-logs-since = First day
settings-logs-since-all = From the beginning
# { $day } is a date, 今日 or 昨日.
settings-logs-since-day = From: { $day }
settings-logs-until = Last day
settings-logs-until-all = Up to the latest
settings-logs-until-day = Until: { $day }
settings-logs-search = Filter by words
settings-logs-refresh = Refresh
settings-logs-export = Export
# In place of the lines, or under them: why no more are read.
settings-logs-offline = Can’t read the log because it’s not connected.
# { $programs } is such as gasho-daemon、中継サーバー.
settings-logs-outdated = To read the log, update: { $programs }
settings-logs-off = It’s set not to keep a log.
settings-logs-unreadable = Couldn’t read the log.
settings-logs-no-answer = No answer came back.
settings-logs-none = No lines match.
settings-logs-empty = No logs yet.
# Under the last line.
settings-logs-end = No older logs.
# Where many older lines were looked through and none was found, over the button that goes on.
settings-logs-searched = No lines match so far.
settings-logs-search-on = Keep searching
# Lines of the files that are not of a log.
settings-logs-skipped = Lines that couldn’t be read: { $count }
# { $file } is a path, and { $error } what the system says.
settings-logs-saved = Saved: { $file }
settings-logs-not-saved = Couldn’t save: { $error }

## モニタ (src/ui/settings/monitor.rs)

settings-monitor = Monitor
# What 「設定を探す」 finds 「モニタ」 by, never shown.
settings-monitor-words = hardware monitor CPU GPU memory disk network load usage
# Under 「モニタ」: one of these says how the values are, where they come, and why they do not.
settings-monitor-every = Updated every 2 seconds
settings-monitor-outdated = Update gasho-daemon and the Gasho server to see this.
# In its place where the app is connected to gasho-daemon itself, with no Gasho server.
settings-monitor-outdated-direct = Update gasho-daemon to see this.
settings-monitor-behind = Updates are paused while this window is behind another.
settings-monitor-stopped = Updates have stopped.
# Under the share of the CPU in use, side by side: its cores, and its load over the last minute, such as 2.31.
settings-monitor-cores = { $count ->
    [one] { $count } core
   *[other] { $count } cores
}
settings-monitor-load = Load { $load }
settings-monitor-disk = Disk
settings-monitor-network = Network
# What the disks and the network do now. { $speed } is settings-monitor-speed.
settings-monitor-read = Read { $speed }
settings-monitor-written = Write { $speed }
settings-monitor-received = Received { $speed }
settings-monitor-sent = Sent { $speed }
# So much a second, such as 1.5 MB/s. { $amount } is such as 1.5 MB.
settings-monitor-speed = { $amount }/s
# Beside 「ディスク」 and 「ネットワーク」: the speed at the top of their graph.
settings-monitor-highest = Peak { $speed }
# What a screen reader is told of a graph after its title, such as 「CPU」. { $values } is settings-monitor-range, or that
# after 「読み込み」 and 「書き込み」, both.
settings-monitor-graph = Past 5 minutes: { $values }
# From the lowest to the highest in a graph: of a share, such as 3%, or of a speed.
settings-monitor-range = { $low } to { $high }
# In the place of the GPUs.
settings-monitor-gpus-unreadable = Can’t read the GPU
settings-monitor-no-gpu = No GPU
# Under the name of a GPU, in place of the share of it in use.
settings-monitor-gpu-driver = Can’t read the usage because nvidia-smi isn’t available
settings-monitor-gpu-permission = Can’t read the usage without permission
settings-monitor-gpu-unsupported = Can’t read the usage of this GPU
# In the place of what gasho-daemon could not read just now, under the title of 「CPU」, 「メモリ」, a GPU or 「ネットワーク」.
settings-monitor-unreadable = Can’t be read
# The same under 「ディスク」: how much of each disk is in use, and how fast they are read and written.
settings-monitor-disk-space-unreadable = Can’t read the space in use
settings-monitor-disk-speed-unreadable = Can’t read the read and write speeds

## Errors

settings-file-missing = The settings file wasn’t found.
# A change of the headings. { $error } is one of the two below, or why the Gasho server refused.
settings-not-saved = Couldn’t save it: { $error }
settings-refused = The Gasho server refused it.
settings-no-answer = No answer came.
