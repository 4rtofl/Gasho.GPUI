# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = 設定
# Under 「設定を探す」, where what was typed finds nothing.
settings-none-found = 当てはまる設定はありません。
# Over the agents, each with the model and Effort its new sessions start with.
settings-agents-heading = 新しいセッションの既定
# The heading over 「既定」 and 「オーケストレーション」.
settings-agents = エージェント

## 一般

settings-general = 一般
# Under 「一般」 in the list of the settings: whether Ctrl+Enter sends.
settings-general-value-on = Ctrl+Enter で送信 オン
settings-general-value-off = Ctrl+Enter で送信 オフ
# What 「設定を探す」 finds 「一般」 by, never shown.
settings-general-words = Ctrl+Enter で送信する Enter 改行 送信

settings-ctrl-enter-send = Ctrl+Enter で送信する
settings-ctrl-enter-send-description = オンのときは、入力欄で Enter は改行になり、Ctrl+Enter（macOS は ⌘+Enter）で送信します。オフのときは、Enter で送信し、Shift+Enter で改行します。この端末だけの設定です。
settings-ctrl-enter-send-not-saved = 送信のしかたを保存できませんでした。{ $error }

## 表示

settings-display = 表示
# Under 「表示」 in the list of the settings.
settings-display-value = 会話の文字 { $size }px
# What 「設定を探す」 finds 「表示」 by, never shown.
settings-display-words = 会話の文字の大きさ 見本 標準に戻す

settings-theme = テーマ
settings-theme-description = 画面全体の配色です。選ぶまでは、有効にしているテーマのプラグインの配色になります。この端末だけの設定です。
# Gasho's own themes. The others go by their names, the same in every language.
settings-theme-gasho = Gasho（標準）
settings-theme-light = ライト
settings-theme-not-saved = テーマを保存できませんでした。{ $error }
# On the card of a theme plugin, on the plugins screen.
settings-theme-plugin-note = テーマは設定の「表示」で選べます。
# What 「設定を探す」 finds 「表示」 by where it has 「テーマ」, besides the themes' names, never shown.
settings-theme-words = テーマ 配色

settings-island-header = ヘッダーを Dynamic Island にする
settings-island-header-description = セッション画面のヘッダーを、会話の上に浮かぶ Dynamic Island にします。ふだんはたたまれていて、ポインターを乗せると開きます。この端末だけの設定です。
settings-island-header-not-saved = ヘッダーの設定を保存できませんでした。{ $error }

settings-text-size = 会話の文字の大きさ
# In the bubble of the 「i」 beside the title, as the other cards' descriptions are; last, where the setting is kept.
settings-text-size-description = セッション画面の会話の文字です。入力欄の文字は変わりません。この端末だけの設定です。
# In its place in Gasho Canary, which has the screens of the plugins.
settings-text-size-description-plugins = セッション画面の会話と、プラグインの画面で読む文字の大きさです。入力欄やボタンの文字は変わりません。この端末だけの設定です。
# Right after the size, such as 14px.
settings-text-size-standard = （標準）
settings-text-size-reset = 標準に戻す
settings-text-size-smaller = 小さくする
settings-text-size-larger = 大きくする
settings-text-size-sample = 見本
settings-text-size-not-saved = 文字の大きさを保存できませんでした。{ $error }

# The conversation shown as the sample, in Markdown: what a person asks an agent, and its answer.
settings-sample-request = ログインのボタンが押せないことがある。原因を調べて直して
settings-sample-cause = 原因は、ボタンを押せなくする条件でした。メールアドレスの前後に**空白**が入っていると、形式が正しくないと判定されていました。
settings-sample-trimmed = 前後の空白を除いてから判定するように直しました
settings-sample-tested = `LoginForm` のテストを1件足しました

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

# What it is read out as.
settings-about = { $title }の説明

## 通知

settings-notifications = 通知
# Under 「通知」 in the list of the settings: how many kinds this device is notified of.
settings-notifications-on = オン・{ $count } 種類
settings-notifications-off = オフ
# What 「設定を探す」 finds 「通知」 by, never shown.
settings-notifications-words = ベル デスクトップ通知 この端末に通知する ホームに出す通知 完了 確認待ち 入力待ち エラー

