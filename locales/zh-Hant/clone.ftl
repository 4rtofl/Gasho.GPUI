# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Launching sessions, cloning and adding repositories.

## The form that starts a session

clone-launch-title = 啟動新的工作階段
clone-launch-note = 在工作伺服器上啟動工作階段。你可以從 Gasho 輸入。
clone-launch-note-claude = 在工作伺服器上啟動 { $command }。你可以從 Gasho 輸入，也可以從官方應用程式操作。
clone-launch-no-server = 沒有可以啟動工作階段的工作伺服器。需要一台已連線，而且能為工作階段開啟終端機的工作伺服器（請查看 gasho-daemon doctor 中關於終端機的項目）。
clone-launch-server = 工作伺服器
clone-launch-name = 名稱（選填）
clone-launch-name-claude = 名稱（選填，會顯示在官方應用程式中）
clone-launch-name-by-codex = 留空則由 Codex 命名
clone-launch-name-by-message = 留空則以第一則訊息命名
clone-launch-name-example = 例如：Bobert 調查
clone-launch-agent = 代理程式
clone-launch-account-default = { $name }（預設）
clone-launch-other-folder = 輸入其他資料夾…
clone-launch-folder-example = /home/rg/repos/…（絕對路徑）
clone-launch-folders-note = 清單中列出 Claude Code 信任的資料夾和它們的上層資料夾。如果 Claude Code 尚未信任某個資料夾，在那裡啟動前會先詢問你是否信任。
clone-launch-folders-note-old = 清單中列出 Claude Code 已信任的資料夾。若要使用其他資料夾，請先在終端機中到該資料夾啟動一次 claude，並選擇信任。
clone-launch-start = 啟動
clone-launch-starting = 啟動中…（最多 30 秒）
clone-launch-started = 工作階段已啟動。
clone-launch-open = 開啟工作階段

## Its tools: a new folder, and a clone, in the folder picked

clone-launch-tools-old = 將 { $server } 的 gasho-daemon 更新到 0.10.0 以上的版本，就能建立資料夾和 clone 存放庫。
clone-launch-new-folder = 新增資料夾
clone-launch-from-github = 從 GitHub clone
clone-launch-new-folder-name = 要在所選資料夾中建立的資料夾名稱
clone-launch-make = 建立
clone-launch-making = 建立中…
clone-launch-made = 已建立並選取資料夾
clone-launch-not-made = 無法建立資料夾。
clone-launch-repo = 存放庫（owner/name 或 GitHub 的 URL）
clone-launch-repo-example = 例如：owner/repo
clone-launch-clone-name = 資料夾名稱（選填，留空則使用存放庫的名稱）
clone-launch-clone-name-empty = 請輸入要 clone 到的資料夾名稱。
clone-launch-clone-note = 會用 { $server } 上的 GitHub CLI 執行 { $command }。gh 必須已登入。大型存放庫需要幾分鐘。
clone-launch-clone = Clone
clone-launch-cloning = 正在 clone…
clone-launch-cloned = 已 clone { $repo }
clone-launch-pick-made = 使用這個資料夾

## Claude Code's question whether to trust the folder

clone-trust-title = Claude Code 尚未信任這個資料夾
clone-trust-note = 信任後，Claude Code 就能讀取和寫入這個資料夾中的檔案，並執行指令。資料夾中的設定也會生效（例如 .claude/settings.json 中的權限和 hook）。請只信任你自己建立的內容，以及你熟悉的存放庫。Claude Code 會記住你的選擇，之後不會再詢問。
clone-trust-warnings = 來自 Claude Code 的警告
clone-trust-mcp = 即使資料夾的 .mcp.json 中有 MCP 伺服器，Gasho 也不會啟用（會先停用這些伺服器，再啟動工作階段）。
clone-trust-start = 信任並啟動

## What is wrong with a folder's name, or a repository to clone

clone-folder-name-empty = 請輸入資料夾名稱。
clone-folder-name-spaces = 資料夾名稱的開頭和結尾不能是空格。
clone-folder-name-reserved = 無法使用這個名稱。
clone-folder-name-slash = 資料夾名稱不能包含 /。
clone-folder-name-control = 資料夾名稱不能包含換行或控制字元。
clone-folder-name-dash = 名稱不能以「-」開頭。
clone-folder-name-long = 資料夾名稱太長。
clone-repo-empty = 請輸入要 clone 的存放庫。
clone-repo-long = 存放庫的名稱或 URL 太長。
clone-repo-form = 請以「owner/name」或 GitHub 的 URL 輸入存放庫。
clone-parent-empty = 請輸入要 clone 到哪個資料夾。
clone-parent-not-absolute = 請以絕對路徑輸入要 clone 到哪個資料夾。

## The clone dialog: its box, and the steps under its list

clone-search-repo = 要 clone 的存放庫（owner/name 或 URL）
clone-search-place = 搜尋資料夾，或輸入以 / 開頭的路徑
clone-search-name = 資料夾名稱
clone-step-repo = 存放庫
clone-step-place = 位置
clone-step-name = 名稱
clone-step-clone = Clone
clone-status-cloning = 正在 clone
clone-status-registering = 正在新增到側邊欄
clone-status-done = 已完成
clone-status-not-registered = 無法新增

## Its list where no working server can clone

clone-no-server = 沒有可以 clone 的工作伺服器
clone-no-server-note = 需要一台已連線，而且 gasho-daemon 為 0.10.0 以上版本的工作伺服器。
clone-servers = 工作伺服器
clone-server-old = gasho-daemon 版本低於 0.10.0

