# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Reactions and 自動処理.

## The screen of 自動処理, which has no Reactions

reactions-automations = 自動処理
# Over the automations; those they ran are under reactions-history.
reactions-automations-list = 一覧
reactions-automations-none = 自動処理はありません。セッションで「PR にレビューが付いたら /auto-review-triage を流して」のように頼むと作られます。
reactions-with-chrome = Chrome つき
reactions-with-chrome-tip = 起動するセッションに Claude in Chrome が付きます
reactions-draft = 作りかけ（いつ何をするかは、まだ決まっていません）
# { $conditions }: the conditions below, with common-comma between them.
reactions-conditions = 条件：{ $conditions }
reactions-folder-undecided = まだ決まっていません
# The text sent to the session it starts.
reactions-prompt = 送る文
reactions-working-server = working server
reactions-last-run = 最後に動いた
reactions-never-ran = まだありません

## The list of the Reactions

reactions-new = 新しい Reaction
# The groups.
reactions-group-draft = 作りかけ
reactions-group-enabled = 有効
reactions-group-paused = 停止中
# The badge of one automation.
reactions-enabled = 有効
reactions-paused = 停止中
reactions-none-yet = Reaction はまだありません
reactions-none-yet-how = 絵文字と名前を決めて作り、そのあとの会話で、いつ何をするかを決めます。
# { $names }: working servers, with reactions-side-by-side between them.
reactions-older-daemon = { $names } の gasho-daemon は古いので、その自動処理はここに出ません。gasho-daemon を更新すると、Reaction として出ます。

## A Reaction and its conversation

reactions-not-found = この Reaction は見つかりません。削除されたか、その working server がオフラインです。
reactions-chat-preparing = 会話を用意しています…
reactions-chat-failed = 会話を用意できませんでした。
reactions-offline = { $server } はオフラインです。つながると、続きから会話できます。
reactions-intro-draft = この会話で、いつ何をするかを決めます。たとえば「4rtofl/Gasho.Epic の PR に変更の要求のレビューが付いたら、その worktree で /auto-review-triage を流して」と書いてください。
reactions-intro = この会話で、出来事・条件・送る文を変えたり、止めたりできます。動いた結果は、ここに投稿されます。
reactions-pause = 止める
reactions-resume = 動かす
reactions-resume-undecided = いつ何をするかが決まると入れられます
reactions-run-now = 今すぐ動かす
reactions-run-undecided = いつ何をするかが決まると動かせます
reactions-run-needs-pr = PR のブランチの worktree で動く Reaction は、動かす PR が決まらないので、今すぐは動かせません
reactions-run-needs-session = 止まったセッションのフォルダーで動く Reaction は、止まったセッションが決まらないので、今すぐは動かせません
reactions-edit = 名前と絵文字を変える
# Beside 削除する and やめる, in little room.
reactions-delete-note = 会話も消えます。

## Its dialog

reactions-new-note = サイドバーと一覧に出る絵文字と名前を決めます。いつ何をするかは、作ったあとの会話で決めます。
reactions-edit-note = サイドバーと一覧に出る絵文字と名前を変えます。
reactions-emoji = アイコンの絵文字
reactions-no-emoji = 絵文字なし（名前の頭文字）
reactions-create = 作成する
reactions-creating = 作成しています…
reactions-name-empty = 名前を書いてください。
reactions-name-long = 名前は { $max } 文字までです。
reactions-name-taken = この working server に、同じ名前の Reaction があります。
reactions-not-created = 作れませんでした。
reactions-not-run = 動かせませんでした。

## What starts it (src/automation.rs)

# { $repo }: such as 4rtofl/Gasho.Epic.
reactions-when-review = { $repo } の PR にレビューが付いたとき
reactions-when-checks = { $repo } の PR の CI が終わったとき
reactions-when-comment-issue = { $repo } の Issue にコメントが付いたとき
reactions-when-comment-pr = { $repo } の PR にコメントが付いたとき
reactions-when-comment = { $repo } の Issue か PR にコメントが付いたとき
reactions-when-review-request = { $repo } の PR にレビューの依頼が来たとき
# { $time }: such as 09:00. { $days }: of time-weekdays, with reactions-side-by-side between them.
reactions-when-days = { $days }曜の{ $time }
reactions-when-every-day = 毎日 { $time }
# Of the sessions in a folder.
reactions-when-stopped-question = セッションが質問で止まったとき
reactions-when-stopped-ended = セッションがターンを終えたとき
reactions-when-stopped-either = セッションが質問で止まったときか、ターンを終えたとき
# How it stops is one this app does not know.
reactions-when-stopped = セッションが止まったとき
reactions-when-unknown = この版の Gasho では読めないきっかけ
# Between days of the week, or working servers: { $before } is one or more of them, and { $next } the next.
reactions-side-by-side = { $before }・{ $next }
reactions-worktree-of-pr = PR のブランチの worktree
reactions-folder-of-stopped = 止まったセッションのフォルダー

