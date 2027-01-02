# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 設定 (src/ui/settings.rs, src/ui/settings/nav.rs).

## The list of the settings (src/ui/settings/nav.rs)

settings-title = 設定
settings-none-found = 沒有符合的設定。
settings-agents-heading = 新工作階段的預設值
settings-agents = 代理程式

## 一般

settings-general = 一般
settings-general-value-on = 用 Ctrl+Enter 傳送：開啟
settings-general-value-off = 用 Ctrl+Enter 傳送：關閉
settings-general-words = 用 Ctrl+Enter 傳送 Enter 換行 送出 Return

settings-ctrl-enter-send = 用 Ctrl+Enter 傳送
settings-ctrl-enter-send-description = 開啟時，在輸入框中按 Enter 會換行，按 Ctrl+Enter（macOS 為 ⌘+Enter）會傳送。關閉時，按 Enter 會傳送，按 Shift+Enter 會換行。這項設定僅適用於這台裝置。
settings-ctrl-enter-send-not-saved = 無法儲存傳送方式。{ $error }

## 表示

settings-display = 顯示
settings-display-value = 對話文字 { $size }px
settings-display-words = 對話文字大小 字型 範例 重設為預設值

settings-theme = 佈景主題
settings-theme-description = 整個畫面的配色。選擇佈景主題之前，會使用已啟用的佈景主題外掛程式的配色。這項設定僅適用於這台裝置。
settings-theme-gasho = Gasho（預設）
settings-theme-light = 淺色
settings-theme-not-saved = 無法儲存佈景主題。{ $error }
settings-theme-plugin-note = 可以在「設定」的「顯示」中選擇佈景主題。
settings-theme-words = 佈景主題 主題 配色 色彩 顏色

settings-island-header = 將標頭顯示為 Dynamic Island
settings-island-header-description = 工作階段畫面的標頭會以 Dynamic Island 的形式浮在對話上方。平時會收合，將指標移到上面時展開。這項設定僅適用於這台裝置。
settings-island-header-not-saved = 無法儲存標頭的設定。{ $error }

settings-text-size = 對話文字大小
settings-text-size-description = 工作階段畫面中對話的文字。輸入框的文字不會改變。這項設定僅適用於這台裝置。
settings-text-size-description-plugins = 工作階段畫面中對話的文字，以及外掛程式畫面中閱讀的文字。輸入框和按鈕的文字不會改變。這項設定僅適用於這台裝置。
settings-text-size-standard = （預設）
settings-text-size-reset = 重設為預設值
settings-text-size-smaller = 縮小
settings-text-size-larger = 放大
settings-text-size-sample = 範例
settings-text-size-not-saved = 無法儲存文字大小。{ $error }

settings-sample-request = 登入按鈕有時候按不下去。幫我找出原因並修好
settings-sample-cause = 原因出在停用按鈕的條件。電子郵件地址前後有**空格**時，會被判定為格式不正確。
settings-sample-trimmed = 已改成先去掉前後的空格再判斷
settings-sample-tested = 已新增一個 `LoginForm` 的測試

## The 「i」 beside a title (src/ui/info_tip.rs), of the other screens too

settings-about = 「{ $title }」的說明

## 通知

settings-notifications = 通知
settings-notifications-on = 開啟 · { $count } 種
settings-notifications-off = 關閉
settings-notifications-words = 鈴鐺 桌面通知 在這台裝置上通知 首頁的通知 已完成 等你回應 可以輸入 錯誤

settings-notify = 在這台裝置上通知
settings-notify-description = Gasho 執行時，系統通知只會顯示工作階段的名稱和通知的種類，不會顯示對話的內容。Gasho 顯示在最上層時，不會在這台裝置上通知。這項設定僅適用於這台裝置。
settings-notify-choose = 開啟後，就能選擇要通知的種類。
settings-notify-not-saved = 無法儲存通知設定。{ $error }
settings-notify-not-shown = 無法在這台裝置上顯示通知：{ $why }

settings-home-notify = 首頁的通知
settings-home-notify-description = 決定要在首頁的通知清單、「首頁」旁的數字，以及側邊欄和分頁的鈴鐺顯示哪些種類。關閉的種類仍會保留通知。這台裝置會收到哪些通知，由「在這台裝置上通知」決定。這項設定在所有裝置上都相同。

