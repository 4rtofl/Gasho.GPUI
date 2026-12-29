# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

devices-hub-name = Gasho サーバー
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
devices-names-daemons = working server { $count } 台
devices-names-senju = Senju { $count } 台
# Between the names of that list.
devices-names-separator = ・
devices-summary-out = { $version } が出ています
# { $names }: the list above, which ends in Latin letters…
devices-summary-can = { $names } を更新できます
# …or does not.
devices-summary-can-close = { $names }を更新できます

## The dialog that asks before the updates start

devices-ask-all-to = { $count } つを { $version } に更新しますか？
# Where they do not all go to one version.
devices-ask-all = { $count } つを更新しますか？
devices-ask-together = 同時に更新します。終わるまで（1〜2 分）、Gasho は操作できません。セッションは動き続けます。
devices-ask-back = うまく起動しなかったものは、自動で前のバージョンに戻します。
# Only when this app is one of them.
devices-ask-app-last = 最後に、このアプリを開き直します。書きかけの文があるときは、その前に聞きます。
# The last line of the dialog of one card's update.
devices-ask-lock = 終わるまで、Gasho は操作できません。
devices-ask-senju = 「{ $name }」の gasho-senju を { $version } に更新しますか？
devices-ask-senju-does = { $version } を取り込み、切り替えて、gasho-senju を動かし直します。うまくいかなかったときは、何も変えません。
devices-ask-senju-meanwhile = 動かし直すあいだ（数秒）、セッションはこの Senju を操作できません。
# Under a working server in the list, where something waits on it.
devices-ask-inputs = 送るのを待っている入力が { $count } 件あります。送り終えてから切り替えます。5分たっても残っているときは、この working server の更新をやめます。
devices-ask-requests = 権限の確認を待っているものが { $count } 件あります。動かし直したあとは Gasho から答えられなくなるので、ターミナルか公式アプリで答えてください。
# The tooltip of the versions in the list, which open the changes.
devices-ask-changes = 変更を GitHub で見る
devices-ask-run = 更新する

## The panel over the whole window while the updates run

devices-lock-title = { $count } つを更新しています
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
devices-lock-title-one = { $name } を更新しています
# …or does not.
devices-lock-title-one-close = { $name }を更新しています
devices-lock-sub = 終わるまで、Gasho は操作できません。セッションは動き続けます。
devices-lock-leaving = { $version } で開き直します…
devices-lock-failed = { $version } にできなかったものがあります
devices-lock-failed-sub = { $count } つは前のバージョンのままです
devices-lock-ready = { $version } の準備ができました
devices-lock-ready-sub = 開き直すと、書きかけの文は消えます。
devices-lock-ready-sub-files = 開き直すと、書きかけの文と、保存していないファイルの変更は消えます。
devices-lock-done = { $version } に更新しました
devices-lock-later = あとで
devices-lock-reopen = 開き直す
devices-lock-close = 閉じる

## A line of the panel: the step one update is at

devices-step-starting = 更新を始めています
devices-step-install = 新しいバージョンを取り込んでいます
devices-step-check = 起動できるか確かめています
devices-step-check-hub = 起動できるか、データベースを開けるかを確かめています
devices-step-wait = 送るのを待っている入力を、送り終えるまで待っています
devices-step-drain = 処理中の命令が終わるのを待っています
devices-step-restart = 切り替えて、動かし直しています
devices-step-restart-hub = 切り替えて、起動し直しています
devices-step-trial = 新しいバージョンを確かめています
# A step this version of the app does not know.
devices-step-other = 処理中です
devices-step-download = { $version } をダウンロードしています（{ $percent }%）
devices-step-checking = { $version } を確かめています…
# This app, downloaded and checked, while the others are still updated.
devices-step-waiting = ほかの更新が終わるのを待っています
devices-step-ready = { $version } の準備ができました
devices-step-leaving = { $version } で開き直します…
devices-step-done = 更新しました

## Why one was not updated

# { $error }: what the program said went wrong.
devices-failed = { $version } への更新に失敗しました（{ $error }）。何も変えていません。
devices-failed-plain = { $version } への更新に失敗しました。何も変えていません。
devices-rolled-back = { $from } が起動しなかったので、{ $to } に自動で戻しました。
devices-timed-out = { $version } への更新が10分たっても終わらないので、待つのをやめました。
# { $error }: why, a sentence of its own, or nothing.
devices-not-started = { $version } への更新を始められませんでした。{ $error }
devices-not-answered = 応答がありませんでした。
devices-gone = 登録が取り消されたので、更新できませんでした。

## A Senju's card

# In its 「…」.
devices-senju-update = { $version } に更新
devices-senju-cannot = Gasho からは更新できません。
