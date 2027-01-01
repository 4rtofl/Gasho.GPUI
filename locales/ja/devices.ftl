# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = 端末
# The headings over the cards of the working servers and over the list of the browsers.
devices-machines = working server
devices-browsers = ブラウザ
# The ＋ buttons beside those two headings, under the pointer.
devices-add-machine = working server を登録
devices-add-browser = ブラウザを登録
devices-shown-once-connected = Gasho サーバーにつながると出します。
# In the band over the page, and its button.
devices-gone = 端末が見つかりません。ほかの画面で登録を取り消したかもしれません。
# Beside the version on the card of the app itself.
devices-this-app = このアプリ
devices-reload = 一覧を読み込み直す
devices-no-machines = working server はまだありません
devices-no-senju = Senju はまだありません

## The sentence at the top, and what it offers

devices-see-changes = 変更を見る
devices-update-all = すべて更新（{ $count }）
# { $index }: the place among { $total } of the one updated now.
devices-updating-all = 更新しています（{ $index }/{ $total }）
# { $name }: the Gasho server or a working server, and { $step }: one of the steps of an update below.
devices-updating-step = { $name }：{ $step }
devices-updating-to = { $version } に更新しています
# { $name }: a working server's.
devices-lost-machine = { $name }につながりません
# For a name that ends in a Latin letter or a digit.
devices-lost-machine-latin = { $name } につながりません
devices-lost-machine-since = 動かし直してから2分以上たちました
devices-lost-hub = Gasho サーバーにつながりません
devices-lost-hub-since = 起動し直してから2分以上たちました
devices-offline = Gasho サーバーにつながっていません
devices-offline-note = つながり直すと、今の状態を出します
devices-some-not-updated = 更新できなかったものがあります
devices-some-not-updated-to = { $version } にできなかったものがあります
devices-still-previous = { $count } つは前のバージョンのままです
devices-not-logged-in = { $agent } にログインしていません
devices-not-logged-in-note = { $machine } で { $agent } を使えません
devices-db-failing = Gasho サーバーがデータベースに書き込めていません
devices-db-failing-note = そのあいだのイベント・通知・操作の記録は残りません
devices-checking = 最新のバージョンを調べています
devices-update-out = { $version } が出ています
# { $names }: "Gasho server · 2 working servers", or one of the two.
devices-can-update = { $names }を更新できます
# { $app }: the app itself, by its name in Latin letters.
devices-can-update-app = { $app } を更新できます
devices-update-by-command = { $names }は、そのマシンでコマンドを実行して更新します
devices-machine-count = working server { $count } 台
devices-updated-to = { $version } に更新しました
devices-does-not-check = この Gasho サーバーは、最新のバージョンを調べていません
devices-check-failed = 最新のバージョンを調べられませんでした
devices-latest-unknown = 最新のバージョンは、まだわかりません
devices-all-latest = すべて最新です
# { $ago }: how long ago, such as 5 minutes ago.
devices-checked = { $ago }に調べました
# The button that checks, under the pointer.
devices-check-now = 今すぐ調べる

## The steps of an update

devices-step-install = 新しいバージョンを取り込んでいます
devices-step-check = 起動できるか確かめています
devices-step-wait = 送るのを待っている入力を、送り終えるまで待っています
devices-step-restart = 切り替えて、動かし直しています
devices-step-trial = 新しいバージョンを確かめています
devices-step-unknown = 処理中です
devices-hub-step-check = 起動できるか、データベースを開けるかを確かめています
devices-hub-step-drain = 処理中の命令が終わるのを待っています
devices-hub-step-restart = 切り替えて、起動し直しています
devices-hub-step-trial = 新しいバージョンを確かめています（1分ほど。起動できなければ、自動で前のバージョンに戻ります）
devices-trial = 新しいバージョンを確かめています（起動できなければ、自動で前のバージョンに戻ります）
# { $length }: devices-minutes or devices-seconds.
devices-trial-for = 新しいバージョンを確かめています（{ $length }ほど。起動できなければ、自動で前のバージョンに戻ります）
devices-minutes = { $count }分
devices-seconds = { $count }秒

## The cards

devices-hub-version-unknown = gasho-hub・バージョンは不明
# After "Connected · ".
devices-version-unknown = バージョンは不明
devices-not-connected-yet = まだつながっていません
devices-this-device = この端末
# When a browser was last connected, under the pointer.
devices-last-seen = 最後の接続
# 「すべて更新」 updates it after the one it updates now.
devices-queued = 待っています

## What a card says when something is to be done about it

devices-lost-machine-note = 動かし直してから2分以上たっても、つながりません。working server のログを見てください。
devices-lost-machine-log = Ubuntu：journalctl --user -u gasho-daemon、Mac：~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = 起動し直してから2分以上たっても、つながりません。Gasho サーバーのマシンでログを見てください。
devices-lost-hub-log = Ubuntu：journalctl --user -u gasho-hub、Mac：~/Library/Logs/gasho-hub.log
# Over the command that installs gasho-daemon.
devices-machine-install = このバージョンは Gasho から更新できません。一度このコマンドで更新すると、次から Gasho で更新できます。
devices-machine-install-to = このバージョンは Gasho から { $version } に更新できません。一度このコマンドで更新すると、次から Gasho で更新できます。
# Over the command that installs gasho-hub.
devices-hub-install = このバージョンは Gasho から更新できません。一度このコマンドを実行すると、次から Gasho で更新できます。
devices-cannot-update = Gasho からは更新できません。
devices-update-failed = { $version } への更新に失敗しました（{ $ago }）。何も変えていません。
devices-rolled-back = { $from } が起動しなかったので、{ $to } に自動で戻しました（{ $ago }）。
# { $elapsed }: how long, such as 1 hr 30 min.
devices-db-failed = データベース（hub.db）に書き込めていません（{ $elapsed }前から。最後の失敗は{ $ago }）。画面の更新と操作は続きますが、そのあいだのイベント・通知・操作の記録は残りません。Gasho サーバーのマシンのディスクの空きと、hub.db に書き込めるかを確かめてください。
devices-codex-old = Gasho で確かめた { $version } より古い版
devices-agy-missing = agy が見つかりません（PATH に置くか、GASHO_AGY_BIN で指します）
devices-agy-needs-hub = Gasho サーバーを { $version } 以降に更新すると使えます