settings-notify = この端末に通知する
settings-notify-description = Gasho が動いているあいだ、セッションの名前と通知の種類だけを OS の通知で出します。会話の中身は出しません。Gasho を前面に出しているあいだは、この端末には通知しません。この端末だけの設定です。
settings-notify-choose = オンにすると、通知する種類を選べます。
settings-notify-not-saved = 通知の設定を保存できませんでした。{ $error }
# { $why }: what the OS says.
settings-notify-not-shown = この端末に通知を出せませんでした：{ $why }

settings-home-notify = ホームに出す通知
settings-home-notify-description = ホームの通知の一覧と「ホーム」の横の数、サイドバーとタブのベルに出す種類です。オフにした種類の通知も残り、この端末に届く通知は「この端末に通知する」で決めます。どの端末でも同じです。

# The kinds of notification, and when each comes (src/notify.rs).
settings-notify-done = 完了
settings-notify-done-note = エージェントが応答を終えたとき
settings-notify-permission = 確認待ち
settings-notify-permission-note = 権限の確認、質問、計画の承認を待っているとき
settings-notify-idle = 入力待ち
settings-notify-idle-note = 応答のあと、しばらく入力がないとき
settings-notify-error = エラー
settings-notify-error-note = エラーで止まったとき

## The agents' defaults

# Under an agent in the list of the settings, where neither a model nor an Effort is set.
settings-agent-default = { $agent } の既定
# There too, in place of the Effort: the model has no Effort levels.
settings-no-effort = Effort なし
# What 「設定を探す」 finds Claude Code, Codex and Antigravity, and Qwen Code by, never shown.
settings-claude-words = 既定のエージェント 既定のモデル 既定の Effort Opus Fable Sonnet Haiku
settings-agent-words = 既定のエージェント モデル Effort
settings-qwen-words = 既定のエージェント モデル Effort 思考なし
# Of 「既定」, which has all of the agents' in one category.
settings-defaults-words = 既定のエージェント モデル Effort 価格

settings-default-agent = 既定のエージェントにする
# 「＋」 is the button that starts a session.
settings-default-agent-claude = 「＋」で Claude Code を起動します。ほかのエージェントを既定にすると、オフになります。どの端末でも同じです。
settings-default-agent-other = 「＋」で { $agent } を起動します。{ $agent } を使えない working server では、Claude Code を起動します。オフにすると、Claude Code に戻ります。どの端末でも同じです。
# Of the settings in a window of their own, where the agents' defaults are in one category.
settings-defaults-agent = 既定のエージェント
settings-defaults-agent-description = 「＋」で起動するエージェントです。選んだエージェントを使えない working server では、Claude Code を起動します。どの端末でも同じです。
settings-defaults-claude-description = 新しく起動する Claude Code のセッション（画面、プラグイン、gasho-daemon session launch）のモデルと Effort です。モデルにその Effort が無いときは、そのモデルにある近い Effort で起動します。起動したあとは、入力欄でそのセッションだけ切り替えられます。開き直し・フォークには使いません。どの端末でも同じです。
settings-defaults-pick-model = モデルを選ぶ
settings-defaults-models = { $agent } のモデル
settings-defaults-price = 入力 ${ $input }・出力 ${ $output }
settings-defaults-model-missing = { $model } は、{ $why }。

settings-claude-model-description = 新しく起動する Claude Code のセッション（画面、プラグイン、gasho-daemon session launch）のモデルです。起動したあとは、入力欄でそのセッションだけ切り替えられます。開き直し・フォークには使いません。どの端末でも同じです。
settings-claude-effort-description = 新しく起動する Claude Code のセッションの Effort です。モデルにその Effort が無いときは、そのモデルにある近い Effort で起動します。開き直し・フォークには使いません。どの端末でも同じです。
# Of an agent whose gasho-daemon leaves out an Effort the model does not have (Codex).
settings-agent-model-description = 新しく起動する { $agent } のセッション（画面、プラグイン、gasho-daemon session launch）のモデルと Effort です。working server の { $agent } に無いモデルや Effort は使わずに起動し、そのことを画面に出します。開き直し・フォークには使いません。どの端末でも同じです。
# Of one whose gasho-daemon takes a near one instead (Antigravity, Qwen Code).
settings-agent-model-description-near = 新しく起動する { $agent } のセッション（画面、プラグイン、gasho-daemon session launch）のモデルと Effort です。working server の { $agent } に無いモデルは使わずに起動し、そのモデルに無い Effort は近いものに寄せて、そのことを画面に出します。開き直し・フォークには使いません。どの端末でも同じです。