## Its list of the repositories

clone-repos-mine = 你的 GitHub 存放庫
clone-repos-loading = 載入中
clone-repos-matching = 符合的存放庫
clone-repos-no-match = 沒有符合的存放庫。輸入 owner/name 或 URL，就能直接 clone。
clone-repos-failed = 無法取得你的存放庫
clone-repos-failed-hint = 輸入 owner/name 或 URL，就能直接 clone。
clone-repo-typed = 依照你輸入的內容 clone

## Its list of the folders to clone into

clone-place-typed = 你輸入的資料夾
clone-place-repos = 有 { $count } 個你新增的存放庫
clone-place-holder = 有 { $count } 個受信任的資料夾
clone-place-trusted = 受 Claude Code 信任
clone-place-no-match = 沒有符合的資料夾。輸入以 / 開頭的路徑，就能 clone 到該資料夾。
clone-place-server-offline = 離線，目前無法 clone
clone-place-server-old = 目前無法 clone：gasho-daemon 版本低於 0.10.0

## Its folder's name

clone-name-at = Clone 到
clone-name-does = 將 { $repo } clone 到 { $server }
clone-name-taken = 這個資料夾已經存在。請使用其他名稱。
clone-name-server-offline = { $server } 目前離線，無法 clone。請選擇其他位置。
clone-name-server-old = { $server } 的 gasho-daemon 版本低於 0.10.0，目前無法 clone。請選擇其他位置。

## The clone as it goes, and how it ended

clone-stage-register = 新增到側邊欄
clone-stage-wait = 大型存放庫最多可能需要 10 分鐘。完成之前無法關閉這個畫面。
clone-done-start = 在這裡啟動工作階段
clone-failed = 無法 clone
clone-failed-unknown = 無法 clone。
clone-failed-again = 選擇其他存放庫
clone-not-registered = 已 clone，但無法新增
clone-not-registered-unknown = 原因不明。
clone-not-registered-again = 再次新增

## The clone whose end is not known: the connection was lost

clone-lost-cloning = 可能沒有 clone 成功
clone-lost-cloning-hub = 在 clone 途中，與 Gasho 伺服器的連線中斷了。工作伺服器上可能仍在繼續 clone。
clone-lost-cloning-server = 在 clone 途中，工作伺服器與 Gasho 伺服器的連線中斷了。工作伺服器上可能仍在繼續 clone。
clone-lost-cloning-hint = 完成 clone 後，就會出現這個資料夾。{ $register }
clone-lost-cloning-server-hint = 完成 clone 後，就會出現這個資料夾。請等工作伺服器恢復連線。{ $register }
clone-lost-registering = 已 clone，但可能沒有新增成功
clone-lost-registering-hub = 在新增途中，與 Gasho 伺服器的連線中斷了。
clone-lost-registering-server = 在新增途中，工作伺服器與 Gasho 伺服器的連線中斷了。
clone-lost-registering-hint = 側邊欄的清單中沒有出現嗎？{ $register }
clone-lost-registering-server-hint = 工作伺服器恢復連線後，側邊欄的清單中還是沒有出現嗎？{ $register }

## A folder made, a clone and a session started from a form closed since, at the top of the window (src/ui/unanswered.rs)

clone-left-folder-made = 已建立資料夾：{ $path }
clone-left-folder-not-made = 無法建立資料夾：{ $why }
clone-left-cloned = 已 clone 到：{ $path }
clone-left-not-cloned = 無法 clone：{ $why }
clone-left-needs-trust = Claude Code 正在詢問你是否信任這個資料夾。請再次啟動工作階段並回答。

## The panel that adds a repository, beside the worktrees' title

clone-add = 新增存放庫
clone-add-search = 搜尋存放庫，或輸入以 / 開頭的路徑
clone-add-from-github = 從 GitHub clone…
clone-add-offered = 可以新增的存放庫
clone-add-typed = 你輸入的資料夾
clone-add-unreadable = 無法讀取的存放庫
clone-add-unregister = 移除
clone-add-done = 已新增
clone-add-start = 啟動工作階段
clone-add-registered = 先前已新增
clone-add-failed = 無法新增。
clone-add-refused = 新增 { $name }：{ $why }

## What the panel says in place of repositories

clone-add-no-server = 沒有工作伺服器。
clone-add-none-connected = 沒有已連線的工作伺服器。
clone-add-server-offline = { $server } 目前離線。恢復連線後，就能新增存放庫。
clone-add-server-old = { $server } 的 gasho-daemon 版本過舊，無法新增存放庫。請更新 gasho-daemon。
clone-add-offers-old = { $server } 的 gasho-daemon 版本過舊，無法列出建議的存放庫。更新 gasho-daemon 後就會顯示。
clone-add-no-match =
    沒有符合的存放庫。
    輸入以 / 開頭的路徑，就能新增未列出的資料夾。
clone-add-none-trusted =
    Claude Code 信任的資料夾中沒有 Git 存放庫。
    輸入以 / 開頭的路徑，就能新增其他資料夾。
clone-add-all-registered =
    找到的存放庫都已新增。
    輸入以 / 開頭的路徑，就能新增其他資料夾。

## The sidebar's list while it is empty

clone-add-none-yet = 還沒有存放庫。
clone-add-none-shown = 沒有可以顯示的存放庫。
