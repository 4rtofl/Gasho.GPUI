# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### プラグイン.

## The tabs, and what is under them while there is none to show

plugins-title = 外掛程式
plugins-search = 搜尋名稱或功能
plugins-tab-installed = 已安裝
plugins-tab-find = 瀏覽
plugins-tab-updates = 更新
plugins-none-match = 沒有符合的外掛程式。
plugins-none-to-update = 沒有可以更新的外掛程式。
plugins-none-installed = 還沒有安裝外掛程式。
plugins-no-catalog = 沒有 GashoPlugins 的清單。
plugins-catalog-loading = 正在載入清單…
plugins-catalog-empty = GashoPlugins 中沒有外掛程式。
plugins-catalog-not-loaded = 尚未載入清單。
plugins-on-server = 安裝在 Gasho 伺服器上的外掛程式。
plugins-catalog-failed = 無法載入清單：{ $why }

## Updating them all

plugins-update-all = 全部更新（{ $count }）
plugins-updating-all = 更新中（{ $index }/{ $total }）：{ $name }
plugins-update-all-ask = 要更新 { $count } 個外掛程式嗎？
plugins-update-all-how = 會逐一從 GashoPlugins 下載新版本並替換。替換後，開啟中的畫面和 gasho-daemon 會立即開始執行新版本。
plugins-update-all-failed-one = 無法更新的外掛程式會維持原狀，並繼續更新其餘的外掛程式。
plugins-update-all-leaving = 如果離開這個畫面，正在更新的外掛程式會更新完成，但之後的不會更新。
plugins-confirm-update = 更新

## A card and its button

plugins-actions = { $count } 項操作
plugins-asks = 會請 Gasho 執行的操作
plugins-runs = 會執行的指令
plugins-install = 安裝
plugins-installing = 安裝中…
plugins-installed = 已安裝
plugins-is-installed = 已安裝
plugins-update = 更新
plugins-updating = 更新中…
plugins-updated = 已更新

## What a plugin may do, one to a line