## The conditions on it, listed after reactions-conditions

# { $author }, { $reviewer }: logins on GitHub.
reactions-if-reviewed-by = { $author } のレビュー
reactions-if-approved = 判定が承認
reactions-if-changes-requested = 判定が変更の要求
reactions-if-commented = 判定がコメント
# A verdict this app has no words for, as GitHub names it.
reactions-if-verdict = 判定が{ $state }
reactions-if-body = 本文に「{ $body }」がある
reactions-if-success = 結果が成功
reactions-if-failure = 結果が失敗
reactions-if-result = 結果が{ $state }
reactions-if-comment-by = { $author } のコメント
# Also in an event, with the next two: of whom the review was requested, and whose PR it is.
reactions-requested-of = { $reviewer } への依頼
reactions-requested-of-me = 自分への依頼
reactions-pr-of = { $author } の PR
# { $folder }: its path.
reactions-if-session-in = { $folder } の中のセッション
# Of the question the session asks, or of its last reply.
reactions-if-question = 質問に「{ $body }」がある
reactions-if-last-reply = 最後の返答に「{ $body }」がある
reactions-if-question-or-reply = 質問か最後の返答に「{ $body }」がある

## The event that ran it

reactions-event-review = レビュー
reactions-event-checks = CI の終了
reactions-event-comment = コメント
reactions-event-review-request = レビューの依頼
reactions-event-question = セッションの質問
reactions-event-turn-ended = ターンの終了
reactions-event-stopped = セッションの停止
reactions-event-schedule = 時刻 { $time }
# By ▷.
reactions-event-manual = 今すぐ動かした
# { $kind }: one of the first four above. { $what }: the number and title of what it was on, such as #12 Fix it.
reactions-event = { $kind } { $what }
# { $detail }: who, and the verdict or the result, with common-dot between them.
reactions-event-detail = { $event }（{ $detail }）
reactions-verdict-approved = 承認
reactions-verdict-changes-requested = 変更の要求
reactions-verdict-commented = コメント
reactions-result-success = 成功
reactions-result-failure = 失敗

## What came of a run

reactions-skipped-no-worktree = worktree が無いので見送りました
reactions-skipped-daily-limit = 1 日に起動できる数を超えたので見送りました
reactions-not-started = 起動できませんでした
reactions-running = 動いています
reactions-no-reply = 返答の文はありません
reactions-open-session = セッションを開く
reactions-session-ended = 終了したセッション

## The records of the runs

reactions-history = 記録
reactions-history-note = Reaction が動いたときの記録
reactions-filter-automations = 自動処理の名前や出来事で絞る
reactions-filter = Reaction の名前や出来事で絞る
reactions-runs = { $count } 件
reactions-no-runs = まだ記録はありません。
reactions-runs-shown = { $total } 件中 { $shown } 件を表示
reactions-runs-more = さらに { $count } 件を表示
# The headings of the columns; the name is under 自動処理, or Reaction as it is.
reactions-column-time = 時刻
reactions-column-automation = 自動処理
reactions-column-event = 出来事
reactions-column-result = 結果
reactions-sort-none = 並べ替え：既定の順
reactions-sort-time = 並べ替え：時刻
reactions-sort-automation = 並べ替え：自動処理
reactions-sort-reaction = 並べ替え：Reaction
reactions-name-deleted = { $name }（削除済み）
reactions-history-not-loaded = 記録を読めませんでした。
# { $server }: the working server whose records could not be read, and { $why } such as the text above.
reactions-history-failed = { $server }：{ $why }

## A post in its conversation

# Before the event, on its line.
reactions-post-event = 出来事：
reactions-post-skipped = 見送り
reactions-post-done = 完了
reactions-post-working = 作業しています…
reactions-post-no-reply = 返答の文はありません。
