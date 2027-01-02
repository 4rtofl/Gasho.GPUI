# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = Gasho App を更新できます
# { $count }: the machines, without this app.
machines-can-update-both = Gasho App とマシン { $count } 台を更新できます
machines-can-update = マシン { $count } 台を更新できます
machines-update-all = すべて更新
machines-checking = 調べています
machines-all-latest = すべて最新
machines-updating = 更新しています
machines-restarting = 起動し直しています
# The state of a machine being added.
machines-coming = Daemon をインストール中

## The page of a machine

# Under the name of a machine that is not connected.
machines-not-reached = 電源とネットワークに問題がなければ、Daemon を起動し直してください。
machines-restart = Daemon を起動し直す
machines-software = ソフトウェア
# The heading over whether the sessions may use the screen of the machine (Senju).
machines-screen = 画面の操作
machines-connection = 接続とバージョン
machines-edit = 編集
# { $name }: a machine’s or a device’s.
machines-unregister-title = 「{ $name }」の登録を取り消しますか？

## The devices that are no machine

# The heading over the devices that are registered and are no machine.
machines-devices = ほかの端末
machines-device-add = 端末を追加する
machines-devices-none = 登録した端末はありません。
machines-device-add-title = 端末を追加
machines-device-add-note = 新しい端末で Gasho を開き、中継サーバーのアドレスとこのコードを入力します。
# The label over the address of the Gasho server.
machines-device-address = アドレス
machines-device-code = 登録コード

## Updating (src/ui/trial/update_together.rs)

machines-update-to = { $version } に更新しますか？
machines-update-one = { $name } を { $version } に更新しますか？
# For a name that does not end in a Latin letter or a digit.
machines-update-one-close = { $name }を { $version } に更新しますか？
machines-update-lock = 終わるまで（1〜2 分）、Gasho は操作できません。
machines-update-goes-on = セッションは動き続けます。
machines-update-app-last = 最後に、Gasho App を開き直します。

## The category of the settings (src/ui/settings/nav.rs)

# What the category is found by in the search of the settings, besides its name.
machines-words = マシン 更新 Gasho App Daemon Senju エージェント ログイン 登録コード

## What the shared texts of devices.ftl say, in the words of this screen (devices_text of crates/core/src/trial/canary.rs)

machines-shown-once-connected = 中継サーバーにつながると出します。
machines-none = マシンはまだありません
# The machines, in a list of what can be updated.
machines-count = マシン { $count } 台
machines-lost-relay = 中継サーバーにつながりません
machines-offline = 中継サーバーにつながっていません
machines-db-failing = 中継サーバーがデータベースに書き込めていません
machines-does-not-check = この中継サーバーは、最新のバージョンを調べていません
# Of a machine.
machines-lost-note = 動かし直してから2分以上たっても、つながりません。マシンのログを見てください。
machines-lost-relay-note = 起動し直してから2分以上たっても、つながりません。中継サーバーのマシンでログを見てください。
machines-db-failed = データベース（hub.db）に書き込めていません（{ $elapsed }前から。最後の失敗は{ $ago }）。画面の更新と操作は続きますが、そのあいだのイベント・通知・操作の記録は残りません。中継サーバーのマシンのディスクの空きと、hub.db に書き込めるかを確かめてください。
machines-agy-needs-relay = 中継サーバーを { $version } 以降に更新すると使えます
machines-update-relay-title = 中継サーバーを { $version } に更新しますか？
machines-revert-relay-title = 中継サーバーを { $version } に戻しますか？
# In the dialog of going back to an earlier version of a machine’s Daemon.
machines-restart-note = セッションは止まりません。動かし直すあいだ（10秒ほど）は、このマシンの様子が届きません。

# 合掌モード（返答の絵文字を 🙏 だけにする）が有効なあいだ、「Gasho App」のカードに出す。「オフにする」はその横のボタン
machines-gassho-on = 合掌モード ON
machines-gassho-turn-off = オフにする
machines-gassho-switched-on = 合掌モードをオンにしました。返答の絵文字は 🙏 だけになります。
machines-gassho-switched-off = 合掌モードをオフにしました。
machines-gassho-not-saved = 合掌モードの設定を保存できませんでした。{ $error }
