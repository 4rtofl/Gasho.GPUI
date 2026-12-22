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
# { $permissions }: the texts above, with common-comma between them.
plugins-permissions = 権限：{ $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = working server で動かせていません。
plugins-old-daemon = gasho-daemon が古い working server があります。
plugins-not-in-catalog = GashoPlugins の一覧にありません。
plugins-absorbed = Gasho の本体に取り込みました。外してください。
plugins-two-themes = テーマが2つ以上有効です。当てているのは { $theme } です。使わないテーマを無効にしてください。
# { $version }: the newer version. { $api }: the plugin API it is written for, such as 1.31.
plugins-version-needs-api = { $version } は API { $api } が要ります。
plugins-needs-api = この Gasho では使えません（プラグインの API { $api } が要ります）。
plugins-disabled = 無効にしています。
plugins-in-development = 開発中（リンクで入れたもの）
plugins-web-part = 画面に足す部分は、Gasho のデスクトップ版では動きません（ブラウザーの Gasho で使えます）。

## Its detail

plugins-asks-nothing = セッションや worktree を操作しません
plugins-where = 動く場所
plugins-where-everywhere = 画面と、すべての working server
plugins-where-app = 画面の中だけ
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
plugins-waiting = ほかの変更が終わるのを待っています。
# Why a screen that needs a plugin, such as Just Chat or the terminal, cannot be used.
plugins-is-missing = プラグインがインストールされていません。
plugins-is-disabled = プラグインが無効です。
plugins-api-unsupported = このバージョンのプラグイン API に対応していません。
# What was asked of a plugin may have been done or not.
plugins-result-unknown = Gasho サーバーとの接続が切れたので、結果が分かりません。
