# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The conversation (src/ui/detail.rs, src/ui/markdown_view.rs).

conversation-tools = { $count } 次工具呼叫
conversation-tool-input = 輸入
conversation-tool-result = 結果（{ $count } 個字元）
conversation-tool-error = 錯誤（{ $count } 個字元）
conversation-tool-result-label = 結果
conversation-tool-no-result = （尚無結果）
conversation-tool-no-output = （沒有輸出）
conversation-tool-failed = 錯誤
conversation-tools-failed = { $count } 個錯誤
conversation-subagent = 子代理程式
conversation-copy = 複製
conversation-copied = 已複製

## Reading the conversation (src/ui/session_pages.rs too)

conversation-offline = 工作伺服器「{ $server }」目前離線。恢復連線後，就會載入其餘內容。
conversation-not-loaded = 無法載入對話：{ $error }
conversation-empty = 還沒有訊息
conversation-loading-older = 正在載入先前的訊息…

## Lines of the conversation

conversation-unreadable = 無法顯示這一行
conversation-interrupted = 已中斷
conversation-summarized = 已摘要對話內容
conversation-link-disabled = 為了安全，已停用連結

## What the person sent

conversation-sent = 你傳送的訊息
conversation-image = 圖片
conversation-pending-command = 等待執行（工作完成後執行）
conversation-pending-running = 執行中…
conversation-pending-message = 等待傳送（工作完成後傳送）
conversation-pending-step = 等待傳送（目前的步驟結束後送達）

## Files and images

conversation-press-to-show = { $name }（按一下即可檢視）
conversation-press-to-save = { $name }（按一下即可儲存）
conversation-press-to-enlarge = { $name }（按一下即可放大）
conversation-files-offline = 工作伺服器目前離線，無法儲存檔案。
conversation-media-offline = 工作伺服器目前離線，無法顯示圖片和影片。
conversation-media-files-offline = 工作伺服器目前離線，無法顯示圖片和影片，也無法儲存檔案。
conversation-files-not-sent = 無法傳送：{ $error }
conversation-no-reason = （沒有記錄原因）
conversation-image-named = 圖片：{ $name }
conversation-image-unsupported = { $name }：無法顯示這種格式（{ $type }）
conversation-image-missing = { $name }：無法顯示（檔案可能已被刪除或移動）
conversation-type-unknown = 類型不明

## An image over the whole window

conversation-viewer-previous = 上一張（←）
conversation-viewer-next = 下一張（→）
conversation-viewer-unsupported = 無法顯示這種格式（{ $type }）
conversation-viewer-missing = 無法顯示（檔案可能已被刪除或移動）
conversation-viewer-unreadable = 無法讀取圖片。檔案可能已經不在，或工作伺服器未連線。
conversation-viewer-scale = 縮放比例
conversation-viewer-fit = 顯示全圖
conversation-viewer-fit-tip = 縮放到能看見整張圖片的大小
conversation-subtasks = 指派的工作
conversation-subtask-open = 開啟
conversation-subtask-stop = 停止
conversation-subtask-stopping = 停止中…
conversation-subtask-stop-tip = 中斷這項工作。對話會保留，之後仍可開啟
conversation-subtask-not-stopped = 無法停止
conversation-subtask-full = 以全螢幕開啟
conversation-subtasks-given = 已分派 { $count } 項工作
conversation-subtask-working = 工作中
conversation-subtask-done = 已完成
conversation-subtask-stopped = 已停止
conversation-subtask-unfinished = 未完成
conversation-subtask-not-started = 無法啟動：{ $error }
conversation-subtasks-used = 指派到工作的代理程式
conversation-subtasks-more = 還有 { $count } 個