## The menu of a card

devices-menu-update = { $version } に更新
devices-menu-revert = { $version } に戻す
devices-unregister = 登録を取り消す

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = 「{ $name }」の gasho-daemon を { $version } に更新しますか？
devices-revert-machine-title = 「{ $name }」の gasho-daemon を { $version } に戻しますか？
devices-update-hub-title = Gasho サーバーを { $version } に更新しますか？
devices-revert-hub-title = Gasho サーバーを { $version } に戻しますか？
devices-update-app-title = GPUI を { $version } に更新しますか？
devices-update-all-title = { $count } つを更新しますか？
# { $version }: the one all of them go to.
devices-update-all-title-to = { $count } つを { $version } に更新しますか？
devices-update-run = 更新する
devices-revert-run = 戻す
devices-update-starting = 始めています…
devices-changes-since = { $version } からの変更を GitHub で見る
devices-changes-tip = 変更を GitHub で見る
# { $version } is already on the machine.
devices-machine-switches = 入っている { $version } に切り替えて、gasho-daemon を動かし直します。
devices-machine-installs = { $version } を取り込み、起動できることを確かめてから切り替えて、gasho-daemon を動かし直します。うまくいかなかったときは、何も変えません。
devices-machine-restart = セッションは止まりません。動かし直すあいだ（10秒ほど）は、この working server の様子が届きません。
# { $length }: devices-minutes or devices-seconds.
devices-machine-goes-back = 新しいバージョンがうまく起動しなかったとき（{ $length }のうちに止まったとき）は、自動で前のバージョンに戻します。
devices-inputs-wait = 送るのを待っている入力が { $count } 件あります。送り終えてから切り替えます。5分たっても残っているときは、更新をやめます。
# As devices-inputs-wait, of one of the working servers 「すべて更新」 updates.
devices-inputs-wait-one = 送るのを待っている入力が { $count } 件あります。送り終えてから切り替えます。5分たっても残っているときは、この working server の更新をやめます。
devices-requests-wait = 権限の確認を待っているものが { $count } 件あります。動かし直したあとは Gasho から答えられなくなるので、ターミナルか公式アプリで答えてください。
devices-hub-restart = 起動し直すあいだ（数秒）、Gasho につながりません。セッションは動き続けます。
# Of the Gasho server's update, and of this app's.
devices-goes-back = うまく起動しなかったときは、自動で前のバージョンに戻します。
devices-app-installs = ダウンロードして確かめてから、アプリを開き直します。
devices-update-all-note = 上から順に更新します。セッションは止まりません。この画面を離れると、残りは更新しません。

## Why an update did not go

devices-already-starting = 更新を始めています
devices-start-unconfirmed = 更新の開始を確認できませんでした。
devices-start-failed = 更新を始められませんでした。
# Before ": " and the reason.
devices-start-failed-why = 更新を始められませんでした
# { $why }: a sentence, such as common-result-lost.
devices-not-started = { $version } への更新を始められませんでした。{ $why }
devices-gave-up = { $version } への更新が10分たっても終わらないので、待たずに次に進みました。

## The dialogs that rename a device and take its registration back

devices-unregistering = 取り消しています…
devices-unregister-this-title = この端末の登録を取り消しますか？
devices-unregister-this-note = いま使っているこの端末（「{ $name }」）です。取り消すと登録の画面に戻り、もう一度登録するまで使えません。
# { $device }: devices-named.
devices-unregister-title = { $device }の登録を取り消しますか？
devices-unregister-note = 取り消すと、もう一度登録するまで使えません。
# In a sentence. { $kind }: devices-kind-machine, devices-kind-browser or Senju.
devices-named = { $kind }「{ $name }」
devices-kind-machine = working server
devices-kind-browser = ブラウザ

## Registering a device (src/ui/devices/register.rs)

devices-register-title = 端末を登録
devices-tab-browser = ブラウザ
devices-tab-machine = working server
devices-code-new = コードを発行
devices-code-issuing = コードを発行しています…
devices-code-failed = コードを発行できませんでした。
# { $time }: such as 9:05.
devices-code-left = あと { $time }
devices-code-expired = 期限切れ
devices-code-again = 新しいコードを発行
devices-register-browser = 新しい端末で Gasho を開き、このコードを入力します。
devices-register-machine = そのマシンで、このコマンドを実行します。
# The button beside the code, under the pointer.
devices-register-copy = 登録コードをコピー

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = { $count } 件の会話の Claude Code を終了しました。タブの左の過去の会話から、Gasho で開き直せます。

## On gasho-daemon’s direct way, with no Gasho server (4rtofl/Gasho.Epic#2164)

devices-direct-state = gasho-daemon に直接接続
devices-direct-note = プラグインや Senju を使うとき、ほかの端末からも使うときは、Gasho サーバーに登録します。
devices-direct-register = Gasho サーバーに登録
