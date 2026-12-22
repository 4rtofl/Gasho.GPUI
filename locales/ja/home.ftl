# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = ホーム
# The next two are put side by side: 「2 台の working server・5 セッション」.
home-server-count = { $count } 台の working server
home-session-count = { $count } セッション
home-new-session = 新しいセッション
home-reset-order = 並びを元に戻す
home-reset-order-tip = タイルを最初の並びに戻します
home-order-not-saved = ホームの並びを保存できませんでした。{ $error }
home-tile-move = ドラッグして移動（矢印キーでも動かせます）

## The numbers at the top

home-busy = 作業中
home-waiting = 確認待ち
home-idle = 待機中
home-sent = 送った指示
home-tokens = トークン
# Under the number of the sessions in a state, which: { $names } is two of them, { $count } how many more there are.
home-names-more = { $names } ほか { $count } 件
# In place of the names of the sessions, where none is in the state.
home-names-none = なし
home-last-day = 過去24時間
home-last-day-both = 過去24時間（Claude Code と Codex）
home-last-day-subagents = 過去24時間（サブエージェントを含む）
home-day-before = 前の24時間と比べて
# What a point of a number's line is of: from a time to another, such as 9:05 and 11:05, and from an hour to another.
home-time-range = { $from }〜{ $to }
home-hour-range = { $from }時〜{ $to }時

## The sessions

home-sessions = セッション
home-sessions-none = Gasho から起動したセッションはまだありません。
home-sessions-loading = 一覧を待っています…
home-start-session = セッションを起動する
home-show-less = 少なく表示
home-show-all = すべて表示（{ $count }）
# The prompts that wait to be sent, in a chip.
home-queued = 送信待ち { $count }
# { $total }: a number at a glance, such as 7.6万.
home-session-tokens = { $total } トークン
home-session-tokens-with = このセッションでこれまでに使ったトークン（サブエージェントを含む）
home-session-tokens-without = このセッションでこれまでに使ったトークン（サブエージェントを除く）
# What a session has cost, on its card. { $cost }: US dollars, such as 1.27.
home-cost = ${ $cost }
# What a waiting session waits for, where there is little room, and in words.
home-needs-permission = 権限の確認
home-needs-answer = 回答待ち
home-waits-for-answer = 質問への回答を待っています
home-waits-for-plan = 計画の承認を待っています
home-waits = 確認を待っています

## The notifications

home-notifications = 通知
# How many, right after the word before.
home-notifications-count = （{ $count }）
home-notifications-spread = すべて表示
home-notifications-stack = 重ねる
home-notifications-read = すべて既読
home-notifications-none = 新しい通知はありません

## The tokens

home-breakdown = トークンの内訳（過去24時間）
home-breakdown-none = 過去24時間に使ったトークンはありません。
home-tokens-input = 入力
home-tokens-output = 出力
home-tokens-cache-write = キャッシュへの書き込み
home-tokens-cache-read = キャッシュからの読み込み
home-tokens-cache-read-note = キャッシュからの読み込みは、それまでの会話を毎回読み直した分です。
home-heatmap = トークンのヒートマップ
home-heatmap-loading = 読み込んでいます…
home-heatmap-none = まだトークンの使用量はありません。Gasho から起動したセッションで使うと、ここに日ごとの量が出ます。
home-heatmap-outdated = 日ごとのトークン数を送る gasho-daemon がありません。gasho-daemon を更新すると、ここに出ます。
home-heatmap-note = 日本時間で1日を区切っています（サブエージェントを含む）。
home-heatmap-note-both = 日本時間で1日を区切っています。Claude Code はサブエージェントを含み、Codex はサブエージェントを除きます。

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

# What the tokens' counts, after a number.
home-heatmap-unit = トークン
# At the ends of the colors, from the days with the least to those with the most.
home-heatmap-less = 少ない
home-heatmap-more = 多い
# The day with the most: its value comes right after.
home-heatmap-best = 最も多い日 { $date } ·{ " " }
# { $total } is the sum of the days, and { $unit } what is counted, such as home-heatmap-unit.
home-heatmap-year = 過去1年で { $total } { $unit }
home-heatmap-months = 過去 { $count } か月で { $total } { $unit }
home-heatmap-weeks = 過去 { $count } 週間で { $total } { $unit }

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = ファイルを { $count } 件送った
home-did-send-prompt = 指示を送った
# { $did }: one of the texts below. { $what }: what it was done to, such as a command.
home-did-what = { $did }：{ $what }
home-did-allow = 許可
home-did-allow-always = 今後も許可
home-did-deny = 拒否
home-did-answer = 質問に回答
home-did-approve = 計画を承認
home-did-revise = 計画の修正を依頼
home-did-answer-permission = 権限の確認に回答
home-did-stop-at-question = 質問に答えずに止めた
home-did-stop-at-plan = 計画を承認せずに止めた
home-did-screen = 画面の操作
home-did-screen-times = 画面の操作 { $count } 回
# { $device }: the name of the Senju used, and in the second, of the latest of several.
home-did-screen-times-on = 画面の操作 { $count } 回・{ $device }
home-did-screen-times-on-others = 画面の操作 { $count } 回・{ $device } ほか
home-did-enable-plugin = プラグインを有効にした
home-did-disable-plugin = プラグインを無効にした
home-did-move-plugin = プラグインを動かす working server を変更
home-did-set-plugin = プラグインの設定を変更
home-did-add-plugin = プラグインを追加
home-did-update-plugin = プラグインを更新
home-did-remove-plugin = プラグインを外した
home-did-update-daemon = gasho-daemon を更新
home-did-open-terminal = ターミナルを開いた
home-did-close-terminal = ターミナルを閉じた
home-did-end-terminal = ターミナルを終了
home-did-create-folder = フォルダーを作成
home-did-start = 起動
home-did-trust-and-start = 信頼して起動
home-did-clone = clone
home-did-add-repo = リポジトリを登録
home-did-remove-repo = リポジトリを解除
home-did-create-file = ファイルを作成
home-did-save-file = ファイルを保存
home-did-interrupt = 作業を止めた
home-did-stop-task = バックグラウンドのタスクを止めた
home-did-stop-tasks = バックグラウンドのタスクをすべて止めた
# Each of the next three: with the session's name after it, and where that is not known.
home-did-rename = 名前を変更
home-did-rename-unnamed = 名前を変えた
home-did-fork = フォーク
home-did-fork-unnamed = フォークした
home-did-delete = 削除
home-did-delete-unnamed = セッションを削除した
home-did-pin = タブを固定
home-did-unpin = タブの固定を解除
home-did-end-outside = Gasho の外の会話を終了
home-did-delete-worktree = worktree を削除
home-did-delete-worktree-force = worktree を削除（変更を捨てて）
home-operations = 最近の操作
home-operations-none = まだ操作はありません。
# Where an operation was, under it: a plugin, and a session no longer there.
home-operation-of-plugin = プラグイン
home-operation-of-ended = 終了したセッション

## The working servers

home-machines = working server
home-machines-none = 登録された working server はありません。
# After common-connected, before gasho-daemon's version.
home-machine-sessions = セッション { $count }
# { $facts }: what is told of a working server, ending in gasho-daemon's version.
home-machine-can-update = { $facts }（更新できます）
# { $when } is how long ago, such as time-minutes-ago, or - where it is not known.
home-machine-offline = オフライン・最後の接続 { $when }

## The memory

home-memory = メモリ
# Beside a percent: from 80%, and from 90%.
home-memory-caution = 注意
home-memory-warning = 警告
# In place of the percent, where gasho-daemon does not tell it.
home-memory-unsupported = 未対応
