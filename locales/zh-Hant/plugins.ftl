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
plugins-permissions = 權限：{ $permissions }

## What is to know of a plugin, on its card and in its detail

plugins-not-running = 沒有在工作伺服器上執行。
plugins-old-daemon = 有工作伺服器的 gasho-daemon 版本過舊。
plugins-not-in-catalog = 不在 GashoPlugins 的清單中。
plugins-absorbed = 已併入 Gasho 本體。請移除這個外掛程式。
plugins-two-themes = 啟用了兩個以上的佈景主題，目前套用的是 { $theme }。請停用不使用的佈景主題。
plugins-version-needs-api = { $version } 需要 API { $api }。
plugins-needs-api = 目前的 Gasho 無法使用這個外掛程式（需要外掛程式 API { $api }）。
plugins-disabled = 已停用。
plugins-in-development = 開發中（從資料夾連結）
plugins-web-part = 加到畫面上的部分無法在 Gasho 桌面版執行（請在瀏覽器中開啟 Gasho 使用）。

## Its detail

plugins-asks-nothing = 不會操作工作階段或 worktree
plugins-where = 執行位置
plugins-where-everywhere = 應用程式和所有工作伺服器
plugins-where-app = 只在應用程式中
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
plugins-waiting = 另一項變更仍在進行中。
plugins-is-missing = 尚未安裝這個外掛程式。
plugins-is-disabled = 這個外掛程式已停用。
plugins-api-unsupported = 不支援這個版本的外掛程式 API。
plugins-result-unknown = 與 Gasho 伺服器的連線已中斷，結果不明。
