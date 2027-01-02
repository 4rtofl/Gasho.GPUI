# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = nasin ilo
# Under 「設定を探す」, where what was typed finds nothing.
settings-none-found = nasin ala li sama.
# Over the agents, each with the model and Effort its new sessions start with.
settings-agents-heading = nanpa wan pi tenpo pali sin
# The heading over 「既定」 and 「オーケストレーション」.
settings-agents = jan ilo

## 一般

settings-general = ijo ale
# Under 「一般」 in the list of the settings: whether Ctrl+Enter sends.
settings-general-value-on = o pana kepeken Ctrl+Enter: open
settings-general-value-off = o pana kepeken Ctrl+Enter: lape
# What 「設定を探す」 finds 「一般」 by, never shown.
settings-general-words = o pana kepeken Ctrl+Enter linja sin

settings-ctrl-enter-send = o pana kepeken Ctrl+Enter
settings-ctrl-enter-send-description = open la Enter li pali e linja sin, Ctrl+Enter li pana (macOS la ⌘+Enter). lape la Enter li pana, Shift+Enter li pali e linja sin. nasin ni li lon ilo ni taso.
settings-ctrl-enter-send-not-saved = mi ken ala awen e nasin pana. { $error }

## 表示

settings-display = lukin
# Under 「表示」 in the list of the settings.
settings-display-value = sitelen toki { $size }px
# What 「設定を探す」 finds 「表示」 by, never shown.
settings-display-words = suli pi sitelen toki ijo lukin nanpa wan

settings-theme = nasin kule
settings-theme-description = ni li kule pi lipu ale. sina wile ala e nasin la kule li tan ilo sin open pi nasin kule. nasin ni li lon ilo ni taso.
# Gasho's own themes. The others go by their names, the same in every language.
settings-theme-gasho = Gasho (nanpa wan)
settings-theme-light = walo
settings-theme-not-saved = mi ken ala awen e nasin kule. { $error }
# On the card of a theme plugin, on the plugins screen.
settings-theme-plugin-note = sina ken ante e nasin kule lon “lukin” pi nasin ilo.
# What 「設定を探す」 finds 「表示」 by where it has 「テーマ」, besides the themes' names, never shown.
settings-theme-words = nasin kule kule
settings-island-header = o ante e sewi tawa Dynamic Island
settings-island-header-description = sewi pi tenpo pali li kama Dynamic Island, li lon sewi pi toki. tenpo mute la ona li lili. luka sina li lon ona la ona li open. nasin ni li lon ilo ni taso.
settings-island-header-not-saved = mi ken ala awen e nasin sewi. { $error }

settings-text-size = suli pi sitelen toki
# In the bubble of the 「i」 beside the title, as the other cards' descriptions are; last, where the setting is kept.
settings-text-size-description = ni li sitelen toki lon tenpo pali. sitelen lon poki sitelen li ante ala. nasin ni li lon ilo ni taso.
settings-text-size-description-plugins = ni li suli pi sitelen toki lon tenpo pali, li suli pi sitelen lon ilo sin. sitelen pi poki sitelen en nena li ante ala. nasin ni li lon ilo ni taso.
# Right after the size, such as 14px.
settings-text-size-standard = { " " }(nanpa wan)
settings-text-size-reset = o tawa nanpa wan
settings-text-size-smaller = o lili
settings-text-size-larger = o suli
settings-text-size-sample = ijo lukin
settings-text-size-not-saved = mi ken ala awen e suli sitelen. { $error }

# The conversation shown as the sample, in Markdown: what a person asks an agent, and its answer.
settings-sample-request = tenpo la mi ken ala luka e nena pi kama insa. o alasa e tan. o pona e ona
settings-sample-cause = tan li ni: ijo li lape e nena. **ala** li lon poka pi nimi sina la ilo li pilin e ni: nimi li pona ala.
settings-sample-trimmed = tenpo ni la ilo li weka e ala lon poka, li lukin e nimi
settings-sample-tested = mi sin e lukin 1 tawa `LoginForm`

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

# What it is read out as.
settings-about = sona: { $title }

## 通知

