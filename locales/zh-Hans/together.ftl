# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### The 端末 screen's 「すべて更新」 in Gasho Canary, which updates everything at once (4rtofl/Gasho.Epic#1979:
### crates/core/src/trial/update_together.rs, src/ui/devices/together.rs).

## What is updated, as the sentence at the top names it

together-hub-name = Gasho 服务器
# In a list of what can be updated: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
together-names-daemons = { $count } 台工作服务器
together-names-senju = { $count } 台 Senju
# Between the names of that list.
together-names-separator = 、
together-summary-out = { $version } 已发布
# { $names }: the list above, which ends in Latin letters…
together-summary-can = 可更新：{ $names }
# …or does not.
together-summary-can-close = 可更新：{ $names }

## The dialog that asks before the updates start

together-ask-all-to = 要将 { $count } 项更新到 { $version } 吗？
# Where they do not all go to one version.
together-ask-all = 要更新 { $count } 项吗？
together-ask-together = 将同时更新。更新完成前（1–2 分钟）无法操作 Gasho。会话会继续运行。
together-ask-back = 未能正常启动的项目会自动恢复到之前的版本。
# Only when this app is one of them.
together-ask-app-last = 最后会重新打开此应用。如果有尚未发送的文字，会先询问你。
# The last line of the dialog of one card's update.
together-ask-lock = 更新完成前无法操作 Gasho。
together-ask-senju = 要将“{ $name }”上的 gasho-senju 更新到 { $version } 吗？
together-ask-senju-does = 安装 { $version }，切换到该版本，并重启 gasho-senju。如果不成功，不会作任何更改。
together-ask-senju-meanwhile = 重启期间（几秒钟），会话无法控制此 Senju。
# Under a working server in the list, where something waits on it.
together-ask-inputs = 有 { $count } 条提示词等待发送。发送完毕后再切换。如果 5 分钟后仍未发送完，将取消此工作服务器的更新。
together-ask-requests = 有 { $count } 个权限请求等待答复。重启后无法再从 Gasho 答复，请在终端或官方应用中答复。
# The tooltip of the versions in the list, which open the changes.
together-ask-changes = 在 GitHub 上查看更改
together-ask-run = 更新

## The panel over the whole window while the updates run

together-lock-title = 正在更新 { $count } 项
# Of one card's update. { $name }: what is updated, which ends in Latin letters…
together-lock-title-one = 正在更新 { $name }
# …or does not.
together-lock-title-one-close = 正在更新 { $name }
together-lock-sub = 更新完成前无法操作 Gasho。会话会继续运行。
together-lock-leaving = 正在以 { $version } 重新打开…
together-lock-failed = 有一部分未能更新到 { $version }
together-lock-failed-sub = { $count } 个仍为旧版本
together-lock-ready = { $version } 已准备就绪
together-lock-ready-sub = 重新打开后，尚未发送的文字将会丢失。
together-lock-ready-sub-files = 重新打开后，尚未发送的文字和未保存的文件更改将会丢失。
together-lock-done = 已更新到 { $version }
together-lock-later = 稍后
together-lock-reopen = 重新打开
together-lock-close = 关闭

## A line of the panel: the step one update is at

together-step-starting = 正在开始更新
together-step-install = 正在安装新版本
together-step-check = 正在检查能否启动
together-step-check-hub = 正在检查能否启动并打开数据库
together-step-wait = 正在等待排队的提示词发送完毕
together-step-drain = 正在等待处理中的命令完成
together-step-restart = 正在切换并重启
together-step-restart-hub = 正在切换并重启
together-step-trial = 正在试运行新版本
# A step this version of the app does not know.
together-step-other = 正在处理
together-step-download = 正在下载 { $version }（{ $percent }%）
together-step-checking = 正在检查 { $version }…
# This app, downloaded and checked, while the others are still updated.
together-step-waiting = 正在等待其他更新完成
together-step-ready = { $version } 已准备就绪
together-step-leaving = 正在以 { $version } 重新打开…
together-step-done = 已更新

## Why one was not updated

# { $error }: what the program said went wrong.
together-failed = 更新到 { $version } 失败（{ $error }）。未作任何更改。
together-failed-plain = 更新到 { $version } 失败。未作任何更改。
together-rolled-back = { $from } 未能启动，已自动恢复到 { $to }。
together-timed-out = 更新到 { $version } 超过 10 分钟仍未完成，因此不再等待。
# { $error }: why, a sentence of its own, or nothing.
together-not-started = 无法开始更新到 { $version }。{ $error }
# { $version }: the one offered now, another than the one the dialog named. After together-not-started.
together-app-changed = { $version } 已发布。请再更新一次。
together-not-answered = 没有响应。
together-gone = 注册已被取消，无法更新。

## A Senju's card

# In its 「…」.
together-senju-update = 更新到 { $version }
together-senju-cannot = 无法从 Gasho 更新。
