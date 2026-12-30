# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The limits of the plans and the footer (src/usage.rs, src/ui/footer.rs, src/ui/week_pace.rs).

## The limits' names in the footer, where there is little room

usage-five-hours = 5 小时
usage-week = 每周
usage-model-week = { $model } 每周
usage-limit = 限额
usage-span-minutes = { $count } 分钟
usage-span-hours = { $count } 小时
usage-span-days = { $count } 天

## The limits' names where there is room

usage-five-hour-limit = 5 小时限额
usage-week-limit = 每周限额
usage-week-limit-all = 每周限额（所有模型）
usage-week-limit-of = 每周限额（{ $name }）
usage-five-hour-limit-of = 5 小时限额（{ $name }）
usage-plan-limit = 用量限额
usage-span-limit = { $span }限额
usage-span-limit-of = { $span }限额（{ $name }）

## When a limit starts again

usage-reset-done = 已重置
usage-reset-at = { $time } 重置
usage-reset-on = { $date }（{ $weekday }）{ $time } 重置
usage-reset-in = { $time } 后
usage-reset-until = 至 { $time }
usage-week-day = 当前：7 天中的第 { $day } 天

## The footer

usage-reconnecting = 正在重新连接…
usage-connected-tip = 已连接到 Gasho 服务器
usage-reconnecting-tip = 正在重新连接到 Gasho 服务器
usage-context = 上下文
usage-machine-memory = { $machine } 内存
usage-memory-unsupported = 不支持

## The details the footer opens on

usage-memory-of = { $machine } 的内存
usage-context-tokens = { $used } / { $size } token
usage-from-reply = 截至上一条回复（{ $when }）
usage-from-claude = 读取自 Claude.ai（{ $when }）
usage-from-agy = 读取自 agy usage（{ $when }）
usage-from-codex = 接收自 Codex（{ $when }）
usage-from-codex-plan = 接收自 Codex { $plan } 套餐（{ $when }）
usage-offline = 工作服务器已离线。显示的是最后一次收到的数值。
usage-reading = 正在读取用量限额…
usage-reading-models = 正在读取各模型的每周限额…
usage-none-yet = 使用 Claude.ai 套餐时，用量限额会在第一条回复后显示。
usage-no-plan = 此工作服务器上的 Claude Code 未使用 Claude.ai 套餐，因此没有用量限额。
usage-models-by-login = 此工作服务器上 Claude Code 的登录方式无法读取各模型的每周限额。
usage-models-outdated = 此工作服务器上的 gasho-daemon 版本过旧，无法读取各模型的每周限额。
usage-models-not-shown = { $problem }无法显示各模型的每周限额。
usage-read-again = 重试

## While the Gasho server cannot write its records, on the devices' screen

usage-db-not-written = 数据库（hub.db）已有 { $since }无法写入（最近一次失败：{ $last }）。界面会继续更新，操作也照常可用，但在此期间，事件、通知和操作不会被记录。请在 Gasho 服务器所在的机器上检查可用磁盘空间，以及 hub.db 是否可写入。{ $error }
