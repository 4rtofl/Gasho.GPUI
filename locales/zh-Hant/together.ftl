# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho 伺服器
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } 台工作伺服器
together-names-senju = { $count } 台 Senju
# Between the names of that list.
together-names-separator = 、
together-summary-out = 已推出 { $version }
# { $names }: the list above, which ends in Latin letters…
together-summary-can = 可以更新：{ $names }
# …or does not.
together-summary-can-close = 可以更新：{ $names }

## The dialog that asks before the updates start

together-ask-all-to = 要將 { $count } 個項目更新到 { $version } 嗎？
# Where they do not all go to one version.
together-ask-all = 要更新 { $count } 個項目嗎？
together-ask-together = 會同時更新。完成前（1–2 分鐘）無法操作 Gasho。工作階段會繼續執行。
together-ask-back = 無法正常啟動的項目，會自動還原到先前的版本。
# Only when this app is one of them.
together-ask-app-last = 最後會重新開啟這個應用程式。如果有尚未傳送的文字，會先詢問你。
# The last line of the dialog of one card's update.
together-ask-lock = 完成前無法操作 Gasho。
together-ask-senju = 要將「{ $name }」的 gasho-senju 更新到 { $version } 嗎？
together-ask-senju-does = 會安裝 { $version }，切換後重新啟動 gasho-senju。如果不成功，就不會做任何變更。
together-ask-senju-meanwhile = 重新啟動期間（數秒），工作階段無法控制這台 Senju。
# Under a working server in the list, where something waits on it.
together-ask-inputs = 有 { $count } 個提示詞正在等待傳送。傳送完畢後才會切換。如果 5 分鐘後仍有提示詞未傳送，就會取消這台工作伺服器的更新。
together-ask-requests = 有 { $count } 個權限要求在等你回應。重新啟動後就無法從 Gasho 回應，請在終端機或官方應用程式中回應。
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = 在 GitHub 上查看變更
together-ask-run = 更新

## The panel over the whole window while the updates run

together-lock-title = 正在更新 { $count } 個項目
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = 正在更新 { $name }
# …or does not.
together-lock-title-one-close = 正在更新 { $name }
together-lock-sub = 完成前無法操作 Gasho。工作階段會繼續執行。
together-lock-leaving = 正在以 { $version } 重新開啟…
together-lock-failed = 有些項目無法更新到 { $version }
together-lock-failed-sub = 有 { $count } 個仍是先前的版本
together-lock-ready = { $version } 已準備就緒
together-lock-ready-sub = 重新開啟後，尚未傳送的文字會遺失。
together-lock-ready-sub-files = 重新開啟後，尚未傳送的文字和尚未儲存的檔案變更都會遺失。
together-lock-done = 已更新到 { $version }
together-lock-later = 稍後
together-lock-reopen = 重新開啟
together-lock-close = 關閉

## A line of the panel: the step one update is at

together-step-starting = 正在開始更新
together-step-install = 正在安裝新版本
together-step-check = 正在確認能否啟動
together-step-check-hub = 正在確認能否啟動和開啟資料庫
together-step-wait = 正在等待排隊中的提示詞傳送完畢
together-step-drain = 正在等待進行中的指令完成
together-step-restart = 正在切換並重新啟動
together-step-restart-hub = 正在切換並重新啟動
together-step-trial = 正在測試新版本
# A step this version of the app does not know.
together-step-other = 處理中
together-step-download = 正在下載 { $version }（{ $percent }%）
together-step-checking = 正在檢查 { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = 正在等待其他更新完成
together-step-ready = { $version } 已準備就緒
together-step-leaving = 正在以 { $version } 重新開啟…
together-step-done = 已更新

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = 無法更新到 { $version }（{ $error }）。沒有做任何變更。
together-failed-plain = 無法更新到 { $version }。沒有做任何變更。
together-rolled-back = { $from } 無法啟動，因此已自動還原到 { $to }。
together-timed-out = 更新到 { $version } 的作業超過 10 分鐘仍未完成，因此不再等待。
# { $error }: why, a sentence of its own, or nothing.
together-not-started = 無法開始更新到 { $version }。{ $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = 已推出 { $version }。請再更新一次。
together-not-answered = 沒有回應。
together-gone = 註冊已取消，因此無法更新。

## A Senju's card

# In its 「…」.
together-senju-update = 更新到 { $version }
together-senju-cannot = 無法從 Gasho 更新。
