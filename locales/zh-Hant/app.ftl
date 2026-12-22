# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The app as a whole: connecting, registering, launching, the command palette, errors.

## Desktop notifications (src/notify.rs)

app-notification-done = { $session } 已完成回覆
app-notification-error = { $session } 因錯誤而停止
app-notification-question = { $session } 有問題要問你
app-notification-plan = { $session } 在等你核准計畫
app-notification-permission = { $session } 在等你回應權限要求
app-notification-idle = { $session } 可以輸入了
app-notification-open = 開啟

## Before the connection (src/ui/auth.rs)

app-connecting = 正在連線到 gasho-hub…
app-connect-failed = 無法連線到 gasho-hub
app-connect-failed-note = 請檢查伺服器的 URL，然後重新連線。
app-server-url = 伺服器 URL
app-reconnect = 重新連線
app-register-again = 重新註冊
app-register-title = 註冊這台裝置
app-register-note = 若要使用 Gasho，請用註冊代碼註冊這台裝置。
app-registration-code = 註冊代碼
app-device-name = 這台裝置的名稱
app-code-how = 可以用下列任一種方式取得註冊代碼。代碼在 10 分鐘內有效，而且只能使用一次。
app-code-by-command = 在 Gasho 伺服器上執行 { $command }
app-code-by-device = 在已註冊的裝置上，開啟 Gasho 的「裝置」畫面
app-connects-to = 伺服器：{ $url }
app-change-server = 變更

## Over the page: the app and the Gasho server do not go together (src/ui/pages.rs)

app-hub-outdated = Gasho 伺服器（gasho-hub）的版本比這個應用程式舊，部分功能無法正常運作。請在「裝置」畫面更新 Gasho 伺服器。
app-outdated = GPUI 應用程式（gasho-gpui）的版本比 Gasho 伺服器舊，部分功能無法正常運作。請更新 GPUI 應用程式。
app-open-devices = 開啟「裝置」畫面
app-open-releases = 開啟 GPUI 應用程式的發行頁面

## A worktree's page, and a session's that is not shown (src/ui/pages.rs)

app-home = 首頁
app-worktree-not-listed = 這個 worktree 不在側邊欄中。
app-worktree-empty = 這個 worktree 沒有工作階段。你可以按分頁右側的 + 啟動新的工作階段，或從左側的記錄重新開啟過去的對話。
app-worktree-of-registered = 這是你新增的存放庫的 worktree，因此只要 Git 仍列出它，就會留在側邊欄中。
app-worktree-of-registered-named = 這是你新增的存放庫（{ $repo }）的 worktree，因此只要 Git 仍列出它，就會留在側邊欄中。
app-worktree-forget = 從側邊欄移除
app-session-starting = 正在啟動工作階段。很快就會顯示。
app-session-not-gasho = 這個工作階段不是從 Gasho 啟動的，因此不顯示。
app-session-missing = 找不到這個工作階段。它可能已結束，或這台工作伺服器上的 gasho-daemon 未連線。
app-session-missing-on = 找不到這個工作階段。它可能已結束，或 { $server } 上的 gasho-daemon 未連線。

## The command palette (src/ui/palette.rs, src/ui/mod.rs)

app-palette-search = 搜尋 worktree、工作階段和操作
app-palette-none = 沒有符合「{ $query }」的項目
app-palette-move = 移動
app-palette-run = 執行
app-palette-toggle = 開啟或關閉
app-palette-actions = 操作
app-palette-pages = 頁面
app-palette-worktrees = worktree
app-palette-sessions = 工作階段
app-palette-open-sidebar = 展開側邊欄
app-palette-fold-sidebar = 收合側邊欄
app-palette-next = 前往下一個 worktree
app-palette-no-next = 這是側邊欄中的最後一個 worktree。
app-palette-previous = 前往上一個 worktree
app-palette-no-previous = 這是側邊欄中的第一個 worktree。
app-palette-delete-session = 刪除開啟中的工作階段…
app-palette-no-session = 開啟工作階段時才能使用。
app-palette-new-session = 新工作階段…
app-palette-repos = 新增或移除存放庫…
app-palette-clone = Clone 存放庫…
app-palette-settings = 設定
app-palette-accounts = 帳號
app-palette-branch = 分支 { $branch }
app-palette-folder = 資料夾 { $folder }

## The fields made with the window (src/ui/mod.rs): what each says while it is empty

app-new-name = 新名稱
app-new-heading-name = 新分組的名稱
app-heading-name = 分組名稱
app-filter-conversations = 依提示詞或第一行篩選
app-search-settings = 搜尋設定
app-login-code = 代碼
app-api-name = 例如：公司內部的推論伺服器
app-reaction-name = 例如：epic-review
app-folder-name = 例如：my-workspace
app-clone-repo = owner/name 或 GitHub 的 URL
app-clone-folder = 留空則使用存放庫的名稱
app-other-answer = 其他（用自己的話回答）
app-plan-feedback = 寫下要修改的地方，Claude 會重新擬定計畫
app-screen-feedback = 告訴 { $agent } 拒絕的原因，或希望它改做什麼（選填）