settings-notifications = toki kama
# Under 「通知」 in the list of the settings: how many kinds this device is notified of.
settings-notifications-on = open · nasin { $count }
settings-notifications-off = lape
# What 「設定を探す」 finds 「通知」 by, never shown.
settings-notifications-words = ilo kalama toki kama tawa ilo ni toki kama lon tomo pini wile e sina awen pakala

settings-notify = o toki tawa ilo ni
settings-notify-description = ilo Gasho li pali la OS li pana e nimi pi tenpo pali e nasin pi toki kama. ona li pana ala e toki sina. sina lukin e ilo Gasho la toki li kama ala tawa ilo ni. nasin ni li lon ilo ni taso.
settings-notify-choose = ni li open la sina ken wile e nasin pi toki kama.
settings-notify-not-saved = mi ken ala awen e nasin pi toki kama. { $error }
# { $why }: what the OS says.
settings-notify-not-shown = mi ken ala pana e toki kama lon ilo ni: { $why }

settings-home-notify = toki kama lon tomo
settings-home-notify-description = nasin ni li lon kulupu pi toki kama, li lon nanpa poka “tomo”, li lon poka, li lon lipu lili. ona li sama lon ilo ale. nasin li lape la toki kama ona li awen lon. “o toki tawa ilo ni” li lawa e toki kama tawa ilo ni.

# The kinds of notification, and when each comes (src/notify.rs).
settings-notify-done = pini
settings-notify-done-note = jan ilo li pini e toki la
settings-notify-permission = wile e sina
settings-notify-permission-note = ona li wile ken, li wile sona, li wile e ni: sina ken e nasin pali
settings-notify-idle = awen
settings-notify-idle-note = toki li pini, wile sina li kama ala lon tenpo suli la
settings-notify-error = pakala
settings-notify-error-note = pakala li pini e pali la

## The agents' defaults

# Under an agent in the list of the settings, where neither a model nor an Effort is set.
settings-agent-default = nanpa wan { $agent }
# There too, in place of the Effort: the model has no Effort levels.
settings-no-effort = Effort ala
# What 「設定を探す」 finds Claude Code, Codex and Antigravity, and Qwen Code by, never shown.
settings-claude-words = jan ilo nanpa wan lawa sona nanpa wan Effort nanpa wan Opus Fable Sonnet Haiku
settings-agent-words = jan ilo nanpa wan lawa sona Effort
settings-qwen-words = jan ilo nanpa wan lawa sona Effort sona ala
# Of 「既定」, which has all of the agents' in one category.
settings-defaults-words = jan ilo nanpa wan lawa sona Effort mani

settings-default-agent = ni o jan ilo nanpa wan
# 「＋」 is the button that starts a session.
settings-default-agent-claude = “+” li open e ilo Claude Code. jan ilo ante li kama nanpa wan la ni li lape. nasin ni li sama lon ilo ale.
settings-default-agent-other = “+” li open e ilo { $agent }. ilo pali li ken ala kepeken e ilo { $agent } la ilo Claude Code li open. sina lape e ni la ilo Claude Code li kama nanpa wan. nasin ni li sama lon ilo ale.
# Of the settings in a window of their own, where the agents' defaults are in one category.
settings-defaults-agent = jan ilo nanpa wan
settings-defaults-agent-description = “+” li open e jan ilo ni. ilo pali li ken ala kepeken e ona la ilo Claude Code li open. nasin ni li sama lon ilo ale.
settings-defaults-claude-description = ni li lawa sona li Effort pi tenpo pali sin Claude Code (tan ilo Gasho, tan ilo sin, tan gasho-daemon session launch). lawa sona li jo ala e Effort ni la mi kepeken e Effort poka. ona li open la poki sitelen li ken ante e nasin pi tenpo pali ona taso. toki li open sin anu kama tu la ni li pali ala. nasin ni li sama lon ilo ale.
settings-defaults-pick-model = o wile e lawa sona
settings-defaults-models = lawa sona { $agent }
settings-defaults-price = kama ${ $input } · pana ${ $output }
settings-defaults-model-missing = { $model }: { $why }.

