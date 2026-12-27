# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = プラグイン
plugins-search = 名前・できることで探す
plugins-tab-installed = 入れているもの
plugins-tab-find = 探す
plugins-tab-updates = 更新
plugins-none-match = 当てはまるプラグインはありません。
plugins-none-to-update = 更新できるプラグインはありません。
plugins-none-installed = まだプラグインは入っていません。
# GashoPlugins is the repository whose plugins the catalog lists.
plugins-no-catalog = GashoPlugins の一覧はありません。
plugins-catalog-loading = 一覧を読んでいます…
plugins-catalog-empty = GashoPlugins にプラグインはありません。
plugins-catalog-not-loaded = 一覧をまだ読めていません。
# Under the title, with no catalog.
plugins-on-server = Gasho サーバーに入っているプラグインです。
# { $why }: what the Gasho server says.
plugins-catalog-failed = 一覧を読めませんでした：{ $why }

## Updating them all

plugins-update-all = すべて更新（{ $count }）
# { $name }: the plugin being updated, the { $index }th of { $total }.
plugins-updating-all = 更新しています（{ $index }/{ $total }）：{ $name }
plugins-update-all-ask = { $count } 個のプラグインを更新しますか？
plugins-update-all-how = 1つずつ順に、GashoPlugins の新しいバージョンを取ってきて入れ替えます。入れ替えると、開いている画面と gasho-daemon で、すぐに新しいバージョンが動きます。
plugins-update-all-failed-one = うまくいかなかったプラグインはそのままにして、残りを続けます。
plugins-update-all-leaving = この画面を離れると、そのとき更新しているプラグインのあとは更新しません。
plugins-confirm-update = 更新する

## A card and its button

# { $count }: how many kinds of things it asks Gasho to do, beside a lock.
plugins-actions = 操作 { $count }
plugins-asks = Gasho に頼む操作
plugins-runs = 動かすコマンド
plugins-install = 入れる
plugins-installing = 入れています
# Said for 2 seconds once it is done, as plugins-updated is.
plugins-installed = 入れました
# It is installed: the button opens its detail.
plugins-is-installed = 入れている
plugins-update = 更新
plugins-updating = 更新しています
plugins-updated = 更新しました

## What a plugin may do, one to a line