# Under 「既定」 among the models: what the agent itself is set to is used.
settings-model-own = working server の { $agent } の設定のまま
# Under a model set as the default that is not in the list.
settings-model-not-listed = 一覧にありません
settings-model-not-anywhere = どの working server の一覧にもありません
settings-model-not-on-pro = Pro プランでは使えません
# The last of the models: opens and closes the rest of them.
settings-more-models = その他のモデル
settings-no-fable-on-pro = Pro プランの working server では Fable を使えません。既定のモデルが Fable でも、Claude Code の既定のモデルで起動します。
settings-no-models-yet = { $agent } のセッションを開くと、{ $agent } のモデルの一覧から選べます。

# Under the Effort levels, where 「既定」 is picked.
settings-claude-effort-own = working server の Claude Code の設定（effortLevel）のまま起動します。
settings-agent-effort-own = { $agent } の設定のまま起動します。
settings-model-without-effort = { $model } には Effort がありません。
# The Effort levels that are not Claude Code's, and what each does. 「思考なし」 is one's name.
settings-effort-none = 思考なし
settings-effort-none-note = 考えずに答える
settings-effort-minimal-note = ほとんど考えずに答える
settings-effort-ultra-note = いちばんじっくり考え、作業を自動で分けて進める

# Why what is set will not be used as it is.
settings-default-model-gone = 既定のモデル「{ $model }」は、どの working server の { $agent } の一覧にもありません。起動では使わず、{ $agent } の既定のモデルで始めます。
settings-default-effort-without = { $model } には Effort がありません。既定の Effort「{ $effort }」は使わずに起動します。
settings-default-effort-near = 既定の Effort「{ $effort }」は、{ $model } にはありません。起動では、{ $model } の近い Effort に寄せます。
settings-default-effort-not-on-model = 既定の Effort「{ $effort }」は、{ $model } では選べません。起動では使わず、{ $agent } の既定の Effort で始めます。
settings-default-effort-not-on-any = 既定の Effort「{ $effort }」は、{ $agent } のどのモデルでも選べません。起動では使わず、{ $agent } の既定の Effort で始めます。

## サイドバー

settings-sidebar = サイドバー
# Under 「サイドバー」 in the list of the settings: the headings for the worktrees, or the items of the sidebar and those
# hidden from it.
settings-sidebar-value-no-headings = worktree の見出し なし
settings-sidebar-value-headings = worktree の見出し { $count } 個
settings-sidebar-value-items = 項目 { $count } 個・隠した { $hidden } 個
# What 「設定を探す」 finds 「サイドバー」 by, never shown.
settings-sidebar-words = worktree の見出し 手で決めた状態 サイドバーの項目 並べ替え その他のツール はじめの並びに戻す

# How the items show: with their names, or as tiles with their icon alone.
settings-item-look = サイドバーの項目の表示
settings-item-look-description = サイドバーの上の、ホームから設定までの項目の出し方です。この端末だけの設定です。
settings-item-look-names = 名前も出す
# Beside 名前も出す.
settings-item-look-standard = （標準）
settings-item-look-tiles = アイコンだけ
settings-item-look-not-saved = サイドバーの項目の表示を保存できませんでした。{ $error }
# What 「設定を探す」 finds 「サイドバー」 by too, never shown.
settings-item-look-words = サイドバーの項目の表示 名前も出す アイコンだけ タイル

