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
# The button over a block of code, and what it says once pressed.
conversation-copy = コピー
conversation-copied = コピーしました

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
