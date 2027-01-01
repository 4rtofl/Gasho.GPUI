# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

# On the line the calls of tools in a row are folded into.
conversation-tools = ツール { $count } 回
conversation-tool-input = 入力
# Over what a tool gave back, and how long it is.
conversation-tool-result = 結果（{ $count } 文字）
conversation-tool-error = エラー（{ $count } 文字）
# Over what a tool gave back where its length is not said: it has not come yet, or a skill began.
conversation-tool-result-label = 結果
conversation-tool-no-result = （まだありません）
conversation-tool-no-output = （出力なし）
# At the end of a call's line, when it failed.
conversation-tool-failed = エラー
# At the end of the line the calls are folded into: how many failed.
conversation-tools-failed = エラー { $count } 回
# Over what a subagent was told, and what it did.
conversation-subagent = サブエージェント
# The button over a block of code, and what it says once pressed.
conversation-copy = コピー
conversation-copied = コピーしました

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = working server「{ $server }」がオフラインです。つながったら、続きを読み込みます。
conversation-not-loaded = 会話を読み込めませんでした：{ $error }
conversation-empty = まだ会話がありません
conversation-loading-older = 前の会話を読み込んでいます…

## Lines of the conversation

# In place of what cannot be read.
conversation-unreadable = この行を表示できません
conversation-interrupted = 割り込まれました
# Claude Code put a summary in place of the conversation before it.
conversation-summarized = 会話を要約しました
# On a link that is not opened.
conversation-link-disabled = 安全のためリンクを無効にしました

## What the person sent

# Over the list of the messages sent.
conversation-sent = 送った文
# In place of an image that was sent.
conversation-image = 画像
# Under a message, or a shell command, that waits or is on its way.
conversation-pending-command = 送信待ち（作業が終わったら実行します）
conversation-pending-running = 実行中…
conversation-pending-message = 送信待ち（作業が終わったら送ります）
conversation-pending-step = 送信待ち（今の手順が終わったら届きます）

## Files and images

# On a file or an image, by its name or its path.
conversation-press-to-show = { $name }（押すと表示）
conversation-press-to-save = { $name }（押すと保存）
conversation-press-to-enlarge = { $name }（押すと大きく表示）
conversation-files-offline = working server がオフラインのため、ファイルを保存できません。
conversation-media-offline = working server がオフラインのため、画像と動画を表示できません。
conversation-media-files-offline = working server がオフラインのため、画像と動画の表示とファイルの保存ができません。
# Why the files Claude sent did not come. { $error }: what the tool said, or conversation-no-reason.
conversation-files-not-sent = 送れませんでした：{ $error }
conversation-no-reason = （理由は記録されていません）
# An image that is a link in the text. { $name }: what it shows, or its address.
conversation-image-named = 画像：{ $name }
# In an image's place, { $name } in bold. { $type }: image/heic, or conversation-type-unknown.
conversation-image-unsupported = { $name }：この形式は表示できません（{ $type }）
conversation-image-missing = { $name }：表示できません（ファイルが消えたか、移された可能性があります）
conversation-type-unknown = 種類不明

## An image over the whole window

conversation-viewer-previous = 前へ（←）
conversation-viewer-next = 次へ（→）
conversation-viewer-unsupported = この形式は表示できません（{ $type }）
conversation-viewer-missing = 表示できません（ファイルが消えたか、移された可能性があります）
conversation-viewer-unreadable = 画像を読めませんでした。ファイルが消えたか、working server につながっていない可能性があります。
# On how large the image is shown, such as 80%.
conversation-viewer-scale = 倍率
conversation-viewer-fit = 全体を表示
conversation-viewer-fit-tip = 画像の全体が収まる大きさに戻す

## The sessions an orchestrator handed work to (src/ui/trial/subtasks.rs).

# Over the list of those at work, in the orchestrator's conversation.
conversation-subtasks = 任せた作業
# The buttons of one of them: its conversation in the panel beside, and its work stopped.
conversation-subtask-open = 開く
conversation-subtask-stop = 止める
conversation-subtask-stopping = 止めています…
conversation-subtask-stop-tip = この作業を中断します。会話は残り、あとから開けます
# Why one goes on, where nothing more is told.
conversation-subtask-not-stopped = 止められませんでした
# In the panel: opens its conversation over the whole window.
conversation-subtask-full = 全画面で開く
# On the line of where they were handed out.
conversation-subtasks-given = { $count } 件を任せた
# How each goes, at the end of its row.
conversation-subtask-working = 作業中
conversation-subtask-done = 完了
conversation-subtask-stopped = 止めました
# It failed, or was stopped.
conversation-subtask-unfinished = 完了せず
conversation-subtask-not-started = 起動できませんでした：{ $error }
# Before those a turn handed out or took the results of, under its reply, as the skills it used are listed.
conversation-subtasks-used = 任せたエージェント
# The button at the end of them that lists the others too.
conversation-subtasks-more = ほか { $count } 件