settings-items = サイドバーの項目
settings-items-description = ドラッグか ↑↓ で並べ替えます。プラグインが足した項目は、スイッチを切るとサイドバーから隠れ、「設定」の上の「その他のツール」から開けます。どの端末でも同じです。
settings-items-reset = はじめの並びに戻す
settings-items-drag = ドラッグして並べ替え
# { $item }: the item's name.
settings-items-show = { $item }をサイドバーに出す
# Under an item's name: whose it is, Gasho's or a plugin's, and whether it is hidden.
settings-items-of-gasho = Gasho の項目
settings-items-of-plugin = { $plugin } プラグイン
settings-items-of-plugin-hidden = { $plugin } プラグイン・「その他のツール」に入っています
# The rows that stay last, 「その他のツール」 with the hidden items in it and 「設定」, and what is under their names.
settings-items-more = その他のツール
settings-items-more-holds = 隠した { $count } 個が入っています。いつも「設定」の上に置きます
settings-items-more-empty = 隠した項目が無いときは出ません
settings-items-last = いつも最後に置きます

settings-headings = worktree の見出し
# 「手で決めた状態」 is one of the ways to group the worktrees, in the menu of their list in the sidebar, and 「その他」
# the last heading, of the worktrees put under none.
settings-headings-description = サイドバーの worktree の分け方「手で決めた状態」の見出しです。サイドバーの worktree の一覧の ▤ のメニューで、分け方を「手で決めた状態」にすると、この順に見出しが並びます。worktree の行を見出しへドラッグすると、その見出しに入ります。どの見出しにも入れていない worktree と、消した見出しにあった worktree は、最後の「その他」に並びます。見出しと、worktree を入れた見出しは、どの端末でも同じです。
settings-headings-count = { $count } 個
settings-headings-none = 見出しはありません。どの worktree も「その他」に並びます。
settings-headings-add = 見出しを足す
settings-headings-delete = 消す
settings-headings-too-long = 見出しの名前は { $max } 文字までです。
# Tooltips of the arrows that move a heading, or an item of the sidebar.
settings-move-up = 上へ
settings-move-down = 下へ

## プラグイン

settings-plugins = プラグイン
# What 「設定を探す」 finds 「プラグイン」 by, besides the plugins' names and their settings', never shown.
settings-plugins-words = プラグインの設定
# Of 「オーケストレーション」.
settings-orchestration-words = 司令塔 役割を受け持つモデル 候補 Effort 役割を足す 利用枠が少ないとき 上限 モデルの特徴 初期設定に戻す

## バージョン

settings-versions = バージョン
# What 「設定を探す」 finds 「バージョン」 by, never shown.
settings-versions-words = バージョン gasho-hub gasho-daemon gasho-gpui プラグインの API コピー 更新
settings-versions-hub = Gasho サーバー（gasho-hub）
settings-versions-build = 画面のビルド
settings-versions-plugin-api = プラグインの API
# { $name }: a working server.
settings-versions-daemon = gasho-daemon（{ $name }）
# Beside a working server's version.
settings-versions-plugin-api-of = プラグインの API { $version }
# A line of what is copied: { $version } is such as gasho-hub: 1.82.0, and { $details } what is said beside it.
settings-versions-line = { $version }（{ $details }）
settings-versions-copy = バージョンをコピー
settings-versions-copied = コピーしました
# Beside a version: a newer one, which can be updated to from Gasho, or not.
settings-versions-update = { $version } に更新できます
settings-versions-newer = { $version } が公開されています
# Their tooltip.
settings-versions-open-updates = 端末の画面の、更新の欄を開きます

## ログ (src/ui/settings/logs.rs)