plugins-may-input = セッションに発言を送る
plugins-may-launch = セッションを起動する
plugins-may-remove-session = セッションを削除する
plugins-may-remove-worktree = worktree を削除する
plugins-may-notification = セッションの通知を受け取る
plugins-may-terminal = ターミナルを開く
plugins-may-process = コマンドを動かす
plugins-may-github-read = GitHub を読む
plugins-may-github-write = GitHub に書き込む
plugins-may-files-read = リポジトリのファイルを読む
plugins-may-session-read = セッションの会話を読む
plugins-may-session-ask = セッションの写しに質問する
# { $name }: plugins-may-process. { $commands }: the commands it may run, with common-dot between them.
plugins-may-process-only = { $name }（{ $commands }）
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = 権限：{ $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = working server で動かせていません。
plugins-old-daemon = gasho-daemon が古い working server があります。
# Before one, or all of them, are updated. { $servers }: working servers. { $plugins }: the plugins’ names.
plugins-old-daemons = { $servers } の gasho-daemon は古いので、このバージョンは、そこでは動きません。先に gasho-daemon を更新してください。
plugins-old-daemons-of-all = { $servers } の gasho-daemon は古いので、次のプラグインの新しいバージョンは、そこでは動きません：{ $plugins }。先に gasho-daemon を更新してください。
plugins-not-in-catalog = GashoPlugins の一覧にありません。
plugins-absorbed = Gasho の本体に取り込みました。外してください。
plugins-two-themes = テーマが2つ以上有効です。当てているのは { $theme } です。使わないテーマを無効にしてください。
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = { $version } は API { $api } が要ります。
plugins-needs-api = この Gasho では使えません（プラグインの API { $api } が要ります）。
plugins-disabled = 無効にしています。
plugins-in-development = 開発中（リンクで入れたもの）
plugins-web-part = 画面に足す部分は、Gasho のデスクトップ版では動きません（ブラウザーの Gasho で使えます）。
plugins-component-views = 画面に足す部分は、この Gasho では動きません（Gasho Canary で使えます）。

## Its detail

plugins-asks-nothing = セッションや worktree を操作しません
plugins-where = 動く場所
plugins-where-everywhere = 画面と、すべての working server
plugins-where-app = 画面の中だけ
plugins-where-hub = 画面と、Gasho サーバー
plugins-where-hub-and-everywhere = 画面と、Gasho サーバーと、すべての working server
plugins-where-unknown = 画面のほかでも動くことがあります
plugins-open-settings = このプラグインの設定を開く
plugins-enabled-at-once = 入れると、すぐに有効になります。
plugins-detail-installing = 入れています…
plugins-detail-updating = 更新しています…
plugins-detail-changing = 変えています…
plugins-update-to = v{ $version } に更新
plugins-enable = 有効にする
plugins-disable = 無効にする
plugins-remove = 外す
# Of one linked from a folder being developed: the folder stays.
plugins-remove-link = 外す（リンクを消す）
plugins-disabled-everywhere = 無効にしているので、どの working server でも動かしていません。
plugins-no-working-servers = working server はまだ登録されていません。

## How its part on a working server stands

plugins-state-running = 動いている
plugins-state-stopped = 起動中
plugins-state-off = 動かさない
plugins-state-old = gasho-daemon が古い
plugins-state-failed = 失敗

## Before it is installed

plugins-install-ask = { $name } を入れますか？
# { $version }: such as v1.2.0.
plugins-version-description = { $version }　{ $description }
plugins-install-note = 入れると、すぐに有効になります。プラグインは、Gasho の画面と同じ権限で動きます。
plugins-install-servers = working server で動く部分は、すべての working server で動かします（あとから登録したものでも）。

## Removing it, with 元に戻す

plugins-removed = { $name } を外しました
# 元に戻す was pressed: it was kept.
plugins-restored = { $name } を元に戻しました

## Its settings

plugins-setting-shared = すべての端末で共通の設定
plugins-not-a-number = 数を入れてください。

## Errors

plugins-not-installed-now = 入れられませんでした。
plugins-not-updated = 更新できませんでした。
plugins-not-updated-to = { $version } に更新できませんでした。
plugins-not-removed = 外せませんでした。
# { $failed }: one of the texts above, or common-not-changed. { $why }: why, as a sentence.
plugins-failed-why = { $failed }{ $why }
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = プラグインがインストールされていません。
plugins-is-disabled = プラグインが無効です。
plugins-api-unsupported = このバージョンのプラグイン API に対応していません。

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

# app: what the plugin's manifest calls that part.
plugins-part-none = このプラグインには、アプリで動く component（app）がありません。
# { $api }, { $wanted }: such as 2.1.
plugins-part-newer-api = この Gasho はプラグインの API { $api } までの app の部分を動かせます（このプラグインは { $wanted }）。
plugins-part-disabled = { $name } は無効になっています。
plugins-part-unavailable = この機械では app の部分を動かせません。
plugins-part-not-here = この画面では、プラグインの app の部分を動かせません。
plugins-part-no-wasmtime = wasmtime を用意できませんでした：{ $error }
plugins-part-no-thread = プラグインのスレッドを作れません：{ $error }
plugins-part-no-runtime = プラグインを動かす仕組みを作れません：{ $error }
plugins-part-stopped = プラグインが止まりました。
# The app itself failed at running it.
plugins-part-panicked = プラグインを動かす所で問題が起きたので止めました。
plugins-part-failed = 処理に失敗しました。詳しくは、Gasho のログを見てください。
plugins-component-wrong-shape = component の形が違います：{ $error }
plugins-component-too-large = component が大きすぎます（{ $size } バイト）。
plugins-component-unread = component を読めませんでした：{ $error }
# What the part asked the Gasho server.
plugins-call-no-answer = Gasho サーバーから答えがありませんでした。
plugins-call-not-sent = Gasho サーバーに送れませんでした。
plugins-call-bad-json = 値が JSON ではありません。
# In the operations log. { $name }: the plugin. { $method }: what its part called, by its name in the code.
plugins-log-call = { $name }：{ $method }
# The view is not one the part has open.
plugins-view-missing = この view はありません。開き直してください。
# In place of the part of a view that a newer Gasho draws, such as a button.
plugins-view-unknown-part = この部品は、この版の Gasho では出せません
plugins-view-bad-tree = 画面の木の形が正しくありません。
plugins-view-no-part = この画面を出せる部分が、いま動いていません。
plugins-view-starting = 起動しています…
plugins-view-old-daemon = この working server の gasho-daemon は古いので、このプラグインを動かせません。gasho-daemon を更新してください。
plugins-view-part-failed = プラグインを動かせませんでした。
plugins-view-server-missing = この画面の working server が見つかりません。
plugins-view-server-offline = { $server } につながっていないので、この画面を出せません。
# { $why }: one of the two after it, plugins-state-off and the others like it, or what failed.
plugins-view-unusable = { $server } で { $plugin } を使えないので、この画面を出せません（{ $why }）。
plugins-view-why-old = 画面を出せない版が動いています
plugins-view-why-not-there = 入っていません
plugins-view-too-many = 開いているプラグインの画面が多すぎます。ほかの画面を閉じてください。
plugins-view-timed-out = 時間がかかりすぎたので止めました。
# What was done in a view, and is not told to its part. { $why }: one of the texts here, as a sentence.
plugins-view-offline = working server がオフラインです。つながると、続きから使えます。
plugins-view-still-loading = 画面を読み込んでいます。少し待って、もう一度押してください。
plugins-view-not-sent-why = 送れませんでした。{ $why }
plugins-view-hub-lost-unsent = Gasho サーバーとの接続が切れたので、送れませんでした。
plugins-view-server-lost = working server との接続が切れたので、結果が分かりません。
plugins-view-server-lost-unsent = working server との接続が切れたので、送れませんでした。
plugins-view-part-lost = プラグインが止まったので、結果が分かりません。
plugins-view-part-lost-unsent = プラグインが止まったので、送れませんでした。
plugins-view-no-terminal = このセッションのターミナルは開いていません。
# Under a field of numbers.
plugins-number-between = { $min } から { $max } までの数にしてください。
plugins-number-at-least = { $min } 以上の数にしてください。
plugins-number-at-most = { $max } 以下の数にしてください。
# The parts of a view.
plugins-view-board-keys = 矢印キーで動かし、Enter で置きます。Esc で戻します。
plugins-view-menu = メニュー
plugins-view-details = くわしく
plugins-view-pick = 選ぶ
plugins-view-choose = 選んでください
plugins-view-option = { $option }（{ $hint }）
plugins-view-remove = { $name } を外す
plugins-view-lines-before = 前の { $count } 行を表示
plugins-view-lines-after = 残り { $count } 行を表示
plugins-view-bad-image = 読めない形です
# The list to pick from, under a button of a view.
plugins-view-filter = 絞り込む
plugins-view-create = 「{ $name }」を作る
plugins-view-picker-loading = 読んでいます…
plugins-view-picker-none = 見つかりません。
plugins-view-picker-more = ほかにもあります。名前の続きを入力してください。
plugins-view-picker-apply = 反映する
# The sessions, worktrees and conversations in a view.
plugins-view-unknown-server = working server { $server } のことが分かりません。
plugins-view-no-session = このセッション（{ $id }）は見つかりません。終了したか、working server の gasho-daemon が接続していません。
plugins-view-no-worktree = このワークツリー（{ $path }）は見つかりません。
plugins-view-one-talk = 1 つの画面に出せる会話は 1 つだけです。
plugins-view-not-managed = このセッションは Gasho から起動したものではないので、表示しません。
plugins-view-may-not-send = { $plugin } には、セッションに発言を送る権限がありません（gasho-plugin.json の permissions）。
plugins-view-talk-unread = 会話を読めませんでした: { $why }
plugins-view-talk-waits = 確認を待っています。セッションの画面で答えてください。
plugins-view-talk-works = 作業中…
# In place of what was to be opened: the plugin has none such.
plugins-no-page = このページはありません。
plugins-no-panel = このパネルはありません。
plugins-no-settings = 設定の画面はありません。
plugins-no-tile = このタイルはありません。
plugins-no-view = この画面はありません。
plugins-not-on-server = このプラグインは、Gasho サーバーに入っていません。
# At the top or the bottom of the screen. { $why }: what the plugin or the Gasho server says.
plugins-says = { $plugin }：{ $why }
plugins-list-not-moved = 「{ $session }」を移せませんでした（{ $why }）。
