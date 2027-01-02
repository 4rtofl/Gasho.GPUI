# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末 in the settings: the machines and the devices.

## The list, and this app over it (src/ui/settings/machines.rs)

machines-can-update-app = 可以更新 Gasho App
machines-can-update-both = 可以更新 Gasho App 和 { $count } 台機器
machines-can-update = 可以更新 { $count } 台機器
machines-update-all = 全部更新
machines-checking = 正在檢查最新版本
machines-all-latest = 全部都是最新版本
machines-updating = 正在更新
machines-restarting = 正在重新啟動
machines-coming = 正在安裝 Daemon

## The page of a machine

machines-not-reached = 如果電源和網路沒有問題，請重新啟動 Daemon。
machines-restart = 重新啟動 Daemon
machines-software = 軟體
machines-screen = 螢幕操作
machines-connection = 連線和版本
machines-edit = 編輯
machines-unregister-title = 要取消「{ $name }」的註冊嗎？

## The devices that are no machine

machines-devices = 其他裝置
machines-device-add = 新增裝置
machines-devices-none = 沒有已註冊的裝置。
machines-device-add-title = 新增裝置
machines-device-add-note = 在新裝置上開啟 Gasho，並輸入中繼伺服器位址和這個代碼。
machines-device-address = 位址
machines-device-code = 註冊代碼

## Updating (src/ui/trial/update_together.rs)

machines-update-to = 要更新到 { $version } 嗎？
machines-update-one = 要將 { $name } 更新到 { $version } 嗎？
machines-update-one-close = 要將 { $name } 更新到 { $version } 嗎？
machines-update-lock = 完成前（1–2 分鐘）無法操作 Gasho。
machines-update-goes-on = 工作階段會繼續執行。
machines-update-app-last = 最後會重新開啟 Gasho App。

## The category of the settings (src/ui/settings/nav.rs)

machines-words = 機器 更新 Gasho App Daemon Senju 代理程式 登入 註冊代碼
machines-shown-once-connected = 連線到中繼伺服器後就會顯示。
machines-none = 還沒有機器
machines-count = { $count } 台機器
machines-lost-relay = 無法連線到中繼伺服器
machines-offline = 未連線到中繼伺服器
machines-db-failing = 中繼伺服器無法寫入資料庫
machines-does-not-check = 這台中繼伺服器不會檢查最新版本
machines-lost-note = 重新啟動至今已超過 2 分鐘，仍然無法連線。請查看機器的記錄檔。
machines-lost-relay-note = 重新啟動至今已超過 2 分鐘，仍然無法連線。請在中繼伺服器所在的機器上查看記錄檔。
machines-db-failed = 已有 { $elapsed }無法寫入資料庫（hub.db），上次失敗：{ $ago }。畫面仍會更新，你也可以繼續操作，但這段期間的事件、通知和操作都不會留下記錄。請檢查中繼伺服器所在機器的可用磁碟空間，以及 hub.db 是否可以寫入。
machines-agy-needs-relay = 將中繼伺服器更新到 { $version } 以上的版本即可使用
machines-update-relay-title = 要將中繼伺服器更新到 { $version } 嗎？
machines-revert-relay-title = 要將中繼伺服器還原到 { $version } 嗎？
machines-restart-note = 工作階段會繼續執行。重新啟動期間（約 10 秒），Gasho 不會收到這台機器的狀態。

machines-gassho-on = 合掌模式已開啟
machines-gassho-turn-off = 關閉
machines-gassho-switched-on = 已開啟合掌模式。回覆中的表情符號只會有 🙏。
machines-gassho-switched-off = 已關閉合掌模式。
machines-gassho-not-saved = 無法儲存合掌模式的設定。{ $error }
