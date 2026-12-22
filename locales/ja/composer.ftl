# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = 既定（{ $model }）
composer-model-default-note = Claude Code の既定（おすすめ）のモデル
# { $ago }: how long ago, such as 3 hours ago.
composer-model-default-note-checked = Claude Code の既定（おすすめ）のモデル（{ $ago }に確認）
composer-model-opus-note = 複雑な作業にも、普段の作業にも
composer-model-fable-note = いちばん難しい課題に
composer-model-sonnet-note = 簡単な作業を効率よく
composer-model-haiku-note = 短い質問に、いちばん速く答える
composer-model-now = いまのモデル
composer-model-now-note = このセッションがいま使っているモデル
composer-model-api-note = API 接続のモデル（切り替えられません）

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = その他のモデル
# A badge on what the session uses now, and on a tool it has on.
composer-now = いま
composer-tool-on-now = いまオン
composer-switches-on-send = 送るときに切り替えます
# { $names }: the model and the effort level picked, or one of them.
composer-switches-on-send-to = 送るときに { $names } に切り替えます
composer-effort-low = 速さを優先する
composer-effort-medium = 標準
composer-effort-high = じっくり考える
composer-effort-xhigh = さらにじっくり考える
composer-effort-max = いちばんじっくり考える
composer-effort-and-ultracode = Effort と Ultracode
composer-tools-heading = ツール
composer-tools-both = Ultracode と Fast
composer-ultracode-note = どの作業も複数のエージェントで進める（このセッションだけ）
composer-fast-note = 出力を速くする（このセッションだけ。使用量のクレジットを使う）

## The message box

composer-placeholder = Agent への指示を入力…
composer-chat-placeholder = メッセージを入力…
# In place of the text field, in a session that Gasho did not start.
composer-read-only = Gasho からは入力できません
# A badge: what is written is a shell command.
composer-shell = シェル
# The send button, under the pointer.
composer-send = 送信
composer-send-run = 実行
composer-send-schedule = 予約
composer-send-stop = 停止（Esc）
composer-session-starting = セッションが始まるのを待っています…
composer-session-ended = このセッションは終了しました

## The line under the message box

# { $keys }: the keys that do it, drawn as keys.
composer-hint-send = { $keys } で送信
composer-hint-run = { $keys } でシェルのコマンドを実行
composer-hint-break = { $keys } で改行
composer-hint-not-started-here = Gasho から起動したセッションではないため、入力を送信できません
composer-not-sent = 送れませんでした。入力は欄に戻しました。
composer-too-long = 入力が長すぎます
composer-waiting-to-send = 送信待ち { $count } 件。作業が終わったら順に送ります。
composer-question-not-arrived = この質問は Gasho に届いていないため、端末か公式アプリで答えてください。（質問中の gasho-daemon の再起動や時間切れ、更新前に起動したセッションで起こります）
composer-waiting-elsewhere = 確認を待っています。端末か公式アプリで答えてください。
# After a note that a message may not have been sent: two buttons.
composer-unsent-put-back = 入力欄に戻す
composer-unsent-put-back-of = 入力欄に戻す（残り { $count } 件）
composer-unsent-dismiss = 閉じる

## Attachments (src/attachment.rs)

composer-attach = ファイルを添付
# The ＋ button, under the pointer.
composer-plus-tip = ファイルを添付など
composer-drop = ドロップして添付
composer-attach-not-to-shell = シェルのコマンドには添付できません
composer-attach-shell = シェルのコマンドには、ファイルを添付できません。
composer-attach-shell-remove = シェルのコマンドには、ファイルを添付できません。添付を外してください。
composer-attach-too-many = 添付できるファイルは { $count } 個までです
# { $size }: in MB, as below.
composer-attach-too-large = { $name } は { $size } MB を超えています
composer-attach-too-large-together = 添付できるのは、合わせて { $size } MB までです
composer-attach-too-large-to-send = 添付できるのは、合わせて { $size } MB までです。
composer-attach-unreadable = { $name } を読めませんでした: { $error }
composer-attach-folder = { $name } はフォルダーのため添付できません
composer-attach-not-a-file = { $name } は通常のファイルではないため添付できません
# { $first }: one of the texts above. { $count }: how many more of them there are.
composer-attach-problems = { $first }（ほかに { $count } 件）

## What was sent and waits, at the top of the message box

composer-waiting-heading = 送った指示 { $count } 件
composer-waiting-cancel = 取り消す
composer-waiting-sending = 送っています…
composer-waiting-until-done = 作業が終わったら送ります
# { $turn }: the number of the turn it will begin.
composer-waiting-until-done-turn = 作業が終わったら送ります · { $turn } 件目になります
composer-waiting-for-step = 今の手順が終わったら届きます · 取り消せません
composer-waiting-for-answer = 確認に答えたら届きます
composer-waiting-to-join = 前の指示の作業に加わります

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