settings-notify-done = 已完成
settings-notify-done-note = 代理程式完成回覆時
settings-notify-permission = 等你回應
settings-notify-permission-note = 有權限要求、問題或計畫需要你回應時
settings-notify-idle = 可以輸入
settings-notify-idle-note = 回覆之後有一段時間沒有輸入時
settings-notify-error = 錯誤
settings-notify-error-note = 工作階段因錯誤而停止時

## The agents' defaults

settings-agent-default = { $agent } 的預設
settings-no-effort = 沒有 Effort
settings-claude-words = 預設代理程式 預設模型 預設 Effort Opus Fable Sonnet Haiku
settings-agent-words = 預設代理程式 模型 Effort
settings-qwen-words = 預設代理程式 模型 Effort 不思考
settings-defaults-words = 預設代理程式 模型 Effort 價格

settings-default-agent = 設為預設代理程式
settings-default-agent-claude = 「+」會啟動 Claude Code。將其他代理程式設為預設時，這個選項就會關閉。這項設定在所有裝置上都相同。
settings-default-agent-other = 「+」會啟動 { $agent }；在無法使用 { $agent } 的工作伺服器上，則會啟動 Claude Code。關閉這個選項，就會恢復成 Claude Code。這項設定在所有裝置上都相同。
settings-defaults-agent = 預設代理程式
settings-defaults-agent-description = 「+」會啟動的代理程式。在無法使用所選代理程式的工作伺服器上，則會啟動 Claude Code。這項設定在所有裝置上都相同。
settings-defaults-claude-description = 新的 Claude Code 工作階段（從畫面、外掛程式或 gasho-daemon session launch 啟動）使用的模型和 Effort。如果模型沒有這個 Effort，會以該模型最接近的 Effort 啟動。啟動後，可以在輸入框中只切換該工作階段的模型和 Effort。重新開啟或分叉工作階段時，不會使用這項設定。這項設定在所有裝置上都相同。
settings-defaults-pick-model = 選擇模型
settings-defaults-models = { $agent } 的模型
settings-defaults-price = 輸入 ${ $input } · 輸出 ${ $output }
settings-defaults-model-missing = { $model }：{ $why }。

settings-claude-model-description = 新的 Claude Code 工作階段（從畫面、外掛程式或 gasho-daemon session launch 啟動）使用的模型。啟動後，可以在輸入框中只切換該工作階段的模型。重新開啟或分叉工作階段時，不會使用這項設定。這項設定在所有裝置上都相同。
settings-claude-effort-description = 新的 Claude Code 工作階段使用的 Effort。如果模型沒有這個 Effort，會以該模型最接近的 Effort 啟動。重新開啟或分叉工作階段時，不會使用這項設定。這項設定在所有裝置上都相同。
settings-agent-model-description = 新的 { $agent } 工作階段（從畫面、外掛程式或 gasho-daemon session launch 啟動）使用的模型和 Effort。如果工作伺服器上的 { $agent } 沒有這個模型或 Effort，啟動時就不會使用，並在畫面上告知。重新開啟或分叉工作階段時，不會使用這項設定。這項設定在所有裝置上都相同。
settings-agent-model-description-near = 新的 { $agent } 工作階段（從畫面、外掛程式或 gasho-daemon session launch 啟動）使用的模型和 Effort。如果工作伺服器上的 { $agent } 沒有這個模型，啟動時就不會使用。如果模型沒有這個 Effort，則會使用最接近的 Effort。兩種情況都會在畫面上告知。重新開啟或分叉工作階段時，不會使用這項設定。這項設定在所有裝置上都相同。

settings-model-own = 沿用工作伺服器上 { $agent } 的設定
settings-model-not-listed = 不在清單中
settings-model-not-anywhere = 不在任何工作伺服器的清單中
settings-model-not-on-pro = Pro 方案無法使用
settings-more-models = 其他模型
settings-no-fable-on-pro = 使用 Pro 方案的工作伺服器無法使用 Fable。即使預設模型是 Fable，也會以 Claude Code 的預設模型啟動。
settings-no-models-yet = 開啟 { $agent } 工作階段後，就能在這裡選擇 { $agent } 的模型。