settings-logs = ログ
# What 「設定を探す」 finds 「ログ」 by, never shown.
settings-logs-words = 実行ログ 記録 エラー 警告 書き出し
# The names of the fields, read aloud: whose log it is, and what is picked out of it.
settings-logs-source = ログを読む相手
settings-logs-level = レベル
settings-logs-level-all = すべてのレベル
# The lines of this level and of those graver.
settings-logs-level-info = 情報以上
settings-logs-level-warn = 警告以上
settings-logs-level-error = エラーだけ
settings-logs-since = はじめの日
settings-logs-since-all = 最初から
# { $day } is a date, 今日 or 昨日.
settings-logs-since-day = { $day }から
settings-logs-until = 終わりの日
settings-logs-until-all = 最新まで
settings-logs-until-day = { $day }まで
settings-logs-search = 語で絞り込む
settings-logs-refresh = 新しくする
settings-logs-export = 書き出す
# In place of the lines, or under them: why no more are read.
settings-logs-offline = つながっていないため、ログを読めません。
# { $programs } is such as gasho-daemon、中継サーバー.
settings-logs-outdated = 次を更新すると読めます：{ $programs }
settings-logs-off = ログを残さない設定になっています。
settings-logs-unreadable = ログを読めませんでした。
settings-logs-no-answer = 答えが返ってきませんでした。
settings-logs-none = 当てはまる行はありません。
settings-logs-empty = ログはまだありません。
# Under the last line.
settings-logs-end = これより古いログはありません。
# Where many older lines were looked through and none was found, over the button that goes on.
settings-logs-searched = ここまでには、当てはまる行がありません。
settings-logs-search-on = 続きを探す
# Lines of the files that are not of a log.
settings-logs-skipped = 読めなかった行：{ $count }
# { $file } is a path, and { $error } what the system says.
settings-logs-saved = 保存しました: { $file }
settings-logs-not-saved = 保存できませんでした: { $error }

## モニタ (src/ui/settings/monitor.rs)

settings-monitor = モニタ
# What 「設定を探す」 finds 「モニタ」 by, never shown.
settings-monitor-words = ハードウェア モニター CPU GPU メモリ ディスク ネットワーク 負荷 使用率
# Under 「モニタ」: one of these says how the values are, where they come, and why they do not.
settings-monitor-every = 2 秒ごとに更新
settings-monitor-outdated = gasho-daemon と Gasho サーバーを更新すると見られます。
# In its place where the app is connected to gasho-daemon itself, with no Gasho server.
settings-monitor-outdated-direct = gasho-daemon を更新すると見られます。
settings-monitor-behind = ウィンドウが後ろにあるあいだは、更新を止めています。
settings-monitor-stopped = 更新が止まっています。
# Under the share of the CPU in use, side by side: its cores, and its load over the last minute, such as 2.31.
settings-monitor-cores = { $count } コア
settings-monitor-load = 負荷 { $load }
settings-monitor-disk = ディスク
settings-monitor-network = ネットワーク
# What the disks and the network do now. { $speed } is settings-monitor-speed.
settings-monitor-read = 読み込み { $speed }
settings-monitor-written = 書き込み { $speed }
settings-monitor-received = 受信 { $speed }
settings-monitor-sent = 送信 { $speed }
# So much a second, such as 1.5 MB/s. { $amount } is such as 1.5 MB.
settings-monitor-speed = { $amount }/秒
# Beside 「ディスク」 and 「ネットワーク」: the speed at the top of their graph.
settings-monitor-highest = 最大 { $speed }
# What a screen reader is told of a graph after its title, such as 「CPU」. { $values } is settings-monitor-range, or that
# after 「読み込み」 and 「書き込み」, both.
settings-monitor-graph = 過去 5 分間の推移：{ $values }
# From the lowest to the highest in a graph: of a share, such as 3%, or of a speed.
settings-monitor-range = { $low } から { $high }
# In the place of the GPUs.
settings-monitor-gpus-unreadable = GPU の値を読めません
settings-monitor-no-gpu = GPU はありません
# Under the name of a GPU, in place of the share of it in use.
settings-monitor-gpu-driver = nvidia-smi を使えないため、使用率を読めません
settings-monitor-gpu-permission = 権限が無いため、使用率を読めません
settings-monitor-gpu-unsupported = この GPU の使用率は読めません
# In the place of what gasho-daemon could not read just now, under the title of 「CPU」, 「メモリ」, a GPU or 「ネットワーク」.
settings-monitor-unreadable = 読めません
# The same under 「ディスク」: how much of each disk is in use, and how fast they are read and written.
settings-monitor-disk-space-unreadable = 使用量を読めません
settings-monitor-disk-speed-unreadable = 読み書きの速さを読めません

## Errors

settings-file-missing = 設定ファイルが見つかりません。
# A change of the headings. { $error } is one of the two below, or why the Gasho server refused.
settings-not-saved = 保存できませんでした：{ $error }
settings-refused = Gasho サーバーが断りました。
settings-no-answer = 答えが来ませんでした。