settings-claude-model-description = ni li lawa sona pi tenpo pali sin Claude Code (tan ilo Gasho, tan ilo sin, tan gasho-daemon session launch). ona li open la poki sitelen li ken ante e lawa sona pi tenpo pali ona taso. toki li open sin anu kama tu la ni li pali ala. nasin ni li sama lon ilo ale.
settings-claude-effort-description = ni li Effort pi tenpo pali sin Claude Code. lawa sona li jo ala e Effort ni la mi kepeken e Effort poka. toki li open sin anu kama tu la ni li pali ala. nasin ni li sama lon ilo ale.
# Of an agent whose gasho-daemon leaves out an Effort the model does not have (Codex).
settings-agent-model-description = ni li lawa sona li Effort pi tenpo pali sin { $agent } (tan ilo Gasho, tan ilo sin, tan gasho-daemon session launch). ilo { $agent } lon ilo pali li jo ala e ona la mi kepeken ala e ona, li toki e ni tawa sina. toki li open sin anu kama tu la ni li pali ala. nasin ni li sama lon ilo ale.
# Of one whose gasho-daemon takes a near one instead (Antigravity, Qwen Code).
settings-agent-model-description-near = ni li lawa sona li Effort pi tenpo pali sin { $agent } (tan ilo Gasho, tan ilo sin, tan gasho-daemon session launch). ilo { $agent } lon ilo pali li jo ala e lawa sona la mi kepeken ala e ona. lawa sona li jo ala e Effort la mi kepeken e Effort poka. mi toki e ni tawa sina. toki li open sin anu kama tu la ni li pali ala. nasin ni li sama lon ilo ale.

# Under 「既定」 among the models: what the agent itself is set to is used.
settings-model-own = sama nasin pi ilo { $agent } lon ilo pali
# Under a model set as the default that is not in the list.
settings-model-not-listed = ona li lon ala kulupu
settings-model-not-anywhere = kulupu pi ilo pali ale la ona li lon ala
settings-model-not-on-pro = esun Pro la sina ken ala kepeken e ona
# The last of the models: opens and closes the rest of them.
settings-more-models = lawa sona ante
settings-no-fable-on-pro = ilo pali pi esun Pro li ken ala kepeken e Fable. Fable li nanpa wan la mi kepeken e lawa sona nanpa wan pi ilo Claude Code.
settings-no-models-yet = sina open e tenpo pali { $agent } la sina ken wile e lawa sona { $agent } tan kulupu.

# Under the Effort levels, where 「既定」 is picked.
settings-claude-effort-own = mi open sama nasin pi ilo Claude Code lon ilo pali (effortLevel).
settings-agent-effort-own = mi open sama nasin pi ilo { $agent }.
settings-model-without-effort = { $model } li jo ala e Effort.
# The Effort levels that are not Claude Code's, and what each does. 「思考なし」 is one's name.
settings-effort-none = o sona ala
settings-effort-none-note = ona li sona ala, li toki
settings-effort-minimal-note = ona li sona lili, li toki
settings-effort-ultra-note = ona li sona pi suli ale, li tu e pali, li pali e ale

# Why what is set will not be used as it is.
settings-default-model-gone = ilo { $agent } lon ilo pali ale li jo ala e lawa sona nanpa wan “{ $model }”. mi kepeken ala e ona, li open kepeken lawa sona nanpa wan pi ilo { $agent }.
settings-default-effort-without = { $model } li jo ala e Effort. mi kepeken ala e Effort nanpa wan “{ $effort }”.
settings-default-effort-near = { $model } li jo ala e Effort nanpa wan “{ $effort }”. mi open la mi kepeken e Effort poka pi { $model } ni.
settings-default-effort-not-on-model = { $model } li ken ala kepeken e Effort nanpa wan “{ $effort }”. mi kepeken ala e ona, li open kepeken Effort nanpa wan pi ilo { $agent }.
settings-default-effort-not-on-any = lawa sona ale pi ilo { $agent } li ken ala kepeken e Effort nanpa wan “{ $effort }”. mi kepeken ala e ona, li open kepeken Effort nanpa wan pi ilo { $agent }.

## サイドバー

settings-sidebar = poka
# Under 「サイドバー」 in the list of the settings: the headings for the worktrees, or the items of the sidebar and those
# hidden from it.
settings-sidebar-value-no-headings = nimi kulupu worktree ala
settings-sidebar-value-headings = nimi kulupu worktree { $count }
settings-sidebar-value-items = ijo { $count } · ijo len { $hidden }
# What 「設定を探す」 finds 「サイドバー」 by, never shown.
settings-sidebar-words = nimi kulupu worktree kulupu pi wile sina ijo poka o ante e nasin ilo ante o tawa nasin open