settings-claude-effort-own = 沿用工作伺服器上 Claude Code 的設定（effortLevel）啟動。
settings-agent-effort-own = 沿用 { $agent } 的設定啟動。
settings-model-without-effort = { $model } 沒有 Effort 等級。
settings-effort-none = 不思考
settings-effort-none-note = 不經思考就回答
settings-effort-minimal-note = 幾乎不思考就回答
settings-effort-ultra-note = 思考得最仔細，並自動拆分工作進行

settings-default-model-gone = 預設模型「{ $model }」不在任何工作伺服器的 { $agent } 清單中。工作階段會改用 { $agent } 本身的預設模型啟動。
settings-default-effort-without = { $model } 沒有 Effort 等級。工作階段啟動時不會使用預設 Effort「{ $effort }」。
settings-default-effort-near = { $model } 沒有預設 Effort「{ $effort }」。工作階段會以最接近的 Effort 啟動。
settings-default-effort-not-on-model = 預設 Effort「{ $effort }」無法用於 { $model }。工作階段會改用 { $agent } 本身的預設 Effort 啟動。
settings-default-effort-not-on-any = 預設 Effort「{ $effort }」無法用於 { $agent } 的任何模型。工作階段會改用 { $agent } 本身的預設 Effort 啟動。

## サイドバー

settings-sidebar = 側邊欄
settings-sidebar-value-no-headings = 沒有 worktree 分組
settings-sidebar-value-headings = { $count } 個 worktree 分組
settings-sidebar-value-items = { $count } 個項目 · 已隱藏 { $hidden } 個
settings-sidebar-words = worktree 分組 自訂狀態 側邊欄項目 調整順序 更多工具 恢復原本的順序

settings-item-look = 側邊欄項目的顯示方式
settings-item-look-description = 側邊欄上方從「首頁」到「設定」各個項目的顯示方式。這項設定僅適用於這台裝置。
settings-item-look-names = 顯示名稱
settings-item-look-standard = （預設）
settings-item-look-tiles = 只顯示圖示
settings-item-look-not-saved = 無法儲存側邊欄項目的顯示方式。{ $error }
settings-item-look-words = 側邊欄項目的顯示方式 顯示名稱 只顯示圖示 圖磚

settings-items = 側邊欄項目
settings-items-description = 拖曳或使用 ↑↓ 調整順序。關閉外掛程式新增的項目後，它就會從側邊欄隱藏；你仍可從「設定」上方的「更多工具」開啟。這項設定在所有裝置上都相同。
settings-items-reset = 恢復原本的順序
settings-items-drag = 拖曳以調整順序
settings-items-show = 在側邊欄顯示「{ $item }」
settings-items-of-gasho = Gasho 的項目
settings-items-of-plugin = { $plugin } 外掛程式
settings-items-of-plugin-hidden = { $plugin } 外掛程式 · 在「更多工具」中
settings-items-more = 更多工具
settings-items-more-holds = 包含 { $count } 個隱藏的項目。永遠在「設定」上方
settings-items-more-empty = 只在有隱藏的項目時顯示
settings-items-last = 永遠在最後

settings-headings = worktree 分組
settings-headings-description = 側邊欄的分組方式設為「自訂狀態」時使用的 worktree 分組。在側邊欄 worktree 清單的 ▤ 選單中，將分組方式設為「自訂狀態」，就會依這個順序顯示分組。將 worktree 拖曳到分組上，就會歸入該分組。沒有歸入任何分組的 worktree，以及原本的分組已刪除的 worktree，會列在最後的「其他」。所有裝置上的分組和其中的 worktree 都相同。
settings-headings-count = { $count } 個分組
settings-headings-none = 還沒有分組。所有 worktree 都會列在「其他」。
settings-headings-add = 新增分組
settings-headings-delete = 刪除
settings-headings-too-long = 分組名稱最多 { $max } 個字元。
settings-move-up = 上移
settings-move-down = 下移

## プラグイン

settings-plugins = 外掛程式
settings-plugins-words = 外掛程式設定
settings-orchestration-words = 協調者 各角色的模型 候選 Effort 新增角色 剩餘用量不多時 上限 模型的特點 重設為預設值