# An item of the ＋ menu.
composer-schedule = メッセージを予約
# { $date }: a month and a day (time-month-day). This is the { $time } of the texts below.
composer-schedule-at = { $date } { $hour }時{ $minute }分
composer-schedule-sends = { $time }に送信
composer-schedule-failed = { $time }の予約は失敗しました
composer-schedule-change = 変更
composer-schedule-cancel = 取り消し
# Takes away a message that failed.
composer-schedule-dismiss = 消す
# The message being written is to be sent at once again.
composer-schedule-clear = 予約をやめる
composer-schedule-no-files = 添付ファイルつきのメッセージは予約できません。添付を外すか、予約をやめてください。
composer-schedule-past = 送る日時を過ぎました。日時を選び直してください。
composer-schedule-not-kept = 予約できませんでした。
composer-schedule-not-kept-why = 予約できませんでした: { $error }
composer-schedule-not-canceled = 取り消せませんでした。
composer-schedule-not-canceled-why = 取り消せませんでした: { $error }
# The dialog that picks the time.
composer-schedule-heading = メッセージを予約
composer-schedule-edit-heading = 予約の日時を変更
composer-schedule-note = 選んだ日時に、gasho-daemon がこのセッションへ送ります。画面を閉じていても送られます。
composer-schedule-time = 時刻
composer-schedule-pick-later = 過ぎた日時は選べません。
composer-schedule-confirm = 確定
composer-schedule-not-changed = 日時を変えられませんでした。

## The cards of what the agent asks, over the message box or in its place

# { $heading }: one of the headings below, with the number of the turn that asks before it.
composer-heading-of-turn = { $turn } 件目 · { $heading }
composer-next-if-stopped = 答えずに止めると、送った指示の 1 件目が次の指示になります
composer-next-if-denied = 拒否すると、送った指示の 1 件目が次の指示になります
# Shows the message box in the card’s place.
composer-write-instead = 指示を書く

## A permission request

composer-permission-heading = 権限の確認
# Unfolds what the tool is given.
composer-permission-input = 入力
composer-permission-allow = 許可
# { $what }: what is allowed from now on, such as Bash(npm test:*).
composer-permission-always = 今後も許可（{ $what }）
composer-permission-always-tip = 今後は確認せずに許可します：{ $what }
composer-permission-deny = 拒否
composer-permission-deny-claude = Claude は作業を止めて、次の指示を待ちます
composer-permission-deny-agent = { $agent } に拒否を伝えます。{ $agent } は、拒否されたことを受けて応答します
composer-permission-old-daemon = この working server の gasho-daemon は古いため、Gasho からは答えられません。端末か公式アプリで答えてください。

## A question

composer-question-from = { $agent } からの質問
composer-question-many = いくつでも選べます
composer-question-as-message = この質問には、Gasho から直接は答えられません。答えると、端末の質問を閉じてから、答えを次の発言として Claude に送ります。
composer-question-answered = { $answered } / { $total } 問に答えました
composer-question-sent = 送りました
composer-question-answer = 回答する
composer-question-answer-all = すべての質問に答えてください
composer-question-stop = 答えずに止める
composer-question-stop-claude = 質問に答えずに、Claude の作業を止めます。Claude は次の指示を待ちます
composer-question-stop-agent = 質問に答えずに、{ $agent } に返します
# The bubble under a session’s tab when the session asks.
composer-question-bubble = ✋質問

## A question to answer in the terminal

composer-terminal-badge = 端末で答える
composer-terminal-expired = 質問の待ち時間が切れたため、Gasho からは答えられなくなりました。端末で答えてください。
composer-terminal-undelivered = この質問は Gasho に届かなかったため、Gasho からは答えられません。端末で答えてください。
composer-terminal-unanswerable = この質問は Gasho から答えられなくなりました。端末で答えてください。
# Over the command.
composer-terminal-attach = working server で次のコマンドを実行すると、このセッションの端末が開きます（Ctrl+] で抜けます）。
composer-terminal-list = working server で次のコマンドを実行すると、セッションの端末の一覧が出ます。
# { $command }: composer-terminal-pick-command, in the monospaced font.
composer-terminal-pick = 一覧からこのセッションのフォルダー（{ $folder }）の名前を選び、{ $command } で開いてください（Ctrl+] で抜けます）。
composer-terminal-pick-command = gasho-daemon attach <名前>
composer-open-official-app = 公式アプリで開く

## A plan to approve

composer-plan-heading = 計画の承認
composer-plan-question = { $agent } が計画を立てました。この計画で進めますか？
composer-plan-auto = はい、auto モードで進める
composer-plan-edits = はい、編集はその都度承認する
composer-plan-edits-tip = ファイルの編集のたびに、権限の確認を出します
composer-plan-revise = 直してほしいところを伝える
composer-plan-send = 送る
composer-plan-stop = 止める
composer-plan-stop-tip = 計画を承認せずに、Claude の作業を止めます。Claude は次の指示を待ちます

## The work running in the background

composer-background-heading = バックグラウンドで実行中
composer-background-show = バックグラウンドで実行中の一覧を出す
composer-background-hide = バックグラウンドで実行中の一覧を隠す
composer-background-stop = 止める
composer-background-stop-tip = Claude Code のタスクの一覧で止めます。止めたことは Claude に伝わります
composer-background-stop-all = すべて止める
composer-background-stop-all-tip = バックグラウンドで動いているものを、すべて止めます
composer-background-stopping = 止めています…

## A paused session coming back

composer-resuming = { $agent } を再開しています。
composer-not-resumed = 再開できませんでした：{ $error }
composer-resume-again = もう一度再開
