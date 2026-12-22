# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### ホーム.

## The heading, and the tiles as they are moved

home-title = 首頁
home-server-count = { $count } 台工作伺服器
home-session-count = { $count } 個工作階段
home-new-session = 新工作階段
home-reset-order = 重設排列
home-reset-order-tip = 將方塊恢復成原本的順序
home-order-not-saved = 無法儲存方塊的順序。{ $error }
home-tile-move = 拖曳即可移動（也可以使用方向鍵）

## The numbers at the top

home-busy = 工作中
home-waiting = 等你回應
home-idle = 閒置
home-sent = 傳送的提示詞
home-tokens = Token
home-names-more = { $names } 和另外 { $count } 個
home-names-none = 無
home-last-day = 過去 24 小時
home-last-day-both = 過去 24 小時（Claude Code 和 Codex）
home-last-day-subagents = 過去 24 小時（包含子代理程式）
home-day-before = 與前一個 24 小時相比
home-time-range = { $from }–{ $to }
home-hour-range = { $from }:00–{ $to }:00

## The sessions

home-sessions = 工作階段
home-sessions-none = 還沒有從 Gasho 啟動的工作階段。
home-sessions-loading = 正在等待清單…
home-start-session = 啟動工作階段
home-show-less = 顯示較少
home-show-all = 顯示全部（{ $count }）
home-queued = { $count } 則待傳送
home-session-tokens = { $total } token
home-session-tokens-with = 這個工作階段到目前為止使用的 token（包含子代理程式）
home-session-tokens-without = 這個工作階段到目前為止使用的 token（不含子代理程式）
home-cost = ${ $cost }
home-needs-permission = 權限要求
home-needs-answer = 等你回答
home-waits-for-answer = 等你回答問題
home-waits-for-plan = 等你核准計畫
home-waits = 等你回應

## The notifications

home-notifications = 通知
home-notifications-count = （{ $count }）
home-notifications-spread = 顯示全部
home-notifications-stack = 堆疊
home-notifications-read = 全部標為已讀
home-notifications-none = 沒有新通知

## The tokens

home-breakdown = Token 明細（過去 24 小時）
home-breakdown-none = 過去 24 小時沒有使用 token。
home-tokens-input = 輸入
home-tokens-output = 輸出
home-tokens-cache-write = 寫入快取
home-tokens-cache-read = 讀取快取
home-tokens-cache-read-note = 「讀取快取」是每次重新讀取先前對話的用量。
home-heatmap = Token 熱度圖
home-heatmap-loading = 載入中…
home-heatmap-none = 還沒有使用 token。從 Gasho 啟動的工作階段使用後，這裡會顯示每天的用量。
home-heatmap-outdated = 沒有會傳送每日 token 數的 gasho-daemon。更新 gasho-daemon 後，就會顯示在這裡。
home-heatmap-note = 以日本時間劃分每一天。包含子代理程式。
home-heatmap-note-both = 以日本時間劃分每一天。Claude Code 包含子代理程式，Codex 則不包含。

## A heatmap, of the tokens or of what an agent's reply counts (src/ui/heatmap.rs)

home-heatmap-unit = token
home-heatmap-less = 少
home-heatmap-more = 多
home-heatmap-best = 最多：{ $date } ·{ " " }
home-heatmap-year = 過去一年共 { $total } { $unit }
home-heatmap-months = 過去 { $count } 個月共 { $total } { $unit }
home-heatmap-weeks = 過去 { $count } 週共 { $total } { $unit }

## What was done, in the latest operations (src/dashboard.rs)

home-did-send-files = 已傳送 { $count } 個檔案
home-did-send-prompt = 已傳送提示詞
home-did-what = { $did }：{ $what }
home-did-allow = 已允許
home-did-allow-always = 已設為一律允許
home-did-deny = 已拒絕
home-did-answer = 已回答問題
home-did-approve = 已核准計畫
home-did-revise = 已要求修改計畫
home-did-answer-permission = 已回應權限要求
home-did-stop-at-question = 未回答問題就停止
home-did-stop-at-plan = 未核准計畫就停止
home-did-screen = 螢幕操作
home-did-screen-times = { $count } 次螢幕操作
home-did-screen-times-on = { $count } 次螢幕操作 · { $device }
home-did-screen-times-on-others = { $count } 次螢幕操作 · { $device } 等
home-did-enable-plugin = 已啟用外掛程式
home-did-disable-plugin = 已停用外掛程式
home-did-move-plugin = 已變更執行外掛程式的工作伺服器
home-did-set-plugin = 已變更外掛程式設定
home-did-add-plugin = 已新增外掛程式
home-did-update-plugin = 已更新外掛程式
home-did-remove-plugin = 已移除外掛程式
home-did-update-daemon = 已更新 gasho-daemon
home-did-open-terminal = 已開啟終端機
home-did-close-terminal = 已關閉終端機
home-did-end-terminal = 已結束終端機
home-did-create-folder = 已建立資料夾
home-did-start = 已啟動
home-did-trust-and-start = 已信任並啟動
home-did-clone = 已 clone
home-did-add-repo = 已新增存放庫
home-did-remove-repo = 已移除存放庫
home-did-create-file = 已建立檔案
home-did-save-file = 已儲存檔案
home-did-interrupt = 已停止工作
home-did-stop-task = 已停止背景任務
home-did-stop-tasks = 已停止所有背景任務
home-did-rename = 已重新命名
home-did-rename-unnamed = 已重新命名工作階段
home-did-fork = 已分叉
home-did-fork-unnamed = 已分叉工作階段
home-did-delete = 已刪除
home-did-delete-unnamed = 已刪除工作階段
home-did-pin = 已釘選分頁
home-did-unpin = 已取消釘選分頁
home-did-end-outside = 已結束 Gasho 以外的對話
home-did-delete-worktree = 已刪除 worktree
home-did-delete-worktree-force = 已刪除 worktree（並捨棄變更）
home-operations = 最近的操作
home-operations-none = 還沒有操作。
home-operation-of-plugin = 外掛程式
home-operation-of-ended = 已結束的工作階段

## The working servers

home-machines = 工作伺服器
home-machines-none = 沒有已註冊的工作伺服器。
home-machine-sessions = { $count } 個工作階段
home-machine-can-update = { $facts }（可更新）
home-machine-offline = 離線 · 上次連線：{ $when }

## The memory

home-memory = 記憶體
home-memory-caution = 注意
home-memory-warning = 警告
home-memory-unsupported = 不支援
