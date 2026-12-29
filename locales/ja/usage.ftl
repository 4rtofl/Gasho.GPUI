# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5時間
usage-week = 週
# { $model }: a model's name, such as Fable.
usage-model-week = { $model } 週
usage-limit = 上限
# The length of a limit's window, before the word limit: a window of 5 hours, of 30 days.
usage-span-minutes = { $count }分
usage-span-hours = { $count }時間
usage-span-days = { $count }日

## The limits' names where there is room

usage-five-hour-limit = 5時間の上限
usage-week-limit = 週の上限
usage-week-limit-all = 週の上限（すべてのモデル）
# { $name }: a model, or a group of them.
usage-week-limit-of = 週の上限（{ $name }）
usage-five-hour-limit-of = 5時間の上限（{ $name }）
usage-plan-limit = 使用量の上限
# { $span }: one of usage-week and usage-span-….
usage-span-limit = { $span }の上限
# { $name }: the model it is of alone.
usage-span-limit-of = { $span }の上限（{ $name }）

## When a limit starts again

usage-reset-done = リセット済み
usage-reset-at = { $time } にリセット
# { $date } is time-month-day, and { $weekday } one of time-weekdays.
usage-reset-on = { $date }（{ $weekday }）{ $time } にリセット
# In the footer: { $time } is how long until it, such as 2:00.
usage-reset-in = { $time } 後
# In the footer: { $time } is a time (17:00) or a day (11/29).
usage-reset-until = { $time } まで
# How much of a week's limit's week has passed: 1 for its first day.
usage-week-day = 現在：7日中{ $day }日目

## The footer

usage-reconnecting = 再接続中…
usage-connected-tip = Gasho サーバーに接続中
usage-reconnecting-tip = Gasho サーバーに再接続しています
usage-context = コンテキスト
# { $machine }: a working server's name.
usage-machine-memory = { $machine } メモリ
# In place of the memory's percent, where gasho-daemon does not tell it.
usage-memory-unsupported = 未対応

## The details the footer opens on

usage-memory-of = { $machine } のメモリ
# { $used } of { $size }, such as 64,000 / 200,000.
usage-context-tokens = { $used } / { $size } トークン
# Where the values above are from: { $when } is how long ago, such as time-minutes-ago.
usage-from-reply = 最後の返答の時点（{ $when }）
usage-from-claude = Claude.ai から読んだ値（{ $when }）
usage-from-agy = agy usage から読んだ値（{ $when }）
usage-from-codex = Codexから受け取った値（{ $when }）
# { $plan }: the plan's name, such as Plus.
usage-from-codex-plan = Codex（{ $plan } プラン）から受け取った値（{ $when }）
usage-offline = working server がオフラインです。最後に受け取った値を出しています。
usage-reading = 使用量の上限を読んでいます…
usage-reading-models = モデルごとの週の上限を読んでいます…
usage-none-yet = 使用量の上限は、Claude.ai のプランで使っているとき、最初の返答のあとに出ます。
usage-no-plan = この working server の Claude Code は Claude.ai のプランで使っていないので、使用量の上限はありません。
usage-models-by-login = この working server の Claude Code のログインでは、モデルごとの週の上限を読めません。
usage-models-outdated = この working server の gasho-daemon は古いため、モデルごとの週の上限を読めません。
# { $problem }: why the limits could not be read, a sentence of its own.
usage-models-not-shown = { $problem } モデルごとの週の上限は出せません。
usage-read-again = 読み直す

## While the Gasho server cannot write its records, on the devices' screen

# { $since }: how long it has been so, such as time-minutes. { $last }: when it last failed, such as time-minutes-ago.
# { $error }: what the database said.
usage-db-not-written = データベース（hub.db）に書き込めていません（{ $since }前から。最後の失敗は{ $last }）。画面の更新と操作は続きますが、そのあいだのイベント・通知・操作の記録は残りません。Gasho サーバーのマシンのディスクの空きと、hub.db に書き込めるかを確かめてください。{ $error }