# How the items show: with their names, or as tiles with their icon alone.
settings-item-look = nasin lukin pi ijo poka
settings-item-look-description = ijo tan “tomo” tawa “nasin ilo” li lon sewi poka. ni li nasin lukin ona. nasin ni li lon ilo ni taso.
settings-item-look-names = sitelen en nimi
# Beside 名前も出す.
settings-item-look-standard = (nanpa wan)
settings-item-look-tiles = sitelen taso
settings-item-look-not-saved = mi ken ala awen e nasin lukin pi ijo poka. { $error }
# What 「設定を探す」 finds 「サイドバー」 by too, never shown.
settings-item-look-words = nasin lukin pi ijo poka sitelen en nimi sitelen taso supa

settings-items = ijo poka
settings-items-description = o ante e nasin kepeken luka anu ↑↓. ilo sin li pana e ijo la sina ken len e ona. ijo len li lon “ilo ante” lon sewi pi “nasin ilo”. nasin ni li sama lon ilo ale.
settings-items-reset = o tawa nasin open
settings-items-drag = o ante e nasin kepeken luka
# { $item }: the item's name.
settings-items-show = o lukin e { $item } lon poka
# Under an item's name: whose it is, Gasho's or a plugin's, and whether it is hidden.
settings-items-of-gasho = ijo Gasho
settings-items-of-plugin = ilo sin { $plugin }
settings-items-of-plugin-hidden = ilo sin { $plugin } · lon “ilo ante”
# The rows that stay last, 「その他のツール」 with the hidden items in it and 「設定」, and what is under their names.
settings-items-more = ilo ante
settings-items-more-holds = ijo len { $count } li lon insa. ni li lon sewi pi “nasin ilo” lon tenpo ale
settings-items-more-empty = ijo len li lon ala la ni li lon ala
settings-items-last = ni li lon pini lon tenpo ale

settings-headings = nimi kulupu worktree
# 「手で決めた状態」 is one of the ways to group the worktrees, in the menu of their list in the sidebar, and 「その他」
# the last heading, of the worktrees put under none.
settings-headings-description = ni li nimi kulupu pi “kulupu pi wile sina” tawa worktree lon poka. nena ▤ lon kulupu worktree lon poka la o wile e “kulupu pi wile sina”. nimi kulupu li kama lon nasin ni. sina tawa e worktree tawa nimi kulupu kepeken luka la ona li kama lon kulupu ni. worktree li lon ala kulupu, anu kulupu ona li weka la ona li lon “ante” lon pini. nimi kulupu en worktree ona li sama lon ilo ale.
settings-headings-count = { $count }
settings-headings-none = nimi kulupu li lon ala. worktree ale li lon “ante”.
settings-headings-add = o sin e nimi kulupu
settings-headings-delete = o weka
settings-headings-too-long = nimi kulupu li ken jo e sitelen { $max } taso.
# Tooltips of the arrows that move a heading, or an item of the sidebar.
settings-move-up = o tawa sewi
settings-move-down = o tawa anpa

## プラグイン

settings-plugins = ilo sin
# What 「設定を探す」 finds 「プラグイン」 by, besides the plugins' names and their settings', never shown.
settings-plugins-words = nasin pi ilo sin
# Of 「オーケストレーション」.
settings-orchestration-words = jan ilo lawa nimi pali lawa sona kulupu Effort o kama jo e nimi pali poka selo kepeken pona pi lawa sona pali pona o tawa nasin open

## バージョン

settings-versions = nanpa ilo
# What 「設定を探す」 finds 「バージョン」 by, never shown.
settings-versions-words = nanpa ilo gasho-hub gasho-daemon gasho-gpui API pi ilo sin o pali sama o sin
settings-versions-hub = ilo lawa Gasho (gasho-hub)
settings-versions-build = nanpa pi sitelen ilo
settings-versions-plugin-api = API pi ilo sin
# { $name }: a working server.
settings-versions-daemon = gasho-daemon ({ $name })
# Beside a working server's version.
settings-versions-plugin-api-of = API pi ilo sin { $version }
# A line of what is copied: { $version } is such as gasho-hub: 1.82.0, and { $details } what is said beside it.
settings-versions-line = { $version } ({ $details })
settings-versions-copy = o pali sama e nanpa
settings-versions-copied = mi pali sama
# Beside a version: a newer one, which can be updated to from Gasho, or not.
settings-versions-update = sina ken sin tawa { $version }
settings-versions-newer = { $version } li lon
# Their tooltip.
settings-versions-open-updates = o open e lipu ilo, e wan ona pi nanpa sin