## バージョン

settings-versions = 版本
settings-versions-words = 版本 gasho-hub gasho-daemon gasho-gpui 外掛程式 API 複製 更新
settings-versions-hub = Gasho 伺服器（gasho-hub）
settings-versions-build = 應用程式組建
settings-versions-plugin-api = 外掛程式 API
settings-versions-daemon = gasho-daemon（{ $name }）
settings-versions-plugin-api-of = 外掛程式 API { $version }
settings-versions-line = { $version }（{ $details }）
settings-versions-copy = 複製版本
settings-versions-copied = 已複製
settings-versions-update = 可更新到 { $version }
settings-versions-newer = 已推出 { $version }
settings-versions-open-updates = 開啟「裝置」畫面中的更新

## ログ

settings-logs = 記錄檔
settings-logs-words = 執行記錄 日誌 錯誤 警告 匯出
settings-logs-source = 要讀取的記錄檔
settings-logs-level = 層級
settings-logs-level-all = 所有層級
settings-logs-level-info = 資訊以上
settings-logs-level-warn = 警告以上
settings-logs-level-error = 僅錯誤
settings-logs-since = 開始日期
settings-logs-since-all = 從最早開始
settings-logs-since-day = 開始：{ $day }
settings-logs-until = 結束日期
settings-logs-until-all = 到最新為止
settings-logs-until-day = 截至：{ $day }
settings-logs-search = 以字詞篩選
settings-logs-refresh = 重新整理
settings-logs-export = 匯出
settings-logs-offline = 未連線，無法讀取記錄檔。
settings-logs-outdated = 更新下列程式後即可讀取：{ $programs }
settings-logs-off = 目前設定為不保留記錄檔。
settings-logs-unreadable = 無法讀取記錄檔。
settings-logs-no-answer = 沒有收到回應。
settings-logs-none = 沒有符合的行。
settings-logs-empty = 還沒有記錄檔。
settings-logs-end = 沒有更早的記錄了。
settings-logs-searched = 到這裡為止沒有符合的行。
settings-logs-search-on = 繼續尋找
settings-logs-skipped = 無法讀取的行：{ $count }
settings-logs-saved = 已儲存：{ $file }
settings-logs-not-saved = 無法儲存：{ $error }

## モニタ

settings-monitor = 監視器
settings-monitor-words = 硬體 監視器 CPU GPU 記憶體 磁碟 網路 負載 使用率
settings-monitor-every = 每 2 秒更新一次
settings-monitor-outdated = 更新 gasho-daemon 和 Gasho 伺服器後即可查看。
settings-monitor-outdated-direct = 更新 gasho-daemon 後即可查看。
settings-monitor-behind = 視窗在後方時，會暫停更新。
settings-monitor-stopped = 更新已停止。
settings-monitor-cores = { $count } 核心
settings-monitor-load = 負載 { $load }
settings-monitor-disk = 磁碟
settings-monitor-network = 網路
settings-monitor-read = 讀取 { $speed }
settings-monitor-written = 寫入 { $speed }
settings-monitor-received = 接收 { $speed }
settings-monitor-sent = 傳送 { $speed }
settings-monitor-speed = { $amount }/秒
settings-monitor-highest = 最高 { $speed }
settings-monitor-graph = 過去 5 分鐘：{ $values }
settings-monitor-range = { $low } 至 { $high }
settings-monitor-gpus-unreadable = 無法讀取 GPU 的數值
settings-monitor-no-gpu = 沒有 GPU
settings-monitor-gpu-driver = 無法使用 nvidia-smi，因此讀不到使用率
settings-monitor-gpu-permission = 沒有權限，因此讀不到使用率
settings-monitor-gpu-unsupported = 無法讀取這個 GPU 的使用率
settings-monitor-unreadable = 無法讀取
settings-monitor-disk-space-unreadable = 無法讀取已用空間
settings-monitor-disk-speed-unreadable = 無法讀取讀寫速度

## Errors

settings-file-missing = 找不到設定檔。
settings-not-saved = 無法儲存：{ $error }
settings-refused = 遭到 Gasho 伺服器拒絕。
settings-no-answer = 沒有收到回應。