plugins-may-input = 傳送訊息到工作階段
plugins-may-launch = 啟動工作階段
plugins-may-remove-session = 刪除工作階段
plugins-may-remove-worktree = 刪除 worktree
plugins-may-notification = 接收工作階段的通知
plugins-may-terminal = 開啟終端機
plugins-may-process = 執行指令
plugins-may-github-read = 讀取 GitHub
plugins-may-github-write = 寫入 GitHub
plugins-may-files-read = 讀取存放庫中的檔案
plugins-may-session-read = 讀取工作階段的對話
plugins-may-session-ask = 向工作階段的副本提問
plugins-may-process-only = { $name }（{ $commands }）
plugins-permissions = 權限：{ $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = 沒有在工作伺服器上執行。
plugins-old-daemon = 有工作伺服器的 gasho-daemon 版本過舊。
plugins-old-daemons = { $servers } 的 gasho-daemon 版本過舊，因此無法在那裡執行這個版本。請先更新 gasho-daemon。
plugins-old-daemons-of-all = { $servers } 的 gasho-daemon 版本過舊，因此無法在那裡執行下列外掛程式的新版本：{ $plugins }。請先更新 gasho-daemon。
plugins-not-in-catalog = 不在 GashoPlugins 的清單中。
plugins-absorbed = 已併入 Gasho 本體。請移除這個外掛程式。
plugins-two-themes = 啟用了兩個以上的佈景主題，目前套用的是 { $theme }。請停用不使用的佈景主題。
plugins-version-needs-api = { $version } 需要 API { $api }。
plugins-needs-api = 目前的 Gasho 無法使用這個外掛程式（需要外掛程式 API { $api }）。
plugins-disabled = 已停用。
plugins-in-development = 開發中（從資料夾連結）
plugins-web-part = 加到畫面上的部分無法在 Gasho 桌面版執行（請在瀏覽器中開啟 Gasho 使用）。
plugins-component-views = 加到畫面上的部分無法在這個 Gasho 中執行（可以在 Gasho Canary 中使用）。

## Its detail

plugins-asks-nothing = 不會操作工作階段或 worktree
plugins-where = 執行位置
plugins-where-everywhere = 應用程式和所有工作伺服器
plugins-where-app = 只在應用程式中
plugins-where-hub = 應用程式和 Gasho 伺服器
plugins-where-hub-and-everywhere = 應用程式、Gasho 伺服器和所有工作伺服器
plugins-where-unknown = 也可能在應用程式以外執行
plugins-open-settings = 開啟這個外掛程式的設定
plugins-enabled-at-once = 安裝後會立即啟用。
plugins-detail-installing = 安裝中…
plugins-detail-updating = 更新中…
plugins-detail-changing = 變更中…
plugins-update-to = 更新到 v{ $version }
plugins-enable = 啟用
plugins-disable = 停用
plugins-remove = 移除
plugins-remove-link = 移除（刪除連結）
plugins-disabled-everywhere = 已停用，因此沒有在任何工作伺服器上執行。
plugins-no-working-servers = 還沒有註冊工作伺服器。

## How its part on a working server stands

plugins-state-running = 執行中
plugins-state-stopped = 啟動中
plugins-state-off = 不執行
plugins-state-old = gasho-daemon 版本過舊
plugins-state-failed = 失敗

## Before it is installed

plugins-install-ask = 要安裝 { $name } 嗎？
plugins-version-description = { $version } · { $description }
plugins-install-note = 安裝後會立即啟用。外掛程式會以與 Gasho 畫面相同的權限執行。
plugins-install-servers = 在工作伺服器上執行的部分，會在所有工作伺服器上執行（包括之後才註冊的）。

## Removing it, with 元に戻す

plugins-removed = 已移除 { $name }
plugins-restored = 已復原 { $name }

## Its settings

plugins-setting-shared = 所有裝置共用
plugins-not-a-number = 請輸入數字。

## Errors

plugins-not-installed-now = 無法安裝。
plugins-not-updated = 無法更新。
plugins-not-updated-to = 無法更新到 { $version }。
plugins-not-removed = 無法移除。
plugins-failed-why = { $failed }{ $why }
plugins-is-missing = 尚未安裝這個外掛程式。
plugins-is-disabled = 這個外掛程式已停用。
plugins-api-unsupported = 不支援這個版本的外掛程式 API。

## Its part that runs in the app, a component of WebAssembly, and the views it draws (src/app_part.rs, src/ui/plugin_view.rs)

plugins-part-none = 這個外掛程式沒有在應用程式中執行的元件（app）。
plugins-part-newer-api = 目前的 Gasho 只能執行外掛程式 API { $api } 以下版本的 app 部分（這個外掛程式使用 { $wanted }）。
plugins-part-disabled = { $name } 已停用。
plugins-part-unavailable = 這台電腦無法執行 app 部分。
plugins-part-not-here = 無法在這個畫面執行外掛程式的 app 部分。
plugins-part-no-wasmtime = 無法準備 wasmtime：{ $error }
plugins-part-no-thread = 無法啟動外掛程式的執行緒：{ $error }
plugins-part-no-runtime = 無法建立外掛程式的執行環境：{ $error }
plugins-part-stopped = 外掛程式已停止。
plugins-part-panicked = Gasho 執行這個外掛程式時發生問題，因此已將它停止。
plugins-part-failed = 無法完成處理。詳情請查看 Gasho 的記錄檔。
plugins-component-wrong-shape = 元件的格式不正確：{ $error }
plugins-component-too-large = 元件太大（{ $size } 位元組）。
plugins-component-unread = 無法讀取元件：{ $error }
plugins-call-no-answer = Gasho 伺服器沒有回應。
plugins-call-not-sent = 無法傳送到 Gasho 伺服器。
plugins-call-bad-json = 這個值不是 JSON。
plugins-log-call = { $name }：{ $method }
plugins-view-missing = 這個畫面已不存在。請重新開啟。
plugins-view-unknown-part = 這個版本的 Gasho 無法顯示這個部分
plugins-view-bad-tree = 畫面的樹狀結構格式不正確。
plugins-view-no-part = 外掛程式中負責顯示這個畫面的部分目前沒有執行。
plugins-view-starting = 啟動中…
plugins-view-old-daemon = 這台工作伺服器的 gasho-daemon 版本過舊，無法執行這個外掛程式。請更新 gasho-daemon。
plugins-view-part-failed = 無法執行外掛程式。
plugins-view-server-missing = 找不到這個畫面所屬的工作伺服器。
plugins-view-server-offline = 未連線到 { $server }，因此無法顯示這個畫面。
plugins-view-unusable = 無法在 { $server } 上使用 { $plugin }，因此無法顯示這個畫面（{ $why }）。
plugins-view-why-old = 執行中的版本無法顯示這個畫面
plugins-view-why-not-there = 尚未安裝
plugins-view-too-many = 開啟的外掛程式畫面太多。請關閉其他畫面。
plugins-view-timed-out = 花費的時間過長，因此已停止。
plugins-view-offline = 工作伺服器目前離線。恢復連線後，就能從上次的地方繼續使用。
plugins-view-still-loading = 正在載入畫面。請稍候片刻，再試一次。
plugins-view-not-sent-why = 無法傳送。{ $why }
plugins-view-hub-lost-unsent = 與 Gasho 伺服器的連線已中斷，因此無法傳送。
plugins-view-server-lost = 與工作伺服器的連線已中斷，結果不明。
plugins-view-server-lost-unsent = 與工作伺服器的連線已中斷，因此無法傳送。
plugins-view-part-lost = 外掛程式已停止，結果不明。
plugins-view-part-lost-unsent = 外掛程式已停止，因此無法傳送。
plugins-view-no-terminal = 這個工作階段的終端機沒有開啟。
plugins-number-between = 請輸入 { $min } 到 { $max } 之間的數字。
plugins-number-at-least = 請輸入大於或等於 { $min } 的數字。
plugins-number-at-most = 請輸入小於或等於 { $max } 的數字。
plugins-view-board-keys = 用方向鍵移動，按 Enter 放下。按 Esc 放回原處。
plugins-view-menu = 選單
plugins-view-details = 詳細資料
plugins-view-pick = 選擇
plugins-view-choose = 請選擇
plugins-view-option = { $option }（{ $hint }）
plugins-view-remove = 移除 { $name }
plugins-view-lines-before = 顯示前面的 { $count } 行
plugins-view-lines-after = 顯示其餘的 { $count } 行
plugins-view-bad-image = 無法讀取這種格式
plugins-view-filter = 篩選
plugins-view-create = 建立「{ $name }」
plugins-view-picker-loading = 載入中…
plugins-view-picker-none = 沒有符合的項目。
plugins-view-picker-more = 還有其他項目。請繼續輸入名稱。
plugins-view-picker-apply = 套用
plugins-view-unknown-server = 不明的工作伺服器：{ $server }。
plugins-view-no-session = 找不到這個工作階段（{ $id }）。它可能已結束，或所在工作伺服器上的 gasho-daemon 未連線。
plugins-view-no-worktree = 找不到這個 worktree（{ $path }）。
plugins-view-one-talk = 一個畫面只能顯示一個對話。
plugins-view-not-managed = 這個工作階段不是從 Gasho 啟動的，因此不顯示。
plugins-view-may-not-send = { $plugin } 沒有傳送訊息到工作階段的權限（gasho-plugin.json 的 permissions）。
plugins-view-talk-unread = 無法讀取對話：{ $why }
plugins-view-talk-waits = 正在等你回應。請在工作階段的畫面中回答。
plugins-view-talk-works = 工作中…
plugins-no-page = 這個頁面不存在。
plugins-no-panel = 這個面板不存在。
plugins-no-settings = 沒有設定畫面。
plugins-no-tile = 這個方塊不存在。
plugins-no-view = 這個畫面不存在。
plugins-not-on-server = Gasho 伺服器上沒有安裝這個外掛程式。
plugins-says = { $plugin }：{ $why }
plugins-list-not-moved = 無法移動「{ $session }」（{ $why }）。
