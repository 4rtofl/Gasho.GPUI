# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### 端末: the working servers and the devices.

## The screen (src/ui/devices/cards.rs)

devices-title = 裝置
devices-machines = 工作伺服器
devices-browsers = 瀏覽器
devices-add-machine = 註冊工作伺服器
devices-add-browser = 註冊瀏覽器
devices-shown-once-connected = 連線到 Gasho 伺服器後就會顯示。
devices-no-machines = 還沒有工作伺服器
devices-no-senju = 還沒有 Senju

## The sentence at the top, and what it offers

devices-see-changes = 查看變更
devices-update-all = 全部更新（{ $count }）
devices-updating-all = 更新中（{ $index }/{ $total }）
devices-updating-step = { $name }：{ $step }
devices-updating-to = 正在更新到 { $version }
devices-lost-machine = 無法連線到 { $name }
devices-lost-machine-latin = 無法連線到 { $name }
devices-lost-machine-since = 重新啟動至今已超過 2 分鐘
devices-lost-hub = 無法連線到 Gasho 伺服器
devices-lost-hub-since = 重新啟動至今已超過 2 分鐘
devices-offline = 未連線到 Gasho 伺服器
devices-offline-note = 恢復連線後會顯示目前的狀態
devices-some-not-updated = 有些項目無法更新
devices-some-not-updated-to = 有些項目無法更新到 { $version }
devices-still-previous = 有 { $count } 個仍是先前的版本
devices-not-logged-in = 未登入 { $agent }
devices-not-logged-in-note = 無法在 { $machine } 上使用 { $agent }
devices-db-failing = Gasho 伺服器無法寫入資料庫
devices-db-failing-note = 這段期間的事件、通知和操作不會留下記錄
devices-checking = 正在檢查最新版本
devices-update-out = 已推出 { $version }
devices-can-update = 可以更新：{ $names }
devices-update-by-command = 請在該機器上執行指令更新：{ $names }
devices-machine-count = { $count } 台工作伺服器
devices-updated-to = 已更新到 { $version }
devices-does-not-check = 這台 Gasho 伺服器不會檢查最新版本
devices-check-failed = 無法檢查最新版本
devices-latest-unknown = 尚未得知最新版本
devices-all-latest = 全部都是最新版本
devices-checked = 上次檢查：{ $ago }
devices-check-now = 立即檢查

## The steps of an update

devices-step-install = 正在安裝新版本
devices-step-check = 正在確認能否啟動
devices-step-wait = 正在等待排隊中的提示詞傳送完畢
devices-step-restart = 正在切換並重新啟動
devices-step-trial = 正在測試新版本
devices-step-unknown = 處理中
devices-hub-step-check = 正在確認能否啟動和開啟資料庫
devices-hub-step-drain = 正在等待進行中的指令完成
devices-hub-step-restart = 正在切換並重新啟動
devices-hub-step-trial = 正在測試新版本（約 1 分鐘；如果無法啟動，會自動還原到先前的版本）
devices-trial = 正在測試新版本（如果無法啟動，會自動還原到先前的版本）
devices-trial-for = 正在測試新版本（約 { $length }；如果無法啟動，會自動還原到先前的版本）
devices-minutes = { $count } 分鐘
devices-seconds = { $count } 秒

## The cards

devices-hub-version-unknown = gasho-hub · 版本不明
devices-version-unknown = 版本不明
devices-not-connected-yet = 尚未連線
devices-this-device = 這台裝置
devices-last-seen = 上次連線
devices-queued = 等待更新

## What a card says when something is to be done about it

devices-lost-machine-note = 重新啟動至今已超過 2 分鐘，仍然無法連線。請查看工作伺服器的記錄檔。
devices-lost-machine-log = Ubuntu：journalctl --user -u gasho-daemon · Mac：~/Library/Logs/gasho-daemon.log
devices-lost-hub-note = 重新啟動至今已超過 2 分鐘，仍然無法連線。請在 Gasho 伺服器所在的機器上查看記錄檔。
devices-lost-hub-log = Ubuntu：journalctl --user -u gasho-hub · Mac：~/Library/Logs/gasho-hub.log
devices-machine-install = 這個版本無法從 Gasho 更新。用這個指令更新一次後，之後就能從 Gasho 更新。
devices-machine-install-to = 這個版本無法從 Gasho 更新到 { $version }。用這個指令更新一次後，之後就能從 Gasho 更新。
devices-hub-install = 這個版本無法從 Gasho 更新。執行一次這個指令後，之後就能從 Gasho 更新。
devices-cannot-update = 無法從 Gasho 更新。
devices-update-failed = 無法更新到 { $version }（{ $ago }）。沒有做任何變更。
devices-rolled-back = { $from } 無法啟動，因此已自動還原到 { $to }（{ $ago }）。
devices-db-failed = 已有 { $elapsed }無法寫入資料庫（hub.db），上次失敗：{ $ago }。畫面仍會更新，你也可以繼續操作，但這段期間的事件、通知和操作都不會留下記錄。請檢查 Gasho 伺服器所在機器的可用磁碟空間，以及 hub.db 是否可以寫入。
devices-codex-old = 低於 Gasho 測試過的版本 { $version }
devices-agy-missing = 找不到 agy（請放到 PATH 中，或用 GASHO_AGY_BIN 指定）
devices-agy-needs-hub = 將 Gasho 伺服器更新到 { $version } 以上的版本即可使用

