# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The message box and what is over it.

## The models to pick from (src/model.rs)

composer-model-default-on = 預設（{ $model }）
composer-model-default-note = Claude Code 的預設（建議）模型
composer-model-opus-note = 複雜工作和日常任務都適用
composer-model-fable-note = 適合最困難的問題
composer-model-sonnet-note = 有效率地處理簡單任務
composer-model-haiku-note = 以最快的速度回答簡短問題
composer-model-now = 目前的模型
composer-model-api-note = API 連線的模型（無法切換）

## Other models, the effort level and the tools, over their buttons (src/ui/pickers.rs)

composer-model-others = 其他模型
composer-switches-on-send = 傳送時切換
composer-switches-on-send-simplify = 傳送時切換（簡化回覆：開啟）
composer-switches-on-send-to = 傳送時切換到 { $names }
composer-effort-low = 速度優先
composer-effort-medium = 標準
composer-effort-high = 仔細思考
composer-effort-xhigh = 更仔細地思考
composer-effort-max = 盡可能仔細地思考
composer-effort-and-ultracode = Effort 和 Ultracode
composer-tools-heading = 工具
composer-tools-both = Ultracode 和 Fast
composer-tools-simplify = 簡化回覆
composer-tools-simplify-on = 簡化回覆（開啟）
composer-tools-goal = 目標
composer-tools-goal-about = 將下一則訊息設為目標

## The message box

composer-placeholder = 輸入要給代理程式的提示詞…
composer-chat-placeholder = 輸入訊息…
composer-read-only = 這個工作階段無法從 Gasho 輸入
composer-shell = Shell
composer-shell-tip = 以「!」開頭的輸入，會在 Claude Code 的 Shell 模式中當成 Shell 指令執行
composer-send = 傳送
composer-send-run = 執行
composer-send-schedule = 排程
composer-send-stop = 停止（Esc）
composer-session-starting = 正在等待工作階段啟動…
composer-session-ended = 這個工作階段已結束

## The line under the message box

composer-hint-send = { $keys } 傳送
composer-hint-run = { $keys } 執行 Shell 指令
composer-hint-break = { $keys } 換行
composer-hint-not-started-here = 這個工作階段不是從 Gasho 啟動的，因此無法傳送訊息
composer-too-long = 輸入的內容太長。請控制在 20,000 個字元以內。
composer-waiting-to-send = 有 { $count } 則訊息等待傳送。工作完成後會依序傳送。
composer-waiting-elsewhere = 無法從 Gasho 回應這個要求。請在終端機或官方應用程式中回應。
composer-unsent = 連線已中斷，無法確定最後一個提示詞是否已送達。
composer-unsent-put-back = 放回輸入框
composer-unsent-put-back-of = 放回輸入框（剩下 { $count } 則）
composer-session-no-model = 這個工作階段無法切換模型。
composer-session-no-effort = 這個工作階段無法切換 Effort。
composer-session-no-ultracode = 這個工作階段無法使用 Ultracode。
composer-session-no-fast = 這個工作階段無法使用 Fast。
composer-model-no-model = 目前的模型不支援切換模型。
composer-model-no-effort = 目前的模型不支援切換 Effort。
composer-model-no-ultracode = 目前的模型不支援 Ultracode。
composer-model-no-fast = 目前的模型不支援 Fast。

## Attachments (src/attachment.rs)

composer-attach = 附加檔案
composer-plus-tip = 附加檔案和其他功能
composer-drop = 放開即可附加
composer-attach-not-to-shell = 無法在 Shell 指令中附加檔案
composer-attach-shell = 無法在 Shell 指令中附加檔案。
composer-attach-shell-remove = 無法在 Shell 指令中附加檔案。請移除附件。
composer-attach-too-many = 最多只能附加 { $count } 個檔案
composer-attach-too-large = { $name } 超過 { $size } MB
composer-attach-too-large-together = 附件的總大小不能超過 { $size } MB
composer-attach-too-large-to-send = 附件的總大小不能超過 { $size } MB。
composer-attach-unreadable = 無法讀取 { $name }：{ $error }
composer-attach-folder = { $name } 是資料夾，無法附加
composer-attach-not-a-file = { $name } 不是一般檔案，無法附加
composer-attach-problems = { $first }（還有 { $count } 個問題）

## What was sent and waits, at the top of the message box

composer-waiting-heading = 已傳送 { $count } 個提示詞
composer-waiting-cancel = 取消
composer-waiting-sending = 傳送中…
composer-waiting-until-done = 工作完成後傳送
composer-waiting-until-done-turn = 工作完成後傳送 · 會成為第 { $turn } 回合
composer-waiting-for-step = 目前的步驟結束後送達 · 無法取消
composer-waiting-until-step = 目前的步驟結束後送達
composer-waiting-for-answer = 你回應要求後送達
composer-waiting-to-join = 會加入前一個提示詞的工作

## Scheduled messages (src/schedule.rs, src/ui/scheduled.rs, src/ui/dialogs/schedule.rs)