## Starting a session (src/launch.rs, src/ui/mod.rs)

app-agent-needs-model = 若要使用，請在 { $server } 的 ~/.qwen/ 中設定模型和 API 金鑰。
app-agent-needs-login = 若要使用，請在 { $server } 上執行 { $command }。
app-agent-not-checked = 無法確認 { $server } 上 { $agent } 的狀態。
app-launch-tip = { $action }：{ $agent }（按右鍵或長按可選擇代理程式）
app-no-server-launches = 沒有可以啟動工作階段的工作伺服器。
app-folder-missing = 請輸入資料夾。
app-launched = 已啟動
app-launched-warning = 已啟動（{ $warning }）
app-launch-failed = 無法啟動
app-launch-failed-why = 無法啟動：{ $error }
app-not-launched = 無法啟動。
app-not-launched-in = 「{ $worktree }」的新工作階段：{ $why }
app-unknown-reason = 原因不明
app-register-folder-in-panel = 你可以從側邊欄的「新增存放庫」新增這個資料夾。
app-register-folder-in-menu = 你可以從篩選選單的「新增或移除存放庫…」新增這個資料夾。

## The open session (src/ui/mod.rs)

app-result-lost = 連線已中斷，無法確認結果。如果沒有送達，請再傳送一次。
app-refused = gasho-hub 未接受：{ $error }
app-send-failed = 無法傳送
app-send-failed-why = 無法傳送：{ $error }
app-not-sent = 無法傳送。
app-sent-unknown = 與 Gasho 伺服器的連線已中斷，你的提示詞可能沒有傳送出去。在 Claude 工作時送達的提示詞，會等工作完成後才出現在對話中。如果沒有出現，請放回輸入框，再傳送一次。
app-sent-unknown-unread = 與 Gasho 伺服器的連線已中斷，你的提示詞可能沒有傳送出去。在 Claude 工作時送達的提示詞，會等工作完成後才出現在對話中。向上捲動，即可載入連線中斷期間的對話。如果那裡也沒有，請放回輸入框，再傳送一次。
app-hub-connection-lost = 與 gasho-hub 的連線已中斷。
app-resume-unknown = 連線已中斷，工作階段可能沒有恢復。
app-stopped = 已中斷
app-stop-failed = 無法中斷
app-task-not-stopped = 無法停止。
app-task-stop-failed = 無法停止
app-not-answered = 無法傳送回答。
app-cancel-failed = 無法取消
app-background-not-kept = 無法儲存背景清單的展開狀態。{ $error }
app-skills-outdated = 這台工作伺服器的 gasho-daemon 版本過舊，無法列出建議的技能。請更新 gasho-daemon。
app-skills-failed = 無法載入技能：{ $error }
app-skills-not-loaded = 原因不明
app-skills-loading = 正在載入技能…

## Files attached and saved (src/ui/mod.rs)

app-attach-unavailable = 無法在這個工作階段中附加檔案。
app-attach-remove = 無法在這個工作階段中附加檔案。請移除附件。
app-attach-pick = 選擇要附加的檔案
app-attach-pick-failed = 無法開啟檔案選擇視窗：{ $error }
app-save-where-failed = 無法開啟儲存視窗：{ $error }
app-file-saved = 已儲存：{ $path }
app-file-not-saved = 無法儲存：{ $error }

## Past conversations (src/ui/mod.rs)

app-history-not-loaded = 無法載入過去的對話。
app-history-not-reopened = 無法重新開啟對話。
app-history-read-failed = 無法載入記錄。{ $error }
app-history-resume-failed = 無法恢復。{ $error }

## Told over the page (src/ui/mod.rs)

app-log-out-failed = 無法登出：{ $error }
app-not-marked-read = 無法標為已讀：{ $error }
app-worktree-not-moved = 無法移動「{ $worktree }」（{ $reason }）。
app-sidebar-not-kept = 無法儲存側邊欄的狀態。{ $error }

## An agent on a working server (src/state.rs)

app-agent-available = 可以使用
app-agent-logged-out = 未登入
app-agent-unknown = 無法確認狀態
app-agy-missing = 找不到 agy（請放到 PATH 中，或用 GASHO_AGY_BIN 指定）
app-agy-hub-outdated = 將 Gasho 伺服器更新到 { $version } 以上的版本即可使用

## The card of an issue or a pull request of GitHub (src/github_refs.rs)

