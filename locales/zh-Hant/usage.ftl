# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 小時
usage-week = 每週
usage-model-week = { $model } 每週
usage-limit = 上限
usage-span-minutes = { $count } 分鐘
usage-span-hours = { $count } 小時
usage-span-days = { $count } 天

## The limits' names where there is room

usage-five-hour-limit = 5 小時上限
usage-week-limit = 每週上限
usage-week-limit-all = 每週上限（所有模型）
usage-week-limit-of = 每週上限（{ $name }）
usage-five-hour-limit-of = 5 小時上限（{ $name }）
usage-plan-limit = 用量上限
usage-span-limit = { $span }上限
usage-span-limit-of = { $span }上限（{ $name }）

## When a limit starts again

usage-reset-done = 已重設
usage-reset-at = { $time } 重設
usage-reset-on = { $date }（{ $weekday }）{ $time } 重設
usage-reset-in = { $time } 後
usage-reset-until = 到 { $time }
usage-week-day = 目前：7 天中的第 { $day } 天

## The footer

usage-reconnecting = 重新連線中…
usage-connected-tip = 已連線到 Gasho 伺服器
usage-reconnecting-tip = 正在重新連線到 Gasho 伺服器
usage-context = 上下文
usage-machine-memory = { $machine } 記憶體
usage-memory-unsupported = 不支援

## The details the footer opens on

usage-memory-of = { $machine } 的記憶體
usage-context-tokens = { $used } / { $size } token
usage-from-reply = 截至上次回覆（{ $when }）
usage-from-claude = 從 Claude.ai 讀取（{ $when }）
usage-from-agy = 從 agy usage 讀取（{ $when }）
usage-from-codex = 從 Codex 取得（{ $when }）
usage-from-codex-plan = 從 Codex 的 { $plan } 方案取得（{ $when }）
usage-offline = 工作伺服器目前離線。顯示的是最後收到的數值。
usage-reading = 正在讀取用量上限…
usage-reading-models = 正在讀取各模型的每週上限…
usage-none-yet = 使用 Claude.ai 方案時，用量上限會在第一次回覆後顯示。
usage-no-plan = 這台工作伺服器上的 Claude Code 未使用 Claude.ai 方案，因此沒有用量上限。
usage-models-by-login = 以這台工作伺服器上 Claude Code 的登入方式，無法讀取各模型的每週上限。
usage-models-outdated = 這台工作伺服器的 gasho-daemon 版本過舊，無法讀取各模型的每週上限。
usage-models-not-shown = { $problem }無法顯示各模型的每週上限。
usage-read-again = 重試

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = 已有 { $since }無法寫入資料庫（hub.db），上次失敗：{ $last }。畫面仍會更新，你也可以繼續操作，但這段期間的事件、通知和操作都不會留下記錄。請檢查 Gasho 伺服器所在機器的可用磁碟空間，以及 hub.db 是否可以寫入。{ $error }