composer-schedule = 排程訊息
composer-schedule-at = { $date } { $hour }:{ $minute }
composer-schedule-sending = 將於 { $time } 傳送（{ $left }）
composer-schedule-soon = 馬上
composer-schedule-in-minutes = { $count } 分鐘後
composer-schedule-in-hours = { $count } 小時後
composer-schedule-in-hours-minutes = { $hours } 小時 { $minutes } 分鐘後
composer-schedule-in-days = { $count } 天後
composer-schedule-in-days-hours = { $days } 天 { $hours } 小時後
composer-schedule-sends-note = { $sending }。即使關閉這個畫面，也會照常傳送。
composer-schedule-failed = { $time } 的訊息傳送失敗
composer-schedule-change = 變更
composer-schedule-cancel = 取消
composer-schedule-dismiss = 移除
composer-schedule-no-files = 無法排程有附件的訊息。請移除附件，或取消排程。
composer-schedule-no-goal = 無法排程目標。請關閉「目標」，或取消排程。
composer-schedule-past = 傳送時間已過。請重新選擇時間。
composer-schedule-not-kept = 無法排程。
composer-schedule-not-canceled = 無法取消。
composer-schedule-heading = 排程訊息
composer-schedule-edit-heading = 變更傳送時間
composer-schedule-time = 時間
composer-schedule-pick-later = 無法選擇過去的時間。
composer-schedule-confirm = 確定
composer-schedule-not-changed = 無法變更時間。

## The cards of what the agent asks, over the message box or in its place

composer-heading-of-turn = 第 { $turn } 回合 · { $heading }
composer-next-if-stopped = 如果不回答就停止，接著會處理你傳送的第一個提示詞
composer-next-if-denied = 如果拒絕，接著會處理你傳送的第一個提示詞

## A permission request

composer-permission-heading = 權限要求
composer-permission-input = 輸入
composer-permission-allow = 允許
composer-permission-always = 一律允許（{ $what }）
composer-permission-always-tip = 之後不再詢問，直接允許：{ $what }
composer-permission-deny = 拒絕
composer-permission-deny-claude = Claude 會停止工作，等待你的下一個提示詞
composer-permission-deny-agent = 告訴 { $agent } 你已拒絕，由 { $agent } 據此回應
composer-permission-old-daemon = 這台工作伺服器的 gasho-daemon 版本過舊，無法從 Gasho 回應。請在終端機或官方應用程式中回應。

## A question

composer-question-from = { $agent } 的問題
composer-question-many = 可以複選
composer-question-as-message = 無法從 Gasho 直接回答這個問題。你回答時，會先關閉終端機中的問題，再將你的回答當作下一則訊息傳送給 Claude。
composer-question-answered = 已回答 { $answered } / { $total } 題
composer-question-sent = 已傳送
composer-question-answer = 回答
composer-question-answer-all = 請回答所有問題
composer-question-stop = 不回答並停止
composer-question-stop-claude = 不回答問題，直接停止 Claude 的工作。Claude 會等待你的下一個提示詞。
composer-question-stop-agent = 不回答問題，直接交還給 { $agent }
composer-question-bubble = ✋ 提問

## A question to answer in the terminal

composer-terminal-badge = 在終端機中回答
composer-terminal-expired = 問題已逾時，無法再從 Gasho 回答。請在終端機中回答。
composer-terminal-undelivered = 這個問題沒有送達 Gasho，因此無法從這裡回答。請在終端機中回答。
composer-terminal-unanswerable = 這個問題已無法從 Gasho 回答。請在終端機中回答。
composer-terminal-attach = 在工作伺服器上執行這個指令，就能開啟這個工作階段的終端機（按 Ctrl+] 離開）。
composer-terminal-list = 在工作伺服器上執行這個指令，就能列出各工作階段的終端機。
composer-terminal-pick = 在清單中找到這個工作階段的資料夾（{ $folder }）所對應的名稱，再用 { $command } 開啟（按 Ctrl+] 離開）。
composer-terminal-pick-command = gasho-daemon attach <名稱>
composer-open-official-app = 在官方應用程式中開啟

## A plan to approve

composer-plan-heading = 核准計畫
composer-plan-question = { $agent } 已擬定計畫。要依照這個計畫進行嗎？
composer-plan-auto = 是，以 auto 模式進行
composer-plan-edits = 是，但每次編輯都要經過我核准
composer-plan-edits-tip = 每次編輯檔案時都會要求權限
composer-plan-revise = 說明要修改的地方
composer-plan-send = 傳送
composer-plan-stop = 停止
composer-plan-stop-tip = 不核准計畫，直接停止 Claude 的工作。Claude 會等待你的下一個提示詞。

## The work running in the background

composer-background-heading = 背景執行中
composer-background-show = 顯示在背景執行的項目
composer-background-hide = 隱藏在背景執行的項目
composer-background-stop = 停止
composer-background-stop-tip = 從 Claude Code 的任務清單中停止。Claude 會得知它已停止。
composer-background-stop-all = 全部停止
composer-background-stop-all-tip = 停止所有在背景執行的項目
composer-background-stopping = 停止中…

## A paused session coming back

composer-resuming = 正在恢復 { $agent }。
composer-not-resumed = 無法恢復：{ $error }
composer-resume-again = 重試