## ログ

settings-logs = lipu pali
settings-logs-words = lipu pali pakala ike awen
settings-logs-source = lipu pali pi ilo seme
settings-logs-level = suli
settings-logs-level-all = suli ale
settings-logs-level-info = sona en ike en pakala
settings-logs-level-warn = ike en pakala
settings-logs-level-error = pakala taso
settings-logs-since = suno open
settings-logs-since-all = tan open
settings-logs-since-day = tan: { $day }
settings-logs-until = suno pini
settings-logs-until-all = tawa tenpo ni
settings-logs-until-day = tawa: { $day }
settings-logs-search = o alasa kepeken nimi
settings-logs-refresh = o lukin sin
settings-logs-export = o awen lon lipu
settings-logs-offline = linja li lon ala la mi ken ala lukin e lipu pali.
settings-logs-outdated = sina sin e ni la sina ken lukin: { $programs }
settings-logs-off = nasin ilo la lipu pali li awen ala.
settings-logs-unreadable = mi ken ala lukin e lipu pali.
settings-logs-no-answer = toki li kama ala.
settings-logs-none = linja sitelen ni li lon ala.
settings-logs-empty = lipu pali li lon ala.
settings-logs-end = lipu pali pi tenpo pini mute li lon ala.
settings-logs-searched = mi alasa, taso linja sitelen ni li lon ala.
settings-logs-search-on = o awen alasa
settings-logs-skipped = linja sitelen la mi ken ala lukin: { $count }
settings-logs-saved = mi awen: { $file }
settings-logs-not-saved = mi ken ala awen: { $error }

## モニタ

settings-monitor = lukin ilo
settings-monitor-words = lukin ilo CPU GPU sona ilo poki linja pali mute kepeken
settings-monitor-every = 2 s ale la mi lukin sin
settings-monitor-outdated = sina sin e ilo gasho-daemon e ilo lawa Gasho la sina ken lukin.
settings-monitor-outdated-direct = sina sin e ilo gasho-daemon la sina ken lukin.
settings-monitor-behind = lipu Gasho li lon monsi la mi lukin ala.
settings-monitor-stopped = nanpa sin li kama ala.
settings-monitor-cores = wan lawa { $count }
settings-monitor-load = suli pali { $load }
settings-monitor-disk = poki ilo
settings-monitor-network = linja ilo
settings-monitor-read = lukin { $speed }
settings-monitor-written = sitelen { $speed }
settings-monitor-received = kama { $speed }
settings-monitor-sent = pana { $speed }
settings-monitor-speed = { $amount }/s
settings-monitor-highest = sewi { $speed }
settings-monitor-graph = 5 min pini: { $values }
settings-monitor-range = tan { $low } tawa { $high }
settings-monitor-gpus-unreadable = mi ken ala lukin e nanpa GPU
settings-monitor-no-gpu = GPU li lon ala
settings-monitor-gpu-driver = ilo nvidia-smi li ken ala. tan ni la mi ken ala lukin e mute kepeken
settings-monitor-gpu-permission = mi jo ala e ken. tan ni la mi ken ala lukin e mute kepeken
settings-monitor-gpu-unsupported = mi ken ala lukin e mute kepeken pi GPU ni
settings-monitor-unreadable = mi ken ala lukin
settings-monitor-disk-space-unreadable = mi ken ala lukin e mute pi poki ilo
settings-monitor-disk-speed-unreadable = mi ken ala lukin e wawa pi lukin en sitelen

## Errors

settings-file-missing = lipu pi nasin ilo li lon ala.
# A change of the headings. { $error } is one of the two below, or why the Gasho server refused.
settings-not-saved = mi ken ala awen e ni: { $error }
settings-refused = ilo lawa Gasho li ken ala.
settings-no-answer = toki ala li kama.
