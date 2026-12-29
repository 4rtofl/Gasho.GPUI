# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = 完了
# The agent ended the turn by asking something.
turns-state-ask = 確認
# The agent waits for the person's answer.
turns-state-wait = 確認
turns-state-working = 作業中
# The agent ended the turn, and something still goes on.
turns-state-progress = 途中
# A message a Reaction posted.
turns-state-post = 投稿

## What the message box says while it is empty

# In the conversation of a new Reaction: it is made from what is written.
turns-placeholder-reaction = いつ何をするかを書く
turns-placeholder-next = 続けて指示する
turns-placeholder-next-number = 送ると { $turn } 件目になり、最新へ移ります
turns-placeholder-interrupt = 割り込んで指示する
turns-placeholder-interrupt-number = 送ると { $turn } 件目の作業に届きます
turns-placeholder-after-work = 作業のあとに送る指示
turns-placeholder-after-work-number = 送ると作業のあとに { $turn } 件目になります

## The button to the latest turn, over the message box

turns-latest = 最新（{ $turn } 件目）に戻る
turns-latest-working = { $turn } 件目を作業中 · 見る
# It ended by asking something.
turns-latest-ask = { $turn } 件目で確認 · 見る
turns-latest-done = { $turn } 件目が完了 · 見る

## The row of the turns, and what shows over one the pointer is on

turns-earlier = 前の { $count } 件
turns-preview = { $turn } 件目 · { $from } → { $to }
# { $state }: one of turns-state-….
turns-preview-state = { $turn } 件目 · { $state } · { $from } → { $to }
turns-preview-prompt = あなた: { $prompt }

## The list of the turns

# The button that opens it.
turns-list = 一覧
turns-list-all = 全 { $count } 件・新しい順
# Those that have the words looked for.
turns-list-found = { $count } 件
turns-list-none = 当てはまるやりとりはありません
# Between two turns, an hour apart or more.
turns-list-gap = — { $from } から { $to } まで空いています

## A turn's page

# Over what the person sent.
turns-heading = { $turn } 件目 · あなた
turns-heading-at = { $turn } 件目 · あなた · { $time }
# Over what a Reaction posted. { $name }: the Reaction's.
turns-heading-post = { $turn } 件目 · { $name } が動いた · { $time }
# A Reaction's post in the list of the turns: what happened, and which Reaction it is of.
turns-post-event = 出来事：{ $event }
turns-post-ran = { $name } が動いた
# To the page of the turn that asked.
turns-answers-ask = { $turn } 件目の確認への答え
# To the page of the turn that answers, { $prompt } its prompt.
turns-answered-by = この確認への答え: 「{ $prompt }」（{ $turn } 件目）
# When the turn ended, and how long it took.
turns-took = { $time } · { $minutes } 分
# Over what the person sent while the agent worked.
turns-added = 追加
turns-added-at = 追加 · { $time } に届きました
# Between what the agent said before a Stop hook, and what it went on to say.
turns-stop-hook = Stop の hook で続けました
# How much of the turn the page leaves out, and the button that shows it.
turns-steps-hidden = 途中の発言 { $said } 件とツール { $tools } 回は出していません
turns-steps-show = 途中の発言を見る
turns-steps-hide = 閉じる

## A turn just sent, or under way

turns-sent-sending = 送っています…
turns-sent-starting = 作業を始めています…
# { $call }: the number of the tool call under way, from 1.
turns-working-tool = 作業中 · ツール { $call } 回目
turns-answer-comes = 終わると、ここに回答が出ます。
# How long follows, such as 1:05.

## The person's answers to the agent's requests, each after its time (src/turns.rs)

# { $what }: what the agent asked for, such as Bash git push.
turns-answer-allow = { $what } を許可
turns-answer-always = { $what } を今後も許可
turns-answer-deny = { $what } を拒否
turns-answer-question = 質問に答えた: { $what }
turns-answer-approve = 計画を承認
turns-answer-revise = 計画の直しを頼んだ: { $what }

## Skills

# Before a skill's name and arguments, on the line of a step.
turns-skill = スキル
turns-skill-started = { $skill } を始めました
# In place of the tool Claude Code asks for a plan to be approved with, where the calls of tools are listed.
turns-plan-presented = 計画を出した
# Before the names of those used in the turn.
turns-skills-used = 使ったスキル
turns-skill-by-person = あなたが打った
turns-skill-by-claude = Claude が使った
# Before the arguments the skill was given.
turns-skill-args = 渡した引数
# From when the skill began until the next one, or the end of the turn.
turns-skill-tools = この間のツール { $count } 回
# { $skill } is drawn as a tag.
turns-skill-using = { $skill }を使用中
turns-skill-using-since = { $skill }を使用中 · { $time } から

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = 生成中
turns-reply-complete = 完了
turns-reply-error = エラー
turns-reply-cancelled = 中断
# In a card's header while the agent waits: when it began to.
turns-working-since = 作業中 · { $time } から
# On the ✦ before a turn's heading.
turns-reply-haiku = Haiku が付けた見出し
turns-reply-regenerate = 再生成
# { $error }: a sentence, such as turns-reply-not-sent.
turns-reply-not-regenerated = 再生成できませんでした：{ $error }
turns-reply-not-sent = 送れませんでした。
turns-reply-maybe-sent = 送れたかどうか分かりません。会話に出ていなければ、もう一度押してください。
# On the mark CVP by a model's name. { $tier }: Defense Access, for one.
turns-cvp = CVP（{ $tier }）
turns-cvp-account = アカウントの設定で CVP が有効
turns-cvp-on = CVP が有効

## What the agent does while it works

# Over what it said last, or what it waits for.
turns-now = いまの様子
turns-awaiting-what = 待っているもの
# Over what the agent does once that is over.
turns-awaiting-then = 終わったら
# Over what the agent wrote, where it has no first line to show.
turns-told = 書いた文
turns-activity-empty = まだ何もしていません
# The agent waits for something, not for the person.
turns-activity-waiting = 待機中
turns-activity-more = ほか { $count } 件の作業
turns-activity-less = たたむ

## Its steps, and the tool calls in them

turns-steps = 作業の工程
turns-steps-done = { $count } 件中 { $done } 件完了
# Over the steps beside a card, and the step now of all of them where there is little room.
turns-waiting-steps = 作業工程
turns-waiting-steps-at = 作業工程 { $step } / { $steps }
turns-step-tools = ツール { $count } 件
turns-step-errors = エラー { $count } 件
turns-step-running = 実行中
# Under way, while the session waits for an answer.
turns-step-asking = 確認待ち
turns-step-success = 成功
turns-step-error = エラー
turns-step-stopped = 止まりました
turns-step-no-result = 結果なし
# Over what the agent said on the way.
turns-step-said = 途中の発言
# Over a skill's arguments.
turns-step-args = 引数
turns-step-no-args = （なし）

## What runs in the background

turns-background = バックグラウンドで実行中
# Under the reply of a turn that is over.
turns-background-still = 動き続けているもの
turns-task-monitor = 監視
turns-task-agent = サブエージェント
turns-task-workflow = ワークフロー
turns-task-shell = シェル
# After one of those: how long it has run.
turns-task-since = { $time }前から
turns-task-stop = 止める
turns-task-stopping = 止めています…
turns-task-stop-tip = Claude Code のタスクの一覧で止めます。止めたことは Claude に伝わります