app-ref-open = 開啟中
app-ref-draft = 草稿
app-ref-done = 已完成
app-ref-not-planned = 不處理
app-ref-merged = 已合併
app-ref-closed = 已關閉
app-ref-issue-opened = 於 { $date } 建立
app-ref-pr-opened = 於 { $date } 開啟
app-ref-pr-merged = · 於 { $date } 關閉
app-ref-files = { $count } 個檔案
app-ref-no-changes = 沒有變更
app-ref-sub-issues = sub-issue { $done }/{ $total }
app-ref-no-sub-issues = 沒有 sub-issue
app-ref-comments = { $count } 則留言
app-ref-closed-on = 於 { $date } 關閉
app-ref-missing = 找不到 #{ $number }
app-ref-failed = 無法從 GitHub 載入
app-ref-gh-logged-out = 這台機器上的 gh 尚未登入。在終端機中執行 gh auth login 後就會顯示。
app-ref-rate-limit = 已達到 API 的上限。請稍後再試。
app-ref-gh-missing = 這台機器尚未安裝 gh。

## Small parts

app-resize-tip = 拖曳以調整寬度（按兩下可重設）
app-undo = 復原
app-badge = { $count } 個工作階段在等你回應
app-desktop-comment = { $name } 的原生應用程式

## Errors of the settings file (src/config.rs, src/session.rs)

app-config-no-place = 無法決定設定檔的位置（請設定 { $variable }）
app-config-failed = 無法讀寫設定檔：{ $error }

## Errors of gasho-hub's answers (src/hub.rs)

app-hub-unauthorized = 這台裝置的註冊已失效。請重新註冊。
app-hub-too-old = 這個 gasho-hub 的版本過舊。它的通訊協定是 { $protocol }，而這個應用程式支援 { $from }–{ $to }。
app-hub-too-new = 這個 GPUI 應用程式的版本過舊。gasho-hub 的通訊協定是 { $protocol }，而這個應用程式支援 { $from }–{ $to }。
app-hub-url = URL 必須以 http:// 或 https:// 開頭：{ $url }
app-hub-not-there = { $url } 沒有傳回 gasho-hub 的回應（{ $why }）。{ $then }
app-hub-not-where-told = { $url } 所指向的 { $hub } 沒有傳回 gasho-hub 的回應（{ $why }）
app-hub-no-answer = 無法連線：{ $error }
app-hub-unreachable = 無法連線到 gasho-hub：{ $error }
app-hub-status = { $what } 傳回 { $status }
app-hub-status-why = gasho-hub 傳回 { $status }：{ $why }
app-hub-odd-answer = { $path } 的回應不是 gasho-hub 的格式
app-hub-not-ok = { $path } 傳回 ok: false
app-hub-path-unread = 無法讀取 { $path }：{ $error }
app-hub-not-json = { $path } 的回應不是包含 { "{" }"hub"{ "}" } 的 JSON
app-hub-not-url = { $path } 中的 hub 不是 URL：{ $value }
app-hub-no-cookie = gasho-hub 的回應中沒有 gasho_device Cookie
app-hub-answer-unread = 無法讀取回應：{ $error }
app-hub-file-unread = 無法讀取檔案（{ $status }）
app-hub-file-unread-why = 無法讀取檔案（{ $status }）：{ $why }
app-hub-file-cut = 無法讀取完整的檔案：{ $error }
app-hub-file-too-large = 檔案太大（上限 { $limit } MiB）
app-hub-image-failed = 無法讀取圖片：{ $error }
app-hub-image-unread = 無法讀取圖片（{ $status }）
app-hub-download-failed = 無法下載檔案（{ $status }）
app-hub-download-failed-why = 無法下載檔案（{ $status }）：{ $why }
app-hub-save-cut = 無法儲存完整的檔案：{ $error }
app-hub-save-not-placed = 無法將檔案放到儲存位置：{ $error }
app-hub-no-temporary = 無法建立暫存檔
app-hub-no-temporary-why = 無法建立暫存檔：{ $error }

## Errors of the connection to gasho-hub (src/ws.rs)

app-ws-url = 無法連線到 { $url }：{ $error }
app-ws-cookie = 無法將已儲存的權杖放入 Cookie
app-ws-no-wait = 無法建立等待 WebSocket 的機制：{ $error }
app-ws-no-thread = 無法啟動 WebSocket 的執行緒：{ $error }
app-ws-over = 與 gasho-hub 的連線已關閉
app-ws-handshake = 交握逾時
app-ws-ping = gasho-hub 沒有回應 ping
app-ws-closed = gasho-hub 關閉了連線
app-ws-closed-code = gasho-hub 關閉了連線（{ $code }）
app-ws-closed-why = gasho-hub 關閉了連線（{ $code }：{ $reason }）
app-ws-kind = 無法等待這種連線
app-ws-address = 找不到 { $host } 的位址
