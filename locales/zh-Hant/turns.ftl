# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### A session's pages, a turn each.
### A turn is one prompt of the person's and what the agent did and said for it. The turns are numbered from 1:
### { $turn } is a turn's number.

## A turn's state, on its page and in the list

turns-state-done = 已完成
turns-state-ask = 提問
turns-state-wait = 待回應
turns-state-working = 工作中
turns-state-progress = 進行中
turns-state-post = 貼文

## What the message box says while it is empty

turns-placeholder-reaction = 寫下什麼時候要做什麼
turns-placeholder-next = 輸入後續的提示詞
turns-placeholder-next-number = 傳送後會開始第 { $turn } 回合，並移到最新的回合
turns-placeholder-interrupt = 在工作進行時傳送提示詞
turns-placeholder-interrupt-number = 傳送後會加入第 { $turn } 回合的工作
turns-placeholder-after-work = 這項工作完成後要傳送的提示詞
turns-placeholder-after-work-number = 傳送後會在這項工作完成後開始第 { $turn } 回合

## The button to the latest turn, over the message box

turns-latest = 回到最新（第 { $turn } 回合）
turns-latest-working = 第 { $turn } 回合工作中 · 檢視
turns-latest-waiting = 第 { $turn } 回合在等你回應 · 檢視
turns-latest-ask = 第 { $turn } 回合有問題要問你 · 檢視
turns-latest-done = 第 { $turn } 回合已完成 · 檢視

## The row of the turns, and what shows over one the pointer is on

turns-earlier = 先前的 { $count } 個
turns-preview = 第 { $turn } 回合 · { $from } → { $to }
turns-preview-state = 第 { $turn } 回合 · { $state } · { $from } → { $to }
turns-preview-prompt = 你：{ $prompt }

## The list of the turns

turns-list = 清單
turns-list-all = 共 { $count } 個回合，由新到舊
turns-list-found = { $count } 個回合
turns-list-none = 沒有符合的回合
turns-list-gap = — { $from } 到 { $to } 之間沒有活動

## A turn's page

turns-heading = 第 { $turn } 回合 · 你
turns-heading-at = 第 { $turn } 回合 · 你 · { $time }
turns-heading-post = 第 { $turn } 回合 · { $name } 已執行 · { $time }
turns-post-event = 事件：{ $event }
turns-post-ran = { $name } 已執行
turns-answers-ask = 回答第 { $turn } 回合的問題
turns-answered-by = 你的回答：「{ $prompt }」（第 { $turn } 回合）
turns-took = { $time } · { $minutes } 分鐘
turns-added = 補充
turns-added-at = 補充 · { $time } 送達
turns-stop-hook = 因 Stop hook 而繼續
turns-steps-hidden = 未顯示 { $said } 則中途訊息和 { $tools } 次工具呼叫
turns-steps-show = 顯示
turns-steps-hide = 隱藏

## A turn just sent, or under way

turns-sent-sending = 傳送中…
turns-sent-starting = 正在開始工作…
turns-working-tool = 工作中 · 第 { $call } 次工具呼叫
turns-answer-comes = 工作完成後，回答會顯示在這裡。
turns-waiting = 等你回應
turns-waiting-tip = 請在輸入框中回答

## The person's answers to the agent's requests, each after its time (src/turns.rs)

turns-answer-allow = 已允許 { $what }
turns-answer-always = 已設為一律允許 { $what }
turns-answer-deny = 已拒絕 { $what }
turns-answer-question = 已回答問題：{ $what }
turns-answer-approve = 已核准計畫
turns-answer-revise = 已要求修改計畫：{ $what }

## Skills

turns-skill = 技能
turns-skill-started = 已開始使用 { $skill }
turns-skills-used = 使用的技能
turns-skill-by-person = 由你輸入
turns-skill-by-claude = 由 Claude 使用
turns-skill-args = 引數
turns-skill-tools = 期間有 { $count } 次工具呼叫
turns-skill-using = 正在使用 { $skill }
turns-skill-using-since = 正在使用 { $skill } · 從 { $time } 開始

## The card of a reply (src/ui/reply_card.rs)

turns-reply-generating = 產生中
turns-reply-complete = 已完成
turns-reply-error = 錯誤
turns-reply-cancelled = 已中斷
turns-working-since = 工作中 · 從 { $time } 開始
turns-reply-haiku = 由 Haiku 撰寫的標題
turns-reply-regenerate = 重新產生
turns-reply-not-regenerated = 無法重新產生回覆：{ $error }
turns-reply-not-sent = 無法傳送提示詞。
turns-reply-maybe-sent = 提示詞可能沒有傳送出去。如果對話中沒有出現，請再試一次。
turns-cvp = CVP（{ $tier }）
turns-cvp-account = 已在帳號設定中啟用 CVP
turns-cvp-on = 已啟用 CVP

## What the agent does while it works

turns-now = 目前狀況
turns-awaiting-what = 正在等待
turns-awaiting-then = 結束之後
turns-told = 寫下的內容
turns-activity-empty = 還沒有任何動作
turns-activity-waiting = 待命中
turns-activity-more = 還有 { $count } 個步驟
turns-activity-less = 顯示較少

## Its steps, and the tool calls in them

turns-steps = 步驟
turns-steps-done = { $count } 個中已完成 { $done } 個
turns-waiting-steps = 步驟
turns-waiting-steps-at = 步驟 { $step } / { $steps }
turns-step-tools = { $count } 次工具呼叫
turns-step-errors = { $count } 個錯誤
turns-step-running = 執行中
turns-step-success = 成功
turns-step-error = 錯誤
turns-step-stopped = 已停止
turns-step-no-result = 沒有結果
turns-step-said = 中途訊息
turns-step-args = 引數
turns-step-no-args = （無）

## What runs in the background

turns-background = 背景執行中
turns-background-still = 仍在執行
turns-task-monitor = 監控
turns-task-agent = 子代理程式
turns-task-workflow = 工作流程
turns-task-shell = Shell
turns-task-since = 已執行 { $time }
turns-task-stop = 停止
turns-task-stopping = 停止中…
turns-task-stop-tip = 從 Claude Code 的任務清單中停止，並讓 Claude 知道