## The menu of a card

devices-menu-update = 更新到 { $version }
devices-menu-revert = 還原到 { $version }
devices-unregister = 取消註冊

## The dialog of an update (src/ui/devices.rs)

devices-update-machine-title = 要將「{ $name }」的 gasho-daemon 更新到 { $version } 嗎？
devices-revert-machine-title = 要將「{ $name }」的 gasho-daemon 還原到 { $version } 嗎？
devices-update-hub-title = 要將 Gasho 伺服器更新到 { $version } 嗎？
devices-revert-hub-title = 要將 Gasho 伺服器還原到 { $version } 嗎？
devices-update-all-title = 要更新 { $count } 個項目嗎？
devices-update-all-title-to = 要將 { $count } 個項目更新到 { $version } 嗎？
devices-update-run = 更新
devices-revert-run = 還原
devices-update-starting = 正在開始…
devices-changes-since = 在 GitHub 上查看 { $version } 之後的變更
devices-changes-tip = 在 GitHub 上查看變更
devices-machine-switches = 會切換到已安裝的 { $version }，並重新啟動 gasho-daemon。
devices-machine-installs = 會安裝 { $version }，確認能夠啟動後再切換，並重新啟動 gasho-daemon。如果不成功，就不會做任何變更。
devices-machine-restart = 工作階段會繼續執行。重新啟動期間（約 10 秒），Gasho 不會收到這台工作伺服器的狀態。
devices-machine-goes-back = 如果新版本無法正常啟動（在 { $length }內停止），會自動還原到先前的版本。
devices-inputs-wait = 有 { $count } 個提示詞正在等待傳送。傳送完畢後才會切換。如果 5 分鐘後仍有提示詞未傳送，就會取消更新。
devices-inputs-wait-one = 有 { $count } 個提示詞正在等待傳送。傳送完畢後才會切換。如果 5 分鐘後仍有提示詞未傳送，就會取消這台工作伺服器的更新。
devices-requests-wait = 有 { $count } 個權限要求在等你回應。重新啟動後就無法從 Gasho 回應，請在終端機或官方應用程式中回應。
devices-hub-switches = 會切換到已安裝的 { $version }，並重新啟動 Gasho 伺服器。
devices-hub-installs = 會安裝 { $version }，確認能夠啟動並開啟資料庫（使用複本）後再切換，並重新啟動 Gasho 伺服器。如果不成功，就不會做任何變更。
devices-hub-drains = 重新啟動前，會先等待進行中的指令完成（傳送到工作階段、啟動工作階段、新增外掛程式等）。這段期間不接受新的指令；如果 2 分鐘後仍未完成，就會取消更新。
devices-hub-restart = 重新啟動期間（數秒）無法連線到 Gasho。工作階段會在工作伺服器上繼續執行。
devices-hub-goes-back = 如果新版本無法正常啟動（在 1 分鐘內停止），會自動還原到先前的版本。
devices-hub-reloads = 開啟中的頁面會在恢復連線後重新載入，顯示新的畫面。如果頁面的輸入框中有尚未傳送的內容，會先詢問再重新載入。
devices-update-all-note = 會由上而下依序更新。工作階段會繼續執行。如果離開這個畫面，其餘項目就不會更新。

## Why an update did not go

devices-already-starting = 正在開始更新
devices-start-unconfirmed = 無法確認更新是否已開始。
devices-start-failed = 無法開始更新。
devices-start-failed-why = 無法開始更新
devices-not-started = 無法開始更新到 { $version }。{ $why }
devices-gave-up = 更新到 { $version } 的作業超過 10 分鐘仍未完成，因此不再等待，繼續更新下一個。

## The dialogs that rename a device and take its registration back

devices-rename-machine-note = 變更裝置清單和側邊欄中顯示的名稱。所有裝置都會顯示相同的名稱。
devices-rename-note = 變更裝置清單中顯示的名稱。所有裝置都會顯示相同的名稱。
devices-unregistering = 取消註冊中…
devices-unregister-this-title = 要取消這台裝置的註冊嗎？
devices-unregister-this-note = 這是你目前使用的裝置（「{ $name }」）。取消註冊後會回到註冊畫面，重新註冊之前無法在這台裝置上使用 Gasho。
devices-unregister-title = 要取消{ $device }的註冊嗎？
devices-unregister-note = 取消後，必須重新註冊才能再次使用。
devices-named = { $kind }「{ $name }」
devices-kind-machine = 工作伺服器
devices-kind-browser = 瀏覽器

## Registering a device (src/ui/devices/register.rs)

devices-register-title = 註冊裝置
devices-tab-browser = 瀏覽器
devices-tab-machine = 工作伺服器
devices-code-new = 取得代碼
devices-code-issuing = 正在取得代碼…
devices-code-failed = 無法取得代碼。
devices-code-left = 剩餘 { $time }
devices-code-expired = 已過期
devices-code-again = 取得新代碼
devices-register-browser = 在新裝置上開啟 Gasho，並輸入這個代碼。
devices-register-machine = 在要註冊的機器上執行這個指令。
devices-register-copy = 複製註冊代碼

## Claude Codes started outside Gasho (src/outside.rs)

devices-outside-ended = 已結束 { $count } 個對話的 Claude Code。你可以從分頁左側的「過去的對話」，在 Gasho 中重新開啟。
